//! Takes AI records received from another device (Sync's side of the Module contract). The values
//! are written straight to the tables and never logged again: the record is already in the log.
//! Every field is checked as the app's own writes check it; a field that fails is left out.
//! Question and answer text must never reach a log line.

use mnemora_core::error::{AppError, AppResult, ErrorCode};
use mnemora_core::syncable::{Applied, RemoteChange};
use mnemora_core::util::now_ms;
use rusqlite::{Connection, ToSql, params};
use serde_json::{Map, Value};

use crate::reflections::{dismissal_id, reflection_id, validate};
use crate::sync::{self, CONVERSATION, DISMISSAL, ENTRY, REFLECTION, SAVED};
use crate::title::{validate_saved, validate_title};
use crate::types::{EntryPayload, NewReflection, ReflectionKind};

/// Applies the winning fields of one AI record, creating its row when it is new here.
pub(crate) fn apply(conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
    match change.entity {
        CONVERSATION => conversation(conn, change),
        ENTRY => entry(conn, change),
        SAVED => saved(conn, change),
        REFLECTION => reflection(conn, change),
        DISMISSAL => dismissal(conn, change),
        _ => Err(AppError::new(
            ErrorCode::Internal,
            "The AI Module does not sync that kind of record",
        )),
    }
}

/// What a record that cannot be made here yet leaves behind: nothing in the tables, the fields
/// kept for relay only (the change log has them).
fn relay(change: &RemoteChange<'_>) -> Applied {
    Applied {
        snapshot: Value::Object(change.fields.clone()),
        changed: false,
        events: Vec::new(),
    }
}

