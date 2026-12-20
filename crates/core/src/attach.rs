//! The contract between the Modules that own text (Todo's Comments and Task notes, the Journal's
//! Entries) and the Attachments Module that keeps their files (ADR 0030, ADR 0002).
//!
//! Modules never import each other, so an owner reaches Attachments only through
//! [`AttachmentHooks`]: the one object the Attachments Module registers when it is built. The
//! hooks work on the connection they are given, so whatever an owner does with them is part of
//! the owner's own transaction: an Entry made with three photos is one commit, and a Comment
//! deleted takes its Attachment rows with it. With nothing registered (an owner's own unit tests)
//! there are no Attachments: nothing is attached, found or cascaded.

use std::sync::OnceLock;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::{AppError, AppResult, ErrorCode};

/// The owner kind of a Task's Comment.
pub const COMMENT: &str = "comment";
/// The owner kind of a Journal Entry.
pub const ENTRY: &str = "entry";
/// The owner kind of a Task's notes (the owner id is the Task's).
pub const TASK_NOTES: &str = "task_notes";

/// The largest file that can be attached: 25 MB.
pub const MAX_FILE_BYTES: u64 = 25 * 1024 * 1024;

/// Whether `kind` is one of the three owner kinds.
pub fn is_owner_kind(kind: &str) -> bool {
    matches!(kind, COMMENT | ENTRY | TASK_NOTES)
}

/// The Module and change-log entity of the item an owner's Attachments are shown under in
/// Activity: a Comment's and a Task's notes' Attachments are on the Task, an Entry's on the Entry.
pub fn item_of_kind(kind: &str) -> Option<(&'static str, &'static str)> {
    match kind {
        COMMENT | TASK_NOTES => Some(("todo", "todo_task")),
        ENTRY => Some(("journal", "journal_entry")),
        _ => None,
    }
}

/// A file the person picked or pasted that is on disk in the store but not yet attached to
/// anything: what an import returns and what create and attach take back. Nothing in it is
/// trusted blindly: attaching checks the file is in the store and reads its size from there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct StagedFile {
    /// SHA-256 of the file, lowercase hex.
    pub sha256: String,
    /// The file's name as the person knows it.
    pub name: String,
    /// MIME type, found from the file's first bytes and its extension.
    pub mime: String,
    /// Size in bytes.
    pub size: u32,
    /// Pixel width of an image (as it displays, after its orientation), else none.
    pub width: Option<u32>,
    /// Pixel height of an image, else none.
    pub height: Option<u32>,
    /// Whether the store holds a thumbnail for it.
    pub thumb: bool,
}

/// One live file's name and type, for what the AI is told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachedName {
    /// The file's name.
    pub name: String,
    /// Its MIME type.
    pub mime: String,
}

/// What the Attachments Module does for the Modules that own text. Every method works on the
/// connection it is given (a transaction of the owner's), and records its changes in the change
/// log like any other write.
pub trait AttachmentHooks: Send + Sync {
    /// Attaches `files` to an owner, after the Attachments already there. `item_id` is the Task
    /// or Entry the owner is on (the owner's own id, except for a Comment, which is on its Task):
    /// Activity shows the Attachments there. Fails when a file is not in the store, so a Comment
    /// is never made pointing at nothing.
    fn attach(
        &self,
        conn: &Connection,
        kind: &str,
        owner_id: &str,
        item_id: &str,
        files: &[StagedFile],
    ) -> AppResult<()>;

    /// Removes (soft-deletes) some of an owner's Attachments by id. An id that is not a live
    /// Attachment of that owner fails the whole call.
    fn remove(
        &self,
        conn: &Connection,
        kind: &str,
        owner_id: &str,
        attachment_ids: &[String],
    ) -> AppResult<()>;

    /// Brings back an Attachment removed with [`Self::remove`] (the Undo of a removal). Fails when
    /// it is not removed.
    fn restore(&self, conn: &Connection, attachment_id: &str) -> AppResult<()>;

    /// How many live Attachments an owner has: what lets a Comment or Entry be valid with no text.
    fn live_count(&self, conn: &Connection, kind: &str, owner_id: &str) -> AppResult<u32>;

    /// A time to stamp an owner's delete with: `stamp`, moved on a millisecond at a time while any file of these owners was already
    /// removed at that very time. Undo finds what an owner's delete took by its stamp, so a file
    /// removed on its own must never share it.
    fn free_stamp(
        &self,
        conn: &Connection,
        kind: &str,
        owner_ids: &[String],
        stamp: i64,
    ) -> AppResult<i64>;

    /// Soft-deletes every live Attachment of the owners `owner_ids`, stamped `stamp`: what an
    /// owner's own delete takes along. Undo finds them again by the stamp.
    fn delete_owned(
        &self,
        conn: &Connection,
        kind: &str,
        owner_ids: &[String],
        stamp: i64,
    ) -> AppResult<()>;

