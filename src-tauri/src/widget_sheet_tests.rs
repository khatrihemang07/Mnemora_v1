//! Tests for the Todo widget's native Task sheet, driven at the bridge's JSON entry point
//! (`widget::handle`, method `sheet`) against a temporary database (ADR 0009, ADR 0014).

use mnemora_core::db::Connection;
use mnemora_core::device::DeviceSettings;
use serde_json::{Value, json};

use crate::test_support::TestApp;
use crate::widget::source::{Live, Standalone};
use crate::widget_tests::{Phone, add, at, call};

const TODAY: &str = "2026-10-21"; // a Wednesday
const ZONE: &str = "Asia/Kolkata";

struct Sheet {
    phone: Phone,
    conn: Connection,
    bridge: Standalone,
}

impl Sheet {
    fn new() -> Self {
        let (phone, conn) = Phone::migrated();
        let bridge = phone.bridge();
        Self {
            phone,
            conn,
            bridge,
        }
    }

    fn task(&mut self, title: &str) -> String {
        add(&mut self.conn, title, None, None, None, None).id
    }

    fn dated(&mut self, title: &str, date: &str) -> String {
        add(&mut self.conn, title, Some(date), None, None, None).id
    }

    fn repeating(&mut self, title: &str) -> String {
        let id = self.dated(title, TODAY);
        let rule = mnemora_todo::RepeatRule {
            freq: "week".into(),
            every: 1,
            days: None,
            mode: "fixed".into(),
        };
        mnemora_todo::set_when(
            &mut self.conn,
            &id,
            Some(TODAY),
            None,
            Some(&rule),
            &at(TODAY),
        )
        .unwrap();
        id
    }

    fn notes(&mut self, id: &str, notes: &str) {
        let title = mnemora_todo::task(&self.conn, id).unwrap().title;
        mnemora_todo::update_task(&mut self.conn, id, &title, notes, "seed").unwrap();
    }

    fn stored(&self, id: &str) -> mnemora_todo::Task {
        mnemora_todo::task(&self.conn, id).unwrap()
    }

    /// The raw reply to `action` on the Task `id`.
    fn reply(&self, id: &str, action: Value) -> Value {
        call(&self.bridge, &request(id, action))
    }

    /// The `ok` payload of `action`.
    fn act(&self, id: &str, action: Value) -> Value {
        let reply = self.reply(id, action);
        assert!(reply["ok"].is_object(), "{reply}");
        reply["ok"].clone()
    }

    fn read(&self, id: &str) -> Value {
        self.act(id, json!({ "type": "read" }))["sheet"].clone()
    }

    fn undo(&self, id: &str, from: &Value) -> Value {
        self.act(id, json!({ "type": "undo", "undo": from["toast"]["undo"] }))
    }

    /// The change-log records from the widget: `(entity, op, undo)`.
    fn widget_records(&self) -> Vec<(String, String, bool)> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT entity, op, undo_seq IS NOT NULL FROM change_log
                 WHERE source = 'widget' ORDER BY rowid",
            )
            .unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }
}

fn request(id: &str, action: Value) -> Value {
    json!({
        "method": "sheet", "task_id": id, "zone": ZONE,
        "local": { "today": TODAY, "now": "14:05", "offset_min": 330 },
        "action": action,
    })
}

