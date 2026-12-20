//! SQL for the Entries table. No rules here; see `service.rs` and `entry.rs`.

use mnemora_core::attach;
use mnemora_core::error::AppResult;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::entry::Entry;

const COLUMNS: &str = "id, page_date, body, written_at, written_offset_min, written_tz,
    edited_at, word_count, created_at, updated_at";

fn from_row(r: &Row<'_>) -> rusqlite::Result<Entry> {
    Ok(Entry {
        id: r.get(0)?,
        page_date: r.get(1)?,
        body: r.get(2)?,
        written_at: r.get(3)?,
        written_offset_min: r.get(4)?,
        written_tz: r.get(5)?,
        edited_at: r.get(6)?,
        word_count: r.get(7)?,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}

pub fn insert(conn: &Connection, e: &Entry) -> AppResult<()> {
    conn.execute(
        "INSERT INTO journal_entries(id, page_date, body, written_at, written_offset_min,
             written_tz, edited_at, word_count, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            e.id,
            e.page_date,
            e.body,
            e.written_at,
            e.written_offset_min,
            e.written_tz,
            e.edited_at,
            e.word_count,
            e.created_at,
            e.updated_at
        ],
    )?;
    Ok(())
}

/// A live (not deleted) Entry.
pub fn get(conn: &Connection, id: &str) -> AppResult<Option<Entry>> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM journal_entries WHERE id = ?1 AND deleted_at IS NULL"),
            [id],
            from_row,
        )
        .optional()?)
}

/// An Entry in any state, with when it was deleted (none while it is live).
pub fn get_any(conn: &Connection, id: &str) -> AppResult<Option<(Entry, Option<i64>)>> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS}, deleted_at FROM journal_entries WHERE id = ?1"),
            [id],
            |r| Ok((from_row(r)?, r.get(10)?)),
        )
        .optional()?)
}

/// Every Entry in any state, with when it was deleted, by id.
pub fn every(conn: &Connection) -> AppResult<Vec<(Entry, Option<i64>)>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS}, deleted_at FROM journal_entries ORDER BY id"
    ))?;
    Ok(stmt
        .query_map([], |r| Ok((from_row(r)?, r.get(10)?)))?
        .collect::<Result<_, _>>()?)
}

/// Writes the named columns of one Entry (names come from code, never from input).
pub fn update_columns(
    conn: &Connection,
    id: &str,
    sets: &[(&str, &dyn rusqlite::ToSql)],
) -> AppResult<()> {
    if sets.is_empty() {
        return Ok(());
    }
    let assignments: Vec<String> = sets
        .iter()
        .enumerate()
        .map(|(i, (column, _))| format!("{column} = ?{}", i + 2))
        .collect();
    let mut values: Vec<&dyn rusqlite::ToSql> = vec![&id];
    values.extend(sets.iter().map(|(_, v)| *v));
    conn.execute(
        &format!(
            "UPDATE journal_entries SET {} WHERE id = ?1",
            assignments.join(", ")
        ),
        values.as_slice(),
    )?;
    Ok(())
}

/// A soft-deleted Entry.
pub fn get_deleted(conn: &Connection, id: &str) -> AppResult<Option<Entry>> {
    Ok(conn
        .query_row(
            &format!(
                "SELECT {COLUMNS} FROM journal_entries WHERE id = ?1 AND deleted_at IS NOT NULL"
            ),
            [id],
            from_row,
        )
        .optional()?)
}

/// When an Entry was deleted, if it is.
pub fn deleted_at(conn: &Connection, id: &str) -> AppResult<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT deleted_at FROM journal_entries WHERE id = ?1",
            [id],
            |r| r.get(0),
        )
        .optional()?
        .flatten())
}

/// Sets or clears `deleted_at`, and stamps `updated_at` with `now`.
pub fn set_deleted_at(conn: &Connection, id: &str, at: Option<i64>, now: i64) -> AppResult<()> {
    conn.execute(
        "UPDATE journal_entries SET deleted_at = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, at, now],
    )?;
    Ok(())
}

