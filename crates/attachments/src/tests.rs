//! Service, sync and clean-up behaviour against a real database file with the store beside it.

use mnemora_core::attach::{self, StagedFile};
use mnemora_core::changelog::ChangeOp;
use mnemora_core::db::{self, migrate};
use mnemora_core::module::CoreModule;
use mnemora_core::settings::SettingsRegistry;
use mnemora_core::syncable::RemoteChange;
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::gc::{self, GRACE_MS};
use crate::{AttachmentsModule, Store, row, service, sync};

struct Fixture {
    conn: Connection,
    store: Store,
    _dir: tempfile::TempDir,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = db::open(&dir.path().join("mnemora.db")).unwrap();
    migrate::run(
        &mut conn,
        &[&CoreModule, &AttachmentsModule::new()],
        &dir.path().join("backups"),
    )
    .unwrap();
    let store = Store::beside(&conn).unwrap();
    Fixture {
        conn,
        store,
        _dir: dir,
    }
}

impl Fixture {
    fn file(&self, name: &str, bytes: &[u8]) -> StagedFile {
        self.store.import_bytes(name, None, bytes).unwrap()
    }

    fn attach(&mut self, owner: &str, files: &[StagedFile]) -> Vec<crate::Attachment> {
        service::attach_files(&mut self.conn, attach::COMMENT, owner, "task-1", files).unwrap()
    }

    fn names(&self, owner: &str) -> Vec<String> {
        service::list(&self.conn, attach::COMMENT, &[owner.to_owned()])
            .unwrap()
            .into_iter()
            .map(|a| a.name)
            .collect()
    }

    fn log(&self, id: &str) -> Vec<String> {
        mnemora_core::changelog::read(&self.conn, "attachment", id)
            .unwrap()
            .into_iter()
            .map(|r| r.op)
            .collect()
    }
}

#[test]
fn files_attach_in_order_with_their_size_read_from_the_store_and_each_is_logged() {
    let mut f = fixture();
    let (a, b) = (f.file("a.txt", b"aaaa"), f.file("b.txt", b"bb"));
    // The size the screen claims is not trusted.
    let lying = StagedFile {
        size: 1,
        ..a.clone()
    };
    let made = f.attach("c1", &[lying, b]);
    assert_eq!(
        made.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(),
        ["a.txt", "b.txt"]
    );
    assert_eq!(made[0].size, 4);
    assert!(made[0].sort_key < made[1].sort_key);
    assert!(made.iter().all(|m| m.file_present && !m.thumb_present));
    assert_eq!(f.log(&made[0].id), ["create"]);
    assert_eq!(f.names("c1"), ["a.txt", "b.txt"]);
    // A later one goes after.
    let c = f.file("c.txt", b"c");
    f.attach("c1", &[c]);
    assert_eq!(f.names("c1"), ["a.txt", "b.txt", "c.txt"]);
}

#[test]
fn a_file_that_is_not_in_the_store_cannot_be_attached_and_nothing_is_half_made() {
    let mut f = fixture();
    let ok = f.file("ok.txt", b"ok");
    let ghost = StagedFile {
        sha256: "ab".repeat(32),
        name: "ghost".into(),
        ..ok.clone()
    };
    let err =
        service::attach_files(&mut f.conn, attach::COMMENT, "c1", "t", &[ok, ghost]).unwrap_err();
    assert_eq!(err.code, mnemora_core::error::ErrorCode::Validation);
    assert!(f.names("c1").is_empty(), "the whole call rolled back");
    let bad = StagedFile {
        sha256: "../../x".into(),
        ..f.file("o", b"o")
    };
    assert!(service::attach_files(&mut f.conn, attach::COMMENT, "c1", "t", &[bad]).is_err());
    let one = f.file("one", b"1");
    assert!(service::attach_files(&mut f.conn, "nonsense", "c1", "t", &[one]).is_err());
}