fn lines(sheet: &Value) -> Vec<String> {
    sheet["history"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["line"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_sheet_reads_a_task_worded_as_the_app_words_it() {
    let mut s = Sheet::new();
    let list = mnemora_todo::create_list(&mut s.conn, "Home").unwrap();
    let id = add(
        &mut s.conn,
        "Pay **rent**",
        Some("2026-10-22"),
        Some("09:00"),
        Some(2),
        Some(&list.id),
    )
    .id;
    s.notes(&id, "Bank:\n- [ ] send\n- [x] check");
    mnemora_todo::add_comment(&mut s.conn, &id, "see *this*").unwrap();

    let sheet = s.read(&id);
    assert_eq!(sheet["state"], "open");
    assert_eq!(
        sheet["list"],
        json!({ "id": list.id, "name": "Home", "emoji": null })
    );
    assert_eq!(sheet["title"]["raw"], "Pay **rent**");
    assert_eq!(sheet["title"]["plain"], "Pay rent");
    assert_eq!(
        sheet["title"]["spans"],
        json!([{ "t": "text", "s": "Pay " }, { "t": "strong", "c": [{ "t": "text", "s": "rent" }] }])
    );
    assert_eq!(
        sheet["checkbox"],
        json!({ "checked": false, "wont": false, "tone": "p2" })
    );
    assert_eq!(
        sheet["when"],
        json!({
            "label": "Tomorrow", "tone": "tomorrow", "time": "9:00 AM", "repeats": false,
            "enabled": true,
            "value": { "date": "2026-10-22", "time": "09:00", "repeat": null },
        })
    );
    assert_eq!(sheet["priority"]["name"], "Priority 2");
    assert_eq!(sheet["priority"]["show_card"], true);
    assert_eq!(
        sheet["priority"]["options"][3],
        json!({ "value": 4, "tile": "P4", "name": "No priority", "current": false })
    );
    assert_eq!(sheet["chips"], json!({ "notes": false, "priority": false }));
    assert_eq!(sheet["notes"]["raw"], "Bank:\n- [ ] send\n- [x] check");
    assert_eq!(
        sheet["notes"]["blocks"][1]["items"][0]["task"],
        json!({ "checked": false, "line": 1 })
    );
    assert_eq!(sheet["comments"]["count"], 1);
    assert_eq!(sheet["comments"]["show_all"], false);
    assert_eq!(sheet["comments"]["list"][0]["raw"], "see *this*");
    assert!(
        sheet["comments"]["list"][0]["stamp"]
            .as_str()
            .unwrap()
            .contains(", ")
    );
    assert_eq!(sheet["menu"]["repeating"], false);
    assert_eq!(sheet["menu"]["skip"], Value::Null);
    assert_eq!(sheet["menu"]["wont_do"], true);
    assert_eq!(sheet["menu"]["done"], Value::Null);
    assert!(
        sheet["menu"]["created"]
            .as_str()
            .unwrap()
            .starts_with("Created ")
    );
    assert_eq!(sheet["menu"]["link"], format!("mnemora://todo?task={id}"));
    assert_eq!(sheet["app_theme"], "system");
    assert_eq!(sheet["file_limit_bytes"], 25 * 1024 * 1024);
    let history = lines(&sheet);
    assert_eq!(history.last().unwrap(), "Created");
    assert_eq!(
        sheet["history"][0]["device"],
        Value::Null,
        "this device is not named"
    );
    assert!(s.widget_records().is_empty(), "reading writes nothing");
}

#[test]
fn a_bare_task_shows_the_inbox_no_date_and_both_chips() {
    let mut s = Sheet::new();
    let id = s.task("Think");
    let sheet = s.read(&id);
    assert_eq!(
        sheet["list"],
        json!({ "id": null, "name": "Inbox", "emoji": null })
    );
    assert_eq!(sheet["when"]["label"], "Date");
    assert_eq!(sheet["when"]["tone"], "none");
    assert_eq!(sheet["chips"], json!({ "notes": true, "priority": true }));
    assert_eq!(sheet["notes"]["empty"], true);
    assert_eq!(
        sheet["comments"],
        json!({ "count": 0, "show_all": false, "list": [] })
    );
}

#[test]
fn a_task_that_is_gone_is_a_reply_of_its_own() {
    let mut s = Sheet::new();
    let id = s.task("Gone soon");
    mnemora_todo::delete_task(&mut s.conn, &id).unwrap();
    for id in [id.as_str(), "no-such-task"] {
        assert_eq!(
            s.reply(id, json!({ "type": "read" })),
            json!({ "status": "not_found", "message": "That Task no longer exists" })
        );
    }
    assert_eq!(
        s.reply("x", json!({ "type": "delete" }))["status"],
        "not_found"
    );
}

#[test]
fn completing_asks_about_open_steps_and_tick_all_can_be_undone() {
    let mut s = Sheet::new();
    let id = s.task("Pack");
    s.notes(&id, "- [ ] shoes\n- [ ] hat");

    let asked = s.act(&id, json!({ "type": "complete", "tick_steps": null }));
    assert_eq!(
        asked["ask"],
        json!({
            "kind": "open_steps", "title": "2 steps are still open",
            "message": "“Pack” has unticked Checklist items.", "count": 2,
        })
    );
    assert_eq!(asked["sheet"]["state"], "open");
    assert!(s.widget_records().is_empty());

    let done = s.act(&id, json!({ "type": "complete", "tick_steps": true }));
    assert_eq!(done["close"], false);
    assert_eq!(done["sheet"]["state"], "done");
    assert_eq!(done["sheet"]["checkbox"]["checked"], true);
    assert_eq!(done["sheet"]["when"]["enabled"], false);
    assert_eq!(done["sheet"]["menu"]["wont_do"], false);
    assert!(
        done["sheet"]["menu"]["done"]
            .as_str()
            .unwrap()
            .starts_with("Done ")
    );
    assert_eq!(done["toast"]["message"], "Completed “Pack”");
    assert_eq!(s.stored(&id).notes, "- [x] shoes\n- [x] hat");

    let back = s.undo(&id, &done);
    assert_eq!(back["sheet"]["state"], "open");
    assert_eq!(back["toast"], Value::Null);
    assert_eq!(s.stored(&id).notes, "- [ ] shoes\n- [ ] hat");
    let records = s.widget_records();
    assert!(records.iter().any(|r| r.1 == "tick" && !r.2), "{records:?}");
    assert!(records.iter().any(|r| r.2), "Undo is marked: {records:?}");
}

#[test]
fn a_repeating_task_is_completed_skipped_and_stopped_as_in_the_app() {
    let mut s = Sheet::new();
    let id = s.repeating("Water");
    let sheet = s.read(&id);
    assert_eq!(sheet["menu"]["repeating"], true);
    assert_eq!(sheet["menu"]["skip"], "Skip to Wed 28 Oct");
    assert_eq!(sheet["when"]["repeats"], true);

    let done = s.act(&id, json!({ "type": "complete" }));
    assert_eq!(
        done["toast"]["message"],
        "Completed “Water” · next Wed 28 Oct"
    );
    assert_eq!(done["sheet"]["state"], "open");
    assert_eq!(done["sheet"]["when"]["value"]["date"], "2026-10-28");
    s.undo(&id, &done);
    assert_eq!(s.stored(&id).due_date.as_deref(), Some(TODAY));

    for action in ["skip", "wont_do"] {
        let skipped = s.act(&id, json!({ "type": action }));
        assert_eq!(
            skipped["toast"]["message"],
            "Skipped “Water” · next Wed 28 Oct"
        );
        assert!(
            lines(&skipped["sheet"])
                .iter()
                .any(|l| l.starts_with("Skipped"))
        );
        s.undo(&id, &skipped);
        assert_eq!(s.stored(&id).due_date.as_deref(), Some(TODAY), "{action}");
    }

    let stopped = s.act(&id, json!({ "type": "stop_repeating" }));
    assert_eq!(stopped["toast"], Value::Null);
    assert_eq!(stopped["sheet"]["menu"]["repeating"], false);
    assert_eq!(s.stored(&id).due_date.as_deref(), Some(TODAY));
}

#[test]
fn stopping_the_repeat_of_an_overdue_task_keeps_its_past_date_and_time() {
    let mut s = Sheet::new();
    let past = "2026-10-19";
    let id = s.task("Water");
    let rule = mnemora_todo::RepeatRule {
        freq: "week".into(),
        every: 1,
        days: None,
        mode: "fixed".into(),
    };
    mnemora_todo::set_when(
        &mut s.conn,
        &id,
        Some(past),
        Some("09:00"),
        Some(&rule),
        &at(past),
    )
    .unwrap();

    let stopped = s.act(&id, json!({ "type": "stop_repeating" }));

    assert_eq!(stopped["sheet"]["menu"]["repeating"], false);
    let stored = s.stored(&id);
    assert_eq!(stored.due_date.as_deref(), Some(past));
    assert_eq!(stored.due_time.as_deref(), Some("09:00"));
    assert_eq!(stored.repeat_freq, None);
}

#[test]
fn wont_do_reopen_and_delete_can_all_be_taken_back() {
    let mut s = Sheet::new();
    let id = s.task("Old idea");
    let wont = s.act(&id, json!({ "type": "wont_do" }));
    assert_eq!(wont["toast"]["message"], "Won’t do “Old idea”");
    assert_eq!(wont["sheet"]["checkbox"]["wont"], true);
    assert!(
        wont["sheet"]["menu"]["done"]
            .as_str()
            .unwrap()
            .starts_with("Won’t do ")
    );
    let reopened = s.act(&id, json!({ "type": "reopen" }));
    assert_eq!(reopened["sheet"]["state"], "open");

    let deleted = s.act(&id, json!({ "type": "delete" }));
    assert_eq!(deleted["toast"]["message"], "Deleted “Old idea”");
    assert_eq!(deleted["sheet"], Value::Null);
    assert_eq!(deleted["close"], true);
    let restored = s.undo(&id, &deleted);
    assert_eq!(restored["sheet"]["id"], id);
}

#[test]
fn the_date_priority_and_list_are_set_by_the_apps_rules() {
    let mut s = Sheet::new();
    let home = mnemora_todo::create_list(&mut s.conn, "Home").unwrap();
    let id = s.task("Call");

    let set = s.act(
        &id,
        json!({ "type": "set_when", "selection": { "date": "2026-10-23", "time": "09:30", "repeat": null } }),
    );
    assert_eq!(set["sheet"]["when"]["label"], "Friday");
    assert_eq!(set["sheet"]["when"]["tone"], "week");
    let past = s.reply(
        &id,
        json!({ "type": "set_when", "selection": { "date": "2026-10-01", "time": null, "repeat": null } }),
    );
    assert_eq!(past["err"]["message"], "That date is in the past");
    let cleared = s.act(
        &id,
        json!({ "type": "set_when", "selection": { "date": null, "time": null, "repeat": null } }),
    );
    assert_eq!(cleared["sheet"]["when"]["label"], "Date");

    let p1 = s.act(&id, json!({ "type": "set_priority", "priority": 1 }));
    assert_eq!(p1["sheet"]["checkbox"]["tone"], "p1");

    assert_eq!(
        s.act(&id, json!({ "type": "lists" }))["lists"],
        json!([
            { "id": null, "name": "Inbox", "emoji": null, "current": true },
            { "id": home.id, "name": "Home", "emoji": null, "current": false },
        ])
    );
    let moved = s.act(&id, json!({ "type": "move", "list_id": home.id }));
    assert_eq!(moved["toast"]["message"], "Moved to “Home”");
    assert_eq!(moved["sheet"]["list"]["name"], "Home");
    let same = s.act(&id, json!({ "type": "move", "list_id": home.id }));
    assert_eq!(same["toast"], Value::Null);
    let back = s.undo(&id, &moved);
    assert_eq!(back["sheet"]["list"]["name"], "Inbox");
}

fn save(base_title: &str, base_notes: &str, title: &str, notes: &str) -> Value {
    json!({
        "type": "save", "session_id": "opening-1",
        "title": title, "notes": notes,
        "base_title": base_title, "base_notes": base_notes,
    })
}

#[test]
fn save_reads_the_new_words_of_the_title_and_cuts_them_out() {
    let mut s = Sheet::new();
    // "tomorrow" was there before, so it is never read again and stays in the title.
    let id = s.task("Plan tomorrow");
    let saved = s.act(
        &id,
        save("Plan tomorrow", "", "Plan tomorrow p1 friday", "- [ ] one"),
    );
    let task = s.stored(&id);
    assert_eq!(task.title, "Plan tomorrow");
    assert_eq!(task.notes, "- [ ] one");
    assert_eq!(task.priority, 1);
    assert_eq!(task.due_date.as_deref(), Some("2026-10-23"));
    assert_eq!(task.understood, None);
    assert_eq!(saved["toast"], Value::Null);
    let noted = saved["sheet"]["title"]["spans"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["note"].is_string())
        .count();
    assert_eq!(noted, 0);
    let history = lines(&saved["sheet"]);
    assert!(history.iter().any(|l| l == "Notes edited"), "{history:?}");
    assert!(
        history.iter().any(|l| l == "Priority P4 → P1"),
        "{history:?}"
    );
}

#[test]
fn save_accepts_a_title_of_only_words() {
    let mut s = Sheet::new();
    let id = s.task("Plan");
    s.act(&id, save("Plan", "", "tomorrow", ""));
    let task = s.stored(&id);
    assert_eq!(task.title, "tomorrow");
    assert_eq!(task.due_date.as_deref(), Some("2026-10-22"));
}

#[test]
fn save_cuts_a_word_from_the_middle_and_keeps_the_spacing_tidy() {
    let mut s = Sheet::new();
    let id = s.task("Plan");
    s.act(&id, save("Plan", "", "Plan friday the trip", ""));
    let task = s.stored(&id);
    assert_eq!(task.title, "Plan the trip");
    assert_eq!(task.due_date.as_deref(), Some("2026-10-23"));
}

#[test]
fn saving_nothing_new_or_a_refused_title_writes_nothing() {
    let mut s = Sheet::new();
    let id = s.task("Plan");
    s.act(&id, save("Plan", "", "Plan", ""));
    let long = "a".repeat(501);
    let refused = s.reply(&id, save("Plan", "", &long, "changed"));
    assert_eq!(
        refused["err"]["message"],
        "A title can be at most 500 characters"
    );
    let blank = s.reply(&id, save("Plan", "", "  ", "changed"));
    assert_eq!(blank["err"]["code"], "validation");
    assert_eq!(s.stored(&id).notes, "");
    assert!(s.widget_records().is_empty());
}

#[test]
fn a_field_left_alone_keeps_what_changed_meanwhile() {
    let mut s = Sheet::new();
    let id = s.task("Plan");
    // Elsewhere, after the Edit task view opened.
    s.notes(&id, "from the app");
    s.act(&id, save("Plan", "", "Plan the trip", ""));
    let task = s.stored(&id);
    assert_eq!(task.title, "Plan the trip");
    assert_eq!(task.notes, "from the app");
}

#[test]
fn the_edit_view_is_read_as_it_is_typed() {
    let mut s = Sheet::new();
    let id = s.task("Plan tomorrow");
    let read = |title: &str, ignored: Value| {
        s.act(
            &id,
            json!({
                "type": "read_edit", "title": title, "notes": "",
                "base_title": "Plan tomorrow", "base_notes": "", "ignored": ignored,
            }),
        )["reading"]
            .clone()
    };
    let same = read("Plan tomorrow", json!([]));
    assert_eq!(same["dirty"], false);
    assert_eq!(same["savable"], false);
    assert_eq!(same["spans"], json!([]));
    let typed = read("Plan tomorrow p2", json!([]));
    assert_eq!(typed["savable"], true);
    assert_eq!(typed["spans"][0]["meaning"], "P2");
    assert_eq!(typed["spans"][0]["start"], 14);
    let kept = read("Plan tomorrow p2", json!([typed["spans"][0]["key"]]));
    assert_eq!(kept["spans"], json!([]));
    assert_eq!(kept["ignored"][0]["word"], "p2");
    let long = read(&"a".repeat(501), json!([]));
    assert_eq!(long["title_limit"], "Title limit: 501 / 500");
    assert_eq!(long["savable"], false);
    assert_eq!(long["dirty"], true);
}

#[test]
fn a_checklist_box_is_ticked_in_place_unless_the_notes_moved_on() {
    let mut s = Sheet::new();
    let id = s.task("Pack");
    let notes = "- [ ] shoes\n- [ ] hat";
    s.notes(&id, notes);
    let tick = |base: &str| json!({ "type": "tick_step", "line": 1, "checked": true, "base_notes": base, "session_id": "o1" });
    let ticked = s.act(&id, tick(notes));
    assert_eq!(ticked["stale"], false);
    assert_eq!(s.stored(&id).notes, "- [ ] shoes\n- [x] hat");
    // A second tap on the old drawing changes nothing and hands over the fresh one.
    let again = s.act(&id, tick(notes));
    assert_eq!(again["stale"], true);
    assert_eq!(again["sheet"]["notes"]["raw"], "- [ ] shoes\n- [x] hat");
    assert_eq!(s.widget_records().len(), 1);
}

#[test]
fn comments_are_added_edited_deleted_and_brought_back() {
    let mut s = Sheet::new();
    let id = s.task("Ask");
    let added = s.act(&id, json!({ "type": "comment_add", "body": " first " }));
    let comment = added["sheet"]["comments"]["list"][0]["id"].clone();
    let two = s.act(&id, json!({ "type": "comment_add", "body": "second" }));
    assert_eq!(two["sheet"]["comments"]["show_all"], true);
    let edited = s.act(
        &id,
        json!({ "type": "comment_edit", "comment_id": comment, "body": "changed" }),
    );
    let first = &edited["sheet"]["comments"]["list"][0];
    assert_eq!(first["raw"], "changed");
    assert!(first["stamp"].as_str().unwrap().ends_with(" · edited"));
    let deleted = s.act(
        &id,
        json!({ "type": "comment_delete", "comment_id": comment }),
    );
    assert_eq!(deleted["toast"]["message"], "Comment deleted");
    assert_eq!(deleted["sheet"]["comments"]["count"], 1);
    assert_eq!(s.undo(&id, &deleted)["sheet"]["comments"]["count"], 2);
    let blank = s.reply(&id, json!({ "type": "comment_add", "body": "  " }));
    assert_eq!(blank["err"]["code"], "validation");
    assert!(s.widget_records().iter().all(|r| r.0 == "todo_comment"));
}

#[test]
fn the_edit_view_holds_changes_from_other_devices_only_while_sync_is_on() {
    let mut s = Sheet::new();
    let id = s.task("Plan");
    let hold = json!({ "type": "hold", "scope": "notes" });
    let holds = |s: &Sheet| -> u32 {
        s.conn
            .query_row("SELECT COUNT(*) FROM editing_sessions", [], |r| r.get(0))
            .unwrap()
    };
    assert_eq!(s.act(&id, hold.clone()), json!({ "held": false }));
    assert_eq!(holds(&s), 0);

    let file = s.phone.paths.device_file();
    let mut device = DeviceSettings::load(&file);
    device.sync.enabled = true;
    device.save(&file).unwrap();
    s.bridge = s.phone.bridge();
    assert_eq!(s.act(&id, hold), json!({ "held": true }));
    assert_eq!(holds(&s), 1);
    s.act(&id, json!({ "type": "release", "scope": "notes" }));
    assert_eq!(holds(&s), 0);
}

#[test]
fn a_running_app_is_told_once_per_write_and_not_by_reads_or_comment_edits() {
    let app = TestApp::new();
    let task: Value = app
        .invoke("todo_task_create", json!({ "title": "Live" }))
        .unwrap();
    let id = task["id"].as_str().unwrap();
    let live = Live::new(app.handle());
    let act = |action: Value| {
        let before = app.widget_signals();
        let reply = call(&live, &request(id, action));
        assert!(reply["ok"].is_object(), "{reply}");
        (reply["ok"].clone(), app.widget_signals() - before)
    };
    assert_eq!(act(json!({ "type": "read" })).1, 0);
    assert_eq!(act(json!({ "type": "lists" })).1, 0);
    assert_eq!(act(json!({ "type": "set_priority", "priority": 1 })).1, 1);
    let (added, sent) = act(json!({ "type": "comment_add", "body": "hi" }));
    assert_eq!(sent, 1);
    let comment = added["sheet"]["comments"]["list"][0]["id"].clone();
    let edit = json!({ "type": "comment_edit", "comment_id": comment, "body": "ho" });
    assert_eq!(act(edit).1, 0);
    assert_eq!(act(json!({ "type": "delete" })).1, 1);
}

#[test]
fn a_bad_time_zone_is_refused_before_anything_is_written() {
    let mut s = Sheet::new();
    let id = s.task("Zone");
    let mut bad = request(&id, json!({ "type": "set_priority", "priority": 1 }));
    bad["zone"] = json!("Mars/Olympus");
    assert_eq!(call(&s.bridge, &bad)["err"]["code"], "validation");
    assert_eq!(s.stored(&id).priority, 4);
}

#[test]
fn the_date_sheet_leaves_the_task_it_is_for_out_of_its_counts() {
    let mut s = Sheet::new();
    let id = s.dated("Only one", TODAY);
    let info = |exclude: Value| {
        call(
            &s.bridge,
            &json!({
                "method": "when_sheet", "exclude": exclude,
                "value": { "date": TODAY, "time": null, "repeat": null },
                "local": { "today": TODAY, "now": "14:05", "offset_min": 330 },
            }),
        )["ok"]["info"]
            .clone()
    };
    assert_eq!(info(Value::Null), "Wed 21 Oct · 1 task");
    assert_eq!(info(json!(id)), "Wed 21 Oct · No tasks");
}

// --- Sub-tasks (ADR 0029): the sheet mirrors the app's Sub-tasks section and header -----------

fn sub(s: &mut Sheet, title: &str, parent: &str, date: Option<&str>) -> String {
    let when = date.map(|d| mnemora_todo::NewWhen {
        date: Some(d.into()),
        time: None,
        local: at(d),
    });
    let details = mnemora_todo::NewTaskDetails {
        parent_id: Some(parent.to_owned()),
        ..mnemora_todo::NewTaskDetails::default()
    };
    mnemora_todo::create_task(&mut s.conn, title, None, when.as_ref(), Some(&details))
        .unwrap()
        .id
}

#[test]
fn a_parents_sheet_lists_its_sub_tasks_with_counts_dates_and_checkboxes() {
    let mut s = Sheet::new();
    let trip = s.task("Trip");
    let book = sub(&mut s, "Book **flights**", &trip, Some("2026-10-22"));
    let pack = sub(&mut s, "Pack", &trip, None);
    sub(&mut s, "Passports", &book, None);
    s.act(&pack, json!({ "type": "complete" }));
    let sheet = s.read(&trip);
    assert_eq!(sheet["parent"], Value::Null);
    assert_eq!(sheet["menu"]["can_move"], true);
    let subs = &sheet["subtasks"];
    assert_eq!(
        (subs["done"].clone(), subs["total"].clone()),
        (json!(1), json!(2))
    );
    let rows = subs["rows"].as_array().unwrap();
    assert_eq!(rows[0]["id"], book);
    assert_eq!(rows[0]["plain"], "Book flights");
    assert_eq!(
        rows[0]["date"],
        json!({ "label": "Tomorrow", "tone": "tomorrow" })
    );
    assert_eq!(
        rows[0]["checkbox"],
        json!({ "checked": false, "wont": false, "tone": "plain" })
    );
    assert_eq!(rows[1]["state"], "done");
    assert_eq!(rows[1]["checkbox"]["checked"], true);
    assert_eq!(rows[1]["date"], Value::Null);
}

#[test]
fn a_sub_tasks_sheet_names_its_parent_and_cannot_move() {
    let mut s = Sheet::new();
    let trip = s.task("**Big** trip");
    let pack = sub(&mut s, "Pack", &trip, None);
    let sheet = s.read(&pack);
    assert_eq!(sheet["parent"], json!({ "id": trip, "title": "Big trip" }));
    assert_eq!(sheet["menu"]["can_move"], false);
    assert_eq!(
        sheet["subtasks"],
        json!({ "done": 0, "total": 0, "rows": [] })
    );
}

#[test]
fn ticking_a_parent_says_how_many_sub_tasks_it_took_and_undo_reopens_them_all() {
    let mut s = Sheet::new();
    let trip = s.task("Trip");
    let pack = sub(&mut s, "Pack", &trip, None);
    let deep = sub(&mut s, "Socks", &pack, None);
    let done = s.act(&trip, json!({ "type": "complete" }));
    assert_eq!(done["toast"]["message"], "Completed “Trip” and 2 sub-tasks");
    assert_eq!(s.stored(&deep).state, mnemora_todo::TaskState::Done);
    let back = s.undo(&trip, &done);
    assert!(back["toast"].is_null(), "{back}");
    for id in [&trip, &pack, &deep] {
        assert_eq!(s.stored(id).state, mnemora_todo::TaskState::Open, "{id}");
    }
}

#[test]
fn a_parent_without_open_sub_tasks_is_ticked_with_the_plain_toast() {
    let mut s = Sheet::new();
    let trip = s.task("Trip");
    let pack = sub(&mut s, "Pack", &trip, None);
    s.act(&pack, json!({ "type": "complete" }));
    let done = s.act(&trip, json!({ "type": "complete" }));
    assert_eq!(done["toast"]["message"], "Completed “Trip”");
}

#[test]
fn wont_do_on_a_parent_takes_the_sub_tasks_and_undo_brings_them_back() {
    let mut s = Sheet::new();
    let trip = s.task("Trip");
    let pack = sub(&mut s, "Pack", &trip, None);
    let wont = s.act(&trip, json!({ "type": "wont_do" }));
    assert_eq!(wont["toast"]["message"], "Won’t do “Trip” and 1 sub-task");
    assert_eq!(s.stored(&pack).state, mnemora_todo::TaskState::Wont);
    s.undo(&trip, &wont);
    assert_eq!(s.stored(&pack).state, mnemora_todo::TaskState::Open);
}

#[test]
fn a_sub_task_row_ticks_and_unticks_through_the_parents_sheet() {
    let mut s = Sheet::new();
    let trip = s.task("Trip");
    let pack = sub(&mut s, "Pack", &trip, None);
    let ticked = s.act(&trip, json!({ "type": "child_complete", "child_id": pack }));
    assert_eq!(ticked["toast"]["message"], "Completed “Pack”");
    assert_eq!(ticked["sheet"]["id"], trip, "the parent's sheet comes back");
    assert_eq!(ticked["sheet"]["subtasks"]["done"], 1);
    let again = s.act(&trip, json!({ "type": "child_reopen", "child_id": pack }));
    assert!(again["toast"].is_null(), "{again}");
    assert_eq!(again["sheet"]["subtasks"]["done"], 0);
}

#[test]
fn a_sub_task_row_of_another_task_is_refused() {
    let mut s = Sheet::new();
    let trip = s.task("Trip");
    let other = s.task("Other");
    let stray = sub(&mut s, "Stray", &other, None);
    let reply = s.reply(
        &trip,
        json!({ "type": "child_complete", "child_id": stray }),
    );
    assert_eq!(reply["err"]["code"], "validation", "{reply}");
    assert_eq!(s.stored(&stray).state, mnemora_todo::TaskState::Open);
}

#[test]
fn unticking_a_sub_task_reopens_its_closed_parents_and_says_so() {
    let mut s = Sheet::new();
    let trip = s.task("Trip");
    let pack = sub(&mut s, "Pack", &trip, None);
    s.act(&trip, json!({ "type": "complete" }));
    let reopened = s.act(&pack, json!({ "type": "reopen" }));
    assert_eq!(reopened["toast"]["message"], "Reopened “Trip” too");
    assert!(
        reopened["toast"]["undo"].is_null(),
        "nothing to undo: {reopened}"
    );
    assert_eq!(s.stored(&trip).state, mnemora_todo::TaskState::Open);
}

#[test]
fn deleting_a_parent_names_the_count_in_the_confirm_and_the_toast_and_undo_restores_the_tree() {
    let mut s = Sheet::new();
    let trip = s.task("Trip");
    let pack = sub(&mut s, "Pack", &trip, None);
    sub(&mut s, "Socks", &pack, None);
    let menu = &s.read(&trip)["menu"];
    assert_eq!(
        menu["delete_confirm"],
        json!({
            "title": "Delete “Trip” and 2 sub-tasks?",
            "message": "Its sub-tasks are deleted with it. Undo brings them all back.",
        })
    );
    let alone = s.task("Alone");
    assert_eq!(s.read(&alone)["menu"]["delete_confirm"], Value::Null);
    let gone = s.act(&trip, json!({ "type": "delete" }));
    assert_eq!(gone["toast"]["message"], "Deleted “Trip” and 2 sub-tasks");
    assert_eq!(gone["close"], true);
    s.undo(&trip, &gone);
    assert_eq!(s.read(&trip)["subtasks"]["total"], 1);
    assert_eq!(s.read(&pack)["subtasks"]["total"], 1);
}

// --- Attachments (ADR 0030): the sheet mirrors the app's file strips, composer and Remove -------

/// A real 1x1 PNG, as a photo from the picker would be.
const PNG: [u8; 70] = [
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0xDA, 0x63, 0x64, 0x60, 0xF8, 0x5F,
    0x0F, 0x00, 0x02, 0x87, 0x01, 0x80, 0xEB, 0x47, 0xBA, 0x92, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];

impl Sheet {
    /// What Kotlin does with a picked file: a copy in the cache, which the bridge imports.
    fn import(&self, name: &str, bytes: &[u8]) -> Value {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        call(
            &self.bridge,
            &json!({ "method": "import_file", "path": path.display().to_string() }),
        )
    }

    fn staged(&self, name: &str, bytes: &[u8]) -> Value {
        let reply = self.import(name, bytes);
        assert!(reply["ok"]["staged"].is_object(), "{reply}");
        reply["ok"]["staged"].clone()
    }

    fn comments(&self, id: &str) -> Vec<Value> {
        self.read(id)["comments"]["list"]
            .as_array()
            .unwrap()
            .clone()
    }
}

#[test]
fn an_imported_picture_answers_with_its_staged_file_and_a_thumbnail_path() {
    let mut s = Sheet::new();
    s.task("Trip");
    let reply = s.import("beach.png", &PNG);
    let ok = &reply["ok"];
    assert_eq!(ok["staged"]["name"], "beach.png");
    assert_eq!(ok["staged"]["mime"], "image/png");
    assert_eq!(ok["size_text"], "70 B");
    let thumb = ok["thumb_path"].as_str().unwrap();
    assert!(std::path::Path::new(thumb).is_file(), "{thumb}");
    // The same bytes under another name are the same file.
    assert_eq!(
        s.staged("again.png", &PNG)["sha256"],
        ok["staged"]["sha256"]
    );
}

#[test]
fn a_file_over_25_mb_is_refused_with_the_apps_words() {
    let mut s = Sheet::new();
    s.task("Trip");
    let big = vec![0u8; 25 * 1024 * 1024 + 1];
    let reply = s.import("big.bin", &big);
    assert_eq!(reply["err"]["code"], "validation", "{reply}");
    assert_eq!(reply["err"]["message"], "Over 25 MB: not sent");
}

#[test]
fn a_comment_of_files_alone_is_sent_and_its_files_show_with_paths_sizes_and_kinds() {
    let mut s = Sheet::new();
    let id = s.task("Trip");
    let photo = s.staged("beach.png", &PNG);
    let note = s.staged("plan.txt", b"hello");
    let sent = s.act(
        &id,
        json!({ "type": "comment_add", "body": "", "files": [photo, note] }),
    );
    let comment = &sent["sheet"]["comments"]["list"][0];
    assert_eq!(comment["raw"], "");
    let files = comment["files"].as_array().unwrap();
    assert_eq!(
        files
            .iter()
            .map(|f| f["name"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["beach.png", "plan.txt"]
    );
    assert_eq!(files[0]["is_image"], true);
    assert_eq!(files[1]["is_image"], false);
    assert_eq!(files[1]["size_text"], "5 B");
    assert_eq!(files[1]["file_present"], true);
    assert!(std::path::Path::new(files[1]["path"].as_str().unwrap()).is_file());
    assert!(files[0]["thumb_path"].is_string());
    assert!(files[1]["thumb_path"].is_null());
}

#[test]
fn a_comment_with_no_text_and_no_file_is_still_refused() {
    let mut s = Sheet::new();
    let id = s.task("Trip");
    let reply = s.reply(&id, json!({ "type": "comment_add", "body": "  " }));
    assert_eq!(reply["err"]["code"], "validation", "{reply}");
    assert!(s.comments(&id).is_empty());
}

#[test]
fn editing_a_comment_adds_and_removes_files_in_one_write() {
    let mut s = Sheet::new();
    let id = s.task("Trip");
    let photo = s.staged("beach.png", &PNG);
    let sent = s.act(
        &id,
        json!({ "type": "comment_add", "body": "Day one", "files": [photo] }),
    );
    let comment = &sent["sheet"]["comments"]["list"][0];
    let (cid, old) = (comment["id"].clone(), comment["files"][0]["id"].clone());
    let doc = s.staged("plan.txt", b"hello");
    let edited = s.act(
        &id,
        json!({ "type": "comment_edit", "comment_id": cid, "body": "Day one",
                "add": [doc], "remove": [old] }),
    );
    let files = edited["sheet"]["comments"]["list"][0]["files"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0]["name"], "plan.txt");
    // Nothing about the text changed: it is not "edited".
    assert!(
        !edited["sheet"]["comments"]["list"][0]["stamp"]
            .as_str()
            .unwrap()
            .contains("edited")
    );
}

#[test]
fn removing_a_file_says_so_and_undo_brings_it_back_where_it_was() {
    let mut s = Sheet::new();
    let id = s.task("Trip");
    let (a, b) = (s.staged("a.txt", b"one"), s.staged("b.txt", b"two"));
    let sent = s.act(
        &id,
        json!({ "type": "comment_add", "body": "Both", "files": [a, b] }),
    );
    let comment = &sent["sheet"]["comments"]["list"][0];
    let first = comment["files"][0].clone();
    let removed = s.act(
        &id,
        json!({ "type": "file_remove", "owner": "comment", "comment_id": comment["id"],
                "attachment_id": first["id"], "name": "a.txt" }),
    );
    assert_eq!(removed["toast"]["message"], "Removed a.txt");
    assert_eq!(
        removed["sheet"]["comments"]["list"][0]["files"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let back = s.undo(&id, &removed);
    let names: Vec<_> = back["sheet"]["comments"]["list"][0]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["a.txt", "b.txt"]);
    assert!(
        s.widget_records()
            .iter()
            .any(|(e, _, undo)| e == "attachment" && *undo)
    );
}

#[test]
fn the_last_file_of_a_comment_with_no_text_cannot_be_removed() {
    let mut s = Sheet::new();
    let id = s.task("Trip");
    let photo = s.staged("beach.png", &PNG);
    let sent = s.act(
        &id,
        json!({ "type": "comment_add", "body": "", "files": [photo] }),
    );
    let comment = &sent["sheet"]["comments"]["list"][0];
    let reply = s.reply(
        &id,
        json!({ "type": "file_remove", "owner": "comment", "comment_id": comment["id"],
                "attachment_id": comment["files"][0]["id"], "name": "beach.png" }),
    );
    assert_eq!(reply["err"]["code"], "validation", "{reply}");
    assert_eq!(s.comments(&id)[0]["files"].as_array().unwrap().len(), 1);
}

#[test]
fn the_notes_show_their_files_and_one_can_be_removed_with_undo() {
    let mut s = Sheet::new();
    let id = s.task("Trip");
    let staged = s.staged("map.png", &PNG);
    mnemora_todo::change_notes_files(
        &mut s.conn,
        &id,
        &[serde_json::from_value(staged).unwrap()],
        &[],
    )
    .unwrap();
    let files = s.read(&id)["notes"]["files"].as_array().unwrap().clone();
    assert_eq!(files[0]["name"], "map.png");
    let removed = s.act(
        &id,
        json!({ "type": "file_remove", "owner": "notes",
                "attachment_id": files[0]["id"], "name": "map.png" }),
    );
    assert_eq!(removed["toast"]["message"], "Removed map.png");
    assert!(
        removed["sheet"]["notes"]["files"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let back = s.undo(&id, &removed);
    assert_eq!(back["sheet"]["notes"]["files"].as_array().unwrap().len(), 1);
}

#[test]
fn a_file_that_has_not_arrived_has_no_path_and_says_when_it_will() {
    let mut s = Sheet::new();
    let id = s.task("Trip");
    let photo = s.staged("beach.png", &PNG);
    let sent = s.act(
        &id,
        json!({ "type": "comment_add", "body": "x", "files": [photo] }),
    );
    let file = sent["sheet"]["comments"]["list"][0]["files"][0].clone();
    // The other device's file is still on its way: nothing but the row is here.
    std::fs::remove_file(file["path"].as_str().unwrap()).unwrap();
    let now = s.comments(&id)[0]["files"][0].clone();
    assert_eq!(now["file_present"], false);
    assert!(now["path"].is_null());
    assert_eq!(now["arrives"], "Arrives when your other device syncs");
    assert!(
        now["thumb_path"].is_string(),
        "the thumbnail shows with the badge"
    );
}

#[test]
fn deleting_a_comment_takes_its_files_and_undo_returns_them() {
    let mut s = Sheet::new();
    let id = s.task("Trip");
    let photo = s.staged("beach.png", &PNG);
    let sent = s.act(
        &id,
        json!({ "type": "comment_add", "body": "x", "files": [photo] }),
    );
    let cid = sent["sheet"]["comments"]["list"][0]["id"].clone();
    let gone = s.act(&id, json!({ "type": "comment_delete", "comment_id": cid }));
    assert!(
        gone["sheet"]["comments"]["list"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let back = s.undo(&id, &gone);
    assert_eq!(
        back["sheet"]["comments"]["list"][0]["files"][0]["name"],
        "beach.png"
    );
}

#[test]
fn files_added_to_the_notes_attach_at_once_like_the_apps_paperclip() {
    let mut s = Sheet::new();
    let id = s.task("Trip");
    let photo = s.staged("map.png", &PNG);
    let added = s.act(&id, json!({ "type": "notes_files", "add": [photo] }));
    let files = added["sheet"]["notes"]["files"].as_array().unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0]["name"], "map.png");
    // The notes' words are untouched.
    assert_eq!(added["sheet"]["notes"]["raw"], "");
}
