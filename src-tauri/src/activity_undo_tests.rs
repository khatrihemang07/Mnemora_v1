//! Command-layer tests for Undo from Activity (`activity_undo`, `activity_use_instead`, ADR 0028):
//! real commands on real Tasks and Entries, the change log read back, Activity rows checked for
//! `undoable`, and one scenario across two devices (ADR 0009).

use mnemora_core::changelog::{self, Mark, RecordRef, Source};
use serde_json::{Value, json};

use crate::ai_tools_tests::{seed_entry, seed_task};
use crate::test_support::{Cluster, TestApp};

const FRI: &str = "2026-10-30";
const MON: &str = "2026-11-02";
const WED: &str = "2026-11-04";

fn local() -> Value {
    json!({ "today": "2026-10-25", "now": "14:05", "offset_min": 0 })
}

fn set_due(app: &TestApp, id: &str, date: &str) {
    app.invoke::<Value>(
        "todo_task_set_when",
        json!({ "id": id, "date": date, "time": null, "repeat": null, "local": local() }),
    )
    .unwrap();
}

/// The same, as the AI makes it.
fn ai_set_due(app: &TestApp, id: &str, date: &str) {
    changelog::marked_by(Source::Ai, "run/c/q", || set_due(app, id, date));
}

fn rename(app: &TestApp, id: &str, title: &str, notes: &str, session: &str) {
    app.invoke::<Value>(
        "todo_task_update",
        json!({ "id": id, "title": title, "notes": notes, "sessionId": session, "undo": null }),
    )
    .unwrap();
}

fn task(app: &TestApp, id: &str) -> Value {
    app.invoke("todo_task", json!({ "id": id })).unwrap()
}

fn log(app: &TestApp, entity: &str, id: &str) -> Vec<changelog::Record> {
    app.with_db(|conn| changelog::read(conn, entity, id).unwrap())
}

/// The record `n` from the end of an item's log (0 is the newest).
fn nth_last(app: &TestApp, entity: &str, id: &str, n: usize) -> RecordRef {
    let records = log(app, entity, id);
    records[records.len() - 1 - n].origin.clone()
}

fn undo(app: &TestApp, record: &RecordRef) -> Result<Value, Value> {
    app.invoke("activity_undo", json!({ "record": record }))
}

fn entry_update(app: &TestApp, id: &str, text: &str, session: &str) {
    app.invoke::<Value>(
        "journal_entry_update",
        json!({ "id": id, "text": text, "sessionId": session }),
    )
    .unwrap();
}

fn entry_bodies(app: &TestApp, date: &str) -> Vec<String> {
    app.with_db(|conn| {
        mnemora_journal::list_pages(conn, Some(date), 1, mnemora_journal::PageDirection::From)
            .unwrap()
    })
    .into_iter()
    .filter(|p| p.date == date)
    .flat_map(|p| p.entries)
    .map(|e| e.body)
    .collect()
}

fn rows_of(app: &TestApp, module: &str, entity: &str, id: &str) -> Vec<Value> {
    let page: Value = app
        .invoke(
            "activity_item",
            json!({ "item": { "module": module, "entity": entity, "id": id },
                    "cursor": null, "limit": 50, "zone": "UTC" }),
        )
        .unwrap();
    page["days"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|d| d["rows"].as_array().unwrap().clone())
        .collect()
}

#[test]
fn undo_puts_back_a_due_date_nobody_touched_and_is_a_row_of_its_own() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", Some(FRI));
    set_due(&app, &id, MON);
    let change = nth_last(&app, "todo_task", &id, 0);

    let result = undo(&app, &change).unwrap();

    assert_eq!(task(&app, &id)["due_date"], FRI);
    assert_eq!(result["clashes"], json!([]));
    assert_eq!(result["had_later_edits"], false);
    assert_eq!(
        result["new_record"],
        json!(nth_last(&app, "todo_task", &id, 0))
    );
    // The change shows and the Undo shows beside it: nothing is netted away.
    let rows = rows_of(&app, "todo", "task", &id);
    let due: Vec<&Value> = rows.iter().filter(|r| r["kind"] == "due").collect();
    assert_eq!(due.len(), 2, "{rows:?}");
    let undone = due.iter().find(|r| r["source"] == "undo").unwrap();
    assert_eq!(undone["undoes"], json!(change));
    assert_eq!(undone["undoable"], true);
    assert!(due.iter().all(|r| r["undoable"] == true));
}

