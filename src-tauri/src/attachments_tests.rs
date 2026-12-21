//! Command-layer tests for Attachments (ADR 0009, 0030): files imported through the commands,
//! attached to Comments, Entries and Task notes in one transaction, deleted and brought back with
//! their owners, read by search, the AI and Activity, backed up, and synced.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};

use crate::ai_tools_tests::{seed_entry, seed_task, tool_results};
use crate::test_support::{Cluster, TestApp, history_rows};
use mnemora_harness::scripted::Reply;

/// A real 1x1 PNG, as a pasted screenshot would be.
pub(crate) fn png() -> Vec<u8> {
    vec![
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0xDA, 0x63, 0x64,
        0x60, 0xF8, 0x5F, 0x0F, 0x00, 0x02, 0x87, 0x01, 0x80, 0xEB, 0x47, 0xBA, 0x92, 0x00, 0x00,
        0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ]
}

pub(crate) fn import(app: &TestApp, name: &str, text: &str) -> Value {
    app.import_bytes(name, None, text.as_bytes().to_vec())
        .unwrap()
}

pub(crate) fn comment_with(
    app: &TestApp,
    task: &str,
    body: &str,
    files: &[Value],
) -> Result<Value, Value> {
    app.invoke(
        "todo_comment_add_with_files",
        json!({ "taskId": task, "body": body, "files": files }),
    )
}

pub(crate) fn files_of(app: &TestApp, kind: &str, owner: &Value) -> Vec<Value> {
    app.invoke(
        "attachment_list",
        json!({ "ownerKind": kind, "ownerIds": [owner] }),
    )
    .unwrap()
}

pub(crate) fn names_of(app: &TestApp, kind: &str, owner: &Value) -> Vec<String> {
    files_of(app, kind, owner)
        .iter()
        .map(|f| f["name"].as_str().unwrap().to_owned())
        .collect()
}

pub(crate) fn entry_with(app: &TestApp, text: &str, files: &[Value]) -> Result<Value, Value> {
    app.invoke(
        "journal_entry_create_with_files",
        json!({ "entry": {
            "page_date": "2026-10-22", "text": text, "written_tz": "UTC",
            "written_offset_min": 0, "session_id": "s",
        }, "files": files, "source": null }),
    )
}

#[test]
fn an_import_returns_a_staged_file_stores_it_once_and_refuses_what_is_too_big() {
    let app = TestApp::new();
    let staged = import(&app, "note.txt", "hello");
    assert_eq!(
        staged["sha256"],
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    );
    assert_eq!(
        (staged["mime"].as_str(), staged["size"].as_u64()),
        (Some("text/plain"), Some(5))
    );
    assert_eq!(
        import(&app, "other.md", "hello")["sha256"],
        staged["sha256"]
    );
    assert_eq!(
        app.invoke::<Option<String>>("attachment_path", json!({ "sha": staged["sha256"] }))
            .unwrap()
            .map(|p| std::fs::read(p).unwrap()),
        Some(b"hello".to_vec())
    );

    let image: Value = app
        .import_bytes("shot.png", Some("image/png"), png())
        .unwrap();
    assert_eq!(
        (
            image["width"].as_u64(),
            image["height"].as_u64(),
            image["thumb"].as_bool()
        ),
        (Some(1), Some(1), Some(true))
    );

    // A file on disk goes the same way; one over 25 MB is a typed validation error.
    let dir = tempfile::tempdir().unwrap();
    let ok = dir.path().join("a.txt");
    std::fs::write(&ok, "hello").unwrap();
    let again: Value = app
        .invoke(
            "attachment_import_path",
            json!({ "path": ok.display().to_string() }),
        )
        .unwrap();
    assert_eq!(
        (again["sha256"].clone(), again["name"].as_str()),
        (staged["sha256"].clone(), Some("a.txt"))
    );
    let big = dir.path().join("big.bin");
    std::fs::write(&big, vec![1_u8; 25 * 1024 * 1024 + 1]).unwrap();
    let err = app
        .invoke::<Value>(
            "attachment_import_path",
            json!({ "path": big.display().to_string() }),
        )
        .unwrap_err();
    assert_eq!(
        (err["code"].as_str(), err["details"].as_str()),
        (Some("validation"), Some("too_large"))
    );
}

fn import_path_err(app: &TestApp, path: &std::path::Path) -> Value {
    app.invoke::<Value>(
        "attachment_import_path",
        json!({ "path": path.display().to_string() }),
    )
    .unwrap_err()
}

