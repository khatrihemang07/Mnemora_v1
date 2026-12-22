//! How Todo's records read as Activity (ADR 0008, 0021): Tasks, Lists, and Comments (which belong
//! to their Task). A Task's rows are its History lines (see `history`), read from the whole Task
//! so each reads as it does there, one row per field changed; title and notes edits are rows of
//! their own. A Task's title, Due date and status are the current ones, as the latest record has
//! them. Task and Comment text never reaches a log line.

use mnemora_core::activity::text::{EXCERPT_CHARS, excerpt, text_of};
use mnemora_core::activity::{
    Describer, ItemRef, KindSpec, Row, Standing, Status, advance, is_deleted,
};
use mnemora_core::changelog::{self, EntityRecord, Record};
use mnemora_core::error::AppResult;
use rusqlite::Connection;
use serde_json::Value;

use crate::comment_service::ENTITY as COMMENT;
use crate::history::{self, Step};
use crate::list_service::ENTITY as LIST;
use crate::service::ENTITY as TASK;
use crate::widget_text::{TimeFormat, format_hm};
use crate::{MODULE_ID, comment_repo};

/// What a Task is called in an [`ItemRef`].
const TASK_ITEM: &str = "task";
/// What a List is called in an [`ItemRef`].
const LIST_ITEM: &str = "list";

const fn kind(name: &'static str, label: &'static str) -> KindSpec {
    KindSpec {
        name,
        label,
        hidden: false,
    }
}

const KINDS: &[KindSpec] = &[
    kind("created", "Created"),
    kind("edited", "Edited"),
    kind("done", "Done"),
    kind("wont", "Won’t do"),
    kind("skipped", "Skipped"),
    kind("reopened", "Reopened"),
    kind("moved", "Moved"),
    kind("due", "Due date"),
    kind("priority", "Priority"),
    kind("repeat", "Repeat"),
    kind("commented", "Commented"),
    kind("comment_edited", "Comment edited"),
    kind("comment_deleted", "Comment deleted"),
    kind("subtask_added", "Sub-task added"),
    kind("subtask_moved", "Sub-task moved"),
    kind("deleted", "Deleted"),
    kind("restored", "Restored"),
    KindSpec {
        name: "reordered",
        label: "Reordered",
        hidden: true,
    },
    kind("list_created", "List created"),
    kind("list_renamed", "List renamed"),
    kind("list_merged", "List merged"),
    kind("list_deleted", "List deleted"),
    kind("list_restored", "List restored"),
];

/// The kind a History line counts as, or `None` for a line Activity does not report.
fn kind_of(history_kind: &str) -> Option<&'static str> {
    Some(match history_kind {
        "create" => "created",
        "subtask" => "subtask_added",
        "parent" => "subtask_moved",
        "done" => "done",
        "wont" => "wont",
        "skip" => "skipped",
        "reopen" => "reopened",
        "list" => "moved",
        "date" | "time" => "due",
        "priority" => "priority",
        "title" | "notes" => "edited",
        "delete" => "deleted",
        "restore" => "restored",
        "repeat" => "repeat",
        _ => return None,
    })
}

/// The Task `id` as Activity names it.
pub(crate) fn task_item(id: &str) -> ItemRef {
    ItemRef {
        module: MODULE_ID.to_owned(),
        entity: TASK_ITEM.to_owned(),
        id: id.to_owned(),
    }
}

/// Todo's describer.
pub(crate) struct TodoActivity;

