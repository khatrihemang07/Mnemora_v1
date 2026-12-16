//! The shape of the life fixture (`fixtures/life.json`, named in `fixtures/life_answer_key.md`):
//! what the understanding suite relies on being true of the data. Each test reads the database the
//! fixture wrote, through the commands, so a change to the fixture that breaks a planted fact (a
//! throwaway Entry kept for an hour, a push lost) fails here and not in a graded answer.

use mnemora_core::changelog;
use mnemora_core::db::Connection;
use mnemora_core::local_time;

use crate::ai_fixture::{self, FixtureKind, Loaded};
use crate::ai_seed::{self, DbState, SeedOptions, SeedOutcome};
use crate::test_support::TestApp;
use mnemora_core::env::Environment;
use mnemora_core::paths::AppPaths;

/// The device's zone, as in `ai_fixture_tests.rs`.
const ZONE: &str = "America/New_York";
/// 2026-10-25 12:00 in New York: after the fixture's last event (07:20 today).
const NOW: i64 = 1_792_944_000_000;
const TODAY: &str = "2026-10-25";
const MINUTE_MS: i64 = 60_000;

fn loaded() -> (TestApp, Loaded) {
    let app = TestApp::new();
    let ids = ai_fixture::load_kind(&app, FixtureKind::Life, NOW, ZONE, None).unwrap();
    (app, ids)
}

/// The day `days` before `TODAY`.
fn days_before_today(days: i64) -> String {
    let midnight = local_time::day_start(TODAY, ZONE).unwrap();
    local_time::day(midnight - days * 86_400_000 + 43_200_000, ZONE).unwrap()
}

/// Every record of a Task or Entry, oldest first, as (op, at, snapshot).
fn records(app: &TestApp, entity: &str, id: &str) -> Vec<changelog::Record> {
    app.with_db(|conn| changelog::read(conn, entity, id).unwrap())
}

/// The Due dates a Task has had, in order, from its change log (None for no date).
fn due_dates(app: &TestApp, id: &str) -> Vec<Option<String>> {
    let mut seen: Vec<Option<String>> = Vec::new();
    for record in records(app, "todo_task", id) {
        let due = record.snapshot["due_date"].as_str().map(str::to_owned);
        if seen.last() != Some(&due) {
            seen.push(due);
        }
    }
    seen
}

/// How many times the Task's Due date moved to a later day (a clear is not a push).
fn pushes(app: &TestApp, id: &str) -> usize {
    due_dates(app, id)
        .windows(2)
        .filter(|pair| matches!(pair, [Some(from), Some(to)] if to > from))
        .count()
}

fn count(conn: &Connection, sql: &str) -> i64 {
    conn.query_row(sql, [], |row| row.get(0)).unwrap()
}

#[test]
fn the_life_fixture_loads_in_full_with_its_lists_tasks_and_entries() {
    let (app, ids) = loaded();
    // 6 Lists, 29 Tasks, 42 Entries (39 kept, 3 throwaway).
    assert_eq!(ids.len(), 6 + 29 + 42, "the fixture did not load in full");
    app.with_db(|conn| {
        assert_eq!(count(conn, "SELECT count(*) FROM todo_tasks"), 29);
        assert_eq!(
            count(
                conn,
                "SELECT count(*) FROM journal_entries WHERE deleted_at IS NULL"
            ),
            39
        );
        assert!(count(conn, "SELECT count(*) FROM todo_comments") >= 8);
    });
}

