//! The Sub-task and Attachment rules the browser mock mirrors, run against the real commands
//! (ADR 0009, 0029, 0030). The same fixtures run against the mock in
//! `src/lib/ipc/mock-subtasks.fixture.test.ts`: keep the two runners in step.

use std::collections::HashMap;

use serde_json::{Value, json};

use crate::test_support::TestApp;

/// A number in a fixture as an index or a count.
fn index(value: &Value) -> usize {
    usize::try_from(value.as_u64().unwrap_or(0)).unwrap()
}

const SUBTASKS: &str = include_str!("../../src/lib/ipc/fixtures/subtasks.json");
const ATTACHMENTS: &str = include_str!("../../src/lib/ipc/fixtures/attachments.json");

fn local() -> Value {
    json!({ "today": "2026-10-21", "now": "14:05", "offset_min": 0 })
}

/// `ok`, or the error's code (and `:details` when it has some), as the fixtures write it.
fn outcome(err: &Value) -> String {
    match err["details"].as_str() {
        Some(d) if !d.is_empty() => format!("{}:{d}", err["code"].as_str().unwrap_or("error")),
        _ => err["code"].as_str().unwrap_or("error").to_owned(),
    }
}

fn answer<T>(r: Result<T, Value>) -> String {
    r.map_or_else(|e| outcome(&e), |_| "ok".to_owned())
}

