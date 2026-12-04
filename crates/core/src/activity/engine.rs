//! The Activity engine: finds the items a range touched, has their Module describe them once,
//! and nets, drops and filters the rows. Computed on read.

use std::collections::{BTreeMap, HashSet};

use rusqlite::Connection;

use super::{Describer, ItemRef, KindSpec, Row};
use crate::changelog::{self, RecordRef, Source};
use crate::error::AppResult;
use crate::search::{Matcher, query};

/// What to read. Ranges are UTC milliseconds, end excluded.
#[derive(Debug, Clone, Default)]
pub struct Query {
    /// First instant.
    pub from: i64,
    /// First instant after the range.
    pub to: i64,
    /// Modules to read; empty is all.
    pub modules: Vec<String>,
    /// Kinds to keep: `done` (that kind in every Module) or `todo:done` (in one Module). `None`
    /// keeps every kind that is not hidden; a hidden kind shows only when named.
    pub kinds: Option<Vec<String>>,
    /// Devices (by id) whose records to keep; empty is all.
    pub devices: Vec<String>,
    /// Sources to keep: `widget`, `quick_add`, `automatic`, or `sync` (made on another device);
    /// empty is all.
    pub sources: Vec<String>,
    /// Only this item's rows: its History.
    pub item: Option<ItemRef>,
    /// Only the rows of the item with this id, found among the range's records (the Module and
    /// kind of item need not be known).
    pub item_id: Option<String>,
    /// Words every row must hold in its line, excerpt or title.
    pub words: Option<String>,
}

/// Every Module's describer.
pub struct Activity {
    describers: Vec<Box<dyn Describer>>,
}

impl Activity {
    /// Activity over the Modules' describers.
    pub fn new(describers: Vec<Box<dyn Describer>>) -> Self {
        Self { describers }
    }

    /// The static id of a Module that describes Activity.
    pub fn module_id(&self, module: &str) -> Option<&'static str> {
        self.describer(module).map(Describer::module)
    }

    /// The Modules that describe Activity, as the Tool's `modules` argument names them.
    pub fn modules(&self) -> Vec<&'static str> {
        self.describers.iter().map(|d| d.module()).collect()
    }

    /// Every kind any Module describes, hidden ones too, in Module order.
    pub fn kinds(&self) -> Vec<KindSpec> {
        self.describers
            .iter()
            .flat_map(|d| d.kinds().iter().copied())
            .collect()
    }

    /// Every kind with the Module that describes it, hidden ones too, in Module order.
    pub fn kinds_by_module(&self) -> Vec<(&'static str, KindSpec)> {
        self.describers
            .iter()
            .flat_map(|d| d.kinds().iter().map(|k| (d.module(), *k)))
            .collect()
    }

    fn describer(&self, module: &str) -> Option<&dyn Describer> {
        self.describers
            .iter()
            .find(|d| d.module() == module)
            .map(AsRef::as_ref)
    }

    /// The rows of `q`, oldest first by clock; callers reverse for a newest-first page.
    /// `this_device` is the device reading: a record from another one is "via Sync".
    pub fn rows(&self, conn: &Connection, this_device: &str, q: &Query) -> AppResult<Vec<Row>> {
        let mut rows = Vec::new();
        for item in self.items(conn, q)? {
            let Some(describer) = self.describer(&item.module) else {
                continue;
            };
            rows.extend(net_undos(describer.describe(conn, &item)?));
        }
        rows.retain(|r| (q.from..q.to).contains(&r.at));
        // Back-filled changes were not seen when they happened: only the item's existence shows.
        rows.retain(|r| !r.backfilled || r.existed);
        let hidden = self.hidden_kinds();
        let words = q.words.as_deref().map(matchers).filter(|m| !m.is_empty());
        rows.retain(|r| keep(r, q, this_device, &hidden, words.as_deref()));
        rows.sort_by(|a, b| {
            (a.clock, &a.record.device, a.record.seq).cmp(&(
                b.clock,
                &b.record.device,
                b.record.seq,
            ))
        });
        Ok(rows)
    }

    /// The items the query's records belong to, each once, in the order first met.
    fn items(&self, conn: &Connection, q: &Query) -> AppResult<Vec<ItemRef>> {
        if let Some(item) = &q.item {
            let named = q.modules.is_empty() || q.modules.contains(&item.module);
            return Ok(if named {
                vec![item.clone()]
            } else {
                Vec::new()
            });
        }
        let modules: Vec<&str> = if q.modules.is_empty() {
            Vec::new()
        } else {
            q.modules.iter().map(String::as_str).collect()
        };
        let found = changelog::read_when(
            conn,
            (!modules.is_empty()).then_some(modules.as_slice()),
            q.from,
            q.to,
        )?;
        let mut seen = HashSet::new();
        let mut items = Vec::new();
        for record in &found {
            let Some(item) = self.describers.iter().find_map(|d| d.item_of(record)) else {
                continue;
            };
            if q.item_id.as_deref().is_some_and(|id| id != item.id) {
                continue;
            }
            if seen.insert(item.clone()) {
                items.push(item);
            }
        }
        Ok(items)
    }

    /// The kinds that show only when named, as (Module, kind).
    fn hidden_kinds(&self) -> HashSet<(&'static str, &'static str)> {
        self.describers
            .iter()
            .flat_map(|d| d.kinds().iter().map(|k| (d.module(), k)))
            .filter(|(_, k)| k.hidden)
            .map(|(module, k)| (module, k.name))
            .collect()
    }
}

