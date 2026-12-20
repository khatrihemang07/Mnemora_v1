//! How Attachment records read as Activity (ADR 0021): "Attached photo.jpg" and "Removed
//! photo.jpg", rows on the item the file is on (the Task a Comment or the notes belong to, or the
//! Entry), under that item's Module, so they sit in its History and on the Activity page.
//!
//! Attachments owns no items, so it is a [`Lender`]. A file that went because its owner was
//! deleted is no row of its own (the owner's delete says it), and neither is its return with the
//! owner's Undo. File names are shown, never logged.

use mnemora_core::activity::text::text_of;
use mnemora_core::activity::{ItemRef, KindSpec, Lender, Row};
use mnemora_core::attach;
use mnemora_core::changelog::{self, EntityRecord, Record};
use mnemora_core::error::AppResult;
use rusqlite::Connection;

use crate::MODULE_ID;
use crate::service::ENTITY;

/// A row kind the person can filter on.
const fn kind(name: &'static str, label: &'static str) -> KindSpec {
    KindSpec {
        name,
        label,
        hidden: false,
    }
}

/// Kind of the row for a file added (or brought back).
pub(crate) const ATTACHED: &str = "attached";
/// Kind of the row for a file removed on its own.
pub(crate) const REMOVED: &str = "attachment_removed";

const KINDS: &[KindSpec] = &[
    kind(ATTACHED, "Attached"),
    kind(REMOVED, "Removed attachment"),
];

/// The Modules whose items carry Attachments.
const LENDS_TO: &[&str] = &["todo", "journal"];

/// Attachments' describer.
pub(crate) struct AttachmentRows;

impl Lender for AttachmentRows {
    fn module(&self) -> &'static str {
        MODULE_ID
    }

    fn kinds(&self) -> &'static [KindSpec] {
        KINDS
    }

    fn lends_to(&self) -> &'static [&'static str] {
        LENDS_TO
    }

    fn target_of(&self, rec: &EntityRecord) -> Option<(String, String)> {
        if rec.entity != ENTITY {
            return None;
        }
        let kind = text_of(&rec.record.snapshot, "owner_kind")?;
        let (_, entity) = attach::item_of_kind(kind)?;
        let item_id = text_of(&rec.record.snapshot, "item_id").filter(|id| !id.is_empty())?;
        Some((entity.to_owned(), item_id.to_owned()))
    }

    fn describe_on(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
        let mut stmt =
            conn.prepare("SELECT id, owner_kind FROM attachments WHERE item_id = ?1 ORDER BY id")?;
        let found: Vec<(String, String)> = stmt
            .query_map([&item.id], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?;
        let mut rows = Vec::new();
        for (id, owner_kind) in found {
            let Some((module, entity)) = attach::item_of_kind(&owner_kind) else {
                continue;
            };
            if module != item.module {
                continue;
            }
            rows.extend(file_rows(conn, item, &id, entity)?);
        }
        Ok(rows)
    }
}

/// The rows of one Attachment's whole log.
fn file_rows(
    conn: &Connection,
    item: &ItemRef,
    id: &str,
    item_entity: &str,
) -> AppResult<Vec<Row>> {
    let records = changelog::read(conn, ENTITY, id)?;
    let mut rows = Vec::new();
    // Whether the latest delete came with its owner's (so its return with the owner is no row).
    let mut with_owner = false;
    for record in &records {
        let snapshot = &record.snapshot;
        let name = text_of(snapshot, "name").unwrap_or_default();
        let (kind, line) = match record.op.as_str() {
            "create" => (ATTACHED, format!("Attached {name}")),
            "delete" => {
                with_owner = went_with_item(conn, item_entity, &item.id, record);
                if with_owner {
                    continue;
                }
                (REMOVED, format!("Removed {name}"))
            }
            "restore" if with_owner => continue,
            "restore" => (ATTACHED, format!("Restored {name}")),
            _ => continue,
        };
        // A back-filled create is the file's existence, not an event.
        if record.backfilled {
            continue;
        }
        rows.push(Row::of_record(item, record, kind, line));
    }
    Ok(rows)
}

/// Whether the file's delete was stamped with the same time as a delete of the item it is on (a
/// Task's, an Entry's), or of the Comment it is on: an owner's delete takes its files with it.
fn went_with_item(conn: &Connection, item_entity: &str, item_id: &str, record: &Record) -> bool {
    let Some(stamp) = record
        .snapshot
        .get("deleted_at")
        .and_then(serde_json::Value::as_i64)
    else {
        return false;
    };
    let owner_entity = match text_of(&record.snapshot, "owner_kind") {
        Some(attach::COMMENT) => Some(("todo_comment", text_of(&record.snapshot, "owner_id"))),
        _ => None,
    };
    let stamped = |entity: &str, id: &str| {
        changelog::read(conn, entity, id).is_ok_and(|log| {
            log.iter().any(|r| {
                r.op == "delete"
                    && r.snapshot
                        .get("deleted_at")
                        .and_then(serde_json::Value::as_i64)
                        == Some(stamp)
            })
        })
    };
    stamped(item_entity, item_id)
        || owner_entity.is_some_and(|(entity, id)| id.is_some_and(|id| stamped(entity, id)))
}