#[test]
fn the_three_throwaway_entries_are_gone_within_ten_minutes_of_being_written() {
    let (app, ids) = loaded();
    for (key, text) in [("t1", "a"), ("t2", "asdf"), ("t3", "test")] {
        let log = records(&app, "journal_entry", ids.id(key));
        let created = log.iter().find(|r| r.op == "create").unwrap().at;
        let deleted = log.iter().find(|r| r.op == "delete").unwrap().at;
        assert!(
            deleted - created <= 10 * MINUTE_MS,
            "{key} lived {} minutes",
            (deleted - created) / MINUTE_MS
        );
        app.with_db(|conn| {
            let live: i64 = conn
                .query_row(
                    "SELECT count(*) FROM journal_entries WHERE body = ?1 AND deleted_at IS NULL",
                    [text],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(live, 0, "the throwaway {text:?} is still live");
        });
    }
}

#[test]
fn one_task_is_pushed_later_three_times_and_no_other_is_pushed_twice() {
    let (app, ids) = loaded();
    assert_eq!(pushes(&app, ids.id("cover_letter")), 3);
    let tasks = [
        "b1",
        "b2",
        "b3",
        "b4",
        "glasses",
        "parcel",
        "design_exercise",
        "eye_test",
    ];
    for key in tasks {
        assert!(pushes(&app, ids.id(key)) <= 1, "{key} was pushed twice");
    }
    // The last push lands on a day still ahead, so the Task is Slipping by pushes and not Overdue.
    let dates = due_dates(&app, ids.id("cover_letter"));
    assert_eq!(
        dates.last().unwrap().as_deref(),
        Some(days_before_today(-1).as_str())
    );
}

#[test]
fn one_task_has_been_overdue_five_days_and_no_other_open_task_is_overdue_three() {
    let (app, ids) = loaded();
    let parcel = ids.id("parcel").to_owned();
    let limit = days_before_today(3);
    app.with_db(|conn| {
        let (state, due): (String, String) = conn
            .query_row(
                "SELECT state, due_date FROM todo_tasks WHERE id = ?1",
                [&parcel],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!((state.as_str(), due), ("open", days_before_today(5)));
        let overdue: i64 = conn
            .query_row(
                "SELECT count(*) FROM todo_tasks WHERE state = 'open' AND deleted_at IS NULL AND due_date <= ?1",
                [&limit],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(overdue, 1, "only the parcel is Overdue 3+ days");
    });
}

#[test]
fn a_long_waiting_task_is_finally_done() {
    let (app, ids) = loaded();
    app.with_db(|conn| {
        let (state, created, closed): (String, i64, i64) = conn
            .query_row(
                "SELECT state, created_at, closed_at FROM todo_tasks WHERE id = ?1",
                [ids.id("eye_test")],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(state, "done");
        assert!(
            closed - created >= 14 * 86_400_000,
            "waited under two weeks"
        );
    });
}

#[test]
fn five_read_later_tasks_have_their_dates_cleared_in_one_evening() {
    let (app, ids) = loaded();
    let mut times = Vec::new();
    for key in ["r1", "r2", "r3", "r4", "r5"] {
        let id = ids.id(key);
        let dates = due_dates(&app, id);
        assert!(
            dates.first().unwrap().is_some() && dates.last().unwrap().is_none(),
            "{key}"
        );
        let cleared = records(&app, "todo_task", id)
            .iter()
            .rev()
            .find(|r| !r.snapshot["due_date"].is_string())
            .unwrap()
            .at;
        times.push(cleared);
    }
    let (first, last) = (times.iter().min().unwrap(), times.iter().max().unwrap());
    assert!(
        last - first <= 10 * MINUTE_MS,
        "the clears are not one sitting"
    );
    let at = local_time::minute(*first, ZONE).unwrap();
    assert!(at.ends_with("21:40"), "cleared at {at}");
}

#[test]
fn four_tasks_roll_over_one_day_in_one_minute() {
    let (app, ids) = loaded();
    let mut times = Vec::new();
    for key in ["b1", "b2", "b3", "b4"] {
        let dates = due_dates(&app, ids.id(key));
        assert_eq!(
            dates,
            [Some(days_before_today(4)), Some(days_before_today(3))],
            "{key}"
        );
        times.push(
            records(&app, "todo_task", ids.id(key))
                .iter()
                .find(|r| r.snapshot["due_date"].as_str() == Some(days_before_today(3).as_str()))
                .unwrap()
                .at,
        );
    }
    assert!(times.iter().max().unwrap() - times.iter().min().unwrap() <= 5 * MINUTE_MS);
}

#[test]
fn six_intentions_are_written_and_no_task_matches_any() {
    let (app, _ids) = loaded();
    let phrases = [
        "email Priya",
        "finish the case study write up",
        "call the dentist",
        "book the train tickets",
        "ring them tomorrow and either cancel",
        "finish the search page",
    ];
    app.with_db(|conn| {
        for phrase in phrases {
            let n = count(
                conn,
                &format!("SELECT count(*) FROM journal_entries WHERE body LIKE '%{phrase}%'"),
            );
            assert_eq!(n, 1, "{phrase}");
        }
        for word in ["priya", "dentist", "train", "gym", "case study", "search"] {
            let n = count(
                conn,
                &format!("SELECT count(*) FROM todo_tasks WHERE lower(title) LIKE '%{word}%'"),
            );
            assert_eq!(n, 0, "a Task matches the Intention about {word}");
        }
        // The two that were done are said to be done later.
        assert_eq!(
            count(
                conn,
                "SELECT count(*) FROM journal_entries WHERE body LIKE '%Priya said yes%'"
            ),
            1
        );
        assert_eq!(
            count(
                conn,
                "SELECT count(*) FROM journal_entries WHERE body LIKE '%finished the search page%'"
            ),
            1
        );
    });
}

#[test]
fn two_entries_are_written_after_midnight_onto_the_previous_page() {
    let (app, _ids) = loaded();
    app.with_db(|conn| {
        let mut statement = conn
            .prepare("SELECT page_date, written_at FROM journal_entries WHERE deleted_at IS NULL")
            .unwrap();
        let rows: Vec<(String, i64)> = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let late: Vec<_> = rows
            .iter()
            .filter(|(page, at)| local_time::day(*at, ZONE).unwrap() > *page)
            .collect();
        assert_eq!(late.len(), 2);
        for (_, at) in late {
            assert!(
                local_time::minute(*at, ZONE).unwrap().contains(" 0"),
                "not after midnight"
            );
        }
    });
}

#[test]
fn some_tasks_are_created_and_done_within_a_minute() {
    let (app, _ids) = loaded();
    app.with_db(|conn| {
        let n = count(
            conn,
            "SELECT count(*) FROM todo_tasks WHERE state = 'done' AND closed_at - created_at <= 60000",
        );
        assert!(n >= 4, "{n} quick Tasks");
    });
}

#[test]
fn the_life_fixture_seeds_a_sandbox_that_reads_back_as_seeded_and_twice_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::resolve(Environment::Sandbox, dir.path(), None);
    let production = ai_seed::production_roots(dir.path());
    let options = SeedOptions {
        fixture: FixtureKind::Life,
        ..SeedOptions::default()
    };
    let report = ai_seed::seed_at(&paths, &production, NOW, ZONE, options).unwrap();
    let SeedOutcome::Written { items, .. } = report.outcome else {
        panic!("the seed did not write: {report:?}");
    };
    assert_eq!(items, 6 + 29 + 42);
    assert_eq!(ai_seed::inspect(&paths.db_file), Ok(DbState::Seeded));
    let again = ai_seed::seed_at(&paths, &production, NOW, ZONE, options).unwrap();
    assert_eq!(again.outcome, SeedOutcome::AlreadySeeded);
    // The catch-up day is the recent fixture's; asking the life fixture to leave it out is refused.
    let skip = SeedOptions {
        skip_catchup: true,
        ..options
    };
    assert!(ai_seed::seed_at(&paths, &production, NOW, ZONE, skip).is_err());
}

/// The digest of the fixture's three weeks, read through a Run's `digest` Tool.
fn life_digest(app: &TestApp, from: &str, to: &str) -> serde_json::Value {
    use crate::ai_digest_tests::body;
    use crate::ai_tools_tests::tool_results_in;
    use mnemora_harness::scripted::Reply;

    let args = format!(r#"{{"from":"{from}","to":"{to}"}}"#);
    let results = tool_results_in(
        app,
        ZONE,
        vec![Reply::calls(&[("digest", &args)]), Reply::text(&["Done."])],
    );
    body(&results[0])
}

#[test]
fn the_digest_of_the_planted_days_weighs_what_the_answer_key_plants() {
    let (app, ids) = loaded();
    let digest = life_digest(&app, &days_before_today(21), TODAY);
    let todo = &digest["todo"];
    let slipping = todo["slipping"].as_array().unwrap();
    let find = |key: &str| slipping.iter().find(|t| t["id"] == ids.id(key));

    // The cover letter: three pushes, not Overdue (its date is tomorrow).
    let cover = find("cover_letter").unwrap_or_else(|| panic!("{slipping:?}"));
    assert_eq!(cover["pushed_later"], 3);
    assert!(cover.get("overdue_days").is_none());
    // The parcel: never pushed, Overdue five days at the end of the period (today).
    let parcel = find("parcel").unwrap_or_else(|| panic!("{slipping:?}"));
    assert_eq!(parcel["overdue_days"], 5);
    assert!(parcel.get("pushed_later").is_none());
    // Nothing else slips: a single push (glasses) and the rollover (b1..b4) are not enough.
    assert_eq!(slipping.len(), 2, "{slipping:?}");

    // The eye test waited about three weeks and was finally done.
    let eye = todo["finished"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == ids.id("eye_test"))
        .unwrap_or_else(|| panic!("{}", todo["finished"]));
    assert!(eye["days_waited"].as_i64().unwrap() >= 14, "{eye}");
    assert_eq!(eye["status"], "done");
    assert_eq!(eye["comments_in_period"], 1);

    // The five cleared dates and the four-Task rollover are one line each, not moves.
    let lines: Vec<&str> = todo["triage"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["line"].as_str().unwrap())
        .collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("cleared due dates of 5 Tasks: ")),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("rolled 4 Tasks to next day: ")),
        "{lines:?}"
    );

    // Tasks created and done within a minute are marked low.
    let low: Vec<_> = todo["finished"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["low_significance"] == true)
        .collect();
    assert!(low.len() >= 4, "{low:?}");
}

#[test]
fn the_digest_of_the_planted_days_holds_the_live_entries_in_full_and_not_the_throwaways() {
    let (app, ids) = loaded();
    let digest = life_digest(&app, &days_before_today(21), TODAY);
    let entries = digest["journal"]["entries"].as_array().unwrap();
    assert_eq!(
        entries.len(),
        39,
        "every live Entry, none of the three throwaways"
    );
    assert!(digest["notes"].is_null(), "{}", digest["notes"]);
    for key in ["t1", "t2", "t3"] {
        assert!(
            entries.iter().all(|e| e["id"] != ids.id(key)),
            "{key} is listed"
        );
    }
    for throwaway in ["a", "asdf", "test"] {
        assert!(
            entries.iter().all(|e| e["text"] != throwaway),
            "{throwaway:?} is listed"
        );
    }
    // Full text: the Entry that holds the Priya Intention is read whole.
    assert!(
        entries
            .iter()
            .any(|e| e["text"].as_str().unwrap().contains("need to email Priya")),
        "an Intention is missing"
    );
    let dates: Vec<&str> = entries
        .iter()
        .map(|e| e["date"].as_str().unwrap())
        .collect();
    assert!(dates.windows(2).all(|w| w[0] <= w[1]), "not in Page order");
}
