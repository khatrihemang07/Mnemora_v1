//! `todo_inbox_done` through the commands: the shared cases of `fixtures/inbox-done.json`, which
//! also run against the browser mock (ADR 0009).

use serde_json::{Value, json};

use crate::test_support::TestApp;

const CASES: &str = include_str!("../../src/lib/ipc/fixtures/inbox-done.json");

/// A clock on any day, for the commands that only need one to be valid.
fn clock(today: &Value) -> Value {
    json!({ "today": today, "now": "12:00", "offset_min": 0 })
}

/// Runs one case and returns `{shown, folded, more_shown, more_folded}` in titles.
fn run(case: &Value) -> Value {
    let app = TestApp::new();
    let mut ids = std::collections::HashMap::<String, Value>::new();
    let mut lists = std::collections::HashMap::<String, Value>::new();
    for task in case["tasks"].as_array().unwrap() {
        let title = task[0].as_str().unwrap().to_owned();
        let list = task[1].as_str().map(|name| {
            lists
                .entry(name.to_owned())
                .or_insert_with(|| {
                    app.invoke::<Value>("todo_list_create", json!({ "name": name }))
                        .unwrap()["id"]
                        .clone()
                })
                .clone()
        });
        let parent = task[2].as_str().map(|p| ids[p].clone());
        let created: Value = app
            .invoke(
                "todo_task_create",
                json!({
                    "title": title,
                    "listId": list,
                    "details": { "priority": null, "repeat": null, "understood": null, "parent_id": parent }
                }),
            )
            .unwrap();
        ids.insert(title, created["id"].clone());
    }
    for title in case["complete"].as_array().unwrap() {
        let id = ids[title.as_str().unwrap()].clone();
        app.invoke::<Value>(
            "todo_task_complete",
            json!({ "id": id, "local": clock(&json!("2026-10-21")) }),
        )
        .unwrap();
    }
    // Closing times are real: Done says which day that was, and that day is "today" here.
    let done: Value = app
        .invoke(
            "todo_done",
            json!({ "before": null, "days": 1, "local": clock(&json!("2026-10-21")) }),
        )
        .unwrap();
    // A clock far ahead makes everything completed above "done earlier".
    let today = if case["later_day"] == true {
        json!("2099-01-01")
    } else {
        done["days"][0]["date"].clone()
    };
    app.set_pref("todo.done_in_lists", case["mode"].clone());
    let got: Value = app
        .invoke(
            "todo_inbox_done",
            json!({ "limit": case["limit"], "local": clock(&today) }),
        )
        .unwrap();
    let titles = |rows: &Value| -> Vec<Value> {
        rows.as_array()
            .unwrap()
            .iter()
            .map(|t| t["title"].clone())
            .collect()
    };
    json!({
        "shown": titles(&got["done"]["shown"]),
        "folded": titles(&got["done"]["folded"]),
        "more_shown": got["more_shown"],
        "more_folded": got["more_folded"],
    })
}

#[test]
fn the_shared_cases_hold() {
    let file: Value = serde_json::from_str(CASES).unwrap();
    for case in file["cases"].as_array().unwrap() {
        assert_eq!(run(case), case["expect"], "{}", case["name"]);
    }
}

#[test]
fn what_was_done_today_stays_out_of_the_fold() {
    let case = json!({ "tasks": [["a"]], "complete": ["a"], "mode": "today_shown", "limit": 50 });
    assert_eq!(
        run(&case),
        json!({ "shown": ["a"], "folded": [], "more_shown": false, "more_folded": false })
    );
}
