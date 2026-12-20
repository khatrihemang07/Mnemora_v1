//! Todo's section of a Digest (ADR 0002, 0021): the Tasks as they are now, weighed. The Task rows
//! say what a Task is (open, done, due); the change log only explains how it got there: how often
//! its Due date was pushed later, how long it waited. See `triage` for the rule that keeps a bulk
//! move out of the pushes.

use std::collections::{BTreeSet, HashMap, HashSet};

use mnemora_core::activity::text::{day_text, preview};
use mnemora_core::activity::tool::weekday_of;
use mnemora_core::activity::{Activity, advance};
use mnemora_core::attach;
use mnemora_core::changelog::{self, Record, RecordRef};
use mnemora_core::digest::{DigestCx, Digester, Period, Section};
use mnemora_core::error::AppResult;
use mnemora_core::local_time;
use mnemora_core::tool::Item;
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::MODULE_ID;
use crate::recurrence::{RepeatRule, Rule};
use crate::service::ENTITY as TASK;
use crate::when::epoch_day;

/// A Task created and closed within this long is "quick": low significance.
pub(crate) const QUICK_MS: i64 = 5 * 60_000;
/// Due-date changes of several Tasks this close together, one after the other, are one sitting.
pub(crate) const SITTING_MS: i64 = 15 * 60_000;
/// How many Tasks make a bulk change: this many or more are triage, not pushes.
pub(crate) const TRIAGE_MIN_TASKS: usize = 3;
/// A Task pushed later this many times (ever) is Slipping.
pub(crate) const SLIPPING_PUSHES: usize = 2;
/// A Task Overdue this many days at the period's end is Slipping.
pub(crate) const SLIPPING_OVERDUE_DAYS: i64 = 3;
/// Titles a triage line names before "…".
const TRIAGE_NAMED: usize = 5;
/// Characters of a title as the Digest shows it.
const TITLE_CHARS: usize = 100;
/// Characters of a title in the long lists.
const SHORT_TITLE_CHARS: usize = 60;
/// Characters of a Comment's text.
const COMMENT_CHARS: usize = 400;

/// How many rows each list of the section may hold, before it is shrunk to fit the room.
#[derive(Debug, Clone, Copy)]
struct Caps {
    finished: usize,
    slipping: usize,
    due_next: usize,
    created: usize,
    open: usize,
    comments: usize,
    triage: usize,
}

impl Caps {
    const FULL: Self = Self {
        finished: 40,
        slipping: 15,
        due_next: 25,
        created: 25,
        open: 40,
        comments: 30,
        triage: 10,
    };

    fn halved(self) -> Self {
        let half = |n: usize| n / 2;
        Self {
            finished: half(self.finished),
            slipping: half(self.slipping),
            due_next: half(self.due_next),
            created: half(self.created),
            open: half(self.open),
            comments: half(self.comments),
            triage: half(self.triage),
        }
    }

    const fn is_empty(self) -> bool {
        self.finished
            + self.slipping
            + self.due_next
            + self.created
            + self.open
            + self.comments
            + self.triage
            == 0
    }
}

/// Todo's Digester.
pub(crate) struct TodoDigest;

/// A Sub-task's row names its parent (ADR 0029).
fn named_parent(mut row: Value, t: &TaskRow) -> Value {
    if let Some(parent) = &t.parent {
        row["parent"] = json!(preview(parent, TITLE_CHARS));
    }
    row
}

/// A Task, as the Digest weighs it.
struct TaskRow {
    id: String,
    title: String,
    list: String,
    /// The title of the Task this is a Sub-task of.
    parent: Option<String>,
    due: Option<String>,
    state: String,
    created_at: i64,
    closed_at: Option<i64>,
    /// The Task's Repeat, when it has one that checks.
    repeat: Option<Rule>,
}

impl TaskRow {
    /// The days from the current occurrence to the next one: the length of one missed cycle.
    fn interval_days(&self) -> Option<i64> {
        let due = self.due.as_deref()?;
        let next = self.repeat?.step(due)?;
        Some(day_number(&next)? - day_number(due)?)
    }

    fn item(&self) -> Item {
        Item {
            id: self.id.clone(),
            module: MODULE_ID,
            title: preview(&self.title, TITLE_CHARS),
            date: self.due.clone(),
        }
    }

    fn is_open(&self) -> bool {
        self.state == "open"
    }
}

struct CommentRow {
    task_id: String,
    at: i64,
    text: String,
    /// `Attached: name (type), ...` when it has files.
    attached: Option<String>,
}

/// One change of a Task's Due date, from its change log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DueEvent {
    pub(crate) task: String,
    /// UTC milliseconds.
    pub(crate) at: i64,
    pub(crate) from: Option<String>,
    pub(crate) to: Option<String>,
}

/// What a bulk change did to every Task in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Step {
    /// The Due dates were cleared.
    Cleared,
    /// Every Task moved the same number of days.
    By(i64),
    /// Every Task moved to the same day.
    To(String),
}

/// A bulk change: several Tasks' Due dates changed the same way in one sitting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Bulk {
    pub(crate) step: Step,
    /// Indexes into the events given, in time order.
    pub(crate) events: Vec<usize>,
    /// The first change, UTC milliseconds.
    pub(crate) at: i64,
    /// The distinct Tasks, in the order they changed.
    pub(crate) tasks: Vec<String>,
}

/// The day number of a `YYYY-MM-DD` date.
fn day_number(date: &str) -> Option<i64> {
    epoch_day(date)
}

/// The days a change moved a Due date, when it moved from one day to another.
fn moved_by(event: &DueEvent) -> Option<i64> {
    let (from, to) = (event.from.as_deref()?, event.to.as_deref()?);
    Some(day_number(to)? - day_number(from)?)
}

fn is_clear(event: &DueEvent) -> bool {
    event.from.is_some() && event.to.is_none()
}

/// The bulk changes among `events` (every Task's Due-date changes, in any order).
///
/// Rule: events (a clear, or a move from one day to another) are put in time order and chained
/// into sittings: an event belongs to the sitting of the one before it when they are at most
/// [`SITTING_MS`] apart (so a sitting may run past midnight: rolling Tasks over at 23:58 to 00:05
/// is one). Inside a sitting, the clears are one group; the moves are grouped by the number of
/// days moved (the same step), and by the day moved to. A group of [`TRIAGE_MIN_TASKS`] or more
/// distinct Tasks is a bulk change; a move that is in a qualifying group of days moved and in
/// one of days moved to belongs to the first. Everything else is an ordinary single change.
pub(crate) fn bulk_changes(events: &[DueEvent]) -> Vec<Bulk> {
    let mut order: Vec<usize> = (0..events.len())
        .filter(|&i| is_clear(&events[i]) || moved_by(&events[i]).is_some_and(|d| d != 0))
        .collect();
    order.sort_by(|&a, &b| (events[a].at, &events[a].task).cmp(&(events[b].at, &events[b].task)));
    let mut out = Vec::new();
    let mut start = 0;
    while start < order.len() {
        let mut end = start + 1;
        while end < order.len() && events[order[end]].at - events[order[end - 1]].at <= SITTING_MS {
            end += 1;
        }
        out.extend(sitting_bulks(events, &order[start..end]));
        start = end;
    }
    out.sort_by_key(|b| b.at);
    out
}