fn cases(json: &str) -> Vec<Value> {
    let doc: Value = serde_json::from_str(json).unwrap();
    doc["cases"].as_array().unwrap().clone()
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_sub_task_rules_in_the_shared_fixture_hold() {
    for case in cases(SUBTASKS) {
        let name = case["name"].as_str().unwrap();
        let app = TestApp::new();
        let mut ids: HashMap<String, String> = HashMap::new();
        let id = |ids: &HashMap<String, String>, title: &Value| -> Value {
            title.as_str().map_or(Value::Null, |t| {
                json!(ids.get(t).map_or("?", String::as_str))
            })
        };
        let mut results = Vec::new();
        for step in case["steps"].as_array().unwrap() {
            let task = id(&ids, &step["task"]);
            let result = match step["op"].as_str().unwrap() {
                "create" => {
                    let details = step["parent"].as_str().map(|_| {
                        json!({
                            "priority": null, "repeat": null, "understood": null,
                            "parent_id": id(&ids, &step["parent"]),
                        })
                    });
                    let made: Result<Value, Value> = app.invoke(
                        "todo_task_create",
                        json!({ "title": step["title"], "listId": null, "details": details }),
                    );
                    if let Ok(task) = &made {
                        ids.insert(
                            step["title"].as_str().unwrap().to_owned(),
                            task["id"].as_str().unwrap().to_owned(),
                        );
                    }
                    answer(made)
                }
                "reparent" => answer(app.invoke::<Value>(
                    "todo_task_reparent",
                    json!({
                        "id": task, "parentId": id(&ids, &step["parent"]),
                        "before": null, "after": null,
                    }),
                )),
                op @ ("complete" | "wont_do") => answer(app.invoke::<Value>(
                    &format!("todo_task_{op}"),
                    json!({ "id": task, "local": local() }),
                )),
                op => {
                    answer(app.invoke::<Value>(&format!("todo_task_{op}"), json!({ "id": task })))
                }
            };
            results.push(result);
        }
        let expect = &case["expect"];
        let want = expect["results"].as_array().map_or_else(
            || vec!["ok".to_owned(); results.len()],
            |_| strings(&expect["results"]),
        );
        assert_eq!(results, want, "{name}: results");
        let read = |title: &str| -> Option<Value> {
            app.invoke("todo_task", json!({ "id": ids[title] })).ok()
        };
        for (title, state) in expect["states"].as_object().unwrap() {
            let got = read(title).map_or("gone".to_owned(), |t| {
                t["state"].as_str().unwrap().to_owned()
            });
            assert_eq!(&got, state.as_str().unwrap(), "{name}: state of {title}");
        }
        for (title, counts) in expect["counts"].as_object().into_iter().flatten() {
            let task = read(title).unwrap_or_else(|| panic!("{name}: {title} is gone"));
            assert_eq!(
                json!([task["child_done"], task["child_total"]]),
                *counts,
                "{name}: counts of {title}"
            );
        }
    }
}

#[test]
fn the_attachment_rules_in_the_shared_fixture_hold() {
    for case in cases(ATTACHMENTS) {
        let name = case["name"].as_str().unwrap();
        let app = TestApp::new();
        let task: Value = app
            .invoke(
                "todo_task_create",
                json!({ "title": "Task", "listId": null }),
            )
            .unwrap();
        let mut staged: HashMap<String, Value> = HashMap::new();
        let mut comments: Vec<Value> = Vec::new();
        let files_of = |app: &TestApp, kind: &str, owner: &Value| -> Vec<Value> {
            app.invoke(
                "attachment_list",
                json!({ "ownerKind": kind, "ownerIds": [owner] }),
            )
            .unwrap()
        };
        let named = |names: &Value, staged: &HashMap<String, Value>| -> Vec<Value> {
            strings(names).iter().map(|n| staged[n].clone()).collect()
        };
        let mut results = Vec::new();
        for step in case["steps"].as_array().unwrap() {
            let result = match step["op"].as_str().unwrap() {
                "import" => {
                    let bytes = vec![
                        u8::try_from(step["fill"].as_u64().unwrap_or(0)).unwrap();
                        index(&step["size"])
                    ];
                    let made = app.import_bytes(step["name"].as_str().unwrap(), None, bytes);
                    if let Ok(file) = &made {
                        staged.insert(step["name"].as_str().unwrap().to_owned(), file.clone());
                    }
                    answer(made)
                }
                "comment" => {
                    let made: Result<Value, Value> = app.invoke(
                        "todo_comment_add_with_files",
                        json!({
                            "taskId": task["id"], "body": step["body"],
                            "files": named(&step["files"], &staged),
                        }),
                    );
                    if let Ok(comment) = &made {
                        comments.push(comment["id"].clone());
                    }
                    answer(made)
                }
                "remove_file" => {
                    let owner = &comments[index(&step["comment"])];
                    let file = &files_of(&app, "comment", owner)[index(&step["file"])];
                    answer(app.invoke::<Value>("attachment_remove", json!({ "id": file["id"] })))
                }
                "notes_add" => answer(app.invoke::<Value>(
                    "todo_task_change_notes_files",
                    json!({ "taskId": task["id"], "add": named(&step["files"], &staged), "remove": [] }),
                )),
                "notes_remove" => {
                    let file = &files_of(&app, "task_notes", &task["id"])
                        [index(&step["file"])];
                    answer(app.invoke::<Value>(
                        "todo_task_change_notes_files",
                        json!({ "taskId": task["id"], "add": [], "remove": [file["id"]] }),
                    ))
                }
                op => panic!("{name}: unknown op {op}"),
            };
            results.push(result);
        }
        let expect = &case["expect"];
        assert_eq!(results, strings(&expect["results"]), "{name}: results");
        let file_names = |files: Vec<Value>| -> Vec<String> {
            files
                .iter()
                .map(|f| f["name"].as_str().unwrap().to_owned())
                .collect()
        };
        if expect.get("comment_files").is_some() {
            let got = comments
                .first()
                .map_or_else(Vec::new, |c| file_names(files_of(&app, "comment", c)));
            assert_eq!(
                got,
                strings(&expect["comment_files"]),
                "{name}: comment files"
            );
        }
        if expect.get("notes_files").is_some() {
            let got = file_names(files_of(&app, "task_notes", &task["id"]));
            assert_eq!(got, strings(&expect["notes_files"]), "{name}: notes files");
        }
    }
}
