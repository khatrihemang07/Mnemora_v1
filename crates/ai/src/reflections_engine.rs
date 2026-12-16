//! What the loop that makes Reflections asks of the store: which are due now. The loop itself
//! (one Run at a time, the status, the events) lives in the app; the rules are in
//! `reflections_plan` and `reflections_period`.

use std::collections::HashSet;

use mnemora_core::activity::{Activity, Query};
use mnemora_core::digest::Digester;
use mnemora_core::error::AppResult;
use rusqlite::{Connection, OptionalExtension};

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
        .map(|r| {
            Ok(Kept {
                read_seq: store::read_seq(conn, r.kind, &r.start_date, r.made_at)?,
                period: Period {
                    kind: r.kind,
                    start: r.start_date,
                    end: r.end_date,
                },
                made_at: r.made_at,
                made_from: r.made_from,
                sources: r.sources.into_iter().map(|s| s.id).collect(),
            })
        })
        .collect::<AppResult<_>>()?;
    let modules: Vec<String> = digesters.iter().map(|d| d.module().to_owned()).collect();
    let mut changes = Vec::new();
    // A Reflection this device made is checked by what reached the log since; one that another
    // device made, by the time of the change.
    if let Some(read) = kept.iter().filter_map(|k| k.read_seq).min() {
        changes.extend(rows_to_changes(
            conn,
            activity.rows(
                conn,
                &Query {
                    after_seq: Some(read),
                    modules: modules.clone(),
                    ..Query::default()
                },
            )?,
        )?);
    }
    let unmarked = kept
        .iter()
        .filter(|k| k.read_seq.is_none())
        .map(|k| k.made_from.unwrap_or(k.made_at))
        .min();
    if let Some(oldest) = unmarked {
        changes.extend(rows_to_changes(
            conn,
            activity.rows(
                conn,
                &Query {
                    from: oldest.saturating_add(1),
                    to: i64::MAX,
                    modules,
                    ..Query::default()
                },
            )?,
        )?);
    }
    Ok(due(&Facts {
        now: calendar.now,
        zone: &calendar.zone,
        week_start: calendar.week_start,
        kept: &kept,
        changes: &changes,
        skip,
    }))
}

/// The rows as changes, each with where its record reached this device's log.
fn rows_to_changes(
    conn: &Connection,
    rows: Vec<mnemora_core::activity::Row>,
) -> AppResult<Vec<Change>> {
    rows.into_iter()
        .map(|row| {
            let seq = conn
                .query_row(
                    "SELECT seq FROM change_log WHERE origin_device = ?1 AND origin_seq = ?2",
                    rusqlite::params![row.record.device, row.record.seq],
                    |r| r.get(0),
                )
                .optional()?;
            Ok(Change {
                at: row.at,
                date: row.date,
                item: row.item.id,
                seq,
            })
        })
        .collect()
}
