//! What this device does with a batch it receives: every record in one transaction that also
//! advances the version vector, so an interrupted exchange resumes exactly. Per record: the
//! clock is shown the sender's time, each unit of fields is compared with the clock held for
//! it, the Module writes the winners through its own repository, and the record is stored in
//! the change log as sent (origin device, origin sequence, clock) with a fresh local sequence.
//! Never log field values.

use std::collections::{BTreeMap, BTreeSet};

use mnemora_core::changelog::{self, ChangeOp, Mark, Remote};
use mnemora_core::db::physical_now;
use mnemora_core::editing;
use mnemora_core::hlc::{Stamp, Timestamp};
use mnemora_core::settings;
use mnemora_core::syncable::{FieldClass, RemoteChange, SyncEntity, SyncEvent};
use mnemora_core::util::now_ms;
use rusqlite::{Connection, Transaction, TransactionBehavior};
use serde_json::{Map, Value};

use crate::clocks;
use crate::conflicts;
use crate::error::SyncError;
use crate::held::{self, HeldUnit};
use crate::merge::{Verdict, decide};
use crate::pause::MAX_AHEAD_MS;
use crate::rebuild;
use crate::registry::Registry;
use crate::resolutions::{self, Folded, Unit};
use crate::sync_log;
use crate::texts;
use crate::vector;
use crate::wire::WireRecord;

/// What a batch did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// Records stored (duplicates and own records are not counted).
    pub stored: usize,
    /// Modules whose data visibly changed (Preferences are reported as events instead).
    pub changed: BTreeSet<String>,
    /// What the Modules report about the records they took: the hook where the Sync log and
    /// Resolved automatically will record List merges, Tasks put in the Inbox and the like.
    pub events: Vec<SyncEvent>,
    /// Order keys and Preferences the batch took, for the session's "Order & preferences" line.
    pub folded: Vec<Folded>,
    /// The Module and entity of every record stored, for the session's Sync log breakdown.
    pub moved: Vec<(String, String)>,
}

/// Applies `records` atomically: all of them, with the vector advanced, or none.
#[allow(clippy::too_many_lines)] // one pass over a batch: reads best in order
pub fn apply_batch(
    conn: &Connection,
    registry: &Registry,
    me: &str,
    mut records: Vec<WireRecord>,
) -> Result<Applied, SyncError> {
    // Clock order, whatever order they arrived in. A device's own clocks may run backwards along
    // its sequence (a backfilled row is stamped with its own time), so "already seen" is read
    // once per origin before the batch, not after each record: a record is not skipped because a
    // later one of its origin was applied first.
    records.sort_by(|a, b| {
        (a.hlc_ms, a.hlc_counter, &a.origin_device, a.origin_seq).cmp(&(
            b.hlc_ms,
            b.hlc_counter,
            &b.origin_device,
            b.origin_seq,
        ))
    });
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    // Nothing from further ahead than five minutes is stored or shown to the clock: it would win
    // every merge until real time caught up. The exchange stops (the transaction rolls back).
    let latest = physical_now(&tx).saturating_add(MAX_AHEAD_MS);
    let mut applied = Applied::default();
    let mut folded: BTreeSet<&str> = BTreeSet::new();
    let mut texts_to_settle: BTreeSet<(String, String, String)> = BTreeSet::new();
    // Editors that went away without letting go (their lease lapsed) hold nothing back now.
    let released = held::release_ready(&tx, registry, me, now_ms())?;
    applied.changed.extend(released.changed);
    applied.events.extend(released.events);
    let mut seen_before: BTreeMap<(String, String), i64> = BTreeMap::new();
    let mut taken: BTreeSet<(String, String, i64)> = BTreeSet::new();
    let mut retry = false;
    for record in &records {
        let (module, schema) = registry
            .find(&record.entity)
            .ok_or(SyncError::UnknownEntity)?;
        // A Preference belongs to the Module that registered its key, whatever Module owns the
        // entity.
        if module.id() != record.module && record.entity != settings::ENTITY {
            return Err(SyncError::Protocol("record names the wrong Module".into()));
        }
        let op = ChangeOp::parse(&record.op)
            .ok_or_else(|| SyncError::Protocol("record has an unknown operation".into()))?;
        // Ours are never sent back, and what the vector covers is already held.
        if record.origin_device == me {
            continue;
        }
        let key = (record.entity.clone(), record.origin_device.clone());
        if !seen_before.contains_key(&key) {
            let held = vector::seen(&tx, &record.entity, &record.origin_device)?;
            seen_before.insert(key.clone(), held);
        }
        let held_before = seen_before.get(&key).copied().unwrap_or(0);
        let again = !taken.insert((
            record.entity.clone(),
            record.origin_device.clone(),
            record.origin_seq,
        ));
        if record.origin_seq <= held_before || again {
            continue;
        }
        if record.hlc_ms > latest {
            // Sorted, so the last record is the newest: sync can resume once that one is allowed.
            let newest = records.last().map_or(record.hlc_ms, |r| r.hlc_ms);
            return Err(SyncError::ClockAhead {
                resumes_in_ms: newest - latest,
            });
        }
        if folded.insert(&record.entity) {
            clocks::fold(&tx, schema, me)?;
        }
        let mut decided = decide_fields(&tx, schema, record, op)?;
        // A record that makes a row is applied with what every stored record says, not only
        // with what it wins by clock: records for the row that came before it (and were kept
        // for relay, there being no row) hold the newer values, and the row needs them all.
        let rebuilds = rebuild::rebuilds(&record.entity, module.id());
        if op == ChangeOp::Create && rebuilds {
            decided.winners =
                rebuild::merged_fields(&tx, schema, me, &record.entity_id, Some(record))?;
        }
        retry |= op == ChangeOp::Create && rebuilds;
        let change = RemoteChange {
            entity: &record.entity,
            entity_id: &record.entity_id,
            op,
            at: record.at,
            fields: &decided.winners,
            settings: registry.settings(),
        };
        let outcome = module.apply_remote(&tx, &change)?;
        // A record the Module could not attach to a row (no snapshot of one) is looked at again
        // once the batch is in: what it waits for may be in it.
        retry |= rebuilds && outcome.snapshot.get("id").is_none();
        changelog::record_remote(
            &tx,
            &Remote {
                module: &record.module,
                entity: &record.entity,
                entity_id: &record.entity_id,
                op,
                session_id: record.session_id.as_deref(),
                at: record.at,
                origin_device: &record.origin_device,
                origin_seq: record.origin_seq,
                clock: Timestamp {
                    ms: record.hlc_ms,
                    counter: record.hlc_counter,
                },
                fields: &record.fields,
                prev: &record.prev,
                seen: record.seen.as_ref(),
                source: record.source.as_deref(),
                undo_of: record.undo_of.as_ref(),
                existed_at: record.existed_at,
                backfilled: record.backfilled,
            },
            &outcome.snapshot,
        )?;
        vector::advance(
            &tx,
            &record.entity,
            &record.origin_device,
            record.origin_seq,
        )?;
        held::stash(
            &tx,
            &record.entity,
            &record.entity_id,
            &Stamp {
                ms: record.hlc_ms,
                counter: record.hlc_counter,
                device: record.origin_device.clone(),
            },
            op,
            record.at,
            &decided.kept_back,
        )?;
        applied.stored += 1;
        applied
            .moved
            .push((record.module.clone(), record.entity.clone()));
        let first_event = applied.events.len();
        applied
            .events
            .extend(outcome.events.into_iter().map(|event| match event {
                // The Module cannot know who made the record.
                SyncEvent::TaskDeleted { task_id, title, .. } => SyncEvent::TaskDeleted {
                    task_id,
                    title,
                    device: Some(record.origin_device.clone()),
                },
                SyncEvent::EntryDeleted {
                    entry_id,
                    page_date,
                    ..
                } => SyncEvent::EntryDeleted {
                    entry_id,
                    page_date,
                    device: Some(record.origin_device.clone()),
                },
                other => other,
            }));
        if outcome.changed && record.entity != settings::ENTITY {
            applied.changed.insert(record.module.clone());
        }
        // After the record is stored, so what the Module records for itself is stamped later
        // than the record and wins over it on every device.
        let settled = changelog::marked(Mark::AUTOMATIC, || module.settle_remote(&tx, &change))?;
        if settled.recorded {
            // Its records raise field clocks too: read them in before the next comparison.
            folded.clear();
        }
        if settled.recorded || !settled.events.is_empty() {
            applied.changed.insert(module.id().to_owned());
        }
        applied.events.extend(settled.events);
        // Logged after the record is stored too: a clash is read off the stored records.
        for key in &decided.value_units {
            if let Some(members) = resolutions::value_members(schema, key) {
                resolutions::settle_value(
                    &tx,
                    me,
                    &record.entity,
                    &record.entity_id,
                    key,
                    &members,
                )?;
            }
        }
        applied.folded.extend(decided.folded);
        for event in &applied.events[first_event..] {
            if let SyncEvent::TaskToInbox { task_id, list_id } = event {
                resolutions::note_task_inbox(
                    &tx,
                    task_id,
                    list_id,
                    &record.origin_device,
                    record.hlc_ms,
                )?;
            }
        }
        // After the record is stored, so what is recorded now is stamped later than it.
        applied
            .events
            .extend(after_record(&tx, registry, me, record, &outcome.snapshot)?);
        // What it did here may have closed Conflicts, recorded as changes made now: their clocks
        // must be read in before the next record is compared, or an older closing that comes
        // next in the batch would overwrite a newer one and this device would keep another
        // outcome than the others.
        folded.remove(conflicts::ENTITY);
        for key in decided.text_units {
            texts_to_settle.insert((record.entity.clone(), record.entity_id.clone(), key));
        }
    }
    // A row made now may be what a stored record was waiting for (a Comment's Task).
    if retry {
        rebuild::heal(&tx, registry, me, true)?;
    }
    // Text last, once every record of the batch is stored: the text of a record is the replay of
    // all of them, so it is worked out once with all of them in hand (and a clash is only
    // raised for what is still a clash then).
    for (entity, entity_id, key) in &texts_to_settle {
        let settled = texts::settle_unit(&tx, registry, me, entity, entity_id, key)?;
        applied.changed.extend(settled.changed);
        applied.events.extend(settled.events);
    }
    // And what this device itself saved since: its text is the replay of the records too.
    let local = texts::settle_local(&tx, registry, me, now_ms())?;
    applied.changed.extend(local.changed);
    applied.events.extend(local.events);
    // A delete made here since may have replaced the one a line was made for.
    resolutions::settle_local(&tx, registry, me)?;
    resolutions::refresh_delete_edits(&tx, registry)?;
    sync_log::note_events(&tx, &applied.events)?;
    tx.commit()?;
    Ok(applied)
}