fn data_dir_of(app: &TestApp) -> std::path::PathBuf {
    let info: Value = app.invoke("app_info", json!({})).unwrap();
    let dir = std::path::PathBuf::from(info["data_dir"].as_str().unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_path_import_takes_only_regular_files_outside_the_apps_own_folders() {
    let app = TestApp::new();
    let data = data_dir_of(&app);
    let outside = tempfile::tempdir().unwrap();

    // A folder is not a file.
    assert_eq!(import_path_err(&app, outside.path())["code"], "validation");

    // The database, a backup and a file in the config folder are the app's own.
    let db = data.join("mnemora.db");
    std::fs::write(&db, "database").unwrap();
    assert_eq!(import_path_err(&app, &db)["code"], "validation");
    let backups = data.join("backups");
    std::fs::create_dir_all(&backups).unwrap();
    std::fs::write(backups.join("b.db"), "backup").unwrap();
    assert_eq!(
        import_path_err(&app, &backups.join("b.db"))["code"],
        "validation"
    );
    let info: Value = app.invoke("app_info", json!({})).unwrap();
    let logs = std::path::PathBuf::from(info["log_dir"].as_str().unwrap());
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(logs.join("a.log"), "log").unwrap();
    assert_eq!(
        import_path_err(&app, &logs.join("a.log"))["code"],
        "validation"
    );

    // A link that leads there is no way around it.
    #[cfg(unix)]
    {
        let link = outside.path().join("innocent.txt");
        std::os::unix::fs::symlink(&db, &link).unwrap();
        assert_eq!(import_path_err(&app, &link)["code"], "validation");
    }

    // A file the person has, even through a link, and the app's own temp copies are fine.
    let plain = outside.path().join("plain.txt");
    std::fs::write(&plain, "hello").unwrap();
    #[cfg(unix)]
    {
        let link = outside.path().join("link.txt");
        std::os::unix::fs::symlink(&plain, &link).unwrap();
        let staged: Value = app
            .invoke(
                "attachment_import_path",
                json!({ "path": link.display().to_string() }),
            )
            .unwrap();
        assert_eq!(staged["name"], "link.txt");
    }
    let temp = mnemora_core::paths::temp_dir(&data.join(mnemora_core::paths::ATTACHMENTS_DIR))
        .join("paste");
    std::fs::create_dir_all(&temp).unwrap();
    std::fs::write(temp.join("pasted.png"), png()).unwrap();
    let staged: Value = app
        .invoke(
            "attachment_import_path",
            json!({ "path": temp.join("pasted.png").display().to_string() }),
        )
        .unwrap();
    assert_eq!(staged["name"], "pasted.png");
}

#[test]
fn a_comment_is_valid_with_files_and_no_text_and_made_in_one_transaction() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan trip", None);
    // Neither text nor a file is still refused.
    let err = comment_with(&app, &task, "  ", &[]).unwrap_err();
    assert_eq!(err["code"], "validation");
    let (a, b) = (import(&app, "a.txt", "aaa"), import(&app, "b.txt", "bbb"));
    let made = comment_with(&app, &task, "", &[a.clone(), b.clone()]).unwrap();
    assert_eq!(made["body"], "");
    assert_eq!(names_of(&app, "comment", &made["id"]), ["a.txt", "b.txt"]);

    // A file that is not in the store makes nothing: no Comment, no half-attached files.
    let ghost = json!({ "sha256": "ab".repeat(32), "name": "ghost.txt", "mime": "text/plain",
        "size": 3, "width": null, "height": null, "thumb": false });
    assert!(comment_with(&app, &task, "with a ghost", &[a, ghost]).is_err());
    let comments: Vec<Value> = app
        .invoke("todo_comments", json!({ "taskId": task }))
        .unwrap();
    assert_eq!(comments.len(), 1);
}

#[test]
fn editing_a_comment_adds_and_removes_files_and_text_may_only_go_blank_with_a_file_left() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let a = import(&app, "a.txt", "aaa");
    let made = comment_with(&app, &task, "see this", &[a]).unwrap();
    let id = made["id"].clone();
    let first = files_of(&app, "comment", &id)[0]["id"].clone();
    let edit = |body: &str, add: &[Value], remove: &[Value]| {
        app.invoke::<Value>(
            "todo_comment_edit_with_files",
            json!({ "id": id, "body": body, "add": add, "remove": remove }),
        )
    };
    // Blank text with its only file removed would leave nothing: refused, and nothing changes.
    assert_eq!(
        edit("", &[], std::slice::from_ref(&first)).unwrap_err()["code"],
        "validation"
    );
    assert_eq!(names_of(&app, "comment", &id), ["a.txt"]);
    // Replace the file and clear the text in one go.
    let b = import(&app, "b.txt", "bbb");
    let edited = edit("", &[b], &[first]).unwrap();
    assert_eq!(
        (edited["body"].as_str(), edited["edited"].as_bool()),
        (Some(""), Some(true))
    );
    assert_eq!(names_of(&app, "comment", &id), ["b.txt"]);
    // The last file of a text-less Comment cannot be removed on its own either.
    let last = files_of(&app, "comment", &id)[0]["id"].clone();
    let err = app
        .invoke::<Value>("attachment_remove", json!({ "id": last }))
        .unwrap_err();
    assert_eq!(err["code"], "validation");
    assert_eq!(names_of(&app, "comment", &id), ["b.txt"]);
    // Adding only a file does not mark the Comment edited.
    let text_only = comment_with(&app, &task, "words", &[]).unwrap();
    let c = import(&app, "c.txt", "ccc");
    let after: Value = app
        .invoke(
            "todo_comment_edit_with_files",
            json!({ "id": text_only["id"], "body": "words", "add": [c], "remove": [] }),
        )
        .unwrap();
    assert_eq!(after["edited"], false);
    assert_eq!(names_of(&app, "comment", &text_only["id"]), ["c.txt"]);
}

