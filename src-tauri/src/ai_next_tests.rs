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

fn apply(app: &TestApp, key: &str) -> Result<Value, Value> {
    app.invoke(
        "ai_next_apply",
        json!({ "key": key, "reflection": { "kind": "day", "start_date": DAY,
                                            "so_far_at": null, "proposal": null },
                "local": clock() }),
    )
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
    assert_eq!(applied["target"], json!({ "kind": "task", "id": done }));
    assert_eq!(task(&app, &done)["state"], "done");

    apply(&app, &key_of(&app, DAY, "Bank")).unwrap();
    assert_eq!(task(&app, &later)["due_date"], "2026-11-03");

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
    assert_eq!(rows.len(), 5);
    assert!(
        rows.iter()
            .all(|r| r["source"] == "ai" && r["origin"] == "reflection/day/2026-10-24")
    );
}

#[test]
fn new_tasks_land_in_a_named_list_or_the_inbox_and_a_journal_prompt_writes_nothing() {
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
                            list: Some("No such list".into()),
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
    let ids: Vec<String> = made["task_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(ids.len(), 2);
    assert_eq!(made["target"]["id"], ids[0]);
    let (first, second) = (task(&app, &ids[0]), task(&app, &ids[1]));
    assert_eq!(first["title"], "Book dentist");
    assert_eq!(first["due_date"], "2026-10-30");
    assert_eq!(first["list_id"], work, "a List by its name");
    assert_eq!(
        second["list_id"],
        Value::Null,
        "an unknown List is the Inbox"
    );
    assert_eq!(
        second["due_date"],
        Value::Null,
        "a past Due date is left off"
    );

    for id in &ids {
        assert_eq!(
            source_of(&app, "todo_task", id).as_deref(),
            Some(ORIGIN),
            "{id}"
        );
    }

    // A journal prompt writes nothing: the screen opens Reply with it.
    let before = by_ai_rows(&app).len();
    let prompt = apply(&app, &key_of(&app, DAY, "Rest")).unwrap();
    assert_eq!(prompt["task_ids"], json!([]));
    assert_eq!(by_ai_rows(&app).len(), before);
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
    let call = |so_far_at: &str, proposal: Value| -> Result<Value, Value> {
        app.invoke(
            "ai_next_apply",
            json!({ "key": "slipping:x",
                    "reflection": { "kind": "week", "start_date": "2026-10-19",
                                    "so_far_at": so_far_at, "proposal": proposal },
                    "local": clock() }),
        )
    };
    call("14:20", json!({ "kind": "done", "task_id": id })).unwrap();
    assert_eq!(task(&app, &id)["state"], "done");
    assert_eq!(
        source_of(&app, "todo_task", &id).as_deref(),
        Some("ai:sofar/week/2026-10-19@14:20")
    );
    // What a screen sends is held to the same checks as what the Model sent.
    assert!(call("14:20", json!({ "kind": "change_task", "task_id": id, "change": { "kind": "reschedule", "date": "soon" } })).is_err());
    assert!(call("2pm", json!({ "kind": "done", "task_id": id })).is_err());
    assert!(call("14:20", Value::Null).is_err());
}

#[test]
fn fixed_actions_are_marked_from_next_and_a_screen_cannot_claim_to_be_the_ai() {
    let app = TestApp::new();
    let (a, b, c) = (
        seed_task(&app, "A", None),
        seed_task(&app, "B", Some("2026-10-26")),
        seed_task(&app, "C", None),
    );
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": a, "local": clock(), "source": "next" }),
    )
    .unwrap();
    app.invoke::<Value>(
        "todo_task_set_when",
        json!({ "id": b, "date": "2026-11-03", "time": null, "repeat": null,
                "local": clock(), "source": "next" }),
    )
    .unwrap();
    app.invoke::<Value>(
        "todo_task_wont_do",
        json!({ "id": c, "local": clock(), "source": "next" }),
    )
    .unwrap();
    let made: Value = app
        .invoke(
            "todo_task_create",
            json!({ "title": "From Next", "source": "next" }),
        )
        .unwrap();
    for id in [&a, &b, &c, made["id"].as_str().unwrap()] {
        assert_eq!(
            source_of(&app, "todo_task", id).as_deref(),
            Some("next"),
            "{id}"
        );
    }

    let d = seed_task(&app, "D", None);
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": d, "local": clock(), "source": "ai:run/x/y" }),
    )
    .unwrap();
    assert_eq!(source_of(&app, "todo_task", &d), None, "typed in the app");
}

