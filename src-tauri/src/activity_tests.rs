//! Command-layer tests for the Activity page: `activity_page`, `activity_options`,
//! `activity_summary`, the Device settings it keeps and the event it sends (ADR 0009, 0021). Every
//! step is a real command with the clock frozen at the instant the test picks; every assertion
//! reads back through a command. `activity-rules.json` is shared with the browser mock.

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use serde_json::{Value, json};

use crate::test_support::{Cluster, TestApp};

/// 2026-10-21 10:00 UTC.
const T0: i64 = 1_792_576_800_000;
const MIN: i64 = 60_000;
const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;

fn local() -> Value {
    json!({ "today": "2026-10-21", "now": "12:00", "offset_min": 0 })
}

fn at(app: &TestApp, ms: i64) {
    app.clock().freeze(ms);
}

fn task(app: &TestApp, title: &str) -> String {
    let made: Value = app
        .invoke("todo_task_create", json!({ "title": title }))
        .unwrap();
    made["id"].as_str().unwrap().to_owned()
}

fn done(app: &TestApp, id: &str) {
    app.invoke::<Value>("todo_task_complete", json!({ "id": id, "local": local() }))
        .unwrap();
}

fn entry(app: &TestApp, date: &str, text: &str) -> String {
    let made: Value = app
        .invoke(
            "journal_entry_create",
            json!({ "entry": {
                "page_date": date, "text": text, "written_tz": "UTC",
                "written_offset_min": 0, "session_id": "s",
            }}),
        )
        .unwrap();
    made["id"].as_str().unwrap().to_owned()
}

fn page_in(app: &TestApp, query: Value, cursor: Option<&str>, limit: u32, zone: &str) -> Value {
    app.invoke(
        "activity_page",
        json!({ "query": query, "cursor": cursor, "limit": limit, "zone": zone }),
    )
    .unwrap()
}

fn page(app: &TestApp, query: Value) -> Value {
    page_in(app, query, None, 100, "UTC")
}

/// Every row of a page, newest first.
fn rows(page: &Value) -> Vec<Value> {
    page["days"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|d| d["rows"].as_array().unwrap().clone())
        .collect()
}

/// `title: kind` of every row.
fn brief(page: &Value) -> Vec<String> {
    rows(page)
        .iter()
        .map(|r| {
            format!(
                "{}: {}",
                r["title"].as_str().unwrap(),
                r["kind"].as_str().unwrap()
            )
        })
        .collect()
}

#[test]
fn a_page_is_newest_first_in_local_days() {
    let app = TestApp::new();
    at(&app, T0);
    let a = task(&app, "Water plants");
    at(&app, T0 + 2 * HOUR);
    task(&app, "Pay rent");
    at(&app, T0 + DAY - HOUR);
    done(&app, &a);

    let p = page(&app, json!({}));
    assert_eq!(
        brief(&p),
        [
            "Water plants: done",
            "Pay rent: created",
            "Water plants: created"
        ]
    );
    let days = p["days"].as_array().unwrap();
    assert_eq!(days[0]["date"], "2026-10-22");
    assert_eq!(days[0]["weekday"], "Thu");
    assert_eq!(days[0]["rows"].as_array().unwrap().len(), 1);
    assert_eq!(days[1]["date"], "2026-10-21");
    assert_eq!(days[1]["rows"].as_array().unwrap().len(), 2);

    // 01:00 UTC on the 22nd is 21:00 on the 21st in New York: the zone alone decides the day.
    at(&app, T0 + 15 * HOUR);
    task(&app, "Late night");
    let counts = |zone: &str| -> Vec<(String, usize)> {
        page_in(&app, json!({}), None, 100, zone)["days"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| {
                (
                    d["date"].as_str().unwrap().to_owned(),
                    d["rows"].as_array().unwrap().len(),
                )
            })
            .collect()
    };
    assert_eq!(
        counts("UTC"),
        [("2026-10-22".to_owned(), 2), ("2026-10-21".to_owned(), 2)]
    );
    assert_eq!(
        counts("America/New_York"),
        [("2026-10-22".to_owned(), 1), ("2026-10-21".to_owned(), 3)]
    );
}