#[test]
fn a_comment_delete_takes_its_files_and_its_undo_brings_back_only_those() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let (a, b) = (import(&app, "a.txt", "aaa"), import(&app, "b.txt", "bbb"));
    let made = comment_with(&app, &task, "words", &[a, b]).unwrap();
    let id = made["id"].clone();
    let files = files_of(&app, "comment", &id);
    app.invoke::<Value>("attachment_remove", json!({ "id": files[0]["id"] }))
        .unwrap();
    app.invoke::<()>("todo_comment_delete", json!({ "id": id }))
        .unwrap();
    assert!(names_of(&app, "comment", &id).is_empty());
    app.invoke::<Value>("todo_comment_restore", json!({ "id": id, "undo": true }))
        .unwrap();
    assert_eq!(
        names_of(&app, "comment", &id),
        ["b.txt"],
        "the one removed earlier stays removed"
    );
}

#[test]
fn a_task_delete_takes_the_notes_files_and_comment_files_of_the_whole_tree_and_undo_returns_them() {
    let app = TestApp::new();
    let parent = seed_task(&app, "Parent", None);
    let child: Value = app
        .invoke(
            "todo_task_create",
            json!({ "title": "Child", "list_id": null, "when": null, "details": null }),
        )
        .unwrap();
    app.invoke::<Value>(
        "todo_task_reparent",
        json!({ "id": child["id"], "parentId": parent, "before": null, "after": null, "undo": null }),
    )
    .unwrap();
    let note = import(&app, "notes.txt", "n");
    let on_comment = import(&app, "c.txt", "c");
    app.invoke::<()>(
        "todo_task_change_notes_files",
        json!({ "taskId": parent, "add": [note], "remove": [] }),
    )
    .unwrap();
    let c = comment_with(&app, child["id"].as_str().unwrap(), "hi", &[on_comment]).unwrap();
    assert_eq!(names_of(&app, "task_notes", &json!(parent)), ["notes.txt"]);

    app.invoke::<()>("todo_task_delete", json!({ "id": parent }))
        .unwrap();
    assert!(names_of(&app, "task_notes", &json!(parent)).is_empty());
    assert!(names_of(&app, "comment", &c["id"]).is_empty());
    app.invoke::<Value>("todo_task_restore", json!({ "id": parent, "undo": true }))
        .unwrap();
    assert_eq!(names_of(&app, "task_notes", &json!(parent)), ["notes.txt"]);
    assert_eq!(names_of(&app, "comment", &c["id"]), ["c.txt"]);
}

#[test]
fn an_entry_is_valid_with_files_and_no_text_and_its_files_follow_its_delete_and_restore() {
    let app = TestApp::new();
    assert_eq!(
        entry_with(&app, " ", &[]).unwrap_err()["code"],
        "validation"
    );
    let a = import(&app, "photo.png", "x");
    let entry = entry_with(&app, "", &[a]).unwrap();
    let id = entry["id"].clone();
    assert_eq!(names_of(&app, "entry", &id), ["photo.png"]);
    // Text may be blank only while a file remains.
    let update = |text: &str, add: &[Value], remove: &[Value]| {
        app.invoke::<Value>(
            "journal_entry_update_with_files",
            json!({ "id": id, "text": text, "sessionId": "s2", "add": add, "remove": remove }),
        )
    };
    assert!(update("now with words", &[], &[]).is_ok());
    let file = files_of(&app, "entry", &id)[0]["id"].clone();
    assert!(
        update("", &[], std::slice::from_ref(&file)).is_err(),
        "blank and no file"
    );
    assert!(update("kept words", &[], &[file]).is_ok());
    assert!(names_of(&app, "entry", &id).is_empty());
    let b = import(&app, "b.txt", "bb");
    assert!(update("kept words", &[b], &[]).is_ok());

    app.invoke::<()>("journal_entry_delete", json!({ "id": id }))
        .unwrap();
    assert!(names_of(&app, "entry", &id).is_empty());
    app.invoke::<Value>("journal_entry_restore", json!({ "id": id }))
        .unwrap();
    assert_eq!(names_of(&app, "entry", &id), ["b.txt"]);
}

