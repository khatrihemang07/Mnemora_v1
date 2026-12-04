//! The marks the change log keeps on records (ADR 0021): where a change came from, which record
//! an Undo reverses, and what a back-fill is. Driven through the app's real commands and the
//! widget's bridge (ADR 0009); the log is read back with `changelog::read`.

use mnemora_core::changelog::{self, Record, RecordRef};
use mnemora_todo::LocalNow;
use serde_json::{Value, json};

use mnemora_sync::PairingHost;

use crate::sync::AppHost;
use crate::test_support::{Cluster, TestApp};
use crate::widget::source::Live;
use crate::widget::{Source, handle};

const TODAY: &str = "2026-10-21";
const TASK: &str = "todo_task";

fn local() -> Value {
    json!({ "today": TODAY, "now": "14:05", "offset_min": 0 })
}

fn create(app: &TestApp, extra: Value) -> String {
    let mut args = json!({ "title": "Marked" });
    args.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    let task: Value = app.invoke("todo_task_create", args).unwrap();
    task["id"].as_str().unwrap().to_owned()
}

fn log(app: &TestApp, id: &str) -> Vec<Record> {
    app.with_db(|db| changelog::read(db, TASK, id).unwrap())
}

fn widget(app: &TestApp, request: &Value) -> Value {
    let live = Live::new(app.handle());
    let source: &dyn Source = &live;
    serde_json::from_str(&handle(source, &request.to_string())).unwrap()
}

#[test]
fn a_task_ticked_on_the_widget_is_marked_widget() {
    let app = TestApp::new();
    let id = create(&app, json!({}));
    let reply = widget(
        &app,
        &json!({ "method": "complete", "id": id, "tick_steps": null, "local": local() }),
    );
    assert_eq!(reply["ok"]["kind"], "completed", "{reply}");
    let records = log(&app, &id);
    assert_eq!(records[0].source, None, "made in the app");
    assert_eq!(records.last().unwrap().source.as_deref(), Some("widget"));
}

#[test]
fn a_task_added_on_the_widget_is_marked_widget() {
    let app = TestApp::new();
    let reply = widget(
        &app,
        &json!({ "method": "add", "text": "From the widget", "view": "inbox", "local": local() }),
    );
    let id = reply["ok"]["task"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("{reply}"));
    assert_eq!(log(&app, id)[0].source.as_deref(), Some("widget"));
}

#[test]
fn undoing_a_widget_tick_names_the_record_it_reverses() {
    let app = TestApp::new();
    let id = create(&app, json!({}));
    let done = widget(
        &app,
        &json!({ "method": "complete", "id": id, "tick_steps": null, "local": local() }),
    );
    let ticked = log(&app, &id).last().unwrap().origin.clone();
    let undone = widget(
        &app,
        &json!({ "method": "undo", "token": done["ok"]["token"] }),
    );
    assert!(undone["ok"].is_object(), "{undone}");
    let last = log(&app, &id).pop().unwrap();
    assert_eq!(last.undo_of, Some(ticked));
    assert_eq!(last.source.as_deref(), Some("widget"));
}

#[test]
fn only_the_quick_add_box_marks_a_created_task() {
    let app = TestApp::new();
    let quick = create(&app, json!({ "source": "quick_add" }));
    let typed = create(&app, json!({}));
    let nonsense = create(&app, json!({ "source": "hacker" }));
    assert_eq!(log(&app, &quick)[0].source.as_deref(), Some("quick_add"));
    assert_eq!(log(&app, &typed)[0].source, None);
    assert_eq!(
        log(&app, &nonsense)[0].source,
        None,
        "unknown sources are dropped"
    );
}

#[test]
fn a_toast_undo_names_the_latest_record_of_the_task_and_a_plain_call_does_not() {
    let app = TestApp::new();
    let id = create(&app, json!({}));
    let done = |app: &TestApp| {
        app.invoke::<Value>("todo_task_complete", json!({ "id": id, "local": local() }))
            .unwrap()
    };
    done(&app);
    let completion = log(&app, &id).last().unwrap().origin.clone();
    app.invoke::<Value>("todo_task_reopen", json!({ "id": id, "undo": true }))
        .unwrap();
    let reopened = log(&app, &id).pop().unwrap();
    assert_eq!(reopened.undo_of, Some(completion));
    assert_eq!(reopened.source, None);

    done(&app);
    app.invoke::<Value>("todo_task_reopen", json!({ "id": id }))
        .unwrap();
    assert_eq!(
        log(&app, &id).pop().unwrap().undo_of,
        None,
        "a reversal made by hand is an ordinary change"
    );
}

