//! Command-layer tests for the Reflections page: record dates and the stale flag, making a Week or
//! Month with its missing parts, "So far", and the Backlog of older periods. A scripted Provider
//! plays the Model and the clock stands at noon on 16 Dec 2026, so Days up to the 15th are over.

use mnemora_harness::Failure;
use mnemora_harness::scripted::Reply;
use serde_json::{Value, json};

use crate::ai_reflections::ReflectionState;
use crate::ai_reflections_make_tests::{
    HOUR, MODEL, NOON, app, events, get, input_of, local, reply, scripted, set, start, try_now,
};
use crate::ai_tools_tests::{seed_entry, seed_task};

fn day_reply(verdict: &str, id: &str) -> Reply {
    Reply::text(&[&reply(verdict, json!([]), &[id])])
}

fn dates(app: &crate::test_support::TestApp, from: &str, to: &str) -> Value {
    app.invoke(
        "ai_reflection_dates",
        json!({ "from": from, "to": to, "local": local() }),
    )
    .unwrap()
}

fn make(app: &crate::test_support::TestApp, kind: &str, start: &str) -> Result<Value, Value> {
    app.invoke(
        "ai_reflection_make",
        json!({ "kind": kind, "startDate": start, "local": local() }),
    )
}

fn backlog_add(app: &crate::test_support::TestApp, periods: &[(&str, &str)]) -> Value {
    let periods: Vec<Value> = periods
        .iter()
        .map(|(kind, start)| json!({ "kind": kind, "start_date": start }))
        .collect();
    app.invoke(
        "ai_reflection_backlog_add",
        json!({ "periods": periods, "local": local() }),
    )
    .unwrap()
}

fn backlog(app: &crate::test_support::TestApp) -> Value {
    app.invoke("ai_reflection_backlog_list", json!({})).unwrap()
}

fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect()
}

#[test]
fn dates_say_which_days_have_records_which_periods_are_kept_and_the_earliest_day() {
    let app = app();
    let early = seed_entry(&app, "2026-10-05", "An early note.");
    let entry = seed_entry(&app, "2026-12-09", "Started the project.");
    seed_task(&app, "Pay the bill", Some("2026-12-30"));
    let provider = scripted(vec![day_reply("A day.", &entry)]);
    start(&app, &provider);
    set(&app, false);
    make(&app, "day", "2026-12-09").unwrap();

    let got = dates(&app, "2026-12-08", "2026-12-10");
    assert_eq!(got["earliest"], "2026-10-05");
    // The Task was created on the 16th, outside the range; only the Entry's Page is in it.
    assert_eq!(strings(&got["days"]), ["2026-12-09"]);
    assert_eq!(strings(&got["weeks"]), ["2026-12-07"]);
    assert_eq!(strings(&got["months"]), ["2026-12-01"]);
    assert_eq!(
        got["kept"],
        json!([{ "kind": "day", "start_date": "2026-12-09" }])
    );
    assert_eq!(got["stale"], json!([]));
    assert_ne!(early, entry);
    // The 16th has the Task created that day.
    assert_eq!(
        strings(&dates(&app, "2026-12-16", "2026-12-16")["days"]),
        ["2026-12-16"]
    );
}

#[test]
fn a_kept_reflection_of_any_age_is_stale_once_its_records_changed_and_is_never_made_again_by_itself()
 {
    let app = app();
    let old = seed_entry(&app, "2026-10-05", "Written long ago, changed just now.");
    let calm = seed_entry(&app, "2026-10-06", "Written long ago, left alone.");
    let provider = scripted(Vec::new());
    start(&app, &provider);
    app.with_db(|conn| {
        for (day, id, made_from) in [
            ("2026-10-05", &old, NOON - 10 * HOUR),
            ("2026-10-06", &calm, NOON + HOUR),
        ] {
            let new = mnemora_ai::NewReflection {
                kind: mnemora_ai::ReflectionKind::Day,
                start_date: day.into(),
                end_date: day.into(),
                verdict: "A day.".into(),
                body: "You wrote.".into(),
                next: Vec::new(),
                sources: vec![mnemora_ai::Source {
                    id: id.clone(),
                    module: "journal".into(),
                    title: "A note".into(),
                    date: Some(day.into()),
                }],
                made_at: NOON - 70 * 24 * HOUR,
                provider_name: "Scripted".into(),
                model: MODEL.into(),
                made_from: Some(made_from),
            };
            mnemora_ai::upsert_reflection(conn, &new, new.made_at).unwrap();
        }
    });
    let stale = |day: &str| -> bool {
        app.invoke(
            "ai_reflection_is_stale",
            json!({ "kind": "day", "startDate": day, "local": local() }),
        )
        .unwrap()
    };
    assert!(stale("2026-10-05"), "an Entry changed after it was made");
    assert!(!stale("2026-10-06"));
    assert!(!stale("2026-10-07"), "none kept is not stale");
    let got = dates(&app, "2026-10-01", "2026-10-31");
    assert_eq!(
        got["stale"],
        json!([{ "kind": "day", "start_date": "2026-10-05" }])
    );
    try_now(&app);
    assert!(provider.requests().is_empty(), "old ones are only flagged");
}

