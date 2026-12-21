//! Deleting a Task takes its Sub-tasks with it, and restoring brings back exactly those.

use mnemora_core::changelog::ChangeOp;
use mnemora_core::error::AppResult;
use rusqlite::Connection;

use super::free_stamp;
use crate::repo;
use crate::service::{record, record_at};
use crate::task::Task;

/// The same for a delete: Undo restores what was deleted with the Task by its `deleted_at`, so a
/// Sub-task deleted earlier on its own (deleted rows included) must not share it.
pub(crate) fn delete_stamp(conn: &Connection, id: &str, now: i64) -> AppResult<i64> {
    free_stamp(conn, id, now, "deleted_at")
}

/// Deletes a Task's Sub-tasks with it, all stamped `now`.
pub(crate) fn delete_below(conn: &Connection, id: &str, now: i64) -> AppResult<()> {
    let mut gone = Vec::new();
    for task in repo::descendants(conn, id)? {
        repo::set_deleted(conn, &task.id, Some(now), now)?;
        record_at(conn, &task, ChangeOp::Delete, Some(now))?;
        gone.push(task.id);
    }
    // Their files (notes and Comments) go with them.
    crate::attachments::delete_with_tasks(conn, &gone, now)?;
    Ok(())
}

/// Brings back the Sub-tasks that were deleted together with a Task (its delete's stamp), in the
/// List the Task is in now.
pub(crate) fn restore_below(conn: &Connection, root: &Task, stamp: i64, now: i64) -> AppResult<()> {
    let together = repo::deleted_together(conn, &root.id, stamp)?;
    crate::attachments::restore_with_tasks(conn, &together, stamp, now)?;
    for id in together {
        let Some(mut task) = repo::get_any(conn, &id)? else {
            continue;
        };
        repo::set_deleted(conn, &id, None, now)?;
        task.updated_at = now;
        if task.list_id != root.list_id {
            task.list_id.clone_from(&root.list_id);
            repo::update_list(conn, &task)?;
        }
        record(conn, &task, ChangeOp::Restore)?;
    }
    Ok(())
}
