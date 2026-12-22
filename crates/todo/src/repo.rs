//! SQL for the Tasks table. No rules here; see `service.rs` and `task.rs`.

use mnemora_core::error::{AppError, AppResult, ErrorCode};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::task::{Task, TaskState};
use crate::tree::{self, Link};

pub(crate) const COLUMNS: &str =
    "id, list_id, title, notes, due_date, due_time, repeat_freq, repeat_every,
    repeat_days, repeat_mode, priority, state, closed_at, repeat_of, understood, sort_key,
    created_at, updated_at,
    (SELECT COUNT(*) FROM todo_comments c
      WHERE c.task_id = todo_tasks.id AND c.deleted_at IS NULL),
    parent_id, collapsed,
    (SELECT COUNT(*) FROM todo_tasks k
      WHERE k.parent_id = todo_tasks.id AND k.deleted_at IS NULL AND k.state <> 'open'),
    (SELECT COUNT(*) FROM todo_tasks k
      WHERE k.parent_id = todo_tasks.id AND k.deleted_at IS NULL),
    (SELECT p.title FROM todo_tasks p
      WHERE p.id = todo_tasks.parent_id AND p.deleted_at IS NULL)";

pub(crate) fn from_row(r: &Row<'_>) -> rusqlite::Result<Task> {
    let state: String = r.get(11)?;
    Ok(Task {
        id: r.get(0)?,
        list_id: r.get(1)?,
        title: r.get(2)?,
        notes: r.get(3)?,
        due_date: r.get(4)?,
        due_time: r.get(5)?,
        repeat_freq: r.get(6)?,
        repeat_every: r.get(7)?,
        repeat_days: r.get(8)?,
        repeat_mode: r.get(9)?,
        priority: r.get(10)?,
        state: TaskState::parse(&state).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                11,
                rusqlite::types::Type::Text,
                "unknown Task state".into(),
            )
        })?,
        closed_at: r.get(12)?,
        repeat_of: r.get(13)?,
        understood: r.get(14)?,
        sort_key: r.get(15)?,
        created_at: r.get(16)?,
        updated_at: r.get(17)?,
        comment_count: r.get(18)?,
        parent_id: r.get(19)?,
        collapsed: r.get::<_, i64>(20)? != 0,
        depth: 0,
        child_done: r.get(21)?,
        child_total: r.get(22)?,
        parent_title: r.get(23)?,
    })
}

pub fn insert(conn: &Connection, t: &Task) -> AppResult<()> {
    conn.execute(
        "INSERT INTO todo_tasks(id, list_id, title, notes, due_date, due_time, repeat_freq,
             repeat_every, repeat_days, repeat_mode, priority, state, closed_at, repeat_of,
             understood, sort_key, created_at, updated_at, parent_id, collapsed)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18,
                 ?19, ?20)",
        params![
            t.id,
            t.list_id,
            t.title,
            t.notes,
            t.due_date,
            t.due_time,
            t.repeat_freq,
            t.repeat_every,
            t.repeat_days,
            t.repeat_mode,
            t.priority,
            t.state.as_str(),
            t.closed_at,
            t.repeat_of,
            t.understood,
            t.sort_key,
            t.created_at,
            t.updated_at,
            t.parent_id,
            t.collapsed
        ],
    )?;
    Ok(())
}

/// Inserts an occurrence copy, or, when its derived id already exists (a reopened occurrence being
/// completed again), rewrites that row and clears its deletion. Returns whether the row was there.
pub fn upsert_occurrence(conn: &Connection, t: &Task) -> AppResult<bool> {
    let existed = conn
        .query_row(
            "SELECT 1 FROM todo_tasks WHERE id = ?1",
            [&t.id],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    if existed {
        conn.execute(
            "UPDATE todo_tasks SET list_id = ?2, title = ?3, notes = ?4, due_date = ?5,
                 due_time = ?6, priority = ?7, closed_at = ?8, sort_key = ?9,
                 updated_at = MAX(?10, updated_at + 1), deleted_at = NULL,
                 state = ?11, parent_id = ?12
             WHERE id = ?1",
            params![
                t.id,
                t.list_id,
                t.title,
                t.notes,
                t.due_date,
                t.due_time,
                t.priority,
                t.closed_at,
                t.sort_key,
                t.updated_at,
                t.state.as_str(),
                t.parent_id
            ],
        )?;
    } else {
        insert(conn, t)?;
    }
    Ok(existed)
}

/// A live (not deleted) Task.
pub fn get(conn: &Connection, id: &str) -> AppResult<Option<Task>> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM todo_tasks WHERE id = ?1 AND deleted_at IS NULL"),
        [id],
        from_row,
    )
    .optional()
    .map_err(corrupt_or_db)
}

