//! Command-layer tests for acting on a Reflection's Next (ADR 0009, ADR 0028): Proposals kept with
//! the Reflection and applied by a tap, marked as the AI with the Reflection that suggested
//! them; fixed actions marked "from Next"; and what was handled, which stops an Intention's
//! carry-over and reaches the other device.

use mnemora_ai::{
    NewReflection, NextItem, NextKind, Proposal, ProposedTask, ReflectionKind, Source, TaskChange,
};
use mnemora_core::changelog;
use mnemora_harness::scripted::Reply;
use serde_json::{Value, json};

use crate::ai_reflections_make_tests::{
    app, get, input_of, local, reply, scripted, start, try_now,
};
use crate::ai_tools_tests::{TODAY, seed_entry, seed_task};
use crate::sync_address_tests::group;
use crate::test_support::{Cluster, TestApp};

const DAY: &str = "2026-10-24";
const ORIGIN: &str = "ai:reflection/day/2026-10-24";

fn clock() -> Value {
    json!({ "today": TODAY, "now": "12:00", "offset_min": 0 })
}

fn item(kind: NextKind, line: &str, source: Option<&str>, proposal: Option<Proposal>) -> NextItem {
    NextItem {
        key: String::new(),
        kind,
        line: line.to_owned(),
        source_id: source.map(str::to_owned),
        source_module: source.map(|_| "todo".to_owned()),
        since: None,
        proposal,
        handled: None,
    }
}

fn keep(app: &TestApp, start: &str, made_at: i64, next: Vec<NextItem>) {
    let new = NewReflection {
        kind: ReflectionKind::Day,
        start_date: start.to_owned(),
        end_date: start.to_owned(),
        verdict: "A calm day.".to_owned(),
        body: "Body.".to_owned(),
        next,
        sources: vec![Source {
            id: "x".into(),
            module: "todo".into(),
            title: "x".into(),
            date: None,
        }],
        made_at,
        provider_name: "Local".into(),
        model: "haiku".into(),
        made_from: None,
    };
    app.with_db(|db| mnemora_ai::upsert_reflection(db, &new, made_at).unwrap());
}