#[test]
fn paging_by_cursor_is_stable_while_rows_arrive_above() {
    let app = TestApp::new();
    for i in 0..5 {
        at(&app, T0 + i * DAY);
        task(&app, &format!("Task {i}"));
    }
    let first = page_in(&app, json!({}), None, 2, "UTC");
    assert_eq!(brief(&first), ["Task 4: created", "Task 3: created"]);
    let next = first["next"].as_str().unwrap().to_owned();
    assert_eq!(first["top"], rows(&first)[0]["key"]);

    // Something new happens while the person is reading: the next page does not move.
    at(&app, T0 + 6 * DAY);
    task(&app, "Brand new");
    let second = page_in(&app, json!({}), Some(&next), 2, "UTC");
    assert_eq!(brief(&second), ["Task 2: created", "Task 1: created"]);
    assert!(second["top"].is_null());
    let third = page_in(&app, json!({}), second["next"].as_str(), 2, "UTC");
    assert_eq!(brief(&third), ["Task 0: created"]);
    assert!(third["next"].is_null());

    // Page one again sees the new row on top: the pill counts what lies above the old top.
    let again = page_in(&app, json!({}), None, 2, "UTC");
    let key = |p: &Value, i: usize| rows(p)[i]["key"].as_str().unwrap().to_owned();
    assert_eq!(brief(&again)[0], "Brand new: created");
    assert!(key(&again, 0) > key(&first, 0));
    assert_eq!(key(&again, 1), key(&first, 0));
}

#[test]
fn a_far_back_row_is_found_by_growing_the_window() {
    let app = TestApp::new();
    at(&app, T0 - 400 * DAY);
    task(&app, "Ancient");
    at(&app, T0);
    task(&app, "Recent");
    let p = page_in(&app, json!({}), None, 5, "UTC");
    assert_eq!(brief(&p), ["Recent: created", "Ancient: created"]);
    assert!(p["next"].is_null());
}

#[test]
fn filters_narrow_by_module_kind_words_item_and_dates() {
    let app = TestApp::new();
    at(&app, T0);
    let a = task(&app, "Call HDFC about card");
    at(&app, T0 + MIN);
    entry(&app, "2026-10-20", "Slept badly, lunch with Anika");
    at(&app, T0 + DAY);
    done(&app, &a);
    task(&app, "Buy oat milk");

    assert_eq!(
        brief(&page(&app, json!({ "modules": ["journal"] }))).len(),
        1
    );
    assert_eq!(
        brief(&page(&app, json!({ "kinds": ["done"] }))),
        ["Call HDFC about card: done"]
    );
    assert_eq!(
        brief(&page(&app, json!({ "words": "anika" }))).len(),
        1,
        "words match the excerpt"
    );
    let item = json!({ "module": "todo", "entity": "task", "id": a });
    assert_eq!(
        brief(&page(&app, json!({ "item": item }))),
        [
            "Call HDFC about card: done",
            "Call HDFC about card: created"
        ]
    );
    assert_eq!(
        brief(&page(
            &app,
            json!({ "from": "2026-10-22", "to": "2026-10-22" })
        )),
        ["Buy oat milk: created", "Call HDFC about card: done"]
    );
    assert!(brief(&page(&app, json!({ "words": "nothing like this" }))).is_empty());
}

