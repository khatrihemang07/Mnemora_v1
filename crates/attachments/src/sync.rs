//! Attachments' side of the sync contract (ADR 0017, 0030): an Attachment row syncs like any
//! record; the file travels over its own channel afterwards. File names never reach a log line.
//!
//! Which fields merge how:
//! - `name` is a Value (newest wins): it is a label, not prose.
//! - `sort_key` is an Order.
//! - What the row is about (`owner_kind`, `owner_id`, `item_id`, `sha256`, `mime`, `size`, the
//!   image size and `created_at`) never changes after the row is made; they are Values so a
//!   creation arrives whole, and an update that names one is applied as it comes.
//! - `deleted_at` is a Value.
//! - `updated_at` is derived and recomputed here.

use mnemora_core::attach;
use mnemora_core::changelog::{Change, ChangeOp, Unlogged};
use mnemora_core::db::physical_now;
use mnemora_core::error::AppResult;
use mnemora_core::paths::is_sha256_hex;
use mnemora_core::syncable::{Applied, RemoteChange, SyncEntity, SyncField};
use rusqlite::Connection;
use serde_json::{Map, Value};

use crate::MODULE_ID;
use crate::row::{self, Stored};
use crate::service::{ENTITY, snapshot_of};

/// Everything Attachments syncs.
pub(crate) const ENTITIES: &[SyncEntity] = &[ATTACHMENT];

/// The Attachment entity's fields and how each merges.
pub(crate) const ATTACHMENT: SyncEntity = SyncEntity {
    name: ENTITY,
    fields: &[
        SyncField::value("owner_kind"),
        SyncField::value("owner_id"),
        SyncField::value("item_id"),
        SyncField::value("sha256"),
        SyncField::value("name"),
        SyncField::value("mime"),
        SyncField::value("size"),
        SyncField::value("width"),
        SyncField::value("height"),
        SyncField::order("sort_key"),
        SyncField::value("created_at"),
        SyncField::value("deleted_at"),
        SyncField::derived("updated_at"),
    ],
};

/// Logs every row (deleted ones included) whose state the change log lacks (`Module::backfill_log`).
pub(crate) fn backfill(conn: &Connection) -> AppResult<()> {
    let mut unlogged = Vec::new();
    for stored in row::every(conn)? {
        unlogged.push(Unlogged {
            change: Change {
                module: MODULE_ID.into(),
                entity: ENTITY.into(),
                entity_id: stored.id.clone(),
                op: ChangeOp::Update,
                session_id: None,
                snapshot: snapshot_of(&stored)?,
            },
            ms: stored.updated_at,
            after: Vec::new(),
            needs_create: true,
            created_ms: Some(stored.created_at),
        });
    }
    mnemora_core::changelog::backfill(conn, &ATTACHMENT, unlogged)?;
    Ok(())
}

/// A received `deleted_at`: when, or none for "not deleted".
struct Deleted(Option<i64>);

/// A received image width or height: a size, or none for "not an image".
struct Dimension(Option<i64>);

/// What a set of received fields would write, every unit already checked. A bad value (a bug
/// or a hostile peer) is left out.
#[derive(Default)]
struct Patch {
    owner_kind: Option<String>,
    owner_id: Option<String>,
    item_id: Option<String>,
    sha256: Option<String>,
    name: Option<String>,
    mime: Option<String>,
    size: Option<i64>,
    width: Option<Dimension>,
    height: Option<Dimension>,
    sort_key: Option<String>,
    created_at: Option<i64>,
    deleted_at: Option<Deleted>,
}

impl Patch {
    fn read(fields: &Map<String, Value>) -> Self {
        let text = |k: &str| {
            fields
                .get(k)
                .and_then(Value::as_str)
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
        };
        let dimension = |k: &str| match fields.get(k) {
            Some(Value::Null) => Some(Dimension(None)),
            Some(v) => v.as_i64().filter(|n| *n > 0).map(|n| Dimension(Some(n))),
            None => None,
        };
        Self {
            owner_kind: text("owner_kind").filter(|k| attach::is_owner_kind(k)),
            owner_id: text("owner_id"),
            item_id: text("item_id"),
            sha256: text("sha256").filter(|s| is_sha256_hex(s)),
            name: text("name").filter(|n| !n.trim().is_empty()),
            mime: text("mime"),
            size: fields.get("size").and_then(Value::as_i64).filter(|n| {
                (1..=i64::try_from(attach::MAX_FILE_BYTES).unwrap_or(i64::MAX)).contains(n)
            }),
            width: dimension("width"),
            height: dimension("height"),
            sort_key: text("sort_key"),
            created_at: fields.get("created_at").and_then(Value::as_i64),
            deleted_at: match fields.get("deleted_at") {
                Some(Value::Null) => Some(Deleted(None)),
                Some(v) => v.as_i64().map(|at| Deleted(Some(at))),
                None => None,
            },
        }
    }
}

