//! Command-layer tests for the AI's write Tools (ADR 0028): a scripted Provider (and, for the
//! envelope, a fake Wrapper) asks to create, change and delete Entries and Tasks through
//! `ai_run_start`. The Tools run on real Journal and Todo data; the change log, the Run's saved
//! entries and Activity are read back. No network and no Model (ADR 0009).

use mnemora_core::changelog;
use mnemora_harness::scripted::Reply;
use serde_json::{Value, json};

use crate::ai_tools_tests::{
    TODAY, install, local_now, names, native, payloads, seed_entry, seed_task, sent,
};
use crate::ai_tracer_tests::{ended_outcome, until_end};
use crate::ai_wire_tests::{add_wrapper, finish, reply, tools, wrapper_playing};
use crate::test_support::TestApp;
use mnemora_ai::RunOutcome;

const WRITE_TOOLS: [&str; 6] = [
    "todo_create",
    "todo_update",
    "todo_delete",
    "journal_create",
    "journal_update",
    "journal_delete",
];

fn local() -> Value {
    json!({ "today": TODAY, "weekday": "Sunday", "time_zone": "Europe/London", "week_start": "mon" })
}

fn ask(app: &TestApp, provider_id: &str, text: &str) -> Value {
    app.invoke(
        "ai_run_start",
        json!({ "request": {
            "conversation_id": null, "text": text, "provider_id": provider_id,
            "model": "scripted-model", "local": local(),
        } }),
    )
    .unwrap()
}

fn run(app: &TestApp, text: &str) -> Value {
    let provider_id = crate::ai_tools_tests::provider_id(app);
    ask(app, &provider_id, text)
}

/// The change log's records of one entity, oldest first.
fn log(app: &TestApp, entity: &str, id: &str) -> Vec<changelog::Record> {
    app.with_db(|conn| changelog::read(conn, entity, id).unwrap())
}

fn task_state(app: &TestApp, id: &str) -> Value {
    let task = app.with_db(|conn| mnemora_todo::task(conn, id).unwrap());
    serde_json::to_value(task).unwrap()
}

fn entry_text(app: &TestApp, date: &str) -> Vec<String> {
    let pages = app.with_db(|conn| {
        mnemora_journal::list_pages(conn, Some(date), 1, mnemora_journal::PageDirection::From)
            .unwrap()
    });
    pages
        .into_iter()
        .filter(|page| page.date == date)
        .flat_map(|page| page.entries)
        .map(|entry| entry.body)
        .collect()
}

