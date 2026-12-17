//! The Backlog: older periods the person asked to have Reflections made for, kept on this device
//! only (the `ai_reflection_backlog` migration). The loop makes them after what is due, oldest
//! first. A period that is made is removed; nothing here asks a Provider.

use mnemora_core::error::AppResult;
use rusqlite::{Connection, OptionalExtension};

use crate::error::AiError;
use crate::reflections_period::{Period, WeekStart};
use crate::reflections_store as store;
use crate::types::{Backlog, BacklogItem, BacklogState, PeriodRef, ReflectionKind};

/// Orders periods that end on the same day: Days, then Weeks, then Months.
const ORDER: &str =
    "end_date, CASE kind WHEN 'day' THEN 0 WHEN 'week' THEN 1 ELSE 2 END, start_date";

/// Adds the periods to the Backlog. One that is not a Day, Week or Month (a Week must start on the week-start
/// day, a Month on the 1st), is refused; one already in the Backlog or already kept is left out. Returns
/// how many were added.
pub fn add(
    conn: &Connection,
    periods: &[PeriodRef],
    week_start: WeekStart,
    now: i64,
) -> AppResult<usize> {
    let mut added = 0;
    for wanted in periods {
        let period = Period::starting(wanted.kind, &wanted.start_date, week_start).ok_or(
            AiError::Validation("That is not where a Day, Week or Month starts."),
        )?;
        if store::get(conn, period.kind, &period.start)?.is_some() {
            continue;
        }
        added += conn.execute(
            "INSERT OR IGNORE INTO ai_reflection_backlog(kind, start_date, end_date, state, reason, added_at)
             VALUES(?1, ?2, ?3, 'waiting', NULL, ?4)",
            rusqlite::params![period.kind.as_str(), period.start, period.end, now],
        )?;
    }
    Ok(added)
}

/// Takes one period out (made, quiet, or no longer wanted).
pub fn remove(conn: &Connection, kind: ReflectionKind, start_date: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM ai_reflection_backlog WHERE kind = ?1 AND start_date = ?2",
        rusqlite::params![kind.as_str(), start_date],
    )?;
    Ok(())
}

/// Empties the Backlog and clears what stopped it (paused stays as the person left it).
pub fn clear(conn: &Connection) -> AppResult<()> {
    conn.execute("DELETE FROM ai_reflection_backlog", [])?;
    conn.execute("UPDATE ai_reflection_backlog_state SET stopped = NULL", [])?;
    Ok(())
}

/// Pauses the Backlog until it is resumed; survives a restart.
pub fn pause(conn: &Connection) -> AppResult<()> {
    conn.execute("UPDATE ai_reflection_backlog_state SET paused = 1", [])?;
    Ok(())
}

/// Lets the Backlog go on: no longer paused or stopped, and what failed is tried again.
pub fn resume(conn: &Connection) -> AppResult<()> {
    conn.execute(
        "UPDATE ai_reflection_backlog_state SET paused = 0, stopped = NULL",
        [],
    )?;
    conn.execute(
        "UPDATE ai_reflection_backlog SET state = 'waiting', reason = NULL WHERE state != 'waiting'",
        [],
    )?;
    Ok(())
}

/// Stops the Backlog by itself, with the reason; `resume` goes on.
pub fn stop(conn: &Connection, reason: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE ai_reflection_backlog_state SET stopped = ?1",
        [reason],
    )?;
    Ok(())
}

/// Puts back to waiting what a closed app left being made.
pub fn recover(conn: &Connection) -> AppResult<()> {
    conn.execute(
        "UPDATE ai_reflection_backlog SET state = 'waiting' WHERE state = 'making'",
        [],
    )?;
    Ok(())
}

/// Sets where a Backlog period stands, and why when it failed.
pub fn mark(
    conn: &Connection,
    kind: ReflectionKind,
    start_date: &str,
    state: BacklogState,
    reason: Option<&str>,
) -> AppResult<()> {
    conn.execute(
        "UPDATE ai_reflection_backlog SET state = ?3, reason = ?4 WHERE kind = ?1 AND start_date = ?2",
        rusqlite::params![kind.as_str(), start_date, state.as_str(), reason],
    )?;
    Ok(())
}

