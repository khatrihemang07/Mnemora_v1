//! Sub-tasks (ADR 0029): the rules that tie a Task to its parent and its descendants. Every
//! function here runs inside the caller's transaction (it takes a `&Connection` that is one) or
//! opens its own (the public ones), and records a change-log record per Task it writes. Task
//! text never reaches a log line.

use mnemora_core::changelog::{self, ChangeOp};
use mnemora_core::error::AppResult;
use mnemora_core::util::now_ms;
use rusqlite::Connection;
use serde::Serialize;
use specta::Type;

use crate::error::TodoError;
use crate::reorder::place_key;
use crate::repeat::occurrence_id;
use crate::service::{ENTITY, record, record_at, reopen_in};
use crate::task::{Task, TaskState};
use crate::{list_repo, repo};

/// What a Task's Sub-tasks come to: what the delete confirm names, and whether closing takes
/// others along.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
pub struct TreeCounts {
    /// Every live Sub-task below it, at any depth.
    pub descendants: u32,
    /// How many of those are open.
    pub open: u32,
}

/// How many Sub-tasks a Task has below it, and how many are still open.
pub fn tree_counts(conn: &Connection, id: &str) -> AppResult<TreeCounts> {
    let below = repo::descendants(conn, id)?;
    let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    Ok(TreeCounts {
        descendants: count(below.len()),
        open: count(below.iter().filter(|t| t.state == TaskState::Open).count()),
    })
}

/// A Task's direct Sub-tasks in manual order, each with its own counts: what the Task sheet lists.
/// Closed ones are included (they show struck through).
pub fn children(conn: &Connection, id: &str) -> AppResult<Vec<Task>> {
    repo::get(conn, id)?.ok_or(TodoError::TaskNotFound)?;
    repo::children(conn, id)
}

/// The time a cascade stamps its closings with: `now`, moved on a millisecond at a time while any
/// Sub-task below `id` already closed at that very time. Undo of a cascade, and the Activity row
/// that folds the children into their parent, tell the Sub-tasks that closed with a Task by this
/// time, so a Sub-task ticked on its own must never share it.
pub fn cascade_stamp(conn: &Connection, id: &str, now: i64) -> AppResult<i64> {
    free_stamp(conn, id, now, "closed_at")
}

/// The same for a delete: Undo restores what was deleted with the Task by its `deleted_at`, so a
/// Sub-task deleted earlier on its own (deleted rows included) must not share it.
pub(crate) fn delete_stamp(conn: &Connection, id: &str, now: i64) -> AppResult<i64> {
    free_stamp(conn, id, now, "deleted_at")
}

fn free_stamp(conn: &Connection, id: &str, mut stamp: i64, column: &str) -> AppResult<i64> {
    // `column` is one of two fixed names above, never user input.
    let mut stmt = conn.prepare(&format!(
        "WITH RECURSIVE d(id) AS (
             SELECT id FROM todo_tasks WHERE parent_id = ?1
             UNION
             SELECT t.id FROM todo_tasks t JOIN d ON t.parent_id = d.id
         )
         SELECT 1 FROM todo_tasks WHERE id IN (SELECT id FROM d) AND {column} = ?2 LIMIT 1"
    ))?;
    while stmt.exists(rusqlite::params![id, stamp])? {
        stamp += 1;
    }
    Ok(stamp)
}

/// Closes every open Sub-task below a Task as `state` (done or Won't do), all stamped `now`: what
/// ticking or Won't-do on a parent takes along. Returns how many it closed. A Sub-task that
/// repeats is closed plainly too: the parent's tick is the decision.
pub(crate) fn close_open_descendants(
    conn: &Connection,
    id: &str,
    state: TaskState,
    now: i64,
) -> AppResult<u32> {
    let mut closed = 0;
    for mut task in repo::descendants(conn, id)? {
        if task.state != TaskState::Open {
            continue;
        }
        task.state = state;
        task.closed_at = Some(now);
        task.updated_at = now;
        repo::update_state(conn, &task)?;
        record(conn, &task, ChangeOp::Tick)?;
        closed += 1;
    }
    Ok(closed)
}

/// Reopens the closed Tasks above a Task: bringing a Sub-task back brings its ancestors back.
pub(crate) fn reopen_ancestors(conn: &Connection, id: &str, now: i64) -> AppResult<()> {
    for mut task in repo::ancestors(conn, id)? {
        if task.state == TaskState::Open {
            continue;
        }
        task.state = TaskState::Open;
        task.closed_at = None;
        task.updated_at = now;
        repo::update_state(conn, &task)?;
        record(conn, &task, ChangeOp::Tick)?;
    }
    Ok(())
}

