//! The file exchange that follows the records (ADR 0030): once both record streams of a session
//! are done, each side says which files and thumbnails its rows refer to that it lacks, and the
//! other sends them, thumbnails first, then files smallest first, in chunks well under the frame
//! limit, one chunk in flight at a time.
//!
//! - **Records first.** This is a machine of its own beside the record [`Session`]
//!   (`crate::Session`). A new record round (a peer's Hello, a local change) calls
//!   [`Blobs::round_started`], which stops sending at once; the round runs on an otherwise quiet
//!   line, and [`Blobs::round_finished`] starts the exchange afresh when it is over.
//! - **Resumable.** What arrived of a file is kept by the store; the want list says how much, and
//!   the sender continues from there. A file is checked against its hash when whole; one that
//!   fails is thrown away and fetched again next session.
//! - **Negotiated.** Both Hellos must say `blobs`; an older peer never sees a blob message.
//! - Sync learns what a file is from nothing but the [`BlobStore`] contract. Never log a hash
//!   or a name.

use std::collections::{BTreeSet, HashSet, VecDeque};
use std::time::{Duration, Instant};

use mnemora_core::blobs::{BlobKind, BlobStore};
use mnemora_core::events::{EventBus, RemoteChanged};
use mnemora_core::paths::is_sha256_hex;
use rusqlite::Connection;

use crate::error::SyncError;
use crate::registry::Registry;
use crate::wire::{BlobRef, Message};

/// Bytes of a file in one chunk (a frame carries it as base64, about a third more).
pub const CHUNK: usize = 1024 * 1024;
/// The largest chunk accepted, however the sender sized it.
const MAX_CHUNK: usize = 2 * 1024 * 1024;
/// The most hashes of each kind in one want list.
const MAX_WANTED: usize = 5000;
/// The largest file that moves (25 MB) and thumbnail (1 MB).
const MAX_FILE: u64 = mnemora_core::attach::MAX_FILE_BYTES;
const MAX_THUMB: u64 = 1024 * 1024;
/// Arrivals are announced to the screens at most this often.
const ANNOUNCE_EVERY: Duration = Duration::from_millis(300);

/// What the file exchange moved.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BlobStats {
    /// Files stored here.
    pub files_received: usize,
    /// Thumbnails stored here.
    pub thumbs_received: usize,
    /// Files and thumbnails sent whole (acknowledged).
    pub sent: usize,
    /// Bytes of chunks sent.
    pub bytes_sent: u64,
    /// Bytes of chunks received.
    pub bytes_received: u64,
    /// Things that arrived whole but were not what their hash said.
    pub rejected: usize,
}

#[derive(Default)]
struct Done {
    sent: bool,
    heard: bool,
}

struct Offer {
    kind: BlobKind,
    sha: String,
    size: u64,
    from: u64,
}

struct Sending {
    kind: BlobKind,
    sha: String,
    size: u64,
    /// Next byte to send.
    offset: u64,
    /// Where the chunk in flight ends, if one is.
    in_flight_to: Option<u64>,
}

/// The file exchange of one connection. Does disk work: run it where the database work runs.
pub struct Blobs {
    registry: Registry,
    bus: EventBus,
    chunk: usize,
    /// Both devices can move files.
    enabled: bool,
    /// The record round is over: this side may talk.
    active: bool,
    /// What this side asked for: the only things it takes in.
    wanted: HashSet<(BlobKind, String)>,
    /// What the other side asked for, once it did.
    peer_want: Option<(Vec<BlobRef>, Vec<BlobRef>)>,
    queue: VecDeque<Offer>,
    sending: Option<Sending>,
    /// Each side's "nothing more": this side's was sent, the other's was heard.
    done: Done,
    stats: BlobStats,
    module: Option<&'static str>,
    unannounced: bool,
    last_announced: Instant,
}

impl Blobs {
    /// An exchange that has not started and moves nothing until a record round ends.
    pub fn new(registry: Registry, bus: EventBus) -> Self {
        Self {
            registry,
            bus,
            chunk: CHUNK,
            enabled: false,
            active: false,
            wanted: HashSet::new(),
            peer_want: None,
            queue: VecDeque::new(),
            sending: None,
            done: Done::default(),
            stats: BlobStats::default(),
            module: None,
            unannounced: false,
            last_announced: Instant::now(),
        }
    }

