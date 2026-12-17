//! The AI Module's side of the sync contract (ADR 0017, ADR 0019): which entities sync and how each
//! field merges, the change-log record every write makes, and the backfill of rows that predate
//! the log. Providers, keys, usage and the visible Branch are not here at all: they stay on the
//! device. Question and answer text must never reach a log line.

use mnemora_core::changelog::{self, Change, ChangeOp, Unlogged};
use mnemora_core::error::AppResult;
use mnemora_core::syncable::{SyncEntity, SyncField};
use rusqlite::{Connection, OptionalExtension};
use serde_json::{Value, json};

use crate::MODULE_ID;

/// The change-log entity of a Conversation's header.
pub const CONVERSATION: &str = "ai_conversation";
/// The change-log entity of one entry of a Conversation.
pub const ENTRY: &str = "ai_entry";
/// The change-log entity of a Saved question.
pub const SAVED: &str = "ai_saved_question";
/// The change-log entity of a Reflection.
pub const REFLECTION: &str = "ai_reflection";
/// The change-log entity of a dismissed Next item.
pub const DISMISSAL: &str = "ai_next_dismissal";

const PROVIDER: &str = "provider";
/// Everything one making of a Reflection says. It travels whole, so the verdict a device shows
/// always belongs to the body and the Next beside it.
const MADE: &str = "made";
/// A dismissal's day, what was done with the item and whether it was taken back: the latest
/// action wins as a whole.
const DISMISSED: &str = "dismissed";

/// A Conversation's header. The title is text. The Provider and Model it last used travel as one
/// group, so the name and Model a device shows always come from the same record. Provider ids
/// name this device's own Providers; a device that lacks one asks for a Provider of its own.
pub(crate) const CONVERSATION_SCHEMA: SyncEntity = SyncEntity {
    name: CONVERSATION,
    fields: &[
        SyncField::text("title"),
        SyncField::value("provider_id").in_group(PROVIDER),
        SyncField::value("provider_name").in_group(PROVIDER),
        SyncField::value("model").in_group(PROVIDER),
        SyncField::value("created_at"),
        SyncField::value("deleted_at"),
        SyncField::derived("updated_at"),
    ],
};

/// An entry is written once and never changes (ADR 0019): every field is fixed at creation.
pub(crate) const ENTRY_SCHEMA: SyncEntity = SyncEntity {
    name: ENTRY,
    fields: &[
        SyncField::value("conversation_id"),
        SyncField::value("parent_id"),
        SyncField::value("kind"),
        SyncField::value("payload"),
        SyncField::value("created_at"),
    ],
};

/// A Saved question: its text is text, its place is an order key, and deletion is a value so
/// that Undo can bring it back.
pub(crate) const SAVED_SCHEMA: SyncEntity = SyncEntity {
    name: SAVED,
    fields: &[
        SyncField::text("text"),
        SyncField::order("sort_key"),
        SyncField::value("created_at"),
        SyncField::value("deleted_at"),
        SyncField::derived("updated_at"),
    ],
};

/// A Reflection: its period is fixed at creation and the id is derived from it. What a making says
/// is one group of values, so the Reflection made last wins whole (no field mixes two makings and
/// no text Conflict is raised: it is the AI's text, not the person's).
pub(crate) const REFLECTION_SCHEMA: SyncEntity = SyncEntity {
    name: REFLECTION,
    fields: &[
        SyncField::value("kind"),
        SyncField::value("start_date"),
        SyncField::value("end_date"),
        SyncField::value("verdict").in_group(MADE),
        SyncField::value("body").in_group(MADE),
        SyncField::value("next").in_group(MADE),
        SyncField::value("sources").in_group(MADE),
        SyncField::value("made_at").in_group(MADE),
        SyncField::value("provider_name").in_group(MADE),
        SyncField::value("model").in_group(MADE),
        SyncField::value("made_from").in_group(MADE),
        SyncField::derived("updated_at"),
    ],
};

