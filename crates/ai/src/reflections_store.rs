//! Reads and writes of Reflection and Next-dismissal rows. Rules live in `reflections.rs`; this
//! file only moves rows.

use mnemora_core::changelog::ChangeOp;
use mnemora_core::error::AppResult;
use rusqlite::{Connection, OptionalExtension, Row};

use crate::error::AiError;
use crate::sync;
use crate::types::{
    Handled, HandledAction, HandledTarget, NewReflection, Reflection, ReflectionKind, TargetKind,
};

/// The columns of a Reflection and, last, when its first making was logged: older than `made_at`
/// once it was made again.
const COLUMNS: &str = "id, kind, start_date, end_date, verdict, body, next, sources, made_at, \
                       provider_name, model, made_from, \
                       (SELECT MIN(at) FROM change_log \
                         WHERE entity = 'ai_reflection' AND entity_id = ai_reflections.id)";

/// A Reflection row read, before its JSON columns are parsed.
struct Raw {
    id: String,
    kind: String,
    start_date: String,
    end_date: String,
    verdict: String,
    body: String,
    next: String,
    sources: String,
    made_at: i64,
    provider_name: String,
    model: String,
    made_from: Option<i64>,
    first_logged: Option<i64>,
}

fn raw(r: &Row<'_>) -> rusqlite::Result<Raw> {
    Ok(Raw {
        id: r.get(0)?,
        kind: r.get(1)?,
        start_date: r.get(2)?,
        end_date: r.get(3)?,
        verdict: r.get(4)?,
        body: r.get(5)?,
        next: r.get(6)?,
        sources: r.get(7)?,
        made_at: r.get(8)?,
        provider_name: r.get(9)?,
        model: r.get(10)?,
        made_from: r.get(11)?,
        first_logged: r.get(12)?,
    })
}

fn view(raw: Raw) -> AppResult<Reflection> {
    Ok(Reflection {
        id: raw.id,
        // The column is checked to the three words.
        kind: ReflectionKind::parse(&raw.kind).unwrap_or(ReflectionKind::Day),
        start_date: raw.start_date,
        end_date: raw.end_date,
        verdict: raw.verdict,
        body: raw.body,
        next: serde_json::from_str(&raw.next).map_err(AiError::Payload)?,
        sources: serde_json::from_str(&raw.sources).map_err(AiError::Payload)?,
        made_at: raw.made_at,
        provider_name: raw.provider_name,
        model: raw.model,
        made_from: raw.made_from,
        first_made_at: raw
            .first_logged
            .map_or(raw.made_at, |at| at.min(raw.made_at)),
    })
}

/// The Reflection of a period, if one is kept.
pub fn get(
    conn: &Connection,
    kind: ReflectionKind,
    start_date: &str,
) -> AppResult<Option<Reflection>> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM ai_reflections WHERE kind = ?1 AND start_date = ?2"),
        rusqlite::params![kind.as_str(), start_date],
        raw,
    )
    .optional()?
    .map(view)
    .transpose()
}

/// The Reflections of a kind whose period starts from `from` to `to`, oldest first.
pub fn between(
    conn: &Connection,
    kind: ReflectionKind,
    from: &str,
    to: &str,
) -> AppResult<Vec<Reflection>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM ai_reflections
         WHERE kind = ?1 AND start_date >= ?2 AND start_date <= ?3 ORDER BY start_date"
    ))?;
    let rows = stmt.query_map(rusqlite::params![kind.as_str(), from, to], raw)?;
    rows.map(|row| view(row?)).collect()
}

/// The Reflections whose period overlaps `from` to `to`, of one kind or all, oldest first.
pub fn overlapping(
    conn: &Connection,
    kind: Option<ReflectionKind>,
    from: &str,
    to: &str,
) -> AppResult<Vec<Reflection>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM ai_reflections
         WHERE start_date <= ?2 AND end_date >= ?1 AND (?3 IS NULL OR kind = ?3)
         ORDER BY start_date, CASE kind WHEN 'month' THEN 0 WHEN 'week' THEN 1 ELSE 2 END"
    ))?;
    let rows = stmt.query_map(
        rusqlite::params![from, to, kind.map(ReflectionKind::as_str)],
        raw,
    )?;
    rows.map(|row| view(row?)).collect()
}

/// Every Reflection whose period ends on or after `day`, oldest first.
pub fn ending_from(conn: &Connection, day: &str) -> AppResult<Vec<Reflection>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM ai_reflections WHERE end_date >= ?1 ORDER BY end_date, start_date"
    ))?;
    let rows = stmt.query_map([day], raw)?;
    rows.map(|row| view(row?)).collect()
}

/// When the newest Reflection of each kind was made: day, week, month.
pub fn last_made(conn: &Connection) -> AppResult<[Option<i64>; 3]> {
    let newest = |kind: ReflectionKind| -> AppResult<Option<i64>> {
        Ok(conn.query_row(
            "SELECT MAX(made_at) FROM ai_reflections WHERE kind = ?1",
            [kind.as_str()],
            |r| r.get(0),
        )?)
    };
    Ok([
        newest(ReflectionKind::Day)?,
        newest(ReflectionKind::Week)?,
        newest(ReflectionKind::Month)?,
    ])
}

