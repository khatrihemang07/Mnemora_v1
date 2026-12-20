//! Todo's side of Attachments (ADR 0030), through `mnemora_core::attach` only: a Task's notes
//! and its Comments carry files, and a Task's delete and Undo take them along.

use mnemora_core::attach::{self, StagedFile};
use mnemora_core::error::AppResult;
use rusqlite::Connection;

use crate::error::TodoError;
use crate::repo;

/// `stamp`, or the next free millisecond: not one any file of these Tasks (notes or Comments)
/// was removed at, so Undo of the delete cannot bring such a file back.
pub(crate) fn free_stamp(conn: &Connection, task_ids: &[String], mut stamp: i64) -> AppResult<i64> {
    let comments = comment_ids(conn, task_ids)?;
    loop {
        let next = attach::free_stamp(conn, attach::TASK_NOTES, task_ids, stamp)?;
        let next = attach::free_stamp(conn, attach::COMMENT, &comments, next)?;
        if next == stamp {
            return Ok(stamp);
        }
        stamp = next;
    }
}

/// Soft-deletes the files of Tasks being deleted together (their notes' and their Comments'),
/// stamped as the Tasks are. A no-op with no Attachments Module or no files.
pub(crate) fn delete_with_tasks(
    conn: &Connection,
    task_ids: &[String],
    stamp: i64,
) -> AppResult<()> {
    attach::delete_owned(conn, attach::TASK_NOTES, task_ids, stamp)?;
    attach::delete_owned(conn, attach::COMMENT, &comment_ids(conn, task_ids)?, stamp)
}

/// Brings back the files that [`delete_with_tasks`] deleted with `stamp`.
pub(crate) fn restore_with_tasks(
    conn: &Connection,
    task_ids: &[String],
    stamp: i64,
    now: i64,
) -> AppResult<()> {
    attach::restore_owned(conn, attach::TASK_NOTES, task_ids, stamp, now)?;
    attach::restore_owned(
        conn,
        attach::COMMENT,
        &comment_ids(conn, task_ids)?,
        stamp,
        now,
    )
}

/// Every Comment of the Tasks, deleted ones too (a Comment deleted earlier has its files at
/// another stamp, so the stamp keeps it apart).
fn comment_ids(conn: &Connection, task_ids: &[String]) -> AppResult<Vec<String>> {
    if attach::hooks().is_none() || task_ids.is_empty() {
        return Ok(Vec::new());
    }
    let ids = serde_json::to_string(task_ids).unwrap_or_else(|_| "[]".to_owned());
    let mut stmt = conn.prepare(
        "SELECT id FROM todo_comments WHERE task_id IN (SELECT value FROM json_each(?1))",
    )?;
    Ok(stmt
        .query_map([ids], |r| r.get(0))?
        .collect::<Result<_, _>>()?)
}

/// Attaches staged files to a Task's notes and removes some, in one transaction.
pub fn change_notes_files(
    conn: &mut Connection,
    task_id: &str,
    add: &[StagedFile],
    remove: &[String],
) -> AppResult<()> {
    let tx = mnemora_core::db::Scope::begin(conn)?;
    repo::get(&tx, task_id)?.ok_or(TodoError::TaskNotFound)?;
    attach::remove(&tx, attach::TASK_NOTES, task_id, remove)?;
    attach::attach(&tx, attach::TASK_NOTES, task_id, task_id, add)?;
    tx.commit()?;
    Ok(())
}