#[test]
fn a_later_change_to_the_same_field_loses_and_is_reported_while_other_edits_stay() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", Some(FRI));
    ai_set_due(&app, &id, MON);
    let by_ai = nth_last(&app, "todo_task", &id, 0);
    set_due(&app, &id, WED);
    rename(&app, &id, "Book the dentist", "", "s1");

    let result = undo(&app, &by_ai).unwrap();

    let now = task(&app, &id);
    assert_eq!(now["due_date"], FRI, "the before value wins");
    assert_eq!(now["title"], "Book the dentist", "the rename is kept");
    assert_eq!(
        result["clashes"],
        json!([{ "field": "due_date", "replaced": WED, "put_back": FRI }])
    );

    // "Use Wed instead" is one more change: the due date is Wed again, the title still yours.
    let undo_record: RecordRef = serde_json::from_value(result["new_record"].clone()).unwrap();
    let again: Value = app
        .invoke(
            "activity_use_instead",
            json!({ "undo": undo_record, "fields": ["due_date"] }),
        )
        .unwrap();
    assert_eq!(task(&app, &id)["due_date"], WED);
    assert_eq!(task(&app, &id)["title"], "Book the dentist");
    assert_eq!(again["clashes"], json!([]));
    // It is the person's own change, not another Undo.
    let newest = log(&app, "todo_task", &id).pop().unwrap();
    assert_eq!(newest.source_kind(), None);
}

#[test]
fn an_append_is_taken_out_and_a_typo_fixed_elsewhere_stays() {
    let app = TestApp::new();
    let id = seed_entry(&app, "2026-10-21", "A tpyo here.\nSecond line.\n");
    entry_update(
        &app,
        &id,
        "A tpyo here.\nSecond line.\nAppended by AI.\n",
        "s1",
    );
    let append = nth_last(&app, "journal_entry", &id, 0);
    entry_update(
        &app,
        &id,
        "A typo here.\nSecond line.\nAppended by AI.\n",
        "s2",
    );

    let result = undo(&app, &append).unwrap();

    assert_eq!(
        entry_bodies(&app, "2026-10-21"),
        ["A typo here.\nSecond line.\n"]
    );
    assert_eq!(result["clashes"], json!([]));
}

#[test]
fn overlapping_text_puts_the_before_text_back_whole_and_says_so() {
    let app = TestApp::new();
    let id = seed_entry(&app, "2026-10-21", "First.\n");
    entry_update(&app, &id, "First.\nAppended.\n", "s1");
    let append = nth_last(&app, "journal_entry", &id, 0);
    entry_update(&app, &id, "First.\nAppended, then reworded.\n", "s2");

    let result = undo(&app, &append).unwrap();

    assert_eq!(entry_bodies(&app, "2026-10-21"), ["First.\n"]);
    let clashes = result["clashes"].as_array().unwrap();
    assert_eq!(clashes.len(), 1);
    assert_eq!(clashes[0]["field"], "body");
    assert_eq!(clashes[0]["replaced"], "First.…");
}

#[test]
fn undoing_a_creation_deletes_even_after_edits_and_says_there_were_some() {
    let app = TestApp::new();
    let id = seed_task(&app, "Plan trip", None);
    let created = log(&app, "todo_task", &id)[0].origin.clone();
    rename(&app, &id, "Plan the trip", "notes", "s1");

    let result = undo(&app, &created).unwrap();

    assert_eq!(result["had_later_edits"], true);
    let gone: Result<Value, Value> = app.invoke("todo_task", json!({ "id": id }));
    assert!(gone.is_err() || !matches!(task(&app, &id)["deleted_at"], Value::Null));
    let deleted = log(&app, "todo_task", &id).pop().unwrap();
    assert_eq!(deleted.op, "delete");
    assert_eq!(deleted.source_kind(), Some(Source::Undo));

    // An Entry the same way.
    let entry = seed_entry(&app, "2026-10-22", "Short note.");
    let made = log(&app, "journal_entry", &entry)[0].origin.clone();
    let result = undo(&app, &made).unwrap();
    assert_eq!(result["had_later_edits"], false);
    assert!(entry_bodies(&app, "2026-10-22").is_empty());
}