fn sitting_bulks(events: &[DueEvent], sitting: &[usize]) -> Vec<Bulk> {
    let tasks_of = |ids: &[usize]| -> Vec<String> {
        let mut seen = HashSet::new();
        ids.iter()
            .map(|&i| &events[i].task)
            .filter(|t| seen.insert(*t))
            .cloned()
            .collect()
    };
    let mut groups: Vec<(Step, Vec<usize>)> = Vec::new();
    let mut add = |step: Step, i: usize| match groups.iter_mut().find(|(s, _)| *s == step) {
        Some((_, ids)) => ids.push(i),
        None => groups.push((step, vec![i])),
    };
    for &i in sitting {
        let event = &events[i];
        if is_clear(event) {
            add(Step::Cleared, i);
        } else if let (Some(days), Some(to)) = (moved_by(event), event.to.clone()) {
            add(Step::By(days), i);
            add(Step::To(to), i);
        }
    }
    let qualifies = |ids: &[usize]| tasks_of(ids).len() >= TRIAGE_MIN_TASKS;
    let mut taken: HashSet<usize> = HashSet::new();
    let mut out = Vec::new();
    // Same step first, then same destination; the clears have only one group.
    let rank = |s: &Step| match s {
        Step::Cleared | Step::By(_) => 0,
        Step::To(_) => 1,
    };
    groups.sort_by_key(|(s, _)| rank(s));
    for (step, ids) in groups {
        let free: Vec<usize> = ids.into_iter().filter(|i| !taken.contains(i)).collect();
        if !qualifies(&free) {
            continue;
        }
        taken.extend(free.iter().copied());
        out.push(Bulk {
            step,
            at: events[free[0]].at,
            tasks: tasks_of(&free),
            events: free,
        });
    }
    out
}

/// The line a bulk change reads as: "cleared due dates of 5 Tasks: a, b, c…".
fn bulk_line(bulk: &Bulk, title: &dyn Fn(&str) -> String) -> String {
    let n = bulk.tasks.len();
    let named: Vec<String> = bulk
        .tasks
        .iter()
        .take(TRIAGE_NAMED)
        .map(|t| title(t))
        .collect();
    let more = if n > TRIAGE_NAMED { "…" } else { "" };
    let what = match &bulk.step {
        Step::Cleared => format!("cleared due dates of {n} Tasks"),
        Step::By(1) => format!("rolled {n} Tasks to next day"),
        Step::By(d) if *d > 1 => format!("moved {n} Tasks later by {d} days"),
        Step::By(d) => format!("moved {n} Tasks earlier by {} days", d.abs()),
        Step::To(day) => format!("moved {n} Tasks to {}", day_text(day)),
    };
    format!("{what}: {}{more}", named.join(", "))
}

/// Every Due-date change of the Tasks in `live`, from their change-log records. A record that was
/// undone, and the Undo that undid it, count for nothing. A repeating Task's tick moves its date on
/// by itself and is not a change someone made.
fn due_events(records: &[changelog::EntityRecord], live: &HashSet<&str>) -> Vec<DueEvent> {
    let mut by_task: Vec<(&str, Vec<&Record>)> = Vec::new();
    let mut index: HashMap<&str, usize> = HashMap::new();
    for rec in records.iter().filter(|r| r.entity == TASK) {
        let id = rec.entity_id.as_str();
        if !live.contains(id) {
            continue;
        }
        let at = *index.entry(id).or_insert_with(|| {
            by_task.push((id, Vec::new()));
            by_task.len() - 1
        });
        by_task[at].1.push(&rec.record);
    }
    let undone: HashSet<&RecordRef> = records
        .iter()
        .filter(|r| r.entity == TASK)
        .filter_map(|r| r.record.undo_of.as_ref())
        .collect();
    let mut out = Vec::new();
    for (id, log) in by_task {
        let mut state = Value::Null;
        for record in log {
            if record.undo_of.is_some() || undone.contains(&record.origin) {
                continue;
            }
            let before = state
                .get("due_date")
                .and_then(Value::as_str)
                .map(str::to_owned);
            state = advance(&state, record);
            let after = state
                .get("due_date")
                .and_then(Value::as_str)
                .map(str::to_owned);
            if before != after && record.op != "create" && record.op != "tick" {
                out.push(DueEvent {
                    task: id.to_owned(),
                    at: record.at,
                    from: before,
                    to: after,
                });
            }
        }
    }
    out
}

/// How many times each repeating Task was skipped in a row at the end of its log: a completed
/// occurrence ends the run. Undone changes count for nothing.
fn skip_streaks(
    records: &[changelog::EntityRecord],
    live: &HashSet<&str>,
) -> HashMap<String, usize> {
    let undone: HashSet<&RecordRef> = records
        .iter()
        .filter(|r| r.entity == TASK)
        .filter_map(|r| r.record.undo_of.as_ref())
        .collect();
    let mut out: HashMap<String, usize> = HashMap::new();
    for rec in records.iter().filter(|r| r.entity == TASK) {
        let record = &rec.record;
        if record.op != "tick"
            || record.undo_of.is_some()
            || undone.contains(&record.origin)
            || !live.contains(rec.entity_id.as_str())
        {
            continue;
        }
        let marked = |v: &Value| v.get("skipped").and_then(Value::as_bool) == Some(true);
        let skipped = marked(&record.snapshot)
            || record
                .fields
                .as_ref()
                .and_then(|f| f.get("skipped"))
                .and_then(Value::as_bool)
                == Some(true);
        if skipped {
            *out.entry(rec.entity_id.clone()).or_default() += 1;
        } else {
            out.remove(&rec.entity_id);
        }
    }
    out
}

fn load_tasks(conn: &Connection) -> AppResult<Vec<TaskRow>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.title, COALESCE(l.name, 'Inbox'), t.due_date, t.state, t.created_at,
                CASE WHEN t.state = 'open' THEN NULL ELSE COALESCE(t.closed_at, t.updated_at) END,
                t.repeat_freq, t.repeat_every, t.repeat_days, t.repeat_mode,
                (SELECT p.title FROM todo_tasks p
                  WHERE p.id = t.parent_id AND p.deleted_at IS NULL)
         FROM todo_tasks t LEFT JOIN todo_lists l ON l.id = t.list_id
         WHERE t.deleted_at IS NULL",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok(TaskRow {
                id: r.get(0)?,
                title: r.get(1)?,
                list: r.get(2)?,
                parent: r.get(11)?,
                due: r.get(3)?,
                state: r.get(4)?,
                created_at: r.get(5)?,
                closed_at: r.get(6)?,
                repeat: match (r.get::<_, Option<String>>(7)?, r.get(8)?, r.get(10)?) {
                    (Some(freq), Some(every), Some(mode)) => RepeatRule {
                        freq,
                        every,
                        days: r.get(9)?,
                        mode,
                    }
                    .check()
                    .ok(),
                    _ => None,
                },
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

