//! What Sync adds to the Activity page (ADR 0008, 0021): a Conflict, how it was resolved, and what
//! Sync decided without asking. These are rows on the record's own item, under that item's Module
//! (a Task or List in Todo, an Entry in Journal, a Conversation in AI, a Preference in Settings),
//! not a Module of their own. This is not the Sync log (`activity`), which is the machinery:
//! sessions, pairing, pauses.
//!
//! Records of the entities `sync_conflict` and `sync_resolution` name the record they are about
//! (`target`, `target_id`); the engine resolves that to the item through the owning Module's own
//! describer, so no Module is named here. Rows are read from the stored decision and the log:
//! the same on every device, whichever one noticed first. Values are shown, never logged.

use mnemora_core::activity::device_token;
use mnemora_core::activity::text::text_of;
use mnemora_core::activity::{Describer, ItemRef, KindSpec, Row, Status};
use mnemora_core::changelog::{self, EntityRecord, Record, Source};
use mnemora_core::error::AppResult;
use rusqlite::Connection;

use crate::MODULE_ID;
use crate::conflicts::{self, Resolution};
use crate::resolutions::{self, Kind};
use crate::resolved_view::{activity_line, unit_words};

const fn kind(name: &'static str, label: &'static str) -> KindSpec {
    KindSpec {
        name,
        label,
        hidden: false,
    }
}

const KINDS: &[KindSpec] = &[
    kind("conflict", "Conflict"),
    kind("conflict_resolved", "Conflict resolved"),
    kind("auto_resolved", "Resolved automatically"),
];

/// The Modules whose items a Conflict or an automatic decision can be about: the ones that sync.
const LENDS_TO: &[&str] = &["journal", "todo", "ai", "settings"];

/// Sync's describer of Conflicts and automatic decisions.
pub(crate) struct SyncRows;

impl Describer for SyncRows {
    fn module(&self) -> &'static str {
        MODULE_ID
    }

    fn kinds(&self) -> &'static [KindSpec] {
        KINDS
    }

    fn lends_to(&self) -> &'static [&'static str] {
        LENDS_TO
    }

    fn item_of(&self, _rec: &EntityRecord) -> Option<ItemRef> {
        None
    }

    fn target_of(&self, rec: &EntityRecord) -> Option<(String, String)> {
        let snapshot = &rec.record.snapshot;
        match rec.entity.as_str() {
            conflicts::ENTITY => {}
            // The folded "Order & preferences" line is about no one record.
            resolutions::ENTITY if text_of(snapshot, "kind") != Some(Kind::OrderPrefs.as_str()) => {
            }
            _ => return None,
        }
        let target = text_of(snapshot, "target").filter(|t| !t.is_empty())?;
        let id = text_of(snapshot, "target_id").filter(|t| !t.is_empty())?;
        Some((target.to_owned(), id.to_owned()))
    }

    fn describe(&self, _conn: &Connection, _item: &ItemRef) -> AppResult<Vec<Row>> {
        Ok(Vec::new())
    }

    fn describe_on(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
        let mut rows = Vec::new();
        for id in ids(conn, "sync_conflicts", &item.id)? {
            rows.extend(conflict_rows(conn, item, &id)?);
        }
        for id in ids(conn, "sync_resolutions", &item.id)? {
            rows.extend(auto_row(conn, item, &id)?);
        }
        Ok(rows)
    }
}

/// The ids of the stored decisions whose target is `target_id`.
fn ids(conn: &Connection, table: &str, target_id: &str) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare(&format!("SELECT id FROM {table} WHERE target_id = ?1"))?;
    let found = stmt.query_map([target_id], |r| r.get(0))?;
    Ok(found.collect::<Result<_, _>>()?)
}

/// A device as a line names it: its id as a token the screen fills with the name (see
/// `device_token`), so the row reads the same on every device whatever each one calls the others.
fn who(device: &str) -> String {
    device_token(device)
}

