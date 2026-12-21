//! Sub-tasks (ADR 0029): the rules that tie a Task to its parent and its descendants. Every
//! function here runs inside the caller's transaction (it takes a `&Connection` that is one) or
//! opens its own (the public ones), and records a change-log record per Task it writes. Task
//! text never reaches a log line.
//!
//! This file holds the shared pieces; `cascade`, `repeat`, `reparent` and `tree` hold the rules.

mod cascade;
mod reparent;
mod repeat;
mod tree;

pub use cascade::{cascade_stamp, reopen_cascade};
pub(crate) use cascade::{close_open_descendants, reopen_ancestors, reopen_closed_with};
pub use reparent::reparent_task;
pub(crate) use repeat::{reset_below, roll_below, unreset_below, unroll_below};
pub(crate) use tree::{delete_below, delete_stamp, restore_below};

use mnemora_core::changelog::ChangeOp;
use mnemora_core::error::AppResult;
use mnemora_core::util::now_ms;
use rusqlite::Connection;
use serde::Serialize;
use specta::Type;

use crate::error::TodoError;
use crate::service::{record, record_at};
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

pub(super) fn free_stamp(
    conn: &Connection,
    id: &str,
    mut stamp: i64,
    column: &str,
) -> AppResult<i64> {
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

#[cfg(test)]
mod tests {
    //! Only the close and delete stamps: the command layer cannot put two writes on one
    //! millisecond, so the arithmetic is tested here. The rules themselves run through the
    //! commands (`src-tauri/src/subtask_tests.rs`).

    use mnemora_core::db::{self, migrate};
    use mnemora_core::module::CoreModule;

    use super::*;
    use crate::when::LocalNow;
    use crate::{TodoModule, complete_task, create_task, delete_task};

    fn local() -> LocalNow {
        LocalNow {
            today: "2026-10-20".into(),
            now: "09:00".into(),
            offset_min: 0,
        }
    }

    fn sub(conn: &mut Connection, title: &str, parent: &str) -> String {
        let details = crate::task::NewTaskDetails {
            parent_id: Some(parent.to_owned()),
            ..crate::task::NewTaskDetails::default()
        };
        create_task(conn, title, None, None, Some(&details))
            .unwrap()
            .id
    }

    #[test]
    fn a_cascade_never_shares_its_close_time_with_a_sub_task_ticked_before_it() {
        // Undo of a cascade reopens what closed "with" the parent; a Sub-task the person ticked
        // themselves must never look like part of it, even in the same millisecond.
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &TodoModule], dir.path()).unwrap();
        let p = create_task(&mut conn, "P", None, None, None).unwrap().id;
        let mine = sub(&mut conn, "Mine", &p);
        let _open = sub(&mut conn, "Open", &p);
        complete_task(&mut conn, &mine, &local()).unwrap();
        let ticked = repo::get(&conn, &mine).unwrap().unwrap().closed_at.unwrap();
        assert_eq!(cascade_stamp(&conn, &p, ticked).unwrap(), ticked + 1);
        assert_eq!(cascade_stamp(&conn, &p, ticked + 5).unwrap(), ticked + 5);
        let gone = sub(&mut conn, "Gone", &p);
        delete_task(&mut conn, &gone).unwrap();
        let deleted_at: i64 = conn
            .query_row(
                "SELECT deleted_at FROM todo_tasks WHERE id = ?1",
                [&gone],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(delete_stamp(&conn, &p, deleted_at).unwrap(), deleted_at + 1);
    }
}