#[test]
fn removing_and_restoring_is_logged_and_keeps_the_place() {
    let mut f = fixture();
    let files: Vec<_> = ["a", "b", "c"]
        .iter()
        .map(|n| f.file(n, n.as_bytes()))
        .collect();
    let made = f.attach("c1", &files);
    service::remove(&mut f.conn, &made[1].id, &|_, _, _, _| Ok(())).unwrap();
    assert_eq!(f.names("c1"), ["a", "c"]);
    assert!(
        service::remove(&mut f.conn, &made[1].id, &|_, _, _, _| Ok(())).is_err(),
        "already removed"
    );
    service::restore(&mut f.conn, &made[1].id).unwrap();
    assert_eq!(f.names("c1"), ["a", "b", "c"]);
    assert_eq!(f.log(&made[1].id), ["create", "delete", "restore"]);
    assert!(
        service::restore(&mut f.conn, &made[1].id).is_err(),
        "not removed"
    );
}

#[test]
fn a_guard_that_refuses_undoes_the_removal() {
    let mut f = fixture();
    let made = f.attach("c1", &[f.file("a", b"a")]);
    let refuse = |_: &Connection, _: &str, _: &str, left: u32| {
        assert_eq!(left, 0);
        Err(mnemora_core::error::AppError::new(
            mnemora_core::error::ErrorCode::Validation,
            "needs a file",
        ))
    };
    assert!(service::remove(&mut f.conn, &made[0].id, &refuse).is_err());
    assert_eq!(f.names("c1"), ["a"]);
}

#[test]
fn reordering_moves_one_row_and_names_its_place() {
    let mut f = fixture();
    let files: Vec<_> = ["a", "b", "c"]
        .iter()
        .map(|n| f.file(n, n.as_bytes()))
        .collect();
    let m = f.attach("c1", &files);
    service::reorder(&mut f.conn, &m[2].id, None).unwrap();
    assert_eq!(f.names("c1"), ["c", "a", "b"]);
    service::reorder(&mut f.conn, &m[2].id, Some(&m[0].id)).unwrap();
    assert_eq!(f.names("c1"), ["a", "c", "b"]);
    assert_eq!(f.log(&m[0].id), ["create"], "the others are not rewritten");
    assert!(service::reorder(&mut f.conn, &m[2].id, Some(&m[2].id)).is_err());
}

#[test]
fn many_owners_are_listed_in_one_query_and_only_live_files_of_the_kind_show() {
    let mut f = fixture();
    let (a, b) = (f.file("a", b"a"), f.file("b", b"b"));
    f.attach("c1", std::slice::from_ref(&a));
    f.attach("c2", &[a.clone(), b.clone()]);
    service::attach_files(&mut f.conn, attach::ENTRY, "c2", "c2", &[b]).unwrap();
    f.attach("c3", &[a]);
    let ids = vec!["c1".to_owned(), "c2".to_owned()];
    let listed = service::list(&f.conn, attach::COMMENT, &ids).unwrap();
    let pairs: Vec<_> = listed
        .iter()
        .map(|x| (x.owner_id.as_str(), x.name.as_str()))
        .collect();
    assert_eq!(pairs, [("c1", "a"), ("c2", "a"), ("c2", "b")]);
    assert!(
        service::list(&f.conn, attach::COMMENT, &[])
            .unwrap()
            .is_empty()
    );
}

#[test]
fn an_owners_delete_takes_its_files_and_its_undo_brings_back_only_those() {
    let mut f = fixture();
    let files: Vec<_> = ["a", "b", "c"]
        .iter()
        .map(|n| f.file(n, n.as_bytes()))
        .collect();
    let m = f.attach("c1", &files);
    service::remove(&mut f.conn, &m[0].id, &|_, _, _, _| Ok(())).unwrap();
    let owners = vec!["c1".to_owned()];
    attach::delete_owned(&f.conn, attach::COMMENT, &owners, 5_000).unwrap();
    assert!(f.names("c1").is_empty());
    attach::restore_owned(&f.conn, attach::COMMENT, &owners, 5_000, 6_000).unwrap();
    assert_eq!(
        f.names("c1"),
        ["b", "c"],
        "the one removed on its own stays removed"
    );
    assert_eq!(f.log(&m[1].id), ["create", "delete", "restore"]);
    // Nothing deleted at another stamp comes back.
    attach::restore_owned(&f.conn, attach::COMMENT, &owners, 1, 7_000).unwrap();
    assert_eq!(f.names("c1"), ["b", "c"]);
}