/// Whether any Reflection is kept.
pub fn any(conn: &Connection) -> AppResult<bool> {
    Ok(
        conn.query_row("SELECT EXISTS(SELECT 1 FROM ai_reflections)", [], |r| {
            r.get(0)
        })?,
    )
}

/// The newest Reflection of a kind whose period starts before `date`.
pub fn latest_before(
    conn: &Connection,
    kind: ReflectionKind,
    date: &str,
) -> AppResult<Option<Reflection>> {
    conn.query_row(
        &format!(
            "SELECT {COLUMNS} FROM ai_reflections WHERE kind = ?1 AND start_date < ?2
             ORDER BY start_date DESC LIMIT 1"
        ),
        rusqlite::params![kind.as_str(), date],
        raw,
    )
    .optional()?
    .map(view)
    .transpose()
}

/// Notes how far this device's change log had been read when the Reflection made at `made_at` was
/// made (see the `ai_reflection_reads` migration).
pub fn set_read(
    conn: &Connection,
    kind: ReflectionKind,
    start_date: &str,
    made_at: i64,
    read_seq: i64,
) -> AppResult<()> {
    conn.execute(
        "INSERT INTO ai_reflection_reads(kind, start_date, made_at, read_seq) VALUES(?1, ?2, ?3, ?4)
         ON CONFLICT(kind, start_date) DO UPDATE SET made_at = ?3, read_seq = ?4",
        rusqlite::params![kind.as_str(), start_date, made_at, read_seq],
    )?;
    Ok(())
}

/// How far the change log was read when the Reflection made at `made_at` was made on this device;
/// none when another device made it, or it was made again elsewhere since.
pub fn read_seq(
    conn: &Connection,
    kind: ReflectionKind,
    start_date: &str,
    made_at: i64,
) -> AppResult<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT read_seq FROM ai_reflection_reads
             WHERE kind = ?1 AND start_date = ?2 AND made_at = ?3",
            rusqlite::params![kind.as_str(), start_date, made_at],
            |r| r.get(0),
        )
        .optional()?)
}

/// Writes a Reflection that is new here.
pub fn insert(conn: &Connection, id: &str, new: &NewReflection, now: i64) -> AppResult<()> {
    conn.execute(
        "INSERT INTO ai_reflections(id, kind, start_date, end_date, verdict, body, next, sources,
                                    made_at, provider_name, model, made_from, updated_at)
         VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        rusqlite::params![
            id,
            new.kind.as_str(),
            new.start_date,
            new.end_date,
            new.verdict,
            new.body,
            json(&stored(&new.next))?,
            json(&new.sources)?,
            new.made_at,
            new.provider_name,
            new.model,
            new.made_from,
            now
        ],
    )?;
    sync::log_reflection(conn, id, ChangeOp::Create)
}

/// Replaces what a Reflection says: everything a new making changes.
pub fn replace(conn: &Connection, id: &str, new: &NewReflection, now: i64) -> AppResult<()> {
    conn.execute(
        "UPDATE ai_reflections SET end_date = ?2, verdict = ?3, body = ?4, next = ?5, sources = ?6,
                made_at = ?7, provider_name = ?8, model = ?9, made_from = ?10, updated_at = ?11
         WHERE id = ?1",
        rusqlite::params![
            id,
            new.end_date,
            new.verdict,
            new.body,
            json(&stored(&new.next))?,
            json(&new.sources)?,
            new.made_at,
            new.provider_name,
            new.model,
            new.made_from,
            now
        ],
    )?;
    sync::log_reflection(conn, id, ChangeOp::Update)
}

/// The Next as it is kept: what the person did with an item belongs to its own row, not here.
fn stored(next: &[crate::types::NextItem]) -> Vec<crate::types::NextItem> {
    next.iter()
        .map(|item| crate::types::NextItem {
            handled: None,
            ..item.clone()
        })
        .collect()
}

fn json<T: serde::Serialize>(value: &T) -> AppResult<String> {
    Ok(serde_json::to_string(value).map_err(AiError::Payload)?)
}

/// What a dismissal row holds.
pub struct Dismissal {
    /// Whether the person took it back.
    pub taken_back: bool,
}

/// The dismissal row with this id, taken back or not.
pub fn dismissal(conn: &Connection, id: &str) -> AppResult<Option<Dismissal>> {
    Ok(conn
        .query_row(
            "SELECT deleted_at IS NOT NULL FROM ai_next_dismissals WHERE id = ?1",
            [id],
            |r| {
                Ok(Dismissal {
                    taken_back: r.get(0)?,
                })
            },
        )
        .optional()?)
}

/// Whether the key is dismissed now (a dismissal that was taken back does not count).
pub fn is_dismissed(conn: &Connection, id: &str) -> AppResult<bool> {
    Ok(conn
        .query_row(
            "SELECT 1 FROM ai_next_dismissals WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            |r| r.get::<_, i64>(0),
        )
        .optional()?
        .is_some())
}