/// The oldest waiting period for which `skip` is false, or none.
pub fn next_waiting(
    conn: &Connection,
    skip: &dyn Fn(&Period) -> bool,
) -> AppResult<Option<Period>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT kind, start_date, end_date FROM ai_reflection_backlog WHERE state = 'waiting' ORDER BY {ORDER}"
    ))?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    for row in rows {
        let (kind, start, end) = row?;
        let Some(kind) = ReflectionKind::parse(&kind) else {
            continue;
        };
        let period = Period { kind, start, end };
        if !skip(&period) {
            return Ok(Some(period));
        }
    }
    Ok(None)
}

/// Whether the Backlog may run: not paused and not stopped.
pub fn may_run(conn: &Connection) -> AppResult<bool> {
    let (paused, stopped) = state_row(conn)?;
    Ok(!paused && stopped.is_none())
}

fn state_row(conn: &Connection) -> AppResult<(bool, Option<String>)> {
    Ok(conn
        .query_row(
            "SELECT paused, stopped FROM ai_reflection_backlog_state WHERE id = 1",
            [],
            |r| Ok((r.get::<_, i64>(0)? != 0, r.get::<_, Option<String>>(1)?)),
        )
        .optional()?
        .unwrap_or((false, None)))
}

/// The Backlog as it stands.
pub fn list(conn: &Connection) -> AppResult<Backlog> {
    let mut stmt = conn.prepare(&format!(
        "SELECT kind, start_date, end_date, state, reason FROM ai_reflection_backlog ORDER BY {ORDER}"
    ))?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, Option<String>>(4)?,
        ))
    })?;
    let mut out = Backlog::default();
    for row in rows {
        let (kind, start_date, end_date, state, reason) = row?;
        let (Some(kind), Some(state)) = (ReflectionKind::parse(&kind), BacklogState::parse(&state))
        else {
            continue;
        };
        match state {
            BacklogState::Waiting => out.waiting += 1,
            BacklogState::Making => out.making += 1,
            BacklogState::Failed => out.failed += 1,
        }
        out.items.push(BacklogItem {
            kind,
            start_date,
            end_date,
            state,
            reason,
        });
    }
    let (paused, stopped) = state_row(conn)?;
    out.paused = paused;
    out.stopped = stopped;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use mnemora_core::db::{self, migrate};
    use mnemora_core::module::CoreModule;

    use super::*;
    use crate::AiModule;
    use crate::types::NewReflection;

    fn migrated() -> Connection {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &AiModule], dir.path()).unwrap();
        conn
    }

    fn refer(kind: ReflectionKind, start: &str) -> PeriodRef {
        PeriodRef {
            kind,
            start_date: start.to_owned(),
        }
    }

    fn add_all(conn: &Connection, periods: &[PeriodRef]) -> usize {
        add(conn, periods, WeekStart::Monday, 1).unwrap()
    }

    fn ids(backlog: &Backlog) -> Vec<String> {
        backlog
            .items
            .iter()
            .map(|i| format!("{}:{}", i.kind.as_str(), i.start_date))
            .collect()
    }

    #[test]
    fn periods_join_oldest_first_days_then_weeks_then_months_and_repeats_are_left_out() {
        let conn = migrated();
        let added = add_all(
            &conn,
            &[
                refer(ReflectionKind::Month, "2026-11-01"),
                refer(ReflectionKind::Week, "2026-11-23"),
                refer(ReflectionKind::Day, "2026-11-30"),
                refer(ReflectionKind::Day, "2026-11-02"),
                refer(ReflectionKind::Day, "2026-11-02"),
            ],
        );
        assert_eq!(added, 4);
        assert_eq!(
            ids(&list(&conn).unwrap()),
            [
                "day:2026-11-02",
                "week:2026-11-23",
                "day:2026-11-30",
                "month:2026-11-01"
            ]
        );
        // Adding again changes nothing.
        assert_eq!(add_all(&conn, &[refer(ReflectionKind::Day, "2026-11-02")]), 0);
    }

    #[test]
    fn a_period_already_kept_is_not_added_and_one_that_is_not_a_period_is_refused() {
        let conn = migrated();
        crate::reflections::upsert(
            &conn,
            &NewReflection {
                kind: ReflectionKind::Day,
                start_date: "2026-11-02".into(),
                end_date: "2026-11-02".into(),
                verdict: "A day.".into(),
                body: "You did things.".into(),
                next: Vec::new(),
                sources: Vec::new(),
                made_at: 5,
                provider_name: "P".into(),
                model: "M".into(),
                made_from: None,
            },
            5,
        )
        .unwrap();
        assert_eq!(add_all(&conn, &[refer(ReflectionKind::Day, "2026-11-02")]), 0);
        // 24 Nov 2026 is a Tuesday: no Week starts there.
        assert!(
            add(
                &conn,
                &[refer(ReflectionKind::Week, "2026-11-24")],
                WeekStart::Monday,
                1
            )
            .is_err()
        );
        assert!(list(&conn).unwrap().items.is_empty());
    }

    #[test]
    fn the_next_period_is_the_oldest_waiting_one_that_is_not_skipped() {
        let conn = migrated();
        add_all(
            &conn,
            &[
                refer(ReflectionKind::Day, "2026-11-03"),
                refer(ReflectionKind::Day, "2026-11-02"),
                refer(ReflectionKind::Day, "2026-11-04"),
            ],
        );
        let first = next_waiting(&conn, &|_| false).unwrap().unwrap();
        assert_eq!(first.start, "2026-11-02");
        mark(&conn, first.kind, &first.start, BacklogState::Making, None).unwrap();
        let second = next_waiting(&conn, &|_| false).unwrap().unwrap();
        assert_eq!(second.start, "2026-11-03");
        let third = next_waiting(&conn, &|p| p.start == "2026-11-03")
            .unwrap()
            .unwrap();
        assert_eq!(third.start, "2026-11-04");
    }

    #[test]
    fn a_stop_keeps_the_backlog_and_resume_tries_what_failed_again() {
        let conn = migrated();
        add_all(
            &conn,
            &[
                refer(ReflectionKind::Day, "2026-11-02"),
                refer(ReflectionKind::Day, "2026-11-03"),
            ],
        );
        mark(
            &conn,
            ReflectionKind::Day,
            "2026-11-02",
            BacklogState::Failed,
            Some("The Model's reply could not be used."),
        )
        .unwrap();
        stop(&conn, "The Provider could not be reached.").unwrap();
        let stopped = list(&conn).unwrap();
        assert_eq!(
            (stopped.waiting, stopped.failed, stopped.paused),
            (1, 1, false)
        );
        assert_eq!(
            stopped.stopped.as_deref(),
            Some("The Provider could not be reached.")
        );
        assert_eq!(
            stopped.items[0].reason.as_deref(),
            Some("The Model's reply could not be used.")
        );
        assert!(!may_run(&conn).unwrap());
        resume(&conn).unwrap();
        let resumed = list(&conn).unwrap();
        assert_eq!((resumed.waiting, resumed.failed), (2, 0));
        assert_eq!(resumed.stopped, None);
        assert!(may_run(&conn).unwrap());
    }

    #[test]
    fn pause_persists_and_a_period_taken_out_or_cleared_is_gone() {
        let conn = migrated();
        add_all(
            &conn,
            &[
                refer(ReflectionKind::Day, "2026-11-02"),
                refer(ReflectionKind::Day, "2026-11-03"),
            ],
        );
        pause(&conn).unwrap();
        assert!(list(&conn).unwrap().paused);
        assert!(!may_run(&conn).unwrap());
        remove(&conn, ReflectionKind::Day, "2026-11-02").unwrap();
        assert_eq!(ids(&list(&conn).unwrap()), ["day:2026-11-03"]);
        clear(&conn).unwrap();
        let cleared = list(&conn).unwrap();
        assert!(cleared.items.is_empty() && cleared.paused, "{cleared:?}");
    }

    #[test]
    fn what_a_closed_app_left_being_made_waits_again() {
        let conn = migrated();
        add_all(&conn, &[refer(ReflectionKind::Day, "2026-11-02")]);
        mark(
            &conn,
            ReflectionKind::Day,
            "2026-11-02",
            BacklogState::Making,
            None,
        )
        .unwrap();
        recover(&conn).unwrap();
        assert_eq!(list(&conn).unwrap().waiting, 1);
    }
}