#[test]
fn undoing_a_delete_restores_and_undoing_that_deletes_again() {
    let app = TestApp::new();
    let id = seed_entry(&app, "2026-10-21", "Keep me.");
    app.invoke::<Value>("journal_entry_delete", json!({ "id": id }))
        .unwrap();
    let delete = nth_last(&app, "journal_entry", &id, 0);

    let result = undo(&app, &delete).unwrap();
    assert_eq!(entry_bodies(&app, "2026-10-21"), ["Keep me."]);

    // Redo: undoing the Undo deletes it once more.
    let redo: RecordRef = serde_json::from_value(result["new_record"].clone()).unwrap();
    undo(&app, &redo).unwrap();
    assert!(entry_bodies(&app, "2026-10-21").is_empty());
}

#[test]
fn undoing_an_undo_is_a_redo() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", Some(FRI));
    set_due(&app, &id, MON);
    let change = nth_last(&app, "todo_task", &id, 0);
    let first = undo(&app, &change).unwrap();
    assert_eq!(task(&app, &id)["due_date"], FRI);

    let second = undo(
        &app,
        &serde_json::from_value(first["new_record"].clone()).unwrap(),
    )
    .unwrap();

    assert_eq!(task(&app, &id)["due_date"], MON);
    assert_eq!(second["clashes"], json!([]));
}

#[test]
fn the_apps_own_records_have_no_undo() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", Some(FRI));
    changelog::marked(Mark::AUTOMATIC, || set_due(&app, &id, MON));
    let automatic = nth_last(&app, "todo_task", &id, 0);

    let err = undo(&app, &automatic).unwrap_err();
    assert_eq!(err["code"], "validation");
    assert_eq!(task(&app, &id)["due_date"], MON);
    let rows = rows_of(&app, "todo", "task", &id);
    let row = rows.iter().find(|r| r["kind"] == "due").unwrap();
    assert_eq!(row["source"], "automatic");
    assert_eq!(row["undoable"], false);
}

#[test]
fn a_comment_has_no_undo() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", None);
    app.invoke::<Value>(
        "todo_comment_add",
        json!({ "taskId": id, "body": "Call Monday" }),
    )
    .unwrap();
    let rows = rows_of(&app, "todo", "task", &id);
    let comment = rows.iter().find(|r| r["kind"] == "commented").unwrap();
    assert_eq!(comment["undoable"], false);
}

#[test]
fn ticking_a_checklist_item_is_undone_alone() {
    let app = TestApp::new();
    let id = seed_task(&app, "Pack", None);
    rename(&app, &id, "Pack", "- [ ] socks\n- [ ] charger\n", "s1");
    rename(&app, &id, "Pack", "- [x] socks\n- [ ] charger\n", "s2");
    let tick_socks = nth_last(&app, "todo_task", &id, 0);
    rename(&app, &id, "Pack", "- [x] socks\n- [x] charger\n", "s3");

    undo(&app, &tick_socks).unwrap();

    assert_eq!(task(&app, &id)["notes"], "- [ ] socks\n- [x] charger\n");

    // An Entry's checklist, ticked on its line.
    let entry = seed_entry(&app, "2026-10-21", "- [ ] one\n- [ ] two\n");
    app.invoke::<Value>(
        "journal_entry_toggle_task",
        json!({ "id": entry, "line": 0 }),
    )
    .unwrap();
    let tick = nth_last(&app, "journal_entry", &entry, 0);
    undo(&app, &tick).unwrap();
    assert_eq!(entry_bodies(&app, "2026-10-21"), ["- [ ] one\n- [ ] two\n"]);
}

