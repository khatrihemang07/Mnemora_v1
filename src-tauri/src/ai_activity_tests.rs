//! Command-layer tests for the `activity` Tool: a scripted native-tool Provider asks it about changes
//! made through the commands, with the clock frozen so
//! each change is stamped at the instant the test picks (ADR 0021, ADR 0009). No network.

use std::sync::Arc;

use mnemora_ai::{INTENT_PARAGRAPH, NUDGE, PERIOD_PARAGRAPH};
use mnemora_harness::Message;
use mnemora_harness::scripted::{Reply, ScriptedProvider};
use serde_json::{Value, json};

use crate::ai_tools_tests::{
    ask_in, install, local_now, names, native, payloads, seed_entry, seed_task, sent,
    tool_results_in,
};
use crate::ai_tracer_tests::until_end;
use crate::test_support::TestApp;

/// 2026-10-24 12:00 UTC, which is 13:00 in London: the day before the test's "today".
const YESTERDAY_NOON: i64 = 1_792_843_200_000;

/// The body of a Tool result: the JSON after the observation line, which a refusal may lack. The
/// question that drives the Run is an AI row of its own (`asked`, "no answer yet": the Run is still
/// going), and these tests are about Journal and Todo rows, so AI rows are taken out, with their
/// counts. `ai_rows` reads them.
fn body(result: &str) -> Value {
    let mut value = full_body(result);
    let mut removed = 0_u64;
    if let Some(days) = value["days"].as_array_mut() {
        for day in days.iter_mut() {
            if let Some(rows) = day["rows"].as_array_mut() {
                let before = rows.len();
                rows.retain(|r| r["module"] != "ai");
                removed += (before - rows.len()) as u64;
                if rows.len() < before {
                    // The run's own question is not part of what the test seeded.
                    day["counts"].as_object_mut().map(|c| c.remove("asked"));
                }
            }
        }
        days.retain(|d| d["rows"].as_array().is_none_or(|r| !r.is_empty()));
    }
    if removed > 0 {
        value["counts"].as_object_mut().map(|c| c.remove("ai"));
        for key in ["shown", "total"] {
            if let Some(n) = value[key].as_u64() {
                value[key] = json!(n - removed);
            }
        }
    }
    value
}

/// The body of a Tool result, AI rows included.
fn full_body(result: &str) -> Value {
    let json = result.find('{').map_or("", |at| &result[at..]);
    serde_json::from_str(json).unwrap_or_else(|_| panic!("not a JSON body: {result}"))
}

/// The rows of every day, in the order the Tool gives them.
fn rows(body: &Value) -> Vec<Value> {
    body["days"]
        .as_array()
        .map(|days| {
            days.iter()
                .flat_map(|day| day["rows"].as_array().cloned().unwrap_or_default())
                .collect()
        })
        .unwrap_or_default()
}

/// A row cut to its id, time, line and title.
fn brief(row: &Value) -> Value {
    let line = match row["excerpt"].as_str() {
        Some(excerpt) => format!("{}: {excerpt}", row["line"].as_str().unwrap_or_default()),
        None => row["line"].as_str().unwrap_or_default().to_owned(),
    };
    json!({ "id": row["id"], "at": row["at"], "line": line, "title": row["title"] })
}

/// `rows`, each cut to its id, time, line and title.
fn briefs(body: &Value) -> Vec<Value> {
    rows(body).iter().map(brief).collect()
}

#[test]
fn activity_yesterday_returns_a_done_row_with_its_local_time() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let task = seed_task(&app, "Book the dentist", None);
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": task, "local": local_now() }),
    )
    .unwrap();

    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["Done."]),
        ],
    );

    let body = body(&results[0]);
    assert_eq!(body["days"][0]["date"], "2026-10-24", "{}", results[0]);
    let done = rows(&body)
        .into_iter()
        .find(|row| row["line"] == "Done")
        .unwrap_or_else(|| panic!("no Done row: {}", results[0]));
    assert_eq!(
        brief(&done),
        json!({ "id": task, "at": "13:00", "line": "Done", "title": "Book the dentist" })
    );
}

/// A device in New York is on EDT (UTC-4) on the 24th and 25th: 23:50 on the 24th is 03:50 UTC on
/// the 25th, and 00:10 on the 25th is 04:10 UTC, so only the zone tells the two days apart.
const NEW_YORK_2350_ON_24TH: i64 = 1_792_900_200_000;
const NEW_YORK_0010_ON_25TH: i64 = 1_792_901_400_000;

#[test]
fn a_change_belongs_to_the_local_day_it_was_made_on_not_the_utc_day() {
    let app = TestApp::new();
    app.clock().freeze(NEW_YORK_2350_ON_24TH);
    let late = seed_task(&app, "Late night", None);
    app.clock().freeze(NEW_YORK_0010_ON_25TH);
    let early = seed_task(&app, "Just after midnight", None);

    let results = tool_results_in(
        &app,
        "America/New_York",
        vec![
            Reply::calls(&[
                ("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#),
                ("activity", r#"{"from":"2026-10-25","to":"2026-10-25"}"#),
            ]),
            Reply::text(&["Done."]),
        ],
    );

    let first = body(&results[0]);
    assert_eq!(first["days"][0]["date"], "2026-10-24", "{}", results[0]);
    assert_eq!(
        briefs(&first),
        [json!({ "id": late, "at": "23:50", "line": "Created", "title": "Late night" })],
        "{}",
        results[0]
    );
    let second = body(&results[1]);
    assert_eq!(second["days"][0]["date"], "2026-10-25", "{}", results[1]);
    assert_eq!(
        briefs(&second),
        [json!({ "id": early, "at": "00:10", "line": "Created", "title": "Just after midnight" })],
        "{}",
        results[1]
    );
}

#[test]
fn a_comment_reads_as_commented_with_a_snippet_of_its_text_on_its_tasks_row() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let task = seed_task(&app, "Renew passport", None);
    let long = "Photos first, then the form. ".repeat(6);
    app.invoke::<Value>("todo_comment_add", json!({ "taskId": task, "body": long }))
        .unwrap();

    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["Done."]),
        ],
    );

    let commented: Vec<Value> = rows(&body(&results[0]))
        .into_iter()
        .filter(|row| row["kind"] == "commented")
        .collect();
    assert_eq!(commented.len(), 1, "{}", results[0]);
    assert_eq!(commented[0]["id"], task);
    assert_eq!(commented[0]["at"], "13:00");
    assert_eq!(commented[0]["title"], "Renew passport");
    assert_eq!(commented[0]["line"], "Commented");
    // The excerpt is the start of the Comment, cut to 120 characters.
    let excerpt = commented[0]["excerpt"].as_str().unwrap();
    assert!(
        excerpt.chars().count() <= 120 && excerpt.ends_with('…'),
        "{excerpt}"
    );
    assert!(
        excerpt.starts_with("Photos first, then the form."),
        "{excerpt}"
    );
}

