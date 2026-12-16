//! Command-layer tests for follow-up citations: a Run may cite what a Tool returned earlier on its
//! own Conversation branch, shown as a Source, but never what only another branch read. A scripted
//! native-tool Provider plays the Model; the real commands drive every Run.

use mnemora_ai::RunOutcome;
use mnemora_harness::scripted::Reply;
use serde_json::{Value, json};

use crate::ai_tools_tests::{native, seed_entry};
use crate::ai_tracer_tests::{ask, ended_outcome, get, install, local, provider_id, until_end};
use crate::test_support::TestApp;

fn corrections(view: &Value) -> usize {
    view["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["payload"]["kind"] == "correction")
        .count()
}

fn first_question(view: &Value) -> String {
    view["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["payload"]["kind"] == "user")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn a_follow_up_cites_an_item_an_earlier_run_read_and_shows_it_as_a_source() {
    let app = TestApp::new();
    let read = seed_entry(&app, "2026-10-22", "Long walk, finally rested.");
    let listed = seed_entry(&app, "2026-10-23", "Cooked a big pot of soup.");
    let provider = native(vec![
        Reply::calls(&[("journal_list", r#"{"from":"2026-10-20","to":"2026-10-25"}"#)]),
        Reply::text(&["You rested [", &read, "]."]),
        Reply::text(&["Summary: soup on the 23rd [", &listed, "]."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();

    let started = ask(&app, None, "What did I do?").unwrap();
    let conversation = started["conversation_id"].as_str().unwrap().to_owned();
    until_end(&events);
    ask(&app, Some(&conversation), "Summarise it").unwrap();
    assert_eq!(ended_outcome(&until_end(&events)), RunOutcome::Answered);

    let view = get(&app, &conversation);
    assert_eq!(corrections(&view), 0);
    let entries = view["entries"].as_array().unwrap();
    let answer = &entries.last().unwrap()["payload"];
    assert_eq!(answer["sources"][0]["id"], listed);
    assert_eq!(answer["sources"][0]["module"], "journal");
    assert_eq!(answer["sources"][0]["date"], "2026-10-23");
    assert!(!answer["sources"][0]["title"].as_str().unwrap().is_empty());
}

#[test]
fn an_item_only_a_sibling_branch_read_is_still_refused() {
    let app = TestApp::new();
    let other = seed_entry(&app, "2026-10-22", "Only the other branch read this.");
    let provider = native(vec![
        Reply::text(&["First branch answer."]),
        Reply::calls(&[("journal_read", &format!(r#"{{"id":"{other}"}}"#))]),
        Reply::text(&["Sibling answer."]),
        Reply::text(&["Cited [", &other, "]."]),
        Reply::text(&["No citation now."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();

    let started = ask(&app, None, "Tell me").unwrap();
    let conversation = started["conversation_id"].as_str().unwrap().to_owned();
    until_end(&events);
    let original = first_question(&get(&app, &conversation));
    app.invoke::<Value>(
        "ai_run_retry",
        json!({ "request": {
            "conversation_id": conversation, "entry_id": original,
            "provider_id": provider_id(&app), "model": "scripted-model", "local": local(),
        } }),
    )
    .unwrap();
    until_end(&events);
    app.invoke::<Value>(
        "ai_conversation_show_branch",
        json!({ "id": conversation, "entryId": original, "position": 1 }),
    )
    .unwrap();

    ask(&app, Some(&conversation), "Summarise it").unwrap();
    until_end(&events);

    let view = get(&app, &conversation);
    assert_eq!(corrections(&view), 1);
    let entries = view["entries"].as_array().unwrap();
    assert_eq!(
        entries.last().unwrap()["payload"]["text"],
        "No citation now."
    );
}