#[test]
fn a_move_to_another_page_is_undone() {
    let app = TestApp::new();
    let id = seed_entry(&app, "2026-10-21", "Wrong day.");
    app.invoke::<Value>(
        "journal_entry_move",
        json!({ "id": id, "pageDate": "2026-10-24" }),
    )
    .unwrap();
    let moved = nth_last(&app, "journal_entry", &id, 0);

    undo(&app, &moved).unwrap();

    assert_eq!(entry_bodies(&app, "2026-10-21"), ["Wrong day."]);
    assert!(entry_bodies(&app, "2026-10-24").is_empty());
}

#[test]
fn nothing_to_put_back_is_refused() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", Some(FRI));
    set_due(&app, &id, MON);
    let change = nth_last(&app, "todo_task", &id, 0);
    set_due(&app, &id, FRI);

    let err = undo(&app, &change).unwrap_err();
    assert_eq!(err["code"], "validation");
}

/// The rows of an item that are Undos, newest first.
fn undo_rows(app: &TestApp, module: &str, entity: &str, id: &str) -> Vec<Value> {
    rows_of(app, module, entity, id)
        .into_iter()
        .filter(|r| r["source"] == "undo")
        .collect()
}

#[test]
fn an_undo_row_carries_its_clashes_so_use_instead_survives_a_reload() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", Some(FRI));
    ai_set_due(&app, &id, MON);
    let by_ai = nth_last(&app, "todo_task", &id, 0);
    set_due(&app, &id, WED);
    undo(&app, &by_ai).unwrap();

    // Read fresh from the log, as a new window would.
    let rows = undo_rows(&app, "todo", "task", &id);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0]["clashes"],
        json!([{ "field": "due_date", "replaced": WED, "put_back": FRI }])
    );
    // A clean Undo has none.
    let other = seed_task(&app, "Water plants", Some(FRI));
    set_due(&app, &other, MON);
    undo(&app, &nth_last(&app, "todo_task", &other, 0)).unwrap();
    assert_eq!(
        undo_rows(&app, "todo", "task", &other)[0]["clashes"],
        json!([])
    );
    // After "Use Wed instead" the Undo row still names what it replaced.
    let record: RecordRef = serde_json::from_value(rows[0]["record"].clone()).unwrap();
    app.invoke::<Value>(
        "activity_use_instead",
        json!({ "undo": record, "fields": ["due_date"] }),
    )
    .unwrap();
    assert_eq!(task(&app, &id)["due_date"], WED);
    // The offer is spent: the field changed again since the Undo.
    assert_eq!(
        undo_rows(&app, "todo", "task", &id)[0]["clashes"],
        json!([])
    );
}

#[test]
fn what_has_been_undone_is_read_from_the_log_and_redo_takes_it_back() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", Some(FRI));
    set_due(&app, &id, MON);
    let change = nth_last(&app, "todo_task", &id, 0);
    let untouched = seed_task(&app, "Water plants", Some(FRI));
    set_due(&app, &untouched, MON);
    let other = nth_last(&app, "todo_task", &untouched, 0);
    let query = |app: &TestApp| -> Value {
        app.invoke("activity_undone", json!({ "records": [change, other] }))
            .unwrap()
    };
    assert_eq!(query(&app), json!([]));

    let result = undo(&app, &change).unwrap();
    assert_eq!(
        query(&app),
        json!([{ "record": change, "by": result["new_record"] }])
    );

    // Redo: undoing the Undo brings the change back, so it reads as not undone.
    let redo: RecordRef = serde_json::from_value(result["new_record"].clone()).unwrap();
    undo(&app, &redo).unwrap();
    assert_eq!(task(&app, &id)["due_date"], MON);
    assert_eq!(query(&app), json!([]));
    // ... and it can be undone again.
    undo(&app, &change).unwrap();
    assert_eq!(task(&app, &id)["due_date"], FRI);
}

