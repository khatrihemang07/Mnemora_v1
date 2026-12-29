//! Command-layer tests for the Comments the Journal shows on their days (ADR 0009): the shared
//! fixture cases the browser mock also runs, plus what only the real database shows (files, and
//! a Task that is completed or deleted meanwhile).

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::test_support::TestApp;

const RULES: &str = include_str!("../../src/lib/ipc/fixtures/journal-comments-rules.json");

fn local() -> Value {
    json!({ "today": "2026-10-21", "now": "14:05", "offset_min": 120 })
}

/// Writes a Comment's `created_at`: a test's day is set in the row, as the screens would have left it
/// on the day it was written (comments stamp the system clock, which a test cannot move).
fn set_written_at(app: &TestApp, id: &str, at: i64) {
    app.with_db(|c| {
        c.execute(
            &format!("UPDATE todo_comments SET created_at = {at} WHERE id = '{id}'"),
            [],
        )
        .unwrap();
    });
}

/// Builds the fixture's Tasks and Comments, each Comment written at its own instant.
fn seed(app: &TestApp, rules: &Value) -> (HashMap<String, String>, HashMap<String, String>) {
    let mut tasks = HashMap::new();
    for t in rules["tasks"].as_array().unwrap() {
        let task: Value = app
            .invoke("todo_task_create", json!({ "title": t["title"] }))
            .unwrap();
        tasks.insert(
            t["key"].as_str().unwrap().to_owned(),
            task["id"].as_str().unwrap().to_owned(),
        );
    }
    let mut comments = HashMap::new();
    for c in rules["comments"].as_array().unwrap() {
        let key = c["key"].as_str().unwrap().to_owned();
        let task_id = &tasks[c["task"].as_str().unwrap()];
        let made: Value = app
            .invoke(
                "todo_comment_add",
                json!({ "taskId": task_id, "body": c["body"] }),
            )
            .unwrap();
        let id = made["id"].as_str().unwrap().to_owned();
        set_written_at(app, &id, c["at"].as_i64().unwrap());
        if c["delete"] == true {
            app.invoke::<Value>("todo_comment_delete", json!({ "id": id }))
                .unwrap();
        }
        comments.insert(key, id);
    }
    for key in rules["completeTasks"].as_array().unwrap() {
        let id = &tasks[key.as_str().unwrap()];
        app.invoke::<Value>("todo_task_complete", json!({ "id": id, "local": local() }))
            .unwrap();
    }
    for key in rules["deleteTasks"].as_array().unwrap() {
        let id = &tasks[key.as_str().unwrap()];
        app.invoke::<Value>("todo_task_delete", json!({ "id": id }))
            .unwrap();
    }
    (tasks, comments)
}

fn between(app: &TestApp, first: &str, last: &str, zone: &str) -> Result<Value, Value> {
    app.invoke(
        "todo_comments_between",
        json!({ "firstDay": first, "lastDay": last, "timeZone": zone }),
    )
}

#[test]
fn the_days_comments_follow_the_shared_rules_in_time_order() {
    let rules: Value = serde_json::from_str(RULES).unwrap();
    let app = TestApp::new();
    seed(&app, &rules);
    let zone = rules["time_zone"].as_str().unwrap();
    for case in rules["cases"].as_array().unwrap() {
        let first = case["first_day"].as_str().unwrap();
        let last = case["last_day"].as_str().unwrap();
        let out = between(&app, first, last, zone);
        if case["error"] == true {
            assert!(out.is_err(), "{first}..{last} should be refused");
            continue;
        }
        let rows = out.unwrap();
        let got: Vec<Value> = rows
            .as_array()
            .unwrap()
            .iter()
            .map(|r| json!({ "body": r["comment"]["body"], "task_title": r["task_title"] }))
            .collect();
        assert_eq!(Value::Array(got), case["expect"], "{first}..{last}");
    }
}