/// Applies the winning field values of one Attachment, creating it when it is new here.
pub(crate) fn apply(conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
    let id = change.entity_id;
    let patch = Patch::read(change.fields);
    let before = row::get_any(conn, id)?;
    let before_snapshot = before.as_ref().map(snapshot_of).transpose()?;

    if before.is_none() {
        // A row can only be made from its first record, which carries all of these.
        let (
            Some(owner_kind),
            Some(owner_id),
            Some(item_id),
            Some(sha256),
            Some(name),
            Some(mime),
            Some(size),
            Some(sort_key),
            Some(created_at),
        ) = (
            &patch.owner_kind,
            &patch.owner_id,
            &patch.item_id,
            &patch.sha256,
            &patch.name,
            &patch.mime,
            patch.size,
            &patch.sort_key,
            patch.created_at,
        )
        else {
            tracing::debug!(target: "sync", attachment = id, "record for an unknown Attachment without its creation, kept for relay only");
            return Ok(Applied {
                snapshot: Value::Object(change.fields.clone()),
                changed: false,
                events: Vec::new(),
            });
        };
        row::insert(
            conn,
            &Stored {
                id: id.to_owned(),
                owner_kind: owner_kind.clone(),
                owner_id: owner_id.clone(),
                item_id: item_id.clone(),
                sha256: sha256.clone(),
                name: name.clone(),
                mime: mime.clone(),
                size,
                width: patch.width.as_ref().and_then(|d| d.0),
                height: patch.height.as_ref().and_then(|d| d.0),
                sort_key: sort_key.clone(),
                created_at,
                updated_at: physical_now(conn),
                deleted_at: patch.deleted_at.as_ref().and_then(|d| d.0),
            },
        )?;
    } else {
        write(conn, id, &patch)?;
    }

    let stored = row::get_any(conn, id)?.ok_or_else(|| {
        mnemora_core::error::AppError::new(
            mnemora_core::error::ErrorCode::Internal,
            "Attachment vanished while syncing",
        )
    })?;
    let snapshot = snapshot_of(&stored)?;
    let changed = before_snapshot.as_ref().map(strip_updated) != Some(strip_updated(&snapshot));
    let snapshot = if changed && before.is_some() {
        // `updated_at` is derived: it says when this device last changed the row.
        let now = physical_now(conn);
        row::update_columns(conn, id, &[("updated_at", &now)])?;
        snapshot_of(&Stored {
            updated_at: now,
            ..stored
        })?
    } else {
        snapshot
    };
    Ok(Applied {
        snapshot,
        changed,
        events: Vec::new(),
    })
}

fn write(conn: &Connection, id: &str, patch: &Patch) -> AppResult<()> {
    let mut sets: Vec<(&str, &dyn rusqlite::ToSql)> = Vec::new();
    // Only the checked units: the owner and the file never change after creation, but a record
    // that names them is applied as it comes (its group is whole).
    let strings = [
        ("owner_kind", &patch.owner_kind),
        ("owner_id", &patch.owner_id),
        ("item_id", &patch.item_id),
        ("sha256", &patch.sha256),
        ("name", &patch.name),
        ("mime", &patch.mime),
        ("sort_key", &patch.sort_key),
    ];
    for (column, value) in &strings {
        if let Some(v) = value {
            sets.push((column, v));
        }
    }
    if let Some(size) = &patch.size {
        sets.push(("size", size));
    }
    if let Some(width) = &patch.width {
        sets.push(("width", &width.0));
    }
    if let Some(height) = &patch.height {
        sets.push(("height", &height.0));
    }
    if let Some(created_at) = &patch.created_at {
        sets.push(("created_at", created_at));
    }
    if let Some(deleted_at) = &patch.deleted_at {
        sets.push(("deleted_at", &deleted_at.0));
    }
    row::update_columns(conn, id, &sets)
}

/// A snapshot without `updated_at`, which is derived and says nothing about what changed.
fn strip_updated(snapshot: &Value) -> Value {
    let mut copy = snapshot.clone();
    if let Some(fields) = copy.as_object_mut() {
        fields.remove("updated_at");
    }
    copy
}