/// A dismissed Next item: the key names it (the id is derived from the key), and dismissing or
/// taking back is the latest action across devices. Different items never meet, so two devices'
/// dismissals are a union.
pub(crate) const DISMISSAL_SCHEMA: SyncEntity = SyncEntity {
    name: DISMISSAL,
    fields: &[
        SyncField::value("key"),
        SyncField::value("dismissed_on").in_group(DISMISSED),
        SyncField::value("dismissed_at").in_group(DISMISSED),
        SyncField::value("deleted_at").in_group(DISMISSED),
        SyncField::value("action").in_group(DISMISSED),
        SyncField::value("target_kind").in_group(DISMISSED),
        SyncField::value("target_id").in_group(DISMISSED),
        SyncField::value("detail").in_group(DISMISSED),
        SyncField::value("targets").in_group(DISMISSED),
        SyncField::derived("updated_at"),
    ],
};

/// Records what a write did to a Conversation's header: its full state after the write.
pub(crate) fn log_conversation(conn: &Connection, id: &str, op: ChangeOp) -> AppResult<()> {
    let snapshot = conversation_snapshot(conn, id)?;
    record(conn, CONVERSATION, id, op, snapshot)
}

/// Records a new entry. Entries are only ever created.
pub(crate) fn log_entry(conn: &Connection, id: &str) -> AppResult<()> {
    let snapshot = entry_snapshot(conn, id)?;
    record(conn, ENTRY, id, ChangeOp::Create, snapshot)
}

/// Records what a write did to a Saved question: its full state after the write.
pub(crate) fn log_saved(conn: &Connection, id: &str, op: ChangeOp) -> AppResult<()> {
    let snapshot = saved_snapshot(conn, id)?;
    record(conn, SAVED, id, op, snapshot)
}

/// Records what a write did to a Reflection: its full state after the write.
pub(crate) fn log_reflection(conn: &Connection, id: &str, op: ChangeOp) -> AppResult<()> {
    let snapshot = reflection_snapshot(conn, id)?;
    record(conn, REFLECTION, id, op, snapshot)
}

/// Records what a write did to a dismissal: its full state after the write.
pub(crate) fn log_dismissal(conn: &Connection, id: &str, op: ChangeOp) -> AppResult<()> {
    let snapshot = dismissal_snapshot(conn, id)?;
    record(conn, DISMISSAL, id, op, snapshot)
}

fn record(
    conn: &Connection,
    entity: &str,
    id: &str,
    op: ChangeOp,
    snapshot: Value,
) -> AppResult<()> {
    changelog::record(
        conn,
        &Change {
            module: MODULE_ID.into(),
            entity: entity.into(),
            entity_id: id.into(),
            op,
            session_id: None,
            snapshot,
        },
    )
}

/// A Conversation's header as the change log holds it, deleted or not.
pub(crate) fn conversation_snapshot(conn: &Connection, id: &str) -> AppResult<Value> {
    Ok(conn.query_row(
        "SELECT title, provider_id, provider_name, model, created_at, updated_at, deleted_at
         FROM ai_conversations WHERE id = ?1",
        [id],
        |r| {
            Ok(json!({
                "title": r.get::<_, String>(0)?,
                "provider_id": r.get::<_, Option<String>>(1)?,
                "provider_name": r.get::<_, Option<String>>(2)?,
                "model": r.get::<_, Option<String>>(3)?,
                "created_at": r.get::<_, i64>(4)?,
                "updated_at": r.get::<_, i64>(5)?,
                "deleted_at": r.get::<_, Option<i64>>(6)?,
            }))
        },
    )?)
}

/// An entry as the change log holds it.
pub(crate) fn entry_snapshot(conn: &Connection, id: &str) -> AppResult<Value> {
    Ok(conn.query_row(
        "SELECT conversation_id, parent_id, kind, payload, created_at FROM ai_entries WHERE id = ?1",
        [id],
        |r| {
            Ok(json!({
                "conversation_id": r.get::<_, String>(0)?,
                "parent_id": r.get::<_, Option<String>>(1)?,
                "kind": r.get::<_, String>(2)?,
                "payload": r.get::<_, String>(3)?,
                "created_at": r.get::<_, i64>(4)?,
            }))
        },
    )?)
}