/// What `decide_fields` made of a record.
#[derive(Default)]
struct Decided {
    /// The values to write now, whole units at a time.
    winners: Map<String, Value>,
    /// Units an editor holds back until it lets go.
    kept_back: Vec<HeldUnit>,
    /// Text units the record touched that nothing holds back: settled once the batch is stored.
    text_units: Vec<String>,
    /// Value units the record touched: their clashes are read off the stored records.
    value_units: Vec<String>,
    /// Order keys and Preferences that moved, for the session's folded line.
    folded: Vec<Folded>,
}

/// The field that marks a record deleted (and brings it back).
const DELETE_MARK: &str = "deleted_at";

/// The values of `record` that win against the clocks held, whole groups at a time, and the
/// winning units an editor holds back (kept apart until it lets go, see `held`). The clocks of
/// the winners move to the record's either way. A record that creates its entity is never
/// held: nothing can be editing what does not exist yet.
///
/// Text is not decided by the clock: the text of a record is the replay of every record that
/// touched it, merged three-way where two devices edited from different texts (`texts`). That
/// happens after the batch is stored, so a text unit contributes nothing here, except that the
/// record which creates its entity brings its own text (nothing can be made without it).
fn decide_fields(
    conn: &Connection,
    schema: &SyncEntity,
    record: &WireRecord,
    op: ChangeOp,
) -> Result<Decided, SyncError> {
    let scopes = if op == ChangeOp::Create {
        Vec::new()
    } else {
        editing::held(conn, &record.entity, &record.entity_id, now_ms())?
    };
    let stamp = Stamp {
        ms: record.hlc_ms,
        counter: record.hlc_counter,
        device: record.origin_device.clone(),
    };
    let held = clocks::load(conn, &record.entity, &record.entity_id)?;
    // What stands now, for telling a change made beside another from one made after it. Sync's
    // own records are no business of the log, and a record that creates has nothing to clash with.
    let current = if op == ChangeOp::Create || record.entity.starts_with("sync_") {
        None
    } else {
        // A Preference never set here has no state yet: what the other device sets is a change.
        texts::current(conn, &record.entity, &record.entity_id)?
            .or_else(|| (record.entity == settings::ENTITY).then(|| Value::Object(Map::new())))
    };
    // Units: each ungrouped field alone, each group as one.
    let mut units: Vec<(&str, Vec<&str>, FieldClass)> = Vec::new();
    for field in schema.fields {
        if field.class == FieldClass::Derived || !record.fields.contains_key(field.name) {
            continue;
        }
        let key = field.group.unwrap_or(field.name);
        match units.iter_mut().find(|u| u.0 == key) {
            Some(unit) => {
                unit.1.push(field.name);
                // Any text in a unit makes it a text unit.
                if field.class == FieldClass::Text {
                    unit.2 = FieldClass::Text;
                }
            }
            None => units.push((key, vec![field.name], field.class)),
        }
    }
    let mut out = Decided::default();
    for (key, members, class) in units {
        let is_text = class == FieldClass::Text;
        let newest_held = members.iter().filter_map(|m| held.get(*m)).max();
        if !is_text {
            let take = decide(class, newest_held, &stamp) == Verdict::Take;
            if class == FieldClass::Value {
                out.value_units.push(key.to_owned());
            }
            if let Some(current) = &current {
                let unit = Unit {
                    key,
                    members: &members,
                    class,
                };
                out.folded
                    .extend(resolutions::observe(record, &unit, take, current));
            }
            if !take {
                continue;
            }
        }
        let mut values = Map::new();
        for member in members {
            if let Some(value) = record.fields.get(member) {
                values.insert(member.to_owned(), value.clone());
                clocks::raise(conn, &record.entity, &record.entity_id, member, &stamp)?;
            }
        }
        // The delete mark is never held back: an editor open on a record deleted elsewhere closes
        // at once, and Restore is the way back (D16, like an open Task sheet).
        if key != DELETE_MARK && editing::is_held(&scopes, key) {
            out.kept_back.push(HeldUnit {
                unit: key.to_owned(),
                fields: values,
            });
            continue;
        }
        if is_text {
            out.text_units.push(key.to_owned());
            if op != ChangeOp::Create {
                continue;
            }
        }
        out.winners.extend(values);
    }
    Ok(out)
}

