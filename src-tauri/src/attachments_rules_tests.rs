//! The Attachment rules that were service-level tests in the crate, run through the commands
//! against a migrated database (ADR 0009, 0030): attach order and trust, remove and restore,
//! reorder, listing many owners, and file names in search. Most of the rest of the rules are in
//! `attachments_tests.rs`; the clean-up is in `attachments_cleanup_tests.rs`.

use serde_json::{Value, json};

use crate::ai_tools_tests::seed_task;
use crate::attachments_tests::{comment_with, entry_with, files_of, import, names_of};
use crate::test_support::TestApp;

fn log_of(app: &TestApp, id: &Value) -> Vec<String> {
    app.with_db(|c| {
        mnemora_core::changelog::read(c, "attachment", id.as_str().unwrap())
            .unwrap()
            .into_iter()
            .map(|r| r.op)
            .collect()
    })
}

fn remove(app: &TestApp, id: &Value) -> Result<Value, Value> {
    app.invoke("attachment_remove", json!({ "id": id }))
}

fn restore(app: &TestApp, id: &Value) -> Result<Value, Value> {
    app.invoke("attachment_restore", json!({ "id": id }))
}

fn reorder(app: &TestApp, id: &Value, after: &Value) -> Result<Value, Value> {
    app.invoke("attachment_reorder", json!({ "id": id, "after": after }))
}

/// A Comment with text (so any of its files may go) holding files named `names`.
fn comment_of(app: &TestApp, task: &str, names: &[&str]) -> Value {
    let files: Vec<Value> = names.iter().map(|n| import(app, n, n)).collect();
    comment_with(app, task, "words", &files).unwrap()
}

#[test]
fn files_attach_in_order_with_their_size_read_from_the_store_and_each_is_logged() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let (a, b) = (import(&app, "a.txt", "aaaa"), import(&app, "b.txt", "bb"));
    // The size the screen claims is not trusted.
    let mut lying = a.clone();
    lying["size"] = json!(1);
    let made = comment_with(&app, &task, "words", &[lying, b]).unwrap();
    let id = made["id"].clone();
    let listed = files_of(&app, "comment", &id);
    assert_eq!(names_of(&app, "comment", &id), ["a.txt", "b.txt"]);
    assert_eq!(listed[0]["size"], 4);
    assert!(listed[0]["sort_key"].as_str() < listed[1]["sort_key"].as_str());
    assert!(
        listed
            .iter()
            .all(|m| m["file_present"] == true && m["thumb_present"] == false)
    );
    assert_eq!(log_of(&app, &listed[0]["id"]), ["create"]);
    // A later one goes after.
    let c = import(&app, "c.txt", "c");
    app.invoke::<Value>(
        "todo_comment_edit_with_files",
        json!({ "id": id, "body": "words", "add": [c], "remove": [] }),
    )
    .unwrap();
    assert_eq!(names_of(&app, "comment", &id), ["a.txt", "b.txt", "c.txt"]);
}

#[test]
fn a_file_that_is_not_in_the_store_cannot_be_attached_and_nothing_is_half_made() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let ok = import(&app, "ok.txt", "ok");
    let mut ghost = ok.clone();
    ghost["sha256"] = json!("ab".repeat(32));
    ghost["name"] = json!("ghost");
    let err = comment_with(&app, &task, "words", &[ok.clone(), ghost]).unwrap_err();
    assert_eq!(err["code"], "validation");
    let mut bad = ok;
    bad["sha256"] = json!("../../x");
    assert!(comment_with(&app, &task, "words", &[bad]).is_err());
    let comments: Vec<Value> = app
        .invoke("todo_comments", json!({ "taskId": task }))
        .unwrap();
    assert!(comments.is_empty(), "the whole call rolled back");
    let rows: i64 = app.with_db(|c| {
        c.query_row("SELECT COUNT(*) FROM attachments", [], |r| r.get(0))
            .unwrap()
    });
    assert_eq!(rows, 0);
}