    /// Sends chunks of at most `bytes` (for tests; never above the accepted maximum).
    #[must_use]
    pub fn with_chunk(mut self, bytes: usize) -> Self {
        self.chunk = bytes.clamp(1, MAX_CHUNK);
        self
    }

    /// What has moved.
    pub fn stats(&self) -> &BlobStats {
        &self.stats
    }

    /// Nothing is left to do: files are not moved with this peer, or both sides said all they
    /// have and the last chunk was acknowledged.
    pub fn is_done(&self) -> bool {
        !self.enabled || (self.done.sent && self.done.heard && self.sending.is_none())
    }

    /// Gives the exchange up until the next record round ends (the other device went quiet).
    pub fn abandon(&mut self) {
        self.round_started();
        self.enabled = false;
    }

    /// A record round starts: stop sending and forget what the other side wanted, so the round
    /// has the line to itself. What arrived of files is kept.
    pub fn round_started(&mut self) {
        self.flush();
        self.active = false;
        self.peer_want = None;
        self.queue.clear();
        self.sending = None;
        self.done = Done::default();
    }

    /// A record round is over. With `enabled` (both Hellos said `blobs`) this side says what it
    /// wants and starts sending what the other already asked for.
    pub fn round_finished(
        &mut self,
        conn: &Connection,
        enabled: bool,
    ) -> Result<Vec<Message>, SyncError> {
        self.enabled = enabled;
        self.active = true;
        let Some((module, store)) = self.registry.blobs(conn) else {
            self.enabled = false;
            return Ok(Vec::new());
        };
        self.module = Some(module);
        if !enabled {
            return Ok(Vec::new());
        }
        let thumbs = Self::want_list(conn, store.as_ref(), BlobKind::Thumb)?;
        let files = Self::want_list(conn, store.as_ref(), BlobKind::File)?;
        self.wanted = thumbs
            .iter()
            .map(|r| (BlobKind::Thumb, r.sha.clone()))
            .chain(files.iter().map(|r| (BlobKind::File, r.sha.clone())))
            .collect();
        let mut out = vec![Message::BlobWant { thumbs, files }];
        if self.peer_want.is_some() {
            self.begin(store.as_ref());
            out.extend(self.advance(store.as_ref()));
        }
        Ok(out)
    }

    fn want_list(
        conn: &Connection,
        store: &dyn BlobStore,
        kind: BlobKind,
    ) -> Result<Vec<BlobRef>, SyncError> {
        let mut shas = store.wanted(conn, kind)?;
        shas.sort();
        shas.dedup();
        shas.truncate(MAX_WANTED);
        Ok(shas
            .into_iter()
            .map(|sha| BlobRef {
                have: store.received_len(kind, &sha),
                sha,
            })
            .collect())
    }

    /// Reacts to a message of the file exchange; returns what to send back.
    pub fn handle(
        &mut self,
        conn: &Connection,
        message: Message,
    ) -> Result<Vec<Message>, SyncError> {
        let Some((module, store)) = self.registry.blobs(conn) else {
            return Ok(Vec::new());
        };
        self.module = Some(module);
        let replies = match message {
            Message::BlobWant { thumbs, files } => {
                self.peer_want = Some((thumbs, files));
                if self.active && self.enabled {
                    self.begin(store.as_ref());
                    self.advance(store.as_ref())
                } else {
                    Vec::new()
                }
            }
            Message::BlobData {
                thumb,
                sha,
                size,
                offset,
                data,
            } => vec![self.take(store.as_ref(), thumb, sha, size, offset, &data)],
            Message::BlobAck {
                thumb,
                sha,
                ok,
                next,
            } => self.acknowledged(store.as_ref(), thumb, &sha, ok, next),
            Message::BlobDone => {
                self.done.heard = true;
                Vec::new()
            }
            other => {
                return Err(SyncError::Protocol(format!(
                    "{other:?} is not part of the file exchange"
                )));
            }
        };
        if self.is_done() {
            self.flush();
        }
        Ok(replies)
    }