/// Writes the state and its close time, and stamps `updated_at`.
pub fn update_state(conn: &Connection, t: &Task) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_tasks SET state = ?2, closed_at = ?3, updated_at = ?4 WHERE id = ?1",
        params![t.id, t.state.as_str(), t.closed_at, t.updated_at],
    )?;
    Ok(())
}

/// The greatest sort key of any Task, deleted ones included: keys are never reused.
pub fn last_sort_key(conn: &Connection) -> AppResult<Option<String>> {
    Ok(conn.query_row("SELECT MAX(sort_key) FROM todo_tasks", [], |r| r.get(0))?)
}

/// Open, live Tasks with no List, in manual order.
pub fn inbox(conn: &Connection) -> AppResult<Vec<Task>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_tasks
         WHERE list_id IS NULL AND state = 'open' AND deleted_at IS NULL
         ORDER BY sort_key, id"
    ))?;
    stmt.query_map([], from_row)?
        .collect::<Result<_, _>>()
        .map_err(corrupt_or_db)
}

/// An unreadable stored value is the app's fault, not the user's.
pub(crate) fn corrupt_or_db(e: rusqlite::Error) -> AppError {
    match e {
        rusqlite::Error::FromSqlConversionFailure(..) => {
            AppError::new(ErrorCode::Internal, "Stored Task data is unreadable").with_details(e)
        }
        other => other.into(),
    }
}

/// Open, live Tasks of one List, in manual order.
pub fn open_in_list(conn: &Connection, list_id: &str) -> AppResult<Vec<Task>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_tasks
         WHERE list_id = ?1 AND state = 'open' AND deleted_at IS NULL
         ORDER BY sort_key, id"
    ))?;
    stmt.query_map([list_id], from_row)?
        .collect::<Result<_, _>>()
        .map_err(corrupt_or_db)
}

/// Open, live Tasks that belong to any List, in manual order.
pub fn open_in_lists(conn: &Connection) -> AppResult<Vec<Task>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_tasks
         WHERE list_id IS NOT NULL AND state = 'open' AND deleted_at IS NULL
         ORDER BY sort_key, id"
    ))?;
    stmt.query_map([], from_row)?
        .collect::<Result<_, _>>()
        .map_err(corrupt_or_db)
}

/// Live Task counts per List, `(list, open, all states)`; the `None` entry is the Inbox.
pub fn task_counts(conn: &Connection) -> AppResult<Vec<(Option<String>, u32, u32)>> {
    let mut stmt = conn.prepare(
        "SELECT list_id, COUNT(*) FILTER (WHERE state = 'open'), COUNT(*) FROM todo_tasks
         WHERE deleted_at IS NULL GROUP BY list_id",
    )?;
    Ok(stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<Result<_, _>>()?)
}

/// Every live Task of a List, whatever its state, in manual order.
pub fn in_list(conn: &Connection, list_id: &str) -> AppResult<Vec<Task>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_tasks
         WHERE list_id = ?1 AND deleted_at IS NULL ORDER BY sort_key, id"
    ))?;
    stmt.query_map([list_id], from_row)?
        .collect::<Result<_, _>>()
        .map_err(corrupt_or_db)
}

/// A Task whether or not it is deleted.
pub fn get_any(conn: &Connection, id: &str) -> AppResult<Option<Task>> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM todo_tasks WHERE id = ?1"),
        [id],
        from_row,
    )
    .optional()
    .map_err(corrupt_or_db)
}