/// A text field that is present and checked.
fn text(fields: &Map<String, Value>, key: &str) -> Option<String> {
    fields.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// A whole number that is present.
fn number(fields: &Map<String, Value>, key: &str) -> Option<i64> {
    fields.get(key).and_then(Value::as_i64)
}

/// A value a record sends for a column: the value itself, or null, which clears the column.
enum Sent<T> {
    Null,
    Value(T),
}

impl<T> Sent<T> {
    /// The column's new value: `None` clears it.
    fn into_column(self) -> Option<T> {
        match self {
            Self::Null => None,
            Self::Value(value) => Some(value),
        }
    }
}

/// A nullable whole number the record sends, or none when it sends nothing usable.
fn nullable_number(fields: &Map<String, Value>, key: &str) -> Option<Sent<i64>> {
    match fields.get(key)? {
        Value::Null => Some(Sent::Null),
        other => other.as_i64().map(Sent::Value),
    }
}

/// A nullable text the record sends, or none when it sends nothing usable.
fn nullable_text(fields: &Map<String, Value>, key: &str) -> Option<Sent<String>> {
    match fields.get(key)? {
        Value::Null => Some(Sent::Null),
        Value::String(s) => Some(Sent::Value(s.clone())),
        _ => None,
    }
}

/// Writes one column of a row.
fn set<T: ToSql>(
    conn: &Connection,
    table: &str,
    id: &str,
    column: &str,
    value: T,
) -> AppResult<()> {
    conn.execute(
        &format!("UPDATE {table} SET {column} = ?2 WHERE id = ?1"),
        params![id, value],
    )?;
    Ok(())
}

/// Moves a changed row's derived `updated_at` forward, never backwards.
fn touch(conn: &Connection, table: &str, id: &str) -> AppResult<()> {
    conn.execute(
        &format!("UPDATE {table} SET updated_at = MAX(?2, updated_at + 1) WHERE id = ?1"),
        params![id, now_ms()],
    )?;
    Ok(())
}

/// The snapshot of a record without its derived `updated_at`, to tell whether it changed.
fn comparable(mut snapshot: Value) -> Value {
    if let Some(fields) = snapshot.as_object_mut() {
        fields.remove("updated_at");
    }
    snapshot
}

fn conversation(conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
    let id = change.entity_id;
    let f = change.fields;
    let title = text(f, "title").and_then(|t| validate_title(&t).ok());
    let created_at = number(f, "created_at");
    let existed = sync::exists(conn, "ai_conversations", id)?;
    let before = if existed {
        Some(comparable(sync::conversation_snapshot(conn, id)?))
    } else {
        None
    };
    if !existed {
        // A Conversation can only be made from a record that carries its title and start.
        let (Some(title), Some(created_at)) = (&title, created_at) else {
            tracing::debug!(target: "sync", "an AI Conversation record without its creation, kept for relay only");
            return Ok(relay(change));
        };
        // Its last change is its start until an entry or a header change says otherwise, as it is
        // on the device that made it.
        conn.execute(
            "INSERT INTO ai_conversations(id, title, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
            params![id, title, created_at],
        )?;
    }
    if let Some(title) = &title {
        set(conn, "ai_conversations", id, "title", title)?;
    }
    if let Some(created_at) = created_at {
        set(conn, "ai_conversations", id, "created_at", created_at)?;
    }
    if let Some(deleted_at) = nullable_number(f, "deleted_at") {
        set(
            conn,
            "ai_conversations",
            id,
            "deleted_at",
            deleted_at.into_column(),
        )?;
    }
    // The Provider group arrives whole or not at all.
    let provider = (|| {
        Some((
            nullable_text(f, "provider_id")?.into_column(),
            nullable_text(f, "provider_name")?.into_column(),
            nullable_text(f, "model")?.into_column(),
        ))
    })();
    if let Some((provider_id, provider_name, model)) = provider {
        conn.execute(
            "UPDATE ai_conversations SET provider_id = ?2, provider_name = ?3, model = ?4 WHERE id = ?1",
            params![id, provider_id, provider_name, model],
        )?;
    }
    let after = sync::conversation_snapshot(conn, id)?;
    // A header change does not move `updated_at`: the device that made it does not either.
    let changed = before.as_ref() != Some(&comparable(after.clone()));
    Ok(Applied {
        snapshot: after,
        changed,
        events: Vec::new(),
    })
}

/// An entry as received and checked: its kind must be the kind its payload says, and the payload
/// must be one the app can read.
struct NewEntry {
    conversation: String,
    parent: Option<String>,
    kind: String,
    payload: String,
    created_at: i64,
}

fn read_entry(fields: &Map<String, Value>) -> Option<NewEntry> {
    let payload = text(fields, "payload")?;
    let value: Value = serde_json::from_str(&payload).ok()?;
    let kind = text(fields, "kind")?;
    if value.get("kind")?.as_str()? != kind {
        return None;
    }
    serde_json::from_str::<EntryPayload>(&payload).ok()?;
    Some(NewEntry {
        conversation: text(fields, "conversation_id")?,
        parent: nullable_text(fields, "parent_id")?.into_column(),
        kind,
        payload,
        created_at: number(fields, "created_at")?,
    })
}

fn entry(conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
    let Some(new) = read_entry(change.fields) else {
        tracing::debug!(target: "sync", "an AI entry record that does not read, kept for relay only");
        return Ok(relay(change));
    };
    // The Conversation (deleted is fine) and the entry it follows must be here first.
    let parent_here = match &new.parent {
        Some(parent) => sync::exists(conn, "ai_entries", parent)?,
        None => true,
    };
    if !parent_here || !sync::exists(conn, "ai_conversations", &new.conversation)? {
        tracing::debug!(target: "sync", "an AI entry whose Conversation or entry is not here yet, kept for relay only");
        return Ok(relay(change));
    }
    let written = conn.execute(
        "INSERT OR IGNORE INTO ai_entries(id, conversation_id, parent_id, kind, payload, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            change.entity_id,
            new.conversation,
            new.parent,
            new.kind,
            new.payload,
            new.created_at
        ],
    )?;
    if written > 0 {
        // An answer moves its Conversation to the top of the history, as it does on the device that
        // wrote it (where the Conversation is touched with the entry's time).
        conn.execute(
            "UPDATE ai_conversations SET updated_at = MAX(updated_at, ?2) WHERE id = ?1",
            params![new.conversation, new.created_at],
        )?;
    }
    Ok(Applied {
        snapshot: sync::entry_snapshot(conn, change.entity_id)?,
        changed: written > 0,
        events: Vec::new(),
    })
}