/// Writes the body and the fields an update changes.
pub fn update_body(conn: &Connection, e: &Entry) -> AppResult<()> {
    conn.execute(
        "UPDATE journal_entries SET body = ?2, word_count = ?3, edited_at = ?4, updated_at = ?5
         WHERE id = ?1",
        params![e.id, e.body, e.word_count, e.edited_at, e.updated_at],
    )?;
    Ok(())
}

/// Which dates [`pages`] picks, relative to a cursor date.
#[derive(Clone, Copy)]
pub enum Window<'a> {
    /// The newest dates.
    Newest,
    /// Dates strictly before the cursor, newest first.
    Before(&'a str),
    /// The cursor date and older ones, newest first.
    AtOrBefore(&'a str),
    /// The dates just after the cursor: the nearest ones, however many `limit` allows.
    After(&'a str),
}

/// Up to `limit` dates picked by `window`, with all their live Entries, ordered newest date first
/// and oldest Entry first within a date (also for `After`: the picked dates are re-sorted).
pub fn pages(
    conn: &Connection,
    window: Window<'_>,
    limit: u32,
) -> AppResult<Vec<(String, Vec<Entry>)>> {
    let (cursor, filter, order) = match window {
        Window::Newest => (None, "?1 IS NULL", "DESC"),
        Window::Before(c) => (Some(c), "page_date < ?1", "DESC"),
        Window::AtOrBefore(c) => (Some(c), "page_date <= ?1", "DESC"),
        Window::After(c) => (Some(c), "page_date > ?1", "ASC"),
    };
    let mut dates = conn.prepare(&format!(
        "SELECT DISTINCT page_date FROM journal_entries
         WHERE deleted_at IS NULL AND {filter}
         ORDER BY page_date {order} LIMIT ?2"
    ))?;
    let mut dates: Vec<String> = dates
        .query_map(params![cursor, limit], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    if order == "ASC" {
        dates.reverse();
    }
    let (Some(newest), Some(oldest)) = (dates.first(), dates.last()) else {
        return Ok(Vec::new());
    };

    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM journal_entries
         WHERE deleted_at IS NULL AND page_date BETWEEN ?1 AND ?2
         ORDER BY page_date DESC, written_at ASC, id ASC"
    ))?;
    let entries = stmt
        .query_map(params![oldest, newest], from_row)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut out: Vec<(String, Vec<Entry>)> = Vec::with_capacity(dates.len());
    for entry in entries {
        match out.last_mut() {
            Some((date, group)) if *date == entry.page_date => group.push(entry),
            _ => out.push((entry.page_date.clone(), vec![entry])),
        }
    }
    Ok(out)
}

/// Sets the Page date only.
pub fn update_page_date(conn: &Connection, e: &Entry) -> AppResult<()> {
    conn.execute(
        "UPDATE journal_entries SET page_date = ?2, updated_at = ?3 WHERE id = ?1",
        params![e.id, e.page_date, e.updated_at],
    )?;
    Ok(())
}

/// Distinct dates with live Entries between `first` and `last` inclusive, oldest first.
pub fn dates_between(conn: &Connection, first: &str, last: &str) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT page_date FROM journal_entries
         WHERE deleted_at IS NULL AND page_date BETWEEN ?1 AND ?2
         ORDER BY page_date",
    )?;
    Ok(stmt
        .query_map(params![first, last], |r| r.get(0))?
        .collect::<Result<_, _>>()?)
}

