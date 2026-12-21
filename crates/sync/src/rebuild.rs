//! Delivery order must not matter (ADR 0017): the state of a record is the merge of every
//! record of it that is stored. A record for a row this device had not made yet used to be
//! dropped (kept for relay only) with its field clocks already raised, so when the record that
//! creates the row came later with an older clock, the newer values were lost or the row was
//! never made. This builds a row from the change log instead: per unit of fields, the newest
//! stored record wins. Never log field values.

use std::collections::BTreeMap;

use mnemora_core::changelog::ChangeOp;
use mnemora_core::editing;
use mnemora_core::hlc::Stamp;
use mnemora_core::settings;
use mnemora_core::syncable::{FieldClass, RemoteChange, SyncEntity, wire_fields};
use mnemora_core::util::now_ms;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::{Map, Value};

use crate::error::SyncError;
use crate::registry::Registry;
use crate::wire::WireRecord;

/// The name of the one-time repair in `sync_repairs`.
const APPLY_ORDER_REPAIR: &str = "apply-order-1";

/// Whether the engine builds rows of `entity` from the log: Sync's own records and Preferences
/// have their own rules, and the AI Module applies its own.
pub(crate) fn rebuilds(entity: &str, module: &str) -> bool {
    !entity.starts_with("sync_") && entity != settings::ENTITY && module != "ai"
}

/// The values of `entity_id` as the stored records say: for each unit (a group, or a field
/// alone) the values of the newest record that carries it. `extra` is a record about to be
/// stored, counted as if it were. Derived fields are never in it.
pub(crate) fn merged_fields(
    conn: &Connection,
    schema: &SyncEntity,
    me: &str,
    entity_id: &str,
    extra: Option<&WireRecord>,
) -> Result<Map<String, Value>, SyncError> {
    let mut records: Vec<(Stamp, Map<String, Value>)> = Vec::new();
    let mut stmt = conn.prepare(
        "SELECT fields, snapshot, origin_device, hlc_ms, hlc_counter FROM change_log
         WHERE entity = ?1 AND entity_id = ?2",
    )?;
    let mut rows = stmt.query(params![schema.name, entity_id])?;
    while let Some(row) = rows.next()? {
        let fields: Option<String> = row.get(0)?;
        let snapshot: String = row.get(1)?;
        let origin: String = row.get(2)?;
        let fields = fields
            .and_then(|f| serde_json::from_str::<Value>(&f).ok())
            .and_then(|v| match v {
                Value::Object(map) => Some(map),
                _ => None,
            });
        let snapshot: Value = serde_json::from_str(&snapshot).unwrap_or(Value::Null);
        let wire = wire_fields(schema, fields, &snapshot, origin == me);
        let stamp = Stamp {
            ms: row.get(3)?,
            counter: row.get(4)?,
            device: origin,
        };
        records.push((stamp, wire));
    }
    if let Some(record) = extra {
        let stamp = Stamp {
            ms: record.hlc_ms,
            counter: record.hlc_counter,
            device: record.origin_device.clone(),
        };
        records.push((stamp, record.fields.clone()));
    }
    // Newest first, for the members a record of the unit does not carry (a record from an old
    // device id can name one member of a group): they come from the newest record that does.
    records.sort_by(|a, b| b.0.cmp(&a.0));
    // The newest record per unit, then its members.
    let mut newest: BTreeMap<&str, &Stamp> = BTreeMap::new();
    for (stamp, wire) in &records {
        for field in schema.fields {
            if field.class != FieldClass::Derived && wire.contains_key(field.name) {
                let unit = field.group.unwrap_or(field.name);
                if newest.get(unit).is_none_or(|held| stamp > *held) {
                    newest.insert(unit, stamp);
                }
            }
        }
    }
    let mut out = Map::new();
    for field in schema.fields {
        let unit = field.group.unwrap_or(field.name);
        let Some(top) = newest.get(unit) else {
            continue;
        };
        let from_top = records
            .iter()
            .filter(|(stamp, _)| stamp == *top)
            .find_map(|(_, wire)| wire.get(field.name));
        let value = from_top.or_else(|| records.iter().find_map(|(_, wire)| wire.get(field.name)));
        if let Some(value) = value {
            out.insert(field.name.to_owned(), value.clone());
        }
    }
    Ok(out)
}

/// Rebuilds the rows that cannot be told apart from what the log says. With `pending_only`, only
/// those the log knows records of but this device has no row for (the newest stored snapshot is
/// not a row's): a parent that arrived since lets a Comment be made. Returns how many rows
/// changed. Rows held back for an open editor are left to its release.
pub(crate) fn heal(
    conn: &Connection,
    registry: &Registry,
    me: &str,
    pending_only: bool,
) -> Result<usize, SyncError> {
    let mut changed = 0;
    for name in registry.entities() {
        let Some((module, schema)) = registry.find(name) else {
            continue;
        };
        if !rebuilds(name, module.id()) {
            continue;
        }
        let mut stmt = conn.prepare(
            "SELECT c.entity_id, MIN(c.at),
                    (SELECT json_extract(l.snapshot, '$.id') IS NOT NULL FROM change_log l
                     WHERE l.entity = c.entity AND l.entity_id = c.entity_id
                     ORDER BY l.seq DESC LIMIT 1)
             FROM change_log c WHERE c.entity = ?1 AND c.op = 'create' GROUP BY c.entity_id",
        )?;
        let ids = stmt
            .query_map([name], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, bool>(2)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (id, at, has_row) in ids {
            if (pending_only && has_row) || !editing::held(conn, name, &id, now_ms())?.is_empty() {
                continue;
            }
            let mut merged = merged_fields(conn, schema, me, &id, None)?;
            if has_row {
                // The text of a row that exists is the replay of its records (merged three-way,
                // clashes asked about): the repair leaves it to that.
                let texts: Vec<&str> = schema
                    .fields
                    .iter()
                    .filter(|f| f.class == FieldClass::Text)
                    .map(|f| f.group.unwrap_or(f.name))
                    .collect();
                for field in schema.fields {
                    if texts.contains(&field.group.unwrap_or(field.name)) {
                        merged.remove(field.name);
                    }
                }
            }
            let outcome = module.apply_remote(
                conn,
                &RemoteChange {
                    entity: name,
                    entity_id: &id,
                    op: ChangeOp::Create,
                    at,
                    fields: &merged,
                    settings: registry.settings(),
                },
            )?;
            if outcome.changed {
                changed += 1;
            }
        }
    }
    Ok(changed)
}

/// Heals once (per database) the rows an older build left out of step with the change log.
/// Returns how many rows it changed; nothing more is done on later calls.
pub fn repair_apply_order(
    conn: &Connection,
    registry: &Registry,
    me: &str,
) -> Result<usize, SyncError> {
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    let done: Option<i64> = tx
        .query_row(
            "SELECT 1 FROM sync_repairs WHERE name = ?1",
            [APPLY_ORDER_REPAIR],
            |r| r.get(0),
        )
        .optional()?;
    if done.is_some() {
        return Ok(0);
    }
    let changed = heal(&tx, registry, me, false)?;
    tx.execute(
        "INSERT INTO sync_repairs(name, at) VALUES (?1, ?2)",
        params![APPLY_ORDER_REPAIR, now_ms()],
    )?;
    tx.commit()?;
    tracing::info!(target: "sync", rows = changed, "rebuilt rows that disagreed with the change log");
    Ok(changed)
}