/// One item's rows without the Undos and what they undid: a toast Undo cancels the change it
/// reverses. The undone record may be older than the range, so this runs over the item's whole
/// log.
fn net_undos(rows: Vec<Row>) -> Vec<Row> {
    let undone: HashSet<RecordRef> = rows.iter().filter_map(|r| r.undo_of.clone()).collect();
    rows.into_iter()
        .filter(|r| r.undo_of.is_none() && !undone.contains(&r.record))
        .collect()
}

/// A matcher for each term of `words`: every term must match.
fn matchers(words: &str) -> Vec<Matcher> {
    query::parse(words)
        .into_iter()
        .map(|term| Matcher::new(&[term], &[]))
        .collect()
}

fn keep(
    row: &Row,
    q: &Query,
    this_device: &str,
    hidden: &HashSet<(&'static str, &'static str)>,
    words: Option<&[Matcher]>,
) -> bool {
    let kind_ok = match &q.kinds {
        Some(kinds) => kinds.iter().any(|k| names_kind(k, row)),
        None => !hidden.contains(&(row.item.module.as_str(), row.kind)),
    };
    kind_ok
        && (q.modules.is_empty() || q.modules.contains(&row.item.module))
        && q.item_id.as_deref().is_none_or(|id| id == row.item.id)
        && (q.devices.is_empty() || q.devices.contains(&row.device))
        && (q.sources.is_empty() || q.sources.iter().any(|s| from_source(row, s, this_device)))
        && words.is_none_or(|all| {
            let text = format!(
                "{} {} {}",
                row.line,
                row.excerpt.as_deref().unwrap_or_default(),
                row.title
            );
            all.iter().all(|m| m.matches(&text))
        })
}

/// Whether the `kind` a query names is the row's: `done` is that kind in every Module, `todo:done` in
/// the Module named. Modules may share a kind's name ("deleted") and still be filtered apart.
fn names_kind(kind: &str, row: &Row) -> bool {
    match kind.split_once(':') {
        Some((module, name)) => module == row.item.module && name == row.kind,
        None => kind == row.kind,
    }
}

/// Whether the row came from the `source` a filter names.
fn from_source(row: &Row, source: &str, this_device: &str) -> bool {
    match source {
        "sync" => row.device != this_device,
        other => Source::parse(other).is_some_and(|s| row.source == Some(s)),
    }
}

impl Activity {
    /// How many rows each Module and kind has.
    pub fn counts(rows: &[Row]) -> BTreeMap<(String, &'static str), usize> {
        let mut counts = BTreeMap::new();
        for row in rows {
            *counts
                .entry((row.item.module.clone(), row.kind))
                .or_insert(0) += 1;
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use rusqlite::params;
    use serde_json::json;

    use super::*;
    use crate::activity::{KindSpec, Status};
    use crate::changelog::{Change, ChangeOp, EntityRecord, Mark, marked};
    use crate::db::{self, migrate};
    use crate::hlc;
    use crate::module::CoreModule;

    const KINDS: &[KindSpec] = &[
        KindSpec {
            name: "made",
            label: "Made",
            hidden: false,
        },
        KindSpec {
            name: "changed",
            label: "Changed",
            hidden: false,
        },
        KindSpec {
            name: "tweaked",
            label: "Tweaked",
            hidden: true,
        },
    ];

    /// One row per record: made (create), tweaked (tick, hidden) or changed.
    struct Demo;

    impl Describer for Demo {
        fn module(&self) -> &'static str {
            "demo"
        }
        fn kinds(&self) -> &'static [KindSpec] {
            KINDS
        }
        fn item_of(&self, rec: &EntityRecord) -> Option<ItemRef> {
            (rec.entity == "thing").then(|| ItemRef {
                module: "demo".into(),
                entity: "thing".into(),
                id: rec.entity_id.clone(),
            })
        }
        fn describe(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
            let records = changelog::read(conn, "thing", &item.id)?;
            let title = records
                .last()
                .and_then(|r| r.snapshot["title"].as_str())
                .unwrap_or_default()
                .to_owned();
            Ok(records
                .into_iter()
                .map(|r| {
                    let existed = r.backfilled && r.op == "create";
                    Row {
                        item: item.clone(),
                        kind: match r.op.as_str() {
                            "create" => "made",
                            "tick" => "tweaked",
                            _ => "changed",
                        },
                        at: r.existed_at.unwrap_or(r.at),
                        clock: r.clock,
                        record: r.origin,
                        undo_of: r.undo_of,
                        line: r.snapshot["line"].as_str().unwrap_or_default().to_owned(),
                        excerpt: r.snapshot["excerpt"].as_str().map(str::to_owned),
                        title: title.clone(),
                        date: None,
                        status: Status::None,
                        device: r.device,
                        source: r.source.as_deref().and_then(Source::parse),
                        existed,
                        backfilled: r.backfilled,
                        link: None,
                    }
                })
                .collect())
        }
    }