fn load_comments(conn: &Connection, period: &Period) -> AppResult<Vec<CommentRow>> {
    let mut stmt = conn.prepare(
        "SELECT c.task_id, c.created_at, c.body, c.id FROM todo_comments c
         JOIN todo_tasks t ON t.id = c.task_id
         WHERE c.deleted_at IS NULL AND t.deleted_at IS NULL
           AND c.created_at >= ?1 AND c.created_at < ?2
         ORDER BY c.created_at, c.id",
    )?;
    let found = stmt
        .query_map([period.start_ms, period.end_ms], |r| {
            Ok((
                CommentRow {
                    task_id: r.get(0)?,
                    at: r.get(1)?,
                    text: r.get(2)?,
                    attached: None,
                },
                r.get::<_, String>(3)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    // Names and types of the files on each Comment, never what is in them.
    let mut rows = Vec::with_capacity(found.len());
    for (mut row, id) in found {
        row.attached = attach::attached_line(conn, attach::COMMENT, &id)?;
        rows.push(row);
    }
    Ok(rows)
}

fn days_overdue(due: &str, to: &str) -> Option<i64> {
    Some(day_number(to)? - day_number(due)?)
}

/// Everything the section is built from.
struct Facts<'a> {
    period: &'a Period,
    tasks: Vec<TaskRow>,
    comments: Vec<CommentRow>,
    pushes: HashMap<String, usize>,
    /// Skips in a row (no occurrence done since) of each repeating Task.
    skips: HashMap<String, usize>,
    triage: Vec<(Bulk, String)>,
}

impl Digester for TodoDigest {
    fn module(&self) -> &'static str {
        MODULE_ID
    }

    fn is_quiet(&self, body: &Value) -> bool {
        let count = |key: &str| body["counts"][key].as_u64().unwrap_or(0);
        count("finished") + count("created_still_open") + count("comments") == 0
            && body["triage"].as_array().is_none_or(Vec::is_empty)
    }

    fn earliest_day(&self, conn: &Connection, zone: &str) -> AppResult<Option<String>> {
        let first: Option<i64> = conn.query_row(
            "SELECT MIN(created_at) FROM todo_tasks WHERE deleted_at IS NULL",
            [],
            |r| r.get(0),
        )?;
        Ok(first.and_then(|ms| local_time::day(ms, zone)))
    }

    fn active_days(
        &self,
        conn: &Connection,
        _activity: &Activity,
        from: &str,
        to: &str,
        zone: &str,
    ) -> AppResult<BTreeSet<String>> {
        let mut days = BTreeSet::new();
        let (Some(start), Some(end)) = (
            local_time::day_start(from, zone),
            local_time::day_end(to, zone),
        ) else {
            return Ok(days);
        };
        let mut add = |ms: i64| {
            if (start..end).contains(&ms)
                && let Some(day) = local_time::day(ms, zone)
            {
                days.insert(day);
            }
        };
        // Finished and created-still-open, as the section counts them.
        let tasks = load_tasks(conn)?;
        for task in &tasks {
            if task.is_open() {
                add(task.created_at);
            } else if let Some(closed) = task.closed_at {
                add(closed);
            }
        }
        // Comments on live Tasks.
        let mut stmt = conn.prepare(
            "SELECT c.created_at FROM todo_comments c JOIN todo_tasks t ON t.id = c.task_id
             WHERE c.deleted_at IS NULL AND t.deleted_at IS NULL
               AND c.created_at >= ?1 AND c.created_at < ?2",
        )?;
        for at in stmt.query_map([start, end], |r| r.get::<_, i64>(0))? {
            add(at?);
        }
        // Triage: a bulk change counts on the day it began.
        let live: HashSet<&str> = tasks.iter().map(|t| t.id.as_str()).collect();
        let records = changelog::read_when(conn, Some(&[MODULE_ID]), 0, i64::MAX)?;
        for bulk in bulk_changes(&due_events(&records, &live)) {
            add(bulk.at);
        }
        Ok(days)
    }

    fn section(&self, conn: &Connection, cx: &DigestCx<'_>) -> AppResult<Section> {
        let tasks = load_tasks(conn)?;
        let live: HashSet<&str> = tasks.iter().map(|t| t.id.as_str()).collect();
        let records = changelog::read_when(conn, Some(&[MODULE_ID]), 0, i64::MAX)?;
        let events = due_events(&records, &live);
        let bulks = bulk_changes(&events);
        let in_bulk: HashSet<usize> = bulks
            .iter()
            .flat_map(|b| b.events.iter().copied())
            .collect();
        let mut pushes: HashMap<String, usize> = HashMap::new();
        for (i, event) in events.iter().enumerate() {
            if !in_bulk.contains(&i) && moved_by(event).is_some_and(|d| d > 0) {
                *pushes.entry(event.task.clone()).or_default() += 1;
            }
        }
        let title_of: HashMap<&str, &str> = tasks
            .iter()
            .map(|t| (t.id.as_str(), t.title.as_str()))
            .collect();
        let triage = bulks
            .into_iter()
            .filter(|b| cx.period.contains(b.at))
            .map(|bulk| {
                let text = bulk_line(&bulk, &|id| {
                    preview(
                        title_of.get(id).copied().unwrap_or_default(),
                        SHORT_TITLE_CHARS,
                    )
                });
                (bulk, text)
            })
            .collect();
        let skips = skip_streaks(&records, &live);
        let facts = Facts {
            period: cx.period,
            comments: load_comments(conn, cx.period)?,
            tasks,
            pushes,
            skips,
            triage,
        };
        let mut caps = Caps::FULL;
        loop {
            let section = facts.section(caps);
            if section.body.to_string().len() <= cx.room || caps.is_empty() {
                return Ok(section);
            }
            caps = caps.halved();
        }
    }
}

impl Facts<'_> {
    fn local_day(&self, ms: i64) -> String {
        local_time::day(ms, &self.period.zone).unwrap_or_default()
    }

    fn pushes_of(&self, id: &str) -> usize {
        self.pushes.get(id).copied().unwrap_or(0)
    }

    #[allow(clippy::too_many_lines)] // one block per list of the section: reads best in order
    fn section(&self, caps: Caps) -> Section {
        let period = self.period;
        let mut items: Vec<Item> = Vec::new();
        let mut notes: Vec<String> = Vec::new();
        let mut note_cut = |what: &str, listed: usize, total: usize| {
            if total > listed {
                notes.push(format!("{what}: {listed} of {total} listed."));
            }
        };

        // Finished in the period: the ones that waited or were pushed first, the quick ones last.
        let mut finished: Vec<&TaskRow> = self
            .tasks
            .iter()
            .filter(|t| !t.is_open() && t.closed_at.is_some_and(|ms| period.contains(ms)))
            .collect();
        let finished_total = finished.len();
        let quick = |t: &TaskRow| t.closed_at.is_some_and(|c| c - t.created_at <= QUICK_MS);
        let waited = |t: &TaskRow| self.days_waited(t);
        finished.sort_by(|a, b| {
            (
                quick(a),
                std::cmp::Reverse(waited(a)),
                std::cmp::Reverse(self.pushes_of(&a.id)),
                a.closed_at,
            )
                .cmp(&(
                    quick(b),
                    std::cmp::Reverse(waited(b)),
                    std::cmp::Reverse(self.pushes_of(&b.id)),
                    b.closed_at,
                ))
        });
        finished.truncate(caps.finished);
        note_cut("Finished Tasks", finished.len(), finished_total);
        let finished_json: Vec<Value> = finished
            .iter()
            .map(|t| {
                items.push(t.item());
                self.finished_json(t, quick(t))
            })
            .collect();

        // Slipping: open, pushed later twice or more, or Overdue 3+ days at the period's end. A
        // repeating Task instead needs a whole repeat interval missed, or two Skips in a row.
        let mut slipping: Vec<(&TaskRow, usize, i64)> = self
            .tasks
            .iter()
            .filter(|t| t.is_open() && t.created_at < period.end_ms)
            .filter_map(|t| {
                let overdue = t
                    .due
                    .as_deref()
                    .and_then(|d| days_overdue(d, &period.to))
                    .unwrap_or(0);
                if t.repeat.is_some() {
                    // A repeating Task slips by missing a whole cycle, or by being skipped twice.
                    let skipped = self.skips.get(&t.id).copied().unwrap_or(0);
                    let missed = t.interval_days().is_some_and(|i| overdue >= i.max(1));
                    return (missed || skipped >= SLIPPING_PUSHES).then_some((t, skipped, overdue));
                }
                let pushed = self.pushes_of(&t.id);
                (pushed >= SLIPPING_PUSHES || overdue >= SLIPPING_OVERDUE_DAYS)
                    .then_some((t, pushed, overdue))
            })
            .collect();
        slipping.sort_by_key(|(_, pushed, overdue)| {
            (std::cmp::Reverse(*pushed), std::cmp::Reverse(*overdue))
        });
        let slipping_total = slipping.len();
        slipping.truncate(caps.slipping);
        note_cut("Slipping Tasks", slipping.len(), slipping_total);
        let slipping_ids: HashSet<&str> = slipping.iter().map(|(t, _, _)| t.id.as_str()).collect();
        let slipping_json: Vec<Value> = slipping
            .iter()
            .map(|(t, pushed, overdue)| {
                items.push(t.item());
                let mut row = Self::task_json(t);
                if t.repeat.is_some() {
                    if *pushed > 0 {
                        row["skipped_in_a_row"] = json!(pushed);
                    }
                    if *overdue > 0 {
                        row["overdue_days"] = json!(overdue);
                    }
                    return row;
                }
                if *pushed > 0 {
                    row["pushed_later"] = json!(pushed);
                }
                if *overdue >= SLIPPING_OVERDUE_DAYS {
                    row["overdue_days"] = json!(overdue);
                }
                row
            })
            .collect();

        // Due next: due the day after the period, and anything still open that was due by its end.
        let mut due_next: Vec<&TaskRow> = self
            .tasks
            .iter()
            .filter(|t| t.is_open() && t.created_at < period.end_ms)
            .filter(|t| {
                t.due
                    .as_deref()
                    .is_some_and(|d| d == period.next_day || d <= period.to.as_str())
            })
            .collect();
        due_next.sort_by(|a, b| (&a.due, &a.title).cmp(&(&b.due, &b.title)));
        let due_total = due_next.len();
        due_next.truncate(caps.due_next);
        note_cut("Due next", due_next.len(), due_total);
        let due_json: Vec<Value> = due_next
            .iter()
            .map(|t| {
                items.push(t.item());
                let mut row = json!({ "id": t.id, "title": preview(&t.title, SHORT_TITLE_CHARS), "due": t.due });
                if let Some(late) = t.due.as_deref().and_then(|d| days_overdue(d, &period.to)).filter(|d| *d > 0) {
                    row["overdue_days"] = json!(late);
                }
                named_parent(row, t)
            })
            .collect();

        // Created in the period and still open.
        let mut created: Vec<&TaskRow> = self
            .tasks
            .iter()
            .filter(|t| t.is_open() && period.contains(t.created_at))
            .collect();
        created.sort_by_key(|t| t.created_at);
        let created_total = created.len();
        created.truncate(caps.created);
        note_cut("Created and still open", created.len(), created_total);
        let created_json: Vec<Value> = created
            .iter()
            .map(|t| {
                items.push(t.item());
                named_parent(
                    json!({ "id": t.id, "title": preview(&t.title, SHORT_TITLE_CHARS) }),
                    t,
                )
            })
            .collect();

        // The rest of the open Tasks, titles only, so an Entry's plan can be matched to a Task.
        let listed: HashSet<&str> = slipping_ids
            .iter()
            .copied()
            .chain(due_next.iter().map(|t| t.id.as_str()))
            .chain(created.iter().map(|t| t.id.as_str()))
            .collect();
        let mut other: Vec<&TaskRow> = self
            .tasks
            .iter()
            .filter(|t| {
                t.is_open() && t.created_at < period.end_ms && !listed.contains(t.id.as_str())
            })
            .collect();
        other.sort_by(|a, b| {
            (a.due.is_none(), &a.due, std::cmp::Reverse(a.created_at)).cmp(&(
                b.due.is_none(),
                &b.due,
                std::cmp::Reverse(b.created_at),
            ))
        });
        let other_total = other.len();
        other.truncate(caps.open);
        note_cut("Other open Tasks", other.len(), other_total);
        let other_json: Vec<Value> = other
            .iter()
            .map(|t| {
                items.push(t.item());
                named_parent(
                    json!({ "id": t.id, "title": preview(&t.title, SHORT_TITLE_CHARS) }),
                    t,
                )
            })
            .collect();

        // Triage: one line each.
        let triage_total = self.triage.len();
        let triage_json: Vec<Value> = self
            .triage
            .iter()
            .take(caps.triage)
            .map(|(bulk, line)| {
                let shown: Vec<&String> = bulk.tasks.iter().take(TRIAGE_NAMED).collect();
                for id in &shown {
                    if let Some(t) = self.tasks.iter().find(|t| &t.id == *id) {
                        items.push(t.item());
                    }
                }
                json!({
                    "date": self.local_day(bulk.at),
                    "at": local_time::clock(bulk.at, &period.zone),
                    "line": line,
                    "task_ids": shown,
                })
            })
            .collect();
        note_cut("Triage", triage_json.len(), triage_total);

        // Comments made in the period, with their text.
        let titles: HashMap<&str, &TaskRow> =
            self.tasks.iter().map(|t| (t.id.as_str(), t)).collect();
        let comment_total = self.comments.len();
        let comments_json: Vec<Value> = self
            .comments
            .iter()
            .take(caps.comments)
            .filter_map(|c| {
                let task = titles.get(c.task_id.as_str())?;
                items.push(task.item());
                let mut row = json!({
                    "task_id": task.id,
                    "task": preview(&task.title, SHORT_TITLE_CHARS),
                    "at": local_time::minute(c.at, &period.zone),
                    "text": c.text.chars().take(COMMENT_CHARS).collect::<String>(),
                });
                if let Some(line) = &c.attached {
                    row["attached"] = json!(line);
                }
                Some(row)
            })
            .collect();
        note_cut("Comments", comments_json.len(), comment_total);

        let open_total = self
            .tasks
            .iter()
            .filter(|t| t.is_open() && t.created_at < period.end_ms)
            .count();
        Section {
            body: json!({
                "counts": {
                    "finished": finished_total,
                    "slipping": slipping_total,
                    "created_still_open": created_total,
                    "open": open_total,
                    "comments": comment_total,
                },
                "finished": finished_json,
                "slipping": slipping_json,
                "triage": triage_json,
                "due_next": due_json,
                "created_still_open": created_json,
                "other_open": other_json,
                "comments": comments_json,
            }),
            items,
            notes,
        }
    }

    /// Whole local days between a Task's creation and its closing.
    fn days_waited(&self, t: &TaskRow) -> i64 {
        let created = day_number(&self.local_day(t.created_at));
        let closed = t.closed_at.and_then(|ms| day_number(&self.local_day(ms)));
        match (created, closed) {
            (Some(a), Some(b)) => (b - a).max(0),
            _ => 0,
        }
    }

    fn task_json(t: &TaskRow) -> Value {
        let mut row = json!({
            "id": t.id,
            "title": preview(&t.title, TITLE_CHARS),
            "list": t.list,
            "due": t.due,
        });
        if let Some(parent) = &t.parent {
            row["parent"] = json!(preview(parent, TITLE_CHARS));
        }
        row
    }

    fn finished_json(&self, t: &TaskRow, quick: bool) -> Value {
        let closed = t.closed_at.map(|ms| self.local_day(ms)).unwrap_or_default();
        let mut row = json!({
            "id": t.id,
            "title": preview(&t.title, TITLE_CHARS),
            "list": t.list,
            "status": if t.state == "wont" { "wont" } else { "done" },
            "closed": closed,
            "closed_weekday": weekday_of(&closed),
            "created": self.local_day(t.created_at),
            "days_waited": self.days_waited(t),
        });
        if let Some(parent) = &t.parent {
            row["parent"] = json!(preview(parent, TITLE_CHARS));
        }
        let pushed = self.pushes_of(&t.id);
        if pushed > 0 {
            row["pushed_later"] = json!(pushed);
        }
        let commented = self.comments.iter().filter(|c| c.task_id == t.id).count();
        if commented > 0 {
            row["comments_in_period"] = json!(commented);
        }
        if quick {
            row["low_significance"] = json!(true);
        }
        row
    }
}

#[cfg(test)]
#[allow(clippy::cast_possible_wrap)] // small test indexes
mod tests {
    use mnemora_core::activity::Activity;
    use mnemora_core::db::{self, migrate};
    use mnemora_core::module::CoreModule;

    use super::*;
    use crate::TodoModule;
    use crate::when::{LocalNow, NewWhen};
    use crate::{
        add_comment, complete_task, create_list, create_task, move_task, set_when, skip_task,
    };

    const MIN: i64 = 60_000;
    const HOUR: i64 = 60 * MIN;

    fn event(task: &str, at: i64, from: Option<&str>, to: Option<&str>) -> DueEvent {
        DueEvent {
            task: task.into(),
            at,
            from: from.map(Into::into),
            to: to.map(Into::into),
        }
    }

    fn shape(bulks: &[Bulk]) -> Vec<(Step, Vec<&str>)> {
        bulks
            .iter()
            .map(|b| (b.step.clone(), b.tasks.iter().map(String::as_str).collect()))
            .collect()
    }

    // The triage rule, on its own.

    #[test]
    fn three_tasks_cleared_in_one_sitting_are_one_bulk_change_and_two_are_not() {
        let clears: Vec<_> = ["a", "b", "c"]
            .iter()
            .enumerate()
            .map(|(i, t)| event(t, i as i64 * 4 * MIN, Some("2026-10-20"), None))
            .collect();
        assert_eq!(
            shape(&bulk_changes(&clears)),
            [(Step::Cleared, vec!["a", "b", "c"])]
        );
        assert!(bulk_changes(&clears[..2]).is_empty());
    }

    #[test]
    fn a_sitting_is_a_chain_of_changes_at_most_fifteen_minutes_apart() {
        // 14 minutes between each: one sitting of 3 though the span is 28 minutes.
        let chain: Vec<_> = ["a", "b", "c"]
            .iter()
            .enumerate()
            .map(|(i, t)| event(t, i as i64 * 14 * MIN, Some("2026-10-20"), None))
            .collect();
        assert_eq!(bulk_changes(&chain).len(), 1);
        // 16 minutes between the second and third: two sittings, neither of three.
        let broken = [
            event("a", 0, Some("2026-10-20"), None),
            event("b", 10 * MIN, Some("2026-10-20"), None),
            event("c", 26 * MIN, Some("2026-10-20"), None),
        ];
        assert!(bulk_changes(&broken).is_empty());
    }

    #[test]
    fn the_same_task_changed_three_times_is_not_three_tasks() {
        let same = [
            event("a", 0, Some("2026-10-20"), Some("2026-10-21")),
            event("a", MIN, Some("2026-10-21"), Some("2026-10-22")),
            event("a", 2 * MIN, Some("2026-10-22"), Some("2026-10-23")),
        ];
        assert!(bulk_changes(&same).is_empty());
    }

    #[test]
    fn a_day_rollover_across_midnight_is_one_bulk_change_of_the_same_step() {
        let midnight = 1_792_800_000_000 - 1_792_800_000_000 % (24 * HOUR);
        let roll = [
            event(
                "a",
                midnight - 2 * MIN,
                Some("2026-10-23"),
                Some("2026-10-24"),
            ),
            event("b", midnight - MIN, Some("2026-10-23"), Some("2026-10-24")),
            event(
                "c",
                midnight + 3 * MIN,
                Some("2026-10-23"),
                Some("2026-10-24"),
            ),
            event(
                "d",
                midnight + 5 * MIN,
                Some("2026-10-23"),
                Some("2026-10-24"),
            ),
        ];
        let bulks = bulk_changes(&roll);
        assert_eq!(shape(&bulks), [(Step::By(1), vec!["a", "b", "c", "d"])]);
        assert_eq!(
            bulk_line(&bulks[0], &|t| t.to_uppercase()),
            "rolled 4 Tasks to next day: A, B, C, D"
        );
    }

    #[test]
    fn tasks_moved_by_different_steps_to_the_same_day_are_one_bulk_change_to_that_day() {
        let to_today = [
            event("a", 0, Some("2026-10-20"), Some("2026-10-24")),
            event("b", MIN, Some("2026-10-22"), Some("2026-10-24")),
            event("c", 2 * MIN, Some("2026-10-23"), Some("2026-10-24")),
        ];
        let bulks = bulk_changes(&to_today);
        assert_eq!(
            shape(&bulks),
            [(Step::To("2026-10-24".into()), vec!["a", "b", "c"])]
        );
        assert!(bulk_line(&bulks[0], &|t| t.into()).starts_with("moved 3 Tasks to Sat 24 Oct"));
    }

    #[test]
    fn moves_by_different_steps_to_different_days_are_single_changes() {
        let scattered = [
            event("a", 0, Some("2026-10-20"), Some("2026-10-21")),
            event("b", MIN, Some("2026-10-20"), Some("2026-10-23")),
            event("c", 2 * MIN, Some("2026-10-20"), Some("2026-10-27")),
        ];
        assert!(bulk_changes(&scattered).is_empty());
    }

    #[test]
    fn clears_and_moves_in_one_sitting_are_judged_apart() {
        let mixed = [
            event("a", 0, Some("2026-10-20"), None),
            event("b", MIN, Some("2026-10-20"), None),
            event("c", 2 * MIN, Some("2026-10-20"), Some("2026-10-21")),
            event("d", 3 * MIN, Some("2026-10-20"), None),
        ];
        assert_eq!(
            shape(&bulk_changes(&mixed)),
            [(Step::Cleared, vec!["a", "b", "d"])]
        );
    }

    #[test]
    fn a_long_clear_line_names_five_tasks_and_says_there_are_more() {
        let many: Vec<_> = (0..7)
            .map(|i| event(&format!("t{i}"), i * MIN, Some("2026-10-20"), None))
            .collect();
        let bulks = bulk_changes(&many);
        let line = bulk_line(&bulks[0], &|t| t.into());
        assert_eq!(line, "cleared due dates of 7 Tasks: t0, t1, t2, t3, t4…");
    }

    // The section, over a real database.

    fn migrated() -> Connection {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &TodoModule], dir.path()).unwrap();
        conn
    }

    fn long_ago() -> LocalNow {
        LocalNow {
            today: "2026-01-01".into(),
            now: "09:00".into(),
            offset_min: 0,
        }
    }

    fn day(date: &str) -> i64 {
        local_time::day_start(date, "UTC").unwrap()
    }

    fn task(conn: &mut Connection, title: &str, due: Option<&str>) -> String {
        let id = create_task(conn, title, None, None, None).unwrap().id;
        if let Some(due) = due {
            set_when(conn, &id, Some(due), None, None, &long_ago()).unwrap();
        }
        id
    }

    /// Dates the Task's records oldest first: `times[n]` is the instant of its nth record.
    fn stamp(conn: &Connection, id: &str, times: &[i64]) {
        let seqs: Vec<i64> = conn
            .prepare("SELECT seq FROM change_log WHERE entity_id = ?1 ORDER BY seq")
            .unwrap()
            .query_map([id], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(seqs.len(), times.len(), "records of {id}");
        for (seq, at) in seqs.iter().zip(times) {
            conn.execute(
                "UPDATE change_log SET at = ?1 WHERE seq = ?2",
                rusqlite::params![at, seq],
            )
            .unwrap();
        }
    }

    fn born(conn: &Connection, id: &str, at: i64) {
        conn.execute(
            "UPDATE todo_tasks SET created_at = ?1 WHERE id = ?2",
            rusqlite::params![at, id],
        )
        .unwrap();
    }

    fn closed(conn: &Connection, id: &str, at: i64) {
        conn.execute(
            "UPDATE todo_tasks SET closed_at = ?1 WHERE id = ?2",
            rusqlite::params![at, id],
        )
        .unwrap();
    }

    /// A Task whose Due date moved through `dates`, one move every day from `start`.
    fn pushed(conn: &mut Connection, title: &str, dates: &[&str], start: &str) -> String {
        let id = task(conn, title, Some(dates[0]));
        for date in &dates[1..] {
            set_when(conn, &id, Some(date), None, None, &long_ago()).unwrap();
        }
        let first = day(start);
        let mut times = vec![first, first + MIN];
        times.extend((1..dates.len()).map(|n| first + n as i64 * 24 * HOUR));
        stamp(conn, &id, &times);
        born(conn, &id, first);
        id
    }

    fn section(conn: &Connection, from: &str, to: &str) -> Section {
        let period = Period::new(from, to, "UTC").unwrap();
        let activity = Activity::new(Vec::new());
        TodoDigest
            .section(
                conn,
                &DigestCx {
                    period: &period,
                    activity: &activity,
                    room: 1_000_000,
                },
            )
            .unwrap()
    }

    fn list<'a>(s: &'a Section, key: &str) -> &'a Vec<Value> {
        s.body[key].as_array().unwrap()
    }

    fn titles(s: &Section, key: &str) -> Vec<String> {
        list(s, key)
            .iter()
            .map(|r| r["title"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn active_days_are_the_days_whose_digest_is_not_quiet() {
        let mut conn = migrated();
        // Created (open) on the 20th; finished on the 22nd; commented on the 24th.
        let open = task(&mut conn, "Open", None);
        born(&conn, &open, day("2026-10-20") + 9 * HOUR);
        let done = task(&mut conn, "Done", None);
        born(&conn, &done, day("2026-10-01"));
        complete_task(&mut conn, &done, &long_ago()).unwrap();
        closed(&conn, &done, day("2026-10-22") + 9 * HOUR);
        let talked = task(&mut conn, "Talked", None);
        born(&conn, &talked, day("2026-10-01"));
        add_comment(&mut conn, &talked, "a word").unwrap();
        conn.execute(
            "UPDATE todo_comments SET created_at = ?1",
            [day("2026-10-24") + 9 * HOUR],
        )
        .unwrap();
        // Three Tasks rolled to the next day on the 26th at noon: a triage line.
        for name in ["a", "b", "c"] {
            let id = task(&mut conn, name, Some("2026-10-25"));
            set_when(&mut conn, &id, Some("2026-10-26"), None, None, &long_ago()).unwrap();
            let noon = day("2026-10-26") + 12 * HOUR;
            stamp(
                &conn,
                &id,
                &[day("2026-10-01"), day("2026-10-01") + MIN, noon],
            );
            born(&conn, &id, day("2026-10-01"));
        }
        let activity = Activity::new(Vec::new());
        let got = TodoDigest
            .active_days(&conn, &activity, "2026-10-19", "2026-10-28", "UTC")
            .unwrap();
        let expected: BTreeSet<String> =
            mnemora_core::digest::days_between("2026-10-19", "2026-10-28")
                .into_iter()
                .filter(|d| !TodoDigest.is_quiet(&section(&conn, d, d).body))
                .collect();
        assert_eq!(
            expected.iter().map(String::as_str).collect::<Vec<_>>(),
            ["2026-10-20", "2026-10-22", "2026-10-24", "2026-10-26"],
            "the reading the answer is checked against"
        );
        assert_eq!(got, expected);
        assert_eq!(
            TodoDigest.earliest_day(&conn, "UTC").unwrap().as_deref(),
            Some("2026-10-01")
        );
    }

    #[test]
    fn a_task_pushed_later_twice_is_slipping_and_one_pushed_once_is_not() {
        let mut conn = migrated();
        pushed(
            &mut conn,
            "Twice",
            &["2026-10-20", "2026-10-22", "2026-10-25"],
            "2026-10-18",
        );
        pushed(
            &mut conn,
            "Once",
            &["2026-10-20", "2026-10-25"],
            "2026-10-18",
        );
        let s = section(&conn, "2026-10-26", "2026-10-26");
        assert_eq!(titles(&s, "slipping"), ["Twice"]);
        assert_eq!(list(&s, "slipping")[0]["pushed_later"], 2);
        assert_eq!(list(&s, "slipping")[0]["due"], "2026-10-25");
        assert!(
            list(&s, "slipping")[0].get("overdue_days").is_none(),
            "one day overdue is not slipping by days"
        );
    }

    /// A repeating Task due `due`, made on the 18th.
    fn repeating(conn: &mut Connection, title: &str, due: &str, freq: &str, every: u32) -> String {
        let id = task(conn, title, Some(due));
        let rule = crate::RepeatRule {
            freq: freq.into(),
            every,
            days: None,
            mode: "fixed".into(),
        };
        set_when(conn, &id, Some(due), None, Some(&rule), &long_ago()).unwrap();
        born(conn, &id, day("2026-10-01"));
        id
    }

    #[test]
    fn a_repeating_task_is_slipping_only_when_a_whole_interval_late() {
        let mut conn = migrated();
        repeating(&mut conn, "Daily today", "2026-10-26", "day", 1);
        repeating(&mut conn, "Daily yesterday", "2026-10-25", "day", 1);
        repeating(&mut conn, "Daily 2 late", "2026-10-24", "day", 1);
        repeating(&mut conn, "Weekly 3 late", "2026-10-23", "week", 1);
        repeating(&mut conn, "Weekly 8 late", "2026-10-18", "week", 1);
        let s = section(&conn, "2026-10-26", "2026-10-26");
        let mut slipping = titles(&s, "slipping");
        slipping.sort();
        assert_eq!(
            slipping,
            ["Daily 2 late", "Daily yesterday", "Weekly 8 late"]
        );
        // The rest are only due or overdue.
        let due = titles(&s, "due_next");
        for t in ["Daily today", "Weekly 3 late"] {
            assert!(due.iter().any(|d| d == t), "{t} in {due:?}");
        }
    }

    #[test]
    fn a_repeating_task_three_days_late_is_not_slipping_by_days_alone() {
        let mut conn = migrated();
        repeating(&mut conn, "Monthly", "2026-10-20", "month", 1);
        let s = section(&conn, "2026-10-26", "2026-10-26");
        assert!(list(&s, "slipping").is_empty());
    }

    #[test]
    fn a_repeating_task_skipped_twice_in_a_row_is_slipping_and_a_done_in_between_resets_it() {
        let mut conn = migrated();
        let twice = repeating(&mut conn, "Skipped twice", "2026-10-20", "week", 1);
        let once = repeating(&mut conn, "Skipped once", "2026-10-20", "week", 1);
        let reset = repeating(&mut conn, "Skip done skip", "2026-10-20", "week", 1);
        skip_task(&mut conn, &twice, &long_ago()).unwrap();
        skip_task(&mut conn, &twice, &long_ago()).unwrap();
        skip_task(&mut conn, &once, &long_ago()).unwrap();
        skip_task(&mut conn, &reset, &long_ago()).unwrap();
        complete_task(&mut conn, &reset, &long_ago()).unwrap();
        skip_task(&mut conn, &reset, &long_ago()).unwrap();
        let s = section(&conn, "2026-10-19", "2026-10-19");
        assert_eq!(titles(&s, "slipping"), ["Skipped twice"]);
        assert_eq!(list(&s, "slipping")[0]["skipped_in_a_row"], 2);
    }

    #[test]
    fn a_push_to_an_earlier_day_is_not_a_push() {
        let mut conn = migrated();
        pushed(
            &mut conn,
            "Pulled in",
            &["2026-10-30", "2026-10-28", "2026-10-26"],
            "2026-10-18",
        );
        let s = section(&conn, "2026-10-26", "2026-10-26");
        assert!(
            list(&s, "slipping")
                .iter()
                .all(|r| r["title"] != "Pulled in")
        );
    }

    #[test]
    fn overdue_three_days_at_the_period_end_is_slipping_and_two_is_not() {
        let mut conn = migrated();
        for (title, due) in [("Three late", "2026-10-22"), ("Two late", "2026-10-23")] {
            let id = task(&mut conn, title, Some(due));
            born(&conn, &id, day("2026-10-15"));
        }
        let s = section(&conn, "2026-10-24", "2026-10-25");
        assert_eq!(titles(&s, "slipping"), ["Three late"]);
        assert_eq!(list(&s, "slipping")[0]["overdue_days"], 3);
        // The same Tasks, a day earlier: it is judged at the period's end, not now.
        let earlier = section(&conn, "2026-10-23", "2026-10-24");
        assert_eq!(titles(&earlier, "slipping"), Vec::<String>::new());
    }

    #[test]
    fn clearing_the_due_dates_of_several_tasks_at_once_is_one_triage_line_and_no_push() {
        let mut conn = migrated();
        let mut ids = Vec::new();
        for n in 0..5 {
            let id = task(&mut conn, &format!("Read later {n}"), Some("2026-10-20"));
            set_when(&mut conn, &id, None, None, None, &long_ago()).unwrap();
            let at = day("2026-10-21") + 21 * HOUR + 40 * MIN + n * MIN;
            stamp(
                &conn,
                &id,
                &[day("2026-10-15"), day("2026-10-15") + MIN, at],
            );
            born(&conn, &id, day("2026-10-15"));
            ids.push(id);
        }
        let s = section(&conn, "2026-10-21", "2026-10-21");
        let triage = list(&s, "triage");
        assert_eq!(triage.len(), 1);
        assert_eq!(triage[0]["date"], "2026-10-21");
        assert_eq!(triage[0]["at"], "21:40");
        assert_eq!(
            triage[0]["line"],
            "cleared due dates of 5 Tasks: Read later 0, Read later 1, Read later 2, Read later 3, Read later 4"
        );
        assert!(list(&s, "slipping").is_empty());
        // Outside the period the line is not reported.
        assert!(list(&section(&conn, "2026-10-22", "2026-10-22"), "triage").is_empty());
    }

    #[test]
    fn a_rollover_is_triage_not_pushes_so_a_task_pushed_once_before_is_not_slipping() {
        let mut conn = migrated();
        let mut rolled = Vec::new();
        for n in 0..4 {
            let id = task(&mut conn, &format!("Chore {n}"), Some("2026-10-22"));
            set_when(&mut conn, &id, Some("2026-10-23"), None, None, &long_ago()).unwrap();
            // Chore 0 was also pushed on its own the day before.
            if n == 0 {
                set_when(&mut conn, &id, Some("2026-10-24"), None, None, &long_ago()).unwrap();
            }
            rolled.push(id);
        }
        // Chore 0: created, due 22, pushed (single, at noon on the 21st), then rolled at 23:58.
        let midnight = day("2026-10-23");
        for (n, id) in rolled.iter().enumerate() {
            let n = n as i64;
            let created = day("2026-10-20");
            if n == 0 {
                stamp(
                    &conn,
                    id,
                    &[
                        created,
                        created + MIN,
                        day("2026-10-21") + 12 * HOUR,
                        midnight - 2 * MIN,
                    ],
                );
            } else {
                stamp(
                    &conn,
                    id,
                    &[created, created + MIN, midnight - 2 * MIN + n * 2 * MIN],
                );
            }
            born(&conn, id, created);
        }
        // Chore 0's records: due 22 → 23 (a push on its own), then 23 → 24 (with the rollover).
        let s = section(&conn, "2026-10-22", "2026-10-23");
        let triage = list(&s, "triage");
        assert_eq!(triage.len(), 1, "{triage:?}");
        assert!(
            triage[0]["line"].as_str().unwrap().starts_with("rolled"),
            "{triage:?}"
        );
        assert!(
            list(&s, "slipping").is_empty(),
            "{:?}",
            list(&s, "slipping")
        );
    }

    #[test]
    fn two_tasks_moved_together_are_two_pushes_not_triage() {
        let mut conn = migrated();
        for n in 0..2 {
            pushed(
                &mut conn,
                &format!("Pair {n}"),
                &["2026-10-20", "2026-10-21", "2026-10-22"],
                "2026-10-18",
            );
        }
        let s = section(&conn, "2026-10-23", "2026-10-23");
        assert!(list(&s, "triage").is_empty());
        assert_eq!(list(&s, "slipping").len(), 2);
    }

    #[test]
    fn a_finished_task_says_how_long_it_waited_how_often_it_was_pushed_and_what_was_said() {
        let mut conn = migrated();
        let id = pushed(
            &mut conn,
            "Book an eye test",
            &["2026-10-10", "2026-10-14"],
            "2026-10-05",
        );
        complete_task(&mut conn, &id, &long_ago()).unwrap();
        closed(&conn, &id, day("2026-10-26") + 10 * HOUR);
        let comment =
            add_comment(&mut conn, &id, "finally went, waited weeks for no reason").unwrap();
        conn.execute(
            "UPDATE todo_comments SET created_at = ?1 WHERE id = ?2",
            rusqlite::params![day("2026-10-26") + 11 * HOUR, comment.id],
        )
        .unwrap();
        // A Task finished on another day is not in this period.
        let other = task(&mut conn, "Other day", None);
        complete_task(&mut conn, &other, &long_ago()).unwrap();
        closed(&conn, &other, day("2026-10-27") + HOUR);

        let s = section(&conn, "2026-10-26", "2026-10-26");
        let finished = list(&s, "finished");
        assert_eq!(finished.len(), 1);
        let row = &finished[0];
        assert_eq!(row["id"], id.as_str());
        assert_eq!(row["status"], "done");
        assert_eq!(row["created"], "2026-10-05");
        assert_eq!(row["closed"], "2026-10-26");
        assert_eq!(row["closed_weekday"], "Mon");
        assert_eq!(row["days_waited"], 21);
        assert_eq!(row["pushed_later"], 1);
        assert_eq!(row["comments_in_period"], 1);
        assert_eq!(row["list"], "Inbox");
        assert!(row.get("low_significance").is_none());
        let comments = list(&s, "comments");
        assert_eq!(
            comments[0]["text"],
            "finally went, waited weeks for no reason"
        );
        assert_eq!(comments[0]["task_id"], id.as_str());
        assert_eq!(comments[0]["at"], "2026-10-26 11:00");
        assert!(s.items.iter().any(|i| i.id == id));
    }

    #[test]
    fn a_task_created_and_closed_within_minutes_is_marked_low_and_listed_after_the_rest() {
        let mut conn = migrated();
        let quick = task(&mut conn, "Text landlord back", None);
        complete_task(&mut conn, &quick, &long_ago()).unwrap();
        born(&conn, &quick, day("2026-10-26") + 9 * HOUR);
        closed(&conn, &quick, day("2026-10-26") + 9 * HOUR + MIN);
        let slow = task(&mut conn, "Slow one", None);
        complete_task(&mut conn, &slow, &long_ago()).unwrap();
        born(&conn, &slow, day("2026-10-26") + 8 * HOUR);
        closed(&conn, &slow, day("2026-10-26") + 20 * HOUR);

        let s = section(&conn, "2026-10-26", "2026-10-26");
        assert_eq!(titles(&s, "finished"), ["Slow one", "Text landlord back"]);
        assert_eq!(list(&s, "finished")[1]["low_significance"], true);
        assert_eq!(list(&s, "finished")[1]["days_waited"], 0);
    }

    #[test]
    fn won_t_do_counts_as_finished() {
        let mut conn = migrated();
        let id = task(&mut conn, "Never mind", None);
        crate::wont_do(&mut conn, &id, &long_ago()).unwrap();
        closed(&conn, &id, day("2026-10-26") + 10 * HOUR);
        let s = section(&conn, "2026-10-26", "2026-10-26");
        assert_eq!(list(&s, "finished")[0]["status"], "wont");
    }

    #[test]
    fn a_sub_task_names_its_parent_in_the_digest() {
        let mut conn = migrated();
        let parent = task(&mut conn, "Plan trip", None);
        let details = crate::NewTaskDetails {
            parent_id: Some(parent),
            ..crate::NewTaskDetails::default()
        };
        let child = create_task(&mut conn, "Book hotel", None, None, Some(&details))
            .unwrap()
            .id;
        let when = NewWhen {
            date: Some("2026-10-27".into()),
            time: None,
            local: long_ago(),
        };
        set_when(
            &mut conn,
            &child,
            when.date.as_deref(),
            None,
            None,
            &long_ago(),
        )
        .unwrap();
        born(&conn, &child, day("2026-10-20"));
        let s = section(&conn, "2026-10-26", "2026-10-26");
        let row = &list(&s, "due_next")[0];
        assert_eq!(row["title"], "Book hotel");
        assert_eq!(row["parent"], "Plan trip");
    }

    #[test]
    fn due_next_has_the_tasks_due_the_day_after_and_those_still_overdue() {
        let mut conn = migrated();
        for (title, due) in [
            ("Tomorrow", "2026-10-27"),
            ("The day after that", "2026-10-28"),
            ("Late", "2026-10-23"),
            ("Due on the last day", "2026-10-26"),
        ] {
            let id = task(&mut conn, title, Some(due));
            born(&conn, &id, day("2026-10-20"));
        }
        let s = section(&conn, "2026-10-26", "2026-10-26");
        assert_eq!(
            titles(&s, "due_next"),
            ["Late", "Due on the last day", "Tomorrow"]
        );
        assert_eq!(list(&s, "due_next")[0]["overdue_days"], 3);
        assert!(list(&s, "due_next")[1].get("overdue_days").is_none());
        // The day after the period is named for the Model.
        let titles_other = titles(&s, "other_open");
        assert!(titles_other.contains(&"The day after that".to_owned()));
    }

    #[test]
    fn created_in_the_period_and_still_open_and_the_other_open_tasks_are_titles_only() {
        let mut conn = migrated();
        let new = task(&mut conn, "Started this week", None);
        born(&conn, &new, day("2026-10-26") + 10 * HOUR);
        let old = task(&mut conn, "Sitting there", None);
        born(&conn, &old, day("2026-09-01"));
        let list_id = create_list(&mut conn, "Work").unwrap().id;
        let moved = task(&mut conn, "In a list", None);
        move_task(&mut conn, &moved, Some(&list_id)).unwrap();
        born(&conn, &moved, day("2026-09-02"));
        // Created after the period: not part of how it stood.
        let later = task(&mut conn, "From the future", None);
        born(&conn, &later, day("2026-11-05"));

        let s = section(&conn, "2026-10-26", "2026-10-26");
        assert_eq!(titles(&s, "created_still_open"), ["Started this week"]);
        let mut other = titles(&s, "other_open");
        other.sort();
        assert_eq!(other, ["In a list", "Sitting there"]);
        assert_eq!(
            list(&s, "other_open")[0].as_object().unwrap().len(),
            2,
            "id and title only"
        );
        assert_eq!(s.body["counts"]["open"], 3);
        assert_eq!(s.body["counts"]["created_still_open"], 1);
    }

    #[test]
    fn a_deleted_task_is_nowhere() {
        let mut conn = migrated();
        let id = task(&mut conn, "Gone", Some("2026-10-20"));
        born(&conn, &id, day("2026-10-15"));
        crate::delete_task(&mut conn, &id).unwrap();
        let s = section(&conn, "2026-10-26", "2026-10-26");
        assert!(!s.body.to_string().contains("Gone"));
        assert!(s.items.is_empty());
    }

    #[test]
    fn a_small_room_shrinks_the_lists_and_says_what_it_left_out() {
        let mut conn = migrated();
        for n in 0..60 {
            let id = task(&mut conn, &format!("Open task number {n}"), None);
            born(&conn, &id, day("2026-10-01"));
        }
        let period = Period::new("2026-10-26", "2026-10-26", "UTC").unwrap();
        let activity = Activity::new(Vec::new());
        let s = TodoDigest
            .section(
                &conn,
                &DigestCx {
                    period: &period,
                    activity: &activity,
                    room: 1_500,
                },
            )
            .unwrap();
        assert!(s.body.to_string().len() <= 1_500);
        assert!(s.notes.iter().any(|n| n.starts_with("Other open Tasks:")));
        assert_eq!(s.body["counts"]["open"], 60);
    }
}