/// A dismissal that stands: the day it was made on, and what was done when it is a handling.
pub struct Standing {
    /// The day it was made on, `YYYY-MM-DD`.
    pub day: String,
    /// What the person did with the item, when it was more than dismissing it.
    pub handled: Option<Handled>,
}

/// Every dismissal and handling that stands, by id.
pub fn standing(conn: &Connection) -> AppResult<std::collections::HashMap<String, Standing>> {
    let mut stmt = conn.prepare(
        "SELECT id, dismissed_on, action, target_kind, target_id, detail, targets
         FROM ai_next_dismissals WHERE deleted_at IS NULL",
    )?;
    let rows = stmt.query_map([], |r| {
        let day: String = r.get(1)?;
        let action: Option<String> = r.get(2)?;
        let target = match (
            r.get::<_, Option<String>>(3)?,
            r.get::<_, Option<String>>(4)?,
        ) {
            (Some(kind), Some(id)) => {
                TargetKind::parse(&kind).map(|kind| HandledTarget::new(kind, &id))
            }
            _ => None,
        };
        // Every target when they were listed; a handling from before that has the one.
        let listed: Vec<HandledTarget> = r
            .get::<_, Option<String>>(6)?
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
        let targets = if listed.is_empty() {
            target.iter().cloned().collect()
        } else {
            listed
        };
        let detail: Option<String> = r.get(5)?;
        let handled = action
            .as_deref()
            .and_then(HandledAction::parse)
            .map(|action| Handled {
                action,
                targets,
                detail,
                on: day.clone(),
            });
        Ok((r.get::<_, String>(0)?, Standing { day, handled }))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The key and handling of every item handled and still standing.
pub fn handled_keys(conn: &Connection) -> AppResult<Vec<(String, Handled)>> {
    let standing = standing(conn)?;
    let mut stmt =
        conn.prepare("SELECT id, key FROM ai_next_dismissals WHERE deleted_at IS NULL")?;
    let keys = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut out = Vec::new();
    for pair in keys {
        let (id, key) = pair?;
        if let Some(handled) = standing.get(&id).and_then(|s| s.handled.clone()) {
            out.push((key, handled));
        }
    }
    Ok(out)
}

/// Records a dismissal, new or made again after being taken back. It says nothing was done.
pub fn put_dismissal(conn: &Connection, id: &str, key: &str, day: &str, now: i64) -> AppResult<()> {
    put(conn, id, key, day, now, None)
}

/// What was done with an item: the action, what it made or changed (the first target is the
/// one older builds read) and a few words about it.
pub struct Did<'a> {
    /// What was done.
    pub action: HandledAction,
    /// What it made or changed.
    pub targets: &'a [HandledTarget],
    /// A few words about it, such as the new Due date.
    pub detail: Option<&'a str>,
}

/// Records that the person did something with the item, new or again.
pub fn put_handled(
    conn: &Connection,
    id: &str,
    key: &str,
    day: &str,
    now: i64,
    did: &Did<'_>,
) -> AppResult<()> {
    put(conn, id, key, day, now, Some(did))
}

fn put(
    conn: &Connection,
    id: &str,
    key: &str,
    day: &str,
    now: i64,
    handled: Option<&Did<'_>>,
) -> AppResult<()> {
    let existed = dismissal(conn, id)?.is_some();
    let action = handled.map(|d| d.action.as_str());
    let target = handled.and_then(|d| d.targets.first());
    let targets = match handled {
        Some(d) if !d.targets.is_empty() => Some(json(&d.targets)?),
        _ => None,
    };
    let detail = handled.and_then(|d| d.detail);
    conn.execute(
        "INSERT INTO ai_next_dismissals(id, key, dismissed_on, dismissed_at, updated_at, action,
                                        target_kind, target_id, detail, targets)
         VALUES(?1, ?2, ?3, ?4, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(id) DO UPDATE SET dismissed_on = ?3, dismissed_at = ?4, updated_at = ?4,
                                       deleted_at = NULL, action = ?5, target_kind = ?6,
                                       target_id = ?7, detail = ?8, targets = ?9",
        rusqlite::params![
            id,
            key,
            day,
            now,
            action,
            target.map(|t| t.kind.as_str()),
            target.map(|t| t.id.as_str()),
            detail,
            targets
        ],
    )?;
    let op = if existed {
        ChangeOp::Update
    } else {
        ChangeOp::Create
    };
    sync::log_dismissal(conn, id, op)
}

/// Takes a dismissal back.
pub fn take_back(conn: &Connection, id: &str, now: i64) -> AppResult<()> {
    conn.execute(
        "UPDATE ai_next_dismissals SET deleted_at = ?2, updated_at = ?2 WHERE id = ?1",
        rusqlite::params![id, now],
    )?;
    sync::log_dismissal(conn, id, ChangeOp::Delete)
}
