//! Editing a Task: its text, Priority, Won't do, deleting and bringing it back.
//! Rules, persistence and change-log records in one transaction.
//! Task and Comment text must never reach a log line.

use mnemora_core::changelog::ChangeOp;
use mnemora_core::error::AppResult;
use mnemora_core::util::now_ms;
use rusqlite::Connection;

use crate::attachments;
use crate::error::TodoError;
use crate::list_repo;
use crate::repeat::{rule_of, skip_task};
use crate::service::{record, record_at, record_session};
use crate::task::{Task, TaskState, validate_notes, validate_priority, validate_title};
use crate::when::LocalNow;
use crate::{repo, subtask};

/// One Task, in any state.
pub fn task(conn: &Connection, id: &str) -> AppResult<Task> {
    Ok(repo::get(conn, id)?.ok_or(TodoError::TaskNotFound)?)
}

/// The id of the live List called `name` (case and accents ignored), or none for the Inbox or a
/// name no List has.
pub fn list_named(conn: &Connection, name: &str) -> AppResult<Option<String>> {
    if name.trim().eq_ignore_ascii_case("inbox") {
        return Ok(None);
    }
    Ok(list_repo::all(conn)?
        .into_iter()
        .find(|l| crate::list::name_key(&l.name) == crate::list::name_key(name))
        .map(|l| l.id))
}

/// Gives a Task another Due date, keeping its time and its Repeat.
pub fn reschedule_to(
    conn: &mut Connection,
    id: &str,
    date: &str,
    local: &LocalNow,
) -> AppResult<Task> {
    let before = task(conn, id)?;
    let rule = rule_of(&before)?.map(crate::recurrence::Rule::to_wire);
    crate::schedule::set_when(
        conn,
        id,
        Some(date),
        before.due_time.as_deref(),
        rule.as_ref(),
        local,
    )
}

/// Adds a Checklist step to the end of a Task's notes, as the sheet's add-step does.
pub fn add_checklist_step(
    conn: &mut Connection,
    id: &str,
    step: &str,
    session_id: &str,
) -> AppResult<Task> {
    let before = task(conn, id)?;
    let notes = crate::steps::add_step(&before.notes, step);
    update_task(conn, id, &before.title, &notes, session_id)
}