/// A row of `record`, to be filled with the item's standing by the engine.
fn row(
    item: &ItemRef,
    record: &Record,
    kind: &'static str,
    line: String,
    conflict: Option<String>,
) -> Row {
    Row {
        item: item.clone(),
        kind,
        at: record.at,
        clock: record.clock,
        record: record.origin.clone(),
        undo_of: None,
        line,
        excerpt: None,
        title: String::new(),
        date: None,
        status: Status::None,
        device: record.device.clone(),
        source: record.source.as_deref().and_then(Source::parse),
        existed: false,
        backfilled: record.backfilled,
        link: None,
        conflict,
    }
}

/// The rows of one Conflict: when it was raised, and how the person ended it. Every device that
/// met the clash logged it, so the earliest record by clock stands for all of them. The end is the record of the device
/// that resolved it: every device's own record of the clash is rewritten when it resolves it, so
/// an earlier one may say so on one device and not yet on another.
fn conflict_rows(conn: &Connection, item: &ItemRef, id: &str) -> AppResult<Vec<Row>> {
    let Some(stored) = conflicts::get(conn, id)? else {
        return Ok(Vec::new());
    };
    let records = changelog::read(conn, conflicts::ENTITY, id)?;
    let Some(first) = records.first() else {
        return Ok(Vec::new());
    };
    let what = unit_words(&stored.field);
    let mut rows = vec![row(
        item,
        first,
        "conflict",
        if stored.open {
            format!("{what} edited on both devices · waiting for you")
        } else {
            format!("{what} edited on both devices")
        },
        stored.open.then(|| id.to_owned()),
    )];
    let kept = match stored.resolution.as_deref() {
        Some(r) if r == Resolution::KeptThis.as_str() => {
            Some(format!("Kept {}’s", who(&stored.a_device)))
        }
        Some(r) if r == Resolution::KeptOther.as_str() => {
            Some(format!("Kept {}’s", who(&stored.b_device)))
        }
        Some(r) if r == Resolution::Merged.as_str() => Some("Merged both versions".to_owned()),
        _ => None,
    };
    if let Some(line) = kept
        && !stored.open
        && let Some(done) = records
            .iter()
            .rev()
            .find(|r| {
                text_of(&r.snapshot, "status") == Some("resolved")
                    && stored
                        .resolved_by
                        .as_deref()
                        .is_none_or(|by| r.device == by)
            })
            .or(records.last())
    {
        rows.push(row(item, done, "conflict_resolved", line, None));
    }
    Ok(rows)
}

/// The row of one automatic decision, tagged automatic whatever device logged it.
fn auto_row(conn: &Connection, item: &ItemRef, id: &str) -> AppResult<Option<Row>> {
    let Some(stored) = resolutions::get(conn, id)? else {
        return Ok(None);
    };
    let Some(first) = changelog::read(conn, resolutions::ENTITY, id)?
        .into_iter()
        .next()
    else {
        return Ok(None);
    };
    let Some(line) = activity_line(conn, &stored, &who)? else {
        return Ok(None);
    };
    let mut made = row(item, &first, "auto_resolved", line, None);
    made.source = Some(Source::Automatic);
    Ok(Some(made))
}

#[cfg(test)]
mod tests {
    use mnemora_core::activity::{Activity, Devices, Query};
    use mnemora_core::changelog::{Change, ChangeOp};
    use mnemora_core::db::{self, migrate};
    use mnemora_core::hlc;
    use mnemora_core::module::CoreModule;
    use serde_json::{Map, Value, json};

    use super::*;
    use crate::SyncModule;
    use crate::texts::Clashed;

    /// A Module's describer that owns the items of one entity and shows no rows of its own.
    struct Owner {
        module: &'static str,
        entity: &'static str,
    }