    fn activity() -> Activity {
        Activity::new(vec![Box::new(Demo)])
    }

    fn migrated() -> Connection {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule], dir.path()).unwrap();
        conn
    }

    /// Records a change of thing `id` and dates it `at`.
    fn put(conn: &Connection, id: &str, op: ChangeOp, line: &str, at: i64) {
        changelog::record(
            conn,
            &Change {
                module: "demo".into(),
                entity: "thing".into(),
                entity_id: id.into(),
                op,
                session_id: None,
                snapshot: json!({"title": format!("Thing {id}"), "line": line}),
            },
        )
        .unwrap();
        date_latest(conn, at);
    }

    fn date_latest(conn: &Connection, at: i64) {
        conn.execute(
            "UPDATE change_log SET at = ?1 WHERE seq = (SELECT MAX(seq) FROM change_log)",
            params![at],
        )
        .unwrap();
    }

    fn query(from: i64, to: i64) -> Query {
        Query {
            from,
            to,
            ..Query::default()
        }
    }

    fn lines(rows: &[Row]) -> Vec<&str> {
        rows.iter().map(|r| r.line.as_str()).collect()
    }

    fn me(conn: &Connection) -> String {
        hlc::device_id(conn).unwrap()
    }

    #[test]
    fn a_toast_undo_hides_the_change_and_itself() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "made", 100);
        put(&conn, "a", ChangeOp::Update, "oops", 200);
        marked(
            Mark {
                source: None,
                undo: true,
            },
            || put(&conn, "a", ChangeOp::Update, "undo", 300),
        );
        put(&conn, "a", ChangeOp::Update, "by hand later", 400);
        let rows = activity().rows(&conn, &me(&conn), &query(0, 1000)).unwrap();
        assert_eq!(lines(&rows), ["made", "by hand later"]);
    }

    #[test]
    fn an_undo_in_range_nets_a_change_made_before_the_range() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "made", 100);
        put(&conn, "a", ChangeOp::Update, "oops", 200);
        marked(
            Mark {
                source: None,
                undo: true,
            },
            || put(&conn, "a", ChangeOp::Update, "undo", 300),
        );
        let device = me(&conn);
        let later = activity().rows(&conn, &device, &query(250, 400)).unwrap();
        assert!(later.is_empty(), "{later:?}");
        let earlier = activity().rows(&conn, &device, &query(0, 250)).unwrap();
        assert_eq!(lines(&earlier), ["made"]);
    }

    #[test]
    fn a_back_filled_update_is_hidden_and_a_back_filled_create_shows_when_it_existed() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "Already existed", 5_000);
        conn.execute("UPDATE change_log SET backfilled = 1, existed_at = 50", [])
            .unwrap();
        put(&conn, "a", ChangeOp::Update, "back-filled change", 5_001);
        conn.execute(
            "UPDATE change_log SET backfilled = 1 WHERE op = 'update'",
            [],
        )
        .unwrap();
        let device = me(&conn);
        let then = activity().rows(&conn, &device, &query(0, 100)).unwrap();
        assert_eq!(lines(&then), ["Already existed"]);
        assert!(then[0].existed && then[0].backfilled);
        assert_eq!(then[0].at, 50);
        let now = activity()
            .rows(&conn, &device, &query(4_000, 6_000))
            .unwrap();
        assert!(now.is_empty(), "{now:?}");
    }

    #[test]
    fn a_hidden_kind_shows_only_when_named() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "made", 100);
        put(&conn, "a", ChangeOp::Tick, "tweak", 200);
        let device = me(&conn);
        let plain = activity().rows(&conn, &device, &query(0, 1000)).unwrap();
        assert_eq!(lines(&plain), ["made"]);
        let mut named = query(0, 1000);
        named.kinds = Some(vec!["tweaked".into()]);
        let only = activity().rows(&conn, &device, &named).unwrap();
        assert_eq!(lines(&only), ["tweak"]);
    }

    #[test]
    fn a_kind_can_be_named_with_its_module_so_modules_sharing_a_name_stay_apart() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "made", 100);
        put(&conn, "a", ChangeOp::Tick, "tweak", 200);
        let device = me(&conn);
        let named = |kind: &str| {
            let mut q = query(0, 1000);
            q.kinds = Some(vec![kind.into()]);
            lines(&activity().rows(&conn, &device, &q).unwrap())
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        assert_eq!(named("demo:tweaked"), ["tweak"]);
        assert!(named("other:tweaked").is_empty());
        assert_eq!(named("demo:made"), ["made"]);
        // The bare name still means that kind in every Module (the AI Tool names kinds so).
        assert_eq!(named("tweaked"), ["tweak"]);
    }

    #[test]
    fn words_match_the_line_the_excerpt_or_the_title() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "Bought bread", 100);
        put(&conn, "b", ChangeOp::Create, "Written", 200);
        // The title is matched too.
        let device = me(&conn);
        let mut by_title = query(0, 1000);
        by_title.words = Some("thing".into());
        assert_eq!(activity().rows(&conn, &device, &by_title).unwrap().len(), 2);
        let mut q = query(0, 1000);
        q.words = Some("bread".into());
        assert_eq!(
            lines(&activity().rows(&conn, &device, &q).unwrap()),
            ["Bought bread"]
        );
        q.words = Some("written".into());
        assert_eq!(
            lines(&activity().rows(&conn, &device, &q).unwrap()),
            ["Written"]
        );
        q.words = Some("bread written".into());
        assert!(activity().rows(&conn, &device, &q).unwrap().is_empty());
    }

    #[test]
    fn filters_narrow_by_module_device_and_source() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "typed", 100);
        marked(
            Mark {
                source: Some(Source::Widget),
                undo: false,
            },
            || put(&conn, "b", ChangeOp::Create, "from widget", 200),
        );
        marked(Mark::AUTOMATIC, || {
            put(&conn, "c", ChangeOp::Create, "by the app", 300);
        });
        let device = me(&conn);
        let run = |q: &Query, this: &str| lines_owned(&activity().rows(&conn, this, q).unwrap());

        let mut q = query(0, 1000);
        q.modules = vec!["other".into()];
        assert!(run(&q, &device).is_empty());

        q = query(0, 1000);
        q.devices = vec![device.clone()];
        assert_eq!(run(&q, &device).len(), 3);
        q.devices = vec!["elsewhere".into()];
        assert!(run(&q, &device).is_empty());

        q = query(0, 1000);
        q.sources = vec!["widget".into()];
        assert_eq!(run(&q, &device), ["from widget"]);
        q.sources = vec!["automatic".into(), "widget".into()];
        assert_eq!(run(&q, &device), ["from widget", "by the app"]);
    }

    #[test]
    fn a_record_from_another_device_is_via_sync() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "here", 100);
        let mut q = query(0, 1000);
        q.sources = vec!["sync".into()];
        let device = me(&conn);
        assert!(activity().rows(&conn, &device, &q).unwrap().is_empty());
        // Read from another device, the same record came from elsewhere.
        let rows = activity().rows(&conn, "the-other-device", &q).unwrap();
        assert_eq!(lines(&rows), ["here"]);
    }

    #[test]
    fn an_item_query_reads_that_items_whole_log() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "a made", 100);
        put(&conn, "b", ChangeOp::Create, "b made", 200);
        put(&conn, "a", ChangeOp::Update, "a changed", 300);
        let mut q = query(0, 1000);
        q.item = Some(ItemRef {
            module: "demo".into(),
            entity: "thing".into(),
            id: "a".into(),
        });
        let rows = activity().rows(&conn, &me(&conn), &q).unwrap();
        assert_eq!(lines(&rows), ["a made", "a changed"]);
    }

    #[test]
    fn counts_are_per_module_and_kind() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "x", 100);
        put(&conn, "b", ChangeOp::Create, "x", 200);
        put(&conn, "a", ChangeOp::Update, "x", 300);
        let rows = activity().rows(&conn, &me(&conn), &query(0, 1000)).unwrap();
        let counts = Activity::counts(&rows);
        assert_eq!(counts[&("demo".to_owned(), "made")], 2);
        assert_eq!(counts[&("demo".to_owned(), "changed")], 1);
    }

    fn lines_owned(rows: &[Row]) -> Vec<String> {
        rows.iter().map(|r| r.line.clone()).collect()
    }
}
