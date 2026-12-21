//! What a peer's records do to the Attachment rows, against a real database file with the store
//! beside it. These apply a record straight to the table (no command takes one), so they stay in
//! the crate; the service and clean-up rules run through the commands in `src-tauri`
//! (`attachments_rules_tests.rs`, `attachments_cleanup_tests.rs`). Two rules that no command
//! reaches stay here too: what the removal guard is handed, and an owner's restore at another stamp.

use mnemora_core::attach::{self, StagedFile};
use mnemora_core::changelog::ChangeOp;
use mnemora_core::db::{self, migrate};
use mnemora_core::module::CoreModule;
use mnemora_core::settings::SettingsRegistry;
use mnemora_core::syncable::RemoteChange;
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::{AttachmentsModule, Store, service, sync};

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

    fn log(&self, id: &str) -> Vec<String> {
        mnemora_core::changelog::read(&self.conn, "attachment", id)
            .unwrap()
            .into_iter()
            .map(|r| r.op)
            .collect()
    }
}

/// The live file names of a Comment, in order.
fn names(f: &Fixture, owner: &str) -> Vec<String> {
    service::list(&f.conn, attach::COMMENT, &[owner.to_owned()])
        .unwrap()
        .into_iter()
        .map(|a| a.name)
        .collect()
}

#[test]
fn a_guard_that_refuses_undoes_the_removal_and_is_told_how_many_files_are_left() {
    let mut f = fixture();
    let made = f.attach("c1", &[f.file("a", b"a")]);
    let refuse = |_: &Connection, kind: &str, owner: &str, left: u32| {
        assert_eq!((kind, owner, left), (attach::COMMENT, "c1", 0));
        Err(mnemora_core::error::AppError::new(
            mnemora_core::error::ErrorCode::Validation,
            "needs a file",
        ))
    };
    assert!(service::remove(&mut f.conn, &made[0].id, &refuse).is_err());
    assert_eq!(names(&f, "c1"), ["a"]);
    assert_eq!(f.log(&made[0].id), ["create"], "nothing was logged");
}

#[test]
fn an_owners_restore_brings_back_only_what_its_own_delete_took() {
    let mut f = fixture();
    let files = [f.file("a", b"a"), f.file("b", b"b")];
    let made = f.attach("c1", &files);
    service::remove(&mut f.conn, &made[0].id, &|_, _, _, _| Ok(())).unwrap();
    let owners = vec!["c1".to_owned()];
    attach::delete_owned(&f.conn, attach::COMMENT, &owners, 5_000).unwrap();
    // A restore at any other stamp finds nothing of that delete.
    attach::restore_owned(&f.conn, attach::COMMENT, &owners, 1, 6_000).unwrap();
    assert!(names(&f, "c1").is_empty());
    attach::restore_owned(&f.conn, attach::COMMENT, &owners, 5_000, 7_000).unwrap();
    assert_eq!(names(&f, "c1"), ["b"]);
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