/// Replaces a Task's title and notes: the Task sheet's autosave. Every save of one opening of the
/// sheet carries the same `session_id`, so the change log keeps one record for all of them. The
/// same text changes and records nothing.
pub fn update_task(
    conn: &mut Connection,
    id: &str,
    title: &str,
    notes: &str,
    session_id: &str,
) -> AppResult<Task> {
    let title = validate_title(title)?;
    validate_notes(notes)?;
    if session_id.trim().is_empty() {
        return Err(TodoError::Validation("An editing session needs an id").into());
    }
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut task = repo::get(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
    if task.title == title && task.notes == notes {
        return Ok(task);
    }
    title.clone_into(&mut task.title);
    notes.clone_into(&mut task.notes);
    task.updated_at = now_ms();
    repo::update_text(&tx, &task)?;
    record_session(&tx, &task, ChangeOp::Update, session_id)?;
    tx.commit()?;
    Ok(task)
}

/// Sets an open Task's Priority, 1 (highest) to 4 (none). The same Priority changes nothing.
pub fn set_priority(conn: &mut Connection, id: &str, priority: u32) -> AppResult<Task> {
    let priority = validate_priority(priority)?;
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut task = repo::get(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
    if task.state != TaskState::Open {
        return Err(TodoError::Validation("That Task is already closed").into());
    }
    if task.priority == priority {
        return Ok(task);
    }
    task.priority = priority;
    task.updated_at = now_ms();
    repo::update_priority(&tx, &task)?;
    record(&tx, &task, ChangeOp::Update)?;
    tx.commit()?;
    Ok(task)
}

/// Marks an open Task Won't do, now: it joins Done but never counts as done. A repeating Task is
/// skipped instead (`skip_task`, which is why this takes the device's day): "Won't do" on one
/// means "not this time". Reopening brings a Won't do Task back.
pub fn wont_do(conn: &mut Connection, id: &str, local: &LocalNow) -> AppResult<Task> {
    let task = repo::get(conn, id)?.ok_or(TodoError::TaskNotFound)?;
    if task.state != TaskState::Open {
        return Err(TodoError::Validation("That Task is already closed").into());
    }
    if rule_of(&task)?.is_some() {
        return skip_task(conn, id, local);
    }
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut task = task;
    let now = subtask::cascade_stamp(&tx, id, now_ms())?;
    task.state = TaskState::Wont;
    task.closed_at = Some(now);
    task.updated_at = now;
    repo::update_state(&tx, &task)?;
    record(&tx, &task, ChangeOp::Tick)?;
    // Won't do on a parent closes every open Sub-task below it the same way.
    subtask::close_open_descendants(&tx, id, TaskState::Wont, now)?;
    tx.commit()?;
    Ok(task)
}

/// Puts a Task in the state it is asked to be in (open, done or Won't do), as the one change
/// "Use ‹other› instead" makes in Sync's Resolved automatically. A repeating Task, or one of its
/// occurrences, is closed and reopened by the ordinary commands, which know what it means for the
/// next date: this refuses them.
pub fn set_task_state(conn: &mut Connection, id: &str, state: TaskState) -> AppResult<Task> {
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut task = repo::get(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
    if task.state == state {
        return Ok(task);
    }
    if rule_of(&task)?.is_some() || task.repeat_of.is_some() {
        return Err(TodoError::Validation("A repeating Task is changed from its own menu").into());
    }
    let now = now_ms();
    task.state = state;
    task.closed_at = (state != TaskState::Open).then_some(now);
    task.updated_at = now;
    repo::update_state(&tx, &task)?;
    record(&tx, &task, ChangeOp::Tick)?;
    tx.commit()?;
    Ok(task)
}

/// Deletes a Task at once (soft: the row stays for good); `restore_task` is Undo. Only this
/// row goes: the occurrences of a repeating Task stay in Done, and Comments stay with their Task.
pub fn delete_task(conn: &mut Connection, id: &str) -> AppResult<()> {
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let task = repo::get(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
    // A stamp that no Task of the tree and no file of theirs was deleted at: Undo finds what
    // went together by it.
    let mut ids = vec![id.to_owned()];
    ids.extend(repo::descendants(&tx, id)?.into_iter().map(|t| t.id));
    let mut now = now_ms();
    loop {
        let stamp = attachments::free_stamp(&tx, &ids, subtask::delete_stamp(&tx, id, now)?)?;
        if stamp == now {
            break;
        }
        now = stamp;
    }
    repo::set_deleted(&tx, id, Some(now), now)?;
    record_at(&tx, &task, ChangeOp::Delete, Some(now))?;
    // The whole tree goes, all with this stamp: restore finds them by it.
    subtask::delete_below(&tx, id, now)?;
    attachments::delete_with_tasks(&tx, &[id.to_owned()], now)?;
    tx.commit()?;
    Ok(())
}

/// Brings a deleted Task back in its old place. If its List has been deleted meanwhile it returns
/// to the Inbox.
pub fn restore_task(conn: &mut Connection, id: &str) -> AppResult<Task> {
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut task = repo::get_any(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
    let Some(stamp) = repo::deleted_at(&tx, id)? else {
        return Err(TodoError::Validation("That Task isn't deleted").into());
    };
    let now = now_ms();
    repo::set_deleted(&tx, id, None, now)?;
    task.updated_at = now;
    let list_gone = match &task.list_id {
        Some(list_id) => list_repo::get(&tx, list_id)?.is_none(),
        None => false,
    };
    if list_gone {
        task.list_id = None;
        repo::update_list(&tx, &task)?;
    }
    record(&tx, &task, ChangeOp::Restore)?;
    // The Sub-tasks deleted with it come back with it (not ones deleted on their own before).
    subtask::restore_below(&tx, &task, stamp, now)?;
    attachments::restore_with_tasks(&tx, &[id.to_owned()], stamp, now)?;
    tx.commit()?;
    Ok(repo::get(conn, id)?.unwrap_or(task))
}
