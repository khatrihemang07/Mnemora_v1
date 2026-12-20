//! Undo for an Activity row (ADR 0028): a new change that puts back what one earlier record of a
//! Task or Entry set.
//!
//! The change log keeps the item's state after every record, so the engine here is generic: it
//! replays the item's log, finds which fields the record changed and what they held before, and
//! writes those values back through the owning Module's [`Reverter`] (so the change goes the
//! ordinary service way: logged, synced, visible in Activity as a row marked `undo`). A later
//! change to the same field loses to the Undo, as the newest change does in Sync; each such
//! field is reported as a [`Clash`] so the screen can offer "Use ‹what it replaced› instead".
//! Text fields are merged line by line instead, so a later edit elsewhere in the text stays.
//! What a field is and how it is written is the Module's: nothing here names a Task or Entry.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use specta::Type;

use super::{Activity, Devices, ItemRef, advance};
use crate::changelog::{self, ChangeOp, Record, RecordRef, Source};
use crate::error::{AppError, AppResult, ErrorCode};

/// A field of an item's snapshot that an Undo puts back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldRule {
    /// The snapshot's key.
    pub name: &'static str,
    /// Long text, merged line by line with later edits rather than put back whole.
    pub text: bool,
}

/// A plain field.
pub const fn field(name: &'static str) -> FieldRule {
    FieldRule { name, text: false }
}

/// A text field.
pub const fn text_field(name: &'static str) -> FieldRule {
    FieldRule { name, text: true }
}

/// How a Module's items are put back: the one place Undo knows what a Task or an Entry is.
pub trait Reverter: Send + Sync {
    /// The Module's id.
    fn module(&self) -> &'static str;

    /// The change-log entities whose records can be undone (a Task, not its Comments).
    fn entities(&self) -> &'static [&'static str];

    /// The Modules whose items this Reverter's rows are shown on, besides its own (Attachments'
    /// rows sit on Tasks and Entries). None by default.
    fn lends_to(&self) -> &'static [&'static str] {
        &[]
    }

    /// Whether a row of `item` that reads as `kind` is a content change with an Undo.
    fn undoable(&self, item: &ItemRef, kind: &str) -> bool;

    /// The content fields of `entity`, in the order they are written. Anything else a record
    /// touched (timestamps, counts, order keys) is derived and is left as it is.
    fn fields(&self, entity: &str) -> &'static [FieldRule];

    /// Writes `values` (snapshot keys, all from [`Self::fields`]) onto the item, through the
    /// Module's own write path. Called inside an Undo's mark.
    fn put_back(
        &self,
        conn: &mut Connection,
        entity: &str,
        id: &str,
        values: &Map<String, Value>,
    ) -> AppResult<()>;

    /// Undoes `record` the Module's own way when the plain put-back is not enough (a Done on a
    /// repeating Task also removes the done copy it left). `before` is the item's state before
    /// the record. Returns whether it did; if so, `put_back` is not called.
    fn withdraw(
        &self,
        _conn: &mut Connection,
        _entity: &str,
        _id: &str,
        _before: &Value,
    ) -> AppResult<bool> {
        Ok(false)
    }

    /// Deletes the item as the Module's delete does (soft).
    fn delete(&self, conn: &mut Connection, entity: &str, id: &str) -> AppResult<()>;

    /// Brings a deleted item back as the Module's restore does.
    fn restore(&self, conn: &mut Connection, entity: &str, id: &str) -> AppResult<()>;
}

/// A field a later change had set, which the Undo replaced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct Clash {
    /// The snapshot key, such as `due_date`.
    pub field: String,
    /// What the field held, set by the later change: what the Undo replaced.
    pub replaced: String,
    /// What the Undo put back.
    pub put_back: String,
}

/// What an Undo did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UndoResult {
    /// What was undone, in a line.
    pub summary: String,
    /// Fields a later change had set, replaced anyway (newest wins).
    pub clashes: Vec<Clash>,
    /// Undoing a creation deleted an item that was edited after it was made.
    pub had_later_edits: bool,
    /// The change the Undo made: it can be undone in turn (Redo).
    pub new_record: RecordRef,
}

/// A change that has been undone, and the Undo that did it (what Redo undoes in turn).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UndoneRecord {
    /// The change that was undone.
    pub record: RecordRef,
    /// The Undo that stands for it.
    pub by: RecordRef,
}

fn refused(message: &str) -> AppError {
    AppError::new(ErrorCode::Validation, message)
}