/// Reopens the Sub-tasks that were closed together with a Task (the same close time), and not
/// the ones closed before: the Undo of a cascade. `closed_at` is the parent's close time.
pub(crate) fn reopen_closed_with(
    conn: &Connection,
    id: &str,
    closed_at: i64,
    now: i64,
) -> AppResult<u32> {
    let mut reopened = 0;
    for mut task in repo::descendants(conn, id)? {
        if task.state == TaskState::Open || task.closed_at != Some(closed_at) {
            continue;
        }
        task.state = TaskState::Open;
        task.closed_at = None;
        task.updated_at = now;
        repo::update_state(conn, &task)?;
        record(conn, &task, ChangeOp::Tick)?;
        reopened += 1;
    }
    Ok(reopened)
}

/// Undoes a cascade: reopens a closed Task and the Sub-tasks that were closed with it. Reopening
/// the parent on its own (`reopen_task`) leaves them closed.
pub fn reopen_cascade(conn: &mut Connection, id: &str) -> AppResult<Task> {
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let task = repo::get(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
    if task.state == TaskState::Open {
        return Err(TodoError::Validation("That Task is already open").into());
    }
    let (closed_at, now) = (task.closed_at, now_ms());
    let reopened = reopen_in(&tx, task)?;
    if let (Some(closed_at), None) = (closed_at, &reopened.repeat_of) {
        reopen_closed_with(&tx, id, closed_at, now)?;
    }
    tx.commit()?;
    Ok(reopened)
}

/// Whether a Task has a live parent: then it has no List of its own.
pub(crate) fn has_live_parent(conn: &Connection, task: &Task) -> AppResult<bool> {
    Ok(match task.parent_id.as_deref() {
        Some(parent) => repo::get(conn, parent)?.is_some(),
        None => false,
    })
}

/// Refuses a List change on a Sub-task: it follows its parent.
pub(crate) fn check_list_change(conn: &Connection, task: &Task) -> AppResult<()> {
    if has_live_parent(conn, task)? {
        return Err(TodoError::Validation("A Sub-task stays in its parent's List").into());
    }
    Ok(())
}

/// Gives every Sub-task below `root` the List `root` is in now (each change recorded as a
/// `move`): moving a parent moves its tree.
pub(crate) fn carry_list(conn: &Connection, root: &Task, now: i64) -> AppResult<()> {
    for mut task in repo::descendants_across_lists(conn, &root.id)? {
        if task.list_id == root.list_id {
            continue;
        }
        task.list_id.clone_from(&root.list_id);
        task.updated_at = now;
        repo::update_list(conn, &task)?;
        record_at(conn, &task, ChangeOp::Move, None)?;
    }
    Ok(())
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

/// A repeating parent's roll to its next occurrence (ADR 0010): its Sub-tasks are all closed by
/// now (ticked, or closed with it). Each gets a done copy in the occurrence's tree, so the record
/// keeps what was ticked; then the live Sub-tasks go back to open for the next occurrence.
///
/// A copy has a derived id (the same on every device, and the same when the occurrence is
/// completed again after a rewind), `repeat_of` pointing at its Sub-task and the state and close
/// time the Sub-task had; its parent is the copy of the Sub-task's parent, the occurrence for a
/// direct child.
pub(crate) fn roll_below(
    conn: &Connection,
    parent: &Task,
    occurrence: &Task,
    due: &str,
    now: i64,
) -> AppResult<()> {
    let mut copy_of = std::collections::HashMap::from([(parent.id.clone(), occurrence.id.clone())]);
    for mut task in repo::descendants(conn, &parent.id)? {
        let id = occurrence_id(&task.id, due);
        let copy_parent = task
            .parent_id
            .as_ref()
            .and_then(|p| copy_of.get(p))
            .cloned();
        let copy = Task {
            id: id.clone(),
            repeat_freq: None,
            repeat_every: None,
            repeat_days: None,
            repeat_mode: None,
            repeat_of: Some(task.id.clone()),
            understood: None,
            parent_id: copy_parent,
            collapsed: false,
            created_at: now,
            updated_at: now,
            ..task.clone()
        };
        let reused = repo::upsert_occurrence(conn, &copy)?;
        let stored = repo::get(conn, &id)?.unwrap_or(copy);
        record(
            conn,
            &stored,
            if reused {
                ChangeOp::Restore
            } else {
                ChangeOp::Create
            },
        )?;
        copy_of.insert(task.id.clone(), id);
        if task.state != TaskState::Open {
            task.state = TaskState::Open;
            task.closed_at = None;
            task.updated_at = now;
            repo::update_state(conn, &task)?;
            record(conn, &task, ChangeOp::Tick)?;
        }
    }
    Ok(())
}

/// Reopens the Sub-tasks of a repeating Task that is skipped ("Won't do" on one means not this
/// time): the next date starts them fresh, as completing does, but nothing is recorded as done.
pub(crate) fn reset_below(conn: &Connection, id: &str, now: i64) -> AppResult<()> {
    for mut task in repo::descendants(conn, id)? {
        if task.state == TaskState::Open {
            continue;
        }
        task.state = TaskState::Open;
        task.closed_at = None;
        task.updated_at = now;
        repo::update_state(conn, &task)?;
        record(conn, &task, ChangeOp::Tick)?;
    }
    Ok(())
}

/// Takes back a roll (reopening the latest occurrence): the done copies in the occurrence's tree
/// are deleted, and each live Sub-task goes back to what the copy held, except that one the roll
/// itself closed (the copy has the occurrence's close time) goes back to open.
pub(crate) fn unroll_below(conn: &Connection, occurrence: &Task, now: i64) -> AppResult<()> {
    for copy in repo::descendants(conn, &occurrence.id)? {
        if let Some(mut task) = copy
            .repeat_of
            .as_deref()
            .map(|id| repo::get(conn, id))
            .transpose()?
            .flatten()
        {
            let closed_by_roll = copy.closed_at == occurrence.closed_at;
            let (state, closed_at) = if closed_by_roll {
                (TaskState::Open, None)
            } else {
                (copy.state, copy.closed_at)
            };
            if task.state != state || task.closed_at != closed_at {
                task.state = state;
                task.closed_at = closed_at;
                task.updated_at = now;
                repo::update_state(conn, &task)?;
                record(conn, &task, ChangeOp::Tick)?;
            }
        }
        repo::set_deleted(conn, &copy.id, Some(now), now)?;
        record_at(conn, &copy, ChangeOp::Delete, Some(now))?;
    }
    Ok(())
}

/// Takes back a Skip's reset (the Undo of "Skip to ‹date›"): when the Task's newest record is a
/// skip, each Sub-task the skip reopened goes back to the state and close time it had before.
/// Anything else (a Task not just skipped) leaves its Sub-tasks alone.
pub(crate) fn unreset_below(conn: &Connection, task: &Task, now: i64) -> AppResult<()> {
    let log = changelog::read(conn, ENTITY, &task.id)?;
    let Some(skip) = log.last().filter(|r| {
        r.snapshot
            .get("skipped")
            .and_then(serde_json::Value::as_bool)
            == Some(true)
    }) else {
        return Ok(());
    };
    let stamp = skip
        .snapshot
        .get("updated_at")
        .and_then(serde_json::Value::as_i64);
    for mut sub in repo::descendants(conn, &task.id)? {
        if sub.state != TaskState::Open {
            continue;
        }
        let records = changelog::read(conn, ENTITY, &sub.id)?;
        let [.., before, last] = records.as_slice() else {
            continue;
        };
        if last.op != ChangeOp::Tick.as_str()
            || last
                .snapshot
                .get("updated_at")
                .and_then(serde_json::Value::as_i64)
                != stamp
        {
            continue;
        }
        let state = before
            .snapshot
            .get("state")
            .and_then(serde_json::Value::as_str)
            .and_then(TaskState::parse);
        let Some(state) = state.filter(|s| *s != TaskState::Open) else {
            continue;
        };
        sub.state = state;
        sub.closed_at = before
            .snapshot
            .get("closed_at")
            .and_then(serde_json::Value::as_i64);
        sub.updated_at = now;
        repo::update_state(conn, &sub)?;
        record(conn, &sub, ChangeOp::Tick)?;
    }
    Ok(())
}

/// Folds a Task's Sub-tasks away or shows them again. Synced: it is the same on every device.
pub fn set_collapsed(conn: &mut Connection, id: &str, collapsed: bool) -> AppResult<Task> {
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut task = repo::get(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
    if task.collapsed == collapsed {
        return Ok(task);
    }
    task.collapsed = collapsed;
    task.updated_at = now_ms();
    repo::update_collapsed(&tx, &task)?;
    record(&tx, &task, ChangeOp::Update)?;
    tx.commit()?;
    Ok(task)
}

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

/// The List a new Sub-task takes from its parent, and the parent itself: refuses a parent that
/// is missing or deleted.
pub(crate) fn parent_for_new(conn: &Connection, parent_id: &str) -> AppResult<Task> {
    let parent = repo::get(conn, parent_id)?.ok_or(TodoError::TaskNotFound)?;
    // A List that vanished is not one to put a new Task in.
    if let Some(list) = &parent.list_id {
        list_repo::get(conn, list)?.ok_or(TodoError::ListNotFound)?;
    }
    Ok(parent)
}
