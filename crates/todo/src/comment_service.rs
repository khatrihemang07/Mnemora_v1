//! Comments: rules, persistence and change-log records in one transaction. Comment text must
//! never reach a log line.

use mnemora_core::attach::{self, StagedFile};
use mnemora_core::changelog::{self, Change, ChangeOp};
use mnemora_core::error::AppResult;
use mnemora_core::local_time;
use mnemora_core::util::{new_id, now_ms};
use rusqlite::Connection;

use crate::MODULE_ID;
use crate::comment::{Comment, CommentOnDay, validate_text};
use crate::error::TodoError;
use crate::{comment_repo, repo};

/// Change-log entity name for Comments.
pub(crate) const ENTITY: &str = "todo_comment";

/// The change-log snapshot of a Comment: the Comment plus its `deleted_at`.
pub(crate) fn snapshot_of(c: &Comment, deleted_at: Option<i64>) -> AppResult<serde_json::Value> {
    let mut snapshot = serde_json::to_value(c).map_err(TodoError::Snapshot)?;
    if let Some(fields) = snapshot.as_object_mut() {
        fields.insert("deleted_at".into(), deleted_at.into());
    }
    Ok(snapshot)
}

pub(crate) fn record(
    conn: &Connection,
    c: &Comment,
    op: ChangeOp,
    deleted_at: Option<i64>,
) -> AppResult<()> {
    let snapshot = snapshot_of(c, deleted_at)?;
    changelog::record(
        conn,
        &Change {
            module: MODULE_ID.into(),
            entity: ENTITY.into(),
            entity_id: c.id.clone(),
            op,
            session_id: None,
            snapshot,
        },
    )
}

/// A Task's Comments, oldest first.
pub fn comments(conn: &Connection, task_id: &str) -> AppResult<Vec<Comment>> {
    repo::get(conn, task_id)?.ok_or(TodoError::TaskNotFound)?;
    comment_repo::for_task(conn, task_id)
}

/// The live Comments written on the local days `first_day` to `last_day` (both `YYYY-MM-DD`,
/// inclusive) in `time_zone`, oldest first, each with its Task's title. Only what a Journal page
/// shows: no rule of its own beyond the day range.
pub fn comments_written_between(
    conn: &Connection,
    first_day: &str,
    last_day: &str,
    time_zone: &str,
) -> AppResult<Vec<CommentOnDay>> {
    let from = local_time::day_start(first_day, time_zone)
        .ok_or(TodoError::Validation("That isn't a day"))?;
    let to = local_time::day_end(last_day, time_zone)
        .ok_or(TodoError::Validation("That isn't a day or time zone"))?;
    Ok(comment_repo::written_between(conn, from, to)?
        .into_iter()
        .map(|(comment, task_title)| CommentOnDay {
            comment,
            task_title,
        })
        .collect())
}

/// Adds a Comment to a Task, whatever state the Task is in.
pub fn add_comment(conn: &mut Connection, task_id: &str, body: &str) -> AppResult<Comment> {
    add_comment_with(conn, task_id, body, &[])
}

/// Adds a Comment with files already staged in the store, in one transaction. The text may be
/// blank when there is at least one file (ADR 0030).
pub fn add_comment_with(
    conn: &mut Connection,
    task_id: &str,
    body: &str,
    files: &[StagedFile],
) -> AppResult<Comment> {
    let body = validate_text(body, !files.is_empty())?;
    let tx = mnemora_core::db::Scope::begin(conn)?;
    repo::get(&tx, task_id)?.ok_or(TodoError::TaskNotFound)?;
    let now = now_ms();
    let comment = Comment {
        id: new_id(),
        task_id: task_id.to_owned(),
        body: body.to_owned(),
        edited: false,
        created_at: now,
        updated_at: now,
    };
    comment_repo::insert(&tx, &comment)?;
    record(&tx, &comment, ChangeOp::Create, None)?;
    attach::attach(&tx, attach::COMMENT, &comment.id, task_id, files)?;
    tx.commit()?;
    Ok(comment)
}

/// Replaces a Comment's text and marks it edited. The same text changes nothing.
pub fn edit_comment(conn: &mut Connection, id: &str, body: &str) -> AppResult<Comment> {
    edit_comment_with(conn, id, body, &[], &[])
}

/// Edits a Comment: new text, and files added and removed, in one transaction. The text may end
/// up blank only if the Comment keeps at least one file. Only a change of text marks it edited.
pub fn edit_comment_with(
    conn: &mut Connection,
    id: &str,
    body: &str,
    add: &[StagedFile],
    remove: &[String],
) -> AppResult<Comment> {
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut comment = comment_repo::get(&tx, id)?.ok_or(TodoError::CommentNotFound)?;
    attach::remove(&tx, attach::COMMENT, id, remove)?;
    attach::attach(&tx, attach::COMMENT, id, &comment.task_id, add)?;
    let has_files = attach::live_count(&tx, attach::COMMENT, id)? > 0;
    let body = validate_text(body, has_files)?;
    if comment.body == body {
        tx.commit()?;
        return Ok(comment);
    }
    body.clone_into(&mut comment.body);
    comment.updated_at = now_ms().max(comment.updated_at + 1);
    comment.edited = true;
    comment_repo::update_body(&tx, &comment)?;
    record(&tx, &comment, ChangeOp::Update, None)?;
    tx.commit()?;
    Ok(comment)
}

/// Soft-deletes a Comment; `restore_comment` is Undo. The row stays for good: it is its own
/// tombstone.
pub fn delete_comment(conn: &mut Connection, id: &str) -> AppResult<()> {
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut comment = comment_repo::get(&tx, id)?.ok_or(TodoError::CommentNotFound)?;
    // Not a time one of its files was removed at, which Undo would take for "with the Comment".
    let now = attach::free_stamp(
        &tx,
        attach::COMMENT,
        &[id.to_owned()],
        now_ms().max(comment.updated_at + 1),
    )?;
    comment_repo::set_deleted(&tx, id, Some(now), now)?;
    comment.updated_at = now;
    record(&tx, &comment, ChangeOp::Delete, Some(now))?;
    // Its files go with it, stamped alike so Undo brings back only these.
    attach::delete_owned(&tx, attach::COMMENT, &[id.to_owned()], now)?;
    tx.commit()?;
    Ok(())
}

/// Brings a deleted Comment back, where it was.
pub fn restore_comment(conn: &mut Connection, id: &str) -> AppResult<Comment> {
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let (mut comment, deleted_at) =
        comment_repo::get_any(&tx, id)?.ok_or(TodoError::CommentNotFound)?;
    let Some(deleted_at) = deleted_at else {
        return Err(TodoError::Validation("That comment isn't deleted").into());
    };
    let now = now_ms().max(deleted_at + 1);
    comment_repo::set_deleted(&tx, id, None, now)?;
    comment.updated_at = now;
    record(&tx, &comment, ChangeOp::Restore, None)?;
    attach::restore_owned(&tx, attach::COMMENT, &[id.to_owned()], deleted_at, now)?;
    tx.commit()?;
    Ok(comment)
}

/// Whether a live Comment has no text (it is only files): the Attachments Module asks before it
/// lets the last file of such a Comment go.
pub fn comment_is_blank(conn: &Connection, id: &str) -> AppResult<bool> {
    let comment = comment_repo::get(conn, id)?.ok_or(TodoError::CommentNotFound)?;
    Ok(comment.body.trim().is_empty())
}