/// The most characters of a value a [`Clash`] shows.
const SHOWN_CHARS: usize = 80;

/// A value as a person would read it in a clash.
fn shown(value: &Value) -> String {
    let text = match value {
        Value::Null => return "none".to_owned(),
        Value::String(s) if s.is_empty() => return "empty".to_owned(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    let line = text.lines().next().unwrap_or_default();
    if line.chars().count() > SHOWN_CHARS || line.len() < text.trim_end().len() {
        let head: String = line.chars().take(SHOWN_CHARS).collect();
        format!("{head}…")
    } else {
        line.to_owned()
    }
}

/// The item's state after each record (`states[i]` is after `records[i]`).
fn replay(records: &[Record]) -> Vec<Value> {
    let mut states: Vec<Value> = Vec::with_capacity(records.len());
    for record in records {
        let next = advance(states.last().unwrap_or(&Value::Null), record);
        states.push(next);
    }
    states
}

fn value_of<'a>(state: &'a Value, key: &str) -> &'a Value {
    state.get(key).unwrap_or(&Value::Null)
}

fn deleted(state: &Value) -> bool {
    !value_of(state, "deleted_at").is_null()
}

/// One edit of a text, in the lines of the text it started from: lines `start..end` are
/// replaced by `lines` (an insertion has `start == end`).
#[derive(Debug, Clone, PartialEq, Eq)]
struct Edit {
    start: usize,
    end: usize,
    lines: Vec<String>,
}

/// The edits that turn `base` into `new`, found with `diffy`'s line diff.
fn edits(base: &str, new: &str) -> Vec<Edit> {
    let patch = diffy::DiffOptions::new()
        .set_context_len(0)
        .create_patch(base, new);
    patch
        .hunks()
        .iter()
        .map(|hunk| {
            let range = hunk.old_range();
            // A range with no lines is placed after the line it names, not on it.
            let start = if range.is_empty() {
                range.start()
            } else {
                range.start() - 1
            };
            Edit {
                start,
                end: start + range.len(),
                lines: hunk
                    .lines()
                    .iter()
                    .filter_map(|line| match line {
                        diffy::Line::Insert(text) => Some((*text).to_owned()),
                        _ => None,
                    })
                    .collect(),
            }
        })
        .collect()
}

/// Whether two edits of the same text touch the same lines. Edits that only sit side by side
/// (a tick and the tick on the next line) do not.
fn overlap(a: &Edit, b: &Edit) -> bool {
    if a == b {
        return false;
    }
    match (a.start == a.end, b.start == b.end) {
        (true, true) => a.start == b.start,
        (true, false) => b.start < a.start && a.start < b.end,
        (false, true) => a.start < b.start && b.start < a.end,
        (false, false) => a.start < b.end && b.start < a.end,
    }
}

/// The three-way line merge of an edit's text: `after` is what the edit made, `current` is the
/// text now, `before` is what the edit started from. The result is `current` with the edit
/// taken out; `None` when a line the edit set was edited again since.
fn merge_text(before: &str, after: &str, current: &str) -> Option<String> {
    // Taking the edit out: from `after`, `before` is one side and `current` the other.
    let mine = edits(after, current);
    let theirs = edits(after, before);
    if mine.iter().any(|a| theirs.iter().any(|b| overlap(a, b))) {
        return None;
    }
    let mut all: Vec<&Edit> = mine.iter().collect();
    all.extend(theirs.iter().filter(|b| !mine.contains(b)));
    all.sort_by_key(|e| (e.start, e.end));
    let base: Vec<&str> = after.split_inclusive('\n').collect();
    let mut out = String::with_capacity(current.len());
    let mut at = 0;
    for edit in all {
        base.get(at..edit.start)?
            .iter()
            .for_each(|l| out.push_str(l));
        edit.lines.iter().for_each(|l| out.push_str(l));
        at = edit.end;
    }
    base.get(at..)?.iter().for_each(|l| out.push_str(l));
    Some(out)
}

/// What an Undo found to do, before it writes.
struct Plan {
    values: Map<String, Value>,
    clashes: Vec<Clash>,
}