/// 2026-10-20 12:00 UTC: before the range the test asks about.
const BEFORE_THE_RANGE: i64 = 1_792_497_600_000;

#[test]
fn reschedules_priorities_and_moves_read_as_their_history_lines() {
    let app = TestApp::new();
    app.clock().freeze(BEFORE_THE_RANGE);
    let work: Value = app
        .invoke("todo_list_create", json!({ "name": "Work" }))
        .unwrap();
    let task = seed_task(&app, "Pay council tax", Some("2026-10-26"));

    app.clock().freeze(YESTERDAY_NOON);
    app.invoke::<Value>(
        "todo_task_set_when",
        json!({ "id": task, "date": "2026-10-28", "time": null, "local": local_now() }),
    )
    .unwrap();
    app.invoke::<Value>(
        "todo_task_set_priority",
        json!({ "id": task, "priority": 1 }),
    )
    .unwrap();
    app.invoke::<Value>(
        "todo_task_move",
        json!({ "id": task, "listId": work["id"] }),
    )
    .unwrap();

    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["Done."]),
        ],
    );

    let changes: Vec<String> = rows(&body(&results[0]))
        .iter()
        .map(|row| row["line"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        changes,
        [
            "Due date Mon 26 Oct → Wed 28 Oct",
            "Priority P4 → P1",
            "Moved 📥 Inbox → Work",
        ],
        "{}",
        results[0]
    );
}

/// 2026-10-18 12:00 UTC, a Sunday: the day a repeating Task below is due and completed.
const OCTOBER_18_NOON: i64 = 1_792_324_800_000;

/// A Task created and deleted in the range reads as "Created" and "Deleted", each with its title.
#[test]
fn a_created_and_a_deleted_task_read_with_their_titles() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let task = seed_task(&app, "Call the bank", None);
    app.invoke::<Value>("todo_task_delete", json!({ "id": task }))
        .unwrap();

    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["Done."]),
        ],
    );

    let rows = rows(&body(&results[0]));
    let read: Vec<(&str, &str)> = rows
        .iter()
        .map(|row| {
            (
                row["line"].as_str().unwrap(),
                row["title"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [("Created", "Call the bank"), ("Deleted", "Call the bank")],
        "{}",
        results[0]
    );
    assert!(rows.iter().all(|row| row["id"] == task), "{}", results[0]);
}

/// Completing a repeating Task on the 18th reads once, on the Task's own row. The occurrence it
/// leaves behind is born done, so it adds no second row.
#[test]
fn a_repeating_completion_reads_as_an_occurrence_once_on_the_series_row() {
    let app = TestApp::new();
    app.clock().freeze(OCTOBER_18_NOON);
    let local = json!({ "today": "2026-10-18", "now": "12:00", "offset_min": 0 });
    let series = seed_task(&app, "Water the plants", None);
    app.invoke::<Value>(
        "todo_task_set_when",
        json!({ "id": series, "date": "2026-10-18", "time": null, "local": local,
                "repeat": { "freq": "day", "every": 1, "days": null, "mode": "fixed" } }),
    )
    .unwrap();
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": series, "local": local }),
    )
    .unwrap();

    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-18","to":"2026-10-18"}"#)]),
            Reply::text(&["Done."]),
        ],
    );

    let rows = rows(&body(&results[0]));
    let dones: Vec<&Value> = rows
        .iter()
        .filter(|row| row["line"] == "Done (occurrence of 18 Oct)")
        .collect();
    assert_eq!(dones.len(), 1, "{}", results[0]);
    assert_eq!(dones[0]["id"], series);
    assert!(rows.iter().all(|row| row["id"] == series), "{}", results[0]);
}

#[test]
fn counts_cover_each_kind_and_a_kinds_filter_narrows_only_the_rows() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let first = seed_task(&app, "Book the dentist", None);
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": first, "local": local_now() }),
    )
    .unwrap();
    let second = seed_task(&app, "Renew passport", None);
    app.invoke::<Value>(
        "todo_comment_add",
        json!({ "taskId": second, "body": "Photos first." }),
    )
    .unwrap();

    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[
                ("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#),
                (
                    "activity",
                    r#"{"from":"2026-10-24","to":"2026-10-24","kinds":"done, commented"}"#,
                ),
                (
                    "activity",
                    r#"{"from":"2026-10-24","to":"2026-10-24","kinds":"sleeping"}"#,
                ),
            ]),
            Reply::text(&["Done."]),
        ],
    );

    let all = body(&results[0]);
    assert_eq!(all["counts"]["todo"]["created"], 2, "{}", results[0]);
    assert_eq!(all["counts"]["todo"]["done"], 1, "{}", results[0]);
    assert_eq!(all["counts"]["todo"]["commented"], 1, "{}", results[0]);
    assert!(
        all["counts"]["todo"].get("deleted").is_none(),
        "{}",
        results[0]
    );
    assert_eq!(rows(&all).len(), 4, "{}", results[0]);

    let filtered = body(&results[1]);
    let changes: Vec<String> = briefs(&filtered)
        .iter()
        .map(|row| row["line"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        changes,
        ["Done", "Commented: Photos first."],
        "{}",
        results[1]
    );
    assert_eq!(
        filtered["counts"]["todo"]["created"], 2,
        "counts cover the whole range"
    );

    assert!(
        results[2].contains("Unknown kind: sleeping. Use: "),
        "{}",
        results[2]
    );
}

