//! Attachments: rules, persistence and change-log records. File names never reach a log line.
//!
//! Every function that changes rows records each change in the change log, so an Attachment
//! syncs like any record and reads as Activity. The functions taking a plain `&Connection` run
//! inside the caller's transaction (an owner's create or delete); the ones taking
//! `&mut Connection` open their own.

use std::collections::HashSet;

use mnemora_core::attach::{self, StagedFile};
use mnemora_core::changelog::{self, Change, ChangeOp};
use mnemora_core::db::{Scope, physical_now};
use mnemora_core::error::AppResult;
use mnemora_core::order;
use mnemora_core::paths::is_sha256_hex;
use mnemora_core::util::new_id;
use rusqlite::Connection;

use crate::MODULE_ID;
use crate::error::AttachmentError;
use crate::row::{self, Attachment, Stored};
use crate::store::{Store, clean_name};

/// Change-log entity name for Attachments.
pub(crate) const ENTITY: &str = "attachment";

/// The name a person gave the file with hash `sha`: a live row's by preference, then the newest.
/// `None` when no row ever named it. A failed read is logged and returned, never treated as
/// "no name".
pub fn name_of(conn: &Connection, sha: &str) -> AppResult<Option<String>> {
    use rusqlite::OptionalExtension;
    conn.query_row(
        "SELECT name FROM attachments WHERE sha256 = ?1
         ORDER BY deleted_at IS NOT NULL, updated_at DESC LIMIT 1",
        [sha],
        |r| r.get(0),
    )
    .optional()
    .inspect_err(|e| tracing::warn!(error = %e, "could not read a file's name"))
    .map_err(Into::into)
}

pub(crate) fn snapshot_of(s: &Stored) -> AppResult<serde_json::Value> {
    serde_json::to_value(s).map_err(|e| AttachmentError::Snapshot(e).into())
}

pub(crate) fn record(conn: &Connection, s: &Stored, op: ChangeOp) -> AppResult<()> {
    changelog::record(
        conn,
        &Change {
            module: MODULE_ID.into(),
            entity: ENTITY.into(),
            entity_id: s.id.clone(),
            op,
            session_id: None,
            snapshot: snapshot_of(s)?,
        },
    )
}

fn require_owner_kind(kind: &str) -> Result<(), AttachmentError> {
    if attach::is_owner_kind(kind) {
        Ok(())
    } else {
        Err(AttachmentError::Validation(
            "Not something files can be attached to",
        ))
    }
}

/// An Attachment for the screens: its row plus whether its file and thumbnail are here.
pub(crate) fn view(store: Option<&Store>, s: &Stored) -> Attachment {
    let to_u32 = |n: i64| u32::try_from(n).unwrap_or(0);
    Attachment {
        id: s.id.clone(),
        owner_kind: s.owner_kind.clone(),
        owner_id: s.owner_id.clone(),
        sha256: s.sha256.clone(),
        name: s.name.clone(),
        mime: s.mime.clone(),
        size: to_u32(s.size),
        width: s.width.map(to_u32),
        height: s.height.map(to_u32),
        sort_key: s.sort_key.clone(),
        created_at: s.created_at,
        updated_at: s.updated_at,
        file_present: store.is_some_and(|st| st.has(&s.sha256)),
        thumb_present: store.is_some_and(|st| st.has_thumb(&s.sha256)),
    }
}

fn views(conn: &Connection, rows: &[Stored]) -> Vec<Attachment> {
    let store = Store::beside(conn);
    rows.iter().map(|s| view(store.as_ref(), s)).collect()
}

/// Attaches `files` to an owner after the files it has, inside the caller's transaction.
/// `item_id` is the Task or Entry the owner is on.
pub(crate) fn attach_in(
    conn: &Connection,
    kind: &str,
    owner_id: &str,
    item_id: &str,
    files: &[StagedFile],
) -> AppResult<Vec<Attachment>> {
    require_owner_kind(kind)?;
    if owner_id.is_empty() || item_id.is_empty() {
        return Err(AttachmentError::Validation("Not something files can be attached to").into());
    }
    let store = Store::beside(conn);
    let mut last = row::live_of(conn, kind, owner_id)?
        .pop()
        .map(|r| r.sort_key);
    let now = physical_now(conn);
    let mut made = Vec::with_capacity(files.len());
    for file in files {
        if !is_sha256_hex(&file.sha256) {
            return Err(AttachmentError::Validation("That file isn't available").into());
        }
        // The file must be in the store: its size is read from there, not taken on trust. A
        // database with no folder beside it (a unit test's) has nothing to check.
        let size = match &store {
            Some(st) => {
                let path = st
                    .blob_path(&file.sha256)
                    .ok_or(AttachmentError::NotFound)?;
                let meta = std::fs::metadata(&path).map_err(|_| {
                    AttachmentError::Validation("That file isn't available any more")
                })?;
                meta.len()
            }
            None => u64::from(file.size),
        };
        if size > attach::MAX_FILE_BYTES {
            return Err(AttachmentError::TooLarge { size }.into());
        }
        let key = order::key_after(last.as_deref());
        last = Some(key.clone());
        let stored = Stored {
            id: new_id(),
            owner_kind: kind.to_owned(),
            owner_id: owner_id.to_owned(),
            item_id: item_id.to_owned(),
            sha256: file.sha256.clone(),
            name: clean_name(&file.name),
            mime: file.mime.clone(),
            size: i64::try_from(size).unwrap_or(i64::MAX),
            width: file.width.map(i64::from),
            height: file.height.map(i64::from),
            sort_key: key,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };
        row::insert(conn, &stored)?;
        record(conn, &stored, ChangeOp::Create)?;
        made.push(view(store.as_ref(), &stored));
    }
    Ok(made)
}