#[test]
fn making_a_week_makes_its_missing_days_with_records_first_and_counts_the_steps() {
    let app = app();
    let a = seed_entry(&app, "2026-12-07", "Monday.");
    let b = seed_entry(&app, "2026-12-09", "Wednesday.");
    let c = seed_entry(&app, "2026-12-10", "Thursday.");
    let provider = scripted(vec![
        day_reply("Day one.", &a),
        day_reply("Day two.", &b),
        day_reply("Day three.", &c),
        day_reply("The week.", &a),
    ]);
    start(&app, &provider);
    set(&app, false);
    let events = events(&app);
    let week = make(&app, "week", "2026-12-07").unwrap();

    assert_eq!(week["verdict"], "The week.");
    assert_eq!(provider.requests().len(), 4, "quiet days make no Step");
    let order: Vec<_> = (0..3)
        .map(|at| input_of(&provider, at)["date"].clone())
        .collect();
    assert_eq!(order, ["2026-12-07", "2026-12-09", "2026-12-10"]);
    let week_input = input_of(&provider, 3);
    assert_eq!(week_input["days"].as_array().unwrap().len(), 3);
    assert_eq!(week_input["days"][2]["verdict"], "Day three.");
    for day in ["2026-12-07", "2026-12-09", "2026-12-10"] {
        assert_ne!(get(&app, "day", day), Value::Null, "{day} is kept");
    }
    let steps: Vec<(String, String, u32, u32)> = events
        .try_iter()
        .filter_map(|e| match e.status.state {
            ReflectionState::Making {
                kind,
                start_date,
                step,
                of,
                target,
                ..
            } => {
                assert_eq!(target.start_date, "2026-12-07");
                Some((format!("{kind:?}"), start_date, step, of))
            }
            _ => None,
        })
        .collect();
    for want in [
        ("Day", "2026-12-07", 1, 4),
        ("Day", "2026-12-09", 2, 4),
        ("Day", "2026-12-10", 3, 4),
        ("Week", "2026-12-07", 4, 4),
    ] {
        assert!(
            steps.contains(&(want.0.into(), want.1.into(), want.2, want.3)),
            "{want:?} in {steps:?}"
        );
    }
}