#[test]
fn undoing_the_same_change_twice_is_refused_and_changes_nothing() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", Some(FRI));
    set_due(&app, &id, MON);
    let change = nth_last(&app, "todo_task", &id, 0);
    undo(&app, &change).unwrap();
    // The person sets another date meanwhile: a second Undo must not silently overwrite it.
    set_due(&app, &id, WED);
    let records = log(&app, "todo_task", &id).len();

    let err = undo(&app, &change).unwrap_err();

    assert_eq!(err["code"], "validation");
    assert!(
        err["message"].as_str().unwrap().contains("already undone"),
        "{err}"
    );
    assert_eq!(task(&app, &id)["due_date"], WED);
    assert_eq!(log(&app, "todo_task", &id).len(), records);

    // The same for a creation (the item is deleted once, not twice).
    let made = seed_task(&app, "Made by AI", None);
    let created = log(&app, "todo_task", &made)[0].origin.clone();
    undo(&app, &created).unwrap();
    assert!(undo(&app, &created).is_err());
}

#[test]
fn a_change_made_on_another_device_can_be_undone_here_and_the_undo_travels() {
    let c = Cluster::new(2);
    let id = seed_task(&c[0], "Book dentist", Some(FRI));
    set_due(&c[0], &id, MON);
    c.sync_all();

    let rows = rows_of(&c[1], "todo", "task", &id);
    let row = rows.iter().find(|r| r["kind"] == "due").unwrap();
    assert_eq!(row["this_device"], false);
    assert_eq!(row["undoable"], true);
    let record: RecordRef = serde_json::from_value(row["record"].clone()).unwrap();

    undo(&c[1], &record).unwrap();
    assert_eq!(task(&c[1], &id)["due_date"], FRI);

    c.sync_all();
    assert_eq!(task(&c[0], &id)["due_date"], FRI);
    let theirs = rows_of(&c[0], "todo", "task", &id);
    assert!(theirs.iter().any(|r| r["source"] == "undo"));
}

fn daily(app: &TestApp, id: &str, date: &str) {
    app.invoke::<Value>(
        "todo_task_set_when",
        json!({ "id": id, "date": date, "time": null, "local": local(),
                "repeat": { "freq": "day", "every": 1, "days": null, "mode": "fixed" } }),
    )
    .unwrap();
}

/// The occurrence copies the Done view lists for a Task.
fn copies_of(app: &TestApp, id: &str) -> usize {
    app.with_db(|conn| {
        mnemora_todo::done(
            conn,
            None,
            30,
            &mnemora_todo::LocalNow {
                today: "2026-10-25".into(),
                now: "14:05".into(),
                offset_min: 0,
            },
        )
        .unwrap()
    })
    .days
    .iter()
    .flat_map(|d| d.tasks.iter())
    .filter(|t| t.repeat_of.as_deref() == Some(id))
    .count()
}

#[test]
fn undoing_a_done_on_a_repeating_task_takes_the_done_copy_away_too() {
    let app = TestApp::new();
    let id = seed_task(&app, "Stretch", None);
    daily(&app, &id, "2026-10-25");
    app.invoke::<Value>("todo_task_complete", json!({ "id": id, "local": local() }))
        .unwrap();
    assert_eq!(task(&app, &id)["due_date"], "2026-10-26");
    assert_eq!(copies_of(&app, &id), 1);
    let done = nth_last(&app, "todo_task", &id, 0);

    undo(&app, &done).unwrap();

    assert_eq!(task(&app, &id)["due_date"], "2026-10-25");
    assert_eq!(
        copies_of(&app, &id),
        0,
        "the occurrence is not left in Done"
    );
    let rows = rows_of(&app, "todo", "task", &id);
    let row = rows.iter().find(|r| r["kind"] == "done").unwrap();
    assert_eq!(row["undoable"], true);
}

#[test]
fn a_skipped_row_has_an_undo_that_puts_the_date_back() {
    let app = TestApp::new();
    let id = seed_task(&app, "Stretch", None);
    daily(&app, &id, "2026-10-25");
    app.invoke::<Value>("todo_task_skip", json!({ "id": id, "local": local() }))
        .unwrap();
    assert_eq!(task(&app, &id)["due_date"], "2026-10-26");
    let rows = rows_of(&app, "todo", "task", &id);
    let skipped = rows.iter().find(|r| r["kind"] == "skipped").unwrap();
    assert_eq!(skipped["undoable"], true);
    let skip = nth_last(&app, "todo_task", &id, 0);

    undo(&app, &skip).unwrap();

    assert_eq!(task(&app, &id)["due_date"], "2026-10-25");
    assert_eq!(copies_of(&app, &id), 0);
}