/// Every Task whether or not it is deleted, with its `deleted_at`: Tasks that repeat before
/// their occurrences, then by id.
pub fn every(conn: &Connection) -> AppResult<Vec<(Task, Option<i64>)>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS}, deleted_at FROM todo_tasks ORDER BY repeat_of IS NOT NULL, id"
    ))?;
    stmt.query_map([], |r| Ok((from_row(r)?, r.get(24)?)))?
        .collect::<Result<_, _>>()
        .map_err(corrupt_or_db)
}

/// Puts a Task in a List (none is the Inbox), and stamps `updated_at`.
pub fn update_list(conn: &Connection, t: &Task) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_tasks SET list_id = ?2, updated_at = ?3 WHERE id = ?1",
        params![t.id, t.list_id, t.updated_at],
    )?;
    Ok(())
}

/// Sets or clears `deleted_at` (soft delete and Undo).
pub fn set_deleted(
    conn: &Connection,
    id: &str,
    deleted_at: Option<i64>,
    now: i64,
) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_tasks SET deleted_at = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, deleted_at, now],
    )?;
    Ok(())
}

/// Writes the Due date and time and the Repeat, and stamps `updated_at`. The caller has already
/// settled the rules: without a date there is no Repeat.
pub fn update_when(conn: &Connection, t: &Task) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_tasks SET due_date = ?2, due_time = ?3, repeat_freq = ?4, repeat_every = ?5,
             repeat_days = ?6, repeat_mode = ?7, updated_at = ?8
         WHERE id = ?1",
        params![
            t.id,
            t.due_date,
            t.due_time,
            t.repeat_freq,
            t.repeat_every,
            t.repeat_days,
            t.repeat_mode,
            t.updated_at
        ],
    )?;
    Ok(())
}

/// Writes a repeating Task's notes (Checklist reset or put back) and Due date, and stamps
/// `updated_at`. The Repeat itself stays as it is.
pub fn update_notes_and_due(conn: &Connection, t: &Task) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_tasks SET notes = ?2, due_date = ?3, due_time = ?4, updated_at = ?5
         WHERE id = ?1",
        params![t.id, t.notes, t.due_date, t.due_time, t.updated_at],
    )?;
    Ok(())
}

/// Gives the Comments of one Task to another and stamps their `updated_at` (at least a
/// millisecond past what it was, so the move always reads as newer). Returns their ids (deleted
/// ones too: they come back with Undo).
pub fn move_comments(conn: &Connection, from: &str, to: &str, now: i64) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare("SELECT id FROM todo_comments WHERE task_id = ?1 ORDER BY id")?;
    let ids: Vec<String> = stmt
        .query_map([from], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    conn.execute(
        "UPDATE todo_comments SET task_id = ?2, updated_at = MAX(?3, updated_at + 1)
         WHERE task_id = ?1",
        params![from, to, now],
    )?;
    Ok(ids)
}

/// The newest done occurrence copy of a repeating Task, if any is left.
pub fn latest_occurrence(conn: &Connection, task_id: &str) -> AppResult<Option<Task>> {
    conn.query_row(
        &format!(
            "SELECT {COLUMNS} FROM todo_tasks
             WHERE repeat_of = ?1 AND state = 'done' AND deleted_at IS NULL
             ORDER BY closed_at DESC, due_date DESC, id DESC LIMIT 1"
        ),
        [task_id],
        from_row,
    )
    .optional()
    .map_err(corrupt_or_db)
}

/// The days on which something was done or marked Won't do, newest first, strictly before `before` (a local day,
/// `YYYY-MM-DD`) when given. Days are the device's: closing times are UTC, shifted by the offset.
pub fn done_days(
    conn: &Connection,
    before: Option<&str>,
    offset_min: i32,
    limit: u32,
) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT date((closed_at + ?1 * 60000) / 1000, 'unixepoch') FROM todo_tasks
         WHERE state IN ('done', 'wont') AND closed_at IS NOT NULL AND deleted_at IS NULL
           AND (?2 IS NULL OR date((closed_at + ?1 * 60000) / 1000, 'unixepoch') < ?2)
         ORDER BY 1 DESC LIMIT ?3",
    )?;
    Ok(stmt
        .query_map(params![offset_min, before, limit], |r| r.get(0))?
        .collect::<Result<_, _>>()?)
}