    impl Describer for Owner {
        fn module(&self) -> &'static str {
            self.module
        }
        fn kinds(&self) -> &'static [KindSpec] {
            &[]
        }
        fn item_of(&self, rec: &EntityRecord) -> Option<ItemRef> {
            (rec.entity == self.entity).then(|| ItemRef {
                module: self.module.to_owned(),
                entity: "thing".to_owned(),
                id: rec.entity_id.clone(),
            })
        }
        fn describe(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
            // One row so the engine has the item's standing to hand to Sync's rows.
            let records = changelog::read(conn, self.entity, &item.id)?;
            let Some(first) = records.first() else {
                return Ok(Vec::new());
            };
            let mut made = row(item, first, "owned", "made".to_owned(), None);
            made.title = "Call HDFC".to_owned();
            made.link = Some(format!("mnemora://{}?thing={}", self.module, item.id));
            Ok(vec![made])
        }
    }

    fn activity() -> Activity {
        Activity::new(vec![
            Box::new(Owner {
                module: "todo",
                entity: "todo_task",
            }),
            Box::new(Owner {
                module: "settings",
                entity: "setting",
            }),
            Box::new(SyncRows),
        ])
    }

    fn migrated() -> Connection {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &SyncModule], dir.path()).unwrap();
        conn
    }

    fn record(conn: &Connection, entity: &str, id: &str, snapshot: Value) {
        changelog::record(
            conn,
            &Change {
                module: "x".into(),
                entity: entity.into(),
                entity_id: id.into(),
                op: ChangeOp::Create,
                session_id: None,
                snapshot,
            },
        )
        .unwrap();
    }

    fn rows(conn: &Connection, modules: &[&str]) -> Vec<Row> {
        let me = hlc::device_id(conn).unwrap();
        activity()
            .rows(
                conn,
                &me,
                &Query {
                    from: 0,
                    to: i64::MAX,
                    modules: modules.iter().map(|m| (*m).to_owned()).collect(),
                    ..Query::default()
                },
            )
            .unwrap()
            .into_iter()
            .filter(|r| r.kind != "owned")
            .map(|mut r| {
                r.line = Devices::new([
                    (me.clone(), "Mac".to_owned()),
                    ("dev-pixel".to_owned(), "Phone".to_owned()),
                ])
                .fill(&r.line);
                r
            })
            .collect()
    }

    fn brief(rows: &[Row]) -> Vec<(&'static str, &str)> {
        rows.iter().map(|r| (r.kind, r.line.as_str())).collect()
    }

    fn clash(me: &str) -> Clashed {
        Clashed {
            base: "Call bank".into(),
            ours: "Call the bank".into(),
            ours_device: "dev-pixel".into(),
            ours_at: 100,
            theirs: "Call HDFC".into(),
            theirs_device: me.into(),
            theirs_at: 200,
        }
    }

    #[test]
    fn a_conflict_is_a_row_on_the_target_item_with_its_id_until_it_is_resolved() {
        let conn = migrated();
        let me = hlc::device_id(&conn).unwrap();
        record(&conn, "todo_task", "t1", json!({"title": "Call HDFC"}));
        conflicts::raise(&conn, "todo_task", "t1", "title", &clash(&me)).unwrap();
        let waiting = rows(&conn, &[]);
        assert_eq!(
            brief(&waiting),
            [("conflict", "Title edited on both devices · waiting for you")]
        );
        let row = &waiting[0];
        assert_eq!(row.item.module, "todo");
        assert_eq!(row.item.id, "t1");
        assert_eq!(row.title, "Call HDFC", "the item's own standing");
        assert_eq!(row.link.as_deref(), Some("mnemora://todo?thing=t1"));
        let id = row
            .conflict
            .clone()
            .expect("a Resolve link goes to this id");
        assert!(conflicts::get(&conn, &id).unwrap().is_some());

        // Under Todo, and not under a Module Sync's rows are not about.
        assert_eq!(rows(&conn, &["todo"]).len(), 1);
        assert!(rows(&conn, &["journal"]).is_empty());
        assert!(rows(&conn, &["sync"]).is_empty());
    }

    #[test]
    fn a_resolved_conflict_reads_whose_version_was_kept_and_no_longer_waits() {
        let conn = migrated();
        let me = hlc::device_id(&conn).unwrap();
        record(&conn, "todo_task", "t1", json!({"title": "Call HDFC"}));
        conflicts::raise(&conn, "todo_task", "t1", "title", &clash(&me)).unwrap();
        let id = rows(&conn, &[])[0].conflict.clone().unwrap();
        // The newest version (this device’s, the Mac) was kept.
        conflicts::resolve(&conn, &id, Resolution::KeptThis, &me, 300).unwrap();
        let after = rows(&conn, &[]);
        assert_eq!(
            brief(&after),
            [
                ("conflict", "Title edited on both devices"),
                ("conflict_resolved", "Kept Mac’s"),
            ]
        );
        assert!(after.iter().all(|r| r.conflict.is_none()));
    }

    #[test]
    fn keeping_the_other_version_names_the_device_it_came_from() {
        let conn = migrated();
        let me = hlc::device_id(&conn).unwrap();
        record(&conn, "todo_task", "t1", json!({"title": "Call HDFC"}));
        conflicts::raise(&conn, "todo_task", "t1", "title", &clash(&me)).unwrap();
        let id = rows(&conn, &[])[0].conflict.clone().unwrap();
        conflicts::resolve(&conn, &id, Resolution::KeptOther, &me, 300).unwrap();
        let lines: Vec<String> = rows(&conn, &[]).into_iter().map(|r| r.line).collect();
        assert_eq!(lines.last().map(String::as_str), Some("Kept Phone’s"));
    }

    fn priority_decision(target: &str, target_id: &str, me: &str) -> resolutions::Row {
        let values =
            |p: i64| -> Map<String, Value> { json!({"priority": p}).as_object().unwrap().clone() };
        resolutions::Row {
            id: format!("r-{target_id}"),
            kind: Kind::Value.as_str().to_owned(),
            target: target.to_owned(),
            target_id: target_id.to_owned(),
            field: "priority".to_owned(),
            kept: values(1),
            kept_device: "dev-pixel".to_owned(),
            replaced: values(2),
            replaced_device: me.to_owned(),
            extra: String::new(),
            at: 50,
            used_at: None,
            used_by: None,
            learned_at: 50,
            count: 0,
            detail: Vec::new(),
        }
    }

    #[test]
    fn an_automatic_decision_is_a_row_per_field_tagged_automatic() {
        let conn = migrated();
        let me = hlc::device_id(&conn).unwrap();
        record(&conn, "todo_task", "t1", json!({"title": "Call HDFC"}));
        resolutions::note(&conn, &priority_decision("todo_task", "t1", &me)).unwrap();
        let found = rows(&conn, &["todo"]);
        assert_eq!(
            brief(&found),
            [(
                "auto_resolved",
                "Priority: kept P1 (Phone), replaced P2 (Mac)"
            )]
        );
        assert_eq!(found[0].source, Some(Source::Automatic));
        assert_eq!(found[0].item.id, "t1");
        assert!(found[0].conflict.is_none());
    }

    #[test]
    fn a_decision_about_a_preference_sits_under_settings() {
        let conn = migrated();
        let me = hlc::device_id(&conn).unwrap();
        record(
            &conn,
            "setting",
            "core.week_start",
            json!({"module": "core", "key": "week_start", "value": "mon"}),
        );
        let mut decision = priority_decision("setting", "core.week_start", &me);
        decision.field = "value".into();
        decision.kept = json!({"value": "mon"}).as_object().unwrap().clone();
        decision.replaced = json!({"value": "sun"}).as_object().unwrap().clone();
        resolutions::note(&conn, &decision).unwrap();
        let found = rows(&conn, &["settings"]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].item.module, "settings");
        assert_eq!(found[0].kind, "auto_resolved");
        assert!(rows(&conn, &["todo"]).is_empty());
    }

    #[test]
    fn the_folded_order_and_preferences_line_is_not_an_item_row() {
        let conn = migrated();
        let me = hlc::device_id(&conn).unwrap();
        record(&conn, "todo_task", "t1", json!({"title": "x"}));
        let mut folded = priority_decision("", "", &me);
        folded.kind = Kind::OrderPrefs.as_str().to_owned();
        folded.id = "folded".into();
        resolutions::note(&conn, &folded).unwrap();
        assert!(rows(&conn, &[]).is_empty());
    }

    #[test]
    fn sync_is_not_a_module_of_the_page_but_its_kinds_are_offered_under_the_modules_it_lends_to() {
        let engine = activity();
        assert_eq!(engine.modules(), ["todo", "settings"]);
        let todo_kinds: Vec<&str> = engine
            .kinds_by_module()
            .into_iter()
            .filter(|(m, _)| *m == "todo")
            .map(|(_, k)| k.name)
            .collect();
        assert_eq!(
            todo_kinds,
            ["conflict", "conflict_resolved", "auto_resolved"]
        );
    }
}