/// What follows a stored record: Conflicts on it are settled if it is deleted; a Conflict
/// received about a record is checked against the replay of that record's text, and ended if the
/// record is deleted.
fn after_record(
    conn: &Connection,
    registry: &Registry,
    me: &str,
    record: &WireRecord,
    snapshot: &Value,
) -> Result<Vec<SyncEvent>, SyncError> {
    if record.entity == conflicts::ENTITY {
        let Some(row) = conflicts::get(conn, &record.entity_id)? else {
            return Ok(Vec::new());
        };
        if !row.open {
            return Ok(Vec::new());
        }
        let mut events = conflicts::settle_deleted(conn, &row.target, &row.target_id)?;
        // A Conflict made from fewer records than this device holds may not be one any more.
        if let Some((_, schema)) = registry.find(&row.target)
            && let Some(unit) = schema.field(&row.field).map(|f| f.group.unwrap_or(f.name))
        {
            let settled =
                texts::settle_unit(conn, registry, me, &row.target, &row.target_id, unit)?;
            events.extend(settled.events);
        }
        return Ok(events);
    }
    // A delete met by an edit stays on record when the entity is restored later: judged from the
    // records, whatever the entity looks like now (a device that held the delete back, or got
    // the restore with the edit, must make the same line).
    if let Some((_, schema)) = registry.find(&record.entity) {
        resolutions::note_delete_edit(conn, schema, &record.entity_id)?;
    }
    if snapshot.get("deleted_at").is_some_and(|d| !d.is_null()) {
        return conflicts::settle_deleted(conn, &record.entity, &record.entity_id);
    }
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use mnemora_core::db::{self, migrate};
    use mnemora_core::error::{AppError, AppResult, ErrorCode};
    use mnemora_core::hlc;
    use mnemora_core::module::{CoreModule, Module};
    use mnemora_core::settings::SettingsRegistry;
    use mnemora_core::syncable::{Applied as ModuleApplied, SyncField};
    use rusqlite_migration::{M, Migrations};
    use serde_json::json;

    use super::*;
    use crate::SyncModule;
    use crate::registry::Modules;

    /// A Module with one syncable entity whose text "boom" its repository refuses.
    struct Fake;

    const ENTITIES: &[SyncEntity] = &[
        SyncEntity {
            name: "thing",
            fields: &[SyncField::text("name"), SyncField::value("n")],
        },
        // Like a Task: a row is only made from a record that carries `name`, `sort_key` and
        // `created_at`; any other record for an unknown row is kept for relay only.
        SyncEntity {
            name: "strict",
            fields: &[
                SyncField::text("name"),
                SyncField::value("state"),
                SyncField::order("sort_key"),
                SyncField::value("created_at"),
                SyncField::value("deleted_at"),
                SyncField::value("due").in_group("when"),
                SyncField::value("time").in_group("when"),
            ],
        },
    ];

    impl Module for Fake {
        fn id(&self) -> &'static str {
            "fake"
        }
        fn migrations(&self) -> Migrations<'static> {
            Migrations::new(vec![M::up(
                "CREATE TABLE fake_things(id TEXT PRIMARY KEY NOT NULL, name TEXT, n INTEGER) STRICT;
                 CREATE TABLE fake_stricts(id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL,
                     state TEXT NOT NULL DEFAULT 'open', sort_key TEXT NOT NULL,
                     created_at INTEGER NOT NULL, deleted_at INTEGER, due TEXT, time TEXT) STRICT",
            )])
        }
        fn register_settings(&self, _: &mut SettingsRegistry) {}
        fn sync_entities(&self) -> &'static [SyncEntity] {
            ENTITIES
        }
        fn apply_remote(
            &self,
            conn: &Connection,
            change: &RemoteChange<'_>,
        ) -> AppResult<ModuleApplied> {
            if change.fields.get("name") == Some(&json!("boom")) {
                return Err(AppError::new(ErrorCode::Validation, "refused"));
            }
            if change.entity == "strict" {
                return Self::apply_strict(conn, change);
            }
            conn.execute(
                "INSERT INTO fake_things(id, name, n) VALUES (?1, ?2, ?3)
                 ON CONFLICT(id) DO UPDATE SET name = COALESCE(?2, name), n = COALESCE(?3, n)",
                rusqlite::params![
                    change.entity_id,
                    change.fields.get("name").and_then(Value::as_str),
                    change.fields.get("n").and_then(Value::as_i64),
                ],
            )?;
            Ok(ModuleApplied {
                snapshot: json!({"id": change.entity_id, "name": change.fields.get("name")}),
                changed: true,
                events: Vec::new(),
            })
        }
    }

    impl Fake {
        fn apply_strict(conn: &Connection, change: &RemoteChange<'_>) -> AppResult<ModuleApplied> {
            let id = change.entity_id;
            let f = change.fields;
            let exists: bool = conn.query_row(
                "SELECT COUNT(*) > 0 FROM fake_stricts WHERE id = ?1",
                [id],
                |r| r.get(0),
            )?;
            if !exists {
                let (Some(name), Some(key), Some(created)) = (
                    f.get("name").and_then(Value::as_str),
                    f.get("sort_key").and_then(Value::as_str),
                    f.get("created_at").and_then(Value::as_i64),
                ) else {
                    return Ok(ModuleApplied {
                        snapshot: Value::Object(f.clone()),
                        changed: false,
                        events: Vec::new(),
                    });
                };
                conn.execute(
                    "INSERT INTO fake_stricts(id, name, sort_key, created_at) VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![id, name, key, created],
                )?;
            }
            if let Some(v) = f.get("name").and_then(Value::as_str) {
                conn.execute(
                    "UPDATE fake_stricts SET name = ?2 WHERE id = ?1",
                    rusqlite::params![id, v],
                )?;
            }
            if let Some(v) = f.get("state").and_then(Value::as_str) {
                conn.execute(
                    "UPDATE fake_stricts SET state = ?2 WHERE id = ?1",
                    rusqlite::params![id, v],
                )?;
            }
            if let Some(v) = f.get("sort_key").and_then(Value::as_str) {
                conn.execute(
                    "UPDATE fake_stricts SET sort_key = ?2 WHERE id = ?1",
                    rusqlite::params![id, v],
                )?;
            }
            for column in ["due", "time"] {
                if let Some(v) = f.get(column) {
                    conn.execute(
                        &format!("UPDATE fake_stricts SET {column} = ?2 WHERE id = ?1"),
                        rusqlite::params![id, v.as_str()],
                    )?;
                }
            }
            if let Some(v) = f.get("deleted_at") {
                conn.execute(
                    "UPDATE fake_stricts SET deleted_at = ?2 WHERE id = ?1",
                    rusqlite::params![id, v.as_i64()],
                )?;
            }
            let (name, state, deleted): (String, String, Option<i64>) = conn.query_row(
                "SELECT name, state, deleted_at FROM fake_stricts WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )?;
            Ok(ModuleApplied {
                snapshot: json!({"id": id, "name": name, "state": state, "deleted_at": deleted}),
                changed: true,
                events: Vec::new(),
            })
        }
    }

    fn device(id: &str) -> (Connection, Registry) {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &SyncModule, &Fake], dir.path()).unwrap();
        hlc::set_device_id(&conn, id).unwrap();
        let modules: Modules = Arc::new(vec![Box::new(Fake), Box::new(SyncModule)]);
        (conn, Registry::new(modules))
    }

    fn record(device: &str, seq: i64, id: &str, fields: Value) -> WireRecord {
        WireRecord {
            module: "fake".into(),
            entity: "thing".into(),
            entity_id: id.into(),
            op: "update".into(),
            session_id: None,
            at: 1,
            origin_device: device.into(),
            origin_seq: seq,
            hlc_ms: 1_000 + seq,
            hlc_counter: 0,
            fields: fields.as_object().unwrap().clone(),
            prev: Map::new(),
            seen: None,
            source: None,
            undo_of: None,
            existed_at: None,
            backfilled: false,
        }
    }

    fn count(conn: &Connection, sql: &str) -> i64 {
        conn.query_row(sql, [], |r| r.get(0)).unwrap()
    }

    #[test]
    fn a_batch_is_applied_whole_or_not_at_all_and_the_vector_moves_with_it() {
        let (conn, registry) = device("me");
        let batch = vec![
            record("other", 1, "a", json!({"name": "one"})),
            record("other", 2, "b", json!({"name": "two"})),
            record("other", 3, "c", json!({"name": "boom"})),
        ];
        assert!(apply_batch(&conn, &registry, "me", batch.clone()).is_err());
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM fake_things"), 0);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM change_log"), 0);
        assert_eq!(
            count(&conn, "SELECT COUNT(*) FROM sync_seen"),
            0,
            "the vector did not move"
        );
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM sync_field_clocks"), 0);

        // Without the bad record the same batch goes in, and the vector says how far.
        let applied = apply_batch(&conn, &registry, "me", batch[..2].to_vec()).unwrap();
        assert_eq!(applied.stored, 2);
        assert_eq!(vector::seen(&conn, "thing", "other").unwrap(), 2);
    }

    #[test]
    fn delivering_a_batch_twice_changes_nothing_the_second_time() {
        let (conn, registry) = device("me");
        let batch = vec![
            record("other", 1, "a", json!({"name": "one", "n": 1})),
            record("other", 2, "a", json!({"n": 2})),
        ];
        assert_eq!(
            apply_batch(&conn, &registry, "me", batch.clone())
                .unwrap()
                .stored,
            2
        );
        assert_eq!(
            apply_batch(&conn, &registry, "me", batch).unwrap().stored,
            0
        );
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM change_log"), 2);
        assert_eq!(count(&conn, "SELECT n FROM fake_things"), 2);
    }

    #[test]
    fn records_delivered_out_of_order_are_applied_in_stream_order_and_none_is_skipped() {
        let (conn, registry) = device("me");
        let batch = vec![
            record("other", 3, "a", json!({"n": 3})),
            record("other", 1, "a", json!({"name": "one", "n": 1})),
            record("other", 2, "a", json!({"n": 2})),
        ];
        assert_eq!(
            apply_batch(&conn, &registry, "me", batch).unwrap().stored,
            3
        );
        assert_eq!(count(&conn, "SELECT n FROM fake_things"), 3);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM change_log"), 3);
    }

    #[test]
    fn a_stale_record_arriving_late_does_not_override_a_newer_value() {
        let (conn, registry) = device("me");
        apply_batch(
            &conn,
            &registry,
            "me",
            vec![record("b", 9, "a", json!({"n": 9}))],
        )
        .unwrap();
        // A's record is older on the clock, but this device had not seen it.
        apply_batch(
            &conn,
            &registry,
            "me",
            vec![record("a", 1, "a", json!({"n": 1}))],
        )
        .unwrap();
        assert_eq!(count(&conn, "SELECT n FROM fake_things"), 9);
        assert_eq!(
            count(&conn, "SELECT COUNT(*) FROM change_log"),
            2,
            "still held, for relaying"
        );
    }

    /// A record of the `strict` entity.
    fn strict(device: &str, seq: i64, ms: i64, op: &str, fields: Value) -> WireRecord {
        let mut r = record(device, seq, "s1", fields);
        r.entity = "strict".into();
        r.op = op.into();
        r.hlc_ms = ms;
        r
    }

    fn create_fields(name: &str) -> Value {
        json!({"name": name, "state": "open", "sort_key": "a0", "created_at": 5, "deleted_at": null})
    }

    fn strict_row(conn: &Connection) -> Option<(String, String, Option<i64>)> {
        conn.query_row(
            "SELECT name, state, deleted_at FROM fake_stricts WHERE id = 's1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .ok()
    }

    #[test]
    fn an_update_that_arrives_before_the_create_keeps_its_newer_values() {
        let (conn, registry) = device("me");
        // The tick from device X, newest on the clock, comes first; the create from Y is older.
        apply_batch(
            &conn,
            &registry,
            "me",
            vec![strict("x", 2, 3_000, "tick", json!({"state": "done"}))],
        )
        .unwrap();
        assert_eq!(strict_row(&conn), None, "nothing to attach it to yet");
        apply_batch(
            &conn,
            &registry,
            "me",
            vec![strict("y", 1, 1_000, "create", create_fields("t"))],
        )
        .unwrap();
        assert_eq!(strict_row(&conn), Some(("t".into(), "done".into(), None)));
    }

    #[test]
    fn a_create_older_than_every_other_field_still_makes_the_row() {
        let (conn, registry) = device("me");
        let moved = strict("x", 2, 3_000, "move", json!({"sort_key": "b0"}));
        apply_batch(&conn, &registry, "me", vec![moved]).unwrap();
        apply_batch(
            &conn,
            &registry,
            "me",
            vec![strict("y", 1, 1_000, "create", create_fields("t"))],
        )
        .unwrap();
        let key: String = conn
            .query_row(
                "SELECT sort_key FROM fake_stricts WHERE id = 's1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(key, "b0");
    }

    #[test]
    fn a_delete_that_arrives_before_the_create_leaves_a_deleted_row() {
        let (conn, registry) = device("me");
        let gone = strict("x", 2, 3_000, "delete", json!({"deleted_at": 3_000}));
        apply_batch(&conn, &registry, "me", vec![gone]).unwrap();
        apply_batch(
            &conn,
            &registry,
            "me",
            vec![strict("y", 1, 1_000, "create", create_fields("t"))],
        )
        .unwrap();
        assert_eq!(
            strict_row(&conn),
            Some(("t".into(), "open".into(), Some(3_000)))
        );
    }

    #[test]
    fn every_delivery_order_ends_with_the_same_row() {
        let make = || {
            vec![
                strict("y", 1, 1_000, "create", create_fields("t")),
                strict("x", 1, 2_000, "tick", json!({"state": "done"})),
                strict("w", 1, 3_000, "move", json!({"sort_key": "b0"})),
                strict("v", 1, 4_000, "delete", json!({"deleted_at": 4_000})),
            ]
        };
        let orders: [[usize; 4]; 4] = [[0, 1, 2, 3], [3, 2, 1, 0], [1, 0, 3, 2], [2, 3, 0, 1]];
        for order in orders {
            let (conn, registry) = device("me");
            let all = make();
            for i in order {
                apply_batch(&conn, &registry, "me", vec![all[i].clone()]).unwrap();
            }
            assert_eq!(
                strict_row(&conn),
                Some(("t".into(), "done".into(), Some(4_000))),
                "order {order:?}"
            );
        }
    }

    #[test]
    fn a_row_whose_parent_arrives_late_is_made_once_the_parent_is_there() {
        // The create reaches the device only after later records, in separate sessions.
        let (conn, registry) = device("me");
        apply_batch(
            &conn,
            &registry,
            "me",
            vec![strict("x", 1, 2_000, "update", json!({"name": "new"}))],
        )
        .unwrap();
        assert_eq!(strict_row(&conn), None);
        apply_batch(
            &conn,
            &registry,
            "me",
            vec![strict("y", 1, 1_000, "create", create_fields("t"))],
        )
        .unwrap();
        assert_eq!(strict_row(&conn).map(|r| r.0), Some("new".into()));
    }

    #[test]
    fn a_group_the_newest_record_names_only_in_part_takes_the_rest_from_older_ones() {
        let (conn, registry) = device("me");
        let mut create = create_fields("t");
        create["due"] = json!("2026-12-12");
        create["time"] = json!("09:00");
        let edit = strict("x", 1, 2_000, "update", json!({"due": "2026-12-13"}));
        apply_batch(&conn, &registry, "me", vec![edit]).unwrap();
        apply_batch(
            &conn,
            &registry,
            "me",
            vec![strict("y", 1, 1_000, "create", create)],
        )
        .unwrap();
        let (due, time): (String, String) = conn
            .query_row(
                "SELECT due, time FROM fake_stricts WHERE id = 's1'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((due.as_str(), time.as_str()), ("2026-12-13", "09:00"));
    }

    #[test]
    fn a_row_a_later_record_completes_is_made_when_that_record_arrives() {
        let (conn, registry) = device("me");
        // The create lacks what a row needs; the record that brings it comes after.
        let mut create = create_fields("t");
        create.as_object_mut().unwrap().remove("sort_key");
        apply_batch(
            &conn,
            &registry,
            "me",
            vec![strict("y", 1, 1_000, "create", create)],
        )
        .unwrap();
        assert_eq!(strict_row(&conn), None);
        let order = strict("x", 1, 2_000, "move", json!({"sort_key": "b0"}));
        apply_batch(&conn, &registry, "me", vec![order]).unwrap();
        assert_eq!(strict_row(&conn), Some(("t".into(), "open".into(), None)));
    }

    #[test]
    fn rows_applied_out_of_order_before_the_fix_are_rebuilt_from_the_log_once() {
        let (conn, registry) = device("me");
        let all = [
            strict("x", 1, 3_000, "tick", json!({"state": "done"})),
            strict("y", 1, 1_000, "create", create_fields("t")),
        ];
        for r in &all {
            apply_batch(&conn, &registry, "me", vec![r.clone()]).unwrap();
        }
        // The state an old build left behind: the row never took the newer tick.
        conn.execute("UPDATE fake_stricts SET state = 'open'", [])
            .unwrap();
        assert_eq!(strict_row(&conn).map(|r| r.1), Some("open".into()));
        assert_eq!(
            crate::rebuild::repair_apply_order(&conn, &registry, "me").unwrap(),
            1
        );
        assert_eq!(strict_row(&conn).map(|r| r.1), Some("done".into()));
        conn.execute("UPDATE fake_stricts SET state = 'open'", [])
            .unwrap();
        assert_eq!(
            crate::rebuild::repair_apply_order(&conn, &registry, "me").unwrap(),
            0,
            "done once, whatever the data says afterwards"
        );
    }

    #[test]
    fn a_row_that_was_never_made_is_made_by_the_repair() {
        let (conn, registry) = device("me");
        // What an old build left: records stored, no row, because the create was refused.
        let all = [
            strict("x", 1, 3_000, "tick", json!({"state": "done"})),
            strict("y", 1, 1_000, "create", create_fields("t")),
        ];
        for r in &all {
            apply_batch(&conn, &registry, "me", vec![r.clone()]).unwrap();
        }
        conn.execute("DELETE FROM fake_stricts", []).unwrap();
        conn.execute(
            "UPDATE change_log SET snapshot = fields WHERE entity = 'strict'",
            [],
        )
        .unwrap();
        assert_eq!(
            crate::rebuild::repair_apply_order(&conn, &registry, "me").unwrap(),
            1
        );
        assert_eq!(strict_row(&conn), Some(("t".into(), "done".into(), None)));
    }

    #[test]
    fn a_record_of_an_unknown_kind_or_from_this_device_is_refused_or_skipped() {
        let (conn, registry) = device("me");
        let mut odd = record("other", 1, "a", json!({}));
        odd.entity = "mystery".into();
        assert!(matches!(
            apply_batch(&conn, &registry, "me", vec![odd]),
            Err(SyncError::UnknownEntity)
        ));
        let own = record("me", 1, "a", json!({"n": 1}));
        assert_eq!(
            apply_batch(&conn, &registry, "me", vec![own])
                .unwrap()
                .stored,
            0
        );
    }

    #[test]
    fn settling_a_text_with_a_long_history_stays_fast() {
        let (conn, registry) = device("me");
        // A body of about 4 KB, rewritten once per editing session, 2,000 times over.
        let line = "a line of the journal that is long enough to look like prose, ".repeat(2);
        let text = |n: usize| format!("{}\nrevision {n}", line.repeat(32));
        let history: Vec<WireRecord> = (1..=2000usize)
            .map(|n| {
                let seq = i64::try_from(n).unwrap();
                let mut r = record("other", seq, "a", json!({ "name": text(n) }));
                if n > 1 {
                    r.prev = json!({ "name": text(n - 1) }).as_object().unwrap().clone();
                }
                r
            })
            .collect();
        // Arriving in batches, as a session sends them.
        for batch in history.chunks(100) {
            apply_batch(&conn, &registry, "me", batch.to_vec()).unwrap();
        }

        let mut next = record("other", 2001, "a", json!({ "name": text(2001) }));
        next.prev = json!({ "name": text(2000) }).as_object().unwrap().clone();
        let started = std::time::Instant::now();
        apply_batch(&conn, &registry, "me", vec![next]).unwrap();
        let took = started.elapsed();
        assert!(
            took < std::time::Duration::from_millis(50),
            "settling one more record took {took:?}"
        );
    }

    /// A record of `name` from `device`, clocked at `ms`, made from `prev`.
    fn text_record(
        device: &str,
        seq: i64,
        ms: i64,
        session: Option<&str>,
        prev: Option<&str>,
        name: &str,
    ) -> WireRecord {
        let mut r = record(device, seq, "a", json!({ "name": name }));
        r.hlc_ms = ms;
        r.session_id = session.map(str::to_owned);
        r.op = if prev.is_none() { "create" } else { "update" }.into();
        if let Some(p) = prev {
            r.prev = json!({ "name": p }).as_object().unwrap().clone();
        }
        r
    }

    fn name_and_conflicts(conn: &Connection) -> (String, Vec<String>) {
        let name = conn
            .query_row("SELECT name FROM fake_things WHERE id = 'a'", [], |r| {
                r.get(0)
            })
            .unwrap();
        let mut stmt = conn
            .prepare("SELECT id FROM sync_conflicts ORDER BY id")
            .unwrap();
        let ids = stmt
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        (name, ids)
    }

    /// A record of the Conflict `a_text` against `b_text` over the text of thing "a", made by
    /// device "x": raised open (`seq` 1), or resolved by hand as merged (`seq` 2).
    fn conflict_record(seq: i64, resolved: bool) -> WireRecord {
        let mut r = record("x", seq, "c1", json!({}));
        r.module = crate::MODULE_ID.into();
        r.entity = conflicts::ENTITY.into();
        r.op = if resolved { "update" } else { "create" }.into();
        r.hlc_ms = 1_100 + seq;
        r.fields = if resolved {
            json!({ "status": "resolved", "resolution": "merged", "resolved_at": 5,
                    "resolved_by": "x" })
        } else {
            json!({ "target": "thing", "target_id": "a", "field": "name", "base": "base",
                    "a_text": "one x", "a_device": "x", "a_at": 1, "b_text": "one y",
                    "b_device": "y", "b_at": 1, "raised_at": 1, "status": "open" })
        }
        .as_object()
        .unwrap()
        .clone();
        r
    }

    /// The outcome of a Conflict is the same on every device: one made from fewer records than
    /// the replay holds is closed as Superseded, and a person's choice that was recorded for it
    /// is older than that closing (made here, later), whether both arrive in one batch or two.
    #[test]
    fn a_conflict_outcome_is_the_same_whether_its_records_arrive_together_or_apart() {
        let create = text_record("d", 1, 1_001, None, None, "one");
        let raised = conflict_record(1, false);
        let merged = conflict_record(2, true);
        let batches: [Vec<Vec<WireRecord>>; 3] = [
            vec![vec![create.clone(), raised.clone(), merged.clone()]],
            vec![vec![create.clone(), raised.clone()], vec![merged.clone()]],
            vec![
                vec![create.clone()],
                vec![raised.clone()],
                vec![merged.clone()],
            ],
        ];
        for (i, batches) in batches.iter().enumerate() {
            let (conn, reg) = device("z");
            for batch in batches {
                apply_batch(&conn, &reg, "z", batch.clone()).unwrap();
            }
            let outcome: (String, Option<String>) = conn
                .query_row(
                    "SELECT status, resolution FROM sync_conflicts WHERE id = 'c1'",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .unwrap();
            assert_eq!(
                outcome,
                ("resolved".to_owned(), Some("superseded".to_owned())),
                "delivery {i}"
            );
        }
    }

    #[test]
    fn the_text_is_the_same_whatever_batches_and_order_the_records_arrive_in() {
        let base = "one two three\nfour five six";
        let r_base = text_record("d1", 1, 1000, None, None, base);
        let r_upper = text_record(
            "d2",
            1,
            1001,
            None,
            Some(base),
            "ONE two three\nfour five six",
        );
        let r_then = text_record(
            "d2",
            2,
            1004,
            None,
            Some("ONE two three\nfour five six"),
            "ONE two three\nfour five SIX",
        );
        let r_clash = text_record(
            "d3",
            1,
            1002,
            None,
            Some(base),
            "Uno two three\nfour five six",
        );
        let session_v1 = text_record(
            "d1",
            2,
            1003,
            Some("s"),
            Some(base),
            "one TWO three\nfour five six",
        );
        let session_v2 = text_record(
            "d1",
            3,
            1005,
            Some("s"),
            Some(base),
            "one TWO three\nfour five six more",
        );

        // One device takes them as they come (each device's records in order, but devices
        // late and interleaved), the session's record twice.
        let (a, ra) = device("a");
        for batch in [
            vec![r_base.clone()],
            vec![r_clash.clone()],
            vec![session_v1.clone()],
            vec![r_upper.clone(), r_then.clone()],
            vec![session_v2.clone()],
        ] {
            apply_batch(&a, &ra, "a", batch).unwrap();
        }
        // Another gets the final records in clock order in one go.
        let (b, rb) = device("b");
        apply_batch(
            &b,
            &rb,
            "b",
            vec![
                r_base.clone(),
                r_upper.clone(),
                r_clash.clone(),
                r_then.clone(),
                session_v2.clone(),
            ],
        )
        .unwrap();
        let (name, conflicts) = name_and_conflicts(&a);
        assert_eq!(name_and_conflicts(&b), (name.clone(), conflicts));
        assert!(name.contains("TWO") && name.contains("SIX") && name.contains("more"));

        // Resuming from where the last replay got to is the same as replaying it all.
        let (_, schema) = ra.find("thing").unwrap();
        let unit = texts::unit(schema, "name").unwrap();
        let resumed = texts::fold(&a, schema, "a", "thing", "a", &unit)
            .unwrap()
            .unwrap();
        a.execute("DELETE FROM sync_text_replay", []).unwrap();
        let whole = texts::fold(&a, schema, "a", "thing", "a", &unit)
            .unwrap()
            .unwrap();
        assert_eq!(resumed.values, whole.values);
        assert_eq!(resumed.clashes, whole.clashes);
    }

    /// A record whose base no record holds (#77) must not make the text depend on when a record
    /// with that text arrived: deciding by the local change log (the reverted DV3 workaround)
    /// ended the same records in different texts. Only the text is compared: which Conflict rows
    /// a device keeps in this case still differs (#77).
    #[test]
    fn the_text_does_not_depend_on_when_a_record_with_a_missing_base_s_text_arrived() {
        let r_base = text_record("d1", 1, 1000, None, None, "");
        let mac = text_record("d2", 1, 1002, None, Some("typing"), "typing\nmac-line");
        let v2 = text_record("d1", 2, 1003, Some("s"), Some(""), "typing-more");
        for (x_prev, x_text) in [("", "typing"), ("typing-more", "typing"), ("", "typing!")] {
            let x = text_record("d3", 1, 1004, None, Some(x_prev), x_text);
            let (a, ra) = device("a");
            for batch in [
                vec![r_base.clone()],
                vec![mac.clone()],
                vec![v2.clone()],
                vec![x.clone()],
            ] {
                apply_batch(&a, &ra, "a", batch).unwrap();
            }
            let (b, rb) = device("b");
            for batch in [
                vec![r_base.clone()],
                vec![x.clone()],
                vec![mac.clone()],
                vec![v2.clone()],
            ] {
                apply_batch(&b, &rb, "b", batch).unwrap();
            }
            let (c, rc) = device("c");
            apply_batch(
                &c,
                &rc,
                "c",
                vec![r_base.clone(), mac.clone(), v2.clone(), x.clone()],
            )
            .unwrap();
            assert_eq!(
                name_and_conflicts(&a).0,
                name_and_conflicts(&b).0,
                "a/b x={x_prev:?}->{x_text:?}"
            );
            assert_eq!(
                name_and_conflicts(&a).0,
                name_and_conflicts(&c).0,
                "a/c x={x_prev:?}->{x_text:?}"
            );
        }
    }

    fn permutations(n: usize) -> Vec<Vec<usize>> {
        if n == 0 {
            return vec![vec![]];
        }
        let mut out = Vec::new();
        for p in permutations(n - 1) {
            for at in 0..=p.len() {
                let mut q = p.clone();
                q.insert(at, n - 1);
                out.push(q);
            }
        }
        out
    }

    /// N1 review: what a device ends with (text and Conflict ids) is a function of the stored
    /// records alone, whatever order and batches they arrived in, and no side of a clash is lost:
    /// each marker typed is in the text or in a Conflict.
    #[test]
    fn a_clash_on_a_base_nobody_holds_converges_and_loses_no_text() {
        let create = text_record("d0", 1, 1000, None, None, "line");
        // A session record rewritten once: its first save "line-PH" no longer exists.
        let ph_rewritten = text_record("d1", 2, 1002, Some("s"), Some("line"), "line-PH-X");
        let on_ph = text_record("d2", 1, 1003, None, Some("line-PH"), "line-PH-MAC");
        let on_ph_early = text_record("d2", 1, 1001, None, Some("line-PH"), "line-PH-MAC");
        let third = text_record("d3", 1, 1004, None, Some("line"), "line-THIRD");
        let sets: Vec<(&str, Vec<WireRecord>)> = vec![
            (
                "n1",
                vec![create.clone(), on_ph_early.clone(), ph_rewritten.clone()],
            ),
            (
                "rewritten-first",
                vec![create.clone(), ph_rewritten.clone(), on_ph.clone()],
            ),
            (
                "three",
                vec![
                    create.clone(),
                    ph_rewritten.clone(),
                    on_ph.clone(),
                    third.clone(),
                ],
            ),
        ];
        for (name, recs) in sets {
            let mut seen_result: Option<(String, Vec<String>)> = None;
            for perm in permutations(recs.len()) {
                for split in 0..=recs.len() {
                    let (conn, reg) = device("z");
                    let ordered: Vec<WireRecord> = perm.iter().map(|&i| recs[i].clone()).collect();
                    for batch in [&ordered[..split], &ordered[split..]] {
                        if !batch.is_empty() {
                            apply_batch(&conn, &reg, "z", batch.to_vec()).unwrap();
                        }
                    }
                    // Open Conflicts only: one raised on fewer records is closed (Superseded)
                    // once the rest arrive, and stays as a closed row.
                    let mut got = name_and_conflicts(&conn);
                    got.1 = conn
                        .prepare("SELECT id FROM sync_conflicts WHERE status = 'open' ORDER BY id")
                        .unwrap()
                        .query_map([], |r| r.get(0))
                        .unwrap()
                        .map(Result::unwrap)
                        .collect();
                    match &seen_result {
                        None => seen_result = Some(got.clone()),
                        Some(first) => assert_eq!(first, &got, "{name} {perm:?} split {split}"),
                    }
                    let mut stmt = conn
                        .prepare("SELECT a_text || '|' || b_text FROM sync_conflicts WHERE status = 'open'")
                        .unwrap();
                    let kept: String = stmt
                        .query_map([], |r| r.get::<_, String>(0))
                        .unwrap()
                        .map(Result::unwrap)
                        .collect::<Vec<_>>()
                        .join("|");
                    for marker in ["-X", "-MAC", "-THIRD"] {
                        if recs
                            .iter()
                            .any(|r| r.fields["name"].as_str().unwrap().contains(marker))
                        {
                            assert!(
                                got.0.contains(marker) || kept.contains(marker),
                                "{name} {perm:?} split {split}: {marker} lost; text {:?} conflicts {kept:?}",
                                got.0
                            );
                        }
                    }
                }
            }
        }
    }

    /// A change of the Value field `n` of thing `a`, clocked at `ms`, made from `prev`.
    fn n_record(device: &str, seq: i64, ms: i64, n: i64, prev: Option<i64>) -> WireRecord {
        let mut r = record(device, seq, "a", json!({ "n": n }));
        r.hlc_ms = ms;
        r.op = if prev.is_none() { "create" } else { "update" }.into();
        if let Some(p) = prev {
            r.prev = json!({ "n": p }).as_object().unwrap().clone();
        }
        r
    }

    /// The Resolved-automatically rows of kind value, as (id, kept, replaced, devices).
    fn value_rows(conn: &Connection) -> Vec<(String, Value, Value, String, String)> {
        let mut rows: Vec<_> = resolutions::all(conn)
            .unwrap()
            .into_iter()
            .filter(|r| r.kind == "value")
            .map(|r| {
                (
                    r.id,
                    Value::Object(r.kept),
                    Value::Object(r.replaced),
                    r.kept_device,
                    r.replaced_device,
                )
            })
            .collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows
    }

    #[test]
    fn a_change_made_after_another_is_never_logged_as_a_clash_whatever_order_they_arrive_in() {
        let make = n_record("a", 1, 1000, 1, None);
        let by_a = n_record("a", 2, 1500, 2, Some(1));
        // B had seen A's change when it made its own.
        let by_b = n_record("b", 1, 2000, 3, Some(2));
        for order in [
            vec![vec![make.clone(), by_a.clone(), by_b.clone()]],
            vec![vec![make.clone(), by_b.clone()], vec![by_a.clone()]],
            vec![vec![by_b.clone()], vec![make.clone(), by_a.clone()]],
        ] {
            let (conn, registry) = device("c");
            for batch in order {
                apply_batch(&conn, &registry, "c", batch).unwrap();
            }
            assert!(value_rows(&conn).is_empty());
            assert_eq!(count(&conn, "SELECT n FROM fake_things"), 3);
        }
    }

    #[test]
    fn a_clash_is_the_same_row_whatever_order_the_records_arrive_in() {
        let make = n_record("a", 1, 1000, 1, None);
        let by_a = n_record("a", 2, 1500, 2, Some(1));
        let by_b = n_record("b", 1, 2000, 3, Some(1));
        let later = n_record("a", 3, 3000, 4, Some(2));
        let mut seen = Vec::new();
        for order in [
            vec![vec![
                make.clone(),
                by_a.clone(),
                by_b.clone(),
                later.clone(),
            ]],
            vec![vec![by_b.clone()], vec![make.clone(), by_a.clone()]],
            vec![vec![make.clone(), by_b.clone()], vec![by_a.clone()]],
        ] {
            let (conn, registry) = device("c");
            for batch in order {
                apply_batch(&conn, &registry, "c", batch).unwrap();
            }
            seen.push(value_rows(&conn));
        }
        assert_eq!(seen[1].len(), 1, "{:?}", seen[1]);
        assert_eq!(seen[1], seen[2]);
        assert_eq!(seen[1][0].1, json!({"n": 3}));
        assert_eq!(seen[1][0].2, json!({"n": 2}));
        // `later` was made on A after A's own change; the newest value now beats B's, which is
        // a second clash (A had not seen B's), kept 4 over 3.
        assert_eq!(seen[0].len(), 2, "{:?}", seen[0]);
    }

    #[test]
    fn a_row_logged_before_a_missing_record_arrived_is_taken_back() {
        let (conn, registry) = device("c");
        apply_batch(
            &conn,
            &registry,
            "c",
            vec![
                n_record("a", 1, 1000, 1, None),
                n_record("b", 1, 2000, 3, Some(2)),
            ],
        )
        .unwrap();
        // Without A's change in between, B's looks like a clash.
        assert_eq!(value_rows(&conn).len(), 1);
        apply_batch(
            &conn,
            &registry,
            "c",
            vec![n_record("a", 2, 1500, 2, Some(1))],
        )
        .unwrap();
        assert!(value_rows(&conn).is_empty());
    }

    #[test]
    fn records_from_before_the_replaced_value_travelled_are_never_logged() {
        let (conn, registry) = device("c");
        let mut old = n_record("b", 1, 2000, 3, Some(9));
        old.prev.clear();
        apply_batch(
            &conn,
            &registry,
            "c",
            vec![
                n_record("a", 1, 1000, 1, None),
                n_record("a", 2, 1500, 2, Some(1)),
                old,
            ],
        )
        .unwrap();
        assert!(value_rows(&conn).is_empty());
        assert_eq!(count(&conn, "SELECT n FROM fake_things"), 3);
    }

    #[test]
    fn a_used_outcome_that_arrives_before_the_row_is_taken_when_the_row_is_made() {
        let (conn, registry) = device("c");
        let make = n_record("a", 1, 1000, 1, None);
        let by_a = n_record("a", 2, 1500, 2, Some(1));
        let by_b = n_record("b", 1, 2000, 3, Some(1));
        apply_batch(&conn, &registry, "c", vec![make, by_b]).unwrap();
        // Another device made the row (from the records it had) and pressed "Use".
        let id = value_rows(&conn);
        assert!(id.is_empty(), "no clash yet: A's change is missing here");
        let row_id = {
            let (other, other_registry) = device("d");
            apply_batch(
                &other,
                &other_registry,
                "d",
                vec![
                    n_record("a", 1, 1000, 1, None),
                    by_a.clone(),
                    n_record("b", 1, 2000, 3, Some(1)),
                ],
            )
            .unwrap();
            value_rows(&other)[0].0.clone()
        };
        let mut used = record("d", 1, &row_id, json!({"used_at": 5000, "used_by": "d"}));
        used.entity = resolutions::ENTITY.into();
        used.module = crate::MODULE_ID.into();
        used.hlc_ms = 3000;
        apply_batch(&conn, &registry, "c", vec![used]).unwrap();
        apply_batch(&conn, &registry, "c", vec![by_a]).unwrap();
        let row = resolutions::get(&conn, &row_id).unwrap().unwrap();
        assert_eq!(row.used_at, Some(5000));
    }
}