/// Live Tasks done or marked Won't do in the UTC millisecond range `[start, end)`, newest first.
pub fn done_between_newest_first(conn: &Connection, start: i64, end: i64) -> AppResult<Vec<Task>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_tasks
         WHERE state IN ('done', 'wont') AND closed_at >= ?1 AND closed_at < ?2 AND deleted_at IS NULL
         ORDER BY closed_at DESC, sort_key DESC, id DESC"
    ))?;
    stmt.query_map([start, end], from_row)?
        .collect::<Result<_, _>>()
        .map_err(corrupt_or_db)
}

/// Open, live Tasks that have a Due date, by date then manual order. The views regroup them.
pub fn open_dated(conn: &Connection) -> AppResult<Vec<Task>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_tasks
         WHERE due_date IS NOT NULL AND state = 'open' AND deleted_at IS NULL
         ORDER BY due_date, sort_key, id"
    ))?;
    stmt.query_map([], from_row)?
        .collect::<Result<_, _>>()
        .map_err(corrupt_or_db)
}

/// Open, live Task counts `(due before today, due today)`.
pub fn due_counts(conn: &Connection, today: &str) -> AppResult<(u32, u32)> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FILTER (WHERE due_date < ?1), COUNT(*) FILTER (WHERE due_date = ?1)
         FROM todo_tasks
         WHERE due_date IS NOT NULL AND state = 'open' AND deleted_at IS NULL",
        [today],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?)
}

/// Open, live Tasks due before `today`.
pub fn overdue(conn: &Connection, today: &str) -> AppResult<Vec<Task>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_tasks
         WHERE due_date < ?1 AND state = 'open' AND deleted_at IS NULL
         ORDER BY due_date, sort_key, id"
    ))?;
    stmt.query_map([today], from_row)?
        .collect::<Result<_, _>>()
        .map_err(corrupt_or_db)
}

/// Live Tasks done in the UTC millisecond range `[start, end)`, earliest first. Won't do does not
/// count as done.
pub fn done_between(conn: &Connection, start: i64, end: i64) -> AppResult<Vec<Task>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_tasks
         WHERE state = 'done' AND closed_at >= ?1 AND closed_at < ?2 AND deleted_at IS NULL
         ORDER BY closed_at, sort_key, id"
    ))?;
    stmt.query_map([start, end], from_row)?
        .collect::<Result<_, _>>()
        .map_err(corrupt_or_db)
}

/// How many open, live Tasks are due on each date in `[from, to]`, leaving out `exclude`.
pub fn day_counts(
    conn: &Connection,
    from: &str,
    to: &str,
    exclude: Option<&str>,
) -> AppResult<Vec<(String, u32)>> {
    let mut stmt = conn.prepare(
        "SELECT due_date, COUNT(*) FROM todo_tasks
         WHERE due_date BETWEEN ?1 AND ?2 AND state = 'open' AND deleted_at IS NULL
           AND (?3 IS NULL OR id <> ?3)
         GROUP BY due_date ORDER BY due_date",
    )?;
    Ok(stmt
        .query_map(params![from, to, exclude], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?)
}

/// How many live Comments a Task has.
pub fn count_comments(conn: &Connection, task_id: &str) -> AppResult<u32> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM todo_comments WHERE task_id = ?1 AND deleted_at IS NULL",
        [task_id],
        |r| r.get(0),
    )?)
}

/// Writes the title and notes, and stamps `updated_at`.
pub fn update_text(conn: &Connection, t: &Task) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_tasks SET title = ?2, notes = ?3, updated_at = ?4 WHERE id = ?1",
        params![t.id, t.title, t.notes, t.updated_at],
    )?;
    Ok(())
}

/// Writes the Priority, and stamps `updated_at`.
pub fn update_priority(conn: &Connection, t: &Task) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_tasks SET priority = ?2, updated_at = ?3 WHERE id = ?1",
        params![t.id, t.priority, t.updated_at],
    )?;
    Ok(())
}