#[test]
fn limit_pages_a_long_range_and_every_row_appears_once_across_the_pages() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let task = seed_task(&app, "Long diary", None);
    for i in 0..100 {
        let body = format!("Note {i}: {}", "word ".repeat(40));
        app.invoke::<Value>("todo_comment_add", json!({ "taskId": task, "body": body }))
            .unwrap();
    }

    let first = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[
                (
                    "activity",
                    r#"{"from":"2026-10-24","to":"2026-10-24","limit":100}"#,
                ),
                (
                    "activity",
                    r#"{"from":"2026-10-24","to":"2026-10-24","limit":2}"#,
                ),
            ]),
            Reply::text(&["Done."]),
        ],
    );

    assert!(!first[0].contains("too large"), "{}", first[0]);
    assert!(first[0].len() <= 48 * 1024, "{}", first[0].len());
    let page = body(&first[0]);
    let shown = rows(&page).len();
    assert_eq!(
        shown, 100,
        "limit holds the rows of one result: {}",
        first[0]
    );
    assert_eq!(page["next_offset"], shown, "{}", first[0]);
    // A day's rows read oldest first: the Task's creation, then its Comments in the order made.
    let page_rows = rows(&page);
    assert_eq!(page_rows[0]["line"], "Created", "{}", first[0]);
    assert!(
        page_rows[1]["excerpt"]
            .as_str()
            .unwrap()
            .starts_with("Note 0:"),
        "{}",
        first[0]
    );
    let two = body(&first[1]);
    assert_eq!(rows(&two).len(), 2, "{}", first[1]);
    assert_eq!(two["next_offset"], 2, "{}", first[1]);

    // Pages of 40 rows fit the cap: 40, 40 and the last 21, one Created row and one per Comment.
    let pages = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[
                (
                    "activity",
                    r#"{"from":"2026-10-24","to":"2026-10-24","limit":40}"#,
                ),
                (
                    "activity",
                    r#"{"from":"2026-10-24","to":"2026-10-24","limit":40,"offset":40}"#,
                ),
                (
                    "activity",
                    r#"{"from":"2026-10-24","to":"2026-10-24","limit":40,"offset":80}"#,
                ),
            ]),
            Reply::text(&["Done."]),
        ],
    );
    let bodies: Vec<Value> = pages.iter().take(3).map(|r| body(r)).collect();
    assert_eq!(
        bodies.iter().map(|b| rows(b).len()).collect::<Vec<_>>(),
        [40, 40, 21]
    );
    assert!(bodies[2]["next_offset"].is_null(), "{}", pages[2]);
    let mut seen: Vec<String> = bodies
        .iter()
        .flat_map(rows)
        .map(|row| {
            row["excerpt"]
                .as_str()
                .unwrap_or(row["line"].as_str().unwrap())
                .to_owned()
        })
        .collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 101, "every row appears once across the pages");
}

#[test]
fn an_empty_range_has_no_days_and_zero_counts_and_is_not_an_error() {
    let app = TestApp::new();
    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-01-01","to":"2026-01-31"}"#)]),
            Reply::text(&["Nothing changed."]),
        ],
    );

    let empty = body(&results[0]);
    assert_eq!(empty["days"], json!([]), "{}", results[0]);
    assert!(empty["next_offset"].is_null(), "{}", results[0]);
    assert_eq!(empty["counts"], json!({}), "{}", results[0]);
    assert!(empty.get("error").is_none(), "{}", results[0]);
}

#[test]
fn journal_activity_reads_written_edited_once_per_session_and_deleted_with_their_text() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let kept = seed_entry(&app, "2026-10-24", "Long walk, finally rested.");
    // Two saves in one editing session are one record, so one "Edited" row. A change within ten
    // minutes of writing is a typo fix, not an edit, so the saves come later.
    app.clock().freeze(YESTERDAY_NOON + 20 * 60 * 1000);
    app.invoke::<Value>(
        "journal_entry_update",
        json!({ "id": kept, "text": "Long walk, finally rested. Then tea.", "sessionId": "edit-1" }),
    )
    .unwrap();
    app.invoke::<Value>(
        "journal_entry_update",
        json!({ "id": kept, "text": "Long walk, finally rested. Then tea and cake.", "sessionId": "edit-1" }),
    )
    .unwrap();
    app.clock().freeze(YESTERDAY_NOON);
    let gone = seed_entry(&app, "2026-10-24", "A thought I dropped.");
    app.invoke::<Value>("journal_entry_delete", json!({ "id": gone }))
        .unwrap();

    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["Done."]),
        ],
    );

    let rows = rows(&body(&results[0]));
    let read: Vec<(&Value, &str, &str, &str)> = rows
        .iter()
        .map(|r| {
            (
                &r["id"],
                r["at"].as_str().unwrap(),
                r["line"].as_str().unwrap(),
                r["title"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            (
                &json!(kept),
                "13:00",
                "Written · Entry on Sat 24 Oct Page · 4 words",
                "Long walk, finally rested. Then tea and cake."
            ),
            (
                &json!(kept),
                "13:20",
                "+4 words",
                "Long walk, finally rested. Then tea and cake."
            ),
            (
                &json!(gone),
                "13:00",
                "Written · Entry on Sat 24 Oct Page · 4 words",
                "A thought I dropped."
            ),
            (&json!(gone), "13:00", "Deleted", "A thought I dropped."),
        ],
        "{}",
        results[0]
    );
    // The two saves of one session are one row, and a deleted Entry's rows stay, marked deleted.
    assert_eq!(rows[2]["status_now"], "deleted");
    assert_eq!(
        rows[1]["excerpt"],
        "Long walk, finally rested. Then tea and cake."
    );
}

#[test]
fn a_reversed_range_and_an_unknown_zone_are_refused_as_clear_results() {
    let app = TestApp::new();
    let reversed = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-25","to":"2026-10-24"}"#)]),
            Reply::text(&["Done."]),
        ],
    );
    for result in &reversed[..1] {
        assert!(
            result.contains("The start date is after the end date."),
            "{result}"
        );
    }

    let unknown = tool_results_in(
        &app,
        "Mars/Olympus",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["Done."]),
        ],
    );
    assert!(
        unknown[0].contains("The days could not be read in the device's time zone."),
        "{}",
        unknown[0]
    );
}

