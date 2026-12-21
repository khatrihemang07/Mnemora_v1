//! The file exchange between two devices over the in-process line, against a Module whose files
//! are in memory.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use mnemora_core::blobs::{BlobKind, BlobStore};
use mnemora_core::db::{self, migrate};
use mnemora_core::error::{AppError, AppResult, ErrorCode};
use mnemora_core::events::{EventBus, RemoteChanged};
use mnemora_core::hlc;
use mnemora_core::module::{CoreModule, Module};
use mnemora_core::settings::SettingsRegistry;
use mnemora_core::syncable::{Applied, RemoteChange, SyncEntity, SyncField};
use ring::digest::{SHA256, digest};
use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};
use serde_json::{Map, Value, json};

use crate::SyncError;
use crate::SyncModule;
use crate::apply::apply_batch;
use crate::registry::{Modules, Registry};
use crate::session::{Endpoint, Session, pump};
use crate::transport::{Transport, memory};
use crate::wire::{Message, WireRecord};

fn sha_of(bytes: &[u8]) -> String {
    digest(&SHA256, bytes)
        .as_ref()
        .iter()
        .fold(String::new(), |mut hex, b| {
            use std::fmt::Write as _;
            let _ = write!(hex, "{b:02x}");
            hex
        })
}

/// One device's files.
#[derive(Default)]
struct Files {
    held: HashMap<(BlobKind, String), Vec<u8>>,
    parts: HashMap<(BlobKind, String), Vec<u8>>,
    /// What the rows refer to; a hash may be listed twice (two rows on one file).
    referred: Vec<(BlobKind, String)>,
    /// Flip a byte of the next file read.
    corrupt_next_read: bool,
}

type Shared = Arc<Mutex<Files>>;

fn files(shared: &Shared) -> std::sync::MutexGuard<'_, Files> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

struct MemoryBlobs(Shared);

impl BlobStore for MemoryBlobs {
    fn wanted(&self, _: &Connection, kind: BlobKind) -> AppResult<Vec<String>> {
        let f = files(&self.0);
        Ok(f.referred
            .iter()
            .filter(|(k, sha)| *k == kind && !f.held.contains_key(&(*k, sha.clone())))
            .map(|(_, sha)| sha.clone())
            .collect())
    }

    fn held_len(&self, kind: BlobKind, sha: &str) -> Option<u64> {
        files(&self.0)
            .held
            .get(&(kind, sha.to_owned()))
            .map(|b| b.len() as u64)
    }

    fn read(&self, kind: BlobKind, sha: &str, offset: u64, max: usize) -> AppResult<Vec<u8>> {
        let mut f = files(&self.0);
        let corrupt = std::mem::take(&mut f.corrupt_next_read) && kind == BlobKind::File;
        let bytes = f
            .held
            .get(&(kind, sha.to_owned()))
            .cloned()
            .unwrap_or_default();
        let start = usize::try_from(offset)
            .unwrap_or(usize::MAX)
            .min(bytes.len());
        let mut out = bytes[start..(start + max).min(bytes.len())].to_vec();
        if corrupt && let Some(first) = out.first_mut() {
            *first ^= 0xFF;
        }
        Ok(out)
    }

    fn received_len(&self, kind: BlobKind, sha: &str) -> u64 {
        files(&self.0)
            .parts
            .get(&(kind, sha.to_owned()))
            .map_or(0, |p| p.len() as u64)
    }

    fn receive(&self, kind: BlobKind, sha: &str, offset: u64, bytes: &[u8]) -> AppResult<()> {
        let mut f = files(&self.0);
        let part = f.parts.entry((kind, sha.to_owned())).or_default();
        if offset == 0 {
            part.clear();
        } else if offset != part.len() as u64 {
            return Err(AppError::new(ErrorCode::Validation, "out of order"));
        }
        part.extend_from_slice(bytes);
        Ok(())
    }

    fn finish(&self, kind: BlobKind, sha: &str) -> AppResult<()> {
        let mut f = files(&self.0);
        let part = f.parts.remove(&(kind, sha.to_owned())).unwrap_or_default();
        if kind == BlobKind::File && sha_of(&part) != sha {
            return Err(AppError::new(ErrorCode::Validation, "not intact"));
        }
        f.held.insert((kind, sha.to_owned()), part);
        Ok(())
    }

    fn discard(&self, kind: BlobKind, sha: &str) {
        files(&self.0).parts.remove(&(kind, sha.to_owned()));
    }
}

const ENTITIES: &[SyncEntity] = &[SyncEntity {
    name: "thing",
    fields: &[SyncField::text("name")],
}];

