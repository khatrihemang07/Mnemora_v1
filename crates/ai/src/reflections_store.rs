//! Reads and writes of Reflection and Next-dismissal rows. Rules live in `reflections.rs`; this
//! file only moves rows.

use mnemora_core::changelog::ChangeOp;
use mnemora_core::error::AppResult;
use rusqlite::{Connection, OptionalExtension, Row};

use crate::error::AiError;
use crate::sync;
use crate::types::{NewReflection, Reflection, ReflectionKind};

const COLUMNS: &str = "id, kind, start_date, end_date, verdict, body, next, sources, made_at, \
                       provider_name, model, made_from";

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

/// Up to `limit` Reflections of a kind, newest period first, after skipping `offset`.
pub fn list(
    conn: &Connection,
    kind: ReflectionKind,
    offset: usize,
    limit: usize,
) -> AppResult<Vec<Reflection>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM ai_reflections WHERE kind = ?1
         ORDER BY start_date DESC LIMIT ?2 OFFSET ?3"
    ))?;
    let rows = stmt.query_map(
        rusqlite::params![
            kind.as_str(),
            i64::try_from(limit).unwrap_or(i64::MAX),
            i64::try_from(offset).unwrap_or(i64::MAX)
        ],
        raw,
    )?;
    rows.map(|row| view(row?)).collect()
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
            json(&new.next)?,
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
            json(&new.next)?,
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

/// The ids of every dismissal that stands.
pub fn dismissed_ids(conn: &Connection) -> AppResult<std::collections::HashSet<String>> {
    let mut stmt = conn.prepare("SELECT id FROM ai_next_dismissals WHERE deleted_at IS NULL")?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Records a dismissal, new or made again after being taken back.
pub fn put_dismissal(conn: &Connection, id: &str, key: &str, day: &str, now: i64) -> AppResult<()> {
    let existed = dismissal(conn, id)?.is_some();
    conn.execute(
        "INSERT INTO ai_next_dismissals(id, key, dismissed_on, dismissed_at, updated_at)
         VALUES(?1, ?2, ?3, ?4, ?4)
         ON CONFLICT(id) DO UPDATE SET dismissed_on = ?3, dismissed_at = ?4, updated_at = ?4,
                                       deleted_at = NULL",
        rusqlite::params![id, key, day, now],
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
