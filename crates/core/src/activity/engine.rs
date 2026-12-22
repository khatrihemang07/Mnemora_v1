//! The Activity engine: finds the items a range touched, has their Module describe them once,
//! and nets, drops and filters the rows. Computed on read.

use std::collections::{BTreeMap, HashSet};

use rusqlite::Connection;

use super::{Describer, ItemRef, KindSpec, Lender, Reverter, Row};
use crate::changelog::{self, EntityRecord, RecordRef};
use crate::error::AppResult;
use crate::module::Module;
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
    /// Only this item's rows: its History.
    pub item: Option<ItemRef>,
    /// Only the rows of the item with this id, found among the range's records (the Module and
    /// kind of item need not be known).
    pub item_id: Option<String>,
    /// Words every row must hold in its line, excerpt or title.
    pub words: Option<String>,
    /// Keep only the changes the AI made (`Source::Ai`).
    pub by_ai: bool,
    /// Instead of the range: the rows of every item that has a record that reached this device's
    /// log after this local sequence, however old the record's time (what Sync brings is dated by
    /// its origin). `from` and `to` are not applied.
    pub after_seq: Option<i64>,
}

/// Every Module's describer.
pub struct Activity {
    pub(super) describers: Vec<Box<dyn Describer>>,
    lenders: Vec<Box<dyn Lender>>,
    pub(super) reverters: Vec<Box<dyn Reverter>>,
}

impl Activity {
    /// Activity over the Modules' describers.
    pub fn new(describers: Vec<Box<dyn Describer>>) -> Self {
        Self {
            describers,
            lenders: Vec::new(),
            reverters: Vec::new(),
        }
    }

    /// Adds the Modules that only lend rows to other Modules' items (Sync's).
    #[must_use]
    pub fn with_lenders(mut self, lenders: Vec<Box<dyn Lender>>) -> Self {
        self.lenders = lenders;
        self
    }

    /// Adds the Modules' Undo seams: what puts an item's fields back.
    #[must_use]
    pub fn with_reverters(mut self, reverters: Vec<Box<dyn Reverter>>) -> Self {
        self.reverters = reverters;
        self
    }

    /// Activity over every Module's describer and lender, switched-off Modules included (ADR
    /// 0021). Core's (Preferences, the Settings rows) goes last, so Settings reads last among the
    /// Modules.
    pub fn of_modules(modules: &[Box<dyn Module>]) -> Self {
        let (core, others): (Vec<_>, Vec<_>) = modules.iter().partition(|m| m.id() == "core");
        let ordered = || others.iter().chain(core.iter());
        Self::new(ordered().filter_map(|m| m.activity()).collect())
            .with_lenders(ordered().filter_map(|m| m.activity_lender()).collect())
            .with_reverters(ordered().filter_map(|m| m.reverter()).collect())
    }

