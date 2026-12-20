//! The Attachment row: its types and its SQL. No rules here; see `service.rs`.

use mnemora_core::error::AppResult;
use rusqlite::{Connection, OptionalExtension, Row as SqlRow, params};
use serde::{Deserialize, Serialize};
use specta::Type;

/// What the table holds, `deleted_at` included: also the change-log snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Stored {
    pub id: String,
    pub owner_kind: String,
    pub owner_id: String,
    pub item_id: String,
    pub sha256: String,
    pub name: String,
    pub mime: String,
    pub size: i64,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub sort_key: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub deleted_at: Option<i64>,
}

/// An Attachment as the screens read it.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Attachment {
    /// `UUIDv7`.
    pub id: String,
    /// What it is on: `comment`, `entry` or `task_notes`.
    pub owner_kind: String,
    /// The Comment's, Entry's or Task's id.
    pub owner_id: String,
    /// SHA-256 of the file, lowercase hex: what the file is stored under.
    pub sha256: String,
    /// The file's name.
    pub name: String,
    /// Its MIME type.
    pub mime: String,
    /// Size in bytes.
    pub size: u32,
    /// Pixel width of an image.
    pub width: Option<u32>,
    /// Pixel height of an image.
    pub height: Option<u32>,
    /// Fractional-index key of its place among the owner's files.
    pub sort_key: String,
    /// When it was attached: UTC milliseconds.
    #[specta(type = u32)]
    pub created_at: i64,
    /// When it last changed: UTC milliseconds.
    #[specta(type = u32)]
    pub updated_at: i64,
    /// Whether the file is on this device. False while it has not arrived by sync yet (the
    /// screens show a cloud badge).
    pub file_present: bool,
    /// Whether the thumbnail is on this device.
    pub thumb_present: bool,
}

pub(crate) const COLUMNS: &str = "id, owner_kind, owner_id, item_id, sha256, name, mime, size, \
     width, height, sort_key, created_at, updated_at, deleted_at";

pub(crate) fn from_row(r: &SqlRow<'_>) -> rusqlite::Result<Stored> {
    Ok(Stored {
        id: r.get(0)?,
        owner_kind: r.get(1)?,
        owner_id: r.get(2)?,
        item_id: r.get(3)?,
        sha256: r.get(4)?,
        name: r.get(5)?,
        mime: r.get(6)?,
        size: r.get(7)?,
        width: r.get(8)?,
        height: r.get(9)?,
        sort_key: r.get(10)?,
        created_at: r.get(11)?,
        updated_at: r.get(12)?,
        deleted_at: r.get(13)?,
    })
}

pub(crate) fn insert(conn: &Connection, s: &Stored) -> AppResult<()> {
    conn.execute(
        &format!(
            "INSERT INTO attachments({COLUMNS})
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)"
        ),
        params![
            s.id,
            s.owner_kind,
            s.owner_id,
            s.item_id,
            s.sha256,
            s.name,
            s.mime,
            s.size,
            s.width,
            s.height,
            s.sort_key,
            s.created_at,
            s.updated_at,
            s.deleted_at
        ],
    )?;
    Ok(())
}

/// A row whether or not it is deleted.
pub(crate) fn get_any(conn: &Connection, id: &str) -> AppResult<Option<Stored>> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM attachments WHERE id = ?1"),
            [id],
            from_row,
        )
        .optional()?)
}

/// Every row, deleted ones too, by id.
pub(crate) fn every(conn: &Connection) -> AppResult<Vec<Stored>> {
    let mut stmt = conn.prepare(&format!("SELECT {COLUMNS} FROM attachments ORDER BY id"))?;
    Ok(stmt.query_map([], from_row)?.collect::<Result<_, _>>()?)
}

pub(crate) fn set_deleted(
    conn: &Connection,
    id: &str,
    deleted_at: Option<i64>,
    updated_at: i64,
) -> AppResult<()> {
    conn.execute(
        "UPDATE attachments SET deleted_at = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, deleted_at, updated_at],
    )?;
    Ok(())
}

pub(crate) fn set_sort_key(
    conn: &Connection,
    id: &str,
    key: &str,
    updated_at: i64,
) -> AppResult<()> {
    conn.execute(
        "UPDATE attachments SET sort_key = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, key, updated_at],
    )?;
    Ok(())
}

/// The owner's live rows in order.
pub(crate) fn live_of(conn: &Connection, kind: &str, owner_id: &str) -> AppResult<Vec<Stored>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM attachments
         WHERE owner_kind = ?1 AND owner_id = ?2 AND deleted_at IS NULL ORDER BY sort_key, id"
    ))?;
    Ok(stmt
        .query_map(params![kind, owner_id], from_row)?
        .collect::<Result<_, _>>()?)
}

/// The live rows of many owners of one kind, by owner then order, in one query.
pub(crate) fn live_of_many(
    conn: &Connection,
    kind: &str,
    owner_ids: &[String],
) -> AppResult<Vec<Stored>> {
    let ids = serde_json::to_string(owner_ids).unwrap_or_else(|_| "[]".to_owned());
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM attachments
         WHERE owner_kind = ?1 AND deleted_at IS NULL
           AND owner_id IN (SELECT value FROM json_each(?2))
         ORDER BY owner_id, sort_key, id"
    ))?;
    Ok(stmt
        .query_map(params![kind, ids], from_row)?
        .collect::<Result<_, _>>()?)
}

/// How many live rows an owner has.
pub(crate) fn live_count(conn: &Connection, kind: &str, owner_id: &str) -> AppResult<u32> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM attachments
         WHERE owner_kind = ?1 AND owner_id = ?2 AND deleted_at IS NULL",
        params![kind, owner_id],
        |r| r.get(0),
    )?)
}

/// The rows of the owners `owner_ids` that are live (to delete) or were deleted at `stamp` (to
/// bring back).
pub(crate) fn of_owners(
    conn: &Connection,
    kind: &str,
    owner_ids: &[String],
    deleted_at: Option<i64>,
) -> AppResult<Vec<Stored>> {
    let ids = serde_json::to_string(owner_ids).unwrap_or_else(|_| "[]".to_owned());
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM attachments
         WHERE owner_kind = ?1 AND owner_id IN (SELECT value FROM json_each(?2))
           AND deleted_at IS ?3
         ORDER BY owner_id, sort_key, id"
    ))?;
    Ok(stmt
        .query_map(params![kind, ids, deleted_at], from_row)?
        .collect::<Result<_, _>>()?)
}

/// Rewrites a row from values received from another device.
pub(crate) fn update_columns(
    conn: &Connection,
    id: &str,
    sets: &[(&str, &dyn rusqlite::ToSql)],
) -> AppResult<()> {
    if sets.is_empty() {
        return Ok(());
    }
    // Column names are fixed literals chosen by the caller, never input.
    let assignments: Vec<String> = sets
        .iter()
        .enumerate()
        .map(|(i, (column, _))| format!("{column} = ?{}", i + 2))
        .collect();
    let mut args: Vec<&dyn rusqlite::ToSql> = vec![&id];
    args.extend(sets.iter().map(|(_, v)| *v));
    conn.execute(
        &format!(
            "UPDATE attachments SET {} WHERE id = ?1",
            assignments.join(", ")
        ),
        rusqlite::params_from_iter(args),
    )?;
    Ok(())
}