#[test]
fn files_reorder_and_one_query_lists_many_owners() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let files = [
        import(&app, "a", "1"),
        import(&app, "b", "2"),
        import(&app, "c", "3"),
    ];
    let one = comment_with(&app, &task, "one", &files).unwrap();
    let two = comment_with(&app, &task, "two", &files[..1]).unwrap();
    let listed = files_of(&app, "comment", &one["id"]);
    app.invoke::<Value>(
        "attachment_reorder",
        json!({ "id": listed[2]["id"], "after": null }),
    )
    .unwrap();
    assert_eq!(names_of(&app, "comment", &one["id"]), ["c", "a", "b"]);
    let both: Vec<Value> = app
        .invoke(
            "attachment_list",
            json!({ "ownerKind": "comment", "ownerIds": [one["id"], two["id"]] }),
        )
        .unwrap();
    assert_eq!(both.len(), 4);
    assert!(both.iter().all(|f| f["file_present"] == true));
    assert!(
        app.invoke::<Vec<Value>>(
            "attachment_list",
            json!({ "ownerKind": "bogus", "ownerIds": ["x"] })
        )
        .is_err()
    );
}

#[test]
fn attached_and_removed_are_history_rows_each_with_an_undo() {
    let app = TestApp::new();
    let task = json!(seed_task(&app, "Plan", None));
    let made = comment_with(
        &app,
        task.as_str().unwrap(),
        "words",
        &[import(&app, "photo.jpg", "p")],
    )
    .unwrap();
    let file = files_of(&app, "comment", &made["id"])[0]["id"].clone();
    app.invoke::<Value>("attachment_remove", json!({ "id": file }))
        .unwrap();
    let rows = history_rows(&app, "todo", "task", &task).unwrap();
    let lines: Vec<_> = rows
        .iter()
        .filter(|(k, _)| k.starts_with("attach"))
        .collect();
    assert_eq!(
        lines
            .iter()
            .map(|(k, l)| (k.as_str(), l.as_str()))
            .collect::<Vec<_>>(),
        [
            ("attachment_removed", "Removed photo.jpg"),
            ("attached", "Attached photo.jpg")
        ]
    );

    // Both rows are undoable; undoing the removal brings the file back as an Undo row.
    let page: Value = app
        .invoke(
            "activity_item",
            json!({ "item": { "module": "todo", "entity": "task", "id": task },
            "cursor": null, "limit": 50, "zone": "UTC" }),
        )
        .unwrap();
    let rows: Vec<&Value> = page["days"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|d| d["rows"].as_array().unwrap())
        .collect();
    let removed = rows
        .iter()
        .find(|r| r["kind"] == "attachment_removed")
        .unwrap();
    assert_eq!(removed["undoable"], true);
    app.invoke::<Value>("activity_undo", json!({ "record": removed["record"] }))
        .unwrap();
    assert_eq!(names_of(&app, "comment", &made["id"]), ["photo.jpg"]);
}

#[test]
fn deleting_a_comment_with_files_adds_no_noise_rows_for_them() {
    let app = TestApp::new();
    let task = json!(seed_task(&app, "Plan", None));
    let made = comment_with(
        &app,
        task.as_str().unwrap(),
        "words",
        &[import(&app, "p.jpg", "p")],
    )
    .unwrap();
    app.invoke::<()>("todo_comment_delete", json!({ "id": made["id"] }))
        .unwrap();
    app.invoke::<Value>(
        "todo_comment_restore",
        json!({ "id": made["id"], "undo": false }),
    )
    .unwrap();
    let kinds: Vec<String> = history_rows(&app, "todo", "task", &task)
        .unwrap()
        .into_iter()
        .map(|(k, _)| k)
        .filter(|k| k.starts_with("attach"))
        .collect();
    assert_eq!(kinds, ["attached"], "only the attaching shows");
}

#[test]
fn an_entrys_files_show_in_its_history_too() {
    let app = TestApp::new();
    let entry = entry_with(&app, "x", &[import(&app, "r.pdf", "%PDF-")]).unwrap();
    let rows = history_rows(&app, "journal", "entry", &entry["id"]).unwrap();
    assert!(
        rows.contains(&("attached".to_owned(), "Attached r.pdf".to_owned())),
        "{rows:?}"
    );
}

