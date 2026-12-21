//! A repeating parent and its Sub-tasks: the roll to the next occurrence, a skip's reset, and the
//! Undo of both.

use mnemora_core::changelog::{self, ChangeOp};
use mnemora_core::error::AppResult;
use rusqlite::Connection;

use crate::repeat::occurrence_id;
use crate::repo;
use crate::service::{ENTITY, record, record_at};
use crate::task::{Task, TaskState};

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