#[test]
fn an_id_the_activity_tool_returned_is_a_source_and_an_id_it_did_not_return_is_corrected() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let task = seed_task(&app, "Book the dentist", None);
    let entry = seed_entry(&app, "2026-10-24", "Long walk, finally rested.");
    let made_up = "01990000-0000-7000-8000-000000000000";
    let cases = [("todo", task.clone()), ("journal", entry.clone())];
    for (module, id) in cases {
        let provider = native(vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["See it [", made_up, "]."]),
            Reply::text(&["See it [", &id, "]."]),
        ]);
        install(&app, &provider);
        let events = app.ai_events();
        let started = ask_in(&app, "What did I do?", "Europe/London");
        until_end(&events);

        let saved = payloads(&app, started["conversation_id"].as_str().unwrap());
        let answer = saved.last().unwrap();
        assert_eq!(answer["text"], format!("See it [{id}]."), "{module}");
        assert_eq!(answer["sources"][0]["id"], id, "{module}");
        assert_eq!(answer["sources"][0]["module"], module, "{module}");
    }
}

#[test]
fn wont_do_reopen_and_skip_read_as_their_history_lines() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let declined = seed_task(&app, "Learn the violin", None);
    app.invoke::<Value>(
        "todo_task_wont_do",
        json!({ "id": declined, "local": local_now() }),
    )
    .unwrap();
    app.invoke::<Value>("todo_task_reopen", json!({ "id": declined }))
        .unwrap();
    let daily = app
        .invoke::<Value>(
            "todo_task_set_when",
            json!({ "id": seed_task(&app, "Stretch", None), "date": "2026-10-26", "time": null,
                    "local": local_now(),
                    "repeat": { "freq": "day", "every": 1, "days": null, "mode": "fixed" } }),
        )
        .unwrap();
    app.invoke::<Value>(
        "todo_task_skip",
        json!({ "id": daily["id"], "local": local_now() }),
    )
    .unwrap();

    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["Done."]),
        ],
    );

    let changes: Vec<String> = rows(&body(&results[0]))
        .iter()
        .map(|row| row["line"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        changes,
        [
            "Created",
            "Won’t do",
            "Reopened",
            "Created",
            "Due date no date → Mon 26 Oct",
            "Repeat set: Every day",
            "Skipped (Mon → Tue)",
        ],
        "{}",
        results[0]
    );
}

// ---------------------------------------------------------------- what is offered

/// The Tools and the system prompt the first Step of a question is sent with.
fn first_step(app: &TestApp) -> (Vec<String>, String) {
    let provider = native(vec![Reply::text(&["Done."])]);
    install(app, &provider);
    let events = app.ai_events();
    ask_in(app, "What changed?", "Europe/London");
    until_end(&events);
    let (tools, system) = sent(&provider, 0);
    (names(&tools), system)
}

#[test]
fn activity_is_offered_and_no_changes_tool_is() {
    let app = TestApp::new();
    let (offered, _) = first_step(&app);
    assert!(offered.contains(&"activity".to_owned()), "{offered:?}");
    assert!(
        offered.iter().all(|n| !n.ends_with("_changes")),
        "{offered:?}"
    );
    // The Module Tools stay as they were.
    for tool in ["journal_read", "todo_read", "todo_list", "journal_search"] {
        assert!(offered.contains(&tool.to_owned()), "{offered:?}");
    }
}

#[test]
fn activity_is_offered_with_every_content_module_off_and_still_shows_their_rows() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let task = seed_task(&app, "Book the dentist", None);
    let entry = seed_entry(&app, "2026-10-24", "Long walk, finally rested.");
    app.set_pref("core.disabled_modules", json!(["journal", "todo"]));

    let (offered, _) = first_step(&app);
    assert_eq!(offered, ["activity"]);

    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["Done."]),
        ],
    );
    let ids: Vec<Value> = rows(&body(&results[0]))
        .iter()
        .map(|r| r["id"].clone())
        .collect();
    assert!(ids.contains(&json!(task)), "{}", results[0]);
    assert!(ids.contains(&json!(entry)), "{}", results[0]);
}

#[test]
fn the_system_prompt_holds_the_period_paragraph_right_after_the_intent_paragraph() {
    let app = TestApp::new();
    let (_, system) = first_step(&app);
    assert!(
        system.contains(&format!("{INTENT_PARAGRAPH}{PERIOD_PARAGRAPH}")),
        "{system}"
    );
    assert!(
        system.contains("call activity for the whole range first"),
        "{system}"
    );
}

#[test]
fn the_system_prompt_carries_the_access_period_range_and_relating_sentences() {
    let app = TestApp::new();
    let (_, system) = first_step(&app);
    for sentence in [
        "Never say you lack access to the data: for any question about what happened, call activity first.",
        "\"this week\" runs from the week start to today",
        "Always state the date range you used",
        "Go through every row; mention created, done, moved, rescheduled and commented items.",
        "put each day's Entries beside that day's Task rows",
    ] {
        assert!(system.contains(sentence), "{sentence}");
    }
}

#[test]
fn the_tool_description_says_status_now_is_the_state_today_not_at_the_event() {
    let app = TestApp::new();
    let provider = native(vec![Reply::text(&["Done."])]);
    install(&app, &provider);
    let events = app.ai_events();
    ask_in(&app, "What changed?", "Europe/London");
    until_end(&events);
    let tools = provider.requests()[0].tools.clone();
    let about = &tools.iter().find(|t| t.name == "activity").unwrap().about;
    assert!(
        about.contains(
            "status_now (the item's state today, not at this event: open, done, wont or deleted)"
        ),
        "{about}"
    );
}

// ---------------------------------------------------------------- the first-Step retry

