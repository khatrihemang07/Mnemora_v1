//! Command-layer tests for kept Reflections and their Next dismissals: one Reflection per period,
//! last made wins, dismissals that outlive a Reflection made again, sync between two devices, and
//! the Activity row. Reflections are put in through the store (the engine that makes them is a
//! later slice); everything else goes through the real commands (ADR 0009).

use mnemora_ai::{NewReflection, NextItem, NextKind, ReflectionKind, Source};
use mnemora_harness::scripted::Reply;
use serde_json::{Value, json};

use crate::ai_activity_tests::{full_body, rows};
use crate::ai_tools_tests::tool_results_in;
use crate::sync_address_tests::group;
use crate::test_support::{Cluster, TestApp};

fn item(kind: NextKind, line: &str, source: Option<&str>) -> NextItem {
    NextItem {
        key: String::new(),
        kind,
        line: line.to_owned(),
        source_id: source.map(str::to_owned),
        source_module: source.map(|_| "todo".to_owned()),
        since: None,
        proposal: None,
        handled: None,
    }
}

fn day(start: &str, made_at: i64, verdict: &str) -> NewReflection {
    NewReflection {
        kind: ReflectionKind::Day,
        start_date: start.to_owned(),
        end_date: start.to_owned(),
        verdict: verdict.to_owned(),
        body: format!("{verdict} Body."),
        next: vec![
            item(NextKind::Intention, "Call the dentist", Some("task-1")),
            item(NextKind::Question, "What would make Friday lighter?", None),
        ],
        sources: vec![Source {
            id: "task-1".into(),
            module: "todo".into(),
            title: "Book the dentist".into(),
            date: Some(start.to_owned()),
        }],
        made_at,
        provider_name: "Local".into(),
        model: "haiku".into(),
        made_from: Some(made_at - 1),
    }
}

fn keep(app: &TestApp, new: &NewReflection) -> bool {
    app.with_db(|db| mnemora_ai::upsert_reflection(db, new, new.made_at).unwrap())
}

fn get(app: &TestApp, kind: &str, start: &str) -> Value {
    app.invoke(
        "ai_reflection_get",
        json!({ "kind": kind, "startDate": start }),
    )
    .unwrap()
}

/// The first days of the kept Reflections of a kind, newest first, read from the table.
pub(crate) fn kept_starts(app: &TestApp, kind: &str) -> Vec<String> {
    app.with_db(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT start_date FROM ai_reflections WHERE kind = ?1 ORDER BY start_date DESC",
            )
            .unwrap();
        stmt.query_map([kind], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    })
}

fn next(app: &TestApp, today: &str) -> Value {
    app.invoke("ai_reflection_next", json!({ "today": today }))
        .unwrap()
}