fn handle(app: &TestApp, key: &str, action: &str, target: Value) {
    let targets = if target.is_null() {
        json!([])
    } else {
        json!([target])
    };
    app.invoke::<()>(
        "ai_next_handle",
        json!({ "key": key, "today": "2026-10-26", "action": action,
                "targets": targets, "detail": null }),
    )
    .unwrap();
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
    handle(
        &app,
        &key,
        "make_task",
        json!({ "kind": "task", "id": "made-1" }),
    );

    let got = get(&app, "day", DAY);
    let handled = &got["next"][0]["handled"];
    assert_eq!(handled["action"], "make_task");
    assert_eq!(handled["target"], json!({ "kind": "task", "id": "made-1" }));
    assert_eq!(handled["on"], "2026-10-26");
    assert!(got["next"][1]["handled"].is_null());
    // Home still lists it, with what was done; the other item is untouched.
    let next = next_lines(&app, "2026-10-25");
    assert_eq!(next["items"].as_array().unwrap().len(), 2);
    assert_eq!(next["items"][0]["handled"]["action"], "make_task");
    // The kept Reflection of an older day takes it too, and handling again replaces.
    let old = key_of(&app, "2026-10-23", "Old intention");
    handle(&app, &old, "already_done", Value::Null);
    assert_eq!(
        get(&app, "day", "2026-10-23")["next"][0]["handled"]["action"],
        "already_done"
    );
    handle(&app, &old, "reply", json!({ "kind": "entry", "id": "e-1" }));
    assert_eq!(
        get(&app, "day", "2026-10-23")["next"][0]["handled"]["target"]["id"],
        "e-1"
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

    // Undo: the item is as it was.
    app.invoke::<()>("ai_next_unhandle", json!({ "key": key }))
        .unwrap();
    assert!(get(&app, "day", DAY)["next"][0]["handled"].is_null());
    assert!(
        app.invoke::<()>("ai_next_unhandle", json!({ "key": key }))
            .is_err()
    );
    assert!(
        app.invoke::<()>(
            "ai_next_handle",
            json!({ "key": " ", "today": "2026-10-26", "action": "done", "targets": [], "detail": null })
        )
        .is_err()
    );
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
    keep(
        &app,
        DAY,
        20,
        vec![
            item(NextKind::Intention, "Plan the move", Some("t1"), None),
            item(NextKind::Win, "Walks", None, None),
        ],
    );
    let key = key_of(&app, DAY, "Plan the move");
    let made = json!([
        { "kind": "task", "id": "a" },
        { "kind": "task", "id": "b" },
        { "kind": "task", "id": "c" },
    ]);
    app.invoke::<()>(
        "ai_next_handle",
        json!({ "key": key, "today": "2026-10-26", "action": "proposal",
                "targets": made, "detail": "2026-10-30" }),
    )
    .unwrap();
    let handled = get(&app, "day", DAY)["next"][0]["handled"].clone();
    assert_eq!(handled["targets"], made);
    assert_eq!(handled["target"], json!({ "kind": "task", "id": "a" }));
    assert_eq!(handled["detail"], "2026-10-30");

    // A row written before targets were listed (one target, no detail) still reads whole.
    let walks = key_of(&app, DAY, "Walks");
    handle(
        &app,
        &walks,
        "make_task",
        json!({ "kind": "task", "id": "z" }),
    );
    app.with_db(|c| {
        c.execute(
            "UPDATE ai_next_dismissals SET targets = NULL, detail = NULL WHERE key = ?1",
            [&walks],
        )
        .unwrap();
    });
    let old = get(&app, "day", DAY)["next"][1]["handled"].clone();
    assert_eq!(old["targets"], json!([{ "kind": "task", "id": "z" }]));
    assert!(old["detail"].is_null());
}

#[test]
fn applying_a_reschedule_reports_the_new_date_for_the_handled_line() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", Some("2026-10-27"));
    keep(
        &app,
        DAY,
        20,
        vec![item(
            NextKind::Due,
            "Book dentist",
            Some(&id),
            Some(Proposal::ChangeTask {
                task_id: id.clone(),
                change: TaskChange::Reschedule {
                    date: "2026-10-30".into(),
                },
            }),
        )],
    );
    let applied = apply(&app, &key_of(&app, DAY, "Book dentist")).unwrap();
    assert_eq!(applied["summary"], "Rescheduled");
    assert_eq!(applied["detail"], "2026-10-30");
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
    app.invoke::<()>(
        "ai_next_handle",
        json!({ "key": key, "today": "2026-12-15", "action": "already_done", "targets": [], "detail": null }),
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
    handle(
        &c[0],
        &key,
        "reply",
        json!({ "kind": "entry", "id": "e-9" }),
    );
    c.sync_all();
    for d in 0..2 {
        let handled = &get(&c[d], "day", DAY)["next"][0]["handled"];
        assert_eq!(handled["action"], "reply", "device {d}");
        assert_eq!(handled["target"], json!({ "kind": "entry", "id": "e-9" }));
        assert_eq!(handled["on"], "2026-10-26");
    }
    // The latest action wins as a whole: handling again on the other device, then taking back.
    c[1].clock().advance(10_000);
    handle(
        &c[1],
        &key,
        "ask",
        json!({ "kind": "conversation", "id": "c-1" }),
    );
    c.sync_all();
    assert_eq!(
        get(&c[0], "day", DAY)["next"][0]["handled"]["target"]["id"],
        "c-1"
    );
    c[0].clock().advance(10_000);
    c[0].invoke::<()>("ai_next_unhandle", json!({ "key": key }))
        .unwrap();
    c.sync_all();
    for d in 0..2 {
        assert!(
            get(&c[d], "day", DAY)["next"][0]["handled"].is_null(),
            "device {d}"
        );
    }
}