    /// The static id of a Module that describes Activity.
    pub fn module_id(&self, module: &str) -> Option<&'static str> {
        self.describer(module).map(Describer::module)
    }

    /// The Modules that describe Activity, as the Tool's `modules` argument names them. A
    /// describer that only lends rows to other Modules (Sync's) is not one.
    pub fn modules(&self) -> Vec<&'static str> {
        self.describers.iter().map(|d| d.module()).collect()
    }

    /// Every kind any Module describes, hidden ones too, in Module order, each once.
    pub fn kinds(&self) -> Vec<KindSpec> {
        self.describers
            .iter()
            .flat_map(|d| d.kinds().iter().copied())
            .chain(self.lenders.iter().flat_map(|l| l.kinds().iter().copied()))
            .collect()
    }

    /// What a kind of a Module's rows is called, or the kind's name spaced out when none says.
    pub fn label_of(&self, module: &str, kind: &str) -> String {
        self.kinds_by_module()
            .into_iter()
            .find(|(m, k)| *m == module && k.name == kind)
            .map_or_else(|| kind.replace('_', " "), |(_, k)| k.label.to_owned())
    }

    /// Every kind with the Module its rows sit under, hidden ones too, in Module order. A lending
    /// describer's kinds are listed under each Module it lends to.
    pub fn kinds_by_module(&self) -> Vec<(&'static str, KindSpec)> {
        let mut kinds: Vec<(&'static str, KindSpec)> = Vec::new();
        for owner in &self.describers {
            kinds.extend(owner.kinds().iter().map(|k| (owner.module(), *k)));
            for lender in &self.lenders {
                if lender.lends_to().contains(&owner.module()) {
                    kinds.extend(lender.kinds().iter().map(|k| (owner.module(), *k)));
                }
            }
        }
        kinds
    }

    fn describer(&self, module: &str) -> Option<&dyn Describer> {
        self.describers
            .iter()
            .map(AsRef::as_ref)
            .find(|d| d.module() == module)
    }

    /// Puts each row's words as a person reads them (see [`Describer::shown_line`]). A row whose
    /// words cannot be read this way keeps them as they are.
    pub(super) fn reword(&self, conn: &Connection, rows: &mut [Row]) {
        for row in rows {
            let Some(owner) = self.describer(&row.item.module) else {
                continue;
            };
            if let Ok(Some(line)) = owner.shown_line(conn, row) {
                row.line = line;
            }
        }
    }

    /// Every row of `item`: its Module's own, and the rows lending describers add to it, which
    /// take the item's current title, status and link from the Module's latest row. The union
    /// is ordered by clock when the engine sorts the whole result.
    pub(super) fn describe(
        &self,
        conn: &Connection,
        item: &ItemRef,
    ) -> AppResult<Option<Vec<Row>>> {
        self.describe_as(conn, item, false)
    }

    /// `describe`, with `history` asking for the item's own History (see
    /// [`Describer::describe_history`]).
    fn describe_as(
        &self,
        conn: &Connection,
        item: &ItemRef,
        history: bool,
    ) -> AppResult<Option<Vec<Row>>> {
        let Some(owner) = self.describer(&item.module) else {
            return Ok(None);
        };
        let mut rows = if history {
            owner.describe_history(conn, item)?
        } else {
            owner.describe(conn, item)?
        };
        for lender in &self.lenders {
            let mut added = lender.describe_on(conn, item)?;
            if let Some(standing) = rows.last() {
                for row in &mut added {
                    row.title.clone_from(&standing.title);
                    row.status = standing.status;
                    if row.link.is_none() {
                        row.link.clone_from(&standing.link);
                    }
                    if row.date.is_none() {
                        row.date.clone_from(&standing.date);
                    }
                }
            }
            rows.extend(added);
        }
        number_parts(&mut rows);
        Ok(Some(rows))
    }

    /// The rows of `q`, oldest first by clock; callers reverse for a newest-first page.
    pub fn rows(&self, conn: &Connection, q: &Query) -> AppResult<Vec<Row>> {
        let mut rows = Vec::new();
        for item in self.items(conn, q)? {
            // One item asked for is its History; the page of everything keeps one row per event.
            if let Some(found) = self.describe_as(conn, &item, q.item.is_some())? {
                rows.extend(net_undos(found));
            }
        }
        if q.after_seq.is_none() {
            rows.retain(|r| (q.from..q.to).contains(&r.at));
        }
        // Back-filled changes were not seen when they happened: only the item's existence shows.
        rows.retain(|r| !r.backfilled || r.existed);
        let hidden = self.hidden_kinds();
        let words = q.words.as_deref().map(matchers).filter(|m| !m.is_empty());
        rows.retain(|r| keep(r, q, &hidden, words.as_deref()));
        rows.sort_by(|a, b| {
            (a.clock, &a.record.device, a.record.seq).cmp(&(
                b.clock,
                &b.record.device,
                b.record.seq,
            ))
        });
        Ok(rows)
    }

    /// How far the log goes for `modules` and the Modules that lend rows to them: the newest time
    /// and the highest local sequence. What `rows` reads for a query of the same `modules`.
    pub fn newest(&self, conn: &Connection, modules: &[String]) -> AppResult<changelog::Newest> {
        let lent = self.lenders.iter().map(|l| l.module());
        let all: Vec<&str> = modules.iter().map(String::as_str).chain(lent).collect();
        changelog::newest(conn, &all)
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
        // A lending describer's records are logged under its own Module, so reading only the
        // Modules named must read those too; and a Module whose records are not logged under its
        // own id (Settings) cannot be found by id, so then the whole log is read.
        let by_id = q
            .modules
            .iter()
            .all(|m| self.describer(m).is_none_or(Describer::logs_under_own_id));
        let lent: Vec<&'static str> = self.lenders.iter().map(|l| l.module()).collect();
        let modules: Vec<&str> = if q.modules.is_empty() || !by_id {
            Vec::new()
        } else {
            q.modules.iter().map(String::as_str).chain(lent).collect()
        };
        let named = (!modules.is_empty()).then_some(modules.as_slice());
        let found = match q.after_seq {
            Some(seq) => changelog::read_after_seq(conn, named, seq)?,
            None => changelog::read_when(conn, named, q.from, q.to)?,
        };
        let mut seen = HashSet::new();
        let mut items = Vec::new();
        for record in &found {
            let Some(item) = self.item_of(conn, record)? else {
                continue;
            };
            if !q.modules.is_empty() && !q.modules.contains(&item.module) {
                continue;
            }
            if q.item_id.as_deref().is_some_and(|id| id != item.id) {
                continue;
            }
            if seen.insert(item.clone()) {
                items.push(item);
            }
        }
        Ok(items)
    }

    /// The item a record is about: the owning Module's say, or, for a record that is about
    /// another Module's record (a Conflict), that record's item.
    fn item_of(&self, conn: &Connection, rec: &EntityRecord) -> AppResult<Option<ItemRef>> {
        if let Some(item) = self.describers.iter().find_map(|d| d.item_of(rec)) {
            return Ok(Some(item));
        }
        let Some((entity, id)) = self.lenders.iter().find_map(|d| d.target_of(rec)) else {
            return Ok(None);
        };
        let Some(record) = changelog::read(conn, &entity, &id)?.pop() else {
            return Ok(None);
        };
        let target = EntityRecord {
            entity,
            entity_id: id,
            record,
        };
        Ok(self.describers.iter().find_map(|d| d.item_of(&target)))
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
/// Numbers the rows one record makes, so no two rows of an item share a place in the log. The
/// first listed gets the highest number: a newest-first page then lists them in the order the
/// Module gave them.
fn number_parts(rows: &mut [Row]) {
    let mut left: BTreeMap<(String, i64), u16> = BTreeMap::new();
    for row in rows.iter() {
        *left
            .entry((row.record.device.clone(), row.record.seq))
            .or_insert(0) += 1;
    }
    for row in rows {
        if let Some(n) = left.get_mut(&(row.record.device.clone(), row.record.seq)) {
            *n -= 1;
            row.part = *n;
        }
    }
}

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
        && (!q.by_ai || row.source == Some(crate::changelog::Source::Ai))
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
    use crate::activity::text::text_of;
    use crate::activity::{KindSpec, Status};
    use crate::changelog::Source;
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
                .flat_map(|r| {
                    // A record whose snapshot has `also` makes a second row of its own.
                    let also = r.snapshot["also"].as_str().map(str::to_owned);
                    let existed = r.backfilled && r.op == "create";
                    let row = Row {
                        item: item.clone(),
                        kind: match r.op.as_str() {
                            "create" => "made",
                            "tick" => "tweaked",
                            _ => "changed",
                        },
                        at: r.existed_at.unwrap_or(r.at),
                        clock: r.clock,
                        record: r.origin,
                        part: 0,
                        undo_of: r.undo_of,
                        line: r.snapshot["line"].as_str().unwrap_or_default().to_owned(),
                        excerpt: r.snapshot["excerpt"].as_str().map(str::to_owned),
                        title: title.clone(),
                        date: None,
                        status: Status::None,
                        device: r.device,
                        source: r.source.as_deref().and_then(Source::parse),
                        origin: None,
                        existed,
                        backfilled: r.backfilled,
                        link: None,
                        conflict: None,
                    };
                    let second = also.map(|line| Row {
                        kind: "changed",
                        line,
                        ..row.clone()
                    });
                    std::iter::once(row).chain(second)
                })
                .collect())
        }
    }

    fn activity() -> Activity {
        Activity::new(vec![Box::new(Demo)])
    }

    /// Adds a `noted` row to the thing a `note` record names (`target` in its snapshot), under
    /// the module of that thing, as Sync does for a Conflict.
    struct Noter;

    const LENT: &[KindSpec] = &[KindSpec {
        name: "noted",
        label: "Noted",
        hidden: false,
    }];

    impl Lender for Noter {
        fn module(&self) -> &'static str {
            "lender"
        }
        fn kinds(&self) -> &'static [KindSpec] {
            LENT
        }
        fn lends_to(&self) -> &'static [&'static str] {
            &["demo"]
        }
        fn target_of(&self, rec: &EntityRecord) -> Option<(String, String)> {
            (rec.entity == "note")
                .then(|| text_of(&rec.record.snapshot, "target"))
                .flatten()
                .map(|id| ("thing".to_owned(), id.to_owned()))
        }
        fn describe_on(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
            let mut rows = Vec::new();
            for rec in changelog::read_when(conn, Some(&["lender"]), 0, i64::MAX)? {
                if text_of(&rec.record.snapshot, "target") != Some(item.id.as_str()) {
                    continue;
                }
                rows.push(Row {
                    item: item.clone(),
                    kind: "noted",
                    at: rec.record.at,
                    clock: rec.record.clock,
                    record: rec.record.origin,
                    part: 0,
                    undo_of: None,
                    line: "a note".into(),
                    excerpt: None,
                    title: String::new(),
                    date: None,
                    status: Status::None,
                    device: rec.record.device,
                    source: None,
                    origin: None,
                    existed: false,
                    backfilled: false,
                    link: None,
                    conflict: Some(rec.entity_id),
                });
            }
            Ok(rows)
        }
    }

    fn lending() -> Activity {
        Activity::new(vec![Box::new(Demo)]).with_lenders(vec![Box::new(Noter)])
    }

    /// Records a `note` about thing `target`, logged under the lender's own module.
    fn note(conn: &Connection, id: &str, target: &str, at: i64) {
        changelog::record(
            conn,
            &Change {
                module: "lender".into(),
                entity: "note".into(),
                entity_id: id.into(),
                op: ChangeOp::Create,
                session_id: None,
                snapshot: json!({"target": target}),
            },
        )
        .unwrap();
        date_latest(conn, at);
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

    #[test]
    fn the_rows_one_record_makes_each_have_a_place_of_their_own() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "first", 1_000);
        conn.execute(
            "UPDATE change_log SET snapshot = json_set(snapshot, '$.also', 'second')",
            [],
        )
        .unwrap();
        let rows = activity().rows(&conn, &query(0, 10_000)).unwrap();
        assert_eq!(lines(&rows), ["first", "second"]);
        let places: HashSet<_> = rows
            .iter()
            .map(|r| crate::activity::page::Cursor::of(r).encode())
            .collect();
        assert_eq!(places.len(), 2, "two rows of one record share a place");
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
        let rows = activity().rows(&conn, &query(0, 1000)).unwrap();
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
        let later = activity().rows(&conn, &query(250, 400)).unwrap();
        assert!(later.is_empty(), "{later:?}");
        let earlier = activity().rows(&conn, &query(0, 250)).unwrap();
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
        let then = activity().rows(&conn, &query(0, 100)).unwrap();
        assert_eq!(lines(&then), ["Already existed"]);
        assert!(then[0].existed && then[0].backfilled);
        assert_eq!(then[0].at, 50);
        let now = activity().rows(&conn, &query(4_000, 6_000)).unwrap();
        assert!(now.is_empty(), "{now:?}");
    }

    #[test]
    fn a_hidden_kind_shows_only_when_named() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "made", 100);
        put(&conn, "a", ChangeOp::Tick, "tweak", 200);
        let plain = activity().rows(&conn, &query(0, 1000)).unwrap();
        assert_eq!(lines(&plain), ["made"]);
        let mut named = query(0, 1000);
        named.kinds = Some(vec!["tweaked".into()]);
        let only = activity().rows(&conn, &named).unwrap();
        assert_eq!(lines(&only), ["tweak"]);
    }

    #[test]
    fn a_kind_can_be_named_with_its_module_so_modules_sharing_a_name_stay_apart() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "made", 100);
        put(&conn, "a", ChangeOp::Tick, "tweak", 200);
        let named = |kind: &str| {
            let mut q = query(0, 1000);
            q.kinds = Some(vec![kind.into()]);
            lines(&activity().rows(&conn, &q).unwrap())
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
        let mut by_title = query(0, 1000);
        by_title.words = Some("thing".into());
        assert_eq!(activity().rows(&conn, &by_title).unwrap().len(), 2);
        let mut q = query(0, 1000);
        q.words = Some("bread".into());
        assert_eq!(
            lines(&activity().rows(&conn, &q).unwrap()),
            ["Bought bread"]
        );
        q.words = Some("written".into());
        assert_eq!(lines(&activity().rows(&conn, &q).unwrap()), ["Written"]);
        q.words = Some("bread written".into());
        assert!(activity().rows(&conn, &q).unwrap().is_empty());
    }

    #[test]
    fn filters_narrow_by_module_and_device() {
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
        let run = |q: &Query| lines_owned(&activity().rows(&conn, q).unwrap());

        let mut q = query(0, 1000);
        q.modules = vec!["other".into()];
        assert!(run(&q).is_empty());

        q = query(0, 1000);
        q.devices = vec![me(&conn)];
        assert_eq!(run(&q).len(), 3);
        q.devices = vec!["elsewhere".into()];
        assert!(run(&q).is_empty());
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
        let rows = activity().rows(&conn, &q).unwrap();
        assert_eq!(lines(&rows), ["a made", "a changed"]);
    }

    #[test]
    fn counts_are_per_module_and_kind() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "x", 100);
        put(&conn, "b", ChangeOp::Create, "x", 200);
        put(&conn, "a", ChangeOp::Update, "x", 300);
        let rows = activity().rows(&conn, &query(0, 1000)).unwrap();
        let counts = Activity::counts(&rows);
        assert_eq!(counts[&("demo".to_owned(), "made")], 2);
        assert_eq!(counts[&("demo".to_owned(), "changed")], 1);
    }

    #[test]
    fn rows_another_describer_adds_to_an_item_are_unioned_with_its_own_in_clock_order() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "made", 100);
        note(&conn, "n1", "a", 200);
        put(&conn, "a", ChangeOp::Update, "changed", 300);
        let rows = lending().rows(&conn, &query(0, 1000)).unwrap();
        assert_eq!(lines(&rows), ["made", "a note", "changed"]);
        // The lent row sits under the owning module, with the item's current title.
        assert!(rows.iter().all(|r| r.item.module == "demo"));
        assert_eq!(rows[1].title, "Thing a");
        assert_eq!(rows[1].conflict.as_deref(), Some("n1"));
    }

    #[test]
    fn an_item_touched_only_by_a_lent_record_is_found_and_the_module_filter_reaches_it() {
        let conn = migrated();
        put(&conn, "a", ChangeOp::Create, "made", 100);
        note(&conn, "n1", "a", 5_000);
        let mut q = query(4_000, 6_000);
        let rows = lending().rows(&conn, &q).unwrap();
        assert_eq!(lines(&rows), ["a note"]);
        q.modules = vec!["demo".into()];
        assert_eq!(lines(&lending().rows(&conn, &q).unwrap()), ["a note"]);
        q.modules = vec!["other".into()];
        assert!(lending().rows(&conn, &q).unwrap().is_empty());
        // An item's History holds the lent rows too.
        let mut history = query(0, 10_000);
        history.item = Some(ItemRef {
            module: "demo".into(),
            entity: "thing".into(),
            id: "a".into(),
        });
        assert_eq!(
            lines(&lending().rows(&conn, &history).unwrap()),
            ["made", "a note"]
        );
    }

    #[test]
    fn a_lender_is_not_a_module_of_the_page_and_its_kinds_sit_under_the_modules_it_lends_to() {
        let engine = lending();
        assert_eq!(engine.modules(), ["demo"]);
        let kinds: Vec<(&str, &str)> = engine
            .kinds_by_module()
            .into_iter()
            .map(|(m, k)| (m, k.name))
            .collect();
        assert_eq!(
            kinds,
            [
                ("demo", "made"),
                ("demo", "changed"),
                ("demo", "tweaked"),
                ("demo", "noted")
            ]
        );
    }

    fn lines_owned(rows: &[Row]) -> Vec<String> {
        rows.iter().map(|r| r.line.clone()).collect()
    }
}