struct Fake {
    files: Shared,
    capable: bool,
}

impl Module for Fake {
    fn id(&self) -> &'static str {
        "fake"
    }
    fn migrations(&self) -> Migrations<'static> {
        Migrations::new(vec![M::up(
            "CREATE TABLE fake_things(id TEXT PRIMARY KEY NOT NULL, name TEXT) STRICT",
        )])
    }
    fn register_settings(&self, _: &mut SettingsRegistry) {}
    fn sync_entities(&self) -> &'static [SyncEntity] {
        ENTITIES
    }
    fn apply_remote(&self, conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
        conn.execute(
            "INSERT INTO fake_things(id, name) VALUES (?1, ?2)
             ON CONFLICT(id) DO UPDATE SET name = ?2",
            rusqlite::params![
                change.entity_id,
                change.fields.get("name").and_then(Value::as_str)
            ],
        )?;
        Ok(Applied {
            snapshot: json!({"id": change.entity_id}),
            changed: true,
            events: Vec::new(),
        })
    }
    fn blobs(&self, _: &Connection) -> Option<Box<dyn BlobStore>> {
        self.capable
            .then(|| Box::new(MemoryBlobs(Arc::clone(&self.files))) as Box<dyn BlobStore>)
    }
}

struct Device {
    conn: Connection,
    registry: Registry,
    bus: EventBus,
    id: String,
    files: Shared,
    arrivals: Arc<Mutex<usize>>,
}

fn device(id: &str, capable: bool) -> Device {
    let dir = tempfile::tempdir().unwrap();
    let shared = Shared::default();
    let mut conn = db::open_in_memory().unwrap();
    let fake = Fake {
        files: Arc::clone(&shared),
        capable,
    };
    migrate::run(&mut conn, &[&CoreModule, &SyncModule, &fake], dir.path()).unwrap();
    hlc::set_device_id(&conn, id).unwrap();
    let modules: Modules = Arc::new(vec![Box::new(fake), Box::new(SyncModule)]);
    let bus = EventBus::new();
    let arrivals = Arc::new(Mutex::new(0));
    let seen = Arc::clone(&arrivals);
    bus.subscribe(move |e: &RemoteChanged| {
        if e.module == "fake" {
            *seen.lock().unwrap() += 1;
        }
    });
    Device {
        conn,
        registry: Registry::new(modules),
        bus,
        id: id.to_owned(),
        files: shared,
        arrivals,
    }
}

impl Device {
    fn hold(&self, kind: BlobKind, bytes: &[u8]) -> String {
        let sha = sha_of(bytes);
        files(&self.files)
            .held
            .insert((kind, sha.clone()), bytes.to_vec());
        sha
    }

    fn refer(&self, kind: BlobKind, sha: &str) {
        files(&self.files).referred.push((kind, sha.to_owned()));
    }

    fn holds(&self, kind: BlobKind, sha: &str) -> bool {
        files(&self.files)
            .held
            .contains_key(&(kind, sha.to_owned()))
    }

    fn partial(&self, kind: BlobKind, sha: &str) -> usize {
        files(&self.files)
            .parts
            .get(&(kind, sha.to_owned()))
            .map_or(0, Vec::len)
    }

    fn session(&self) -> Session {
        Session::new(self.id.clone(), self.registry.clone(), self.bus.clone())
    }
}

/// What a device's end of the line sent, and a way to drop the line after some chunks.
#[derive(Default, Clone)]
struct Tap {
    sent: Arc<Mutex<Vec<Message>>>,
    cut_after_chunks: Option<(usize, memory::Link)>,
}

struct Tapped<T: Transport> {
    inner: T,
    tap: Tap,
}

impl<T: Transport> Transport for Tapped<T> {
    fn send(&mut self, message: Message) -> Result<(), SyncError> {
        self.tap.sent.lock().unwrap().push(message.clone());
        self.inner.send(message)?;
        if let Some((n, link)) = &self.tap.cut_after_chunks {
            let chunks = self
                .tap
                .sent
                .lock()
                .unwrap()
                .iter()
                .filter(|m| matches!(m, Message::BlobData { .. }))
                .count();
            if chunks >= *n {
                link.cut();
            }
        }
        Ok(())
    }

    fn try_recv(&mut self) -> Result<Option<Message>, SyncError> {
        self.inner.try_recv()
    }
}

struct Run {
    result: Result<(), SyncError>,
    from_a: Vec<Message>,
    from_b: Vec<Message>,
    a_stats: crate::blobs::BlobStats,
    b_stats: crate::blobs::BlobStats,
}