/// Works out what putting back `record` means now, given the item's replayed `states`.
fn plan_fields(rules: &[FieldRule], record: &Record, states: &[Value], idx: usize) -> Plan {
    let before = if idx == 0 {
        &Value::Null
    } else {
        &states[idx - 1]
    };
    let after = &states[idx];
    let now = states.last().unwrap_or(after);
    let touched: Vec<&str> = match &record.fields {
        Some(fields) => fields.keys().map(String::as_str).collect(),
        None => rules.iter().map(|r| r.name).collect(),
    };
    let mut plan = Plan {
        values: Map::new(),
        clashes: Vec::new(),
    };
    for rule in rules.iter().filter(|r| touched.contains(&r.name)) {
        let (was, set, is) = (
            value_of(before, rule.name),
            value_of(after, rule.name),
            value_of(now, rule.name),
        );
        if was == set || was == is {
            continue;
        }
        let merged = rule
            .text
            .then(|| (was.as_str(), set.as_str(), is.as_str()))
            .and_then(|texts| match texts {
                (Some(was), Some(set), Some(is)) => merge_text(was, set, is),
                _ => None,
            });
        if let Some(merged) = merged {
            if Some(merged.as_str()) != is.as_str() {
                plan.values
                    .insert(rule.name.to_owned(), Value::String(merged));
            }
            continue;
        }
        plan.values.insert(rule.name.to_owned(), was.clone());
        if is != set {
            plan.clashes.push(Clash {
                field: rule.name.to_owned(),
                replaced: shown(is),
                put_back: shown(was),
            });
        }
    }
    plan
}

/// The Undo that stands for `records[idx]`: the newest later record of source Undo that names it
/// and has not itself been undone (a Redo takes the Undo's place away, so the change can be
/// undone again). The log is the only place this lives, so it holds on every device and after a
/// restart.
fn standing_undo(records: &[Record], idx: usize) -> Option<usize> {
    let named = changelog::undo_origin(&records[idx].origin);
    (idx + 1..records.len()).rev().find(|&i| {
        records[i].source_kind() == Some(Source::Undo)
            && records[i].source_origin().as_deref() == Some(named.as_str())
            && standing_undo(records, i).is_none()
    })
}

/// What one Undo is about: the item's log and where the record sits in it.
struct Target {
    entity: String,
    id: String,
    records: Vec<Record>,
    idx: usize,
}

fn find(conn: &Connection, record: &RecordRef) -> AppResult<Target> {
    let (entity, id) = changelog::locate(conn, record)?.ok_or_else(|| {
        AppError::new(ErrorCode::NotFound, "That change is no longer in the log.")
    })?;
    let records = changelog::read(conn, &entity, &id)?;
    let idx = records
        .iter()
        .position(|r| &r.origin == record)
        .ok_or_else(|| {
            AppError::new(ErrorCode::NotFound, "That change is no longer in the log.")
        })?;
    Ok(Target {
        entity,
        id,
        records,
        idx,
    })
}

impl Activity {
    /// The Reverter of the Module that logs `entity`.
    fn reverter_of(&self, entity: &str) -> Option<&dyn Reverter> {
        self.reverters
            .iter()
            .map(AsRef::as_ref)
            .find(|r| r.entities().contains(&entity))
    }

    /// Whether a row has an Undo: a content change of a Module that can put it back, not made by
    /// the app itself, not an "Already existed" row.
    pub fn undoable(&self, row: &super::Row) -> bool {
        row.source != Some(Source::Automatic)
            && !row.existed
            && !row.backfilled
            && self
                .reverters
                .iter()
                .any(|r| {
                    (r.module() == row.item.module || r.lends_to().contains(&row.item.module.as_str()))
                        && r.undoable(&row.item, row.kind)
                })
    }

    /// What the record's rows read as, in one line.
    fn summary_of(&self, conn: &Connection, target: &Target, verb: &str) -> AppResult<String> {
        let record = &target.records[target.idx];
        let entity = changelog::EntityRecord {
            entity: target.entity.clone(),
            entity_id: target.id.clone(),
            record: record.clone(),
        };
        let devices = Devices::default();
        let mut lines = Vec::new();
        let item = self.describers.iter().find_map(|d| d.item_of(&entity));
        if let Some(rows) = item.and_then(|item| self.describe(conn, &item).transpose()) {
            lines.extend(
                rows?
                    .iter()
                    .filter(|r| r.record == record.origin)
                    .map(|r| devices.fill(&r.line)),
            );
        }
        Ok(if lines.is_empty() {
            format!("{verb} a change")
        } else {
            format!("{verb} {}", lines.join("; "))
        })
    }

