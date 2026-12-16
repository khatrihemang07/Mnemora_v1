//! Command-layer tests for the `digest` Tool: a scripted native-tool Provider is offered it, calls
//! it over what was written and done through the commands, and reads the picture of the period
//! (ADR 0002, ADR 0009). The rules of each section are tested in their crates; here the Tool is
//! offered, reads the Modules that are on, and returns the items an answer may cite. No network.

use mnemora_harness::scripted::Reply;
use serde_json::{Value, json};

use crate::ai_tools_tests::{
    ask_in, install, names, native, payloads, seed_entry, seed_task, sent, tool_results_in,
};
use crate::ai_tracer_tests::until_end;
use crate::test_support::TestApp;

/// The body of a Tool result: the JSON after the observation line.
pub(crate) fn body(result: &str) -> Value {
    let json = result.find('{').map_or("", |at| &result[at..]);
    serde_json::from_str(json).unwrap_or_else(|_| panic!("not a JSON body: {result}"))
}

/// 2026-10-24 12:00 UTC: the day the tests' Entries and Tasks are made on.
const SATURDAY_NOON: i64 = 1_792_843_200_000;

/// Makes the Task as old as the frozen clock says: Tasks are stamped with the system clock.
fn created_on_saturday(app: &TestApp, id: &str) {
    app.with_db(|conn| {
        conn.execute(
            "UPDATE todo_tasks SET created_at = ?2 WHERE id = ?1",
            (id, SATURDAY_NOON),
        )
        .unwrap();
    });
}

fn call(args: &str) -> Vec<Reply> {
    vec![Reply::calls(&[("digest", args)]), Reply::text(&["Done."])]
}

#[test]
fn a_run_is_offered_digest_with_its_description_and_gets_the_period_back() {
    let app = TestApp::new();
    app.clock().freeze(SATURDAY_NOON);
    let written = seed_entry(&app, "2026-10-24", "Walked by the river and felt rested.");
    let open = seed_task(&app, "Book the dentist", Some("2026-10-25"));
    created_on_saturday(&app, &open);
    let results = tool_results_in(
        &app,
        "Europe/London",
        call(r#"{"from":"2026-10-24","to":"2026-10-24"}"#),
    );

    let body = body(&results[0]);
    assert_eq!(body["period"]["from"], "2026-10-24");
    assert_eq!(body["period"]["from_weekday"], "Sat");
    assert_eq!(body["period"]["next_day"], "2026-10-25");
    let entry = &body["journal"]["entries"][0];
    assert_eq!(entry["id"], written.as_str());
    assert_eq!(entry["text"], "Walked by the river and felt rested.");
    assert_eq!(entry["weekday"], "Sat");
    let todo = &body["todo"];
    assert_eq!(todo["due_next"][0]["id"], open.as_str(), "{todo}");
    assert_eq!(todo["created_still_open"][0]["title"], "Book the dentist");
}

#[test]
fn digest_is_offered_beside_activity_and_says_when_to_use_each() {
    let app = TestApp::new();
    let provider = native(vec![Reply::text(&["Nothing yet."])]);
    install(&app, &provider);
    let events = app.ai_events();
    ask_in(&app, "How was my week?", "Europe/London");
    until_end(&events);

    let (tools, _) = sent(&provider, 0);
    let names = names(&tools);
    assert!(names.contains(&"digest".to_owned()), "{names:?}");
    assert!(names.contains(&"activity".to_owned()), "{names:?}");
    let digest = tools.iter().find(|t| t.name == "digest").unwrap();
    assert!(digest.about.contains("Start here"), "{}", digest.about);
    assert!(digest.about.contains("in full"), "{}", digest.about);
    assert!(digest.about.contains("Slipping"), "{}", digest.about);
    assert!(
        digest.about.contains("activity only for exact"),
        "{}",
        digest.about
    );
    let schema: Value = serde_json::from_str(&digest.schema).unwrap();
    assert_eq!(schema["required"], json!(["from", "to"]));
}

#[test]
fn a_digest_cites_back_every_entry_and_task_it_returned() {
    let app = TestApp::new();
    app.clock().freeze(SATURDAY_NOON);
    let entry = seed_entry(&app, "2026-10-24", "A plain day.");
    let task = seed_task(&app, "Water the plants", Some("2026-10-25"));
    created_on_saturday(&app, &task);
    let provider = native(call(r#"{"from":"2026-10-24","to":"2026-10-24"}"#));
    install(&app, &provider);
    let events = app.ai_events();
    let started = ask_in(&app, "What was my day?", "Europe/London");
    until_end(&events);
    let log = payloads(&app, started["conversation_id"].as_str().unwrap());
    let result = log
        .iter()
        .find(|p| p["kind"] == "tool_result")
        .unwrap_or_else(|| panic!("{log:?}"));
    let text = result.to_string();
    assert!(text.contains(&entry) && text.contains(&task), "{text}");
}

#[test]
fn a_reversed_period_is_refused_like_activity_does() {
    let app = TestApp::new();
    let results = tool_results_in(
        &app,
        "Europe/London",
        call(r#"{"from":"2026-10-25","to":"2026-10-24"}"#),
    );
    assert!(
        results[0].contains("The start date is after the end date."),
        "{}",
        results[0]
    );
}

#[test]
fn with_todo_off_the_digest_holds_the_journal_alone_and_with_both_off_it_is_not_offered() {
    let app = TestApp::new();
    seed_entry(&app, "2026-10-24", "Only the Journal.");
    app.set_pref("core.disabled_modules", json!(["todo"]));
    let results = tool_results_in(
        &app,
        "Europe/London",
        call(r#"{"from":"2026-10-24","to":"2026-10-24"}"#),
    );
    let body = body(&results[0]);
    assert!(
        body.get("journal").is_some() && body.get("todo").is_none(),
        "{body}"
    );

    let app = TestApp::new();
    app.set_pref("core.disabled_modules", json!(["journal", "todo"]));
    let provider = native(vec![Reply::text(&["Nothing."])]);
    install(&app, &provider);
    let events = app.ai_events();
    ask_in(&app, "How was today?", "Europe/London");
    until_end(&events);
    let (tools, _) = sent(&provider, 0);
    assert_eq!(names(&tools), ["activity"]);
}