#[test]
fn file_names_are_found_by_search_and_the_hit_names_the_owner() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan trip", None);
    comment_with(
        &app,
        &task,
        "booked",
        &[import(&app, "Itinerary final.pdf", "i")],
    )
    .unwrap();
    seed_task(&app, "Other", None);
    let hits: Value = app
        .invoke("todo_search", json!({ "query": "itinerary" }))
        .unwrap();
    let exact = hits["exact"].as_array().unwrap();
    assert_eq!(exact.len(), 1);
    assert_eq!(exact[0]["task"]["id"], json!(task));
    assert_eq!(exact[0]["snippet_source"], "attachment");
    let shown: String = exact[0]["snippet"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["text"].as_str().unwrap())
        .collect();
    assert_eq!(shown, "Itinerary final.pdf");

    let entry = entry_with(
        &app,
        "a quiet day",
        &[import(&app, "Receipt scan.png", "r")],
    )
    .unwrap();
    seed_entry(&app, "2026-10-22", "unrelated");
    let found: Value = app
        .invoke(
            "journal_search",
            json!({ "query": "receipt", "from": null, "to": null }),
        )
        .unwrap();
    assert_eq!(found["exact"].as_array().unwrap().len(), 1);
    assert_eq!(found["exact"][0]["id"], entry["id"]);
    // A removed file is no longer a way to find its owner.
    let file = files_of(&app, "entry", &entry["id"])[0]["id"].clone();
    app.invoke::<Value>("attachment_remove", json!({ "id": file }))
        .unwrap();
    let found: Value = app
        .invoke(
            "journal_search",
            json!({ "query": "receipt", "from": null, "to": null }),
        )
        .unwrap();
    assert!(found["exact"].as_array().unwrap().is_empty());
}