#[test]
fn the_journal_write_tools_create_change_and_delete_marked_as_the_ai() {
    let app = TestApp::new();
    let kept = seed_entry(&app, "2026-10-20", "Packed the boxes.");
    let doomed = seed_entry(&app, "2026-10-21", "Throwaway thought.");
    let provider = native(vec![
        Reply::calls(&[
            ("journal_create", r#"{"text":"Felt calm after the walk."}"#),
            (
                "journal_update",
                &format!(
                    r#"{{"id":"{kept}","append":"Moved on Friday.","page_date":"2026-10-22"}}"#
                ),
            ),
            ("journal_delete", &format!(r#"{{"id":"{doomed}"}}"#)),
        ]),
        Reply::text(&["Wrote it, added a line and deleted the other."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();

    let started = run(
        &app,
        "Write that I felt calm, add a line to the boxes Entry and delete the throwaway.",
    );
    assert_eq!(ended_outcome(&until_end(&events)), RunOutcome::Answered);
    let conversation = started["conversation_id"].as_str().unwrap();

    // Today's Page got the new Entry; the old one has its line, on its new Page; the other is gone.
    assert_eq!(entry_text(&app, TODAY), ["Felt calm after the walk."]);
    assert_eq!(
        entry_text(&app, "2026-10-22"),
        ["Packed the boxes.\n\nMoved on Friday."]
    );
    assert!(entry_text(&app, "2026-10-21").is_empty());

    // Every record the Run wrote is the AI's, with the Run as its origin.
    let origin_prefix = format!("ai:run/{conversation}/");
    let records = log(&app, "journal_entry", &kept);
    let mine: Vec<_> = records.iter().filter(|r| r.source.is_some()).collect();
    assert!(!mine.is_empty());
    for record in &mine {
        let source = record.source.as_deref().unwrap();
        assert!(source.starts_with(&origin_prefix), "{source}");
    }
    assert!(records[0].source.is_none(), "the seed was typed in the app");

    // The Run's answer lists the changes, each with its change-log record.
    let saved = payloads(&app, conversation);
    let answer = saved.last().unwrap();
    let changes = answer["changes"].as_array().unwrap();
    let verbs: Vec<&str> = changes
        .iter()
        .map(|c| c["verb"].as_str().unwrap())
        .collect();
    assert_eq!(verbs, ["created", "appended", "moved", "deleted"]);
    assert!(changes.iter().all(|c| c["record"]["device"].is_string()));
    // An Entry's change names its Page, so a link can open it without a lookup.
    assert!(
        changes
            .iter()
            .all(|c| c["date"].as_str().is_some_and(|d| d.len() == 10)),
        "{changes:?}"
    );
    assert_eq!(changes[3]["title"], "Throwaway thought.");
    // The tool results carry their own, and the items count as Sources of the answer.
    let results: Vec<&Value> = saved
        .iter()
        .filter(|p| p["kind"] == "tool_result")
        .collect();
    assert_eq!(results[0]["changes"].as_array().unwrap().len(), 1);
    assert_eq!(results[1]["changes"].as_array().unwrap().len(), 2);
    assert_eq!(results[0]["items"][0]["module"], "journal");
}

#[test]
fn the_todo_write_tools_create_change_close_and_delete_marked_as_the_ai() {
    let app = TestApp::new();
    let reschedule = seed_task(&app, "Book dentist", Some("2026-10-26"));
    let finish_it = seed_task(&app, "Send invoice", None);
    let steps = seed_task(&app, "Pack", None);
    let doomed = seed_task(&app, "Old chore", None);
    app.invoke::<Value>(
        "todo_task_update",
        json!({ "id": steps, "title": "Pack", "notes": "- [ ] shoes\n- [ ] charger\n", "sessionId": "s" }),
    )
    .unwrap();
    let provider = native(vec![
        Reply::calls(&[
            (
                "todo_create",
                r#"{"title":"Call mum","due_date":"2026-10-27","priority":2,"notes":"about Sunday"}"#,
            ),
            (
                "todo_update",
                &format!(r#"{{"id":"{reschedule}","due_date":"2026-10-30"}}"#),
            ),
            (
                "todo_update",
                &format!(r#"{{"id":"{finish_it}","action":"done"}}"#),
            ),
            (
                "todo_update",
                &format!(r#"{{"id":"{steps}","add_step":"passport","tick_step":"shoes"}}"#),
            ),
            ("todo_delete", &format!(r#"{{"id":"{doomed}"}}"#)),
        ]),
        Reply::text(&["Done: five changes."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();

    let started = run(&app, "Please do these five things to my Tasks.");
    assert_eq!(ended_outcome(&until_end(&events)), RunOutcome::Answered);
    let conversation = started["conversation_id"].as_str().unwrap();

    let moved = task_state(&app, &reschedule);
    assert_eq!(moved["due_date"], "2026-10-30");
    assert_eq!(task_state(&app, &finish_it)["state"], "done");
    let packed = task_state(&app, &steps);
    assert_eq!(
        packed["notes"],
        "- [x] shoes\n- [ ] charger\n- [ ] passport\n"
    );

    let saved = payloads(&app, conversation);
    let answer = saved.last().unwrap();
    let changes = answer["changes"].as_array().unwrap();
    let verbs: Vec<&str> = changes
        .iter()
        .map(|c| c["verb"].as_str().unwrap())
        .collect();
    assert_eq!(
        verbs,
        ["created", "rescheduled", "done", "changed", "deleted"]
    );
    // A notes edit says what changed in a word, not "text".
    assert_eq!(changes[3]["detail"], "Notes");
    let created = changes[0]["id"].as_str().unwrap();
    let made = task_state(&app, created);
    assert_eq!(
        (
            made["title"].as_str(),
            made["due_date"].as_str(),
            made["priority"].as_u64()
        ),
        (Some("Call mum"), Some("2026-10-27"), Some(2))
    );
    assert_eq!(made["notes"], "about Sunday");

    for id in [
        created,
        reschedule.as_str(),
        finish_it.as_str(),
        steps.as_str(),
        doomed.as_str(),
    ] {
        let records = log(&app, "todo_task", id);
        let last = records.last().unwrap();
        let source = last.source.as_deref().unwrap();
        assert!(
            source.starts_with(&format!("ai:run/{conversation}/")),
            "{source}"
        );
    }
    // Seeded Tasks keep their own typed-in create.
    assert!(log(&app, "todo_task", &reschedule)[0].source.is_none());
}

#[test]
fn a_refused_write_is_an_error_result_and_changes_nothing() {
    let app = TestApp::new();
    let id = seed_task(&app, "Book dentist", None);
    let provider = native(vec![
        Reply::calls(&[
            ("todo_update", r#"{"id":"missing-id","title":"x"}"#),
            ("todo_update", &format!(r#"{{"id":"{id}"}}"#)),
            (
                "todo_update",
                &format!(r#"{{"id":"{id}","list":"No such list"}}"#),
            ),
            ("journal_create", r#"{"text":"   "}"#),
        ]),
        Reply::text(&["Could not."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();
    let started = run(&app, "Change things.");
    assert_eq!(ended_outcome(&until_end(&events)), RunOutcome::Answered);

    let saved = payloads(&app, started["conversation_id"].as_str().unwrap());
    let results: Vec<&Value> = saved
        .iter()
        .filter(|p| p["kind"] == "tool_result")
        .collect();
    assert_eq!(results.len(), 4);
    assert!(results.iter().all(|r| r["is_error"] == true));
    assert!(
        saved.last().unwrap()["changes"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(log(&app, "todo_task", &id).len(), 1);
}

#[test]
fn the_twenty_first_change_is_refused_as_a_limit_not_a_crash() {
    let app = TestApp::new();
    // Each batch repeats a call with the same arguments, so vary the titles.
    let batch = |tag: &str| -> Vec<(String, String)> {
        (0..8)
            .map(|i| {
                (
                    "todo_create".to_owned(),
                    format!(r#"{{"title":"{tag} {i}"}}"#),
                )
            })
            .collect()
    };
    let calls = |batch: &[(String, String)]| {
        Reply::calls(
            &batch
                .iter()
                .map(|(n, a)| (n.as_str(), a.as_str()))
                .collect::<Vec<_>>(),
        )
    };
    let (a, b, c) = (batch("a"), batch("b"), batch("c"));
    let provider = native(vec![
        calls(&a),
        calls(&b),
        calls(&c),
        Reply::text(&["Made 20, the rest is left."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();
    let started = run(&app, "Add 24 Tasks.");
    assert_eq!(ended_outcome(&until_end(&events)), RunOutcome::Answered);

    let saved = payloads(&app, started["conversation_id"].as_str().unwrap());
    let results: Vec<&Value> = saved
        .iter()
        .filter(|p| p["kind"] == "tool_result")
        .collect();
    assert_eq!(results.len(), 24);
    let refused: Vec<&&Value> = results.iter().filter(|r| r["is_error"] == true).collect();
    assert_eq!(refused.len(), 4);
    assert!(
        refused[0]["result"]
            .as_str()
            .unwrap()
            .contains("Limit reached")
    );
    assert_eq!(
        saved.last().unwrap()["changes"].as_array().unwrap().len(),
        20
    );
    let titles: Value = app
        .invoke("todo_inbox", json!({ "local": local_now() }))
        .unwrap();
    let count: usize = titles["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["tasks"].as_array().unwrap().len())
        .sum();
    assert_eq!(count, 20);
}

#[test]
fn a_call_that_would_pass_the_limit_is_refused_whole_so_a_run_never_ends_above_twenty() {
    let app = TestApp::new();
    let id = seed_task(&app, "Plan the trip", Some("2026-10-30"));
    let create = |tag: &str, n: usize| -> Vec<(String, String)> {
        (0..n)
            .map(|i| {
                (
                    "todo_create".to_owned(),
                    format!(r#"{{"title":"{tag} {i}"}}"#),
                )
            })
            .collect()
    };
    let calls = |batch: &[(String, String)]| {
        Reply::calls(
            &batch
                .iter()
                .map(|(n, a)| (n.as_str(), a.as_str()))
                .collect::<Vec<_>>(),
        )
    };
    let update = vec![(
        "todo_update".to_owned(),
        format!(
            r#"{{"id":"{id}","title":"Plan the long trip","due_date":"2026-11-02","priority":2}}"#
        ),
    )];
    let provider = native(vec![
        calls(&create("a", 8)),
        calls(&create("b", 8)),
        calls(&create("c", 3)),
        // Nineteen changes made: this one would make several more.
        calls(&update),
        // One change is still allowed.
        calls(&create("d", 1)),
        Reply::text(&["Done as far as I could."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();
    let started = run(&app, "Add tasks and change the trip.");
    assert_eq!(ended_outcome(&until_end(&events)), RunOutcome::Answered);

    let saved = payloads(&app, started["conversation_id"].as_str().unwrap());
    let results: Vec<&Value> = saved
        .iter()
        .filter(|p| p["kind"] == "tool_result")
        .collect();
    assert_eq!(results.len(), 21);
    let update_result = results[19];
    assert_eq!(update_result["is_error"], true);
    assert!(
        update_result["result"]
            .as_str()
            .unwrap()
            .contains("Limit reached")
    );
    // Nothing of the refused call stayed.
    let trip = task_state(&app, &id);
    assert_eq!(trip["title"], "Plan the trip");
    assert_eq!(trip["due_date"], "2026-10-30");
    assert_eq!(
        results[20]["is_error"], false,
        "the one change left is made"
    );
    assert_eq!(
        saved.last().unwrap()["changes"].as_array().unwrap().len(),
        20
    );
}

#[test]
fn write_tools_are_offered_with_their_rules_unless_the_setting_is_off() {
    let app = TestApp::new();
    let provider = native(vec![Reply::text(&["ok"]), Reply::text(&["ok"])]);
    install(&app, &provider);
    let events = app.ai_events();

    run(&app, "Hello");
    until_end(&events);
    let (tools_on, system_on) = sent(&provider, 0);
    let on = names(&tools_on);
    for name in WRITE_TOOLS {
        assert!(on.contains(&name.to_owned()), "{name} in {on:?}");
    }
    assert!(
        system_on.contains("only when the person's question asks for a change"),
        "{system_on}"
    );
    assert!(system_on.contains("never counts as asking"), "{system_on}");

    app.set_pref("ai.allow_changes", json!(false));
    run(&app, "Hello again");
    until_end(&events);
    let (tools_off, system_off) = sent(&provider, 1);
    let off = names(&tools_off);
    assert!(
        WRITE_TOOLS.iter().all(|n| !off.contains(&(*n).to_owned())),
        "{off:?}"
    );
    assert!(off.contains(&"todo_list".to_owned()));
    assert!(
        !system_off.contains("never counts as asking"),
        "{system_off}"
    );
}

#[test]
fn only_the_modules_that_are_on_offer_write_tools() {
    let app = TestApp::new();
    app.set_pref("core.disabled_modules", json!(["todo"]));
    let provider = native(vec![Reply::text(&["ok"])]);
    install(&app, &provider);
    let events = app.ai_events();
    run(&app, "Hello");
    until_end(&events);
    let offered = names(&sent(&provider, 0).0);
    assert!(offered.contains(&"journal_create".to_owned()));
    assert!(
        offered.iter().all(|n| !n.starts_with("todo_")),
        "{offered:?}"
    );
}

#[test]
fn a_wrapper_makes_a_write_call_through_the_envelope() {
    let app = TestApp::new();
    let server = wrapper_playing(vec![
        reply(tools(&[(
            "todo_create",
            r#"{"title":"Renew passport","due_date":"2026-11-02"}"#,
        )])),
        reply(finish("I added the Task.", &[])),
    ]);
    let provider = add_wrapper(&app, &server.address());
    let events = app.ai_events();
    let started = ask(
        &app,
        &provider,
        "Add a Task to renew my passport on 2 November.",
    );
    assert_eq!(ended_outcome(&until_end(&events)), RunOutcome::Answered);

    let saved = payloads(&app, started["conversation_id"].as_str().unwrap());
    let changes = saved.last().unwrap()["changes"].as_array().unwrap().clone();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0]["verb"], "created");
    let id = changes[0]["id"].as_str().unwrap();
    assert_eq!(task_state(&app, id)["due_date"], "2026-11-02");
    let source = log(&app, "todo_task", id)[0].source.clone().unwrap();
    assert!(source.starts_with("ai:run/"), "{source}");
    // The envelope prompt lists the write Tools like any other.
    let seen: Value = serde_json::from_str(&server.requests()[0].body).unwrap();
    let system = seen["messages"][0]["content"].as_str().unwrap();
    assert!(system.contains("- todo_create:"), "{system}");
}

#[test]
fn activity_shows_ai_changes_with_their_origin_and_filters_to_them() {
    let app = TestApp::new();
    seed_task(&app, "Typed by me", None);
    let provider = native(vec![
        Reply::calls(&[("todo_create", r#"{"title":"Made by the AI"}"#)]),
        Reply::text(&["Added."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();
    let started = run(&app, "Add a Task.");
    until_end(&events);
    let conversation = started["conversation_id"].as_str().unwrap();

    let page = |query: Value| -> Vec<Value> {
        let page: Value = app
            .invoke(
                "activity_page",
                json!({ "query": query, "cursor": null, "limit": 200, "zone": "UTC" }),
            )
            .unwrap();
        page["days"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|d| d["rows"].as_array().unwrap().clone())
            .collect()
    };
    let all = page(json!({ "modules": ["todo"] }));
    assert_eq!(all.len(), 2);
    let by_ai = page(json!({ "modules": ["todo"], "by_ai": true }));
    assert_eq!(by_ai.len(), 1);
    assert_eq!(by_ai[0]["title"], "Made by the AI");
    assert_eq!(by_ai[0]["source"], "ai");
    assert!(
        by_ai[0]["origin"]
            .as_str()
            .unwrap()
            .starts_with(&format!("run/{conversation}/"))
    );
    assert!(all.iter().any(|r| r["source"].is_null()));
}

#[test]
fn a_source_with_an_origin_reads_back_and_one_without_still_does() {
    use mnemora_core::changelog::Source;
    assert_eq!(
        Source::split("ai:run/c/q"),
        Some((Source::Ai, Some("run/c/q")))
    );
    assert_eq!(
        Source::split("next:reflection/r"),
        Some((Source::Next, Some("reflection/r")))
    );
    assert_eq!(Source::split("ai"), Some((Source::Ai, None)));
    assert_eq!(Source::split("widget:x"), Some((Source::Widget, None)));
    assert_eq!(Source::split("elsewhere"), None);
    assert_eq!(Source::Ai.stored(Some("run/c/q")), "ai:run/c/q");
    assert_eq!(Source::Widget.stored(Some("x")), "widget");
}

#[test]
fn an_ai_origin_syncs_with_the_change_it_marks() {
    let c = crate::sync_address_tests::group(2);
    let id = c[0].with_db_mut(|conn| {
        let origin = mnemora_ai::Origin::Run {
            conversation: "conv-1".into(),
            run: "q-1".into(),
        }
        .format();
        changelog::marked_by(changelog::Source::Ai, &origin, || {
            mnemora_todo::create_task(conn, "From the AI", None, None, None)
                .unwrap()
                .id
        })
    });
    c.sync_all();
    let theirs = log(&c[1], "todo_task", &id);
    assert_eq!(theirs[0].source.as_deref(), Some("ai:run/conv-1/q-1"));
}

#[test]
fn an_answer_that_blames_a_tool_no_result_blames_is_sent_back_once() {
    let app = TestApp::new();
    let provider = native(vec![
        // The claim a wrapped agent's Model makes when it was told a Tool "does not exist".
        Reply::text(&["The tool that adds Tasks isn't available in this session."]),
        Reply::calls(&[("todo_create", r#"{"title":"Call mum"}"#)]),
        Reply::text(&["Added the Task."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();
    let started = run(&app, "Add a Task to call mum.");
    assert_eq!(ended_outcome(&until_end(&events)), RunOutcome::Answered);

    assert_eq!(provider.requests().len(), 3);
    let corrected = format!("{:?}", provider.requests()[1].messages.last().unwrap());
    assert!(
        corrected.contains("No Tool returned an error"),
        "{corrected}"
    );
    let saved = payloads(&app, started["conversation_id"].as_str().unwrap());
    let answer = saved.last().unwrap();
    assert_eq!(answer["text"], "Added the Task.");
    assert_eq!(answer["changes"].as_array().unwrap().len(), 1);
    // The false claim was never saved as an answer.
    assert!(!saved.iter().any(|p| {
        p["text"]
            .as_str()
            .is_some_and(|t| t.contains("isn't available"))
    }));
}

#[test]
fn the_claim_check_runs_once_and_never_when_a_tool_did_return_an_error() {
    // Twice the same claim: the second is accepted, the Run does not loop on it.
    let app = TestApp::new();
    let provider = native(vec![
        Reply::text(&["The update tool is unavailable."]),
        Reply::text(&["The update tool is unavailable, sorry."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();
    run(&app, "Change my Task.");
    assert_eq!(ended_outcome(&until_end(&events)), RunOutcome::Answered);
    assert_eq!(provider.requests().len(), 2);

    // A Tool result that did carry an error makes the same words true: no correction.
    let app = TestApp::new();
    let provider = native(vec![
        Reply::calls(&[("todo_update", r#"{"id":"missing-id","title":"x"}"#)]),
        Reply::text(&["The update call returned an error, so nothing changed."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();
    run(&app, "Change my Task.");
    assert_eq!(ended_outcome(&until_end(&events)), RunOutcome::Answered);
    assert_eq!(provider.requests().len(), 2);
}

#[test]
fn an_unknown_tool_name_is_answered_with_the_tools_there_are() {
    let app = TestApp::new();
    let provider = native(vec![
        Reply::calls(&[("functions.todo_createx", r#"{"title":"x"}"#)]),
        Reply::text(&["Could not."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();
    let started = run(&app, "Add a Task x.");
    until_end(&events);
    let saved = payloads(&app, started["conversation_id"].as_str().unwrap());
    let result = saved.iter().find(|p| p["kind"] == "tool_result").unwrap();
    let text = result["result"].as_str().unwrap();
    assert!(text.contains("is not a Tool"), "{text}");
    assert!(text.contains("todo_create"), "{text}");
    assert!(!text.to_lowercase().contains("unavailable"), "{text}");
}

#[test]
fn a_wrapper_told_it_blamed_a_tool_wrongly_is_shown_where_a_call_goes() {
    let app = TestApp::new();
    let server = wrapper_playing(vec![
        reply(finish(
            "The tool that adds Tasks isn't available in this session.",
            &[],
        )),
        reply(tools(&[("todo_create", r#"{"title":"Call mum"}"#)])),
        reply(finish("I added the Task.", &[])),
    ]);
    let provider = add_wrapper(&app, &server.address());
    let events = app.ai_events();
    ask(&app, &provider, "Add a Task to call mum.");
    assert_eq!(ended_outcome(&until_end(&events)), RunOutcome::Answered);

    let requests = server.requests();
    assert_eq!(requests.len(), 3);
    let second: Value = serde_json::from_str(&requests[1].body).unwrap();
    let last = second["messages"].as_array().unwrap().last().unwrap();
    let text = last["content"].as_str().unwrap();
    assert!(text.contains("action \"tools\""), "{text}");
}
