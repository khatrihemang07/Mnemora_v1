//! Command-layer tests for the Activity page's commands (`activity_page`, `activity_item`,
//! `activity_options`, `activity_summary`), through the app's real commands with the clock frozen
//! (ADR 0009, 0021). The shared rule fixture `src/lib/ipc/fixtures/activity-rules.json` runs here
//! and against the browser mock (`mock-activity.test.ts`); keep `run_rule_case` in step with
//! `run` there.

use mnemora_core::local_time;
use serde_json::{Value, json};

use crate::ai_tools_tests::{seed_entry, seed_task};
use crate::test_support::TestApp;

const RULES: &str = include_str!("../../src/lib/ipc/fixtures/activity-rules.json");
const DAY: i64 = 86_400_000;
const T0: i64 = 1_792_000_000_000;

fn local() -> Value {
    json!({ "today": "2026-10-21", "now": "14:05", "offset_min": 0 })
}

/// `at` (`YYYY-MM-DD HH:MM`, UTC) in epoch milliseconds.
pub(crate) fn ms_of(at: &str) -> i64 {
    let (day, time) = at.split_once(' ').unwrap();
    let (h, m) = time.split_once(':').unwrap();
    local_time::day_start(day, "UTC").unwrap()
        + h.parse::<i64>().unwrap() * 3_600_000
        + m.parse::<i64>().unwrap() * 60_000
}

fn page_in(app: &TestApp, query: &Value, cursor: Option<&str>, limit: u32, zone: &str) -> Value {
    app.invoke(
        "activity_page",
        json!({ "query": query, "cursor": cursor, "limit": limit, "zone": zone }),
    )
    .unwrap()
}

fn page(app: &TestApp, query: &Value) -> Value {
    page_in(app, query, None, 200, "UTC")
}

fn rows_of(page: &Value) -> Vec<Value> {
    page["days"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|d| d["rows"].as_array().unwrap().clone())
        .collect()
}

