//! Freeing files nothing refers to (ADR 0030), run the way the app runs it: at start-up, through
//! the Attachments Module's start-up work. The clock is the real one, so a test ages what it
//! looks at (a row's `deleted_at`, a file's modified time) instead of moving the clock.

use std::time::{Duration, SystemTime};

use mnemora_attachments::{AttachmentsModule, Store};
use mnemora_core::util::now_ms;
use serde_json::{Value, json};

use crate::ai_tools_tests::seed_task;
use crate::attachments_tests::{comment_with, files_of, import, png};
use crate::test_support::TestApp;

const DAY_MS: i64 = 86_400_000;
const GRACE_MS: i64 = 30 * DAY_MS;
const MINUTE_MS: i64 = 60_000;

fn start(app: &TestApp) {
    app.run_startup(&AttachmentsModule::new());
}

fn has(app: &TestApp, sha: &Value) -> bool {
    app.with_db(|c| Store::beside(c).unwrap().has(sha.as_str().unwrap()))
}

fn has_thumb(app: &TestApp, sha: &Value) -> bool {
    app.with_db(|c| Store::beside(c).unwrap().has_thumb(sha.as_str().unwrap()))
}

fn remove(app: &TestApp, id: &Value) {
    app.invoke::<Value>("attachment_remove", json!({ "id": id }))
        .unwrap();
}

/// Makes a removed row look as if it was removed `ago_ms` ago.
fn removed_ago(app: &TestApp, id: &Value, ago_ms: i64) {
    app.with_db(|c| {
        c.execute(
            &format!(
                "UPDATE attachments SET deleted_at = {} WHERE id = ?1",
                now_ms() - ago_ms
            ),
            [id.as_str().unwrap()],
        )
        .unwrap();
    });
}

/// Makes a file on disk look `ago_ms` old.
fn aged(path: &std::path::Path, ago_ms: i64) {
    let then = SystemTime::now() - Duration::from_millis(u64::try_from(ago_ms).unwrap());
    std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(then)
        .unwrap();
}

fn blob_path(app: &TestApp, sha: &Value) -> std::path::PathBuf {
    app.with_db(|c| {
        Store::beside(c)
            .unwrap()
            .blob_path(sha.as_str().unwrap())
            .unwrap()
    })
}

fn store_dir(app: &TestApp) -> std::path::PathBuf {
    app.with_db(|c| Store::beside(c).unwrap().dir().to_path_buf())
}

#[test]
fn files_are_freed_after_thirty_days_without_a_live_reference_and_not_before() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let (kept, dropped, shared) = (
        import(&app, "k", "kept"),
        import(&app, "d", "dropped"),
        import(&app, "s", "shared"),
    );
    let one = comment_with(
        &app,
        &task,
        "one",
        &[kept.clone(), dropped.clone(), shared.clone()],
    )
    .unwrap();
    let two = comment_with(&app, &task, "two", std::slice::from_ref(&shared)).unwrap();
    let m = files_of(&app, "comment", &one["id"]);
    remove(&app, &m[1]["id"]);
    remove(&app, &m[2]["id"]);

    // Inside the grace nothing goes.
    removed_ago(&app, &m[1]["id"], GRACE_MS - MINUTE_MS);
    start(&app);
    assert!(has(&app, &dropped["sha256"]));
    // Past it, only what no live row names goes (the shared file is still on the other Comment).
    removed_ago(&app, &m[1]["id"], GRACE_MS + MINUTE_MS);
    removed_ago(&app, &m[2]["id"], GRACE_MS + MINUTE_MS);
    start(&app);
    assert!(has(&app, &kept["sha256"]) && has(&app, &shared["sha256"]));
    assert!(!has(&app, &dropped["sha256"]));
    // Once the last row goes, the shared file follows after its own 30 days.
    let last = files_of(&app, "comment", &two["id"])[0]["id"].clone();
    remove(&app, &last);
    removed_ago(&app, &last, GRACE_MS - MINUTE_MS);
    start(&app);
    assert!(has(&app, &shared["sha256"]));
    // A restored row protects its file again.
    app.invoke::<Value>("attachment_restore", json!({ "id": last }))
        .unwrap();
    start(&app);
    assert!(has(&app, &shared["sha256"]));
    remove(&app, &last);
    removed_ago(&app, &last, GRACE_MS + MINUTE_MS);
    start(&app);
    assert!(!has(&app, &shared["sha256"]));
}