    /// Undoes `record`: a new change that puts back what it set (see the module's note). Fails
    /// when the record is the app's own, is not content, or has nothing left to put back.
    pub fn undo(&self, conn: &mut Connection, record: &RecordRef) -> AppResult<UndoResult> {
        let target = find(conn, record)?;
        let reverter = self
            .reverter_of(&target.entity)
            .ok_or_else(|| refused("That change cannot be undone."))?;
        let rec = &target.records[target.idx];
        if rec.is_automatic() || rec.backfilled {
            return Err(refused("That change was made by the app itself."));
        }
        if standing_undo(&target.records, target.idx).is_some() {
            return Err(refused(
                "That change is already undone. Undo the Undo to bring it back.",
            ));
        }
        let states = replay(&target.records);
        let (entity, id) = (target.entity.as_str(), target.id.as_str());
        let is_deleted = deleted(states.last().unwrap_or(&Value::Null));
        let mut clashes = Vec::new();
        let mut had_later_edits = false;
        let op = ChangeOp::parse(&rec.op);
        let origin = changelog::undo_origin(record);
        let mut work = |conn: &mut Connection| -> AppResult<()> {
            changelog::marked_by(Source::Undo, &origin, || match op {
                Some(ChangeOp::Create) => {
                    if is_deleted {
                        return Err(refused("That item is already deleted."));
                    }
                    had_later_edits = target.records.len() > target.idx + 1;
                    reverter.delete(conn, entity, id)
                }
                Some(ChangeOp::Delete) => {
                    if !is_deleted {
                        return Err(refused("That item is already back."));
                    }
                    reverter.restore(conn, entity, id)
                }
                Some(ChangeOp::Restore) => {
                    if is_deleted {
                        return Err(refused("That item is already deleted."));
                    }
                    reverter.delete(conn, entity, id)
                }
                _ => {
                    if target.idx == 0 {
                        return Err(refused("That change started before the log did."));
                    }
                    let plan = plan_fields(reverter.fields(entity), rec, &states, target.idx);
                    if reverter.withdraw(conn, entity, id, &states[target.idx - 1])? {
                        clashes = plan.clashes;
                        return Ok(());
                    }
                    if plan.values.is_empty() {
                        return Err(refused("Later changes have already put that back."));
                    }
                    clashes = plan.clashes;
                    reverter.put_back(conn, entity, id, &plan.values)
                }
            })
        };
        work(conn)?;
        let summary = self.summary_of(conn, &target, "Undid")?;
        let new_record = changelog::latest_local(conn, entity, id)?
            .ok_or_else(|| AppError::new(ErrorCode::Internal, "The Undo was not logged."))?;
        Ok(UndoResult {
            summary,
            clashes,
            had_later_edits,
            new_record,
        })
    }

    /// The fields an Undo replaced that a later change than the undone record had set: the same
    /// clashes `undo` reported when it ran, for a screen opened after a restart or on another
    /// device. They are derived, not stored: the change log keeps the item's state after every
    /// record, so replaying the log up to the Undo and planning the undone record against it
    /// gives exactly what the Undo found (a stored copy could drift from the log it summarises,
    /// and would need a place to sync). Empty for an Undo of a creation, delete or restore.
    pub fn clashes_of(&self, conn: &Connection, undo: &RecordRef) -> AppResult<Vec<Clash>> {
        let target = find(conn, undo)?;
        let rec = &target.records[target.idx];
        let named = match (rec.source_kind(), rec.source_origin()) {
            (Some(Source::Undo), Some(origin)) => changelog::undone_record(&origin),
            _ => None,
        };
        let Some(named) = named else {
            return Ok(Vec::new());
        };
        let Some(undone) = target.records[..target.idx]
            .iter()
            .position(|r| r.origin == named)
        else {
            return Ok(Vec::new());
        };
        let plain = !matches!(
            ChangeOp::parse(&target.records[undone].op),
            Some(ChangeOp::Create | ChangeOp::Delete | ChangeOp::Restore)
        );
        let Some(reverter) = self
            .reverter_of(&target.entity)
            .filter(|_| plain && undone > 0)
        else {
            return Ok(Vec::new());
        };
        // The item as it stood just before the Undo.
        let states = replay(&target.records[..target.idx]);
        let mut clashes = plan_fields(
            reverter.fields(&target.entity),
            &target.records[undone],
            &states,
            undone,
        )
        .clashes;
        // An offer to use the replaced value is stale once the field changed again since the
        // Undo (after "Use ‹value› instead", or by any later edit).
        let all = replay(&target.records);
        clashes.retain(|c| {
            value_of(&all[target.idx], &c.field)
                == value_of(all.last().unwrap_or(&Value::Null), &c.field)
        });
        Ok(clashes)
    }