#[test]
fn the_ai_is_told_a_file_is_attached_but_never_what_is_in_it() {
    let app = TestApp::new();
    let task = seed_task(&app, "Renew passport", None);
    comment_with(
        &app,
        &task,
        "photos",
        &[import(&app, "passport.pdf", "%PDF-SECRET-CONTENT")],
    )
    .unwrap();
    let plain = seed_task(&app, "Buy milk", None);
    comment_with(&app, &plain, "just words", &[]).unwrap();
    let entry = seed_entry(&app, "2026-10-22", "Went out.");
    app.invoke::<Value>(
        "journal_entry_update_with_files",
        json!({ "id": entry, "text": "Went out.", "sessionId": "s",
            "add": [import(&app, "map.png", "SECRET-MAP")], "remove": [] }),
    )
    .unwrap();
    let results = tool_results(
        &app,
        vec![
            Reply::calls(&[(
                "todo_read",
                &format!(r#"{{"id":"{plain}","comments":true}}"#),
            )]),
            Reply::calls(&[(
                "todo_read",
                &format!(r#"{{"id":"{task}","comments":true}}"#),
            )]),
            Reply::calls(&[("journal_read", &format!(r#"{{"id":"{entry}"}}"#))]),
            Reply::text(&["Done."]),
        ],
    );
    // A Comment with no files has no such line.
    assert!(
        results[0].contains("just words") && !results[0].contains("Attached"),
        "{}",
        results[0]
    );
    assert!(
        results[1].contains("Attached: passport.pdf (application/pdf)"),
        "{}",
        results[1]
    );
    assert!(
        results[2].contains("Attached: map.png (image/png)"),
        "{}",
        results[2]
    );
    assert!(!results.iter().any(|r| r.contains("SECRET")));
}

#[test]
fn a_backup_holds_the_files_and_restoring_it_brings_them_back() {
    let app = TestApp::new();
    let staged = import(&app, "keep.txt", "precious");
    let task = seed_task(&app, "t", None);
    comment_with(&app, &task, "x", std::slice::from_ref(&staged)).unwrap();
    let backup: String = app.invoke("backup_now", json!({})).unwrap();
    let backup = std::path::PathBuf::from(backup);
    let files = app.state().paths.attachments_dir.clone();
    std::fs::remove_dir_all(&files).unwrap();
    let restored = mnemora_core::db::backup::restore_attachments(&backup, &files).unwrap();
    assert_eq!(restored, 1);
    let path: Option<String> = app
        .invoke("attachment_path", json!({ "sha": staged["sha256"] }))
        .unwrap();
    assert_eq!(std::fs::read(path.unwrap()).unwrap(), b"precious");
}

#[test]
fn pasted_bytes_travel_as_the_raw_body_with_a_percent_encoded_name_and_type() {
    let app = TestApp::new();
    let staged: Value = app
        .invoke_raw(
            "attachment_import_bytes",
            b"raw body".to_vec(),
            &[("x-name", "caf%C3%A9%20%E2%82%AC.txt"), ("x-mime", "")],
        )
        .unwrap();
    assert_eq!(staged["name"], "café €.txt");
    assert_eq!(staged["size"], 8);
    // A big paste is one body, not a number array.
    let big = vec![7_u8; 3 * 1024 * 1024];
    let staged: Value = app.import_bytes("big.bin", None, big.clone()).unwrap();
    assert_eq!(staged["size"], big.len());
    // The clipboard's own type is used when the bytes say nothing.
    let hinted: Value = app
        .import_bytes("blob", Some("image/webp"), vec![1, 2, 3])
        .unwrap();
    assert_eq!(hinted["mime"], "image/webp");
}

#[test]
fn pasted_bytes_can_come_as_base64_where_the_raw_body_cannot() {
    let app = TestApp::new();
    let staged: Value = app
        .invoke(
            "attachment_import_base64",
            json!({ "name": "p.txt", "mime": "", "data": "aGVsbG8gd29ybGQ=" }),
        )
        .unwrap();
    assert_eq!(staged["size"], 11);
    // Unpadded and wrapped base64 reads the same; the same bytes are one file.
    let again: Value = app
        .invoke(
            "attachment_import_base64",
            json!({ "name": "q.txt", "mime": null, "data": "aGVsbG8g\nd29ybGQ" }),
        )
        .unwrap();
    assert_eq!(again["sha256"], staged["sha256"]);
    let err = app
        .invoke::<Value>(
            "attachment_import_base64",
            json!({ "name": "x", "mime": null, "data": "not*base64" }),
        )
        .unwrap_err();
    assert_eq!(err["code"], "validation");
}

#[test]
fn pasted_bytes_sent_as_json_are_refused() {
    let app = TestApp::new();
    let err = app
        .invoke::<Value>(
            "attachment_import_bytes",
            json!({ "name": "a.txt", "mime": null, "bytes": [1, 2, 3] }),
        )
        .unwrap_err();
    assert_eq!(err["code"], "validation");
}

#[test]
fn the_attachment_scheme_serves_only_stored_files_by_hash() {
    let app = TestApp::new();
    let image: Value = app.import_bytes("s.png", None, png()).unwrap();
    let ask = |path: &str| {
        let request = tauri::http::Request::builder()
            .uri(format!("attachment://localhost{path}"))
            .body(Vec::new())
            .unwrap();
        crate::attachments::respond(&app.handle(), &request)
    };
    let sha = image["sha256"].as_str().unwrap();
    let thumb = ask(&format!("/{sha}.thumb"));
    assert_eq!(
        (
            thumb.status().as_u16(),
            thumb.headers()["content-type"].to_str().unwrap()
        ),
        (200, "image/jpeg")
    );
    assert_eq!(ask(&format!("/{sha}")).body().as_slice(), png().as_slice());
    assert_eq!(ask("/..%2F..%2Fmnemora.db").status().as_u16(), 404);
    assert_eq!(ask(&format!("/{}", "ab".repeat(32))).status().as_u16(), 404);
}

#[test]
fn a_comment_with_files_reaches_the_other_device_as_records_and_its_file_is_wanted_until_it_arrives()
 {
    let cluster = Cluster::new(2);
    let (a, b) = (&cluster[0], &cluster[1]);
    let task = seed_task(a, "Shared", None);
    let made = comment_with(a, &task, "", &[import(a, "plan.txt", "the plan")]).unwrap();
    cluster.sync_all();
    // The rows and the Comment (with no text) arrived, and the file after them.
    let comments: Vec<Value> = b
        .invoke("todo_comments", json!({ "taskId": task }))
        .unwrap();
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0]["body"], "");
    let theirs = files_of(b, "comment", &made["id"]);
    assert_eq!(
        (
            theirs[0]["name"].as_str(),
            theirs[0]["file_present"].as_bool()
        ),
        (Some("plan.txt"), Some(true))
    );
    let sha = theirs[0]["sha256"].as_str().unwrap().to_owned();
    let store_of =
        |c: &mnemora_core::db::Connection| mnemora_attachments::Store::beside(c).unwrap();
    assert_eq!(
        b.with_db(|c| std::fs::read(store_of(c).blob_path(&sha).unwrap()).unwrap()),
        b"the plan"
    );
    assert!(b.with_db(|c| {
        mnemora_attachments::wanted(c, &store_of(c))
            .unwrap()
            .is_empty()
    }));

    // A file that goes missing is wanted again, and the next sync brings it (the cloud badge).
    b.with_db(|c| store_of(c).remove(&sha).unwrap());
    assert_eq!(
        files_of(b, "comment", &made["id"])[0]["file_present"],
        false
    );
    assert_eq!(
        b.with_db(|c| mnemora_attachments::wanted(c, &store_of(c)).unwrap()),
        [sha.as_str()]
    );
    cluster.sync_all();
    assert_eq!(files_of(b, "comment", &made["id"])[0]["file_present"], true);

    // A removal and a delete on one device reach the other.
    let file = files_of(a, "comment", &made["id"])[0]["id"].clone();
    comment_with(a, &task, "with text", &[]).unwrap();
    app_edit_text(a, &made["id"], "now words");
    a.invoke::<Value>("attachment_remove", json!({ "id": file }))
        .unwrap();
    cluster.sync_all();
    assert!(names_of(b, "comment", &made["id"]).is_empty());
}

fn app_edit_text(app: &TestApp, id: &Value, body: &str) {
    app.invoke::<Value>("todo_comment_edit", json!({ "id": id, "body": body }))
        .unwrap();
}

#[test]
fn files_removed_on_one_device_and_reordered_on_another_agree_on_both_and_an_owner_delete_follows()
{
    let cluster = Cluster::new(2);
    let (a, b) = (&cluster[0], &cluster[1]);
    let task = seed_task(a, "Shared", None);
    let files = [
        import(a, "one", "1"),
        import(a, "two", "2"),
        import(a, "three", "3"),
    ];
    let made = comment_with(a, &task, "text", &files).unwrap();
    cluster.sync_all();
    let ids: Vec<Value> = files_of(a, "comment", &made["id"])
        .iter()
        .map(|f| f["id"].clone())
        .collect();

    // Concurrently: B removes "one", A moves "three" first.
    b.invoke::<Value>("attachment_remove", json!({ "id": ids[0] }))
        .unwrap();
    a.invoke::<Value>("attachment_reorder", json!({ "id": ids[2], "after": null }))
        .unwrap();
    cluster.sync_all();
    for d in [a, b] {
        assert_eq!(names_of(d, "comment", &made["id"]), ["three", "two"]);
    }

    // The owner's delete on one device takes the files on the other; its Undo brings them back.
    b.invoke::<()>("todo_comment_delete", json!({ "id": made["id"] }))
        .unwrap();
    cluster.sync_all();
    assert!(names_of(a, "comment", &made["id"]).is_empty());
    a.invoke::<Value>(
        "todo_comment_restore",
        json!({ "id": made["id"], "undo": true }),
    )
    .unwrap();
    cluster.sync_all();
    for d in [a, b] {
        assert_eq!(names_of(d, "comment", &made["id"]), ["three", "two"]);
    }
}

fn incoming_len(app: &TestApp, sha: &str) -> Option<u64> {
    app.with_db(|c| {
        let store = mnemora_attachments::Store::beside(c).unwrap();
        let part = store.incoming_path(sha, false).unwrap();
        std::fs::metadata(part).ok().map(|m| m.len())
    })
}

#[test]
fn an_image_arrives_as_a_thumbnail_and_then_the_file_and_the_screens_are_told() {
    let cluster = Cluster::new(2);
    let (a, b) = (&cluster[0], &cluster[1]);
    let task = seed_task(a, "Shared", None);
    let staged: Value = a.import_bytes("shot.png", None, png()).unwrap();
    let made = comment_with(a, &task, "", &[staged]).unwrap();
    cluster.blob_chunk(16);
    cluster.sync_all();
    let theirs = files_of(b, "comment", &made["id"]);
    assert_eq!(theirs[0]["thumb_present"], true);
    assert_eq!(theirs[0]["file_present"], true);

    // Lose both on B: only files move now (the records are in step), and the screens are told.
    let sha = theirs[0]["sha256"].as_str().unwrap().to_owned();
    b.with_db(|c| {
        mnemora_attachments::Store::beside(c)
            .unwrap()
            .remove(&sha)
            .unwrap();
    });
    let told = Arc::new(AtomicU32::new(0));
    let counter = Arc::clone(&told);
    tauri_specta::Event::listen(
        &b.handle(),
        move |_: tauri_specta::TypedEvent<crate::TodoChangedEvent>| {
            counter.fetch_add(1, Ordering::SeqCst);
        },
    );
    cluster.sync_all();
    let theirs = files_of(b, "comment", &made["id"]);
    assert_eq!(
        (
            theirs[0]["thumb_present"].as_bool(),
            theirs[0]["file_present"].as_bool()
        ),
        (Some(true), Some(true))
    );
    assert!(
        told.load(Ordering::SeqCst) > 0,
        "the Todo screens re-read, so the cloud badge clears"
    );
}

#[test]
fn a_transfer_cut_part_way_continues_next_session_and_finishes_with_no_part_left() {
    let text = "0123456789".repeat(10);
    // Find a cut that leaves part of the file behind: it depends on the messages before it.
    for cut in 6..80 {
        let cluster = Cluster::new(2);
        cluster.blob_chunk(10);
        let (a, b) = (&cluster[0], &cluster[1]);
        let task = seed_task(a, "Shared", None);
        let staged = import(a, "long.txt", &text);
        let sha = staged["sha256"].as_str().unwrap().to_owned();
        comment_with(a, &task, "", &[staged]).unwrap();
        if cluster.try_sync(0, 1, Some(cut)).is_ok() {
            continue;
        }
        let Some(kept) = incoming_len(b, &sha).filter(|n| *n > 0) else {
            continue;
        };
        assert!(kept < 100, "only part of it is kept: {kept}");

        cluster.sync_all();

        let store_has = |app: &TestApp| {
            app.with_db(|c| mnemora_attachments::Store::beside(c).unwrap().has(&sha))
        };
        assert!(store_has(b), "the next session finished the file");
        assert_eq!(incoming_len(b, &sha), None, "and the part is gone");
        return;
    }
    panic!("no cut left a part behind");
}

#[test]
fn a_file_that_is_not_what_its_hash_says_is_refused_and_arrives_whole_once_the_sender_is_right() {
    let cluster = Cluster::new(2);
    let (a, b) = (&cluster[0], &cluster[1]);
    let task = seed_task(a, "Shared", None);
    let staged = import(a, "plan.txt", "the plan");
    let sha = staged["sha256"].as_str().unwrap().to_owned();
    let made = comment_with(a, &task, "", &[staged]).unwrap();
    // A's copy rots on disk: same length, other bytes.
    let path = a.with_db(|c| {
        mnemora_attachments::Store::beside(c)
            .unwrap()
            .blob_path(&sha)
            .unwrap()
    });
    std::fs::write(&path, b"the plaN").unwrap();

    cluster.sync_all();

    assert_eq!(
        files_of(b, "comment", &made["id"])[0]["file_present"],
        false
    );
    assert_eq!(incoming_len(b, &sha), None, "nothing wrong is kept");
    std::fs::write(&path, b"the plan").unwrap();

    cluster.sync_all();

    assert_eq!(files_of(b, "comment", &made["id"])[0]["file_present"], true);
}

#[test]
fn undo_of_a_tree_delete_restores_a_parent_with_a_comment_file_a_date_and_a_close_reopen_history() {
    let app = TestApp::new();
    let parent = seed_task(&app, "QA Trip", None);
    let local = json!({ "today": "2026-10-22", "now": "09:00", "offset_min": 0 });
    let child = |title: &str, parent: &Value| -> Value {
        let c: Value = app
            .invoke(
                "todo_task_create",
                json!({ "title": title, "list_id": null, "when": null, "details": null }),
            )
            .unwrap();
        app.invoke::<Value>(
            "todo_task_reparent",
            json!({ "id": c["id"], "parentId": parent, "before": null, "after": null, "undo": null }),
        )
        .unwrap();
        c
    };
    let flights = child("Flights", &json!(parent));
    let hotel = child("Hotel", &flights["id"]);
    let packing = child("Packing", &json!(parent));
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": packing["id"], "local": local }),
    )
    .unwrap();
    app.invoke::<Value>(
        "todo_task_set_when",
        json!({ "id": parent, "date": "2026-10-23", "time": null, "repeat": null, "local": local }),
    )
    .unwrap();
    // Closed with its Sub-tasks, then reopened by unticking one of them.
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": parent, "local": local }),
    )
    .unwrap();
    app.invoke::<Value>(
        "todo_task_reopen",
        json!({ "id": hotel["id"], "undo": false }),
    )
    .unwrap();
    let file = import(&app, "visa.txt", "v");
    let c = comment_with(&app, &parent, "docs", &[file]).unwrap();

    app.invoke::<()>("todo_task_delete", json!({ "id": parent }))
        .unwrap();
    app.invoke::<Value>("todo_task_restore", json!({ "id": parent, "undo": true }))
        .unwrap();
    for id in [
        json!(parent),
        flights["id"].clone(),
        hotel["id"].clone(),
        packing["id"].clone(),
    ] {
        let t: Value = app.invoke("todo_task", json!({ "id": id })).unwrap();
        assert_eq!(t["id"], id);
    }
    assert_eq!(names_of(&app, "comment", &c["id"]), ["visa.txt"]);
}

#[test]
fn the_drag_out_path_is_the_named_copy_with_the_thumbnail_and_a_bad_or_missing_sha_is_refused() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let staged = import(&app, "my note.txt", "hello");
    let image: Value = app
        .import_bytes("shot.png", Some("image/png"), png())
        .unwrap();
    comment_with(&app, &task, "words", &[staged.clone(), image.clone()]).unwrap();
    let got: Value = app
        .invoke("attachment_drag_path", json!({ "sha": staged["sha256"] }))
        .unwrap();
    let path = std::path::PathBuf::from(got["path"].as_str().unwrap());
    assert_eq!(path.file_name().unwrap(), "my note.txt");
    assert_eq!(std::fs::read(&path).unwrap(), b"hello");
    // The copy, not the stored blob (which is named by its hash).
    let blob: Option<String> = app
        .invoke("attachment_path", json!({ "sha": staged["sha256"] }))
        .unwrap();
    assert_ne!(Some(path.display().to_string()), blob);
    assert!(got["icon"].is_null());

    let got: Value = app
        .invoke("attachment_drag_path", json!({ "sha": image["sha256"] }))
        .unwrap();
    assert_eq!(
        std::path::Path::new(got["path"].as_str().unwrap())
            .file_name()
            .unwrap(),
        "shot.png"
    );
    assert!(std::path::Path::new(got["icon"].as_str().unwrap()).is_file());

    for sha in ["nope", "../../etc/passwd", &"0".repeat(64)] {
        let err = app
            .invoke::<Value>("attachment_drag_path", json!({ "sha": sha }))
            .unwrap_err();
        assert!(err["code"].is_string(), "{sha}: {err}");
    }
}