#[test]
fn a_hidden_kind_shows_only_when_named_and_options_say_which_are_hidden() {
    let app = TestApp::new();
    at(&app, T0);
    let a = task(&app, "A");
    task(&app, "B");
    let c = task(&app, "C");
    app.invoke::<Value>(
        "todo_task_reorder",
        json!({ "id": a, "before": c, "after": null, "target": [{ "kind": "plain" }], "local": local() }),
    )
    .unwrap();
    assert!(
        !brief(&page(&app, json!({})))
            .iter()
            .any(|r| r.ends_with("reordered"))
    );
    let named = page(&app, json!({ "kinds": ["reordered"] }));
    assert_eq!(brief(&named), ["A: reordered"]);

    let options: Value = app.invoke("activity_options", json!({})).unwrap();
    assert_eq!(options["modules"], json!(["journal", "todo"]));
    let kinds = options["kinds"].as_array().unwrap();
    let find = |m: &str, k: &str| {
        kinds
            .iter()
            .find(|x| x["module"] == m && x["kind"] == k)
            .unwrap_or_else(|| panic!("no {m}.{k}"))
            .clone()
    };
    assert_eq!(find("todo", "reordered")["hidden"], true);
    assert_eq!(find("todo", "done")["hidden"], false);
    assert_eq!(find("todo", "done")["label"], "Done");
    assert_eq!(find("journal", "written")["module"], "journal");
}