    /// Which of `records` have been undone, and by what: the Changes card's "Undone" state, and
    /// the Undo a Redo takes back. Records that are not in the log are left out.
    pub fn undone(&self, conn: &Connection, records: &[RecordRef]) -> AppResult<Vec<UndoneRecord>> {
        let mut logs: std::collections::HashMap<(String, String), Vec<Record>> =
            std::collections::HashMap::new();
        let mut out = Vec::new();
        for record in records {
            let Some(key) = changelog::locate(conn, record)? else {
                continue;
            };
            if !logs.contains_key(&key) {
                logs.insert(key.clone(), changelog::read(conn, &key.0, &key.1)?);
            }
            let log = &logs[&key];
            let standing = log
                .iter()
                .position(|r| &r.origin == record)
                .and_then(|idx| standing_undo(log, idx));
            if let Some(by) = standing {
                out.push(UndoneRecord {
                    record: record.clone(),
                    by: log[by].origin.clone(),
                });
            }
        }
        Ok(out)
    }

    /// "Use mine instead": after the Undo `undo`, sets each of `fields` back to what the Undo
    /// replaced, as one change. An ordinary change of the person's own, not marked as an Undo.
    pub fn use_instead(
        &self,
        conn: &mut Connection,
        undo: &RecordRef,
        fields: &[String],
    ) -> AppResult<UndoResult> {
        let target = find(conn, undo)?;
        let rec = &target.records[target.idx];
        if rec.source_kind() != Some(Source::Undo) || target.idx == 0 {
            return Err(refused("That is not an Undo."));
        }
        let reverter = self
            .reverter_of(&target.entity)
            .ok_or_else(|| refused("That change cannot be undone."))?;
        if fields.is_empty()
            || !fields
                .iter()
                .all(|f| reverter.fields(&target.entity).iter().any(|r| r.name == f))
        {
            return Err(refused("That field has nothing to put back."));
        }
        let states = replay(&target.records);
        let mut values = Map::new();
        for field in fields {
            values.insert(
                field.clone(),
                value_of(&states[target.idx - 1], field).clone(),
            );
        }
        reverter.put_back(conn, &target.entity, &target.id, &values)?;
        let summary = self.summary_of(conn, &target, "Used what was there instead of")?;
        let new_record = changelog::latest_local(conn, &target.entity, &target.id)?
            .ok_or_else(|| AppError::new(ErrorCode::Internal, "The change was not logged."))?;
        Ok(UndoResult {
            summary,
            clashes: Vec::new(),
            had_later_edits: false,
            new_record,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_merge_keeps_an_edit_elsewhere_and_gives_up_on_overlap() {
        // The Undo removes the appended line; the typo fix on line one stays.
        assert_eq!(
            merge_text("a tpyo\nb\n", "a tpyo\nb\nc\n", "a typo\nb\nc\n").as_deref(),
            Some("a typo\nb\n")
        );
        // The appended line was itself edited: the lines overlap.
        assert_eq!(merge_text("a\n", "a\nc\n", "a\nc changed\n"), None);
    }

    #[test]
    fn edits_on_neighbouring_lines_do_not_overlap_and_a_missing_final_newline_is_kept() {
        // Ticking the first of two items is taken out beside a tick of the second.
        assert_eq!(
            merge_text(
                "- [ ] a\n- [ ] b\n",
                "- [x] a\n- [ ] b\n",
                "- [x] a\n- [x] b\n"
            )
            .as_deref(),
            Some("- [ ] a\n- [x] b\n")
        );
        // Text without a final newline, appended to and taken out again.
        assert_eq!(
            merge_text("one\ntwo", "one\ntwo\nthree", "one\ntwo\nthree").as_deref(),
            Some("one\ntwo")
        );
        // An append taken out beside a change at the very top.
        assert_eq!(merge_text("b", "b\nc", "A\nb\nc").as_deref(), Some("A\nb"));
    }

    #[test]
    fn a_value_reads_short_and_plain() {
        assert_eq!(shown(&Value::Null), "none");
        assert_eq!(shown(&Value::String("2026-10-23".into())), "2026-10-23");
        assert_eq!(shown(&Value::String("one\ntwo".into())), "one…");
    }
}