/// Writes everything Quick edit can change at once: title, List, When, Repeat, Priority and the
/// record of what was understood, and stamps `updated_at`.
pub fn update_quick(conn: &Connection, t: &Task) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_tasks SET title = ?2, list_id = ?3, due_date = ?4, due_time = ?5,
             repeat_freq = ?6, repeat_every = ?7, repeat_days = ?8, repeat_mode = ?9,
             priority = ?10, understood = ?11, updated_at = ?12
         WHERE id = ?1",
        params![
            t.id,
            t.title,
            t.list_id,
            t.due_date,
            t.due_time,
            t.repeat_freq,
            t.repeat_every,
            t.repeat_days,
            t.repeat_mode,
            t.priority,
            t.understood,
            t.updated_at
        ],
    )?;
    Ok(())
}

/// The greatest sort key below `key`, deleted Tasks included: the neighbour a move goes after.
pub fn key_before(conn: &Connection, key: &str) -> AppResult<Option<String>> {
    Ok(conn.query_row(
        "SELECT MAX(sort_key) FROM todo_tasks WHERE sort_key < ?1",
        [key],
        |r| r.get(0),
    )?)
}

/// The least sort key above `key`, deleted Tasks included: the neighbour a move goes before.
pub fn key_following(conn: &Connection, key: &str) -> AppResult<Option<String>> {
    Ok(conn.query_row(
        "SELECT MIN(sort_key) FROM todo_tasks WHERE sort_key > ?1",
        [key],
        |r| r.get(0),
    )?)
}

/// Writes the sort key, and stamps `updated_at`.
pub fn update_sort_key(conn: &Connection, t: &Task) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_tasks SET sort_key = ?2, updated_at = ?3 WHERE id = ?1",
        params![t.id, t.sort_key, t.updated_at],
    )?;
    Ok(())
}

/// Which closing times to read; a day is `[start, end)` in UTC milliseconds.
#[derive(Debug, Clone, Copy)]
pub enum ClosedWhen {
    /// Whenever.
    Ever,
    /// On that day.
    In(i64, i64),
    /// On any other day.
    Outside(i64, i64),
}

/// Live Tasks of one List (`None`: with no List) that were done or marked Won't do in `when`,
/// newest first, at most `limit` of them.
pub fn closed_in_list(
    conn: &Connection,
    list_id: Option<&str>,
    when: ClosedWhen,
    limit: Option<usize>,
) -> AppResult<Vec<Task>> {
    let (within, start, end) = match when {
        ClosedWhen::Ever => ("?3 IS NULL AND ?4 IS NULL", None, None),
        ClosedWhen::In(a, b) => ("closed_at >= ?3 AND closed_at < ?4", Some(a), Some(b)),
        ClosedWhen::Outside(a, b) => ("(closed_at < ?3 OR closed_at >= ?4)", Some(a), Some(b)),
    };
    // `state <> 'open'` lets the closed Tasks' index serve the order, so a limit stops early.
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_tasks
         WHERE list_id IS ?1 AND state <> 'open' AND state IN ('done', 'wont')
           AND closed_at IS NOT NULL AND deleted_at IS NULL AND {within}
         ORDER BY closed_at DESC, sort_key DESC, id DESC
         LIMIT ?2"
    ))?;
    // A negative limit is SQLite's "no limit".
    let limit = limit.map_or(-1, |n| i64::try_from(n).unwrap_or(i64::MAX));
    stmt.query_map(rusqlite::params![list_id, limit, start, end], from_row)?
        .collect::<Result<_, _>>()
        .map_err(corrupt_or_db)
}

/// Writes the named columns of a Task, whatever its state or deletion (applying values received
/// from another device). The names are the caller's own constants, never user input.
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
            "UPDATE todo_tasks SET {} WHERE id = ?1",
            assignments.join(", ")
        ),
        values.as_slice(),
    )?;
    Ok(())
}

/// Inserts a Task received from another device with only what it must have; the rest of what
/// it sent is written by `update_columns`. It starts deleted (hidden) until its `deleted_at`
/// has been applied, so a half-built Task is never visible.
pub fn insert_remote(
    conn: &Connection,
    id: &str,
    title: &str,
    sort_key: &str,
    created_at: i64,
    now: i64,
) -> AppResult<()> {
    conn.execute(
        "INSERT INTO todo_tasks(id, title, sort_key, created_at, updated_at, deleted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![id, title, sort_key, created_at, now],
    )?;
    Ok(())
}