const RULES: &str = include_str!("../../src/lib/ipc/fixtures/undo-rules.json");

/// The shared Undo rules (`undo-rules.json`), through the commands. Keep in step with the run in
/// `mock-activity.test.ts`.
#[test]
fn the_shared_undo_rules_hold_through_the_commands() {
    use crate::activity_tests::apply;

    let rules: Value = serde_json::from_str(RULES).unwrap();
    for case in rules["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let app = TestApp::new();
        let mut tasks = Vec::new();
        for step in case["steps"].as_array().unwrap() {
            apply(&app, step, &mut tasks);
        }
        app.clock().freeze(1_792_000_000_000 + 400 * 86_400_000);
        let page: Value = app
            .invoke(
                "activity_page",
                json!({ "query": {}, "cursor": null, "limit": 200, "zone": "UTC" }),
            )
            .unwrap();
        let rows: Vec<Value> = page["days"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|d| d["rows"].as_array().unwrap().clone())
            .collect();
        let got: Vec<Value> = rows
            .iter()
            .map(|r| {
                let mut row = json!({
                    "row": format!("{}: {}", r["title"].as_str().unwrap(), r["kind"].as_str().unwrap()),
                    "undoable": r["undoable"],
                });
                if let Some(source) = r["source"].as_str() {
                    row["source"] = json!(source);
                }
                row
            })
            .collect();
        if case["expect"]["rows"].is_array() {
            assert_eq!(json!(got), case["expect"]["rows"], "{name}: rows");
        }
        if let Some(summary) = case["expect"].get("summary") {
            let said: Value = app
                .invoke(
                    "activity_summary",
                    json!({ "zone": "UTC", "today": summary["today"] }),
                )
                .unwrap();
            assert_eq!(said["sentence"], summary["sentence"], "{name}: summary");
        }
        if case["expect"]["clashes"].is_array() {
            assert_eq!(
                rows[0]["clashes"], case["expect"]["clashes"],
                "{name}: clashes"
            );
        }
    }
}

#[test]
fn undoing_a_notes_edit_by_the_ai_shows_as_a_row_of_its_own() {
    let app = TestApp::new();
    let id = seed_task(&app, "Cover letter", Some(FRI));
    changelog::marked_by(Source::Ai, "run/c/q", || {
        rename(&app, &id, "Cover letter", "- [ ] Draft it\n", "s1");
    });
    let edit = nth_last(&app, "todo_task", &id, 0);

    let result = undo(&app, &edit).unwrap();

    assert_eq!(task(&app, &id)["notes"], "");
    let rows = undo_rows(&app, "todo", "task", &id);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["kind"], "edited");
    assert_eq!(rows[0]["undoes"], json!(edit));
    let undone: Value = app
        .invoke("activity_undone", json!({ "records": [edit] }))
        .unwrap();
    assert_eq!(
        undone,
        json!([{ "record": edit, "by": result["new_record"] }])
    );
}

#[test]
fn a_row_that_has_been_undone_says_so_until_it_is_redone() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", Some(FRI));
    set_due(&app, &id, MON);
    let change = nth_last(&app, "todo_task", &id, 0);
    let undone_of = |app: &TestApp, record: &RecordRef| -> Vec<bool> {
        rows_of(app, "todo", "task", &id)
            .iter()
            .filter(|r| r["record"] == json!(record))
            .map(|r| r["undone"].as_bool().unwrap())
            .collect()
    };
    assert_eq!(undone_of(&app, &change), [false]);

    let result = undo(&app, &change).unwrap();
    assert_eq!(undone_of(&app, &change), [true]);
    let redo: RecordRef = serde_json::from_value(result["new_record"].clone()).unwrap();
    assert_eq!(
        undone_of(&app, &redo),
        [false],
        "the Undo itself can be undone"
    );

    undo(&app, &redo).unwrap();
    assert_eq!(undone_of(&app, &change), [false]);
}