/// Runs `question` on a native Provider that plays `replies`; returns the Provider and the Run's
/// answer text.
fn run_question(question: &str, replies: Vec<Reply>) -> (Arc<ScriptedProvider>, String, Value) {
    let app = TestApp::new();
    let provider = native(replies);
    install(&app, &provider);
    let events = app.ai_events();
    let started = ask_in(&app, question, "Europe/London");
    until_end(&events);
    let entries = payloads(&app, started["conversation_id"].as_str().unwrap());
    let answer = entries
        .iter()
        .rev()
        .find(|p| p["kind"] == "assistant")
        .map(|p| p["text"].as_str().unwrap_or_default().to_owned())
        .unwrap_or_default();
    let corrections = entries
        .iter()
        .filter(|p| p["kind"] == "correction")
        .map(|p| p["text"].clone())
        .collect();
    (provider, answer, Value::Array(corrections))
}

const CLAIM: &str = "I couldn't access the tools.";

#[test]
fn a_first_step_without_a_tool_call_on_a_period_question_is_retried_once_with_the_nudge() {
    let (provider, answer, corrections) = run_question(
        "What did I do last week?",
        vec![
            Reply::text(&[CLAIM]),
            Reply::calls(&[("activity", r#"{"from":"2026-10-18","to":"2026-10-25"}"#)]),
            Reply::text(&["Here is the week."]),
        ],
    );
    let requests = provider.requests();
    assert_eq!(requests.len(), 3);
    // The false claim is dropped from the branch and the nudge follows the question.
    assert_eq!(
        requests[1].messages.last(),
        Some(&Message::Correction(NUDGE.to_owned()))
    );
    assert!(
        requests[1]
            .messages
            .iter()
            .all(|m| !matches!(m, Message::Assistant { .. }))
    );
    assert_eq!(answer, "Here is the week.");
    assert_eq!(corrections, json!([NUDGE]));
}

#[test]
fn a_no_access_claim_is_retried_even_when_the_question_names_no_period() {
    let (provider, _, corrections) = run_question(
        "Find my passport Task",
        vec![Reply::text(&[CLAIM]), Reply::text(&["It is open."])],
    );
    assert_eq!(provider.requests().len(), 2);
    assert_eq!(corrections, json!([NUDGE]));
}

#[test]
fn a_question_that_names_no_period_and_claims_nothing_is_not_retried() {
    let (provider, answer, corrections) = run_question(
        "Find my passport Task",
        vec![Reply::text(&["It is open."]), Reply::text(&["unused"])],
    );
    assert_eq!(provider.requests().len(), 1);
    assert_eq!(answer, "It is open.");
    assert_eq!(corrections, json!([]));
}

#[test]
fn the_retry_never_happens_twice_in_one_run() {
    let (provider, answer, corrections) = run_question(
        "What did I do yesterday?",
        vec![
            Reply::text(&[CLAIM]),
            Reply::text(&["Still no access."]),
            Reply::text(&["unused"]),
        ],
    );
    assert_eq!(provider.requests().len(), 2);
    assert_eq!(answer, "Still no access.");
    assert_eq!(corrections, json!([NUDGE]));
}

#[test]
fn a_first_step_that_calls_a_tool_is_never_retried() {
    let (provider, _, corrections) = run_question(
        "What did I do yesterday?",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&[CLAIM]),
        ],
    );
    assert_eq!(provider.requests().len(), 2);
    assert_eq!(corrections, json!([]));
}

// ---------------------------------------------------------------- the Tool's output

/// 2026-10-23 12:00 UTC, a day before `YESTERDAY_NOON`.
const THE_DAY_BEFORE_NOON: i64 = YESTERDAY_NOON - 24 * 60 * 60 * 1000;
const RANGE: &str = r#""from":"2026-10-23","to":"2026-10-24""#;

/// One call of the activity Tool on a London device, and its body.
fn activity(app: &TestApp, args: &str) -> Value {
    let results = tool_results_in(
        app,
        "Europe/London",
        vec![Reply::calls(&[("activity", args)]), Reply::text(&["Done."])],
    );
    body(&results[0])
}

#[test]
fn days_read_newest_first_and_rows_oldest_first_across_modules_with_every_field() {
    let app = TestApp::new();
    app.clock().freeze(THE_DAY_BEFORE_NOON);
    let friday_task = seed_task(&app, "Pay council tax", None);
    app.clock().freeze(YESTERDAY_NOON);
    let entry = seed_entry(&app, "2026-10-24", "Long walk, finally rested.");
    app.clock().freeze(YESTERDAY_NOON + 60 * 60 * 1000);
    let task = seed_task(&app, "Book the dentist", Some("2026-10-28"));
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": task, "local": local_now() }),
    )
    .unwrap();

    let result = activity(&app, &format!("{{{RANGE}}}"));
    let days: Vec<&str> = result["days"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["date"].as_str().unwrap())
        .collect();
    assert_eq!(days, ["2026-10-24", "2026-10-23"], "{result}");
    assert_eq!(result["days"][0]["weekday"], "Sat", "{result}");
    assert_eq!(result["days"][1]["weekday"], "Fri", "{result}");
    assert_eq!(
        result["days"][0]["counts"],
        json!({ "written": 1, "created": 1, "done": 1 }),
        "{result}"
    );
    assert_eq!(
        result["days"][1]["counts"],
        json!({ "created": 1 }),
        "{result}"
    );
    let saturday = result["days"][0]["rows"].as_array().unwrap();
    let kinds: Vec<&str> = saturday
        .iter()
        .map(|r| r["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["written", "created", "done"], "{result}");
    assert_eq!(saturday[0]["id"], entry);
    assert_eq!(saturday[0]["module"], "journal");
    assert_eq!(saturday[0]["at"], "13:00");
    assert_eq!(saturday[0]["date"], "2026-10-24");
    assert_eq!(saturday[1]["module"], "todo");
    assert_eq!(saturday[1]["at"], "14:00");
    assert_eq!(
        saturday[1]["date"], "2026-10-28",
        "a Task's date is its Due date"
    );
    assert_eq!(result["days"][1]["rows"][0]["id"], friday_task);
    // The device is named, this one included, and nothing says "via Sync" or a source here.
    let device = saturday[0]["device"].as_str().unwrap();
    assert!(!device.is_empty() && device != "Another device", "{result}");
    assert!(
        saturday.iter().all(|r| r.get("source").is_none()),
        "{result}"
    );
    // Status is how the item stands now: the Task was created open and is done now.
    assert_eq!(saturday[1]["status_now"], "done", "{result}");
    assert!(
        saturday[0].get("status_now").is_none(),
        "an Entry has no status"
    );
    assert_eq!(
        result["counts"],
        json!({
            "journal": { "written": 1 },
            "todo": { "created": 2, "done": 1 },
        }),
        "{result}"
    );
    assert_eq!(result["total"], 4);
    assert!(result["next_offset"].is_null());
}

#[test]
fn modules_kinds_id_and_words_each_narrow_the_rows_and_counts_stay_whole() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let entry = seed_entry(&app, "2026-10-24", "Long walk by the river.");
    let task = seed_task(&app, "Book the dentist", None);
    app.invoke::<Value>(
        "todo_task_complete",
        json!({ "id": task, "local": local_now() }),
    )
    .unwrap();
    seed_task(&app, "Renew passport", None);

    let ids =
        |result: &Value| -> Vec<Value> { rows(result).iter().map(|r| r["id"].clone()).collect() };
    let journal = activity(&app, &format!("{{{RANGE},\"modules\":\"Journal\"}}"));
    assert_eq!(ids(&journal), [json!(entry)], "{journal}");
    let done = activity(&app, &format!("{{{RANGE},\"kinds\":\"done\"}}"));
    assert_eq!(ids(&done), [json!(task)], "{done}");
    assert_eq!(done["counts"]["todo"]["created"], 2, "counts stay whole");
    let story = activity(&app, &format!("{{{RANGE},\"id\":\"{task}\"}}"));
    assert_eq!(rows(&story).len(), 2, "{story}");
    assert!(ids(&story).iter().all(|i| *i == json!(task)));
    let words = activity(&app, &format!("{{{RANGE},\"words\":\"river\"}}"));
    assert_eq!(ids(&words), [json!(entry)], "{words}");
    let title = activity(&app, &format!("{{{RANGE},\"words\":\"passport\"}}"));
    assert_eq!(rows(&title).len(), 1, "{title}");
    let unknown = activity(&app, &format!("{{{RANGE},\"modules\":\"mail\"}}"));
    assert!(
        unknown["error"]
            .as_str()
            .unwrap()
            .starts_with("Unknown Module: mail. Use: "),
        "{unknown}"
    );
}

#[test]
fn a_reorder_is_left_out_unless_its_kind_is_named() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let first = seed_task(&app, "First", None);
    let second = seed_task(&app, "Second", None);
    app.clock().freeze(YESTERDAY_NOON + 60_000);
    app.invoke::<Value>(
        "todo_task_reorder",
        json!({ "id": second, "before": null, "after": first,
                "target": [{ "kind": "plain" }], "local": local_now() }),
    )
    .unwrap();

    let plain = activity(&app, &format!("{{{RANGE}}}"));
    assert!(
        rows(&plain).iter().all(|r| r["kind"] != "reordered"),
        "{plain}"
    );
    assert!(
        plain["counts"]["todo"].get("reordered").is_none(),
        "{plain}"
    );
    let named = activity(&app, &format!("{{{RANGE},\"kinds\":\"reordered\"}}"));
    let reordered = rows(&named);
    assert_eq!(reordered.len(), 1, "{named}");
    assert_eq!(reordered[0]["id"], second, "{named}");
    assert_eq!(named["counts"]["todo"]["reordered"], 1, "{named}");
}

