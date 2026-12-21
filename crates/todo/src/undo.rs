//! How an Undo from Activity puts a Task back (see `mnemora_core::activity::undo`): which fields
//! of the Task are content, and how a set of them is written as one change.

use mnemora_core::activity::ItemRef;
use mnemora_core::activity::undo::{FieldRule, Reverter, field, text_field};
use mnemora_core::changelog::ChangeOp;
use mnemora_core::error::AppResult;
use mnemora_core::util::now_ms;
use rusqlite::Connection;
use rusqlite::types::Value as Sql;
use serde_json::{Map, Value};

use crate::error::TodoError;
use crate::repeat::occurrence_id;
use crate::service::{ENTITY, record_at, reopen_task};
use crate::task::{TaskState, validate_notes, validate_priority, validate_title};
use crate::{list_repo, repo, subtask, task_service};

/// What a Task puts back: its content, not its order key, counts or timestamps. Closing a Task
/// is its state with the time it closed, put back together.
const FIELDS: &[FieldRule] = &[
    field("title"),
    text_field("notes"),
    field("list_id"),
    field("parent_id"),
    field("due_date"),
    field("due_time"),
    field("repeat_freq"),
    field("repeat_every"),
    field("repeat_days"),
    field("repeat_mode"),
    field("priority"),
    field("state"),
    field("closed_at"),
];

/// The kinds of Task row that have an Undo. A Skip leaves no copy, so putting its Due date back
/// is all it needs; a Done on a repeating Task is undone by `withdraw`, which takes the copy away.
const KINDS: &[&str] = &[
    "created",
    "subtask_added",
    "subtask_moved",
    "edited",
    "done",
    "wont",
    "skipped",
    "reopened",
    "moved",
    "due",
    "priority",
    "repeat",
    "deleted",
    "restored",
];

/// Todo's Undo seam.
pub(crate) struct TodoReverter;

fn column(rule: &FieldRule) -> &'static str {
    rule.name
}

/// A JSON value as a column value.
fn sql_of(value: &Value) -> Sql {
    match value {
        Value::Null => Sql::Null,
        Value::Bool(b) => Sql::Integer(i64::from(*b)),
        Value::Number(n) => n.as_i64().map_or(Sql::Null, Sql::Integer),
        Value::String(s) => Sql::Text(s.clone()),
        other => Sql::Text(other.to_string()),
    }
}

impl Reverter for TodoReverter {
    fn module(&self) -> &'static str {
        crate::MODULE_ID
    }

    fn entities(&self) -> &'static [&'static str] {
        &[ENTITY]
    }

    fn undoable(&self, item: &ItemRef, kind: &str) -> bool {
        item.entity == "task" && KINDS.contains(&kind)
    }

    fn fields(&self, _entity: &str) -> &'static [FieldRule] {
        FIELDS
    }

    fn put_back(
        &self,
        conn: &mut Connection,
        _entity: &str,
        id: &str,
        values: &Map<String, Value>,
    ) -> AppResult<()> {
        let tx = mnemora_core::db::Scope::begin(conn)?;
        repo::get_any(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
        let mut sets: Vec<(&'static str, Sql)> = Vec::new();
        for rule in FIELDS {
            let Some(value) = values.get(rule.name) else {
                continue;
            };
            let sql = match rule.name {
                "title" => {
                    Sql::Text(validate_title(value.as_str().unwrap_or_default())?.to_owned())
                }
                "notes" => {
                    Sql::Text(validate_notes(value.as_str().unwrap_or_default())?.to_owned())
                }
                "priority" => {
                    let n = value
                        .as_u64()
                        .and_then(|n| u32::try_from(n).ok())
                        .unwrap_or(0);
                    Sql::Integer(i64::from(validate_priority(n)?))
                }
                "state" => {
                    let state = value.as_str().and_then(TaskState::parse);
                    Sql::Text(
                        state
                            .ok_or(TodoError::Validation("Not a Task state"))?
                            .as_str()
                            .to_owned(),
                    )
                }
                // A List that is gone leaves the Task in the Inbox, as Restore does.
                "list_id" => match value.as_str() {
                    Some(list) if list_repo::get(&tx, list)?.is_some() => {
                        Sql::Text(list.to_owned())
                    }
                    _ => Sql::Null,
                },
                _ => sql_of(value),
            };
            sets.push((column(rule), sql));
        }
        let now = now_ms();
        // Putting back the state of a parent that closed Sub-tasks with it (a cascade) puts
        // them back too: one row, one Undo.
        let reopening = values.get("state").and_then(Value::as_str) == Some("open");
        if reopening
            && let Some(task) = repo::get_any(&tx, id)?
            && let Some(closed_at) = task.closed_at.filter(|_| task.state != TaskState::Open)
        {
            subtask::reopen_closed_with(&tx, id, closed_at, now)?;
        }
        sets.push(("updated_at", Sql::Integer(now)));
        let refs: Vec<(&str, &dyn rusqlite::ToSql)> = sets
            .iter()
            .map(|(c, v)| (*c, v as &dyn rusqlite::ToSql))
            .collect();
        repo::update_columns(&tx, id, &refs)?;
        let task = repo::get_any(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
        if values.contains_key("list_id") {
            subtask::carry_list(&tx, &task, now)?;
        }
        let op = if values.contains_key("state") {
            ChangeOp::Tick
        } else if values.len() == 1 && values.contains_key("list_id") {
            ChangeOp::Move
        } else {
            ChangeOp::Update
        };
        record_at(&tx, &task, op, repo::deleted_at(&tx, id)?)?;
        tx.commit()?;
        Ok(())
    }

    /// A Done on a repeating Task: the same as the toast's Undo, which reopens the occurrence
    /// (the copy is deleted, the Comments and the Checklist ticks come back, the Task goes back
    /// to that Due date). Only the latest occurrence can be reopened; otherwise the plain
    /// put-back of the fields runs and the copy stays.
    fn withdraw(
        &self,
        conn: &mut Connection,
        _entity: &str,
        id: &str,
        before: &Value,
    ) -> AppResult<bool> {
        let repeating = !before.get("repeat_freq").is_none_or(Value::is_null);
        let open = before.get("state").and_then(Value::as_str) == Some("open");
        let Some(due) = before.get("due_date").and_then(Value::as_str) else {
            return Ok(false);
        };
        if !repeating || !open {
            return Ok(false);
        }
        let copy = occurrence_id(id, due);
        let live = repo::get(conn, &copy)?
            .is_some_and(|c| c.state == TaskState::Done && c.repeat_of.as_deref() == Some(id));
        if !live {
            return Ok(false);
        }
        // Not the latest occurrence any more: the Due date alone is put back.
        Ok(reopen_task(conn, &copy).is_ok())
    }

    fn delete(&self, conn: &mut Connection, _entity: &str, id: &str) -> AppResult<()> {
        task_service::delete_task(conn, id)
    }

    fn restore(&self, conn: &mut Connection, _entity: &str, id: &str) -> AppResult<()> {
        task_service::restore_task(conn, id).map(|_| ())
    }
}
