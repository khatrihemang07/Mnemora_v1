//! Closing and reopening a parent with its Sub-tasks: the cascade, its stamp and its Undo.

use mnemora_core::changelog::ChangeOp;
use mnemora_core::error::AppResult;
use mnemora_core::util::now_ms;
use rusqlite::Connection;

use super::free_stamp;
use crate::error::TodoError;
use crate::repo;
use crate::service::{record, reopen_in};
use crate::task::{Task, TaskState};

/// The time a cascade stamps its closings with: `now`, moved on a millisecond at a time while any
/// Sub-task below `id` already closed at that very time. Undo of a cascade, and the Activity row
/// that folds the children into their parent, tell the Sub-tasks that closed with a Task by this
/// time, so a Sub-task ticked on its own must never share it.
pub fn cascade_stamp(conn: &Connection, id: &str, now: i64) -> AppResult<i64> {
    free_stamp(conn, id, now, "closed_at")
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