fn exchange(a: &Device, b: &Device, chunk: usize, tap_a: Tap, tap_b: Tap) -> Run {
    let (ta, tb, link) = memory::pair();
    let tap_a = Tap {
        cut_after_chunks: tap_a.cut_after_chunks.map(|(n, _)| (n, link.clone())),
        ..tap_a
    };
    let tap_b = Tap {
        cut_after_chunks: tap_b.cut_after_chunks.map(|(n, _)| (n, link.clone())),
        ..tap_b
    };
    let (sent_a, sent_b) = (Arc::clone(&tap_a.sent), Arc::clone(&tap_b.sent));
    let mut ea = Endpoint::new(
        a.session(),
        Tapped {
            inner: ta,
            tap: tap_a,
        },
    )
    .with_blob_chunk(chunk);
    let mut eb = Endpoint::new(
        b.session(),
        Tapped {
            inner: tb,
            tap: tap_b,
        },
    )
    .with_blob_chunk(chunk);
    let result = pump((&mut ea, &a.conn), (&mut eb, &b.conn));
    let (a_stats, b_stats) = (ea.blob_stats().clone(), eb.blob_stats().clone());
    drop((ea, eb));
    let take = |m: &Arc<Mutex<Vec<Message>>>| m.lock().unwrap().clone();
    Run {
        result,
        from_a: take(&sent_a),
        from_b: take(&sent_b),
        a_stats,
        b_stats,
    }
}

fn plain(a: &Device, b: &Device, chunk: usize) -> Run {
    exchange(a, b, chunk, Tap::default(), Tap::default())
}

fn chunks(sent: &[Message]) -> Vec<(bool, String, u64)> {
    sent.iter()
        .filter_map(|m| match m {
            Message::BlobData {
                thumb, sha, offset, ..
            } => Some((*thumb, sha.clone(), *offset)),
            _ => None,
        })
        .collect()
}

fn record_from_z() -> WireRecord {
    WireRecord {
        module: "fake".into(),
        entity: "thing".into(),
        entity_id: "t1".into(),
        op: "update".into(),
        session_id: None,
        at: 1,
        origin_device: "z".into(),
        origin_seq: 1,
        hlc_ms: 1_000,
        hlc_counter: 0,
        fields: json!({"name": "one"}).as_object().unwrap().clone(),
        prev: Map::new(),
        seen: None,
        source: None,
        undo_of: None,
        existed_at: None,
        backfilled: false,
    }
}

fn file_bytes(n: usize) -> Vec<u8> {
    (0..n).map(|i| u8::try_from(i * 7 % 251).unwrap()).collect()
}

#[test]
fn a_file_one_device_lacks_arrives_after_the_records_in_chunks() {
    let (a, b) = (device("a", true), device("b", true));
    let bytes = file_bytes(100);
    let sha = a.hold(BlobKind::File, &bytes);
    b.refer(BlobKind::File, &sha);

    let run = plain(&a, &b, 30);

    run.result.unwrap();
    assert!(b.holds(BlobKind::File, &sha));
    assert_eq!(files(&b.files).held[&(BlobKind::File, sha.clone())], bytes);
    let offsets: Vec<u64> = chunks(&run.from_a).iter().map(|c| c.2).collect();
    assert_eq!(offsets, [0, 30, 60, 90], "100 bytes in chunks of 30");
    assert_eq!(run.b_stats.files_received, 1);
    assert_eq!(run.a_stats.sent, 1);
    assert!(
        chunks(&run.from_b).is_empty(),
        "the other way moved nothing"
    );
    assert!(*b.arrivals.lock().unwrap() >= 1, "the screens were told");
    assert_eq!(*a.arrivals.lock().unwrap(), 0);
}