#[test]
fn quick_edit_undo_always_marks_the_undo() {
    let app = TestApp::new();
    let id = create(&app, json!({}));
    let edit = json!({ "title": "Marked", "date": null, "time": null, "repeat": null,
                       "priority": 1, "notes": "", "understood": null });
    let old = json!({ "title": "Marked", "date": null, "time": null, "repeat": null,
                      "priority": 4, "notes": "", "understood": null });
    app.invoke::<Value>(
        "todo_task_quick_edit",
        json!({ "id": id, "edit": edit, "local": local() }),
    )
    .unwrap();
    let edited = log(&app, &id).last().unwrap().origin.clone();
    app.invoke::<Value>(
        "todo_task_quick_edit_undo",
        json!({ "id": id, "edit": old, "local": local() }),
    )
    .unwrap();
    let last = log(&app, &id).pop().unwrap();
    assert_eq!(last.undo_of, Some(edited));
}

#[test]
fn a_record_that_syncs_keeps_its_marks() {
    let cluster = Cluster::new(2);
    let id = create(&cluster[0], json!({ "source": "quick_add" }));
    cluster[0]
        .invoke::<Value>("todo_task_complete", json!({ "id": id, "local": local() }))
        .unwrap();
    cluster[0]
        .invoke::<Value>("todo_task_reopen", json!({ "id": id, "undo": true }))
        .unwrap();
    cluster.sync(0, 1);
    let mine = log(&cluster[0], &id);
    let theirs = log(&cluster[1], &id);
    assert_eq!(mine.len(), theirs.len());
    for (a, b) in mine.iter().zip(&theirs) {
        assert_eq!(
            (&a.source, &a.undo_of, &a.origin),
            (&b.source, &b.undo_of, &b.origin)
        );
    }
    assert_eq!(theirs[0].source.as_deref(), Some("quick_add"));
    let device = cluster[0].device_id();
    assert_eq!(
        theirs
            .last()
            .unwrap()
            .undo_of
            .as_ref()
            .map(|r| r.device.as_str()),
        Some(device.as_str())
    );
}

#[test]
fn a_list_merged_by_sync_is_marked_automatic_and_the_users_own_changes_are_not() {
    let cluster = Cluster::new(2);
    let named = |app: &TestApp, name: &str| -> Value {
        // List ids are UUIDv7 from the real clock: a pause makes "older" unambiguous.
        std::thread::sleep(std::time::Duration::from_millis(3));
        app.invoke("todo_list_create", json!({ "name": name }))
            .unwrap()
    };
    named(&cluster[0], "Groceries");
    named(&cluster[1], "GROCERIES");
    cluster.sync(0, 1);
    cluster.sync(0, 1);
    let marks = |app: &TestApp, op: &str| -> Vec<Option<String>> {
        app.with_db(|db| {
            db.prepare("SELECT source FROM change_log WHERE entity = 'todo_list' AND op = ?1")
                .unwrap()
                .query_map([op], |r| r.get(0))
                .unwrap()
                .map(Result::unwrap)
                .collect()
        })
    };
    for d in 0..2 {
        let deletes = marks(&cluster[d], "delete");
        assert!(
            !deletes.is_empty() && deletes.iter().all(|s| s.as_deref() == Some("automatic")),
            "the merge deletes the newer List, on device {d}: {deletes:?}"
        );
        assert!(
            marks(&cluster[d], "create").iter().all(Option::is_none),
            "typed Lists stay unmarked"
        );
    }
}

#[test]
fn a_back_filled_task_is_marked_and_shown_at_its_created_date() {
    let app = TestApp::syncing();
    let long_ago = Cluster::START - 3_600_000 * 24;
    app.clock().freeze(long_ago);
    let id = create(&app, json!({}));
    let created = app
        .invoke::<Value>("todo_task", json!({ "id": id }))
        .unwrap()["created_at"]
        .as_i64()
        .unwrap();
    // As if the log never heard of it: rows from before the log recorded everything.
    app.with_db(|db| {
        db.execute("DELETE FROM change_log WHERE entity = 'todo_task'", [])
            .unwrap()
    });
    app.clock().freeze(Cluster::START);
    AppHost::new(app.handle(), false)
        .unwrap()
        .holdings()
        .unwrap();
    let records = log(&app, &id);
    assert_eq!(records.len(), 1);
    assert!(records[0].backfilled);
    assert_eq!(records[0].existed_at, Some(created));
    let shown =
        app.with_db(|db| changelog::read_when(db, Some(&["todo"]), created, created + 1).unwrap());
    assert_eq!(shown.len(), 1, "read_when finds it at the created date");
}

#[test]
fn a_record_ref_names_the_device_and_the_sequence() {
    let app = TestApp::new();
    let id = create(&app, json!({}));
    let record = log(&app, &id).pop().unwrap();
    assert_eq!(
        record.origin,
        RecordRef {
            device: app.device_id(),
            seq: record.origin.seq
        }
    );
    let _: LocalNow = serde_json::from_value(local()).unwrap();
}