fn sql_int(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

/// What a search needs from an Entry.
pub struct SearchRow {
    pub id: String,
    pub page_date: String,
    pub body: String,
    pub written_at: i64,
    pub written_offset_min: i32,
    pub written_tz: String,
}

/// Live Entries whose Page date is within `from..=to` (each optional). With `matching`, only
/// those the FTS5 expression matches; with `excluding`, none that expression matches. Newest
/// Page first, oldest Entry first within a Page (the feed's order).
pub fn search(
    conn: &Connection,
    matching: Option<&str>,
    excluding: Option<&str>,
    from: Option<&str>,
    to: Option<&str>,
    limit: usize,
) -> AppResult<Vec<SearchRow>> {
    let mut sql = String::from(
        "SELECT e.id, e.page_date, e.body, e.written_at, e.written_offset_min, e.written_tz
         FROM journal_entries e
         WHERE e.deleted_at IS NULL
           AND (?3 IS NULL OR e.page_date >= ?3) AND (?4 IS NULL OR e.page_date <= ?4)",
    );
    // Entries found only through the name of a file attached to them are found too; Attachments
    // answer through their hooks, never by their tables. ?6 and ?7 are those Entries' ids.
    let named_by_files = |expr: Option<&str>| -> AppResult<String> {
        let ids: Vec<String> = match expr {
            Some(expr) => attach::owners_matching(conn, attach::ENTRY, expr)?
                .into_iter()
                .map(|(id, _)| id)
                .collect(),
            None => Vec::new(),
        };
        Ok(serde_json::to_string(&ids).unwrap_or_else(|_| "[]".to_owned()))
    };
    if matching.is_some() {
        sql.push_str(
            " AND (e.rowid IN (SELECT rowid FROM journal_fts WHERE journal_fts MATCH ?1)
                   OR e.id IN (SELECT value FROM json_each(?6)))",
        );
    }
    if excluding.is_some() {
        sql.push_str(
            " AND e.rowid NOT IN (SELECT rowid FROM journal_fts WHERE journal_fts MATCH ?2)
              AND e.id NOT IN (SELECT value FROM json_each(?7))",
        );
    }
    sql.push_str(" ORDER BY e.page_date DESC, e.written_at ASC, e.id ASC LIMIT ?5");

    let limit = sql_int(limit);
    let (named, not_named) = (named_by_files(matching)?, named_by_files(excluding)?);
    let mut args: Vec<&dyn rusqlite::ToSql> = vec![&matching, &excluding, &from, &to, &limit];
    // A statement takes as many values as its highest-numbered parameter.
    if excluding.is_some() {
        args.push(&named);
        args.push(&not_named);
    } else if matching.is_some() {
        args.push(&named);
    }
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(
        rusqlite::params_from_iter(args),
        |r| {
            Ok(SearchRow {
                id: r.get(0)?,
                page_date: r.get(1)?,
                body: r.get(2)?,
                written_at: r.get(3)?,
                written_offset_min: r.get(4)?,
                written_tz: r.get(5)?,
            })
        },
    )?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Distinct indexed words of `min_len..=max_len` characters, with how many Entries hold each.
pub fn vocabulary(
    conn: &Connection,
    min_len: usize,
    max_len: usize,
) -> AppResult<Vec<(String, u32)>> {
    let mut stmt = conn
        .prepare("SELECT term, doc FROM journal_fts_vocab WHERE length(term) BETWEEN ?1 AND ?2")?;
    let rows = stmt.query_map(params![sql_int(min_len), sql_int(max_len)], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// How many live Entries sit on `date`, and the one written last (by written instant).
pub fn day_summary(conn: &Connection, date: &str) -> AppResult<(u32, Option<Entry>)> {
    let count: u32 = conn.query_row(
        "SELECT COUNT(*) FROM journal_entries WHERE deleted_at IS NULL AND page_date = ?1",
        params![date],
        |r| r.get(0),
    )?;
    let latest = conn
        .query_row(
            &format!(
                "SELECT {COLUMNS} FROM journal_entries
                 WHERE deleted_at IS NULL AND page_date = ?1
                 ORDER BY written_at DESC, id DESC LIMIT 1"
            ),
            params![date],
            from_row,
        )
        .optional()?;
    Ok((count, latest))
}