#[test]
fn removing_and_restoring_is_logged_and_keeps_the_place() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let made = comment_of(&app, &task, &["a", "b", "c"]);
    let id = made["id"].clone();
    let b = files_of(&app, "comment", &id)[1]["id"].clone();
    remove(&app, &b).unwrap();
    assert_eq!(names_of(&app, "comment", &id), ["a", "c"]);
    assert!(remove(&app, &b).is_err(), "already removed");
    restore(&app, &b).unwrap();
    assert_eq!(names_of(&app, "comment", &id), ["a", "b", "c"]);
    assert_eq!(log_of(&app, &b), ["create", "delete", "restore"]);
    assert!(restore(&app, &b).is_err(), "not removed");
}

#[test]
fn reordering_moves_one_row_and_names_its_place() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let made = comment_of(&app, &task, &["a", "b", "c"]);
    let id = made["id"].clone();
    let m = files_of(&app, "comment", &id);
    reorder(&app, &m[2]["id"], &Value::Null).unwrap();
    assert_eq!(names_of(&app, "comment", &id), ["c", "a", "b"]);
    reorder(&app, &m[2]["id"], &m[0]["id"]).unwrap();
    assert_eq!(names_of(&app, "comment", &id), ["a", "c", "b"]);
    assert_eq!(
        log_of(&app, &m[0]["id"]),
        ["create"],
        "the others are not rewritten"
    );
    assert!(reorder(&app, &m[2]["id"], &m[2]["id"]).is_err());
}

#[test]
fn many_owners_are_listed_in_one_query_and_only_live_files_of_the_kind_show() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let (a, b) = (import(&app, "a", "a"), import(&app, "b", "b"));
    let c1 = comment_with(&app, &task, "one", std::slice::from_ref(&a)).unwrap();
    let c2 = comment_with(&app, &task, "two", &[a.clone(), b.clone()]).unwrap();
    let entry = entry_with(&app, "a day", &[b]).unwrap();
    comment_with(&app, &task, "three", &[a]).unwrap();
    let listed: Vec<Value> = app
        .invoke(
            "attachment_list",
            json!({ "ownerKind": "comment", "ownerIds": [c1["id"], c2["id"], entry["id"]] }),
        )
        .unwrap();
    let pairs: Vec<(&Value, &str)> = listed
        .iter()
        .map(|x| (&x["owner_id"], x["name"].as_str().unwrap()))
        .collect();
    assert_eq!(
        pairs,
        [(&c1["id"], "a"), (&c2["id"], "a"), (&c2["id"], "b")]
    );
    let none: Vec<Value> = app
        .invoke(
            "attachment_list",
            json!({ "ownerKind": "comment", "ownerIds": [] }),
        )
        .unwrap();
    assert!(none.is_empty());
}

#[test]
fn file_names_are_searchable_and_hits_name_their_owner_once() {
    let app = TestApp::new();
    let task = seed_task(&app, "Plan", None);
    let other = seed_task(&app, "Other", None);
    let made = comment_with(
        &app,
        &task,
        "words",
        &[
            import(&app, "Quarterly Report.pdf", "x"),
            import(&app, "report-final.pdf", "y"),
        ],
    )
    .unwrap();
    comment_with(&app, &other, "words", &[import(&app, "holiday.jpg", "z")]).unwrap();
    let hits = |q: &str| -> Vec<Value> {
        let found: Value = app.invoke("todo_search", json!({ "query": q })).unwrap();
        found["exact"].as_array().unwrap().clone()
    };
    let found = hits("report");
    assert_eq!(found.len(), 1, "one hit for two matching files");
    assert_eq!(found[0]["task"]["id"], json!(task));
    for file in files_of(&app, "comment", &made["id"]) {
        remove(&app, &file["id"]).unwrap();
    }
    assert!(hits("report").is_empty());
}