/// The rows as `title: kind`, newest first: the shape the fixture expects.
fn briefs(page: &Value) -> Vec<String> {
    rows_of(page)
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

fn kinds(page: &Value) -> Vec<String> {
    rows_of(page)
        .iter()
        .map(|r| r["kind"].as_str().unwrap().to_owned())
        .collect()
}

fn days(page: &Value) -> Vec<(String, usize)> {
    page["days"]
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
}

fn complete(app: &TestApp, id: &str) {
    app.invoke::<Value>("todo_task_complete", json!({ "id": id, "local": local() }))
        .unwrap();
}

fn reopen(app: &TestApp, id: &str, undo: bool) {
    app.invoke::<Value>("todo_task_reopen", json!({ "id": id, "undo": undo }))
        .unwrap();
}

/// Runs one step of the fixture on `app`: its clock stands at the step's `at`.
pub(crate) fn apply(app: &TestApp, step: &Value, tasks: &mut Vec<String>) {
    let at = step["at"].as_str().unwrap();
    app.clock().freeze(ms_of(at));
    let task = |step: &Value, key: &str| {
        tasks[usize::try_from(step[key].as_u64().unwrap()).unwrap()].clone()
    };
    match step["op"].as_str().unwrap() {
        "task_create" => tasks.push(seed_task(
            app,
            step["title"].as_str().unwrap(),
            step["due"].as_str(),
        )),
        "task_set_due" => {
            app.invoke::<Value>(
                "todo_task_set_when",
                json!({ "id": task(step, "task"), "date": step["date"], "time": null,
                        "repeat": null, "local": local() }),
            )
            .unwrap();
        }
        "undo" => {
            let wanted = step["of"].as_str().unwrap();
            let all = page(app, &json!({}));
            // Rows come newest first; `nth` counts from the oldest.
            let mut matching: Vec<Value> = rows_of(&all)
                .into_iter()
                .filter(|r| {
                    format!(
                        "{}: {}",
                        r["title"].as_str().unwrap(),
                        r["kind"].as_str().unwrap()
                    ) == wanted
                })
                .collect();
            matching.reverse();
            let row = &matching[usize::try_from(step["nth"].as_u64().unwrap_or(0)).unwrap()];
            app.invoke::<Value>("activity_undo", json!({ "record": row["record"] }))
                .unwrap();
        }
        "task_done" => complete(app, &task(step, "task")),
        "task_reopen" => reopen(
            app,
            &task(step, "task"),
            step["undo"].as_bool().unwrap_or(false),
        ),
        "task_reorder" => {
            let moved = task(step, "task");
            let below = task(step, "before_task");
            app.invoke::<Value>(
                "todo_task_reorder",
                json!({ "id": moved, "before": null, "after": below,
                        "target": [{ "kind": "plain" }], "local": local() }),
            )
            .unwrap();
        }
        "task_delete" => {
            app.invoke::<()>("todo_task_delete", json!({ "id": task(step, "task") }))
                .unwrap();
        }
        "entry_write" => {
            seed_entry(
                app,
                step["date"].as_str().unwrap(),
                step["text"].as_str().unwrap(),
            );
        }
        "setting_save" => app.set_pref(step["key"].as_str().unwrap(), step["value"].clone()),
        "saved_question_add" => {
            app.invoke::<Value>("ai_saved_create", json!({ "text": step["text"] }))
                .unwrap();
        }
        other => panic!("unknown step {other}"),
    }
}

/// One case of the shared fixture.
fn run_rule_case(case: &Value) {
    let name = case["name"].as_str().unwrap();
    let zone = case["zone"].as_str().unwrap();
    let app = TestApp::new();
    let mut tasks = Vec::new();
    for step in case["steps"].as_array().unwrap() {
        apply(&app, step, &mut tasks);
    }
    app.clock().freeze(T0 + 400 * DAY);
    let mut next: Option<String> = None;
    for wanted in case["pages"].as_array().unwrap() {
        let mut query = wanted["query"].clone();
        if let Some(n) = query["item"]["task"].as_u64() {
            query["item"] = json!({ "module": "todo", "entity": "task", "id": tasks[usize::try_from(n).unwrap()] });
        }
        let cursor = (wanted["cursor"] == "previous").then(|| next.clone().unwrap());
        let got = page_in(
            &app,
            &query,
            cursor.as_deref(),
            u32::try_from(wanted["limit"].as_u64().unwrap()).unwrap(),
            zone,
        );
        let expect = &wanted["expect"];
        assert_eq!(json!(briefs(&got)), expect["rows"], "{name}: rows");
        if expect["days"].is_array() {
            let got_days: Vec<Value> = days(&got).iter().map(|(d, n)| json!([d, n])).collect();
            assert_eq!(json!(got_days), expect["days"], "{name}: days");
        }
        assert_eq!(!got["next"].is_null(), expect["more"], "{name}: more");
        next = got["next"].as_str().map(str::to_owned);
    }
}

#[test]
fn the_shared_rules_hold_through_the_commands() {
    let rules: Value = serde_json::from_str(RULES).unwrap();
    let cases = rules["cases"].as_array().unwrap();
    assert!(cases.len() >= 10, "the fixture lost its cases");
    for case in cases {
        run_rule_case(case);
    }
}

#[test]
fn a_toast_undo_nets_out_and_a_later_reversal_by_hand_shows() {
    let app = TestApp::new();
    app.clock().freeze(T0);
    let id = seed_task(&app, "Water plants", None);
    app.clock().advance(60_000);
    complete(&app, &id);
    app.clock().advance(60_000);
    reopen(&app, &id, true);
    assert_eq!(kinds(&page(&app, &json!({}))), ["created"]);

    app.clock().advance(60_000);
    complete(&app, &id);
    app.clock().advance(60_000);
    reopen(&app, &id, false);
    assert_eq!(
        kinds(&page(&app, &json!({}))),
        ["reopened", "done", "created"]
    );
    // The same answer from the item's own History.
    let history: Value = app
        .invoke(
            "activity_item",
            json!({ "item": { "module": "todo", "entity": "task", "id": id },
                    "cursor": null, "limit": 50, "zone": "UTC" }),
        )
        .unwrap();
    assert_eq!(kinds(&history), ["reopened", "done", "created"]);
}

#[test]
fn pages_follow_the_cursor_without_gaps_and_stay_put_when_a_newer_row_arrives() {
    let app = TestApp::new();
    let mut made = Vec::new();
    for n in 0..7 {
        app.clock().freeze(T0 + n * 20 * 3_600_000);
        made.push(seed_task(&app, &format!("Task {n}"), None));
    }
    let all = page(&app, &json!({}));
    let all_rows: Vec<String> = rows_of(&all)
        .iter()
        .map(|r| r["key"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(all_rows.len(), 7);
    assert!(
        all_rows.windows(2).all(|w| w[0] > w[1]),
        "keys sort newest first"
    );
    // Days are newest first, each holding its own rows.
    let day_list = days(&all);
    assert!(day_list.windows(2).all(|w| w[0].0 > w[1].0));
    assert_eq!(day_list.iter().map(|d| d.1).sum::<usize>(), 7);

    let first = page_in(&app, &json!({}), None, 3, "UTC");
    assert_eq!(first["top"], json!(all_rows[0]));
    assert_eq!(first["next"], json!(all_rows[2]));
    // A newer row arrives between the two reads: the next page is what it was.
    app.clock().freeze(T0 + 10 * DAY);
    seed_task(&app, "Newest", None);
    let second = page_in(&app, &json!({}), first["next"].as_str(), 3, "UTC");
    assert!(second["top"].is_null(), "only the first page has a top");
    let second_keys: Vec<_> = rows_of(&second).iter().map(|r| r["key"].clone()).collect();
    assert_eq!(json!(second_keys), json!(all_rows[3..6]));
    let third = page_in(&app, &json!({}), second["next"].as_str(), 3, "UTC");
    assert_eq!(rows_of(&third).len(), 1);
    assert!(third["next"].is_null());

    let bad: Result<Value, Value> = app.invoke(
        "activity_page",
        json!({ "query": {}, "cursor": "nonsense", "limit": 3, "zone": "UTC" }),
    );
    assert_eq!(bad.unwrap_err()["code"], "validation");
}

#[test]
fn filters_narrow_by_kind_device_and_words() {
    let c = crate::sync_address_tests::group(2);
    let (a, b) = (&c[0], &c[1]);
    let (a_id, b_id) = (a.device_id(), b.device_id());
    a.clock().advance(60_000);
    let quick: Value = a
        .invoke(
            "todo_task_create",
            json!({ "title": "Call HDFC", "source": "quick_add" }),
        )
        .unwrap();
    let kept = seed_task(a, "Delete me", None);
    a.invoke::<()>("todo_task_delete", json!({ "id": kept }))
        .unwrap();
    seed_entry(b, "2026-10-21", "Slept badly");
    c.sync_all();
    assert!(quick["id"].is_string());

    // module:kind names one Module's kind; a bare kind names it in every Module.
    let named = |kind: &str| kinds(&page(a, &json!({ "kinds": [kind] })));
    assert_eq!(named("todo:deleted"), ["deleted"]);
    assert!(named("journal:deleted").is_empty());
    assert_eq!(named("created").len(), 2);
    // Devices.
    let by = |device: &str| briefs(&page(a, &json!({ "devices": [device] })));
    assert_eq!(by(&b_id), ["Slept badly: written"]);
    assert!(by(&a_id).iter().all(|r| !r.contains("Slept")));
    // A `sources` filter from an older client is ignored.
    let ignored = briefs(&page(a, &json!({ "sources": ["widget"] })));
    assert_eq!(ignored.len(), 4);
    // Words.
    assert_eq!(
        briefs(&page(a, &json!({ "words": "hdfc call" }))),
        ["Call HDFC: created"]
    );
    assert!(briefs(&page(a, &json!({ "words": "nothing like this" }))).is_empty());
}

#[test]
fn hidden_kinds_show_only_when_named() {
    let app = TestApp::new();
    app.clock().freeze(T0);
    let (a, b) = (seed_task(&app, "A", None), seed_task(&app, "B", None));
    app.clock().advance(60_000);
    app.invoke::<Value>(
        "todo_task_reorder",
        json!({ "id": a, "before": null, "after": b,
                "target": [{ "kind": "plain" }], "local": local() }),
    )
    .unwrap();
    app.set_pref("core.week_start", json!("sun"));
    let options: Value = app.invoke("activity_options", json!({})).unwrap();
    let hidden: Vec<String> = options["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|k| k["hidden"] == true)
        .map(|k| {
            format!(
                "{}:{}",
                k["module"].as_str().unwrap(),
                k["kind"].as_str().unwrap()
            )
        })
        .collect();
    assert!(hidden.contains(&"todo:reordered".to_owned()));
    assert!(hidden.contains(&"settings:settings".to_owned()));
    assert_eq!(kinds(&page(&app, &json!({}))), ["created", "created"]);
    assert_eq!(
        kinds(&page(&app, &json!({ "kinds": ["todo:reordered"] }))),
        ["reordered"]
    );
    assert_eq!(
        kinds(&page(&app, &json!({ "kinds": ["settings"] }))),
        ["settings"]
    );
}

#[test]
fn the_days_with_activity_are_counted_in_one_call_under_the_pages_own_filters() {
    let app = TestApp::new();
    app.clock().freeze(T0);
    let (a, b) = (seed_task(&app, "A", None), seed_task(&app, "B", None));
    app.clock().advance(60_000);
    app.invoke::<Value>(
        "todo_task_reorder",
        json!({ "id": a, "before": null, "after": b,
                "target": [{ "kind": "plain" }], "local": local() }),
    )
    .unwrap();
    app.clock().freeze(T0 + 3 * DAY);
    seed_task(&app, "C", None);
    let first = local_time::day(T0, "UTC").unwrap();
    let third = local_time::day(T0 + 3 * DAY, "UTC").unwrap();
    let counted = |query: Value| -> Vec<(String, u64)> {
        let days: Vec<Value> = app
            .invoke("activity_days", json!({ "query": query, "zone": "UTC" }))
            .unwrap();
        days.iter()
            .map(|d| {
                (
                    d["date"].as_str().unwrap().to_owned(),
                    d["count"].as_u64().unwrap(),
                )
            })
            .collect()
    };
    // The hidden reorder is not counted, exactly as the page leaves it out.
    assert_eq!(counted(json!({})), [(first.clone(), 2), (third.clone(), 1)]);
    // The range and the Module filter narrow it like the page's own query.
    assert_eq!(
        counted(json!({ "from": third, "to": third })),
        [(third.clone(), 1)]
    );
    assert!(counted(json!({ "modules": ["journal"] })).is_empty());
}

#[test]
fn the_options_offer_the_devices_and_no_sources() {
    let c = crate::sync_address_tests::group(2);
    let options: Value = c[0].invoke("activity_options", json!({})).unwrap();
    let devices: Vec<(String, bool)> = options["devices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d["name"].as_str().unwrap().to_owned(),
                d["this_device"] == true,
            )
        })
        .collect();
    assert_eq!(
        devices,
        [("Mac".to_owned(), true), ("Pixel 8".to_owned(), false)]
    );
    assert!(options.get("sources").is_none(), "{options}");
}

/// A page's rows cut to what is the same on every device: not what a device is called.
fn same_everywhere(page: &Value) -> Vec<Value> {
    rows_of(page)
        .into_iter()
        .map(|mut r| {
            let this = r.as_object_mut().unwrap();
            this.remove("this_device");
            this.remove("device");
            Value::Object(this.clone())
        })
        .collect()
}

#[test]
fn two_synced_devices_read_the_same_page_and_the_receiver_sees_the_other_devices_rows_via_sync() {
    let c = crate::sync_address_tests::group(2);
    let (a, b) = (&c[0], &c[1]);
    a.clock().advance(60_000);
    let task = seed_task(a, "Water plants", None);
    a.clock().advance(60_000);
    complete(a, &task);
    b.clock().advance(60_000);
    seed_entry(b, "2026-10-21", "Slept badly");
    c.sync_all();

    let (on_a, on_b) = (page(a, &json!({})), page(b, &json!({})));
    assert_eq!(rows_of(&on_a).len(), 3);
    assert_eq!(same_everywhere(&on_a), same_everywhere(&on_b));
    assert_eq!(on_a["top"], on_b["top"]);

    // On the receiver the other device's rows are `this_device: false`, and named for the device.
    let theirs: Vec<Value> = rows_of(&on_b)
        .into_iter()
        .filter(|r| r["device_id"] == json!(a.device_id()))
        .collect();
    assert_eq!(theirs.len(), 2);
    assert!(
        theirs
            .iter()
            .all(|r| r["this_device"] == false && r["device"] == "Mac")
    );
    // No row carries a source.
    assert!(rows_of(&on_a).iter().all(|r| r["source"].is_null()));
}

#[test]
fn the_summary_is_one_sentence_of_the_day_the_client_names() {
    let app = TestApp::new();
    app.clock().freeze(ms_of("2026-10-21 09:00"));
    let sentence = |today: &str| -> String {
        app.invoke::<Value>("activity_summary", json!({ "zone": "UTC", "today": today }))
            .unwrap()["sentence"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(sentence("2026-10-21"), "Today so far: nothing yet.");
    seed_entry(&app, "2026-10-21", "Slept badly");
    app.clock().advance(60_000);
    let a = seed_task(&app, "A", None);
    app.clock().advance(60_000);
    let b = seed_task(&app, "B", None);
    complete(&app, &a);
    complete(&app, &b);
    assert_eq!(
        sentence("2026-10-21"),
        "Today so far: 1 Entry written, 2 Tasks done, 2 added."
    );
    assert_eq!(sentence("2026-10-22"), "Today so far: nothing yet.");
    let bad: Result<Value, Value> = app.invoke(
        "activity_summary",
        json!({ "zone": "UTC", "today": "soon" }),
    );
    assert_eq!(bad.unwrap_err()["code"], "validation");
}

#[test]
fn the_summary_leaves_out_what_was_undone_until_it_is_done_again() {
    let app = TestApp::new();
    app.clock().freeze(ms_of("2026-10-21 09:00"));
    let sentence = || -> String {
        app.invoke::<Value>(
            "activity_summary",
            json!({ "zone": "UTC", "today": "2026-10-21" }),
        )
        .unwrap()["sentence"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let entry = seed_entry(&app, "2026-10-21", "Slept badly");
    app.clock().advance(60_000);
    let a = seed_task(&app, "A", None);
    app.clock().advance(60_000);
    let b = seed_task(&app, "B", None);
    complete(&app, &a);
    complete(&app, &b);
    assert_eq!(
        sentence(),
        "Today so far: 1 Entry written, 2 Tasks done, 2 added."
    );
    let origin = |entity: &str, id: &str, last: bool| {
        app.with_db(|conn| {
            let log = mnemora_core::changelog::read(conn, entity, id).unwrap();
            let record = if last { log.last() } else { log.first() };
            record.unwrap().origin.clone()
        })
    };
    // Undo A's completion and the Entry's creation: both rows stay in Activity, not in the sentence.
    let done = origin("todo_task", &a, true);
    let written = origin("journal_entry", &entry, false);
    let undo = |record: &mnemora_core::changelog::RecordRef| -> Value {
        app.clock().advance(60_000);
        app.invoke("activity_undo", json!({ "record": record }))
            .unwrap()
    };
    let undone_done = undo(&done);
    undo(&written);
    assert_eq!(sentence(), "Today so far: 1 Task done, 2 added.");
    // Undoing the Undo does the first change again, and it counts again.
    let redo: mnemora_core::changelog::RecordRef =
        serde_json::from_value(undone_done["new_record"].clone()).unwrap();
    undo(&redo);
    assert_eq!(sentence(), "Today so far: 2 Tasks done, 2 added.");
}