fn key_of(app: &TestApp, start: &str, line: &str) -> String {
    get(app, "day", start)["next"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["line"] == line)
        .unwrap()["key"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn local_at(day: &str) -> Value {
    json!({ "today": day, "now": "12:00", "offset_min": 0 })
}

fn reflection() -> Value {
    json!({ "origin": { "type": "reflection", "period": "day", "start": DAY }, "proposal": null })
}

fn act(app: &TestApp, key: &str, act: Value) -> Result<Value, Value> {
    app.invoke(
        "ai_next_act",
        json!({ "key": key, "reflection": reflection(), "act": act, "local": clock() }),
    )
}

fn apply(app: &TestApp, key: &str) -> Result<Value, Value> {
    act(app, key, json!({ "kind": "proposal" }))
}

fn undo(app: &TestApp, key: &str) -> Result<Vec<Value>, Value> {
    app.invoke("ai_next_undo", json!({ "key": key }))
}

/// The ids a handling points at.
fn target_ids(acted: &Value) -> Vec<String> {
    acted["handled"]["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap().to_owned())
        .collect()
}

fn task(app: &TestApp, id: &str) -> Value {
    app.invoke("todo_task", json!({ "id": id })).unwrap()
}

/// The source column of the newest change-log record of an item.
fn source_of(app: &TestApp, entity: &str, id: &str) -> Option<String> {
    app.with_db(|c| changelog::read(c, entity, id).unwrap())
        .pop()
        .unwrap()
        .source
}

fn by_ai_rows(app: &TestApp) -> Vec<Value> {
    let page: Value = app
        .invoke(
            "activity_page",
            json!({ "query": { "modules": ["todo"], "by_ai": true }, "cursor": null,
                    "limit": 200, "zone": "UTC" }),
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
#[allow(clippy::too_many_lines)] // one Proposal of each kind, then what each did: reads best together
fn every_kind_of_proposal_is_applied_by_a_tap_and_marked_as_the_ai_with_its_reflection() {
    let app = TestApp::new();
    let work = app
        .invoke::<Value>("todo_list_create", json!({ "name": "Work" }))
        .unwrap()["id"]
        .clone();
    let (done, later, wont, moved, stepped) = (
        seed_task(&app, "Send the parcel", None),
        seed_task(&app, "Call the bank", Some("2026-10-26")),
        seed_task(&app, "Learn violin", None),
        seed_task(&app, "File expenses", None),
        seed_task(&app, "Plan the trip", None),
    );
    let change = |id: &str, change: TaskChange| Proposal::ChangeTask {
        task_id: id.to_owned(),
        change,
    };
    keep(
        &app,
        DAY,
        10,
        vec![
            item(
                NextKind::Slipping,
                "Parcel",
                Some(&done),
                Some(Proposal::Done {
                    task_id: done.clone(),
                }),
            ),
            item(
                NextKind::Due,
                "Bank",
                Some(&later),
                Some(change(
                    &later,
                    TaskChange::Reschedule {
                        date: "2026-11-03".into(),
                    },
                )),
            ),
            item(
                NextKind::Intention,
                "Violin",
                Some(&wont),
                Some(change(&wont, TaskChange::WontDo)),
            ),
            item(
                NextKind::Thread,
                "Expenses",
                Some(&moved),
                Some(change(
                    &moved,
                    TaskChange::Move {
                        list: "work".into(),
                    },
                )),
            ),
            item(
                NextKind::Win,
                "Trip",
                Some(&stepped),
                Some(change(
                    &stepped,
                    TaskChange::AddStep {
                        text: "Book the train".into(),
                    },
                )),
            ),
        ],
    );

    let applied = apply(&app, &key_of(&app, DAY, "Parcel")).unwrap();
    assert_eq!(target_ids(&applied), std::slice::from_ref(&done));
    assert_eq!(applied["handled"]["action"], "proposal");
    assert_eq!(applied["handled"]["detail"], "Marked done");
    assert_eq!(task(&app, &done)["state"], "done");

    let moved_day = apply(&app, &key_of(&app, DAY, "Bank")).unwrap();
    assert_eq!(task(&app, &later)["due_date"], "2026-11-03");
    // Eight days on: not a weekday of the coming week, so the line names the date.
    assert_eq!(moved_day["handled"]["detail"], "Rescheduled to Tue 3 Nov");

    apply(&app, &key_of(&app, DAY, "Violin")).unwrap();
    assert_eq!(task(&app, &wont)["state"], "wont");

    apply(&app, &key_of(&app, DAY, "Expenses")).unwrap();
    assert_eq!(task(&app, &moved)["list_id"], work);

    apply(&app, &key_of(&app, DAY, "Trip")).unwrap();
    assert!(
        task(&app, &stepped)["notes"]
            .as_str()
            .unwrap()
            .contains("- [ ] Book the train")
    );

    // Every write is the AI's, naming the Reflection; Activity shows them by AI with that origin.
    for id in [&done, &later, &wont, &moved, &stepped] {
        assert_eq!(
            source_of(&app, "todo_task", id).as_deref(),
            Some(ORIGIN),
            "{id}"
        );
    }
    let rows = by_ai_rows(&app);
    assert!(
        rows.len() == 5
            && rows
                .iter()
                .all(|r| r["origin"] == "reflection/day/2026-10-24")
    );
}

#[test]
fn new_tasks_land_in_a_named_list_or_the_inbox_and_a_journal_prompt_is_not_applied() {
    let app = TestApp::new();
    let work = app
        .invoke::<Value>("todo_list_create", json!({ "name": "Work" }))
        .unwrap()["id"]
        .clone();
    keep(
        &app,
        DAY,
        10,
        vec![
            item(
                NextKind::Question,
                "Dentist?",
                None,
                Some(Proposal::NewTasks {
                    tasks: vec![
                        ProposedTask {
                            title: "Book dentist".into(),
                            due_date: Some("2026-10-30".into()),
                            list: Some("Work".into()),
                        },
                        ProposedTask {
                            title: "Buy stamps".into(),
                            due_date: Some("2026-01-01".into()),
                            list: Some("Inbox".into()),
                        },
                    ],
                }),
            ),
            item(
                NextKind::Wellbeing,
                "Rest",
                None,
                Some(Proposal::JournalPrompt {
                    text: "What helped?".into(),
                }),
            ),
        ],
    );

    let made = apply(&app, &key_of(&app, DAY, "Dentist?")).unwrap();
    let ids = target_ids(&made);
    assert_eq!(ids.len(), 2);
    assert_eq!(made["summary"], "Made 2 Tasks");
    assert_eq!(made["handled"]["detail"], "Made 2 Tasks");
    let (first, second) = (task(&app, &ids[0]), task(&app, &ids[1]));
    assert_eq!(first["title"], "Book dentist");
    assert_eq!(first["due_date"], "2026-10-30");
    assert_eq!(first["list_id"], work, "a List by its name");
    assert_eq!(second["list_id"], Value::Null, "the Inbox by its name");
    assert_eq!(
        second["due_date"],
        Value::Null,
        "a Due date that is past by now is left off"
    );
    for id in &ids {
        assert_eq!(
            source_of(&app, "todo_task", id).as_deref(),
            Some(ORIGIN),
            "{id}"
        );
    }
    // Each made Task's creation is kept with the handling: what Undo reverses.
    for target in made["handled"]["targets"].as_array().unwrap() {
        assert_eq!(target["records"].as_array().unwrap().len(), 1);
    }

    // A journal prompt is not applied (the screen opens Reply), and the item stays unhandled.
    let before = by_ai_rows(&app).len();
    let prompt = apply(&app, &key_of(&app, DAY, "Rest")).unwrap_err();
    assert!(prompt["message"].as_str().unwrap().contains("Reply"));
    assert_eq!(by_ai_rows(&app).len(), before);
    assert!(get(&app, "day", DAY)["next"][1]["handled"].is_null());
}

fn count_task_records(app: &TestApp) -> i64 {
    app.with_db(|c| {
        c.query_row(
            "SELECT COUNT(*) FROM change_log WHERE entity = 'todo_task'",
            [],
            |r| r.get(0),
        )
        .unwrap()
    })
}

#[test]
fn a_list_that_is_not_there_is_refused_and_the_split_makes_nothing() {
    let app = TestApp::new();
    keep(
        &app,
        DAY,
        10,
        vec![item(
            NextKind::Question,
            "Garden?",
            None,
            Some(Proposal::NewTasks {
                tasks: vec![
                    ProposedTask {
                        title: "Buy seeds".into(),
                        due_date: None,
                        list: None,
                    },
                    ProposedTask {
                        title: "Dig the bed".into(),
                        due_date: None,
                        list: Some("No such list".into()),
                    },
                ],
            }),
        )],
    );
    let before = count_task_records(&app);
    let error = apply(&app, &key_of(&app, DAY, "Garden?")).unwrap_err();
    assert!(
        error["message"].as_str().unwrap().contains("No such list"),
        "{error}"
    );
    // All or nothing: the first Task is not made, and the item is not handled.
    assert_eq!(count_task_records(&app), before);
    assert!(get(&app, "day", DAY)["next"][0]["handled"].is_null());
}

#[test]
fn a_proposal_that_cannot_be_applied_is_refused_and_writes_nothing() {
    let app = TestApp::new();
    let closed = seed_task(&app, "Already closed", None);
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": closed, "local": clock() }),
    )
    .unwrap();
    keep(
        &app,
        DAY,
        10,
        vec![
            item(
                NextKind::Slipping,
                "Closed",
                Some(&closed),
                Some(Proposal::Done {
                    task_id: closed.clone(),
                }),
            ),
            item(NextKind::Win, "No proposal", None, None),
        ],
    );
    let log_before = app.with_db(|c| changelog::read(c, "todo_task", &closed).unwrap().len());

    let gone = apply(&app, &key_of(&app, DAY, "Closed")).unwrap_err();
    assert!(gone["message"].as_str().unwrap().contains("not open"));
    assert!(apply(&app, &key_of(&app, DAY, "No proposal")).is_err());
    assert!(apply(&app, "win:~not an item").is_err());
    assert_eq!(
        app.with_db(|c| changelog::read(c, "todo_task", &closed).unwrap().len()),
        log_before
    );
}

#[test]
fn a_so_far_proposal_is_applied_with_the_time_it_was_written_and_checked_again() {
    let app = TestApp::new();
    let id = seed_task(&app, "Send the parcel", None);
    let call = |at: Option<&str>, proposal: Value| -> Result<Value, Value> {
        app.invoke(
            "ai_next_act",
            json!({ "key": "slipping:x",
                    "reflection": { "origin": { "type": "so_far", "period": "week",
                                                "start": "2026-10-19", "at": at },
                                    "proposal": proposal },
                    "act": { "kind": "proposal" },
                    "local": clock() }),
        )
    };
    // What a screen sends is held to the same checks as what the Model sent.
    assert!(call(Some("14:20"), json!({ "kind": "change_task", "task_id": id, "change": { "kind": "reschedule", "date": "soon" } })).is_err());
    assert!(call(Some("2pm"), json!({ "kind": "done", "task_id": id })).is_err());
    assert!(call(None, json!({ "kind": "done", "task_id": id })).is_err());
    assert!(call(Some("14:20"), Value::Null).is_err());
    // A Task the database does not hold (or that is deleted) is refused whatever the screen says.
    let gone = call(
        Some("14:20"),
        json!({ "kind": "done", "task_id": "no-such-task" }),
    );
    assert!(gone.is_err());
    let deleted = seed_task(&app, "Deleted already", None);
    app.invoke::<()>("todo_task_delete", json!({ "id": deleted }))
        .unwrap();
    assert!(call(Some("14:20"), json!({ "kind": "done", "task_id": deleted })).is_err());

    call(Some("14:20"), json!({ "kind": "done", "task_id": id })).unwrap();
    assert_eq!(task(&app, &id)["state"], "done");
    assert_eq!(
        source_of(&app, "todo_task", &id).as_deref(),
        Some("ai:sofar/week/2026-10-19@14:20")
    );
}

#[test]
#[allow(clippy::too_many_lines)] // one fixed action after another: reads best together
fn fixed_actions_are_marked_from_next_and_handle_the_item_in_one_go() {
    let app = TestApp::new();
    let (a, b, c) = (
        seed_task(&app, "A", None),
        seed_task(&app, "B", Some("2026-10-26")),
        seed_task(&app, "C", None),
    );
    let lines = [
        "Do A",
        "Do B",
        "Do C",
        "Done already",
        "Make one",
        "Reply",
        "Ask",
    ];
    keep(
        &app,
        DAY,
        10,
        lines
            .iter()
            .map(|l| item(NextKind::Slipping, l, None, None))
            .collect(),
    );
    let key = |line: &str| key_of(&app, DAY, line);

    let done = act(&app, &key("Do A"), json!({ "kind": "done", "task_id": a })).unwrap();
    assert_eq!(done["summary"], "Done");
    assert_eq!(done["handled"]["action"], "done");
    assert_eq!(task(&app, &a)["state"], "done");

    let moved = act(
        &app,
        &key("Do B"),
        json!({ "kind": "reschedule", "task_id": b, "date": "2026-10-28" }),
    )
    .unwrap();
    assert_eq!(task(&app, &b)["due_date"], "2026-10-28");
    assert_eq!(moved["handled"]["detail"], "Rescheduled to Wed");

    act(
        &app,
        &key("Do C"),
        json!({ "kind": "wont_do", "task_id": c }),
    )
    .unwrap();
    assert_eq!(task(&app, &c)["state"], "wont");
    for id in [&a, &b, &c] {
        assert_eq!(
            source_of(&app, "todo_task", id).as_deref(),
            Some("next:reflection/day/2026-10-24"),
            "{id}"
        );
    }

    let already = act(
        &app,
        &key("Done already"),
        json!({ "kind": "already_done" }),
    )
    .unwrap();
    assert_eq!(already["handled"]["targets"], json!([]));

    // A Task made with Quick add, an Entry saved as a Reply and a Conversation are handled with
    // their ids; the creation records of the first two are kept for Undo.
    let made = seed_task(&app, "Made by Quick add", None);
    let task_made = act(
        &app,
        &key("Make one"),
        json!({ "kind": "make_task", "task_id": made }),
    )
    .unwrap();
    assert_eq!(target_ids(&task_made), std::slice::from_ref(&made));
    assert_eq!(
        task_made["handled"]["targets"][0]["records"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let entry = seed_entry(&app, TODAY, "My reply");
    let reply = act(
        &app,
        &key("Reply"),
        json!({ "kind": "reply", "entry_id": entry }),
    )
    .unwrap();
    assert_eq!(reply["handled"]["targets"][0]["kind"], "entry");
    let ask = act(
        &app,
        &key("Ask"),
        json!({ "kind": "ask", "conversation_id": "c-1" }),
    )
    .unwrap();
    assert_eq!(ask["handled"]["targets"][0]["kind"], "conversation");
    assert_eq!(ask["handled"]["targets"][0]["records"], json!([]));

    // A Task or Entry that is not there cannot be claimed.
    assert!(
        act(
            &app,
            &key("Make one"),
            json!({ "kind": "make_task", "task_id": "nope" })
        )
        .is_err()
    );
    assert!(
        act(
            &app,
            &key("Reply"),
            json!({ "kind": "reply", "entry_id": "nope" })
        )
        .is_err()
    );
}

#[test]
fn a_screen_cannot_claim_to_be_the_ai() {
    let app = TestApp::new();
    let d = seed_task(&app, "D", None);
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": d, "local": clock(), "source": "ai:run/x/y" }),
    )
    .unwrap();
    assert_eq!(source_of(&app, "todo_task", &d), None, "typed in the app");
}

#[test]
fn an_action_that_fails_does_not_mark_the_item_handled() {
    let app = TestApp::new();
    let id = seed_task(&app, "Closed", None);
    app.invoke::<Value>("todo_task_complete", json!({ "id": id, "local": clock() }))
        .unwrap();
    keep(
        &app,
        DAY,
        10,
        vec![item(NextKind::Slipping, "Closed", Some(&id), None)],
    );
    let key = key_of(&app, DAY, "Closed");
    assert!(act(&app, &key, json!({ "kind": "wont_do", "task_id": id })).is_err());
    assert!(
        act(
            &app,
            &key,
            json!({ "kind": "reschedule", "task_id": id, "date": "2020-01-01" })
        )
        .is_err()
    );
    assert!(get(&app, "day", DAY)["next"][0]["handled"].is_null());
}

/// Handles the item `key` of the Reflection of `DAY` with a fixed action that writes nothing.
fn handle(app: &TestApp, key: &str, action: &str, id: Option<&str>) -> Value {
    let act_json = match (action, id) {
        ("already_done", _) => json!({ "kind": "already_done" }),
        ("make_task", Some(id)) => json!({ "kind": "make_task", "task_id": id }),
        ("reply", Some(id)) => json!({ "kind": "reply", "entry_id": id }),
        ("ask", Some(id)) => json!({ "kind": "ask", "conversation_id": id }),
        _ => panic!("{action}"),
    };
    act(app, key, act_json).unwrap()
}

fn next_lines(app: &TestApp, today: &str) -> Value {
    app.invoke("ai_reflection_next", json!({ "today": today }))
        .unwrap()
}

#[test]
fn a_handled_item_stays_with_what_was_done_and_can_be_handled_on_any_reflection() {
    let app = TestApp::new();
    keep(
        &app,
        "2026-10-23",
        10,
        vec![item(
            NextKind::Intention,
            "Old intention",
            Some("t-old"),
            None,
        )],
    );
    keep(
        &app,
        DAY,
        20,
        vec![
            item(NextKind::Intention, "Call the dentist", Some("t1"), None),
            item(NextKind::Win, "Walks", None, None),
        ],
    );
    let key = key_of(&app, DAY, "Call the dentist");
    let made = seed_task(&app, "Call the dentist", None);
    handle(&app, &key, "make_task", Some(&made));

    let got = get(&app, "day", DAY);
    let handled = &got["next"][0]["handled"];
    assert_eq!(handled["action"], "make_task");
    assert_eq!(handled["targets"][0]["id"], made);
    assert_eq!(handled["on"], TODAY);
    assert!(got["next"][1]["handled"].is_null());
    // Home still lists it, with what was done; the other item is untouched.
    let next = next_lines(&app, "2026-10-25");
    assert_eq!(next["items"].as_array().unwrap().len(), 2);
    assert_eq!(next["items"][0]["handled"]["action"], "make_task");
    // The Reflection of an older day takes it too (with the origin it is in), and handling
    // again replaces.
    let old = key_of(&app, "2026-10-23", "Old intention");
    let on_old = |act: Value| {
        app.invoke::<Value>(
            "ai_next_act",
            json!({ "key": old, "local": clock(), "act": act,
                    "reflection": { "origin": { "type": "reflection", "period": "day",
                                                "start": "2026-10-23" }, "proposal": null } }),
        )
        .unwrap()
    };
    on_old(json!({ "kind": "already_done" }));
    assert_eq!(
        get(&app, "day", "2026-10-23")["next"][0]["handled"]["action"],
        "already_done"
    );
    let entry = seed_entry(&app, TODAY, "Replied");
    on_old(json!({ "kind": "reply", "entry_id": entry }));
    assert_eq!(
        get(&app, "day", "2026-10-23")["next"][0]["handled"]["targets"][0]["id"],
        entry
    );

    // Plain dismissal works as before: the item goes.
    let walks = key_of(&app, DAY, "Walks");
    app.invoke::<()>(
        "ai_next_dismiss",
        json!({ "key": walks, "today": "2026-10-25" }),
    )
    .unwrap();
    assert_eq!(
        next_lines(&app, "2026-10-25")["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // Undo: the item is as it was (the Task the person made with Quick add is undone with it).
    undo(&app, &key).unwrap();
    assert!(get(&app, "day", DAY)["next"][0]["handled"].is_null());
    assert!(undo(&app, &key).is_err(), "nothing is handled any more");
    assert!(act(&app, " ", json!({ "kind": "already_done" })).is_err());
    // What was done is never part of the stored Reflection.
    let stored: String = app.with_db(|c| {
        c.query_row(
            "SELECT next FROM ai_reflections WHERE start_date = ?1",
            [DAY],
            |r| r.get(0),
        )
        .unwrap()
    });
    assert!(!stored.contains("\"handled\":{"), "{stored}");
}

#[test]
fn a_handling_keeps_its_detail_and_every_target_and_an_old_one_still_reads() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", Some("2026-10-27"));
    keep(
        &app,
        DAY,
        20,
        vec![
            item(
                NextKind::Due,
                "Book dentist",
                Some(&id),
                Some(Proposal::ChangeTask {
                    task_id: id.clone(),
                    change: TaskChange::Reschedule {
                        date: "2026-10-30".into(),
                    },
                }),
            ),
            item(NextKind::Win, "Walks", None, None),
        ],
    );
    let applied = apply(&app, &key_of(&app, DAY, "Book dentist")).unwrap();
    assert_eq!(applied["summary"], "Rescheduled to Fri 30 Oct");
    let handled = get(&app, "day", DAY)["next"][0]["handled"].clone();
    assert_eq!(handled["targets"], applied["handled"]["targets"]);
    assert_eq!(handled["detail"], "Rescheduled to Fri");
    assert!(
        handled.get("target").is_none(),
        "one field for what it points at"
    );

    // A row written before targets were listed (one target, no detail) still reads whole.
    let walks = key_of(&app, DAY, "Walks");
    let made = seed_task(&app, "Walk", None);
    handle(&app, &walks, "make_task", Some(&made));
    app.with_db(|c| {
        c.execute(
            "UPDATE ai_next_dismissals SET targets = NULL, detail = NULL WHERE key = ?1",
            [&walks],
        )
        .unwrap();
    });
    let old = get(&app, "day", DAY)["next"][1]["handled"].clone();
    assert_eq!(
        old["targets"],
        json!([{ "kind": "task", "id": made, "records": [] }])
    );
    assert!(old["detail"].is_null());
}

#[test]
fn undoing_a_split_removes_every_task_it_made_and_shows_the_item_again() {
    let app = TestApp::new();
    let task = |title: &str| ProposedTask {
        title: title.into(),
        due_date: None,
        list: None,
    };
    keep(
        &app,
        DAY,
        10,
        vec![item(
            NextKind::Intention,
            "Plan the move",
            None,
            Some(Proposal::NewTasks {
                tasks: vec![task("Boxes"), task("Van"), task("Keys")],
            }),
        )],
    );
    let key = key_of(&app, DAY, "Plan the move");
    let made = apply(&app, &key).unwrap();
    let ids = target_ids(&made);
    assert_eq!(ids.len(), 3);
    undo(&app, &key).unwrap();
    for id in &ids {
        assert!(
            app.invoke::<Value>("todo_task", json!({ "id": id }))
                .is_err(),
            "{id} is gone"
        );
    }
    assert!(get(&app, "day", DAY)["next"][0]["handled"].is_null());
    // Each removal is an Undo row of Activity, which can be undone in turn.
    let sources: Vec<String> = ids
        .iter()
        .map(|id| source_of(&app, "todo_task", id).unwrap())
        .collect();
    assert!(
        sources.iter().all(|s| s.starts_with("undo:")),
        "{sources:?}"
    );
}

#[test]
fn undoing_a_handling_reverses_what_the_action_made_and_keeps_the_persons_later_edits() {
    let app = TestApp::new();
    let id = seed_task(&app, "Send the parcel", Some("2026-10-27"));
    keep(
        &app,
        DAY,
        10,
        vec![item(NextKind::Due, "Parcel", Some(&id), None)],
    );
    let key = key_of(&app, DAY, "Parcel");
    act(
        &app,
        &key,
        json!({ "kind": "reschedule", "task_id": id, "date": "2026-10-30" }),
    )
    .unwrap();
    // The person renames it afterwards: that edit is not the action's to take back.
    app.invoke::<Value>(
        "todo_task_update",
        json!({ "id": id, "title": "Send the big parcel", "notes": "", "sessionId": "edit" }),
    )
    .unwrap();
    undo(&app, &key).unwrap();
    let after = task(&app, &id);
    assert_eq!(after["due_date"], "2026-10-27", "the date is back");
    assert_eq!(
        after["title"], "Send the big parcel",
        "the later edit stays"
    );
    assert!(get(&app, "day", DAY)["next"][0]["handled"].is_null());
}

#[test]
fn a_reply_is_undone_through_the_undo_engine_and_what_activity_undid_is_skipped() {
    let app = TestApp::new();
    let entry = seed_entry(&app, TODAY, "My answer");
    let id = seed_task(&app, "Parcel", None);
    keep(
        &app,
        DAY,
        10,
        vec![
            item(NextKind::Question, "Why?", None, None),
            item(NextKind::Slipping, "Parcel", Some(&id), None),
        ],
    );
    let key = key_of(&app, DAY, "Why?");
    handle(&app, &key, "reply", Some(&entry));
    undo(&app, &key).unwrap();
    // The Entry is gone by an Undo (a record of its own that can be undone), not a delete.
    let log = app.with_db(|c| changelog::read(c, "journal_entry", &entry).unwrap());
    let last = log.last().unwrap();
    assert!(last.source.as_deref().unwrap().starts_with("undo:"));
    assert!(get(&app, "day", DAY)["next"][0]["handled"].is_null());

    // The person undid the Done in Activity first: the handling comes off with it.
    let parcel = key_of(&app, DAY, "Parcel");
    let done = act(&app, &parcel, json!({ "kind": "done", "task_id": id })).unwrap();
    let record = done["handled"]["targets"][0]["records"][0].clone();
    app.invoke::<Value>("activity_undo", json!({ "record": record }))
        .unwrap();
    assert!(get(&app, "day", DAY)["next"][1]["handled"].is_null());
    assert_eq!(undo(&app, &parcel).unwrap_err()["code"], "not_found");
    assert_eq!(task(&app, &id)["state"], "open");
}

#[test]
fn a_handled_intention_does_not_carry_over_to_the_next_day() {
    let app = app();
    let early = seed_entry(&app, "2026-12-14", "Tomorrow I will call the dentist.");
    let late = seed_entry(&app, "2026-12-15", "Slept in.");
    let provider = scripted(vec![
        Reply::text(&[&reply(
            "A plan.",
            json!([{ "kind": "intention", "line": "Call the dentist", "source_id": early }]),
            &[&early],
        )]),
        Reply::text(&[&reply("A rest.", json!([]), &[&late])]),
    ]);
    start(&app, &provider);
    // Only the 14th is due first: handle its item before the 15th is made.
    app.invoke::<Value>(
        "ai_reflection_make",
        json!({ "kind": "day", "startDate": "2026-12-14", "local": local() }),
    )
    .unwrap();
    let key = key_of(&app, "2026-12-14", "Call the dentist");
    app.invoke::<Value>(
        "ai_next_act",
        json!({ "key": key, "act": { "kind": "already_done" }, "local": local_at("2026-12-15"),
                "reflection": { "origin": { "type": "reflection", "period": "day",
                                            "start": "2026-12-14" }, "proposal": null } }),
    )
    .unwrap();
    try_now(&app);

    assert_eq!(
        input_of(&provider, 1)["previous_next"],
        json!([]),
        "a handled Intention is not carried into the next day's input"
    );
}

#[test]
fn a_proposal_the_model_sends_is_kept_with_the_reflection_and_a_bad_one_is_dropped() {
    let app = app();
    let entry = seed_entry(&app, "2026-12-15", "Need to book the dentist.");
    let provider = scripted(vec![Reply::text(&[&reply(
        "A plan.",
        json!([
            { "kind": "intention", "line": "Book the dentist", "source_id": entry,
              "proposal": { "kind": "new_tasks", "tasks": [{ "title": "Book dentist", "due": "2026-12-18" }] } },
            { "kind": "thread", "line": "Parcel", "source_id": entry,
              "proposal": { "kind": "done", "task_id": "made-up" } },
        ]),
        &[&entry],
    )])]);
    start(&app, &provider);
    try_now(&app);

    let got = get(&app, "day", "2026-12-15");
    assert_eq!(got["next"][0]["proposal"]["kind"], "new_tasks");
    assert_eq!(
        got["next"][0]["proposal"]["tasks"][0]["due_date"],
        "2026-12-18"
    );
    assert!(got["next"][1]["proposal"].is_null());
    assert!(provider.requests()[0].system.contains("\"proposal\""));
}

fn pair() -> Cluster {
    group(2)
}

#[test]
fn what_was_handled_reaches_the_other_device_and_so_does_taking_it_back() {
    let c = pair();
    keep(
        &c[0],
        DAY,
        Cluster::START,
        vec![item(
            NextKind::Intention,
            "Call the dentist",
            Some("t1"),
            None,
        )],
    );
    c.sync_all();
    let key = key_of(&c[0], DAY, "Call the dentist");
    let entry = seed_entry(&c[0], TODAY, "Done it");
    handle(&c[0], &key, "reply", Some(&entry));
    c.sync_all();
    for d in 0..2 {
        let handled = &get(&c[d], "day", DAY)["next"][0]["handled"];
        assert_eq!(handled["action"], "reply", "device {d}");
        assert_eq!(handled["targets"][0]["kind"], "entry");
        assert_eq!(handled["targets"][0]["id"], entry);
        // The records travel with it, so the other device can Undo too.
        assert_eq!(
            handled["targets"][0]["records"].as_array().unwrap().len(),
            1,
            "device {d}"
        );
        assert_eq!(handled["on"], TODAY);
    }
    // The latest action wins as a whole: handling again on the other device, then taking back.
    c[1].clock().advance(10_000);
    handle(&c[1], &key, "ask", Some("c-1"));
    c.sync_all();
    assert_eq!(
        get(&c[0], "day", DAY)["next"][0]["handled"]["targets"][0]["id"],
        "c-1"
    );
    c[0].clock().advance(10_000);
    undo(&c[0], &key).unwrap();
    c.sync_all();
    for d in 0..2 {
        assert!(
            get(&c[d], "day", DAY)["next"][0]["handled"].is_null(),
            "device {d}"
        );
    }
}

const RULES: &str = include_str!("../../src/lib/ipc/fixtures/next-rules.json");

/// Replaces `$t<n>` and `$e<n>` in every string of `value` by the n-th Task or Entry id.
fn fill(value: &Value, tasks: &[String], entries: &[String]) -> Value {
    match value {
        Value::String(text) => {
            let id = |ids: &[String]| -> Option<String> {
                ids.get(text.get(2..)?.parse::<usize>().ok()?).cloned()
            };
            let found = match text.get(..2) {
                Some("$t") => id(tasks),
                Some("$e") => id(entries),
                _ => None,
            };
            json!(found.unwrap_or_else(|| text.clone()))
        }
        Value::Array(items) => json!(
            items
                .iter()
                .map(|v| fill(v, tasks, entries))
                .collect::<Vec<_>>()
        ),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), fill(v, tasks, entries)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// The shared Next rules (`next-rules.json`), through the commands. Keep in step with the run in
/// `mock-reflections.test.ts`.
#[test]
fn the_shared_next_rules_hold_through_the_commands() {
    let rules: Value = serde_json::from_str(RULES).unwrap();
    for case in rules["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let app = TestApp::new();
        for list in case["lists"].as_array().unwrap() {
            app.invoke::<Value>("todo_list_create", json!({ "name": list }))
                .unwrap();
        }
        let tasks: Vec<String> = case["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| seed_task(&app, t["title"].as_str().unwrap(), t["due"].as_str()))
            .collect();
        let entries: Vec<String> = case["entries"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|t| seed_entry(&app, TODAY, t.as_str().unwrap()))
            .collect();
        let next: Vec<NextItem> = case["next"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| {
                let source = n["task"]
                    .as_u64()
                    .map(|t| tasks[usize::try_from(t).unwrap()].clone());
                let proposal = n.get("proposal").map(|p| {
                    serde_json::from_value::<Proposal>(fill(p, &tasks, &entries)).unwrap()
                });
                item(
                    serde_json::from_value(n["kind"].clone()).unwrap(),
                    n["line"].as_str().unwrap(),
                    source.as_deref(),
                    proposal,
                )
            })
            .collect();
        let lines: Vec<String> = next.iter().map(|i| i.line.clone()).collect();
        keep(&app, DAY, 10, next);
        for step in case["steps"].as_array().unwrap() {
            let line = &lines[usize::try_from(step["item"].as_u64().unwrap()).unwrap()];
            let key = key_of(&app, DAY, line);
            let expect = &step["expect"];
            let got = if step["undo"] == true {
                undo(&app, &key).map(|_| Value::Null)
            } else {
                act(&app, &key, fill(&step["act"], &tasks, &entries))
            };
            if let Some(error) = expect["error"].as_str() {
                let failed = got.expect_err(name);
                assert!(
                    failed["message"].as_str().unwrap().contains(error),
                    "{name}: {failed}"
                );
            } else if expect["ok"] == true {
                got.expect(name);
            } else {
                let acted = got.expect(name);
                assert_eq!(acted["summary"], expect["summary"], "{name}: summary");
                assert_eq!(
                    acted["handled"]["action"], expect["action"],
                    "{name}: action"
                );
                assert_eq!(
                    acted["handled"]["detail"], expect["detail"],
                    "{name}: detail"
                );
                assert_eq!(
                    acted["handled"]["targets"].as_array().unwrap().len(),
                    usize::try_from(expect["targets"].as_u64().unwrap()).unwrap(),
                    "{name}: targets"
                );
            }
            let shown = get(&app, "day", DAY)["next"]
                .as_array()
                .unwrap()
                .iter()
                .find(|i| i["line"] == line.as_str())
                .unwrap()["handled"]["action"]
                .clone();
            assert_eq!(shown, expect["shows"], "{name}: shows");
        }
    }
}

#[test]
fn undoing_the_action_from_activity_shows_the_item_open_again_and_only_when_all_is_undone() {
    let app = TestApp::new();
    let id = seed_task(&app, "Parcel", Some("2026-10-27"));
    keep(
        &app,
        DAY,
        10,
        vec![item(NextKind::Slipping, "Parcel", Some(&id), None)],
    );
    let key = key_of(&app, DAY, "Parcel");
    let done = act(&app, &key, json!({ "kind": "done", "task_id": id })).unwrap();
    assert!(!get(&app, "day", DAY)["next"][0]["handled"].is_null());

    let record = done["handled"]["targets"][0]["records"][0].clone();
    let undone: Value = app
        .invoke("activity_undo", json!({ "record": record }))
        .unwrap();

    assert!(get(&app, "day", DAY)["next"][0]["handled"].is_null());
    // Redo does not hand the item back: the person can act again, which is the safe side.
    let redo = undone["new_record"].clone();
    app.invoke::<Value>("activity_undo", json!({ "record": redo }))
        .unwrap();
    assert!(get(&app, "day", DAY)["next"][0]["handled"].is_null());
}

#[test]
fn a_reply_entry_is_marked_as_from_next_and_a_claim_to_be_the_ai_is_not_believed() {
    let app = TestApp::new();
    let entry = |text: &str, source: &str| -> String {
        let made: Value = app
            .invoke(
                "journal_entry_create",
                json!({ "entry": { "page_date": TODAY, "text": text, "written_tz": "UTC",
                                   "written_offset_min": 0, "session_id": text },
                         "source": source }),
            )
            .unwrap();
        made["id"].as_str().unwrap().to_owned()
    };
    let reply = entry("My reply", &format!("next:{ORIGIN}"));
    assert_eq!(
        source_of(&app, "journal_entry", &reply).as_deref(),
        Some(format!("next:{ORIGIN}").as_str())
    );
    let claim = entry("Not the AI", "ai:run/c/q");
    assert_eq!(source_of(&app, "journal_entry", &claim), None);
}

#[test]
fn a_sourceless_line_cut_at_a_space_keeps_a_key_without_a_trailing_space_and_reads_back_as_replied()
{
    let app = TestApp::new();
    // 119 letters, a space, then more: the 120-character cut ends on the space.
    let line = format!("{} and then some more words", "a".repeat(119));
    keep(
        &app,
        DAY,
        10,
        vec![item(NextKind::Wellbeing, &line, None, None)],
    );
    let key = key_of(&app, DAY, &line);
    assert_eq!(key, key.trim(), "the key must not end in a space");

    // The real command, with the key as the screen has it, stores the handling under that key.
    let entry = seed_entry(&app, TODAY, "My reply");
    let acted = act(&app, &key, json!({ "kind": "reply", "entry_id": entry })).unwrap();
    assert_eq!(acted["handled"]["action"], "reply");
    // Both reads put it on the item: the Reflection and the Next list.
    let handled = &get(&app, "day", DAY)["next"][0]["handled"];
    assert_eq!(handled["action"], "reply");
    assert_eq!(handled["targets"][0]["id"], entry);
    let shown = next_lines(&app, "2026-10-25");
    assert_eq!(shown["items"][0]["handled"]["action"], "reply");
}