/// A Task's `deleted_at`, `None` when it is live or not there.
pub fn deleted_at(conn: &Connection, id: &str) -> AppResult<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT deleted_at FROM todo_tasks WHERE id = ?1",
            [id],
            |r| r.get(0),
        )
        .optional()?
        .flatten())
}

/// Live Tasks whose newest choice of List (the latest change-log record that set it, by clock)
/// is `list_id`, with the List each is in now: `(task id, column)`. The log is the same on every
/// device once synced, so is the answer.
pub fn chosen_list_is(
    conn: &Connection,
    list_id: &str,
) -> AppResult<Vec<(String, Option<String>)>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.list_id FROM todo_tasks t
         JOIN (
             SELECT entity_id,
                    CASE WHEN fields IS NULL THEN json_extract(snapshot, '$.list_id')
                         ELSE json_extract(fields, '$.list_id') END AS chosen,
                    ROW_NUMBER() OVER (
                        PARTITION BY entity_id
                        ORDER BY hlc_ms DESC, hlc_counter DESC, origin_device DESC,
                                 origin_seq DESC) AS newest
             FROM change_log
             WHERE entity = ?2
               AND (fields IS NULL
                    OR EXISTS (SELECT 1 FROM json_each(change_log.fields) WHERE key = 'list_id'))
         ) c ON c.entity_id = t.id AND c.newest = 1
         WHERE t.deleted_at IS NULL AND c.chosen = ?1",
    )?;
    stmt.query_map(params![list_id, crate::service::ENTITY], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })?
    .collect::<Result<_, _>>()
    .map_err(corrupt_or_db)
}

/// The live direct Sub-tasks of a Task, in manual order.
pub fn children(conn: &Connection, id: &str) -> AppResult<Vec<Task>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_tasks
         WHERE parent_id = ?1 AND deleted_at IS NULL ORDER BY sort_key, id"
    ))?;
    stmt.query_map([id], from_row)?
        .collect::<Result<_, _>>()
        .map_err(corrupt_or_db)
}

/// The place in the tree of every live Task, and of `also` (a Task being deleted or undone is
/// still the root of its walk).
fn live_links(conn: &Connection, also: &str) -> AppResult<Vec<Link>> {
    let mut stmt = conn.prepare(
        "SELECT id, parent_id, list_id, sort_key, state = 'open' FROM todo_tasks
         WHERE deleted_at IS NULL OR id = ?1",
    )?;
    stmt.query_map([also], link_row)?
        .collect::<Result<_, _>>()
        .map_err(Into::into)
}

fn link_row(r: &Row<'_>) -> rusqlite::Result<Link> {
    Ok(Link {
        id: r.get(0)?,
        parent_id: r.get(1)?,
        list_id: r.get(2)?,
        sort_key: r.get(3)?,
        open: r.get(4)?,
    })
}

/// The Tasks `ids` names, in that order (a missing one is skipped).
fn tasks_in_order(conn: &Connection, ids: &[String]) -> AppResult<Vec<Task>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let json = serde_json::to_string(ids).unwrap_or_else(|_| "[]".to_owned());
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_tasks WHERE id IN (SELECT value FROM json_each(?1))"
    ))?;
    let mut found: std::collections::HashMap<String, Task> = stmt
        .query_map([json], from_row)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(corrupt_or_db)?
        .into_iter()
        .map(|t| (t.id.clone(), t))
        .collect();
    Ok(ids.iter().filter_map(|id| found.remove(id)).collect())
}

/// Every live Sub-task below a Task, at any depth, parents before their children (so a caller
/// writing them one by one meets each parent first). Only links that `tree::valid_parents` keeps
/// count (the sync conflict rule): a Task whose stored parent is in a cycle, deleted or in
/// another List is top level, so it is not below anything and a cascade never reaches it.
pub fn descendants(conn: &Connection, id: &str) -> AppResult<Vec<Task>> {
    walk_below(conn, id, true)
}

