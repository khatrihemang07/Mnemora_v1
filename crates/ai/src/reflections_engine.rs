//! What the loop that makes Reflections asks of the store: which are due now. The loop itself
//! (one Run at a time, the status, the events) lives in the app; the rules are in
//! `reflections_plan` and `reflections_period`.

use std::collections::HashSet;

use mnemora_core::activity::{Activity, Query};
use mnemora_core::digest::Digester;
use mnemora_core::error::AppResult;
use rusqlite::Connection;

use crate::reflections_make::Calendar;
use crate::reflections_period::{Period, last_finished_day, shift};
use crate::reflections_plan::{Change, Facts, Kept, REFRESH_DAYS, due};
use crate::reflections_store as store;

/// The Reflections due now, oldest first: what is missing from the window, and what has gone
/// stale. `skip` holds periods already tried this round.
#[allow(clippy::implicit_hasher)] // the one caller uses the default hasher
pub fn due_now(
    conn: &Connection,
    digesters: &[Box<dyn Digester>],
    activity: &Activity,
    calendar: &Calendar,
    skip: &HashSet<Period>,
) -> AppResult<Vec<Period>> {
    if digesters.is_empty() {
        return Ok(Vec::new());
    }
    let Some(last) = last_finished_day(calendar.now, &calendar.zone) else {
        return Ok(Vec::new());
    };
    let since = shift(&last, -REFRESH_DAYS).unwrap_or_default();
    let kept: Vec<Kept> = store::ending_from(conn, &since)?
        .into_iter()
        .map(|r| Kept {
            period: Period {
                kind: r.kind,
                start: r.start_date,
                end: r.end_date,
            },
            made_at: r.made_at,
            made_from: r.made_from,
            sources: r.sources.into_iter().map(|s| s.id).collect(),
        })
        .collect();
    let oldest = kept.iter().map(|k| k.made_from.unwrap_or(k.made_at)).min();
    let changes = match oldest {
        Some(oldest) => changes_since(conn, digesters, activity, oldest)?,
        None => Vec::new(),
    };
    Ok(due(&Facts {
        now: calendar.now,
        zone: &calendar.zone,
        week_start: calendar.week_start,
        kept: &kept,
        changes: &changes,
        skip,
    }))
}

/// Every change of the Modules that are on made after `since`.
fn changes_since(
    conn: &Connection,
    digesters: &[Box<dyn Digester>],
    activity: &Activity,
    since: i64,
) -> AppResult<Vec<Change>> {
    let rows = activity.rows(
        conn,
        &Query {
            from: since.saturating_add(1),
            to: i64::MAX,
            modules: digesters.iter().map(|d| d.module().to_owned()).collect(),
            ..Query::default()
        },
    )?;
    Ok(rows
        .into_iter()
        .map(|row| Change {
            at: row.at,
            date: row.date,
            item: row.item.id,
        })
        .collect())
}