fn saved(conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
    let id = change.entity_id;
    let f = change.fields;
    let text_value = text(f, "text").and_then(|t| validate_saved(&t).ok());
    let sort_key = text(f, "sort_key").filter(|k| !k.is_empty());
    let created_at = number(f, "created_at");
    let existed = sync::exists(conn, "ai_saved_questions", id)?;
    let before = if existed {
        Some(comparable(sync::saved_snapshot(conn, id)?))
    } else {
        None
    };
    if !existed {
        // A Saved question can only be made from a record that carries its text, place and start.
        let (Some(text_value), Some(sort_key), Some(created_at)) =
            (&text_value, &sort_key, created_at)
        else {
            tracing::debug!(target: "sync", "an AI Saved question record without its creation, kept for relay only");
            return Ok(relay(change));
        };
        conn.execute(
            "INSERT INTO ai_saved_questions(id, text, sort_key, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, text_value, sort_key, created_at, now_ms()],
        )?;
    }
    if let Some(text_value) = &text_value {
        set(conn, "ai_saved_questions", id, "text", text_value)?;
    }
    if let Some(sort_key) = &sort_key {
        set(conn, "ai_saved_questions", id, "sort_key", sort_key)?;
    }
    if let Some(created_at) = created_at {
        set(conn, "ai_saved_questions", id, "created_at", created_at)?;
    }
    if let Some(deleted_at) = nullable_number(f, "deleted_at") {
        set(
            conn,
            "ai_saved_questions",
            id,
            "deleted_at",
            deleted_at.into_column(),
        )?;
    }
    let after = sync::saved_snapshot(conn, id)?;
    let changed = before.as_ref() != Some(&comparable(after.clone()));
    if changed && existed {
        touch(conn, "ai_saved_questions", id)?;
    }
    Ok(Applied {
        snapshot: after,
        changed,
        events: Vec::new(),
    })
}

/// What one making of a Reflection says, as received and checked. Everything but the Provider-free
/// optional `made_from` must be there, and a Next or Sources list that does not read fails it.
/// A list the record sends, if it reads.
fn list<T: serde::de::DeserializeOwned>(f: &Map<String, Value>, key: &str) -> Option<Vec<T>> {
    serde_json::from_value(f.get(key)?.clone()).ok()
}

fn read_made(
    f: &Map<String, Value>,
    kind: ReflectionKind,
    start: &str,
    end: &str,
) -> Option<NewReflection> {
    validate(&NewReflection {
        kind,
        start_date: start.to_owned(),
        end_date: end.to_owned(),
        verdict: text(f, "verdict")?,
        body: text(f, "body")?,
        next: list(f, "next")?,
        sources: list(f, "sources")?,
        made_at: number(f, "made_at")?,
        provider_name: text(f, "provider_name")?,
        model: text(f, "model")?,
        // A record from before the field existed carries none.
        made_from: nullable_number(f, "made_from").and_then(|sent| match sent {
            Sent::Null => None,
            Sent::Value(v) => Some(v),
        }),
    })
    .ok()
}

fn reflection(conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
    let id = change.entity_id;
    let f = change.fields;
    let existing = sync::reflection_period(conn, id)?;
    let before = existing
        .as_ref()
        .map(|_| sync::reflection_snapshot(conn, id))
        .transpose()?
        .map(comparable);
    // The period is fixed at creation, and the id must be the one the period derives.
    let period = match &existing {
        Some(period) => Some(period.clone()),
        None => (|| {
            let kind = ReflectionKind::parse(&text(f, "kind")?)?;
            let (start, end) = (text(f, "start_date")?, text(f, "end_date")?);
            (reflection_id(kind, &start) == id).then_some((kind, start, end))
        })(),
    };
    let Some((kind, start, end)) = period else {
        tracing::debug!(target: "sync", "an AI Reflection record without a period it can be made from, kept for relay only");
        return Ok(relay(change));
    };
    let made = read_made(f, kind, &start, &end);
    match (&existing, &made) {
        (None, None) => {
            tracing::debug!(target: "sync", "an AI Reflection record that does not read, kept for relay only");
            return Ok(relay(change));
        }
        (None, Some(made)) => {
            conn.execute(
                "INSERT INTO ai_reflections(id, kind, start_date, end_date, verdict, body, next, sources,
                                            made_at, provider_name, model, made_from, updated_at)
                 VALUES(?1, ?2, ?3, ?4, '', '', '[]', '[]', ?5, '', '', NULL, ?6)",
                params![id, kind.as_str(), start, end, made.made_at, now_ms()],
            )?;
        }
        _ => {}
    }
    if let Some(made) = &made {
        conn.execute(
            "UPDATE ai_reflections SET end_date = ?2, verdict = ?3, body = ?4, next = ?5, sources = ?6,
                    made_at = ?7, provider_name = ?8, model = ?9, made_from = ?10 WHERE id = ?1",
            params![
                id,
                made.end_date,
                made.verdict,
                made.body,
                serde_json::to_string(&made.next).unwrap_or_else(|_| "[]".into()),
                serde_json::to_string(&made.sources).unwrap_or_else(|_| "[]".into()),
                made.made_at,
                made.provider_name,
                made.model,
                made.made_from
            ],
        )?;
    }
    let after = sync::reflection_snapshot(conn, id)?;
    let changed = before.as_ref() != Some(&comparable(after.clone()));
    if changed && existing.is_some() {
        touch(conn, "ai_reflections", id)?;
    }
    Ok(Applied {
        snapshot: after,
        changed,
        events: Vec::new(),
    })
}

