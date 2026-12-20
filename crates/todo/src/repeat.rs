//! Repeating Tasks: completing one records the occurrence as a done copy and moves the same Task
//! to its next date; reopening the latest occurrence rewinds the Task; skipping moves it on and
//! records no occurrence (only a `tick` marked skipped). Also the Done view, which lists those
//! copies with everything else done. Task text must never reach a log line.

use mnemora_core::changelog::ChangeOp;
use mnemora_core::error::AppResult;
use mnemora_core::util::now_ms;
use rusqlite::Connection;
use serde::Serialize;
use specta::Type;
use uuid::Uuid;

use crate::comment_service;
use crate::error::TodoError;
use crate::recurrence::Rule;
use crate::service::{record, record_at, record_skip};
use crate::task::{Task, TaskState};
use crate::when::{DAY_MS, LocalNow, add_days, epoch_day, validate_date};
use crate::{comment_repo, repo, subtask};

/// What ticking a Task did.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Completion {
    /// The Task: done, or for a repeating one still open on its next date.
    pub task: Task,
    /// For a repeating Task, the done copy that records this occurrence. Reopening it (the
    /// latest occurrence) is the Undo.
    pub occurrence: Option<Task>,
    /// How many open Sub-tasks were ticked along with it (ADR 0029).
    pub cascaded: u32,
}

/// The Tasks done on one day of Done.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct DoneDay {
    /// The device's day, `YYYY-MM-DD`.
    pub date: String,
    /// Newest first.
    pub tasks: Vec<Task>,
}

/// One page of Done: whole days, newest first.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct DoneView {
    /// The days of this page.
    pub days: Vec<DoneDay>,
    /// Hand it back as the cursor for the next page; none when this was the last.
    pub next_cursor: Option<String>,
}

/// The most days one page of Done holds.
const MAX_PAGE_DAYS: u32 = 60;

/// Namespace of the `UUIDv5` ids of occurrence copies. It was generated once and must never
/// change: every device derives the same occurrence id from it, and changing it would give each
/// completion a second id next to the ones already stored and synced.
const OCCURRENCE_NAMESPACE: Uuid = Uuid::from_u128(0x98e7_3eb4_587f_441e_9d52_017d_09da_c720);

/// The id of the occurrence copy of `task_id` due on `due` (`YYYY-MM-DD`): the same on every
/// device and in every database, so completing the same occurrence twice, or on two devices,
/// is one record.
pub fn occurrence_id(task_id: &str, due: &str) -> String {
    Uuid::new_v5(&OCCURRENCE_NAMESPACE, format!("{task_id}|{due}").as_bytes()).to_string()
}

/// A Task's Repeat, or none. A stored rule that no longer checks is the app's fault.
pub(crate) fn rule_of(task: &Task) -> AppResult<Option<Rule>> {
    let (Some(freq), Some(every), Some(mode)) =
        (&task.repeat_freq, task.repeat_every, &task.repeat_mode)
    else {
        return Ok(None);
    };
    let wire = crate::recurrence::RepeatRule {
        freq: freq.clone(),
        every,
        days: task.repeat_days,
        mode: mode.clone(),
    };
    wire.check().map(Some).map_err(|e| {
        mnemora_core::error::AppError::new(
            mnemora_core::error::ErrorCode::Internal,
            "Stored Task data is unreadable",
        )
        .with_details(e)
    })
}

/// The Checklist lines of some notes with every ticked item unticked (`- [x]`, `* [X]`, nested
/// ones too), so the next occurrence starts fresh.
pub fn reset_checklist(notes: &str) -> String {
    notes
        .split_inclusive('\n')
        .map(|line| {
            let body = line.trim_start();
            let indent = line.len() - body.len();
            let ticked = body.len() >= 5
                && matches!(body.as_bytes()[0], b'-' | b'*' | b'+')
                && body[1..].starts_with(" [")
                && matches!(body.as_bytes()[3], b'x' | b'X')
                && body.as_bytes()[4] == b']';
            if ticked {
                format!("{}{} [ ]{}", &line[..indent], &body[..1], &body[5..])
            } else {
                line.to_owned()
            }
        })
        .collect()
}