impl Describer for TodoActivity {
    fn module(&self) -> &'static str {
        MODULE_ID
    }

    fn kinds(&self) -> &'static [KindSpec] {
        KINDS
    }

    fn item_of(&self, rec: &EntityRecord) -> Option<ItemRef> {
        let (entity, id) = match rec.entity.as_str() {
            TASK => (TASK_ITEM, rec.entity_id.as_str()),
            LIST => (LIST_ITEM, rec.entity_id.as_str()),
            COMMENT => (TASK_ITEM, text_of(&rec.record.snapshot, "task_id")?),
            _ => return None,
        };
        Some(ItemRef {
            module: MODULE_ID.to_owned(),
            entity: entity.to_owned(),
            id: id.to_owned(),
        })
    }

    fn describe(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
        let mut rows = match item.entity.as_str() {
            TASK_ITEM => task_rows_in(conn, item, false)?,
            LIST_ITEM => list_rows(conn, item)?,
            _ => Vec::new(),
        };
        sort_rows(&mut rows);
        Ok(rows)
    }

    fn shown_line(&self, conn: &Connection, row: &Row) -> AppResult<Option<String>> {
        // Only a Due time's line names a time of day: "Time set to 09:00", "Time 09:00 → 10:00".
        if row.kind != "due" || !row.line.starts_with("Time ") {
            return Ok(None);
        }
        let format = TimeFormat::read(conn)?;
        if format == TimeFormat::H24 {
            return Ok(None);
        }
        let words: Vec<String> = row.line.split(' ').map(|w| format_hm(w, format)).collect();
        Ok(Some(words.join(" ")))
    }

    fn describe_history(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
        let mut rows = match item.entity.as_str() {
            TASK_ITEM => task_rows_in(conn, item, true)?,
            _ => return self.describe(conn, item),
        };
        sort_rows(&mut rows);
        Ok(rows)
    }
}

fn sort_rows(rows: &mut [Row]) {
    rows.sort_by(|a, b| {
        (a.clock, &a.record.device, a.record.seq).cmp(&(b.clock, &b.record.device, b.record.seq))
    });
}

/// The occurrence a repeating Task leaves behind on completion. It is created already done, and
/// its completion is the series' own row (the `tick` on the series), so its creation adds none.
fn is_occurrence_copy(record: &Record) -> bool {
    record.op == "create" && text_of(&record.snapshot, "repeat_of").is_some()
}

/// The rows of a Task; `own_history` adds those only its own History holds (see `subtask_rows`).
fn task_rows_in(conn: &Connection, item: &ItemRef, own_history: bool) -> AppResult<Vec<Row>> {
    let records = changelog::read(conn, TASK, &item.id)?;
    let steps = history::walk(conn, &records)?;
    let latest = steps.last().map(|s| &s.state);
    let standing = Standing {
        item: item.clone(),
        title: latest
            .and_then(|s| text_of(s, "title"))
            .unwrap_or_default()
            .to_owned(),
        status: match latest {
            Some(s) if is_deleted(s) => Status::Deleted,
            Some(s) => match text_of(s, "state") {
                Some("done") => Status::Done,
                Some("wont") => Status::Wont,
                _ => Status::Open,
            },
            None => Status::None,
        },
        link: Some(format!("mnemora://todo?view=all&task={}", item.id)),
    };
    let mut rows = Vec::new();
    for (record, step) in records.iter().zip(&steps) {
        if is_occurrence_copy(record) {
            continue;
        }
        let mut made = record_rows(&standing, record, step);
        // A Sub-task closed by its parent's tick is part of the parent's row ("Done with 3
        // sub-tasks"), not a row of its own.
        if made.iter().any(|r| matches!(r.kind, "done" | "wont"))
            && history::closed_with_parent(conn, &step.state)
        {
            made.retain(|r| !matches!(r.kind, "done" | "wont"));
        }
        rows.extend(made);
    }
    let due = latest
        .and_then(|s| text_of(s, "due_date"))
        .map(str::to_owned);
    for id in comment_repo::ids_for_task_any(conn, &item.id)? {
        rows.extend(comment_rows(conn, &standing, &id, due.as_deref())?);
    }
    if own_history {
        rows.extend(subtask_rows(conn, &standing, due.as_deref())?);
    }
    Ok(rows)
}