/// Attaches `files` to an owner in one transaction.
pub fn attach_files(
    conn: &mut Connection,
    kind: &str,
    owner_id: &str,
    item_id: &str,
    files: &[StagedFile],
) -> AppResult<Vec<Attachment>> {
    let tx = Scope::begin(conn)?;
    let made = attach_in(&tx, kind, owner_id, item_id, files)?;
    tx.commit()?;
    Ok(made)
}

/// Soft-deletes some of an owner's live Attachments, inside the caller's transaction. An id that
/// is not one of the owner's live files fails the whole call.
pub(crate) fn remove_in(
    conn: &Connection,
    kind: &str,
    owner_id: &str,
    ids: &[String],
) -> AppResult<()> {
    let now = physical_now(conn);
    for id in ids {
        let stored = row::get_any(conn, id)?
            .filter(|s| s.owner_kind == kind && s.owner_id == owner_id && s.deleted_at.is_none())
            .ok_or(AttachmentError::NotFound)?;
        delete_row(conn, stored, now)?;
    }
    Ok(())
}

fn delete_row(conn: &Connection, mut stored: Stored, stamp: i64) -> AppResult<Stored> {
    let at = stamp.max(stored.updated_at + 1);
    row::set_deleted(conn, &stored.id, Some(stamp), at)?;
    stored.deleted_at = Some(stamp);
    stored.updated_at = at;
    record(conn, &stored, ChangeOp::Delete)?;
    Ok(stored)
}

/// Tells whether an owner may be left with `left` files: given the transaction, the owner's kind
/// and id, and how many live files it has after the removal.
pub type Guard<'a> = &'a dyn Fn(&Connection, &str, &str, u32) -> AppResult<()>;

/// Removes one Attachment; `restore` is Undo. `guard` may refuse a removal that would leave an
/// owner invalid (a Comment with no text needs a file): the removal is then undone.
pub fn remove(conn: &mut Connection, id: &str, guard: Guard<'_>) -> AppResult<Attachment> {
    let tx = Scope::begin(conn)?;
    let stored = row::get_any(&tx, id)?
        .filter(|s| s.deleted_at.is_none())
        .ok_or(AttachmentError::NotFound)?;
    let removed = delete_row(&tx, stored, physical_now(&tx))?;
    let left = row::live_count(&tx, &removed.owner_kind, &removed.owner_id)?;
    guard(&tx, &removed.owner_kind, &removed.owner_id, left)?;
    let out = view(Store::beside(&tx).as_ref(), &removed);
    tx.commit()?;
    Ok(out)
}

/// Brings a removed Attachment back, where it was.
pub fn restore(conn: &mut Connection, id: &str) -> AppResult<Attachment> {
    let tx = Scope::begin(conn)?;
    let stored = restore_in(&tx, id)?;
    let out = view(Store::beside(&tx).as_ref(), &stored);
    tx.commit()?;
    Ok(out)
}

/// [`restore`] inside the caller's transaction (the owner's own Undo).
pub(crate) fn restore_in(conn: &Connection, id: &str) -> AppResult<Stored> {
    let mut stored = row::get_any(conn, id)?.ok_or(AttachmentError::NotFound)?;
    let Some(deleted_at) = stored.deleted_at else {
        return Err(AttachmentError::Validation("That attachment isn't removed").into());
    };
    let now = physical_now(conn).max(deleted_at + 1);
    row::set_deleted(conn, id, None, now)?;
    stored.deleted_at = None;
    stored.updated_at = now;
    record(conn, &stored, ChangeOp::Restore)?;
    Ok(stored)
}