#[test]
fn a_comment_carries_its_files_and_the_day_is_read_in_the_clients_zone() {
    let rules: Value = serde_json::from_str(RULES).unwrap();
    let app = TestApp::new();
    let (tasks, _) = seed(&app, &rules);
    let file = app
        .import_bytes("notes.txt", Some("text/plain"), b"hello".to_vec())
        .unwrap();
    let with_files: Value = app
        .invoke(
            "todo_comment_add_with_files",
            json!({
                "taskId": tasks["call"],
                "body": "With a file",
                "files": [file],
            }),
        )
        .unwrap();
    // 2026-10-20 00:30 in Berlin is still 2026-10-19 in UTC: the Berlin day must hold it.
    set_written_at(&app, with_files["id"].as_str().unwrap(), 1_792_449_000_000);
    let rows = between(&app, "2026-10-20", "2026-10-20", "Europe/Berlin").unwrap();
    let with_file = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["comment"]["body"] == "With a file")
        .expect("the comment is on its Berlin day");
    assert_eq!(with_file["task_title"], "Call mum");
    let names: Vec<&str> = with_file["attachments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["notes.txt"]);
}

#[test]
fn a_completed_task_keeps_its_comments_on_their_days() {
    let rules: Value = serde_json::from_str(RULES).unwrap();
    let app = TestApp::new();
    seed(&app, &rules);
    let rows = between(&app, "2026-10-20", "2026-10-20", "Europe/Berlin").unwrap();
    let titles: Vec<&str> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["task_title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["Finished task"]);
}

/// Every Comment the day range `2000-01-01`..`2100-01-01` shows, as `(body, task title)`.
fn all_shown(app: &TestApp) -> Vec<(String, String)> {
    between(app, "2000-01-01", "2100-01-01", "UTC")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["comment"]["body"].as_str().unwrap().to_owned(),
                r["task_title"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn pair(body: &str, title: &str) -> (String, String) {
    (body.to_owned(), title.to_owned())
}

#[test]
fn the_shown_comments_follow_edits_renames_deletes_completion_sub_tasks_and_repeats() {
    let app = TestApp::new();
    let task: Value = app
        .invoke("todo_task_create", json!({ "title": "Call mum" }))
        .unwrap();
    let task_id = task["id"].as_str().unwrap().to_owned();
    let note: Value = app
        .invoke(
            "todo_comment_add",
            json!({ "taskId": task_id, "body": "one" }),
        )
        .unwrap();
    let note_id = note["id"].as_str().unwrap().to_owned();

    app.invoke::<Value>(
        "todo_comment_edit",
        json!({ "id": note_id, "body": "one, edited" }),
    )
    .unwrap();
    assert_eq!(all_shown(&app), [pair("one, edited", "Call mum")]);

    app.invoke::<Value>(
        "todo_task_update",
        json!({ "id": task_id, "title": "Call Dad", "notes": "", "sessionId": "s" }),
    )
    .unwrap();
    assert_eq!(all_shown(&app), [pair("one, edited", "Call Dad")]);

    app.invoke::<Value>("todo_comment_delete", json!({ "id": note_id }))
        .unwrap();
    assert!(all_shown(&app).is_empty());
    app.invoke::<Value>("todo_comment_restore", json!({ "id": note_id }))
        .unwrap();
    assert_eq!(all_shown(&app), [pair("one, edited", "Call Dad")]);

    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": task_id, "local": local() }),
    )
    .unwrap();
    assert_eq!(
        all_shown(&app),
        [pair("one, edited", "Call Dad")],
        "a completed Task keeps its Comments"
    );

    let sub: Value = app
        .invoke(
            "todo_task_create",
            json!({ "title": "Ring her", "details": { "priority": null, "repeat": null,
                "understood": null, "parent_id": task_id } }),
        )
        .unwrap();
    let sub_id = sub["id"].as_str().unwrap().to_owned();
    app.invoke::<Value>(
        "todo_comment_add",
        json!({ "taskId": sub_id, "body": "on the step" }),
    )
    .unwrap();
    assert!(all_shown(&app).contains(&pair("on the step", "Ring her")));

    let repeating: Value = app
        .invoke("todo_task_create", json!({ "title": "Water plants" }))
        .unwrap();
    let repeating_id = repeating["id"].as_str().unwrap().to_owned();
    app.invoke::<Value>(
        "todo_task_set_when",
        json!({ "id": repeating_id, "date": "2026-10-22", "time": null,
            "repeat": { "freq": "day", "every": 1, "days": null, "mode": "fixed" }, "local": local() }),
    )
    .unwrap();
    app.invoke::<Value>(
        "todo_comment_add",
        json!({ "taskId": repeating_id, "body": "every day" }),
    )
    .unwrap();
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": repeating_id, "local": local() }),
    )
    .unwrap();
    assert!(
        all_shown(&app).contains(&pair("every day", "Water plants")),
        "a repeat's Comment moves with the occurrence and is still shown"
    );
}

#[test]
fn journal_counts_search_today_and_marked_days_ignore_task_comments() {
    let app = TestApp::new();
    let line = |text: &str| {
        app.invoke::<Value>(
            "journal_entry_create",
            json!({ "entry": { "page_date": "2026-10-20", "text": text, "written_tz": "UTC",
                "written_offset_min": 0, "session_id": "s" }, "source": null }),
        )
        .unwrap()
    };
    line("river walk");
    let snapshot = |app: &TestApp| {
        json!({
            "pages": app.invoke::<Value>("journal_pages", json!({ "cursor": null, "limit": 30, "direction": "from" })).unwrap(),
            "search": app.invoke::<Value>("journal_search", json!({ "query": "river", "from": null, "to": null })).unwrap(),
            "today": app.invoke::<Value>("journal_today", json!({ "today": "2026-10-20" })).unwrap(),
            "marked": app.invoke::<Value>("journal_month_days", json!({ "year": 2026, "month": 10 })).unwrap(),
        })
    };
    let before = snapshot(&app);
    let task: Value = app
        .invoke("todo_task_create", json!({ "title": "Walk the dog" }))
        .unwrap();
    let comment: Value = app
        .invoke(
            "todo_comment_add",
            json!({ "taskId": task["id"], "body": "river and rain" }),
        )
        .unwrap();
    app.with_db(|c| {
        c.execute(
            &format!(
                "UPDATE todo_comments SET created_at = 1792449000000 WHERE id = '{}'",
                comment["id"].as_str().unwrap()
            ),
            [],
        )
        .unwrap();
    });
    assert_eq!(
        snapshot(&app),
        before,
        "a Task comment changes no Journal count, search or mark"
    );
}

#[test]
fn a_comment_is_listed_on_its_task_and_recorded_once_in_activity() {
    let app = TestApp::new();
    let task: Value = app
        .invoke("todo_task_create", json!({ "title": "Call mum" }))
        .unwrap();
    let rows = |app: &TestApp| -> Vec<String> {
        let page: Value = app
            .invoke(
                "activity_page",
                json!({ "query": {}, "cursor": null, "limit": 200, "zone": "UTC" }),
            )
            .unwrap();
        page["days"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|d| d["rows"].as_array().cloned().unwrap_or_default())
            .map(|r| r.to_string())
            .collect()
    };
    let task_id = task["id"].as_str().unwrap().to_owned();
    let before = rows(&app);
    let comment: Value = app
        .invoke(
            "todo_comment_add",
            json!({ "taskId": task["id"], "body": "a note" }),
        )
        .unwrap();
    let listed: Vec<Value> = app
        .invoke("todo_comments", json!({ "taskId": task["id"] }))
        .unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["id"], comment["id"]);
    let after = rows(&app);
    assert_eq!(
        after.len(),
        before.len() + 1,
        "one Activity record for the comment"
    );
    let about = |rows: &[String]| rows.iter().filter(|r| r.contains(&task_id)).count();
    assert_eq!(
        about(&after),
        about(&before) + 1,
        "that record is about its Task"
    );
}
