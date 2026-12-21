//! The version vector: the highest sequence seen per entity and origin device. Records stream
//! per origin in sequence order, so "seen up to N" means "holds every record of that origin up
//! to N", whichever device they came through. Other devices' entries live in `sync_seen` and
//! advance in the transaction that stores what they count; this device's own entry is the
//! newest record it made.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, params};

use crate::error::SyncError;
use crate::registry::Registry;
use crate::wire::Vector;

/// What this device holds of `entity`: `{origin device: highest sequence}`, itself included.
/// Every origin in the change log counts, whether its records arrived by sync, are this
/// device's own, or were written under another id (a changed identity, a seed), so the device
/// relays them all (ADR 0017). `sync_seen` adds origins whose newest rows are no longer logged.
pub fn of_entity(conn: &Connection, entity: &str) -> Result<BTreeMap<String, i64>, SyncError> {
    let mut held = BTreeMap::new();
    for sql in [
        "SELECT device, seq FROM sync_seen WHERE entity = ?1",
        "SELECT origin_device, MAX(origin_seq) FROM change_log WHERE entity = ?1
         GROUP BY origin_device",
    ] {
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map([entity], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })?;
        for row in rows {
            let (device, seq) = row?;
            let slot = held.entry(device).or_insert(seq);
            *slot = (*slot).max(seq);
        }
    }
    Ok(held)
}

/// The whole vector, for every entity that syncs.
pub fn all(conn: &Connection, registry: &Registry) -> Result<Vector, SyncError> {
    registry
        .entities()
        .into_iter()
        .map(|entity| Ok((entity.to_owned(), of_entity(conn, entity)?)))
        .collect()
}

/// Highest sequence seen from `device` for `entity` (0 when none).
pub fn seen(conn: &Connection, entity: &str, device: &str) -> Result<i64, SyncError> {
    Ok(conn
        .query_row(
            "SELECT seq FROM sync_seen WHERE entity = ?1 AND device = ?2",
            [entity, device],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or(0))
}

/// Records that records of `entity` from `device` are held up to `seq`.
pub fn advance(conn: &Connection, entity: &str, device: &str, seq: i64) -> Result<(), SyncError> {
    conn.execute(
        "INSERT INTO sync_seen(entity, device, seq) VALUES (?1, ?2, ?3)
         ON CONFLICT(entity, device) DO UPDATE SET seq = MAX(seq, excluded.seq)",
        params![entity, device, seq],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE sync_seen(entity TEXT, device TEXT, seq INTEGER,
                 PRIMARY KEY(entity, device));
             CREATE TABLE change_log(entity TEXT, origin_device TEXT, origin_seq INTEGER);",
        )
        .unwrap();
        conn
    }

    #[test]
    fn the_vector_covers_every_origin_in_the_change_log_even_one_sync_never_saw() {
        let conn = conn();
        advance(&conn, "thing", "peer", 4).unwrap();
        for (device, seq) in [
            ("me", 1),
            ("me", 2),
            ("old-id", 1),
            ("old-id", 7),
            ("peer", 3),
        ] {
            conn.execute(
                "INSERT INTO change_log VALUES ('thing', ?1, ?2)",
                params![device, seq],
            )
            .unwrap();
        }
        conn.execute(
            "INSERT INTO change_log VALUES ('other', 'elsewhere', 9)",
            [],
        )
        .unwrap();

        let held = of_entity(&conn, "thing").unwrap();
        assert_eq!(
            held,
            BTreeMap::from([
                ("me".to_owned(), 2),
                ("old-id".to_owned(), 7),
                ("peer".to_owned(), 4),
            ])
        );
    }
}