#[test]
fn options_list_this_device_and_the_paired_ones() {
    let app = TestApp::syncing();
    app.invoke::<()>("sync_rename", json!({ "name": "Mac" }))
        .unwrap();
    app.with_db(|db| {
        db.execute(
            "INSERT INTO sync_group(one, id) VALUES (1, 'group') ON CONFLICT DO NOTHING",
            [],
        )
        .unwrap();
        db.execute(
            "INSERT INTO sync_peers(id, name, paired_at) VALUES ('phone-id', 'Phone', 1)",
            [],
        )
        .unwrap();
    });
    let options: Value = app.invoke("activity_options", json!({})).unwrap();
    let devices = options["devices"].as_array().unwrap();
    assert_eq!(devices.len(), 2);
    assert_eq!(devices[0]["name"], "Mac");
    assert_eq!(devices[0]["this_device"], true);
    assert_eq!(devices[0]["id"], app.device_id());
    assert_eq!(devices[1]["name"], "Phone");
    assert_eq!(devices[1]["this_device"], false);
    let sources: Vec<&str> = options["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].as_str().unwrap())
        .collect();
    assert_eq!(sources, ["widget", "quick_add", "sync", "automatic"]);
}

#[test]
fn a_toast_undo_cancels_the_change_through_the_command() {
    let app = TestApp::new();
    at(&app, T0);
    let a = task(&app, "Water plants");
    at(&app, T0 + MIN);
    done(&app, &a);
    at(&app, T0 + 2 * MIN);
    app.invoke::<Value>("todo_task_reopen", json!({ "id": a, "undo": true }))
        .unwrap();
    assert_eq!(brief(&page(&app, json!({}))), ["Water plants: created"]);

    // Reopened by hand, later, it is its own row.
    at(&app, T0 + 3 * MIN);
    done(&app, &a);
    at(&app, T0 + 4 * MIN);
    app.invoke::<Value>("todo_task_reopen", json!({ "id": a }))
        .unwrap();
    assert_eq!(
        brief(&page(&app, json!({}))),
        [
            "Water plants: reopened",
            "Water plants: done",
            "Water plants: created"
        ]
    );
}

#[test]
fn the_summary_counts_today_in_a_sentence() {
    let app = TestApp::new();
    at(&app, T0);
    let empty: Value = app
        .invoke("activity_summary", json!({ "zone": "UTC" }))
        .unwrap();
    assert_eq!(empty["sentence"], "Nothing yet today.");
    let a = task(&app, "One");
    let b = task(&app, "Two");
    entry(&app, "2026-10-21", "Wrote something");
    done(&app, &a);
    done(&app, &b);
    at(&app, T0 - DAY);
    task(&app, "Yesterday's");
    at(&app, T0);
    let sentence: Value = app
        .invoke("activity_summary", json!({ "zone": "UTC" }))
        .unwrap();
    assert_eq!(
        sentence["sentence"],
        "Today: 1 Entry written, 2 Tasks done, 2 Tasks added."
    );
}

#[test]
fn the_filters_and_the_explainer_are_device_settings_that_round_trip() {
    let app = TestApp::new();
    let before: Value = app.invoke("settings_get_all", json!({})).unwrap();
    assert_eq!(before["values"]["core.activity_filters"], "");
    assert_eq!(before["values"]["core.activity_explainer_seen"], false);

    let filters = r#"{"module":"todo","kinds":{"reordered":true}}"#;
    app.set_pref("core.activity_filters", json!(filters));
    app.set_pref("core.activity_explainer_seen", json!(true));
    let after: Value = app.invoke("settings_get_all", json!({})).unwrap();
    assert_eq!(after["values"]["core.activity_filters"], filters);
    assert_eq!(after["values"]["core.activity_explainer_seen"], true);
    // Kept in the device file, not the database.
    let device: Value = app.invoke("device_get", json!({})).unwrap();
    assert_eq!(device["look"]["activity_filters"], filters);
    assert_eq!(device["look"]["activity_explainer_seen"], true);
    let stored: i64 = app.with_db(|c| {
        c.query_row(
            "SELECT COUNT(*) FROM settings WHERE key LIKE 'activity_%'",
            [],
            |r| r.get(0),
        )
        .unwrap()
    });
    assert_eq!(stored, 0);
}

fn group(c: &Cluster) {
    let ids: Vec<String> = (0..2).map(|i| c[i].device_id()).collect();
    for (i, name) in ["Mac", "Phone"].iter().enumerate() {
        c[i].invoke::<()>("sync_rename", json!({ "name": name }))
            .unwrap();
        c[i].with_db(|db| {
            db.execute(
                "INSERT INTO sync_group(one, id) VALUES (1, 'group') ON CONFLICT DO NOTHING",
                [],
            )
            .unwrap();
            db.execute(
                "INSERT INTO sync_peers(id, name, paired_at) VALUES (?1, ?2, 1)",
                [ids[1 - i].as_str(), ["Mac", "Phone"][1 - i]],
            )
            .unwrap();
        });
    }
}

/// `[at, kind, title, line]` of every row: what both devices must agree on.
fn shared(page: &Value) -> Vec<Value> {
    rows(page)
        .iter()
        .map(|r| json!([r["at"], r["kind"], r["title"], r["line"]]))
        .collect()
}

#[test]
fn two_synced_devices_show_the_same_page_and_the_receiver_says_via_sync() {
    let c = Cluster::new(2);
    group(&c);
    at(&c[0], Cluster::START + MIN);
    let a = task(&c[0], "Made on the Mac");
    at(&c[1], Cluster::START + 2 * MIN);
    task(&c[1], "Made on the Phone");
    at(&c[0], Cluster::START + 3 * MIN);
    done(&c[0], &a);
    c.sync_all();

    let (mac, phone) = (page(&c[0], json!({})), page(&c[1], json!({})));
    assert_eq!(shared(&mac), shared(&phone));
    assert_eq!(rows(&mac).len(), 3);

    // Same rows, told from each side: what the other device made is "via Sync" and named.
    let from_phone = |p: &Value| -> Vec<(String, bool)> {
        rows(p)
            .iter()
            .map(|r| {
                (
                    r["device"].as_str().unwrap().to_owned(),
                    r["this_device"].as_bool().unwrap(),
                )
            })
            .collect()
    };
    assert_eq!(
        from_phone(&mac),
        [
            ("Mac".to_owned(), true),
            ("Phone".to_owned(), false),
            ("Mac".to_owned(), true)
        ]
    );
    assert_eq!(
        from_phone(&phone),
        [
            ("Mac".to_owned(), false),
            ("Phone".to_owned(), true),
            ("Mac".to_owned(), false)
        ]
    );
    let via_sync = page(&c[1], json!({ "sources": ["sync"] }));
    assert_eq!(
        brief(&via_sync),
        ["Made on the Mac: done", "Made on the Mac: created"]
    );
    let on_mac = page(&c[0], json!({ "sources": ["sync"] }));
    assert_eq!(brief(&on_mac), ["Made on the Phone: created"]);
    let by_phone = page(&c[0], json!({ "devices": [c[1].device_id()] }));
    assert_eq!(brief(&by_phone), ["Made on the Phone: created"]);
}

fn events(app: &TestApp) -> Receiver<()> {
    let (sink, received) = channel();
    tauri_specta::Event::listen(
        &app.handle(),
        move |_: tauri_specta::TypedEvent<crate::ActivityChangedEvent>| {
            let _ = sink.send(());
        },
    );
    received
}

#[test]
fn a_burst_of_writes_sends_one_changed_event_after_the_commit() {
    let app = TestApp::new();
    let received = events(&app);
    for i in 0..5 {
        task(&app, &format!("Task {i}"));
    }
    received
        .recv_timeout(Duration::from_secs(3))
        .expect("an event after the writes");
    // The window reads at once on the event: the rows are there.
    assert_eq!(rows(&page(&app, json!({}))).len(), 5);
    assert!(
        received.recv_timeout(Duration::from_millis(400)).is_err(),
        "one event for the burst"
    );
    task(&app, "Later");
    received
        .recv_timeout(Duration::from_secs(3))
        .expect("and another for the next write");
}

#[test]
fn a_page_after_nonsense_is_refused_and_an_unknown_zone_reads_nothing() {
    let app = TestApp::new();
    let refused = app
        .invoke::<Value>(
            "activity_page",
            json!({ "query": {}, "cursor": "nonsense", "limit": 10, "zone": "UTC" }),
        )
        .unwrap_err();
    assert_eq!(refused["code"], "validation");
    let zone = app
        .invoke::<Value>(
            "activity_page",
            json!({ "query": {}, "cursor": null, "limit": 10, "zone": "Not/AZone" }),
        )
        .map(|p| p["days"].as_array().unwrap().len());
    assert_eq!(zone, Ok(0), "an empty log has no days to misread");
}

// Shared rule fixtures: the same file runs against the browser mock in
// src/lib/ipc/mock-activity.test.ts (ADR 0009). Keep `run_rule_case` in step with `run` there.
const RULES: &str = include_str!("../../src/lib/ipc/fixtures/activity-rules.json");

/// `YYYY-MM-DD HH:MM` (UTC) as milliseconds.
fn instant(text: &str) -> i64 {
    let (day, time) = text.split_once(' ').unwrap();
    let (hour, minute) = time.split_once(':').unwrap();
    mnemora_core::local_time::day_start(day, "UTC").unwrap()
        + hour.parse::<i64>().unwrap() * HOUR
        + minute.parse::<i64>().unwrap() * MIN
}

fn run_rule_case(case: &Value) {
    let name = case["name"].as_str().unwrap();
    let zone = case["zone"].as_str().unwrap();
    let app = TestApp::new();
    let mut tasks: Vec<String> = Vec::new();
    for step in case["steps"].as_array().unwrap() {
        at(&app, instant(step["at"].as_str().unwrap()));
        let task = |key: &str| tasks[usize::try_from(step[key].as_u64().unwrap()).unwrap()].clone();
        match step["op"].as_str().unwrap() {
            "task_create" => tasks.push(self::task(&app, step["title"].as_str().unwrap())),
            "task_done" => done(&app, &task("task")),
            "task_reopen" => {
                app.invoke::<Value>(
                    "todo_task_reopen",
                    json!({ "id": task("task"), "undo": step["undo"].as_bool() }),
                )
                .unwrap();
            }
            "task_reorder" => {
                app.invoke::<Value>(
                    "todo_task_reorder",
                    json!({
                        "id": task("task"), "before": task("before_task"), "after": null,
                        "target": [{ "kind": "plain" }], "local": local()
                    }),
                )
                .unwrap();
            }
            "task_delete" => {
                app.invoke::<()>("todo_task_delete", json!({ "id": task("task") }))
                    .unwrap();
            }
            "entry_write" => {
                entry(
                    &app,
                    step["date"].as_str().unwrap(),
                    step["text"].as_str().unwrap(),
                );
            }
            other => panic!("{name}: unknown step {other}"),
        }
    }
    let mut next: Option<String> = None;
    for wanted in case["pages"].as_array().unwrap() {
        let mut query = wanted["query"].clone();
        if let Some(of) = query.get("item").and_then(|i| i["task"].as_u64()) {
            query["item"] = json!({ "module": "todo", "entity": "task", "id": tasks[usize::try_from(of).unwrap()] });
        }
        let cursor = (wanted["cursor"] == "previous").then(|| next.clone().unwrap());
        let limit = u32::try_from(wanted["limit"].as_u64().unwrap()).unwrap();
        let got = page_in(&app, query, cursor.as_deref(), limit, zone);
        let expect = &wanted["expect"];
        assert_eq!(json!(brief(&got)), expect["rows"], "{name}: rows");
        if !expect["days"].is_null() {
            let days: Vec<Value> = got["days"]
                .as_array()
                .unwrap()
                .iter()
                .map(|d| json!([d["date"], d["rows"].as_array().unwrap().len()]))
                .collect();
            assert_eq!(json!(days), expect["days"], "{name}: days");
        }
        assert_eq!(!got["next"].is_null(), expect["more"], "{name}: more");
        next = got["next"].as_str().map(str::to_owned);
    }
}

// ------------------------------------------------------------------------ an item's History

/// The raw `activity_item` answer.
fn item_in(app: &TestApp, entity: &str, id: &str, cursor: Option<&str>, limit: u32) -> Value {
    let module = if entity == "entry" { "journal" } else { "todo" };
    app.invoke(
        "activity_item",
        json!({
            "item": { "module": module, "entity": entity, "id": id },
            "cursor": cursor, "limit": limit, "zone": "UTC",
        }),
    )
    .unwrap()
}

/// `kind: line` of every row of an item's History, newest first.
fn story(app: &TestApp, entity: &str, id: &str) -> Vec<String> {
    rows(&item_in(app, entity, id, None, 100))
        .iter()
        .map(|r| {
            format!(
                "{}: {}",
                r["kind"].as_str().unwrap(),
                r["line"].as_str().unwrap()
            )
        })
        .collect()
}

#[test]
fn a_tasks_history_has_the_lines_it_always_had_and_its_comments() {
    let app = TestApp::new();
    at(&app, T0);
    let a = task(&app, "Call HDFC about card");
    at(&app, T0 + MIN);
    app.invoke::<Value>("todo_task_set_priority", json!({ "id": a, "priority": 1 }))
        .unwrap();
    at(&app, T0 + 2 * MIN);
    app.invoke::<Value>(
        "todo_comment_add",
        json!({ "taskId": a, "body": "Ring after lunch" }),
    )
    .unwrap();
    at(&app, T0 + 3 * MIN);
    done(&app, &a);

    assert_eq!(
        story(&app, "task", &a),
        [
            "done: Done",
            "commented: Commented",
            "priority: Priority P4 → P1",
            "created: Created"
        ]
    );
    let comment = rows(&item_in(&app, "task", &a, None, 10))
        .into_iter()
        .find(|r| r["kind"] == "commented")
        .unwrap();
    assert_eq!(comment["excerpt"], "Ring after lunch");
    assert_eq!(comment["title"], "Call HDFC about card");
}

#[test]
fn a_tasks_history_leaves_out_hidden_kinds_and_other_items() {
    let app = TestApp::new();
    at(&app, T0);
    let a = task(&app, "First");
    task(&app, "Second");
    let c = task(&app, "Third");
    at(&app, T0 + MIN);
    app.invoke::<Value>(
        "todo_task_reorder",
        json!({ "id": a, "before": c, "after": null, "target": [{ "kind": "plain" }], "local": local() }),
    )
    .unwrap();
    assert_eq!(story(&app, "task", &a), ["created: Created"]);
    assert_eq!(story(&app, "task", &c), ["created: Created"]);
}

#[test]
fn a_toast_undo_leaves_no_trace_in_the_tasks_history() {
    let app = TestApp::new();
    at(&app, T0);
    let a = task(&app, "Water plants");
    at(&app, T0 + MIN);
    done(&app, &a);
    at(&app, T0 + 2 * MIN);
    app.invoke::<Value>("todo_task_reopen", json!({ "id": a, "undo": true }))
        .unwrap();
    assert_eq!(story(&app, "task", &a), ["created: Created"]);
}

#[test]
fn history_rows_carry_the_tags_and_the_other_devices_name() {
    let c = Cluster::new(2);
    group(&c);
    at(&c[0], Cluster::START + MIN);
    let made: Value = c[0]
        .invoke(
            "todo_task_create",
            json!({ "title": "Typed in the Q box", "source": "quick_add" }),
        )
        .unwrap();
    let id = made["id"].as_str().unwrap().to_owned();
    at(&c[1], Cluster::START + 2 * MIN);
    c.sync_all();
    done(&c[1], &id);
    c.sync_all();

    let mine = rows(&item_in(&c[0], "task", &id, None, 10));
    let created = &mine[1];
    assert_eq!(created["source"], "quick_add");
    assert_eq!(created["this_device"], true);
    let ticked = &mine[0];
    assert_eq!(ticked["kind"], "done");
    assert_eq!(ticked["this_device"], false);
    assert_eq!(ticked["device"], "Phone");

    let theirs = rows(&item_in(&c[1], "task", &id, None, 10));
    assert_eq!(theirs[0]["this_device"], true);
    assert_eq!(theirs[1]["this_device"], false);
    assert_eq!(theirs[1]["device"], "Mac");
}

#[test]
fn an_items_history_pages_by_cursor() {
    let app = TestApp::new();
    at(&app, T0);
    let a = task(&app, "Pages");
    for (n, p) in [(1, 1), (2, 2), (3, 3)] {
        at(&app, T0 + n * MIN);
        app.invoke::<Value>("todo_task_set_priority", json!({ "id": a, "priority": p }))
            .unwrap();
    }
    let first = item_in(&app, "task", &a, None, 3);
    assert_eq!(rows(&first).len(), 3);
    let next = first["next"].as_str().unwrap().to_owned();
    let second = item_in(&app, "task", &a, Some(&next), 3);
    assert_eq!(
        rows(&second)
            .iter()
            .map(|r| r["kind"].clone())
            .collect::<Vec<_>>(),
        [json!("created")]
    );
    assert!(second["next"].is_null());
}

#[test]
fn an_entrys_history_is_written_edited_and_moved() {
    let app = TestApp::new();
    at(&app, T0);
    let e = entry(&app, "2026-10-21", "Slept badly, lunch with Anika");
    // A change within ten minutes of writing is a typo fix; this edit comes later.
    at(&app, T0 + 30 * MIN);
    app.invoke::<Value>(
        "journal_entry_update",
        json!({ "id": e, "text": "Slept badly, lunch with Anika. Then a long walk.", "sessionId": "s2" }),
    )
    .unwrap();
    at(&app, T0 + 40 * MIN);
    app.invoke::<Value>(
        "journal_entry_move",
        json!({ "id": e, "pageDate": "2026-10-20" }),
    )
    .unwrap();

    let kinds: Vec<String> = rows(&item_in(&app, "entry", &e, None, 10))
        .iter()
        .map(|r| r["kind"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(kinds, ["moved", "edited", "written"]);
    let all = rows(&item_in(&app, "entry", &e, None, 10));
    assert_eq!(all[1]["line"], "+4 words");
    assert!(all[1]["excerpt"].as_str().unwrap().contains("long walk"));
}

#[test]
fn history_of_an_unknown_item_is_empty_and_a_bad_cursor_is_refused() {
    let app = TestApp::new();
    assert!(rows(&item_in(&app, "task", "nope", None, 10)).is_empty());
    let err = app
        .invoke::<Value>(
            "activity_item",
            json!({ "item": { "module": "todo", "entity": "task", "id": "x" },
                    "cursor": "junk", "limit": 5, "zone": "UTC" }),
        )
        .unwrap_err();
    assert_eq!(err["code"], "validation");
}

#[test]
fn the_shared_rules_hold() {
    let rules: Value = serde_json::from_str(RULES).unwrap();
    for case in rules["cases"].as_array().unwrap() {
        run_rule_case(case);
    }
}