/// [`descendants`] without the same-List rule: for moving a Task, whose own List has just
/// changed and whose tree is about to follow it. Cycles and deleted parents still cut a link, and
/// a Sub-task left in another List by a conflict is brought along, which settles it.
pub fn descendants_across_lists(conn: &Connection, id: &str) -> AppResult<Vec<Task>> {
    walk_below(conn, id, false)
}

fn walk_below(conn: &Connection, id: &str, same_list: bool) -> AppResult<Vec<Task>> {
    let mut links = live_links(conn, id)?;
    if !same_list {
        for link in &mut links {
            link.list_id = None;
        }
    }
    let ids: Vec<String> = tree::below(&links, &[id], |_| true)
        .into_iter()
        .flatten()
        .map(|i| links[i].id.clone())
        .collect();
    tasks_in_order(conn, &ids)
}

/// The ids of every Sub-task below a Task that was deleted together with it (the same
/// `deleted_at` stamp), deleted ones only: what Undo of a delete brings back. The same valid
/// links as [`descendants`] (cycles and missing parents cut them), among the Tasks deleted at
/// that stamp.
pub fn deleted_together(conn: &Connection, id: &str, stamp: i64) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT id, parent_id, list_id, sort_key, state = 'open' FROM todo_tasks
         WHERE deleted_at = ?1 OR id = ?2",
    )?;
    let mut links: Vec<Link> = stmt
        .query_map(params![stamp, id], link_row)?
        .collect::<Result<_, _>>()?;
    // The tree comes back into the root's List whatever List each row was left in (a List
    // deleted meanwhile moves the Tasks it held, deleted or not), so Lists play no part here.
    for link in &mut links {
        link.list_id = None;
    }
    Ok(tree::below(&links, &[id], |_| true)
        .into_iter()
        .flatten()
        .map(|i| links[i].id.clone())
        .collect())
}

/// The live Tasks above a Task, nearest first, along links that `tree::valid_parents` keeps:
/// it stops at a parent that is missing, deleted or in another List, and a Task in a cycle has
/// no ancestors.
pub fn ancestors(conn: &Connection, id: &str) -> AppResult<Vec<Task>> {
    let links = live_links(conn, id)?;
    let parent = tree::valid_parents(
        links
            .iter()
            .map(|l| (l.id.as_str(), l.parent_id.as_deref(), l.list_id.as_deref())),
    );
    let mut ids = Vec::new();
    let mut at = links
        .iter()
        .position(|l| l.id == id)
        .and_then(|i| parent[i]);
    while let Some(i) = at {
        ids.push(links[i].id.clone());
        at = parent[i];
    }
    tasks_in_order(conn, &ids)
}

/// The closed (done or Won't do) live Tasks that hang below `open`, at any depth through other
/// closed ones: Done Sub-tasks stay in the tree under an open parent, struck through. Valid links
/// only, as [`descendants`].
pub fn closed_under(conn: &Connection, open: &[Task]) -> AppResult<Vec<Task>> {
    let links: Vec<Link> = {
        let mut stmt = conn.prepare(
            "SELECT id, parent_id, list_id, sort_key, state = 'open' FROM todo_tasks
             WHERE deleted_at IS NULL",
        )?;
        stmt.query_map([], link_row)?.collect::<Result<_, _>>()?
    };
    let roots: Vec<&str> = open.iter().map(|t| t.id.as_str()).collect();
    let ids: Vec<String> = tree::below(&links, &roots, |l| !l.open)
        .into_iter()
        .flatten()
        .map(|i| links[i].id.clone())
        .collect();
    tasks_in_order(conn, &ids)
}

/// Sets or clears the parent, and stamps `updated_at`.
pub fn update_parent(conn: &Connection, t: &Task) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_tasks SET parent_id = ?2, updated_at = ?3 WHERE id = ?1",
        params![t.id, t.parent_id, t.updated_at],
    )?;
    Ok(())
}

/// Writes whether a Task's Sub-tasks are folded away, and stamps `updated_at`.
pub fn update_collapsed(conn: &Connection, t: &Task) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_tasks SET collapsed = ?2, updated_at = ?3 WHERE id = ?1",
        params![t.id, t.collapsed, t.updated_at],
    )?;
    Ok(())
}