/// Ticks a repeating Task: records this occurrence as a done copy that takes the Task's Comments,
/// then moves the Task to its next date with its Checklist reset. The time is kept.
pub(crate) fn complete(
    conn: &Connection,
    mut task: Task,
    rule: Rule,
    local: &LocalNow,
) -> AppResult<Completion> {
    let due = task.due_date.clone().unwrap_or_else(|| local.today.clone());
    let next = rule.next_due(&due, &local.today)?;
    let now = subtask::cascade_stamp(conn, &task.id, now_ms())?;
    // Ticking the parent ticks its open Sub-tasks first, so the done copy records them ticked.
    let cascaded = subtask::close_open_descendants(conn, &task.id, TaskState::Done, now)?;
    let occurrence = Task {
        id: occurrence_id(&task.id, &due),
        list_id: task.list_id.clone(),
        title: task.title.clone(),
        notes: task.notes.clone(),
        due_date: task.due_date.clone(),
        due_time: task.due_time.clone(),
        repeat_freq: None,
        repeat_every: None,
        repeat_days: None,
        repeat_mode: None,
        priority: task.priority,
        state: TaskState::Done,
        closed_at: Some(now),
        repeat_of: Some(task.id.clone()),
        understood: None,
        sort_key: task.sort_key.clone(),
        created_at: now,
        updated_at: now,
        comment_count: 0,
        parent_id: None,
        collapsed: false,
        depth: 0,
        child_done: 0,
        child_total: 0,
        parent_title: None,
    };
    // Completing a reopened occurrence again finds its row (deleted) and brings it back.
    let reused = repo::upsert_occurrence(conn, &occurrence)?;
    let mut occurrence = repo::get(conn, &occurrence.id)?.unwrap_or(occurrence);
    record(
        conn,
        &occurrence,
        if reused {
            ChangeOp::Restore
        } else {
            ChangeOp::Create
        },
    )?;
    move_comments(conn, &task.id, &occurrence.id, now)?;
    occurrence.comment_count = repo::count_comments(conn, &occurrence.id)?;
    task.comment_count = 0;
    task.notes = reset_checklist(&task.notes);
    task.due_date = Some(next);
    task.updated_at = now;
    repo::update_notes_and_due(conn, &task)?;
    record(conn, &task, ChangeOp::Tick)?;
    // The next occurrence starts with every Sub-task open; the done copy keeps copies of them.
    subtask::roll_below(conn, &task, &occurrence, &due, now)?;
    task.child_done = 0;
    Ok(Completion {
        task,
        occurrence: Some(occurrence),
        cascaded,
    })
}

/// Reopens an occurrence copy: only the latest one, and only while its Task is still open. The
/// Task goes back to that occurrence's date and time, takes the Comments back and gets its
/// Checklist ticks back unless the notes were edited since. The copy is deleted.
pub(crate) fn rewind(conn: &Connection, occurrence: Task, parent_id: &str) -> AppResult<Task> {
    let Some(mut task) = repo::get(conn, parent_id)? else {
        return Err(TodoError::Validation(
            "This Task was deleted, so its past occurrences can't be reopened",
        )
        .into());
    };
    let latest = repo::latest_occurrence(conn, parent_id)?;
    if latest.as_ref().map(|t| &t.id) != Some(&occurrence.id) {
        return Err(TodoError::Validation("Only the latest occurrence can be reopened").into());
    }
    if task.state != TaskState::Open {
        return Err(TodoError::Validation(
            "This Task has changed since, so the occurrence can't be reopened",
        )
        .into());
    }
    let now = now_ms();
    move_comments(conn, &occurrence.id, &task.id, now)?;
    task.comment_count = repo::count_comments(conn, &task.id)?;
    if task.notes == reset_checklist(&occurrence.notes) {
        task.notes.clone_from(&occurrence.notes);
    }
    task.due_date.clone_from(&occurrence.due_date);
    task.due_time.clone_from(&occurrence.due_time);
    task.updated_at = now;
    repo::update_notes_and_due(conn, &task)?;
    record(conn, &task, ChangeOp::Tick)?;
    subtask::unroll_below(conn, &occurrence, now)?;
    repo::set_deleted(conn, &occurrence.id, Some(now), now)?;
    record_at(conn, &occurrence, ChangeOp::Delete, Some(now))?;
    Ok(task)
}

/// Hands Comments to another Task, stamps them and records each move with its full state.
fn move_comments(conn: &Connection, from: &str, to: &str, now: i64) -> AppResult<()> {
    for id in repo::move_comments(conn, from, to, now)? {
        if let Some((comment, deleted_at)) = comment_repo::get_any(conn, &id)? {
            comment_service::record(conn, &comment, ChangeOp::Move, deleted_at)?;
        }
    }
    Ok(())
}