#[test]
fn a_row_from_another_device_names_it_and_a_quick_add_says_where_it_came_from() {
    use crate::test_support::Cluster;

    let c = Cluster::new(2);
    let quick: Value = c[0]
        .invoke(
            "todo_task_create",
            json!({ "title": "Buy milk", "list_id": null, "when": null, "details": null,
                    "source": "quick_add" }),
        )
        .unwrap();
    let typed = seed_task(&c[0], "Call Sam", None);
    c.sync(0, 1);

    let on_a = {
        let results = tool_results_in(
            &c[0],
            "UTC",
            vec![
                Reply::calls(&[("activity", r#"{"from":"2027-01-01","to":"2027-12-31"}"#)]),
                Reply::text(&["Done."]),
            ],
        );
        body(&results[0])
    };
    let on_b = {
        let results = tool_results_in(
            &c[1],
            "UTC",
            vec![
                Reply::calls(&[("activity", r#"{"from":"2027-01-01","to":"2027-12-31"}"#)]),
                Reply::text(&["Done."]),
            ],
        );
        body(&results[0])
    };
    let find = |result: &Value, id: &Value| -> Value {
        rows(result)
            .into_iter()
            .find(|r| r["id"] == *id)
            .unwrap_or_else(|| panic!("no row for {id}: {result}"))
    };
    let quick_id = quick["id"].clone();
    // On the device that made them: this device's name, the quick_add mark, no source for typing.
    assert_eq!(find(&on_a, &quick_id)["source"], "quick_add", "{on_a}");
    assert!(find(&on_a, &json!(typed)).get("source").is_none(), "{on_a}");
    assert_ne!(find(&on_a, &json!(typed))["device"], "Another device");
    // On the other: an unpaired device's name is not known, and a row typed there came via Sync.
    assert_eq!(
        find(&on_b, &json!(typed))["device"],
        "Another device",
        "{on_b}"
    );
    assert_eq!(find(&on_b, &json!(typed))["source"], "sync", "{on_b}");
    assert_eq!(find(&on_b, &quick_id)["source"], "quick_add", "{on_b}");
}

#[test]
fn a_deleted_items_rows_stay_with_its_status_deleted() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let task = seed_task(&app, "Buy candles", None);
    app.invoke::<Value>("todo_task_delete", json!({ "id": task }))
        .unwrap();

    let result = activity(&app, &format!("{{{RANGE}}}"));
    let statuses: Vec<&str> = rows(&result)
        .iter()
        .map(|r| {
            if r["status_now"] == "deleted" {
                "deleted"
            } else {
                "other"
            }
        })
        .collect();
    assert_eq!(statuses, ["deleted", "deleted"], "{result}");
}

// ---------------------------------------------------------------- the read Tools carry Activity

/// The `activity` block of a read result.
fn block(result: &str) -> Value {
    body(result)["activity"].clone()
}

#[test]
fn todo_read_carries_the_latest_30_rows_a_counts_line_and_pages_older_rows() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let task = seed_task(&app, "Long diary", None);
    for i in 0..35 {
        app.invoke::<Value>(
            "todo_comment_add",
            json!({ "taskId": task, "body": format!("Note {i:02}") }),
        )
        .unwrap();
    }

    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[
                ("todo_read", &format!(r#"{{"id":"{task}"}}"#)),
                (
                    "todo_read",
                    &format!(r#"{{"id":"{task}","activity_offset":30}}"#),
                ),
                ("todo_read", &format!(r#"{{"id":"{task}","history":true}}"#)),
            ]),
            Reply::text(&["Done."]),
        ],
    );

    let newest = block(&results[0]);
    assert_eq!(newest["shown"], 30, "{}", results[0]);
    assert_eq!(newest["total"], 36, "{}", results[0]);
    assert_eq!(newest["next_offset"], 30, "{}", results[0]);
    assert_eq!(
        newest["counts"], "Commented 35 times, Created 1 time since 24 Oct",
        "{}",
        results[0]
    );
    let latest = rows(&newest);
    assert_eq!(latest.len(), 30);
    assert_eq!(latest[29]["excerpt"], "Note 34", "{}", results[0]);
    assert_eq!(latest[0]["excerpt"], "Note 05", "{}", results[0]);

    let older = block(&results[1]);
    assert_eq!(older["shown"], 6, "{}", results[1]);
    assert!(older["next_offset"].is_null(), "{}", results[1]);
    assert_eq!(rows(&older)[0]["kind"], "created", "{}", results[1]);

    // The History flag is gone: Activity replaces it.
    assert!(
        results[2].contains("Unknown parameter: history"),
        "{}",
        results[2]
    );
}

#[test]
fn journal_read_carries_its_activity_and_pages_older_rows_with_activity_offset() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let entry = seed_entry(&app, "2026-10-24", "Start.");
    let mut text = "Start.".to_owned();
    for i in 1..=34 {
        // Each save is more than ten minutes after the last, so each reads as an edit.
        app.clock().freeze(YESTERDAY_NOON + i * 11 * 60 * 1000);
        text.push_str(" More.");
        app.invoke::<Value>(
            "journal_entry_update",
            json!({ "id": entry, "text": text, "sessionId": format!("edit-{i}") }),
        )
        .unwrap();
    }

    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[
                ("journal_read", &format!(r#"{{"id":"{entry}"}}"#)),
                (
                    "journal_read",
                    &format!(r#"{{"id":"{entry}","activity_offset":30}}"#),
                ),
            ]),
            Reply::text(&["Done."]),
        ],
    );

    let newest = block(&results[0]);
    assert_eq!(newest["shown"], 30, "{}", results[0]);
    assert_eq!(newest["total"], 35, "{}", results[0]);
    assert_eq!(newest["next_offset"], 30, "{}", results[0]);
    assert_eq!(
        newest["counts"], "Edited 34 times, Written 1 time since 24 Oct",
        "{}",
        results[0]
    );
    let older = block(&results[1]);
    assert_eq!(older["shown"], 5, "{}", results[1]);
    assert!(older["next_offset"].is_null(), "{}", results[1]);
    assert_eq!(rows(&older)[0]["kind"], "written", "{}", results[1]);
}

// ---------------------------------------------------------------- auto-fetch, AI rows, hedging

/// A Task with `comments` Comments of 40 words each, all made at `YESTERDAY_NOON`.
fn diary(app: &TestApp, comments: usize) -> String {
    app.clock().freeze(YESTERDAY_NOON);
    let task = seed_task(app, "Long diary", None);
    for i in 0..comments {
        let body = format!("Note {i}: {}", "word ".repeat(40));
        app.invoke::<Value>("todo_comment_add", json!({ "taskId": task, "body": body }))
            .unwrap();
    }
    task
}

#[test]
fn one_call_returns_every_row_the_app_can_fetch_under_the_cap_in_one_combined_result() {
    let app = TestApp::new();
    diary(&app, 100);
    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["Done."]),
        ],
    );
    let result = body(&results[0]);
    // 101 rows (the Task and its 100 Comments) are over the old 16 KB batch and under 48 KB.
    assert_eq!(rows(&result).len(), 101, "{}", results[0].len());
    assert_eq!(result["shown"], 101);
    assert_eq!(result["total"], 101);
    assert!(result["next_offset"].is_null());
    assert!(!results[0].contains("NOT COMPLETE"));
    assert_eq!(result["days"].as_array().unwrap().len(), 1, "days merged");
    assert!(results[0].len() > 16 * 1024 && results[0].len() <= 48 * 1024);
}

#[test]
fn an_incomplete_result_starts_with_the_not_complete_line_and_the_offset_finishes_it() {
    let app = TestApp::new();
    diary(&app, 300);
    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#)]),
            Reply::text(&["Done."]),
        ],
    );
    let first = &results[0];
    assert!(first.len() <= 48 * 1024, "{}", first.len());
    let first_body = body(first);
    let shown = rows(&first_body).len();
    assert!(shown > 100 && shown <= 300, "{shown}");
    let more = 301 - shown;
    let line = format!("NOT COMPLETE: {more} more, call activity again with offset={shown}");
    assert!(first.starts_with(&line), "{}", &first[..120]);
    assert_eq!(first_body["next_offset"], shown);
    assert_eq!(first_body["total"], 301);
    // The counts cover the whole range, not the rows shown.
    assert_eq!(first_body["counts"]["todo"]["commented"], 300);

    let rest = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[(
                "activity",
                &format!(r#"{{"from":"2026-10-24","to":"2026-10-24","offset":{shown}}}"#),
            )]),
            Reply::text(&["Done."]),
        ],
    );
    assert_eq!(rows(&body(&rest[0])).len(), more, "{}", rest[0].len());
    assert!(!rest[0].contains("NOT COMPLETE"));
}