    /// Brings back the Attachments of `owner_ids` that [`Self::delete_owned`] deleted with
    /// `stamp` (not ones the person removed on their own before).
    fn restore_owned(
        &self,
        conn: &Connection,
        kind: &str,
        owner_ids: &[String],
        stamp: i64,
        now: i64,
    ) -> AppResult<()>;

    /// The owners of `kind` with a live Attachment whose file name the FTS5 expression
    /// `matching` finds, each with the first matching name.
    fn owners_matching(
        &self,
        conn: &Connection,
        kind: &str,
        matching: &str,
    ) -> AppResult<Vec<(String, String)>>;

    /// An owner's live Attachments, in order: their names and types, never their contents.
    fn names(&self, conn: &Connection, kind: &str, owner_id: &str) -> AppResult<Vec<AttachedName>>;
}

static HOOKS: OnceLock<&'static dyn AttachmentHooks> = OnceLock::new();

/// Registers the Attachments Module's hooks. The first registration stands: the hooks keep no
/// state of their own (they work on the connection they are given), so any later one is the same.
pub fn register(hooks: &'static dyn AttachmentHooks) {
    let _ = HOOKS.set(hooks);
}

/// The registered hooks, if the Attachments Module is built.
pub fn hooks() -> Option<&'static dyn AttachmentHooks> {
    HOOKS.get().copied()
}

/// Attaches `files` to an owner, or does nothing for an empty list. Fails when there are files
/// and no Attachments Module.
pub fn attach(
    conn: &Connection,
    kind: &str,
    owner_id: &str,
    item_id: &str,
    files: &[StagedFile],
) -> AppResult<()> {
    if files.is_empty() {
        return Ok(());
    }
    required()?.attach(conn, kind, owner_id, item_id, files)
}

/// Removes some of an owner's Attachments, or does nothing for an empty list.
pub fn remove(conn: &Connection, kind: &str, owner_id: &str, ids: &[String]) -> AppResult<()> {
    if ids.is_empty() {
        return Ok(());
    }
    required()?.remove(conn, kind, owner_id, ids)
}

/// Brings back one Attachment that was removed on its own.
pub fn restore(conn: &Connection, attachment_id: &str) -> AppResult<()> {
    required()?.restore(conn, attachment_id)
}

/// How many live Attachments an owner has (0 with no Attachments Module).
pub fn live_count(conn: &Connection, kind: &str, owner_id: &str) -> AppResult<u32> {
    hooks().map_or(Ok(0), |h| h.live_count(conn, kind, owner_id))
}

/// A time to stamp an owner's delete with: `stamp`, or the next free millisecond (see
/// [`AttachmentHooks::free_stamp`]).
pub fn free_stamp(
    conn: &Connection,
    kind: &str,
    owner_ids: &[String],
    stamp: i64,
) -> AppResult<i64> {
    match hooks() {
        Some(h) if !owner_ids.is_empty() => h.free_stamp(conn, kind, owner_ids, stamp),
        _ => Ok(stamp),
    }
}

/// Soft-deletes the Attachments of `owner_ids` with an owner's delete, stamped `stamp`.
pub fn delete_owned(
    conn: &Connection,
    kind: &str,
    owner_ids: &[String],
    stamp: i64,
) -> AppResult<()> {
    match hooks() {
        Some(h) if !owner_ids.is_empty() => h.delete_owned(conn, kind, owner_ids, stamp),
        _ => Ok(()),
    }
}

/// Brings back what [`delete_owned`] deleted with `stamp`.
pub fn restore_owned(
    conn: &Connection,
    kind: &str,
    owner_ids: &[String],
    stamp: i64,
    now: i64,
) -> AppResult<()> {
    match hooks() {
        Some(h) if !owner_ids.is_empty() => h.restore_owned(conn, kind, owner_ids, stamp, now),
        _ => Ok(()),
    }
}

/// Owners found through their file names (none with no Attachments Module).
pub fn owners_matching(
    conn: &Connection,
    kind: &str,
    matching: &str,
) -> AppResult<Vec<(String, String)>> {
    hooks().map_or(Ok(Vec::new()), |h| h.owners_matching(conn, kind, matching))
}

/// The line the AI reads for an owner's files, such as `Attached: a.jpg (image/jpeg), b.pdf
/// (application/pdf)`; `None` when there are none. Names and types only, never the contents.
pub fn attached_line(conn: &Connection, kind: &str, owner_id: &str) -> AppResult<Option<String>> {
    let Some(h) = hooks() else {
        return Ok(None);
    };
    let names = h.names(conn, kind, owner_id)?;
    if names.is_empty() {
        return Ok(None);
    }
    let list: Vec<String> = names
        .iter()
        .map(|n| format!("{} ({})", n.name, n.mime))
        .collect();
    Ok(Some(format!("Attached: {}", list.join(", "))))
}

fn required() -> AppResult<&'static dyn AttachmentHooks> {
    hooks().ok_or_else(|| AppError::new(ErrorCode::Internal, "Attachments are not available"))
}