    /// Makes the queue of what the other side asked for and this side holds: thumbnails, then
    /// files, each smallest first.
    fn begin(&mut self, store: &dyn BlobStore) {
        self.queue.clear();
        self.sending = None;
        self.done.sent = false;
        let Some((thumbs, files)) = self.peer_want.take() else {
            return;
        };
        let mut seen = BTreeSet::new();
        for (kind, list) in [(BlobKind::Thumb, thumbs), (BlobKind::File, files)] {
            let mut offers: Vec<Offer> = list
                .into_iter()
                .filter(|r| is_sha256_hex(&r.sha) && seen.insert((kind, r.sha.clone())))
                .filter_map(|r| {
                    let size = store.held_len(kind, &r.sha).filter(|s| *s > 0)?;
                    Some(Offer {
                        kind,
                        from: if r.have < size { r.have } else { 0 },
                        sha: r.sha,
                        size,
                    })
                })
                .collect();
            offers.sort_by(|a, b| a.size.cmp(&b.size).then_with(|| a.sha.cmp(&b.sha)));
            self.queue.extend(offers);
        }
    }

    /// The next message to send: a chunk, or "done" once nothing is left.
    fn advance(&mut self, store: &dyn BlobStore) -> Vec<Message> {
        loop {
            if self.sending.is_none() {
                let Some(next) = self.queue.pop_front() else {
                    if self.done.sent {
                        return Vec::new();
                    }
                    self.done.sent = true;
                    return vec![Message::BlobDone];
                };
                self.sending = Some(Sending {
                    kind: next.kind,
                    sha: next.sha,
                    size: next.size,
                    offset: next.from,
                    in_flight_to: None,
                });
            }
            let Some(s) = self.sending.as_mut() else {
                continue;
            };
            let want = usize::try_from(s.size - s.offset)
                .unwrap_or(usize::MAX)
                .min(self.chunk);
            let bytes = match store.read(s.kind, &s.sha, s.offset, want) {
                Ok(bytes) if !bytes.is_empty() => bytes,
                // Gone or shorter than it was: not this session's to send.
                _ => {
                    self.sending = None;
                    continue;
                }
            };
            s.in_flight_to = Some(s.offset + bytes.len() as u64);
            self.stats.bytes_sent += bytes.len() as u64;
            return vec![Message::BlobData {
                thumb: s.kind == BlobKind::Thumb,
                sha: s.sha.clone(),
                size: s.size,
                offset: s.offset,
                data: base64::encode(&bytes),
            }];
        }
    }

    fn acknowledged(
        &mut self,
        store: &dyn BlobStore,
        thumb: bool,
        sha: &str,
        ok: bool,
        next: u64,
    ) -> Vec<Message> {
        let kind = kind_of(thumb);
        let Some(s) = self.sending.as_mut() else {
            return Vec::new();
        };
        if !self.active || s.kind != kind || s.sha != sha {
            return Vec::new();
        }
        if !ok {
            // Refused: the receiver will ask again next session.
            self.sending = None;
        } else if s.in_flight_to == Some(next) {
            if next >= s.size {
                self.stats.sent += 1;
                self.sending = None;
            } else {
                s.offset = next;
                s.in_flight_to = None;
            }
        } else {
            // An answer to something sent before a restart of the exchange.
            return Vec::new();
        }
        self.advance(store)
    }