/// A Saved question as the change log holds it, deleted or not.
pub(crate) fn saved_snapshot(conn: &Connection, id: &str) -> AppResult<Value> {
    Ok(conn.query_row(
        "SELECT text, sort_key, created_at, updated_at, deleted_at FROM ai_saved_questions
         WHERE id = ?1",
        [id],
        |r| {
            Ok(json!({
                "text": r.get::<_, String>(0)?,
                "sort_key": r.get::<_, String>(1)?,
                "created_at": r.get::<_, i64>(2)?,
                "updated_at": r.get::<_, i64>(3)?,
                "deleted_at": r.get::<_, Option<i64>>(4)?,
            }))
        },
    )?)
}

/// A Reflection as the change log holds it. Its Next and Sources are JSON values, not text.
pub(crate) fn reflection_snapshot(conn: &Connection, id: &str) -> AppResult<Value> {
    let (mut snapshot, next, sources) = conn.query_row(
        "SELECT kind, start_date, end_date, verdict, body, made_at, provider_name, model,
                made_from, updated_at, next, sources
         FROM ai_reflections WHERE id = ?1",
        [id],
        |r| {
            Ok((
                json!({
                    "kind": r.get::<_, String>(0)?,
                    "start_date": r.get::<_, String>(1)?,
                    "end_date": r.get::<_, String>(2)?,
                    "verdict": r.get::<_, String>(3)?,
                    "body": r.get::<_, String>(4)?,
                    "made_at": r.get::<_, i64>(5)?,
                    "provider_name": r.get::<_, String>(6)?,
                    "model": r.get::<_, String>(7)?,
                    "made_from": r.get::<_, Option<i64>>(8)?,
                    "updated_at": r.get::<_, i64>(9)?,
                }),
                r.get::<_, String>(10)?,
                r.get::<_, String>(11)?,
            ))
        },
    )?;
    let parse = |text: &str| serde_json::from_str::<Value>(text).unwrap_or_else(|_| json!([]));
    snapshot["next"] = parse(&next);
    snapshot["sources"] = parse(&sources);
    Ok(snapshot)
}

/// A dismissal as the change log holds it, taken back or not.
pub(crate) fn dismissal_snapshot(conn: &Connection, id: &str) -> AppResult<Value> {
    Ok(conn.query_row(
        "SELECT key, dismissed_on, dismissed_at, updated_at, deleted_at, action, target_kind,
                target_id, detail, targets
         FROM ai_next_dismissals WHERE id = ?1",
        [id],
        |r| {
            Ok(json!({
                "key": r.get::<_, String>(0)?,
                "dismissed_on": r.get::<_, String>(1)?,
                "dismissed_at": r.get::<_, i64>(2)?,
                "updated_at": r.get::<_, i64>(3)?,
                "deleted_at": r.get::<_, Option<i64>>(4)?,
                "action": r.get::<_, Option<String>>(5)?,
                "target_kind": r.get::<_, Option<String>>(6)?,
                "target_id": r.get::<_, Option<String>>(7)?,
                "detail": r.get::<_, Option<String>>(8)?,
                "targets": r.get::<_, Option<String>>(9)?,
            }))
        },
    )?)
}

