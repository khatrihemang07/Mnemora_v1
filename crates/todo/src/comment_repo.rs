//! SQL for the Comments table. No rules here; see `comment_service.rs`.

use mnemora_core::error::AppResult;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::comment::Comment;

const COLUMNS: &str = "id, task_id, body, edited, created_at, updated_at";

fn from_row(r: &Row<'_>) -> rusqlite::Result<Comment> {
    Ok(Comment {
        id: r.get(0)?,
        task_id: r.get(1)?,
        body: r.get(2)?,
        edited: r.get(3)?,
        created_at: r.get(4)?,
        updated_at: r.get(5)?,
    })
}

pub fn insert(conn: &Connection, c: &Comment) -> AppResult<()> {
    conn.execute(
        "INSERT INTO todo_comments(id, task_id, body, edited, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            c.id,
            c.task_id,
            c.body,
            c.edited,
            c.created_at,
            c.updated_at
        ],
    )?;
    Ok(())
}

/// A live (not deleted) Comment.
pub fn get(conn: &Connection, id: &str) -> AppResult<Option<Comment>> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM todo_comments WHERE id = ?1 AND deleted_at IS NULL"),
            [id],
            from_row,
        )
        .optional()?)
}

/// A Comment whether or not it is deleted, with its `deleted_at`.
pub fn get_any(conn: &Connection, id: &str) -> AppResult<Option<(Comment, Option<i64>)>> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS}, deleted_at FROM todo_comments WHERE id = ?1"),
            [id],
            |r| Ok((from_row(r)?, r.get(6)?)),
        )
        .optional()?)
}

/// Every Comment whether or not it is deleted, with its `deleted_at`, by id.
pub fn every(conn: &Connection) -> AppResult<Vec<(Comment, Option<i64>)>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS}, deleted_at FROM todo_comments ORDER BY id"
    ))?;
    Ok(stmt
        .query_map([], |r| Ok((from_row(r)?, r.get(6)?)))?
        .collect::<Result<_, _>>()?)
}

/// The ids of every Comment on a Task, deleted ones too: what its Activity replays.
pub fn ids_for_task_any(conn: &Connection, task_id: &str) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare("SELECT id FROM todo_comments WHERE task_id = ?1 ORDER BY id")?;
    Ok(stmt
        .query_map([task_id], |r| r.get(0))?
        .collect::<Result<_, _>>()?)
}

/// A Task's live Comments, oldest first.
pub fn for_task(conn: &Connection, task_id: &str) -> AppResult<Vec<Comment>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM todo_comments
         WHERE task_id = ?1 AND deleted_at IS NULL ORDER BY created_at, id"
    ))?;
    Ok(stmt
        .query_map([task_id], from_row)?
        .collect::<Result<_, _>>()?)
}

/// Live Comments written in `[from, to)` (UTC milliseconds) on live Tasks, oldest first, each with
/// its Task's title. A done Task keeps its Comments; a deleted one drops them from here.
pub fn written_between(conn: &Connection, from: i64, to: i64) -> AppResult<Vec<(Comment, String)>> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.task_id, c.body, c.edited, c.created_at, c.updated_at, t.title
         FROM todo_comments c JOIN todo_tasks t ON t.id = c.task_id
         WHERE c.deleted_at IS NULL AND t.deleted_at IS NULL
           AND c.created_at >= ?1 AND c.created_at < ?2
         ORDER BY c.created_at, c.id",
    )?;
    Ok(stmt
        .query_map(params![from, to], |r| Ok((from_row(r)?, r.get(6)?)))?
        .collect::<Result<_, _>>()?)
}

/// The live Comments on a Task: how many, and when the newest was written (UTC milliseconds). None
/// when there are none, so a Task without Comments carries no hint.
pub fn hint(conn: &Connection, task_id: &str) -> AppResult<Option<(i64, i64)>> {
    let (count, newest): (i64, Option<i64>) = conn.query_row(
        "SELECT count(*), max(created_at) FROM todo_comments
         WHERE task_id = ?1 AND deleted_at IS NULL",
        [task_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(newest.filter(|_| count > 0).map(|at| (count, at)))
}

pub fn update_body(conn: &Connection, c: &Comment) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_comments SET body = ?2, edited = 1, updated_at = ?3 WHERE id = ?1",
        params![c.id, c.body, c.updated_at],
    )?;
    Ok(())
}

/// Sets or clears `deleted_at` (soft delete and Undo) and stamps `updated_at`, so a sync sees the
/// newer state. `edited` is its own flag: deleting and restoring never makes a Comment look edited.
pub fn set_deleted(
    conn: &Connection,
    id: &str,
    deleted_at: Option<i64>,
    now: i64,
) -> AppResult<()> {
    conn.execute(
        "UPDATE todo_comments SET deleted_at = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, deleted_at, now],
    )?;
    Ok(())
}

/// Writes the named columns of a Comment, whatever its deletion (applying values received from
/// another device). The names are the caller's own constants, never user input.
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
            "UPDATE todo_comments SET {} WHERE id = ?1",
            assignments.join(", ")
        ),
        values.as_slice(),
    )?;
    Ok(())
}