#[test]
fn making_a_month_makes_the_missing_weeks_and_their_days_oldest_first_then_itself() {
    let app = app();
    let a = seed_entry(&app, "2026-11-03", "Tuesday of the first week.");
    let b = seed_entry(&app, "2026-11-10", "Tuesday of the second.");
    let provider = scripted(vec![
        day_reply("First day.", &a),
        day_reply("First week.", &a),
        day_reply("Second day.", &b),
        day_reply("Second week.", &b),
        day_reply("The month.", &a),
    ]);
    start(&app, &provider);
    set(&app, false);
    make(&app, "month", "2026-11-01").unwrap();
    let asked: Vec<String> = (0..5)
        .map(|at| {
            let input = input_of(&provider, at);
            input["date"]
                .as_str()
                .or(input["from"].as_str())
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(
        asked,
        [
            "2026-11-03",
            "2026-11-02",
            "2026-11-10",
            "2026-11-09",
            "2026-11-01"
        ]
    );
    assert_eq!(input_of(&provider, 4)["weeks"].as_array().unwrap().len(), 2);
}

#[test]
fn so_far_reads_the_finished_parts_then_asks_once_and_keeps_nothing() {
    let app = app();
    let monday = seed_entry(&app, "2026-12-14", "Monday.");
    let tuesday = seed_entry(&app, "2026-12-15", "Tuesday.");
    let today = seed_entry(&app, "2026-12-16", "Today so far.");
    let provider = scripted(vec![
        day_reply("Day one.", &monday),
        day_reply("Day two.", &tuesday),
        Reply::text(&[&reply(
            "A week under way.",
            json!([{ "kind": "win", "line": "Keep going", "source_id": null }]),
            &[&today],
        )]),
    ]);
    start(&app, &provider);
    set(&app, false);
    let made: Value = app
        .invoke(
            "ai_reflection_so_far",
            json!({ "kind": "week", "startDate": "2026-12-14", "local": local() }),
        )
        .unwrap();

    assert_eq!(made["verdict"], "A week under way.");
    // A So far has a Next like a finished one's, keyed so that handling it is remembered.
    assert_eq!(made["next"][0]["line"], "Keep going");
    assert_eq!(made["next"][0]["key"], "win:~keep going");
    assert_eq!(made["kind"], "week");
    assert_eq!(provider.requests().len(), 3);
    // The finished Days are real, kept Reflections; the Week and the Day under way are not.
    assert_ne!(get(&app, "day", "2026-12-14"), Value::Null);
    assert_ne!(get(&app, "day", "2026-12-15"), Value::Null);
    assert_eq!(get(&app, "day", "2026-12-16"), Value::Null);
    assert_eq!(get(&app, "week", "2026-12-14"), Value::Null);
    assert!(
        provider.requests()[2]
            .system
            .contains("so far, as of 2026-12-16 12:00"),
        "{}",
        provider.requests()[2].system
    );
    let input = input_of(&provider, 2);
    assert_eq!(input["days"].as_array().unwrap().len(), 2);
    assert_eq!(input["days"][0]["verdict"], "Day one.");
    assert!(input["state_and_journal_for_reference"].is_object());

    // The Day under way, and the refusals: a finished period, one that has not begun.
    let day: Result<Value, Value> = app.invoke(
        "ai_reflection_so_far",
        json!({ "kind": "day", "startDate": "2026-12-15", "local": local() }),
    );
    assert!(
        day.unwrap_err()["message"]
            .as_str()
            .unwrap()
            .contains("over")
    );
    let next: Result<Value, Value> = app.invoke(
        "ai_reflection_so_far",
        json!({ "kind": "week", "startDate": "2026-12-21", "local": local() }),
    );
    assert!(
        next.unwrap_err()["message"]
            .as_str()
            .unwrap()
            .contains("not started")
    );
    assert_eq!(provider.requests().len(), 3, "refusals asked nothing");
}

#[test]
fn the_backlog_is_made_oldest_first_after_what_is_due_and_quiet_periods_are_removed_silently() {
    let app = app();
    let due = seed_entry(&app, "2026-12-15", "Due: in the window.");
    let a = seed_entry(&app, "2026-10-05", "Old, first.");
    let b = seed_entry(&app, "2026-10-06", "Old, second.");
    let provider = scripted(vec![
        day_reply("The due day.", &due),
        day_reply("Old one.", &a),
        day_reply("Old two.", &b),
    ]);
    start(&app, &provider);
    let added = backlog_add(
        &app,
        &[
            ("day", "2026-10-06"),
            ("day", "2026-10-07"),
            ("day", "2026-10-05"),
        ],
    );
    assert_eq!(added["waiting"], 3);
    let events = events(&app);
    try_now(&app);

    assert_eq!(provider.requests().len(), 3);
    assert_eq!(
        input_of(&provider, 0)["date"],
        "2026-12-15",
        "what is due is first"
    );
    assert_eq!(input_of(&provider, 1)["date"], "2026-10-05");
    assert_eq!(input_of(&provider, 2)["date"], "2026-10-06");
    let left = backlog(&app);
    assert_eq!(left["items"], json!([]), "made and quiet ones are gone");
    let progress: Vec<(u32, u32)> = events
        .try_iter()
        .map(|e| (e.status.backlog.made, e.status.backlog.total))
        .collect();
    assert!(
        progress.contains(&(0, 3)) && progress.contains(&(2, 3)),
        "{progress:?}"
    );
    // It is empty, so the next run counts from zero.
    let status: Value = app.invoke("ai_reflections_status", json!({})).unwrap();
    assert_eq!(status["backlog"]["made"], 0);
}

#[test]
fn a_backlog_week_makes_its_days_and_a_day_made_that_way_leaves_the_backlog() {
    let app = app();
    let a = seed_entry(&app, "2026-10-05", "Monday, old.");
    let provider = scripted(vec![day_reply("The day.", &a), day_reply("The week.", &a)]);
    start(&app, &provider);
    backlog_add(&app, &[("week", "2026-10-05"), ("day", "2026-10-05")]);
    try_now(&app);
    assert_eq!(provider.requests().len(), 2, "the Day once, then its Week");
    assert_ne!(get(&app, "week", "2026-10-05"), Value::Null);
    assert_eq!(backlog(&app)["items"], json!([]));
}

#[test]
fn a_provider_failure_stops_the_backlog_with_the_reason_and_resume_goes_on() {
    let app = app();
    let a = seed_entry(&app, "2026-10-05", "One.");
    let b = seed_entry(&app, "2026-10-06", "Two.");
    let c = seed_entry(&app, "2026-10-07", "Three.");
    let provider = scripted(vec![
        day_reply("One.", &a),
        Reply::fail(Failure::ModelUnavailable),
        // After "Try again":
        day_reply("Two.", &b),
        day_reply("Three.", &c),
    ]);
    start(&app, &provider);
    backlog_add(
        &app,
        &[
            ("day", "2026-10-05"),
            ("day", "2026-10-06"),
            ("day", "2026-10-07"),
        ],
    );
    try_now(&app);

    let stopped = backlog(&app);
    assert_ne!(
        get(&app, "day", "2026-10-05"),
        Value::Null,
        "what was made is kept"
    );
    assert!(stopped["stopped"].as_str().is_some(), "{stopped}");
    assert_eq!(stopped["failed"], 1);
    assert_eq!(stopped["waiting"], 1);
    assert_eq!(stopped["items"][0]["state"], "failed");
    assert!(stopped["items"][0]["reason"].as_str().is_some());
    let status: Value = app.invoke("ai_reflections_status", json!({})).unwrap();
    assert_eq!(status["backlog"]["made"], 1);
    assert_eq!(status["backlog"]["total"], 3);
    assert_eq!(status["backlog"]["stopped"], stopped["stopped"]);
    // A stopped Backlog stays stopped.
    try_now(&app);
    assert_eq!(provider.requests().len(), 2);

    app.invoke::<Value>("ai_reflection_backlog_resume", json!({}))
        .unwrap();
    try_now(&app);
    assert_eq!(provider.requests().len(), 4);
    let done = backlog(&app);
    assert_eq!(done["items"], json!([]));
    assert_eq!(done["stopped"], Value::Null);
}

#[test]
fn an_unreachable_provider_leaves_the_backlog_waiting_and_it_goes_on_by_itself() {
    for failure in [Failure::Unreachable, Failure::Interrupted, Failure::Timeout] {
        let app = app();
        let a = seed_entry(&app, "2026-10-05", "One.");
        let b = seed_entry(&app, "2026-10-06", "Two.");
        let provider = scripted(vec![
            Reply::fail(failure),
            // The Provider is back on the next round:
            day_reply("One.", &a),
            day_reply("Two.", &b),
        ]);
        start(&app, &provider);
        backlog_add(&app, &[("day", "2026-10-05"), ("day", "2026-10-06")]);
        try_now(&app);

        let held = backlog(&app);
        assert_eq!(held["stopped"], Value::Null, "{failure:?}: not a stop");
        assert_eq!(held["failed"], 0, "{failure:?}: not a failure");
        assert_eq!(held["waiting"], 2, "{failure:?}: both still wait");
        assert_eq!(held["making"], 0);
        let status: Value = app.invoke("ai_reflections_status", json!({})).unwrap();
        assert_eq!(status["state"], "waiting", "{failure:?}");
        assert_eq!(status["backlog"]["current"], Value::Null);
        assert_eq!(provider.requests().len(), 1, "it did not go on to the next");
        assert_eq!(
            app.state().ai.reflections.retry(),
            mnemora_ai::Retry::BacklogWaiting,
            "{failure:?}: a waiting Backlog is tried again soon"
        );

        try_now(&app);
        assert_eq!(backlog(&app)["items"], json!([]), "{failure:?}");
        assert_ne!(get(&app, "day", "2026-10-06"), Value::Null);
    }
}

#[test]
fn a_backlog_behind_due_work_that_waits_for_the_provider_is_still_tried_again_soon() {
    let app = app();
    let due = seed_entry(&app, "2026-12-15", "Quiet day at home.");
    let old = seed_entry(&app, "2026-10-05", "One.");
    let provider = scripted(vec![
        // Due work goes first and finds the Provider gone; the Backlog step never runs.
        Reply::fail(Failure::Unreachable),
        Reply::text(&[&reply("Quiet.", json!([]), &[&due])]),
        day_reply("One.", &old),
    ]);
    start(&app, &provider);
    backlog_add(&app, &[("day", "2026-10-05")]);
    try_now(&app);

    assert_eq!(provider.requests().len(), 1);
    assert_eq!(backlog(&app)["waiting"], 1);
    assert_eq!(
        app.state().ai.reflections.retry(),
        mnemora_ai::Retry::BacklogWaiting,
        "a Backlog is waiting, whichever step met the missing Provider"
    );

    try_now(&app);
    assert_eq!(backlog(&app)["items"], json!([]));
    assert_eq!(app.state().ai.reflections.retry(), mnemora_ai::Retry::No);
}

#[test]
fn pausing_persists_and_remove_and_clear_take_periods_out() {
    let app = app();
    let a = seed_entry(&app, "2026-10-05", "One.");
    let provider = scripted(vec![day_reply("One.", &a)]);
    start(&app, &provider);
    backlog_add(
        &app,
        &[
            ("day", "2026-10-05"),
            ("day", "2026-10-06"),
            ("day", "2026-10-07"),
        ],
    );
    let paused: Value = app
        .invoke("ai_reflection_backlog_pause", json!({}))
        .unwrap();
    assert_eq!(paused["paused"], true);
    try_now(&app);
    assert!(provider.requests().is_empty(), "paused makes nothing");
    assert_eq!(backlog(&app)["paused"], true);

    let removed: Value = app
        .invoke(
            "ai_reflection_backlog_remove",
            json!({ "kind": "day", "startDate": "2026-10-06" }),
        )
        .unwrap();
    assert_eq!(removed["items"].as_array().unwrap().len(), 2);
    let cleared: Value = app
        .invoke("ai_reflection_backlog_clear", json!({}))
        .unwrap();
    assert_eq!(cleared["items"], json!([]));
    assert_eq!(cleared["paused"], true, "clearing does not unpause");

    // A period that is not one is refused, and one already kept is left out.
    let bad: Result<Value, Value> = app.invoke(
        "ai_reflection_backlog_add",
        json!({ "periods": [{ "kind": "week", "start_date": "2026-10-06" }], "local": local() }),
    );
    assert!(bad.is_err());
}

#[test]
fn the_backlog_lists_oldest_first_days_before_weeks_before_months_and_leaves_out_repeats_and_kept_periods()
 {
    let app = app();
    let a = seed_entry(&app, "2026-11-02", "Monday.");
    let provider = scripted(vec![day_reply("Kept already.", &a)]);
    start(&app, &provider);
    set(&app, false);
    make(&app, "day", "2026-11-02").unwrap();

    let added = backlog_add(
        &app,
        &[
            ("month", "2026-11-01"),
            ("week", "2026-11-23"),
            ("day", "2026-11-30"),
            ("day", "2026-11-09"),
            ("day", "2026-11-09"),
            ("day", "2026-11-02"),
        ],
    );
    assert_eq!(
        added["waiting"], 4,
        "the repeat and the kept Day are left out"
    );
    let order: Vec<String> = added["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            format!(
                "{}:{}",
                i["kind"].as_str().unwrap(),
                i["start_date"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        order,
        [
            "day:2026-11-09",
            "week:2026-11-23",
            "day:2026-11-30",
            "month:2026-11-01"
        ]
    );
}