fn dismissal(conn: &Connection, change: &RemoteChange<'_>) -> AppResult<Applied> {
    let id = change.entity_id;
    let f = change.fields;
    let key = text(f, "key").filter(|k| !k.is_empty() && dismissal_id(k) == id);
    let existed = sync::exists(conn, "ai_next_dismissals", id)?;
    let before = if existed {
        Some(comparable(sync::dismissal_snapshot(conn, id)?))
    } else {
        None
    };
    let day = text(f, "dismissed_on").filter(|d| mnemora_core::local_time::is_day(d));
    let at = number(f, "dismissed_at");
    if !existed {
        let (Some(key), Some(day), Some(at)) = (&key, &day, at) else {
            tracing::debug!(target: "sync", "an AI dismissal record without its creation, kept for relay only");
            return Ok(relay(change));
        };
        conn.execute(
            "INSERT INTO ai_next_dismissals(id, key, dismissed_on, dismissed_at, updated_at)
             VALUES(?1, ?2, ?3, ?4, ?5)",
            params![id, key, day, at, now_ms()],
        )?;
    }
    // What was done with the item: a record without it (a plain dismissal) clears it. An action
    // this build does not know is no action; a target needs both its parts.
    let action = text(f, "action").filter(|a| crate::types::HandledAction::parse(a).is_some());
    let target = action
        .as_ref()
        .and_then(|_| Some((text(f, "target_kind")?, text(f, "target_id")?)));
    let detail = action.as_ref().and_then(|_| text(f, "detail"));
    let targets = action.as_ref().and_then(|_| text(f, "targets"));
    // The group arrives whole or not at all.
    if let (Some(day), Some(at), Some(deleted_at)) = (&day, at, nullable_number(f, "deleted_at")) {
        conn.execute(
            "UPDATE ai_next_dismissals SET dismissed_on = ?2, dismissed_at = ?3, deleted_at = ?4,
                    action = ?5, target_kind = ?6, target_id = ?7, detail = ?8, targets = ?9
             WHERE id = ?1",
            params![
                id,
                day,
                at,
                deleted_at.into_column(),
                action,
                target.as_ref().map(|t| t.0.as_str()),
                target.as_ref().map(|t| t.1.as_str()),
                detail,
                targets,
            ],
        )?;
    }
    let after = sync::dismissal_snapshot(conn, id)?;
    let changed = before.as_ref() != Some(&comparable(after.clone()));
    if changed && existed {
        touch(conn, "ai_next_dismissals", id)?;
    }
    Ok(Applied {
        snapshot: after,
        changed,
        events: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use mnemora_core::changelog::ChangeOp;
    use mnemora_core::db::{self, migrate};
    use mnemora_core::module::CoreModule;
    use mnemora_core::settings::SettingsRegistry;
    use serde_json::json;

    use super::*;
    use crate::AiModule;

    fn fields(value: Value) -> Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    fn apply_to(conn: &Connection, id: &str, entity: &str, fields: &Map<String, Value>) -> Applied {
        let settings = SettingsRegistry::new();
        apply(
            conn,
            &RemoteChange {
                entity,
                entity_id: id,
                op: ChangeOp::Create,
                at: 1,
                fields,
                settings: &settings,
            },
        )
        .unwrap()
    }

    #[test]
    fn a_reflection_from_an_older_build_without_made_from_or_item_keys_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &AiModule], dir.path()).unwrap();
        let id = "reflection:day:2026-12-15";
        let sent = fields(json!({
            "kind": "day", "start_date": "2026-12-15", "end_date": "2026-12-15",
            "verdict": "A calm day.", "body": "Wrote a little.",
            "next": [{ "kind": "win", "line": "Three good days" }],
            "sources": [], "made_at": 5, "provider_name": "Local", "model": "haiku",
        }));
        let applied = apply_to(&conn, id, REFLECTION, &sent);
        assert!(applied.changed);
        assert_eq!(applied.snapshot["made_from"], Value::Null);
        assert_eq!(applied.snapshot["next"][0]["key"], "win:~three good days");

        // A record that does not name the period its id derives from is only relayed.
        let wrong = apply_to(&conn, "reflection:day:2026-01-01", REFLECTION, &sent);
        assert!(!wrong.changed);
        let rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM ai_reflections", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 1);
    }
}