    /// Keeps a chunk that arrived; the last one makes the whole thing checked and stored.
    fn take(
        &mut self,
        store: &dyn BlobStore,
        thumb: bool,
        sha: String,
        size: u64,
        offset: u64,
        data: &str,
    ) -> Message {
        let kind = kind_of(thumb);
        let refuse = |next: u64| Message::BlobAck {
            thumb,
            sha: sha.clone(),
            ok: false,
            next,
        };
        let limit = if thumb { MAX_THUMB } else { MAX_FILE };
        if !self.enabled || !self.wanted.contains(&(kind, sha.clone())) {
            return refuse(0);
        }
        let Some(bytes) = base64::decode(data) else {
            return refuse(0);
        };
        let end = offset + bytes.len() as u64;
        if bytes.is_empty() || bytes.len() > MAX_CHUNK || size > limit || end > size {
            return refuse(0);
        }
        if store.receive(kind, &sha, offset, &bytes).is_err() {
            return refuse(store.received_len(kind, &sha));
        }
        self.stats.bytes_received += bytes.len() as u64;
        if end < size {
            return Message::BlobAck {
                thumb,
                sha,
                ok: true,
                next: end,
            };
        }
        let stored = store.finish(kind, &sha).is_ok();
        if stored {
            self.wanted.remove(&(kind, sha.clone()));
            if thumb {
                self.stats.thumbs_received += 1;
            } else {
                self.stats.files_received += 1;
            }
            self.unannounced = true;
            if self.last_announced.elapsed() >= ANNOUNCE_EVERY {
                self.flush();
            }
        } else {
            self.stats.rejected += 1;
            tracing::warn!(target: "sync", "a file arrived that was not what it should be");
        }
        Message::BlobAck {
            thumb,
            sha,
            ok: stored,
            next: if stored { end } else { 0 },
        }
    }

    /// Tells the screens that files arrived (a badge on a Comment or Entry clears).
    fn flush(&mut self) {
        if self.unannounced
            && let Some(module) = self.module
        {
            self.unannounced = false;
            self.last_announced = Instant::now();
            self.bus.publish(&RemoteChanged {
                module: module.to_owned(),
            });
        }
    }
}

impl Drop for Blobs {
    fn drop(&mut self) {
        self.flush();
    }
}

fn kind_of(thumb: bool) -> BlobKind {
    if thumb {
        BlobKind::Thumb
    } else {
        BlobKind::File
    }
}

/// Standard base64 with padding: what carries a chunk inside a JSON frame.
mod base64 {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    pub fn encode(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for group in bytes.chunks(3) {
            let n = group
                .iter()
                .enumerate()
                .fold(0_u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
            for i in 0..4 {
                if i <= group.len() {
                    out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
                } else {
                    out.push('=');
                }
            }
        }
        out
    }

    pub fn decode(text: &str) -> Option<Vec<u8>> {
        let bytes = text.as_bytes();
        if !bytes.len().is_multiple_of(4) {
            return None;
        }
        let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
        for (g, group) in bytes.chunks(4).enumerate() {
            let last = (g + 1) * 4 == bytes.len();
            let pad = group.iter().rev().take_while(|b| **b == b'=').count();
            if pad > 2 || (pad > 0 && !last) {
                return None;
            }
            let mut n = 0_u32;
            for (i, b) in group.iter().enumerate() {
                let v = if i >= 4 - pad {
                    0
                } else {
                    u32::try_from(ALPHABET.iter().position(|a| a == b)?).ok()?
                };
                n |= v << (18 - 6 * i);
            }
            for i in 0..3 - pad {
                out.push(u8::try_from((n >> (16 - 8 * i)) & 255).ok()?);
            }
        }
        Some(out)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn it_matches_the_standard_vectors_and_round_trips_any_bytes() {
            for (plain, coded) in [
                ("", ""),
                ("f", "Zg=="),
                ("fo", "Zm8="),
                ("foo", "Zm9v"),
                ("foob", "Zm9vYg=="),
                ("fooba", "Zm9vYmE="),
                ("foobar", "Zm9vYmFy"),
            ] {
                assert_eq!(encode(plain.as_bytes()), coded);
                assert_eq!(decode(coded).unwrap(), plain.as_bytes());
            }
            let all: Vec<u8> = (0..=255).collect();
            assert_eq!(decode(&encode(&all)).unwrap(), all);
        }

        #[test]
        fn garbage_is_not_decoded() {
            for bad in ["Zg=", "Z!==", "Zg==Zg==", "=Zm9", "Zm9v\n"] {
                assert_eq!(decode(bad), None, "{bad}");
            }
        }
    }
}