/// A parent's History says when each Sub-task was added to it ("Added sub-task Book hotel"): the
/// row of the Sub-task's own creation, seen from the parent. It shares the record (and so the Undo)
/// of the Sub-task's own "Added sub-task to ‹parent›" row.
fn subtask_rows(conn: &Connection, standing: &Standing, due: Option<&str>) -> AppResult<Vec<Row>> {
    let mut stmt = conn.prepare(
        "SELECT entity_id FROM change_log
         WHERE entity = ?1 AND op = 'create'
           AND json_extract(snapshot, '$.parent_id') = ?2
           AND json_extract(snapshot, '$.repeat_of') IS NULL",
    )?;
    let ids: Vec<String> = stmt
        .query_map(rusqlite::params![TASK, standing.item.id], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    let mut rows = Vec::new();
    for id in ids {
        let records = changelog::read(conn, TASK, &id)?;
        let Some(made) = records.iter().find(|r| r.op == "create") else {
            continue;
        };
        rows.push(standing.row(
            made,
            "subtask_added",
            format!("Added sub-task {}", history::title_of(conn, &id)),
            None,
            due.map(str::to_owned),
        ));
    }
    Ok(rows)
}

/// The rows of one Task record: a row per History line, or a `reordered` row when all it did was
/// move the Task in the order (never when the app did it: a rebalance).
fn record_rows(standing: &Standing, record: &Record, step: &Step) -> Vec<Row> {
    let due = text_of(&step.state, "due_date").map(str::to_owned);
    let mut rows: Vec<Row> = step
        .lines
        .iter()
        .filter_map(|line| {
            let kind = kind_of(&line.kind)?;
            Some(standing.row(record, kind, line.text.clone(), None, due.clone()))
        })
        .collect();
    if rows.is_empty() && step.order_changed && !record.is_automatic() {
        rows.push(standing.row(record, "reordered", "Reordered".to_owned(), None, due));
    }
    rows
}

/// The rows of one Comment, on its Task.
fn comment_rows(
    conn: &Connection,
    standing: &Standing,
    id: &str,
    due: Option<&str>,
) -> AppResult<Vec<Row>> {
    let mut rows = Vec::new();
    let mut old = Value::Null;
    for record in changelog::read(conn, COMMENT, id)? {
        let new = advance(&old, &record);
        let body = text_of(&new, "body").unwrap_or_default();
        let snippet = Some(excerpt(body, EXCERPT_CHARS));
        let date = due.map(str::to_owned);
        let mut push = |kind, line: &str| {
            rows.push(standing.row(
                &record,
                kind,
                line.to_owned(),
                snippet.clone(),
                date.clone(),
            ));
        };
        if old.is_null() {
            if record.op == "create" {
                push("commented", "Commented");
            }
        } else {
            match (is_deleted(&old), is_deleted(&new)) {
                (false, true) => push("comment_deleted", "Comment deleted"),
                (true, false) => push("restored", "Comment restored"),
                _ if text_of(&old, "body") != text_of(&new, "body") => {
                    push("comment_edited", "Comment edited");
                }
                _ => {}
            }
        }
        old = new;
    }
    Ok(rows)
}

fn list_rows(conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
    let records = changelog::read(conn, LIST, &item.id)?;
    let mut states = Vec::with_capacity(records.len());
    let mut state = Value::Null;
    for record in &records {
        state = advance(&state, record);
        states.push(state.clone());
    }
    let Some(latest) = states.last() else {
        return Ok(Vec::new());
    };
    let standing = Standing {
        item: item.clone(),
        title: text_of(latest, "name").unwrap_or_default().to_owned(),
        status: if is_deleted(latest) {
            Status::Deleted
        } else {
            Status::None
        },
        link: None,
    };
    let mut rows = Vec::new();
    let mut old = &Value::Null;
    for (record, new) in records.iter().zip(&states) {
        let mut push = |kind, line: String| rows.push(standing.row(record, kind, line, None, None));
        if old.is_null() {
            if record.op == "create" {
                push("list_created", "Created".to_owned());
            }
        } else {
            match (is_deleted(old), is_deleted(new)) {
                (false, true) if record.is_automatic() => {
                    push(
                        "list_merged",
                        "Merged into the List of the same name".to_owned(),
                    );
                }
                (false, true) => push("list_deleted", "Deleted".to_owned()),
                (true, false) => push("list_restored", "Restored".to_owned()),
                _ => {}
            }
            if let (Some(from), Some(to)) = (text_of(old, "name"), text_of(new, "name"))
                && from != to
            {
                push("list_renamed", format!("Renamed {from} → {to}"));
            }
            let (from, to) = (text_of(old, "emoji"), text_of(new, "emoji"));
            if from != to {
                push(
                    "list_renamed",
                    match (from, to) {
                        (Some(a), Some(b)) => format!("Emoji {a} → {b}"),
                        (None, Some(b)) => format!("Emoji set: {b}"),
                        _ => "Emoji removed".to_owned(),
                    },
                );
            }
        }
        old = new;
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use mnemora_core::changelog::{Mark, Source, marked};
    use mnemora_core::db::{self, migrate};
    use mnemora_core::module::CoreModule;

    use super::*;
    use crate::TodoModule;
    use crate::arrange::GroupKey;
    use crate::list::DeleteChoice;
    use crate::recurrence::RepeatRule;
    use crate::task::{NewTaskDetails, TaskState};
    use crate::when::{LocalNow, NewWhen};
    use crate::{
        add_comment, complete_task, create_list, create_task, delete_comment, delete_list,
        edit_comment, move_task, reorder_task, set_list_emoji, skip_task,
    };
    use crate::{rename_list, restore_task};
    use mnemora_core::settings;

    fn migrated() -> Connection {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &TodoModule], dir.path()).unwrap();
        conn
    }

    fn today() -> LocalNow {
        LocalNow {
            today: "2026-10-20".into(),
            now: "09:00".into(),
            offset_min: 0,
        }
    }

    fn task_item(id: &str) -> ItemRef {
        ItemRef {
            module: MODULE_ID.into(),
            entity: TASK_ITEM.into(),
            id: id.into(),
        }
    }

    fn rows_of(conn: &Connection, item: &ItemRef) -> Vec<Row> {
        TodoActivity.describe(conn, item).unwrap()
    }

    fn task_rows_of(conn: &Connection, id: &str) -> Vec<Row> {
        rows_of(conn, &task_item(id))
    }

    fn brief(rows: &[Row]) -> Vec<(&'static str, &str)> {
        rows.iter().map(|r| (r.kind, r.line.as_str())).collect()
    }

    fn new_task(conn: &mut Connection, title: &str) -> String {
        create_task(conn, title, None, None, None).unwrap().id
    }

    #[test]
    fn a_time_of_day_is_shown_as_the_time_format_says_while_the_line_stays_24_hour() {
        let conn = migrated();
        let mut row = None;
        let mut conn = conn;
        let id = new_task(&mut conn, "Call");
        let mut made = task_rows_of(&conn, &id).remove(0);
        made.kind = "due";
        made.line = "Time 09:05 → 23:00".into();
        row.replace(made);
        let row = row.unwrap();
        let shown = |conn: &Connection| TodoActivity.shown_line(conn, &row).unwrap();
        assert_eq!(shown(&conn).as_deref(), Some("Time 9:05 AM → 11:00 PM"));
        settings::save_if_unset(&conn, "core", "time_format", &"24h".into()).unwrap();
        assert_eq!(shown(&conn), None);
    }

    #[test]
    fn a_created_task_reads_created_with_its_title_status_and_link() {
        let mut conn = migrated();
        let id = new_task(&mut conn, "Buy milk");
        let rows = task_rows_of(&conn, &id);
        assert_eq!(brief(&rows), [("created", "Created")]);
        let row = &rows[0];
        assert_eq!(row.title, "Buy milk");
        assert_eq!(row.status, Status::Open);
        assert_eq!(row.date, None);
        assert_eq!(
            row.link.as_deref(),
            Some(format!("mnemora://todo?view=all&task={id}").as_str())
        );
    }

    #[test]
    fn a_move_names_both_lists() {
        let mut conn = migrated();
        let list = create_list(&mut conn, "Work").unwrap();
        set_list_emoji(&mut conn, &list.id, Some("💼")).unwrap();
        let id = new_task(&mut conn, "Report");
        move_task(&mut conn, &id, Some(&list.id)).unwrap();
        let rows = task_rows_of(&conn, &id);
        assert_eq!(brief(&rows)[1], ("moved", "Moved 📥 Inbox → 💼 Work"));
    }

    #[test]
    fn a_due_date_and_a_priority_are_rows_of_their_own() {
        let mut conn = migrated();
        let id = new_task(&mut conn, "Pay rent");
        crate::set_when(&mut conn, &id, Some("2026-10-23"), None, None, &today()).unwrap();
        crate::set_priority(&mut conn, &id, 1).unwrap();
        let rows = task_rows_of(&conn, &id);
        assert_eq!(
            brief(&rows)[1..],
            [
                ("due", "Due date no date → Fri 23 Oct"),
                ("priority", "Priority P4 → P1")
            ]
        );
        assert_eq!(rows[1].date.as_deref(), Some("2026-10-23"));
    }

    #[test]
    fn title_and_notes_edits_are_separate_rows_and_every_row_has_the_current_title() {
        let mut conn = migrated();
        let id = new_task(&mut conn, "Old title");
        crate::update_task(&mut conn, &id, "New title", "some notes", "s1").unwrap();
        let rows = task_rows_of(&conn, &id);
        assert_eq!(
            brief(&rows)[1..],
            [("edited", "Title edited"), ("edited", "Notes edited")]
        );
        assert!(rows.iter().all(|r| r.title == "New title"));
    }

    #[test]
    fn a_done_task_is_done_and_reopening_is_a_row() {
        let mut conn = migrated();
        let id = new_task(&mut conn, "Once");
        complete_task(&mut conn, &id, &today()).unwrap();
        let rows = task_rows_of(&conn, &id);
        assert_eq!(brief(&rows)[1], ("done", "Done"));
        assert_eq!(rows[1].status, Status::Done);
        crate::reopen_task(&mut conn, &id).unwrap();
        let rows = task_rows_of(&conn, &id);
        assert_eq!(brief(&rows)[2], ("reopened", "Reopened"));
        assert_eq!(rows[2].status, Status::Open);
    }

    #[test]
    fn a_repeating_task_reads_its_occurrence_and_skip_and_its_copy_adds_no_row() {
        let mut conn = migrated();
        let when = NewWhen {
            date: Some("2026-10-20".into()),
            time: None,
            local: today(),
        };
        let details = NewTaskDetails {
            repeat: Some(RepeatRule {
                freq: "day".into(),
                every: 1,
                days: None,
                mode: "fixed".into(),
            }),
            ..NewTaskDetails::default()
        };
        let id = create_task(&mut conn, "Water plants", None, Some(&when), Some(&details))
            .unwrap()
            .id;
        let done = complete_task(&mut conn, &id, &today()).unwrap();
        skip_task(&mut conn, &id, &today()).unwrap();
        let rows = task_rows_of(&conn, &id);
        assert_eq!(
            brief(&rows),
            [
                ("created", "Created"),
                ("done", "Done (occurrence of 20 Oct)"),
                ("skipped", "Skipped (Wed → Thu)"),
            ]
        );
        assert_eq!(rows[1].status, Status::Open);
        let copy = done.occurrence.expect("an occurrence copy").id;
        assert!(task_rows_of(&conn, &copy).is_empty());
    }

    fn new_sub(conn: &mut Connection, title: &str, parent: &str) -> String {
        let details = NewTaskDetails {
            parent_id: Some(parent.to_owned()),
            ..NewTaskDetails::default()
        };
        create_task(conn, title, None, None, Some(&details))
            .unwrap()
            .id
    }

    #[test]
    fn a_parents_history_says_which_sub_tasks_were_added_to_it() {
        let mut conn = migrated();
        let parent = new_task(&mut conn, "Trip");
        let other = new_task(&mut conn, "Chores");
        let a = new_sub(&mut conn, "Hotel", &parent);
        new_sub(&mut conn, "Flights", &parent);
        crate::reparent_task(&mut conn, &a, Some(&other), None, None).unwrap();
        // The page of all Activity keeps one row per event: the Sub-task's own.
        assert_eq!(
            brief(&task_rows_of(&conn, &parent)),
            [("created", "Created")]
        );
        let rows = TodoActivity
            .describe_history(&conn, &task_item(&parent))
            .unwrap();
        // Both were added to it, even though one moved on since; a deeper one is not its own.
        assert_eq!(
            brief(&rows),
            [
                ("created", "Created"),
                ("subtask_added", "Added sub-task Hotel"),
                ("subtask_added", "Added sub-task Flights"),
            ]
        );
        // The row is the Sub-task's creation: the same record as its own "Added sub-task to" row.
        let own = task_rows_of(&conn, &a);
        assert_eq!(rows[1].record, own[0].record);
    }

    #[test]
    fn the_added_sub_task_row_is_on_the_parent_only_when_its_history_is_asked_for() {
        use mnemora_core::activity::{Activity, Query};
        let mut conn = migrated();
        let parent = new_task(&mut conn, "Trip");
        new_sub(&mut conn, "Hotel", &parent);
        let activity = Activity::new(vec![Box::new(TodoActivity)]);
        let q = |item| Query {
            from: 0,
            to: i64::MAX,
            item,
            ..Query::default()
        };
        let added = |rows: &[Row]| rows.iter().filter(|r| r.kind == "subtask_added").count();
        // The page of everything: one row for the event, the Sub-task's own.
        let all = activity.rows(&conn, &q(None)).unwrap();
        assert_eq!(added(&all), 1);
        assert_eq!(
            all.iter().find(|r| r.kind == "subtask_added").unwrap().line,
            "Added sub-task to Trip"
        );
        // The parent's own History adds its side.
        let history = activity.rows(&conn, &q(Some(task_item(&parent)))).unwrap();
        assert_eq!(added(&history), 1);
        assert_eq!(
            history
                .iter()
                .find(|r| r.kind == "subtask_added")
                .unwrap()
                .line,
            "Added sub-task Hotel"
        );
    }

    #[test]
    fn a_sub_task_reads_added_to_its_parent_and_moves_read_under_and_out_of() {
        let mut conn = migrated();
        let parent = new_task(&mut conn, "Trip");
        let other = new_task(&mut conn, "Chores");
        let id = new_sub(&mut conn, "Book hotel", &parent);
        crate::reparent_task(&mut conn, &id, Some(&other), None, None).unwrap();
        crate::reparent_task(&mut conn, &id, None, None, None).unwrap();
        let rows = task_rows_of(&conn, &id);
        assert_eq!(
            brief(&rows),
            [
                ("subtask_added", "Added sub-task to Trip"),
                ("subtask_moved", "Moved under Chores"),
                ("subtask_moved", "Moved out of Chores"),
            ]
        );
    }

    #[test]
    fn a_cascade_is_one_row_on_the_parent_and_none_on_the_children() {
        let mut conn = migrated();
        let parent = new_task(&mut conn, "Trip");
        let a = new_sub(&mut conn, "Hotel", &parent);
        let b = new_sub(&mut conn, "Flights", &a);
        complete_task(&mut conn, &parent, &today()).unwrap();
        assert_eq!(
            brief(&task_rows_of(&conn, &parent)),
            [("created", "Created"), ("done", "Done with 2 sub-tasks")]
        );
        for child in [&a, &b] {
            let rows = task_rows_of(&conn, child);
            assert!(rows.iter().all(|r| r.kind != "done"), "{:?}", brief(&rows));
        }
        // A child ticked on its own still reads Done.
        let c = new_sub(&mut conn, "Pack", &parent);
        complete_task(&mut conn, &c, &today()).unwrap();
        assert_eq!(task_rows_of(&conn, &c).last().unwrap().kind, "done");
    }

    #[test]
    fn undoing_a_cascade_row_reopens_the_parent_and_what_it_took_along() {
        let mut conn = migrated();
        let parent = new_task(&mut conn, "Trip");
        let a = new_sub(&mut conn, "Hotel", &parent);
        let early = new_sub(&mut conn, "Visa", &parent);
        complete_task(&mut conn, &early, &today()).unwrap();
        complete_task(&mut conn, &parent, &today()).unwrap();
        let activity = mnemora_core::activity::Activity::new(vec![Box::new(TodoActivity)])
            .with_reverters(vec![Box::new(crate::undo::TodoReverter)]);
        let row = task_rows_of(&conn, &parent)
            .into_iter()
            .find(|r| r.kind == "done")
            .unwrap();
        assert!(activity.undoable(&row));
        activity.undo(&mut conn, &row.record).unwrap();
        let state = |id: &str| crate::repo::get(&conn, id).unwrap().unwrap().state;
        assert_eq!(state(&parent), TaskState::Open);
        assert_eq!(state(&a), TaskState::Open);
        assert_eq!(state(&early), TaskState::Done, "closed before the cascade");
    }

    #[test]
    fn undoing_an_added_sub_task_deletes_it_and_undoing_a_move_puts_the_parent_back() {
        let mut conn = migrated();
        let parent = new_task(&mut conn, "Trip");
        let other = new_task(&mut conn, "Chores");
        let id = new_sub(&mut conn, "Hotel", &parent);
        crate::reparent_task(&mut conn, &id, Some(&other), None, None).unwrap();
        let activity = mnemora_core::activity::Activity::new(vec![Box::new(TodoActivity)])
            .with_reverters(vec![Box::new(crate::undo::TodoReverter)]);
        let rows = task_rows_of(&conn, &id);
        activity.undo(&mut conn, &rows[1].record).unwrap();
        let back = crate::repo::get(&conn, &id).unwrap().unwrap();
        assert_eq!(back.parent_id.as_deref(), Some(parent.as_str()));
        activity.undo(&mut conn, &rows[0].record).unwrap();
        assert!(crate::repo::get(&conn, &id).unwrap().is_none());
    }

    #[test]
    fn a_deleted_task_keeps_its_rows_marked_deleted() {
        let mut conn = migrated();
        let id = new_task(&mut conn, "Gone");
        crate::delete_task(&mut conn, &id).unwrap();
        let rows = task_rows_of(&conn, &id);
        assert_eq!(brief(&rows)[1], ("deleted", "Deleted"));
        assert!(rows.iter().all(|r| r.status == Status::Deleted));
        restore_task(&mut conn, &id).unwrap();
        let rows = task_rows_of(&conn, &id);
        assert_eq!(brief(&rows)[2], ("restored", "Restored"));
        assert!(rows.iter().all(|r| r.status == Status::Open));
    }

    #[test]
    fn comments_are_rows_of_their_task_with_a_snippet() {
        let mut conn = migrated();
        let id = new_task(&mut conn, "Plan trip");
        let long = "word ".repeat(60);
        let comment = add_comment(&mut conn, &id, long.trim()).unwrap();
        edit_comment(&mut conn, &comment.id, "short now").unwrap();
        delete_comment(&mut conn, &comment.id).unwrap();
        let rows = task_rows_of(&conn, &id);
        assert_eq!(
            brief(&rows)[1..],
            [
                ("commented", "Commented"),
                ("comment_edited", "Comment edited"),
                ("comment_deleted", "Comment deleted"),
            ]
        );
        let snippet = rows[1].excerpt.as_deref().unwrap();
        assert!(snippet.chars().count() <= 120 && snippet.ends_with('…'));
        assert_eq!(rows[2].excerpt.as_deref(), Some("short now"));
        assert_eq!(rows[1].item, task_item(&id));

        let record = changelog::read_when(&conn, None, 0, i64::MAX)
            .unwrap()
            .into_iter()
            .find(|r| r.entity == COMMENT)
            .unwrap();
        assert_eq!(TodoActivity.item_of(&record), Some(task_item(&id)));
    }

    #[test]
    fn list_rows_read_creation_rename_emoji_and_deletion() {
        let mut conn = migrated();
        let list = create_list(&mut conn, "Work").unwrap();
        rename_list(&mut conn, &list.id, "Projects").unwrap();
        set_list_emoji(&mut conn, &list.id, Some("📁")).unwrap();
        delete_list(&mut conn, &list.id, &DeleteChoice::MoveToInbox).unwrap();
        let item = ItemRef {
            module: MODULE_ID.into(),
            entity: LIST_ITEM.into(),
            id: list.id,
        };
        let rows = rows_of(&conn, &item);
        assert_eq!(
            brief(&rows),
            [
                ("list_created", "Created"),
                ("list_renamed", "Renamed Work → Projects"),
                ("list_renamed", "Emoji set: 📁"),
                ("list_deleted", "Deleted"),
            ]
        );
        assert!(
            rows.iter()
                .all(|r| r.title == "Projects" && r.status == Status::Deleted)
        );
    }

    #[test]
    fn an_automatic_list_deletion_is_a_merge() {
        let mut conn = migrated();
        let list = create_list(&mut conn, "Dupe").unwrap();
        marked(Mark::AUTOMATIC, || {
            delete_list(&mut conn, &list.id, &DeleteChoice::MoveToInbox).unwrap();
        });
        let item = ItemRef {
            module: MODULE_ID.into(),
            entity: LIST_ITEM.into(),
            id: list.id,
        };
        let rows = rows_of(&conn, &item);
        assert_eq!(rows[1].kind, "list_merged");
        assert_eq!(rows[1].source, Some(Source::Automatic));
    }

    #[test]
    fn a_drag_is_one_hidden_reordered_row_and_the_apps_rebalance_is_none() {
        let mut conn = migrated();
        let a = new_task(&mut conn, "A");
        let _b = new_task(&mut conn, "B");
        let c = new_task(&mut conn, "C");
        reorder_task(&mut conn, &a, Some(&c), None, &[GroupKey::Plain], &today()).unwrap();
        let rows = task_rows_of(&conn, &a);
        assert_eq!(brief(&rows)[1], ("reordered", "Reordered"));
        assert!(
            TodoActivity
                .kinds()
                .iter()
                .any(|k| k.name == "reordered" && k.hidden)
        );

        let d = new_task(&mut conn, "D");
        marked(Mark::AUTOMATIC, || {
            reorder_task(&mut conn, &d, None, Some(&a), &[GroupKey::Plain], &today()).unwrap();
        });
        assert_eq!(brief(&task_rows_of(&conn, &d)), [("created", "Created")]);
    }

    #[test]
    fn a_back_filled_task_already_existed_when_it_was_created() {
        let mut conn = migrated();
        let id = new_task(&mut conn, "Old");
        conn.execute(
            "UPDATE change_log SET backfilled = 1, existed_at = 1000",
            [],
        )
        .unwrap();
        let rows = task_rows_of(&conn, &id);
        assert_eq!(
            (rows[0].line.as_str(), rows[0].existed, rows[0].at),
            ("Already existed", true, 1000)
        );
    }

    /// ADR 0021's speed budget: one page of 100 rows from a 10,000-record log in under 50 ms,
    /// computed on read. Debug builds are far slower, so it runs in release only:
    /// `cargo test -p mnemora-todo --release activity_page_budget`.
    #[test]
    #[cfg_attr(debug_assertions, ignore = "a speed budget: run with --release")]
    fn activity_page_budget() {
        use std::time::Instant;

        use mnemora_core::activity::{Activity, Query};

        let mut conn = migrated();
        for n in 0..2_000 {
            let id = new_task(&mut conn, &format!("Task {n}"));
            crate::set_priority(&mut conn, &id, 1).unwrap();
            crate::set_priority(&mut conn, &id, 2).unwrap();
            complete_task(&mut conn, &id, &today()).unwrap();
            crate::reopen_task(&mut conn, &id).unwrap();
        }
        let records: i64 = conn
            .query_row("SELECT COUNT(*) FROM change_log", [], |r| r.get(0))
            .unwrap();
        assert_eq!(records, 10_000);
        // One record a second, so the newest 100 are a window of 100 seconds.
        conn.execute("UPDATE change_log SET at = seq * 1000", [])
            .unwrap();
        let newest: i64 = conn
            .query_row("SELECT MAX(at) FROM change_log", [], |r| r.get(0))
            .unwrap();
        let activity = Activity::new(vec![Box::new(TodoActivity)]);

        let page = Query {
            from: newest - 99_000,
            to: newest + 1,
            ..Query::default()
        };
        let started = Instant::now();
        let rows = activity.rows(&conn, &page).unwrap();
        let took = started.elapsed();
        eprintln!(
            "page of {} rows from {records} records: {took:?}",
            rows.len()
        );
        assert_eq!(rows.len(), 100);
        assert!(took.as_millis() < 50, "a page took {took:?}");

        let all = Query {
            from: 0,
            to: newest + 1,
            ..Query::default()
        };
        let started = Instant::now();
        let rows = activity.rows(&conn, &all).unwrap();
        eprintln!("whole log, {} rows: {:?}", rows.len(), started.elapsed());
    }
}