/// The kind, start and end of a Reflection that exists here.
pub(crate) fn reflection_period(
    conn: &Connection,
    id: &str,
) -> AppResult<Option<(crate::types::ReflectionKind, String, String)>> {
    Ok(conn
        .query_row(
            "SELECT kind, start_date, end_date FROM ai_reflections WHERE id = ?1",
            [id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?
        .and_then(|(kind, start, end)| {
            Some((crate::types::ReflectionKind::parse(&kind)?, start, end))
        }))
}

/// Logs every Conversation, entry and Saved question (deleted ones included) whose state the log
/// lacks: rows from before the AI Module synced. Conversations first, then entries in the order
/// they were written (so a parent is met before its follower), then Saved questions, Reflections and dismissals. Sync calls
/// this before it first reads the log.
pub(crate) fn backfill(conn: &Connection) -> AppResult<()> {
    let conversations = ids_with_time(
        conn,
        "SELECT id, updated_at, created_at FROM ai_conversations ORDER BY created_at, rowid",
    )?;
    let mut rows = Vec::new();
    for (id, ms, created) in &conversations {
        rows.push(unlogged(
            CONVERSATION,
            id,
            conversation_snapshot(conn, id)?,
            *ms,
            Vec::new(),
            *created,
        ));
    }
    let mut written = changelog::backfill(conn, &CONVERSATION_SCHEMA, rows)?;

    let entries = entries_in_order(conn)?;
    let mut rows = Vec::new();
    for (id, conversation, parent, created_at) in &entries {
        let mut after = vec![(CONVERSATION, conversation.as_str())];
        if let Some(parent) = parent {
            after.push((ENTRY, parent.as_str()));
        }
        rows.push(unlogged(
            ENTRY,
            id,
            entry_snapshot(conn, id)?,
            *created_at,
            after,
            *created_at,
        ));
    }
    written += changelog::backfill(conn, &ENTRY_SCHEMA, rows)?;

    let saved = ids_with_time(
        conn,
        "SELECT id, updated_at, created_at FROM ai_saved_questions ORDER BY created_at, rowid",
    )?;
    let mut rows = Vec::new();
    for (id, ms, created) in &saved {
        rows.push(unlogged(
            SAVED,
            id,
            saved_snapshot(conn, id)?,
            *ms,
            Vec::new(),
            *created,
        ));
    }
    written += changelog::backfill(conn, &SAVED_SCHEMA, rows)?;

    let reflections = ids_with_time(
        conn,
        "SELECT id, updated_at, made_at FROM ai_reflections ORDER BY made_at, rowid",
    )?;
    let mut rows = Vec::new();
    for (id, ms, made_at) in &reflections {
        rows.push(unlogged(
            REFLECTION,
            id,
            reflection_snapshot(conn, id)?,
            *ms,
            Vec::new(),
            *made_at,
        ));
    }
    written += changelog::backfill(conn, &REFLECTION_SCHEMA, rows)?;

    let dismissals = ids_with_time(
        conn,
        "SELECT id, updated_at, dismissed_at FROM ai_next_dismissals ORDER BY dismissed_at, rowid",
    )?;
    let mut rows = Vec::new();
    for (id, ms, at) in &dismissals {
        rows.push(unlogged(
            DISMISSAL,
            id,
            dismissal_snapshot(conn, id)?,
            *ms,
            Vec::new(),
            *at,
        ));
    }
    written += changelog::backfill(conn, &DISMISSAL_SCHEMA, rows)?;

    if written > 0 {
        tracing::info!(target: "sync", records = written, "AI rows missing from the change log were added");
    }
    Ok(())
}

fn unlogged<'a>(
    entity: &str,
    id: &str,
    snapshot: Value,
    ms: i64,
    after: Vec<(&'a str, &'a str)>,
    created_ms: i64,
) -> Unlogged<'a> {
    Unlogged {
        change: Change {
            module: MODULE_ID.into(),
            entity: entity.into(),
            entity_id: id.into(),
            op: ChangeOp::Update,
            session_id: None,
            snapshot,
        },
        ms,
        after,
        needs_create: true,
        created_ms: Some(created_ms),
    }
}

fn ids_with_time(conn: &Connection, sql: &str) -> AppResult<Vec<(String, i64, i64)>> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// An entry's id, Conversation, the entry it follows, and when it was written.
type EntryRow = (String, String, Option<String>, i64);

/// Every entry as `(id, conversation, parent, created_at)`, in the order they were written.
fn entries_in_order(conn: &Connection) -> AppResult<Vec<EntryRow>> {
    let mut stmt = conn.prepare(
        "SELECT id, conversation_id, parent_id, created_at FROM ai_entries ORDER BY created_at, rowid",
    )?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Whether a row with this id exists in `table` (deleted rows count).
pub(crate) fn exists(conn: &Connection, table: &str, id: &str) -> AppResult<bool> {
    Ok(conn
        .query_row(&format!("SELECT 1 FROM {table} WHERE id = ?1"), [id], |r| {
            r.get::<_, i64>(0)
        })
        .optional()?
        .is_some())
}