/// Moves a repeating Task to its next date without recording anything done: "Skip to ‹date›".
/// The Checklist keeps its ticks (a v1 decision: only completing resets it).
/// The change log gets a `tick` marked `skipped` (not an occurrence copy), see `record_skip`.
pub fn skip_task(conn: &mut Connection, id: &str, local: &LocalNow) -> AppResult<Task> {
    local.check()?;
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut task = repo::get(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
    if task.state != TaskState::Open {
        return Err(TodoError::Validation("That Task is already closed").into());
    }
    let Some(rule) = rule_of(&task)? else {
        return Err(TodoError::Validation("Only a repeating Task can be skipped").into());
    };
    let due = task.due_date.clone().unwrap_or_else(|| local.today.clone());
    task.due_date = Some(rule.next_due(&due, &local.today)?);
    task.updated_at = now_ms();
    repo::update_when(&tx, &task)?;
    record_skip(&tx, &task)?;
    // Not this time: the Sub-tasks start fresh on the next date, as when completing.
    subtask::reset_below(&tx, id, task.updated_at)?;
    tx.commit()?;
    Ok(task)
}

/// The device's day of a UTC instant, `YYYY-MM-DD`.
fn local_day(ms: i64, offset_min: i32) -> Option<String> {
    add_days(
        "1970-01-01",
        (ms + i64::from(offset_min) * 60_000).div_euclid(DAY_MS),
    )
}

/// One page of Done: up to `days` days that have Tasks done, newest first, strictly before the
/// `before` day when given. Won't do is not listed yet. `local` carries the device's offset, which
/// decides what day a closing time falls on.
pub fn done(
    conn: &Connection,
    before: Option<&str>,
    days: u32,
    local: &LocalNow,
) -> AppResult<DoneView> {
    local.check()?;
    before.map(validate_date).transpose()?;
    let days = days.clamp(1, MAX_PAGE_DAYS);
    let mut found = repo::done_days(conn, before, local.offset_min, days + 1)?;
    let more = found.len() > days as usize;
    found.truncate(days as usize);
    let (Some(newest), Some(oldest)) = (found.first(), found.last()) else {
        return Ok(DoneView {
            days: Vec::new(),
            next_cursor: None,
        });
    };
    let shift = i64::from(local.offset_min) * 60_000;
    let start =
        epoch_day(oldest).ok_or(TodoError::Validation("Not a valid date"))? * DAY_MS - shift;
    let end =
        (epoch_day(newest).ok_or(TodoError::Validation("Not a valid date"))? + 1) * DAY_MS - shift;
    let mut groups: Vec<DoneDay> = Vec::new();
    for task in repo::done_between_newest_first(conn, start, end)? {
        let Some(date) = task
            .closed_at
            .and_then(|ms| local_day(ms, local.offset_min))
        else {
            continue;
        };
        match groups.last_mut() {
            Some(g) if g.date == date => g.tasks.push(task),
            _ => groups.push(DoneDay {
                date,
                tasks: vec![task],
            }),
        }
    }
    Ok(DoneView {
        next_cursor: more.then(|| oldest.clone()),
        days: groups,
    })
}

#[cfg(test)]
mod tests {
    use super::{occurrence_id, reset_checklist};

    #[test]
    fn ticked_checklist_items_are_unticked_and_the_rest_is_left_alone() {
        let notes =
            "Buy:\n- [x] milk\n- [ ] eggs\n  * [X] nested\n+ [x]\nplain - [x] text\n-[x] no space";
        assert_eq!(
            reset_checklist(notes),
            "Buy:\n- [ ] milk\n- [ ] eggs\n  * [ ] nested\n+ [ ]\nplain - [x] text\n-[x] no space"
        );
        assert_eq!(reset_checklist(""), "");
        assert_eq!(
            reset_checklist("- [x] a\r\n- [x] b\r\n"),
            "- [ ] a\r\n- [ ] b\r\n"
        );
    }

    #[test]
    fn an_occurrence_id_depends_only_on_the_task_and_the_due_date() {
        let task = "0190a2c4-7b1e-7c3a-8d55-1f2e3d4c5b6a";
        let id = occurrence_id(task, "2026-10-21");
        assert_eq!(id, occurrence_id(task, "2026-10-21"));
        assert_ne!(id, occurrence_id(task, "2026-10-22"));
        assert_ne!(id, occurrence_id("other", "2026-10-21"));
    }

    #[test]
    fn the_namespace_never_changes() {
        // Pinned: another namespace would give every device new ids for stored occurrences.
        assert_eq!(
            occurrence_id("task", "2026-10-21"),
            "af39dd36-4c85-5afb-8493-cb04929d1950"
        );
    }
}