#[test]
fn results_in_one_run_stay_within_the_prompt_budget() {
    let app = TestApp::new();
    diary(&app, 300);
    let call = ("activity", r#"{"from":"2026-10-24","to":"2026-10-24"}"#);
    let provider = native(vec![
        Reply::calls(&[call]),
        Reply::calls(&[call]),
        Reply::calls(&[call]),
        Reply::text(&["Done."]),
    ]);
    install(&app, &provider);
    let events = app.ai_events();
    let started = ask_in(&app, "What did I close?", "Europe/London");
    until_end(&events);
    let entries = payloads(&app, started["conversation_id"].as_str().unwrap());
    let results: Vec<&str> = entries
        .iter()
        .filter(|p| p["kind"] == "tool_result")
        .map(|p| p["result"].as_str().unwrap())
        .collect();
    assert_eq!(results.len(), 3);
    let total: usize = results.iter().map(|r| r.len()).sum();
    assert!(total <= 80_000, "{total}");
    let answer = entries.iter().rev().find(|p| p["kind"] == "assistant");
    assert_eq!(
        answer.unwrap()["text"],
        "Done.",
        "the Run did not fail as too long"
    );
}

#[test]
fn the_tool_description_names_the_row_cap_the_not_complete_line_and_the_left_out_conversations() {
    let app = TestApp::new();
    let provider = native(vec![Reply::text(&["Done."])]);
    install(&app, &provider);
    let events = app.ai_events();
    ask_in(&app, "What changed?", "Europe/London");
    until_end(&events);
    let tools = provider.requests()[0].tools.clone();
    let about = &tools.iter().find(|t| t.name == "activity").unwrap().about;
    assert!(
        about.contains(
            "A result holds up to 300 rows; if it starts with NOT COMPLETE, call again with the offset given before summarising."
        ),
        "{about}"
    );
    assert!(
        about.contains("Your own Conversations are left out unless modules includes ai."),
        "{about}"
    );
    assert!(!about.contains("If next_offset is not null"), "{about}");
}

#[test]
fn ai_rows_are_left_out_unless_modules_names_ai_or_kinds_names_an_ai_kind() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    seed_task(&app, "Book the dentist", None);
    // An earlier, finished question: the only AI row the Run below may see (never its own).
    tool_results_in(&app, "Europe/London", vec![Reply::text(&["Earlier."])]);
    let day = r#""from":"2026-10-24","to":"2026-10-24""#;
    let calls = |extra: &str| ("activity", format!("{{{day}{extra}}}"));
    let plan = [
        calls(""),
        calls(r#","modules":"todo""#),
        calls(r#","modules":"ai""#),
        calls(r#","modules":"todo,ai""#),
        calls(r#","kinds":"asked""#),
        calls(r#","kinds":"created""#),
    ];
    let borrowed: Vec<(&str, &str)> = plan.iter().map(|(n, a)| (*n, a.as_str())).collect();
    let results = tool_results_in(
        &app,
        "Europe/London",
        vec![Reply::calls(&borrowed), Reply::text(&["Done."])],
    );
    let has_ai = |result: &str| {
        let value = full_body(result);
        let in_rows = rows(&value).iter().any(|r| r["module"] == "ai");
        let in_counts = value["counts"].get("ai").is_some();
        assert_eq!(in_rows, in_counts, "{result}");
        in_rows
    };
    assert!(!has_ai(&results[0]), "default: {}", results[0]);
    assert!(!has_ai(&results[1]), "modules=todo: {}", results[1]);
    assert!(has_ai(&results[2]), "modules=ai: {}", results[2]);
    assert!(has_ai(&results[3]), "modules=todo,ai: {}", results[3]);
    assert!(has_ai(&results[4]), "kinds=asked: {}", results[4]);
    assert!(!has_ai(&results[5]), "kinds=created: {}", results[5]);
    // Its totals leave the Run's own question out too.
    assert_eq!(full_body(&results[0])["total"], 1, "{}", results[0]);
}

#[test]
fn the_run_being_answered_never_sees_its_own_question_even_when_modules_names_ai() {
    let app = TestApp::new();
    app.clock().freeze(YESTERDAY_NOON);
    let day = r#""from":"2026-10-24","to":"2026-10-24","modules":"ai""#;
    // The only question there is: the Run's own. It is left out, rows and counts.
    let alone = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", &format!("{{{day}}}"))]),
            Reply::text(&["Done."]),
        ],
    );
    let value = full_body(&alone[0]);
    assert!(rows(&value).is_empty(), "{}", alone[0]);
    assert_eq!(value["total"], 0, "{}", alone[0]);
    // A second Run sees the first one's question (finished) and not its own.
    let next = tool_results_in(
        &app,
        "Europe/London",
        vec![
            Reply::calls(&[("activity", &format!("{{{day}}}"))]),
            Reply::text(&["Done."]),
        ],
    );
    let seen = rows(&full_body(&next[0]));
    assert_eq!(seen.len(), 1, "{}", next[0]);
    assert_eq!(seen[0]["line"], "Asked \u{b7} Answered", "{}", next[0]);
}

#[test]
fn a_zero_call_answer_that_hedges_about_the_data_is_retried_whatever_the_question() {
    for hedge in [
        "I couldn't verify any passport updates.",
        "I can't verify that.",
        "I don't have anything on it.",
        "There is no information about it.",
        "I was unable to find it.",
        "I'm not able to access it.",
        "I don't see any passport Task.",
    ] {
        let (provider, answer, corrections) = run_question(
            "Find my passport Task",
            vec![Reply::text(&[hedge]), Reply::text(&["It is open."])],
        );
        assert_eq!(provider.requests().len(), 2, "{hedge}");
        assert_eq!(answer, "It is open.", "{hedge}");
        assert_eq!(corrections, json!([NUDGE]), "{hedge}");
    }
}

#[test]
fn a_hedging_answer_is_retried_at_most_once_in_a_run() {
    let (provider, answer, corrections) = run_question(
        "Find my passport Task",
        vec![
            Reply::text(&["I couldn't verify that."]),
            Reply::text(&["Still can't verify."]),
            Reply::text(&["unused"]),
        ],
    );
    assert_eq!(provider.requests().len(), 2);
    assert_eq!(answer, "Still can't verify.");
    assert_eq!(corrections, json!([NUDGE]));
}