#[test]
#[allow(clippy::many_single_char_names)] // a, b, c are three files
fn file_names_are_searchable_and_hits_name_their_owner_once() {
    let mut f = fixture();
    let a = f.file("Quarterly Report.pdf", b"x");
    let b = f.file("report-final.pdf", b"y");
    f.attach("c1", &[a, b]);
    let c = f.file("holiday.jpg", b"z");
    f.attach("c2", &[c]);
    let hits = service::owners_matching(&f.conn, attach::COMMENT, "\"report\"*").unwrap();
    assert_eq!(hits, [("c1".to_owned(), "Quarterly Report.pdf".to_owned())]);
    assert!(
        service::owners_matching(&f.conn, attach::ENTRY, "\"report\"*")
            .unwrap()
            .is_empty()
    );
    let m = service::list(&f.conn, attach::COMMENT, &["c1".to_owned()]).unwrap();
    service::remove(&mut f.conn, &m[0].id, &|_, _, _, _| Ok(())).unwrap();
    service::remove(&mut f.conn, &m[1].id, &|_, _, _, _| Ok(())).unwrap();
    assert!(
        service::owners_matching(&f.conn, attach::COMMENT, "\"report\"*")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn the_ai_is_told_names_and_types_never_contents() {
    let mut f = fixture();
    assert_eq!(
        attach::attached_line(&f.conn, attach::COMMENT, "c1").unwrap(),
        None
    );
    let files = [
        f.file("plan.pdf", b"%PDF-1"),
        f.file("a.png", b"not really"),
    ];
    f.attach("c1", &files);
    assert_eq!(
        attach::attached_line(&f.conn, attach::COMMENT, "c1")
            .unwrap()
            .as_deref(),
        Some("Attached: plan.pdf (application/pdf), a.png (image/png)")
    );
}

#[test]
fn files_are_freed_after_thirty_days_without_a_live_reference_and_not_before() {
    let mut f = fixture();
    let (kept, dropped, shared) = (
        f.file("k", b"kept"),
        f.file("d", b"dropped"),
        f.file("s", b"shared"),
    );
    let m = f.attach("c1", &[kept.clone(), dropped.clone(), shared.clone()]);
    let n = f.attach("c2", std::slice::from_ref(&shared));
    service::remove(&mut f.conn, &m[1].id, &|_, _, _, _| Ok(())).unwrap();
    service::remove(&mut f.conn, &m[2].id, &|_, _, _, _| Ok(())).unwrap();
    let removed_at = row::get_any(&f.conn, &m[1].id)
        .unwrap()
        .unwrap()
        .deleted_at
        .unwrap();

    // Inside the grace nothing goes; the stored time is the row's own.
    let early = gc::collect(&f.conn, &f.store, removed_at + GRACE_MS - 1).unwrap();
    assert_eq!(early.files, 0);
    // Past it, only what no live row names goes (the shared file is still on c2).
    let late = gc::collect(&f.conn, &f.store, removed_at + GRACE_MS + 60_000).unwrap();
    assert_eq!(late.files, 1);
    assert!(f.store.has(&kept.sha256) && f.store.has(&shared.sha256));
    assert!(!f.store.has(&dropped.sha256));
    // Once the last row goes, the shared file follows after its own 30 days.
    service::remove(&mut f.conn, &n[0].id, &|_, _, _, _| Ok(())).unwrap();
    let last = row::get_any(&f.conn, &n[0].id)
        .unwrap()
        .unwrap()
        .deleted_at
        .unwrap();
    assert_eq!(
        gc::collect(&f.conn, &f.store, last + GRACE_MS - 1)
            .unwrap()
            .files,
        0
    );
    // A restored row protects its file again.
    service::restore(&mut f.conn, &n[0].id).unwrap();
    assert_eq!(
        gc::collect(&f.conn, &f.store, last + 10 * GRACE_MS)
            .unwrap()
            .files,
        0
    );
    service::remove(&mut f.conn, &n[0].id, &|_, _, _, _| Ok(())).unwrap();
    let again = row::get_any(&f.conn, &n[0].id)
        .unwrap()
        .unwrap()
        .deleted_at
        .unwrap();
    assert_eq!(
        gc::collect(&f.conn, &f.store, again + GRACE_MS + 1)
            .unwrap()
            .files,
        1
    );
}

#[test]
fn a_staged_file_nothing_attached_goes_after_thirty_days_and_a_thumbnail_goes_with_its_file() {
    let f = fixture();
    let png = crate::thumb::fixtures::image_bytes(40, 40, image::ImageFormat::Png);
    let staged = f.file("p.png", &png);
    assert!(staged.thumb);
    let now = mnemora_core::util::now_ms();
    assert_eq!(gc::collect(&f.conn, &f.store, now).unwrap().files, 0);
    assert_eq!(
        gc::collect(&f.conn, &f.store, now + GRACE_MS - 60_000)
            .unwrap()
            .files,
        0
    );
    assert_eq!(
        gc::collect(&f.conn, &f.store, now + GRACE_MS + 60_000)
            .unwrap()
            .files,
        1
    );
    assert!(!f.store.has(&staged.sha256) && !f.store.has_thumb(&staged.sha256));
}

#[test]
fn half_written_imports_are_swept_after_a_day() {
    let f = fixture();
    let staging = mnemora_core::paths::staging_dir(f.store.dir());
    std::fs::create_dir_all(&staging).unwrap();
    std::fs::write(staging.join("x.part"), b"half").unwrap();
    let now = mnemora_core::util::now_ms();
    assert_eq!(gc::collect(&f.conn, &f.store, now).unwrap().partial, 0);
    assert_eq!(
        gc::collect(&f.conn, &f.store, now + 2 * 86_400_000)
            .unwrap()
            .partial,
        1
    );
}

#[test]
fn an_undo_after_the_file_was_freed_keeps_the_row_without_its_file_and_asks_for_it() {
    use mnemora_core::blobs::{BlobKind, BlobStore};
    let mut f = fixture();
    let staged = f.file("plan.txt", b"the plan");
    let made = f.attach("c1", std::slice::from_ref(&staged));
    service::remove(&mut f.conn, &made[0].id, &|_, _, _, _| Ok(())).unwrap();
    let removed_at = row::get_any(&f.conn, &made[0].id)
        .unwrap()
        .unwrap()
        .deleted_at
        .unwrap();
    gc::collect(&f.conn, &f.store, removed_at + GRACE_MS + 60_000).unwrap();
    assert!(!f.store.has(&staged.sha256));

    // The row comes back, and says its file is not here.
    let back = service::restore(&mut f.conn, &made[0].id).unwrap();
    assert!(!back.file_present);
    // So this device wants it from a peer, through the want list.
    let blobs = crate::blobs::FileBlobs(Store::new(f.store.dir()));
    assert_eq!(
        blobs.wanted(&f.conn, BlobKind::File).unwrap(),
        std::slice::from_ref(&staged.sha256)
    );
    // When a peer's copy arrives the row is whole again.
    blobs
        .receive(BlobKind::File, &staged.sha256, 0, b"the plan")
        .unwrap();
    blobs.finish(BlobKind::File, &staged.sha256).unwrap();
    assert!(blobs.wanted(&f.conn, BlobKind::File).unwrap().is_empty());
    let listed = service::list(&f.conn, attach::COMMENT, &["c1".to_owned()]).unwrap();
    assert!(listed[0].file_present);
}

#[test]
fn temp_copies_for_the_system_are_swept_after_a_day_with_their_folders() {
    let f = fixture();
    let temp = mnemora_core::paths::temp_dir(f.store.dir());
    let pasted = temp.join("paste").join("123");
    let opened = temp.join("open").join("abcd");
    std::fs::create_dir_all(&pasted).unwrap();
    std::fs::create_dir_all(&opened).unwrap();
    std::fs::write(pasted.join("pasted.png"), b"png").unwrap();
    std::fs::write(opened.join("plan.pdf"), b"pdf").unwrap();
    let now = mnemora_core::util::now_ms();
    assert_eq!(gc::collect(&f.conn, &f.store, now).unwrap().partial, 0);
    assert!(pasted.join("pasted.png").exists());
    let swept = gc::collect(&f.conn, &f.store, now + 2 * 86_400_000).unwrap();
    assert_eq!(swept.partial, 2);
    assert!(!pasted.exists() && !opened.exists(), "empty folders go too");
    assert!(temp.exists(), "the temp root stays");
}

fn receive(
    conn: &Connection,
    id: &str,
    op: ChangeOp,
    fields: &Value,
) -> mnemora_core::syncable::Applied {
    let settings = SettingsRegistry::new();
    let fields = fields.as_object().unwrap().clone();
    sync::apply(
        conn,
        &RemoteChange {
            entity: "attachment",
            entity_id: id,
            op,
            at: 1_000,
            fields: &fields,
            settings: &settings,
        },
    )
    .unwrap()
}

fn whole(sha: &str) -> Value {
    json!({
        "owner_kind": "comment", "owner_id": "c1", "item_id": "t1", "sha256": sha, "name": "x.png",
        "mime": "image/png", "size": 10, "width": 4, "height": 3, "sort_key": "V",
        "created_at": 1_000, "deleted_at": null,
    })
}

#[test]
fn a_row_is_made_from_its_first_record_and_later_values_win_per_field() {
    let f = fixture();
    let sha = "cd".repeat(32);
    let applied = receive(&f.conn, "a1", ChangeOp::Create, &whole(&sha));
    assert!(applied.changed);
    let got = service::get(&f.conn, "a1").unwrap().unwrap();
    assert_eq!(
        (got.name.as_str(), got.size, got.width, got.file_present),
        ("x.png", 10, Some(4), false)
    );
    receive(
        &f.conn,
        "a1",
        ChangeOp::Update,
        &json!({"name": "renamed.png", "sort_key": "W"}),
    );
    receive(
        &f.conn,
        "a1",
        ChangeOp::Delete,
        &json!({"deleted_at": 5_000}),
    );
    assert!(
        service::list(&f.conn, attach::COMMENT, &["c1".to_owned()])
            .unwrap()
            .is_empty()
    );
    receive(
        &f.conn,
        "a1",
        ChangeOp::Restore,
        &json!({"deleted_at": null}),
    );
    let got = service::list(&f.conn, attach::COMMENT, &["c1".to_owned()]).unwrap();
    assert_eq!(
        (got[0].name.as_str(), got[0].sort_key.as_str()),
        ("renamed.png", "W")
    );
}

#[test]
fn what_a_peer_sends_is_checked_and_a_record_without_its_creation_is_kept_for_relay_only() {
    let f = fixture();
    let sha = "cd".repeat(32);
    for bad in [
        json!({"owner_kind": "nonsense"}),
        json!({"sha256": "../../etc/passwd"}),
        json!({"size": 26 * 1024 * 1024}),
        json!({"name": "  "}),
    ] {
        let mut fields = whole(&sha);
        fields
            .as_object_mut()
            .unwrap()
            .extend(bad.as_object().unwrap().clone());
        let applied = receive(&f.conn, "bad", ChangeOp::Create, &fields);
        assert!(!applied.changed, "{bad}");
        assert!(service::get(&f.conn, "bad").unwrap().is_none(), "{bad}");
    }
    let applied = receive(&f.conn, "ghost", ChangeOp::Update, &json!({"name": "x"}));
    assert!(!applied.changed);
    assert!(service::get(&f.conn, "ghost").unwrap().is_none());
    // On a row that exists, a bad unit is skipped and the good ones stand.
    receive(&f.conn, "ok", ChangeOp::Create, &whole(&sha));
    receive(
        &f.conn,
        "ok",
        ChangeOp::Update,
        &json!({"sha256": "nope", "name": "good.png"}),
    );
    let got = service::get(&f.conn, "ok").unwrap().unwrap();
    assert_eq!(
        (got.name.as_str(), got.sha256.as_str()),
        ("good.png", sha.as_str())
    );
}

#[test]
fn a_row_whose_file_has_not_arrived_says_so_until_it_does() {
    let f = fixture();
    let staged = f.file("late.txt", b"late");
    receive(
        &f.conn,
        "a1",
        ChangeOp::Create,
        &json!({
            "owner_kind": "comment", "owner_id": "c1", "item_id": "t1", "sha256": "ab".repeat(32), "name": "late.txt",
            "mime": "text/plain", "size": 4, "width": null, "height": null, "sort_key": "V", "created_at": 1, "deleted_at": null,
        }),
    );
    assert!(!service::get(&f.conn, "a1").unwrap().unwrap().file_present);
    let _ = staged;
    f.store.adopt(&"ab".repeat(32), b"late").unwrap_err();
    let real = f.store.import_bytes("x", None, b"late").unwrap().sha256;
    receive(
        &f.conn,
        "a2",
        ChangeOp::Create,
        &json!({
            "owner_kind": "comment", "owner_id": "c1", "item_id": "t1", "sha256": real, "name": "late.txt",
            "mime": "text/plain", "size": 4, "width": null, "height": null, "sort_key": "W", "created_at": 1, "deleted_at": null,
        }),
    );
    assert!(service::get(&f.conn, "a2").unwrap().unwrap().file_present);
}

#[test]
fn rows_already_in_the_table_are_brought_into_the_log_once() {
    use mnemora_core::module::Module;
    let mut f = fixture();
    let made = f.attach("c1", &[f.file("a", b"a")]);
    f.conn
        .execute("DELETE FROM change_log WHERE entity = 'attachment'", [])
        .unwrap();
    let module = AttachmentsModule::new();
    module
        .backfill_log(&f.conn, &SettingsRegistry::new())
        .unwrap();
    assert_eq!(f.log(&made[0].id), ["create"]);
    module
        .backfill_log(&f.conn, &SettingsRegistry::new())
        .unwrap();
    assert_eq!(f.log(&made[0].id), ["create"], "idempotent");
}

#[test]
fn a_device_knows_which_files_it_has_and_which_its_rows_still_want() {
    let mut f = fixture();
    let png = crate::thumb::fixtures::image_bytes(40, 40, image::ImageFormat::Png);
    let here = f.file("here.png", &png);
    let kept = f.file("t.txt", b"text");
    f.attach("c1", &[here.clone(), kept.clone()]);
    // A row from another device names a file (and an image) that has not arrived.
    let far_sha = "cd".repeat(32);
    receive(&f.conn, "far", ChangeOp::Create, &whole(&far_sha));
    assert_eq!(crate::have(&f.store), {
        let mut v = vec![here.sha256.clone(), kept.sha256.clone()];
        v.sort();
        v
    });
    assert_eq!(
        crate::wanted(&f.conn, &f.store).unwrap(),
        std::slice::from_ref(&far_sha)
    );
    assert_eq!(
        crate::thumbs_wanted(&f.conn, &f.store).unwrap(),
        std::slice::from_ref(&far_sha)
    );
    // Its thumbnail arrives first, then the file.
    f.store
        .adopt_thumb(
            &far_sha,
            &crate::thumb::fixtures::image_bytes(8, 8, image::ImageFormat::Jpeg),
        )
        .unwrap();
    assert!(crate::thumbs_wanted(&f.conn, &f.store).unwrap().is_empty());
    assert_eq!(crate::wanted(&f.conn, &f.store).unwrap(), [far_sha]);
    // A removed row no longer wants anything.
    service::remove(&mut f.conn, "far", &|_, _, _, _| Ok(())).unwrap();
    assert!(crate::wanted(&f.conn, &f.store).unwrap().is_empty());
}