#[test]
fn no_chunk_goes_before_every_record_batch_is_done() {
    let (a, b) = (device("a", true), device("b", true));
    // A relays a record that came from elsewhere, so there is a stream to finish first.
    apply_batch(&a.conn, &a.registry, "a", vec![record_from_z()]).unwrap();
    let sha = a.hold(BlobKind::File, &file_bytes(40));
    b.refer(BlobKind::File, &sha);

    let run = plain(&a, &b, 16);

    run.result.unwrap();
    let first_chunk = run
        .from_a
        .iter()
        .position(|m| matches!(m, Message::BlobData { .. }))
        .unwrap();
    let last_batch = run
        .from_a
        .iter()
        .rposition(|m| matches!(m, Message::Batch { .. }))
        .unwrap();
    assert!(last_batch < first_chunk, "records first, files last");
    let count: i64 = b
        .conn
        .query_row("SELECT COUNT(*) FROM fake_things", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
    assert!(b.holds(BlobKind::File, &sha));
}

#[test]
fn thumbnails_go_before_files_and_smaller_files_before_bigger_ones() {
    let (a, b) = (device("a", true), device("b", true));
    let big = a.hold(BlobKind::File, &file_bytes(90));
    let small = a.hold(BlobKind::File, &file_bytes(20));
    let thumb_sha = a.hold(BlobKind::Thumb, b"tiny jpeg");
    // Rows list the big file first and the thumbnail of the last one.
    for (kind, sha) in [
        (BlobKind::File, &big),
        (BlobKind::File, &small),
        (BlobKind::Thumb, &thumb_sha),
    ] {
        b.refer(kind, sha);
    }

    let run = plain(&a, &b, 1000);

    run.result.unwrap();
    let order: Vec<(bool, String)> = chunks(&run.from_a)
        .into_iter()
        .map(|(t, s, _)| (t, s))
        .collect();
    assert_eq!(
        order,
        [(true, thumb_sha), (false, small), (false, big)],
        "thumbnail, then files smallest first"
    );
}

#[test]
fn two_rows_on_one_file_move_it_once() {
    let (a, b) = (device("a", true), device("b", true));
    let sha = a.hold(BlobKind::File, &file_bytes(50));
    b.refer(BlobKind::File, &sha);
    b.refer(BlobKind::File, &sha);

    let run = plain(&a, &b, 20);

    run.result.unwrap();
    assert_eq!(chunks(&run.from_a).len(), 3, "50 bytes once, in 3 chunks");
    assert_eq!(run.b_stats.files_received, 1);
}

#[test]
fn files_move_both_ways_in_one_session() {
    let (a, b) = (device("a", true), device("b", true));
    let to_b = a.hold(BlobKind::File, &file_bytes(33));
    let to_a = b.hold(BlobKind::File, &file_bytes(44));
    b.refer(BlobKind::File, &to_b);
    a.refer(BlobKind::File, &to_a);

    plain(&a, &b, 16).result.unwrap();

    assert!(b.holds(BlobKind::File, &to_b));
    assert!(a.holds(BlobKind::File, &to_a));
}

#[test]
fn a_cut_line_leaves_the_part_and_the_next_session_continues_from_it() {
    let (a, b) = (device("a", true), device("b", true));
    let bytes = file_bytes(100);
    let sha = a.hold(BlobKind::File, &bytes);
    b.refer(BlobKind::File, &sha);

    let cut = exchange(
        &a,
        &b,
        20,
        Tap {
            cut_after_chunks: Some((3, memory::pair().2)),
            ..Tap::default()
        },
        Tap::default(),
    );

    assert!(cut.result.is_err());
    assert!(!b.holds(BlobKind::File, &sha));
    let kept = b.partial(BlobKind::File, &sha);
    assert!(kept == 40 || kept == 60, "part of it is kept: {kept}");

    let again = plain(&a, &b, 20);

    again.result.unwrap();
    assert!(b.holds(BlobKind::File, &sha));
    assert_eq!(files(&b.files).held[&(BlobKind::File, sha.clone())], bytes);
    let first = chunks(&again.from_a)[0].2;
    assert_eq!(first, kept as u64, "it went on from the offset, not from 0");
    assert_eq!(chunks(&again.from_a).len(), (100 - kept) / 20);
}

#[test]
fn a_chunk_that_corrupts_the_file_fails_the_check_and_is_fetched_whole_next_time() {
    let (a, b) = (device("a", true), device("b", true));
    let bytes = file_bytes(60);
    let sha = a.hold(BlobKind::File, &bytes);
    b.refer(BlobKind::File, &sha);
    files(&a.files).corrupt_next_read = true;

    let first = plain(&a, &b, 20);

    first.result.unwrap();
    assert!(!b.holds(BlobKind::File, &sha), "a wrong file is never kept");
    assert_eq!(
        b.partial(BlobKind::File, &sha),
        0,
        "and its part is thrown away"
    );
    assert_eq!(first.b_stats.rejected, 1);

    let second = plain(&a, &b, 20);

    second.result.unwrap();
    assert!(b.holds(BlobKind::File, &sha));
    assert_eq!(
        chunks(&second.from_a)[0].2,
        0,
        "fetched again from the start"
    );
}

#[test]
fn a_peer_that_cannot_move_files_still_syncs_records_and_never_hears_of_files() {
    // B keeps no files module, as an older version does: its Hello says nothing of files.
    let (a, b) = (device("a", true), device("b", false));
    apply_batch(&a.conn, &a.registry, "a", vec![record_from_z()]).unwrap();
    let sha = a.hold(BlobKind::File, &file_bytes(10));
    b.refer(BlobKind::File, &sha);

    let run = plain(&a, &b, 8);

    run.result.unwrap();
    let count: i64 = b
        .conn
        .query_row("SELECT COUNT(*) FROM fake_things", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1, "the record arrived");
    assert!(!b.holds(BlobKind::File, &sha));
    for sent in [&run.from_a, &run.from_b] {
        assert!(sent.iter().all(|m| !m.is_blob()), "no file message at all");
    }
}

#[test]
fn something_nobody_asked_for_is_refused_and_keeps_nothing() {
    let (a, b) = (device("a", true), device("b", true));
    let mut blobs = b.session().blobs();
    blobs.round_finished(&b.conn, true).unwrap();
    let sha = sha_of(b"surprise");
    let reply = blobs
        .handle(
            &b.conn,
            Message::BlobData {
                thumb: false,
                sha: sha.clone(),
                size: 8,
                offset: 0,
                data: "c3VycHJpc2U=".into(),
            },
        )
        .unwrap();
    assert!(matches!(&reply[0], Message::BlobAck { ok: false, .. }));
    assert!(!b.holds(BlobKind::File, &sha));
    assert_eq!(b.partial(BlobKind::File, &sha), 0);
    drop(a);
}

#[test]
fn a_record_round_that_starts_stops_the_sending_and_the_exchange_starts_afresh() {
    let (a, b) = (device("a", true), device("b", true));
    let sha = a.hold(BlobKind::File, &file_bytes(100));
    b.refer(BlobKind::File, &sha);
    let (mut from_a, mut from_b) = (a.session().blobs().with_chunk(10), b.session().blobs());
    let want = from_b.round_finished(&b.conn, true).unwrap();
    from_a.round_finished(&a.conn, true).unwrap();
    // A is told what B wants and sends the first chunk.
    let first = from_a.handle(&a.conn, want[0].clone()).unwrap();
    assert!(matches!(first[0], Message::BlobData { offset: 0, .. }));
    let ack = from_b.handle(&b.conn, first[0].clone()).unwrap();

    // A new record round starts on A before the acknowledgement is answered.
    from_a.round_started();
    let after = from_a.handle(&a.conn, ack[0].clone()).unwrap();
    assert!(
        after.is_empty(),
        "nothing is sent while records have the line"
    );

    // When the round is over the exchange starts afresh, and B asks to continue from 10.
    from_a.round_finished(&a.conn, true).unwrap();
    let again = from_b.round_finished(&b.conn, true).unwrap();
    let Message::BlobWant { files, .. } = &again[0] else {
        panic!("a want list");
    };
    assert_eq!(files[0].have, 10);
    let resumed = from_a.handle(&a.conn, again[0].clone()).unwrap();
    assert!(matches!(resumed[0], Message::BlobData { offset: 10, .. }));
}

#[test]
fn a_chunk_whose_offset_would_overflow_is_refused_and_drops_the_part() {
    let (a, b) = (device("a", true), device("b", true));
    let bytes = file_bytes(100);
    let sha = sha_of(&bytes);
    b.refer(BlobKind::File, &sha);
    let mut blobs = b.session().blobs();
    blobs.round_finished(&b.conn, true).unwrap();
    // A part is already here, then a peer names an offset at the end of the number line.
    let ok = blobs
        .handle(
            &b.conn,
            Message::BlobData {
                thumb: false,
                sha: sha.clone(),
                size: 100,
                offset: 0,
                data: mnemora_core::base64::encode(&bytes[..10]),
            },
        )
        .unwrap();
    assert!(matches!(&ok[0], Message::BlobAck { ok: true, .. }));
    assert_eq!(b.partial(BlobKind::File, &sha), 10);
    let reply = blobs
        .handle(
            &b.conn,
            Message::BlobData {
                thumb: false,
                sha: sha.clone(),
                size: 100,
                offset: u64::MAX - 1,
                data: mnemora_core::base64::encode(&bytes[..10]),
            },
        )
        .unwrap();
    assert!(matches!(&reply[0], Message::BlobAck { ok: false, .. }));
    assert_eq!(
        b.partial(BlobKind::File, &sha),
        0,
        "the transfer is dropped"
    );
    assert!(!b.holds(BlobKind::File, &sha));
    drop(a);
}