fn lines(next: &Value) -> Vec<String> {
    next["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["line"].as_str().unwrap().to_owned())
        .collect()
}

fn key_of(reflection: &Value, line: &str) -> String {
    reflection["next"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["line"] == line)
        .unwrap()["key"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn dismiss(app: &TestApp, key: &str, today: &str) {
    app.invoke::<()>("ai_next_dismiss", json!({ "key": key, "today": today }))
        .unwrap();
}

#[test]
fn a_period_has_one_reflection_with_an_id_derived_from_its_kind_and_start() {
    let app = TestApp::new();
    assert!(keep(&app, &day("2026-12-15", 100, "A calm Tuesday.")));
    let got = get(&app, "day", "2026-12-15");
    assert_eq!(got["id"], "reflection:day:2026-12-15");
    assert_eq!(got["verdict"], "A calm Tuesday.");
    assert_eq!(got["sources"][0]["title"], "Book the dentist");
    // Next items are keyed by the store: source id for an item with one, the words for one without.
    assert_eq!(key_of(&got, "Call the dentist"), "intention:task-1");
    assert_eq!(
        key_of(&got, "What would make Friday lighter?"),
        "question:~what would make friday lighter"
    );
    assert_eq!(get(&app, "day", "2026-12-16"), Value::Null);
    assert_eq!(get(&app, "week", "2026-12-15"), Value::Null);

    keep(&app, &day("2026-12-15", 200, "Second thoughts."));
    assert_eq!(kept_starts(&app, "day").len(), 1);
}

#[test]
fn the_reflection_made_last_wins_and_a_tie_goes_the_same_way_on_every_device() {
    let app = TestApp::new();
    keep(&app, &day("2026-12-15", 200, "Newer."));
    assert!(
        !keep(&app, &day("2026-12-15", 100, "Older.")),
        "older is ignored"
    );
    assert_eq!(get(&app, "day", "2026-12-15")["verdict"], "Newer.");

    assert!(keep(&app, &day("2026-12-15", 300, "Newest.")));
    assert_eq!(get(&app, "day", "2026-12-15")["made_at"], 300);

    // Made at the same instant: the greater body wins whichever arrives first.
    let (a, b) = (
        day("2026-12-16", 50, "Alpha."),
        day("2026-12-16", 50, "Zulu."),
    );
    let one = TestApp::new();
    let two = TestApp::new();
    keep(&one, &a);
    keep(&one, &b);
    keep(&two, &b);
    keep(&two, &a);
    assert_eq!(get(&one, "day", "2026-12-16")["verdict"], "Zulu.");
    assert_eq!(get(&two, "day", "2026-12-16")["verdict"], "Zulu.");
}

#[test]
fn reflections_are_kept_by_kind_in_period_order() {
    let app = TestApp::new();
    for (n, date) in ["2026-12-13", "2026-12-15", "2026-12-14", "2026-12-16"]
        .iter()
        .enumerate()
    {
        keep(&app, &day(date, 10 + i64::try_from(n).unwrap(), "Day."));
    }
    let mut week = day("2026-12-07", 5, "Week.");
    week.kind = ReflectionKind::Week;
    week.end_date = "2026-12-13".into();
    keep(&app, &week);

    assert_eq!(
        kept_starts(&app, "day"),
        ["2026-12-16", "2026-12-15", "2026-12-14", "2026-12-13"]
    );
    assert_eq!(kept_starts(&app, "week"), ["2026-12-07"]);
    assert!(kept_starts(&app, "month").is_empty());
}

#[test]
fn latest_next_is_yesterdays_open_items_and_falls_back_to_the_previous_day() {
    let app = TestApp::new();
    assert_eq!(next(&app, "2026-12-16"), Value::Null);
    keep(&app, &day("2026-12-14", 10, "Monday."));
    keep(&app, &day("2026-12-16", 11, "Today is not finished."));

    // Yesterday (the 15th) is not made yet: the 14th is shown, marked as not current.
    let earlier = next(&app, "2026-12-16");
    assert_eq!(earlier["date"], "2026-12-14");
    assert_eq!(earlier["current"], false);

    keep(&app, &day("2026-12-15", 12, "Tuesday."));
    let current = next(&app, "2026-12-16");
    assert_eq!(current["date"], "2026-12-15");
    assert_eq!(current["current"], true);
    assert_eq!(
        lines(&current),
        ["Call the dentist", "What would make Friday lighter?"]
    );

    // Dismissing leaves the item out, and taking it back brings it back.
    let reflection = get(&app, "day", "2026-12-15");
    let key = key_of(&reflection, "Call the dentist");
    dismiss(&app, &key, "2026-12-16");
    assert_eq!(
        lines(&next(&app, "2026-12-16")),
        ["What would make Friday lighter?"]
    );
    app.invoke::<()>("ai_next_undismiss", json!({ "key": key, "undo": true }))
        .unwrap();
    assert_eq!(lines(&next(&app, "2026-12-16")).len(), 2);
    // Taking back what is not dismissed is refused.
    assert!(
        app.invoke::<()>("ai_next_undismiss", json!({ "key": key }))
            .is_err()
    );
}

#[test]
fn a_dismissal_survives_the_reflection_being_made_again() {
    let app = TestApp::new();
    keep(&app, &day("2026-12-15", 10, "First."));
    let key = key_of(&get(&app, "day", "2026-12-15"), "Call the dentist");
    dismiss(&app, &key, "2026-12-16");

    // Made again with the same item worded differently (same source) and a new one.
    let mut again = day("2026-12-15", 20, "Second.");
    again.next = vec![
        item(
            NextKind::Intention,
            "Ring the dentist tomorrow",
            Some("task-1"),
        ),
        item(NextKind::Win, "Three days of walking", None),
    ];
    keep(&app, &again);
    assert_eq!(lines(&next(&app, "2026-12-16")), ["Three days of walking"]);

    // Without a source, the words are the key: case and punctuation do not matter.
    let win = key_of(&get(&app, "day", "2026-12-15"), "Three days of walking");
    dismiss(&app, &win, "2026-12-16");
    let mut third = day("2026-12-15", 30, "Third.");
    third.next = vec![item(NextKind::Win, "three days of walking!", None)];
    keep(&app, &third);
    assert_eq!(lines(&next(&app, "2026-12-16")), Vec::<String>::new());
    assert!(
        app.with_db(|db| mnemora_ai::is_next_dismissed(db, &mnemora_ai::next_key(&third.next[0])))
            .unwrap()
    );
}

#[test]
fn bad_reflections_and_dismissals_are_refused() {
    let app = TestApp::new();
    let mut bad = day("2026-13-40", 1, "Nope.");
    assert!(
        app.with_db(|db| mnemora_ai::upsert_reflection(db, &bad, 1))
            .is_err()
    );
    bad = day("2026-12-15", 1, "  ");
    assert!(
        app.with_db(|db| mnemora_ai::upsert_reflection(db, &bad, 1))
            .is_err()
    );
    assert!(
        app.invoke::<()>(
            "ai_next_dismiss",
            json!({ "key": " ", "today": "2026-12-16" })
        )
        .is_err()
    );
}

fn pair() -> Cluster {
    group(2)
}

#[test]
fn a_reflection_made_on_one_device_reaches_the_other_whole() {
    let c = pair();
    keep(&c[0], &day("2026-12-15", Cluster::START, "Tuesday."));
    c.sync_all();
    assert_eq!(
        get(&c[0], "day", "2026-12-15"),
        get(&c[1], "day", "2026-12-15")
    );
    let got = get(&c[1], "day", "2026-12-15");
    assert_eq!(got["verdict"], "Tuesday.");
    assert_eq!(got["next"].as_array().unwrap().len(), 2);
    assert_eq!(got["sources"][0]["id"], "task-1");
}

#[test]
fn the_day_an_item_was_first_seen_travels_with_the_reflection() {
    let c = pair();
    let mut carried = item(NextKind::Intention, "Call the dentist", Some("task-1"));
    carried.since = Some("2026-12-13".to_owned());
    keep(
        &c[0],
        &day_with("2026-12-15", Cluster::START, vec![carried]),
    );
    c.sync_all();
    assert_eq!(
        get(&c[1], "day", "2026-12-15")["next"][0]["since"],
        "2026-12-13"
    );
}

#[test]
fn the_same_day_made_on_both_devices_ends_equal_with_the_later_one() {
    let c = pair();
    keep(&c[0], &day("2026-12-15", Cluster::START, "From the Mac."));
    c[1].clock().advance(5_000);
    keep(
        &c[1],
        &day("2026-12-15", Cluster::START + 5_000, "From the phone."),
    );
    c.sync_all();
    let (mac, phone) = (
        get(&c[0], "day", "2026-12-15"),
        get(&c[1], "day", "2026-12-15"),
    );
    assert_eq!(mac, phone);
    assert_eq!(mac["verdict"], "From the phone.");
    assert_eq!(mac["body"], "From the phone. Body.");
    assert_eq!(kept_starts(&c[0], "day").len(), 1);

    // Made again on the Mac afterwards: it wins on both.
    c[0].clock().advance(10_000);
    keep(
        &c[0],
        &day("2026-12-15", Cluster::START + 10_000, "Mac again."),
    );
    c.sync_all();
    assert_eq!(get(&c[1], "day", "2026-12-15")["verdict"], "Mac again.");
}

#[test]
fn dismissals_from_both_devices_are_kept_and_survive_a_reflection_made_again() {
    let c = pair();
    keep(&c[0], &day("2026-12-15", Cluster::START, "Tuesday."));
    c.sync_all();
    let reflection = get(&c[1], "day", "2026-12-15");
    let dentist = key_of(&reflection, "Call the dentist");
    let question = key_of(&reflection, "What would make Friday lighter?");

    dismiss(&c[0], &dentist, "2026-12-16");
    dismiss(&c[1], &question, "2026-12-16");
    c.sync_all();
    for d in 0..2 {
        assert_eq!(lines(&next(&c[d], "2026-12-16")), Vec::<String>::new());
    }

    // The phone makes the day again; the Mac sees the new Next, minus what either dismissed.
    c[1].clock().advance(5_000);
    let mut again = day("2026-12-15", Cluster::START + 5_000, "Again.");
    again
        .next
        .push(item(NextKind::Due, "Rent is due Friday", Some("task-9")));
    keep(&c[1], &again);
    c.sync_all();
    for d in 0..2 {
        assert_eq!(lines(&next(&c[d], "2026-12-16")), ["Rent is due Friday"]);
    }

    // A dismissal taken back on one device shows the item again on both.
    c[0].clock().advance(10_000);
    c[0].invoke::<()>("ai_next_undismiss", json!({ "key": dentist }))
        .unwrap();
    c.sync_all();
    for d in 0..2 {
        assert_eq!(
            lines(&next(&c[d], "2026-12-16")),
            ["Call the dentist", "Rent is due Friday"]
        );
    }
}

#[test]
fn the_same_item_dismissed_on_both_devices_is_one_dismissal() {
    let c = pair();
    keep(&c[0], &day("2026-12-15", Cluster::START, "Tuesday."));
    c.sync_all();
    let key = key_of(&get(&c[0], "day", "2026-12-15"), "Call the dentist");
    dismiss(&c[0], &key, "2026-12-16");
    dismiss(&c[1], &key, "2026-12-16");
    c.sync_all();
    for d in 0..2 {
        let count: i64 = c[d].with_db(|db| {
            db.query_row("SELECT COUNT(*) FROM ai_next_dismissals", [], |r| r.get(0))
                .unwrap()
        });
        assert_eq!(count, 1);
    }
}

#[test]
fn reflections_and_dismissals_made_before_the_log_reach_the_other_device() {
    let c = pair();
    keep(&c[0], &day("2026-12-15", Cluster::START, "Tuesday."));
    let key = key_of(&get(&c[0], "day", "2026-12-15"), "Call the dentist");
    dismiss(&c[0], &key, "2026-12-16");
    // Forget the log: the rows predate it, as on a device that updated.
    c[0].with_db(|db| {
        db.execute(
            "DELETE FROM change_log WHERE entity IN ('ai_reflection', 'ai_next_dismissal')",
            [],
        )
        .unwrap();
    });
    c.sync_all();
    assert_eq!(get(&c[1], "day", "2026-12-15")["verdict"], "Tuesday.");
    assert_eq!(
        lines(&next(&c[1], "2026-12-16")),
        ["What would make Friday lighter?"]
    );
}

/// 2026-10-24 12:00 UTC.
const NOON: i64 = 1_792_843_200_000;

#[test]
fn a_made_reflection_is_an_ai_activity_row_that_the_activity_tool_leaves_out_by_default() {
    let app = TestApp::new();
    app.clock().freeze(NOON);
    keep(&app, &day("2026-12-15", NOON, "Tuesday."));
    app.clock().advance(60_000);
    keep(&app, &day("2026-12-15", NOON + 60_000, "Tuesday, again."));
    // Making the same thing at the same instant changes nothing: no row.
    keep(&app, &day("2026-12-15", NOON + 60_000, "Tuesday, again."));

    let page: Value = app
        .invoke(
            "activity_page",
            json!({ "query": { "modules": ["ai"], "kinds": null, "devices": [], "item": null,
                               "words": null, "from": null, "to": null },
                    "cursor": null, "limit": 50, "zone": "UTC" }),
        )
        .unwrap();
    let all = rows(&page);
    let reflection_rows: Vec<(String, String)> = all
        .iter()
        .filter(|r| r["item"]["entity"] == "reflection")
        .map(|r| {
            (
                r["kind"].as_str().unwrap().to_owned(),
                r["line"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        reflection_rows,
        [
            (
                "reflection_updated".to_owned(),
                "Reflection updated \u{b7} Day Tue 15 Dec".to_owned()
            ),
            (
                "reflection_made".to_owned(),
                "Reflection made \u{b7} Day Tue 15 Dec".to_owned()
            ),
        ]
    );
    assert!(all.iter().all(|r| r["item"]["module"] == "ai"));

    // The AI's own `activity` Tool does not show it unless it asks for the ai Module.
    let day_range = r#""from":"2026-10-24","to":"2026-10-24""#;
    let results = tool_results_in(
        &app,
        "UTC",
        vec![
            Reply::calls(&[
                ("activity", &format!("{{{day_range}}}")),
                ("activity", &format!("{{{day_range},\"modules\":\"ai\"}}")),
            ]),
            Reply::text(&["Done."]),
        ],
    );
    let default = rows(&full_body(&results[0]));
    assert!(
        default.iter().all(|r| r["module"] != "ai"),
        "default: {}",
        results[0]
    );
    let asked = rows(&full_body(&results[1]));
    assert!(
        asked.iter().any(|r| r["kind"] == "reflection_made"),
        "asked: {}",
        results[1]
    );
}

#[test]
fn a_record_from_an_older_build_without_the_newer_optional_fields_still_reads() {
    // A Next item without a key or a source, as the first builds sent it.
    let item: NextItem =
        serde_json::from_value(json!({ "kind": "win", "line": "Three good days" })).unwrap();
    assert_eq!((item.key.as_str(), item.source_id), ("", None));

    // A synced record with no `made_from` is kept, with none.
    let app = TestApp::new();
    app.with_db(|db| {
        let mut old = day("2026-12-15", 10, "Old.");
        old.made_from = None;
        mnemora_ai::upsert_reflection(db, &old, 10).unwrap();
    });
    assert_eq!(get(&app, "day", "2026-12-15")["made_from"], Value::Null);
}

fn day_with(start: &str, made_at: i64, items: Vec<NextItem>) -> NewReflection {
    NewReflection {
        next: items,
        ..day(start, made_at, "A day.")
    }
}

fn kinds_of(next: &Value) -> Vec<String> {
    next["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["kind"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_dismissed_intention_stays_hidden_but_a_dismissed_slipping_task_may_show_again_the_next_day() {
    let app = TestApp::new();
    let items = || {
        vec![
            item(NextKind::Intention, "Call the dentist", Some("entry-1")),
            item(
                NextKind::Slipping,
                "Cover letter keeps slipping",
                Some("task-1"),
            ),
            item(NextKind::Due, "Parcel is due", Some("task-2")),
            item(NextKind::Win, "Walking every day", None),
        ]
    };
    keep(&app, &day_with("2026-12-15", 100, items()));
    keep(&app, &day_with("2026-12-16", 200, items()));
    let first = next(&app, "2026-12-16");
    assert_eq!(kinds_of(&first), ["intention", "slipping", "due", "win"]);

    // On the 16th the person dismisses all four from the Next of the 15th.
    let reflection = get(&app, "day", "2026-12-15");
    for line in [
        "Call the dentist",
        "Cover letter keeps slipping",
        "Parcel is due",
        "Walking every day",
    ] {
        dismiss(&app, &key_of(&reflection, line), "2026-12-16");
    }
    assert!(
        lines(&next(&app, "2026-12-16")).is_empty(),
        "all handled for now"
    );

    // The 17th shows the Next of the 16th: what was handled stays handled, but the Task that is
    // still slipping or due is put forward again.
    let tomorrow = next(&app, "2026-12-17");
    assert_eq!(kinds_of(&tomorrow), ["slipping", "due"]);
    // Dismissed again on the 17th, they are gone from that Next too, and from the 15th for good.
    let reflection = get(&app, "day", "2026-12-16");
    dismiss(
        &app,
        &key_of(&reflection, "Cover letter keeps slipping"),
        "2026-12-17",
    );
    assert_eq!(kinds_of(&next(&app, "2026-12-17")), ["due"]);
    assert!(lines(&next(&app, "2026-12-16")).is_empty());
}

/// The shared rules of Next keys and dismissals (`reflection-next.json`), which the browser mock
/// runs too.
fn next_cases() -> Value {
    serde_json::from_str(include_str!(
        "../../src/lib/ipc/fixtures/reflection-next.json"
    ))
    .unwrap()
}

fn items_of(list: &Value) -> Vec<NextItem> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|i| {
            let kind = serde_json::from_value(i["kind"].clone()).unwrap();
            item(kind, i["line"].as_str().unwrap(), i["source_id"].as_str())
        })
        .collect()
}

#[test]
fn next_keys_follow_the_shared_cases() {
    let app = TestApp::new();
    for (n, case) in next_cases()["keys"].as_array().unwrap().iter().enumerate() {
        let items = items_of(&json!([case]));
        keep(
            &app,
            &day_with("2026-12-15", 100 + i64::try_from(n).unwrap(), items),
        );
        let kept = get(&app, "day", "2026-12-15");
        assert_eq!(kept["next"][0]["key"], case["key"], "{}", case["name"]);
    }
}

#[test]
fn dismissals_hide_by_the_shared_scenarios() {
    for scenario in next_cases()["scenarios"].as_array().unwrap() {
        let app = TestApp::new();
        let name = &scenario["name"];
        for (n, day) in scenario["days"].as_array().unwrap().iter().enumerate() {
            let items = items_of(&day["next"]);
            keep(
                &app,
                &day_with(
                    day["start"].as_str().unwrap(),
                    100 + i64::try_from(n).unwrap(),
                    items,
                ),
            );
        }
        for dismissal in scenario["dismiss"].as_array().unwrap() {
            let from = get(&app, "day", dismissal["from"].as_str().unwrap());
            let key = key_of(&from, dismissal["line"].as_str().unwrap());
            dismiss(&app, &key, dismissal["on"].as_str().unwrap());
        }
        for ask in scenario["next"].as_array().unwrap() {
            let want: Vec<String> = serde_json::from_value(ask["lines"].clone()).unwrap();
            let got = lines(&next(&app, ask["today"].as_str().unwrap()));
            assert_eq!(got, want, "{name} on {}", ask["today"]);
        }
        for shown in scenario["reflection"].as_array().into_iter().flatten() {
            let want: Vec<String> = serde_json::from_value(shown["lines"].clone()).unwrap();
            let reflection = get(&app, "day", shown["from"].as_str().unwrap());
            let got: Vec<String> = reflection["next"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["line"].as_str().unwrap().to_owned())
                .collect();
            assert_eq!(got, want, "{name}: Reflection of {}", shown["from"]);
        }
    }
}
