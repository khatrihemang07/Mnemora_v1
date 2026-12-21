//! Drag-indent: putting a Task under another parent, or at top level, in one change.

use mnemora_core::changelog::ChangeOp;
use mnemora_core::error::AppResult;
use mnemora_core::util::now_ms;
use rusqlite::Connection;

use super::carry_list;
use crate::error::TodoError;
use crate::reorder::place_key;
use crate::repo;
use crate::service::record_at;
use crate::task::Task;

/// Puts a Task under a parent (or at top level with none) and between two neighbours of the
/// shared manual order, as one change: what dragging sideways while reordering does. `before` and
/// `after` are the Tasks directly above and below its new place, as `reorder_task` takes them.
/// The Task keeps its own Sub-tasks, and it and all of them take the new parent's List (a move
/// to top level keeps the List it is in). A Task cannot go under itself or one of its own
/// Sub-tasks. Records one change for the Task (`move` when its List changed, else `update`).
pub fn reparent_task(
    conn: &mut Connection,
    id: &str,
    parent_id: Option<&str>,
    before: Option<&str>,
    after: Option<&str>,
) -> AppResult<Task> {
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut task = repo::get(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
    let parent = match parent_id {
        Some(p) => Some(repo::get(&tx, p)?.ok_or(TodoError::TaskNotFound)?),
        None => None,
    };
    if let Some(parent) = &parent
        && (parent.id == task.id
            || repo::descendants(&tx, id)?
                .iter()
                .any(|d| d.id == parent.id))
    {
        return Err(TodoError::Validation(
            "A Task can't go under itself or one of its own Sub-tasks",
        )
        .into());
    }
    let neighbour = |n: Option<&str>| -> AppResult<Option<String>> {
        match n.filter(|n| *n != id) {
            None => Ok(None),
            Some(n) => Ok(Some(
                repo::get_any(&tx, n)?
                    .ok_or(TodoError::TaskNotFound)?
                    .sort_key,
            )),
        }
    };
    let (before_key, after_key) = (neighbour(before)?, neighbour(after)?);
    let mut changed = false;
    if let Some(key) = place_key(
        before_key.as_deref(),
        after_key.as_deref(),
        |k| repo::key_before(&tx, k),
        |k| repo::key_following(&tx, k),
    )? && key != task.sort_key
    {
        task.sort_key = key;
        changed = true;
    }
    let new_parent = parent.as_ref().map(|p| p.id.clone());
    let parent_changed = task.parent_id != new_parent;
    task.parent_id = new_parent;
    let list_changed = parent.as_ref().is_some_and(|p| p.list_id != task.list_id);
    if let Some(parent) = &parent {
        task.list_id.clone_from(&parent.list_id);
    }
    if !(changed || parent_changed || list_changed) {
        return Ok(task);
    }
    let now = now_ms();
    task.updated_at = now;
    if changed {
        repo::update_sort_key(&tx, &task)?;
    }
    if parent_changed {
        repo::update_parent(&tx, &task)?;
    }
    if list_changed {
        repo::update_list(&tx, &task)?;
    }
    record_at(
        &tx,
        &task,
        if list_changed {
            ChangeOp::Move
        } else {
            ChangeOp::Update
        },
        None,
    )?;
    if list_changed {
        carry_list(&tx, &task, now)?;
    }
    tx.commit()?;
    Ok(task)
}