#[test]
fn a_staged_file_nothing_attached_goes_after_thirty_days_and_a_thumbnail_goes_with_its_file() {
    let app = TestApp::new();
    let staged = app.import_bytes("p.png", None, png()).unwrap();
    assert_eq!(staged["thumb"], true);
    let sha = &staged["sha256"];
    start(&app);
    assert!(has(&app, sha));
    aged(&blob_path(&app, sha), GRACE_MS - MINUTE_MS);
    start(&app);
    assert!(has(&app, sha));
    aged(&blob_path(&app, sha), GRACE_MS + MINUTE_MS);
    start(&app);
    assert!(!has(&app, sha) && !has_thumb(&app, sha));
}

#[test]
fn half_written_imports_are_swept_after_a_day() {
    let app = TestApp::new();
    let staging = mnemora_core::paths::staging_dir(&store_dir(&app));
    std::fs::create_dir_all(&staging).unwrap();
    let part = staging.join("x.part");
    std::fs::write(&part, b"half").unwrap();
    start(&app);
    assert!(part.exists());
    aged(&part, 2 * DAY_MS);
    start(&app);
    assert!(!part.exists());
}

#[test]
fn an_undo_after_the_file_was_freed_keeps_the_row_without_its_file_and_asks_for_it() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let staged = import(&app, "plan.txt", "the plan");
    let made = comment_with(&app, &task, "words", std::slice::from_ref(&staged)).unwrap();
    let file = files_of(&app, "comment", &made["id"])[0]["id"].clone();
    remove(&app, &file);
    removed_ago(&app, &file, GRACE_MS + MINUTE_MS);
    start(&app);
    assert!(!has(&app, &staged["sha256"]));

    // The row comes back, and says its file is not here.
    let back: Value = app
        .invoke("attachment_restore", json!({ "id": file }))
        .unwrap();
    assert_eq!(back["file_present"], false);
    // So this device wants it from a peer, through the want list.
    let sha = staged["sha256"].as_str().unwrap().to_owned();
    let wanted =
        || app.with_db(|c| mnemora_attachments::wanted(c, &Store::beside(c).unwrap()).unwrap());
    assert_eq!(wanted(), [sha.as_str()]);
    // When a copy arrives the row is whole again.
    import(&app, "plan.txt", "the plan");
    assert!(wanted().is_empty());
    assert_eq!(
        files_of(&app, "comment", &made["id"])[0]["file_present"],
        true
    );
}

#[test]
fn temp_copies_for_the_system_are_swept_after_a_day_with_their_folders() {
    let app = TestApp::new();
    let temp = mnemora_core::paths::temp_dir(&store_dir(&app));
    let pasted = temp.join("paste").join("123");
    let opened = temp.join("open").join("abcd");
    std::fs::create_dir_all(&pasted).unwrap();
    std::fs::create_dir_all(&opened).unwrap();
    std::fs::write(pasted.join("pasted.png"), b"png").unwrap();
    std::fs::write(opened.join("plan.pdf"), b"pdf").unwrap();
    start(&app);
    assert!(pasted.join("pasted.png").exists());
    aged(&pasted.join("pasted.png"), 2 * DAY_MS);
    aged(&opened.join("plan.pdf"), 2 * DAY_MS);
    start(&app);
    assert!(!pasted.exists() && !opened.exists(), "empty folders go too");
    assert!(temp.exists(), "the temp root stays");
}