/// Moves an Attachment to sit right after `after` (another live file of the same owner), or first
/// when `after` is none. One row changes, whatever the count.
pub fn reorder(conn: &mut Connection, id: &str, after: Option<&str>) -> AppResult<Attachment> {
    let tx = Scope::begin(conn)?;
    let mut stored = row::get_any(&tx, id)?
        .filter(|s| s.deleted_at.is_none())
        .ok_or(AttachmentError::NotFound)?;
    let siblings: Vec<Stored> = row::live_of(&tx, &stored.owner_kind, &stored.owner_id)?
        .into_iter()
        .filter(|s| s.id != id)
        .collect();
    let at = match after {
        None => 0,
        Some(after) => {
            siblings
                .iter()
                .position(|s| s.id == after)
                .ok_or(AttachmentError::Validation("Not a file of the same item"))?
                + 1
        }
    };
    let lo = at
        .checked_sub(1)
        .and_then(|i| siblings.get(i))
        .map(|s| s.sort_key.as_str());
    let hi = siblings.get(at).map(|s| s.sort_key.as_str());
    let key = order::key_between(lo, hi)
        .map_err(|_| AttachmentError::Validation("Those two places cannot be told apart"))?;
    if key != stored.sort_key {
        let now = physical_now(&tx).max(stored.updated_at + 1);
        row::set_sort_key(&tx, id, &key, now)?;
        stored.sort_key = key;
        stored.updated_at = now;
        record(&tx, &stored, ChangeOp::Move)?;
    }
    let out = view(Store::beside(&tx).as_ref(), &stored);
    tx.commit()?;
    Ok(out)
}

/// The live Attachments of many owners of one kind in one query, in order (grouped by owner, in
/// the order of `owner_ids`' own ids sorted).
pub fn list(conn: &Connection, kind: &str, owner_ids: &[String]) -> AppResult<Vec<Attachment>> {
    require_owner_kind(kind)?;
    if owner_ids.is_empty() {
        return Ok(Vec::new());
    }
    Ok(views(conn, &row::live_of_many(conn, kind, owner_ids)?))
}

/// One Attachment by id, live or not (what an Activity row or a viewer opens).
pub fn get(conn: &Connection, id: &str) -> AppResult<Option<Attachment>> {
    Ok(row::get_any(conn, id)?.map(|s| view(Store::beside(conn).as_ref(), &s)))
}

/// `stamp`, or the first later millisecond no file of `owner_ids` was removed at.
pub(crate) fn free_stamp(
    conn: &Connection,
    kind: &str,
    owner_ids: &[String],
    mut stamp: i64,
) -> AppResult<i64> {
    let ids = serde_json::to_string(owner_ids).unwrap_or_else(|_| "[]".to_owned());
    let mut taken = conn.prepare(
        "SELECT 1 FROM attachments
         WHERE owner_kind = ?1 AND owner_id IN (SELECT value FROM json_each(?2))
           AND deleted_at = ?3 LIMIT 1",
    )?;
    while taken.exists(rusqlite::params![kind, ids, stamp])? {
        stamp += 1;
    }
    Ok(stamp)
}

/// Soft-deletes every live Attachment of `owner_ids` with an owner's own delete, all stamped
/// `stamp`, which Undo finds them by.
pub(crate) fn delete_owned(
    conn: &Connection,
    kind: &str,
    owner_ids: &[String],
    stamp: i64,
) -> AppResult<()> {
    for stored in row::of_owners(conn, kind, owner_ids, None)? {
        delete_row(conn, stored, stamp)?;
    }
    Ok(())
}

/// Brings back what [`delete_owned`] deleted with `stamp`.
pub(crate) fn restore_owned(
    conn: &Connection,
    kind: &str,
    owner_ids: &[String],
    stamp: i64,
    now: i64,
) -> AppResult<()> {
    for mut stored in row::of_owners(conn, kind, owner_ids, Some(stamp))? {
        let at = now.max(stored.updated_at + 1);
        row::set_deleted(conn, &stored.id, None, at)?;
        stored.deleted_at = None;
        stored.updated_at = at;
        record(conn, &stored, ChangeOp::Restore)?;
    }
    Ok(())
}

/// The owners of `kind` whose live files' names the FTS5 expression finds, each with the first
/// name that matched, in the files' order.
pub(crate) fn owners_matching(
    conn: &Connection,
    kind: &str,
    matching: &str,
) -> AppResult<Vec<(String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT owner_id, name FROM attachments
         WHERE owner_kind = ?1 AND deleted_at IS NULL
           AND rowid IN (SELECT rowid FROM attachments_fts WHERE attachments_fts MATCH ?2)
         ORDER BY sort_key, id",
    )?;
    let found = stmt
        .query_map([kind, matching], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen: HashSet<String> = HashSet::new();
    Ok(found
        .into_iter()
        .filter(|(owner, _)| seen.insert(owner.clone()))
        .collect())
}

/// An owner's live files' names and types, in order.
pub(crate) fn names(
    conn: &Connection,
    kind: &str,
    owner_id: &str,
) -> AppResult<Vec<attach::AttachedName>> {
    Ok(row::live_of(conn, kind, owner_id)?
        .into_iter()
        .map(|s| attach::AttachedName {
            name: s.name,
            mime: s.mime,
        })
        .collect())
}
