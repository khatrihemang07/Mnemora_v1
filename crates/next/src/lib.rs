//! Acting on a Reflection's Next item (ADR 0028). Applying a Proposal or doing a fixed action, and
//! marking the item handled, are one transaction: a split into three Tasks is all or nothing, and
//! so is taking it back. The handled row keeps the change-log records the action made, so Undo
//! reverses exactly those through the Undo engine, whatever else changed the Task since.
//!
//! The rules live here, not in the screen or the command: the command only opens the database.

use mnemora_ai::{
    Handled, HandledAction, HandledDid, HandledTarget, Origin, Proposal, ReflectionKind,
    TargetKind, TaskChange, get_reflection, handle_next, handled_next, handled_next_keys,
    normalise_next_key, proposal_is_sound, undismiss_next,
};
use mnemora_core::activity::{Activity, UndoResult};
use mnemora_core::changelog::{self, Logged, Source};
use mnemora_core::db::{Connection, Scope, physical_now};
use mnemora_core::error::{AppError, AppResult, ErrorCode};
use mnemora_core::local_time::{days_after, is_day, is_time, short_day};
use mnemora_core::util::new_id;
use mnemora_todo::{LocalNow, NewWhen, Task, TaskState};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Which Reflection (or So far) a Next item is in: what the change is marked with.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
pub struct NextRef {
    /// A kept Reflection, or a So far with the time it was written as of.
    pub origin: Origin,
    /// For a So far (which is not kept): the item's Proposal, as the screen holds it. A kept
    /// Reflection's own Proposal is read from the Reflection and this is ignored.
    pub proposal: Option<Proposal>,
}

/// What the person did with the item.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NextAct {
    /// Apply the item's Proposal.
    Proposal,
    /// Mark the item's Task done.
    Done {
        /// The Task.
        task_id: String,
    },
    /// Give the item's Task another Due date.
    Reschedule {
        /// The Task.
        task_id: String,
        /// The new Due date, `YYYY-MM-DD`.
        date: String,
    },
    /// Mark the item's Task Won't do.
    WontDo {
        /// The Task.
        task_id: String,
    },
    /// Say it was already done; nothing is written.
    AlreadyDone,
    /// A Task was made from it (Quick add); handle the item with that Task.
    MakeTask {
        /// The new Task.
        task_id: String,
    },
    /// An Entry answers it (saved by the Journal); handle the item with that Entry.
    Reply {
        /// The new Entry.
        entry_id: String,
    },
    /// A Conversation was started from it.
    Ask {
        /// The Conversation.
        conversation_id: String,
    },
}

/// What acting did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Acted {
    /// A line for the toast.
    pub summary: String,
    /// How the item stands now: what its handled line shows.
    pub handled: Handled,
}

fn refused(message: &str) -> AppError {
    AppError::new(ErrorCode::Validation, message)
}

/// The Reflection (or So far) the item is in, checked: a real day, and a time for a So far.
fn origin_of(from: &NextRef) -> AppResult<(ReflectionKind, &str)> {
    match &from.origin {
        Origin::Reflection { period, start } if is_day(start) => Ok((*period, start)),
        Origin::SoFar {
            period,
            start,
            at: Some(at),
        } if is_day(start) && is_time(at) => Ok((*period, start)),
        Origin::SoFar { .. } | Origin::Reflection { .. } => {
            Err(refused("That is not a real period."))
        }
        Origin::Run { .. } => Err(refused("A Next item is in a Reflection.")),
    }
}

/// The Proposal of the item `key`: read from the kept Reflection, or the one a So far sent.
fn proposal_of(conn: &Connection, key: &str, from: &NextRef) -> AppResult<Proposal> {
    let (period, start) = origin_of(from)?;
    let proposal = match from.origin {
        Origin::SoFar { .. } => from.proposal.clone(),
        _ => get_reflection(conn, period, start)?
            .and_then(|r| r.next.into_iter().find(|i| i.key == key))
            .and_then(|i| i.proposal),
    };
    proposal
        .filter(proposal_is_sound)
        .ok_or_else(|| refused("That item has no Proposal."))
}

/// An open Task of now (one that exists, is not deleted), or why it cannot be changed.
fn open_task(conn: &Connection, id: &str) -> AppResult<Task> {
    let task = mnemora_todo::task(conn, id)?;
    if task.state == TaskState::Open {
        Ok(task)
    } else {
        Err(refused("That Task is not open any more."))
    }
}

/// The id of the List a Proposal names; none for the Inbox. A List that is not there is refused,
/// never swapped for the Inbox.
fn list_of(conn: &Connection, name: &str) -> AppResult<Option<String>> {
    match mnemora_todo::list_named(conn, name)? {
        Some(id) => Ok(Some(id)),
        None if name.trim().eq_ignore_ascii_case("inbox") => Ok(None),
        None => Err(refused(&format!(
            "There is no List called {}.",
            name.trim()
        ))),
    }
}

/// A day as the handled line keeps it: the weekday within the coming week, else `Fri 18 Dec`.
/// Today and tomorrow are not named, they would be wrong tomorrow.
pub fn day_phrase(date: &str, today: &str) -> String {
    let named = short_day(date).unwrap_or_else(|| date.to_owned());
    match days_after(today, date) {
        Some(0..7) => named.split(' ').next().unwrap_or(&named).to_owned(),
        _ => named,
    }
}

/// The toast after a reschedule names the day in full, as the rest of the app does.
fn reschedule_summary(date: &str) -> String {
    format!(
        "Rescheduled to {}",
        short_day(date).unwrap_or_else(|| date.to_owned())
    )
}

/// What applying a Proposal did.
struct Applied {
    summary: String,
    /// The handled line, `Rescheduled to Fri`.
    phrase: String,
    /// Every Task it made or changed.
    tasks: Vec<String>,
}

fn applied(summary: &str, phrase: String, tasks: Vec<String>) -> Applied {
    Applied {
        summary: summary.to_owned(),
        phrase,
        tasks,
    }
}

fn apply_proposal(
    conn: &mut Connection,
    proposal: &Proposal,
    local: &LocalNow,
) -> AppResult<Applied> {
    match proposal {
        Proposal::NewTasks { tasks } => {
            let mut ids = Vec::new();
            for new in tasks {
                let list = match new.list.as_deref() {
                    Some(name) => list_of(conn, name)?,
                    None => None,
                };
                // A Due date that has passed since the Proposal was made is left off.
                let when = new
                    .due_date
                    .as_deref()
                    .filter(|d| *d >= local.today.as_str())
                    .map(|date| NewWhen {
                        date: Some(date.to_owned()),
                        time: None,
                        local: local.clone(),
                    });
                let made = mnemora_todo::create_task(
                    conn,
                    &new.title,
                    list.as_deref(),
                    when.as_ref(),
                    None,
                )?;
                ids.push(made.id);
            }
            let summary = if ids.len() == 1 {
                "Made a Task".to_owned()
            } else {
                format!("Made {} Tasks", ids.len())
            };
            Ok(applied(&summary, summary.clone(), ids))
        }
        Proposal::Done { task_id } => {
            open_task(conn, task_id)?;
            mnemora_todo::complete_task(conn, task_id, local)?;
            let summary = "Marked done";
            Ok(applied(summary, summary.to_owned(), vec![task_id.clone()]))
        }
        Proposal::ChangeTask { task_id, change } => {
            open_task(conn, task_id)?;
            let (summary, phrase) = match change {
                TaskChange::Reschedule { date } => {
                    mnemora_todo::reschedule_to(conn, task_id, date, local)?;
                    (
                        reschedule_summary(date),
                        format!("Rescheduled to {}", day_phrase(date, &local.today)),
                    )
                }
                TaskChange::WontDo => {
                    mnemora_todo::wont_do(conn, task_id, local)?;
                    (
                        "Marked Won\u{2019}t do".to_owned(),
                        "Marked Won\u{2019}t do".to_owned(),
                    )
                }
                TaskChange::Move { list } => {
                    let to = list_of(conn, list)?;
                    mnemora_todo::move_task(conn, task_id, to.as_deref())?;
                    ("Moved".to_owned(), format!("Moved to {list}"))
                }
                TaskChange::AddStep { text } => {
                    mnemora_todo::add_checklist_step(conn, task_id, text, &new_id())?;
                    ("Added a step".to_owned(), "Added a step".to_owned())
                }
            };
            Ok(applied(&summary, phrase, vec![task_id.clone()]))
        }
        // The screen opens a Reply with the question; there is nothing to apply.
        Proposal::JournalPrompt { .. } => {
            Err(refused("A journal prompt is answered with a Reply."))
        }
    }
}

/// The targets of a handling: the Tasks it made or changed, each with the records the work wrote
/// to it. A record of something else (the next copy of a repeating Task) goes with the first.
fn targets_of(tasks: &[String], records: Vec<Logged>) -> Vec<HandledTarget> {
    let mut targets: Vec<HandledTarget> = tasks
        .iter()
        .map(|id| HandledTarget::new(TargetKind::Task, id))
        .collect();
    for logged in records {
        let at = targets
            .iter()
            .position(|t| t.id == logged.entity_id)
            .unwrap_or(0);
        if let Some(target) = targets.get_mut(at) {
            target.records.push(logged.record);
        }
    }
    targets
}

/// The one record that made `id` (its creation), as a target of `kind`.
fn made_target(
    conn: &Connection,
    kind: TargetKind,
    entity: &str,
    id: &str,
) -> AppResult<HandledTarget> {
    let record = changelog::created(conn, entity, id)?
        .ok_or_else(|| AppError::new(ErrorCode::NotFound, "That is not there any more."))?;
    let mut target = HandledTarget::new(kind, id);
    target.records.push(record);
    Ok(target)
}

/// What the fixed action wrote, and what to say about it.
struct Done {
    action: HandledAction,
    summary: String,
    phrase: Option<String>,
    targets: Vec<HandledTarget>,
}

fn written(
    action: HandledAction,
    summary: &str,
    phrase: Option<String>,
    tasks: &[String],
    conn: &Connection,
    mark: i64,
) -> AppResult<Done> {
    Ok(Done {
        action,
        summary: summary.to_owned(),
        phrase,
        targets: targets_of(tasks, changelog::made_since(conn, mark)?),
    })
}

/// A fixed action on an open Task: `work` changes it, marked as from Next.
fn task_change<T>(
    conn: &mut Connection,
    (origin, mark): (&str, i64),
    (action, summary, phrase): (HandledAction, &str, Option<String>),
    task_id: &str,
    work: impl FnOnce(&mut Connection) -> AppResult<T>,
) -> AppResult<Done> {
    open_task(conn, task_id)?;
    changelog::marked_by(Source::Next, origin, || work(conn))?;
    written(action, summary, phrase, &[task_id.to_owned()], conn, mark)
}

fn act_in(
    conn: &mut Connection,
    key: &str,
    from: &NextRef,
    act: &NextAct,
    local: &LocalNow,
) -> AppResult<Done> {
    origin_of(from)?;
    let origin = from.origin.format();
    let mark = changelog::mark(conn)?;
    match act {
        NextAct::Proposal => {
            let proposal = proposal_of(conn, key, from)?;
            // The same change the app makes, logged as made by the AI.
            let did = changelog::marked_by(Source::Ai, &origin, || {
                apply_proposal(conn, &proposal, local)
            })?;
            written(
                HandledAction::Proposal,
                &did.summary,
                Some(did.phrase),
                &did.tasks,
                conn,
                mark,
            )
        }
        NextAct::Done { task_id } => task_change(
            conn,
            (&origin, mark),
            (HandledAction::Done, "Done", None),
            task_id,
            |conn| mnemora_todo::complete_task(conn, task_id, local),
        ),
        NextAct::WontDo { task_id } => task_change(
            conn,
            (&origin, mark),
            (HandledAction::WontDo, "Marked Won\u{2019}t do", None),
            task_id,
            |conn| mnemora_todo::wont_do(conn, task_id, local),
        ),
        NextAct::Reschedule { task_id, date } => task_change(
            conn,
            (&origin, mark),
            (
                HandledAction::Reschedule,
                &reschedule_summary(date),
                Some(format!("Rescheduled to {}", day_phrase(date, &local.today))),
            ),
            task_id,
            |conn| mnemora_todo::reschedule_to(conn, task_id, date, local),
        ),
        NextAct::AlreadyDone => Ok(Done {
            action: HandledAction::AlreadyDone,
            summary: "Marked as already done".to_owned(),
            phrase: None,
            targets: Vec::new(),
        }),
        NextAct::MakeTask { task_id } => {
            mnemora_todo::task(conn, task_id)?;
            Ok(Done {
                action: HandledAction::MakeTask,
                summary: "Made a Task".to_owned(),
                phrase: None,
                targets: vec![made_target(conn, TargetKind::Task, "todo_task", task_id)?],
            })
        }
        NextAct::Reply { entry_id } => Ok(Done {
            action: HandledAction::Reply,
            summary: "Saved to today".to_owned(),
            phrase: None,
            targets: vec![made_target(
                conn,
                TargetKind::Entry,
                "journal_entry",
                entry_id,
            )?],
        }),
        NextAct::Ask { conversation_id } => {
            if conversation_id.trim().is_empty() {
                return Err(refused("There is no Conversation."));
            }
            Ok(Done {
                action: HandledAction::Ask,
                summary: "Asked".to_owned(),
                phrase: None,
                targets: vec![HandledTarget::new(
                    TargetKind::Conversation,
                    conversation_id,
                )],
            })
        }
    }
}

/// Acts on the item `key`: makes the change (when there is one) and marks the item handled, in one
/// transaction. A Proposal is applied as the AI; a fixed action is marked as from Next.
pub fn act(
    conn: &mut Connection,
    key: &str,
    from: &NextRef,
    act: &NextAct,
    local: &LocalNow,
) -> AppResult<Acted> {
    local.check().map_err(|e| refused(&e.to_string()))?;
    let key = normalise_next_key(key);
    let mut scope = Scope::begin(conn)?;
    let done = act_in(&mut scope, key, from, act, local)?;
    let now = physical_now(&scope);
    let handled = Handled {
        action: done.action,
        targets: done.targets,
        detail: done.phrase,
        on: local.today.clone(),
    };
    handle_next(
        &scope,
        key,
        &local.today,
        HandledDid {
            action: handled.action,
            targets: &handled.targets,
            detail: handled.detail.as_deref(),
        },
        now,
    )?;
    scope.commit()?;
    Ok(Acted {
        summary: done.summary,
        handled,
    })
}

/// Takes a handling back: reverses, through the Undo engine, exactly the records the action made
/// (newest first, those the person already undid skipped), and shows the item as it was again, in
/// one transaction. A handling kept before its records were noted only shows the item again.
pub fn undo(conn: &mut Connection, activity: &Activity, key: &str) -> AppResult<Vec<UndoResult>> {
    let key = normalise_next_key(key);
    let mut scope = Scope::begin(conn)?;
    let handled = handled_next(&scope, key)?
        .ok_or_else(|| AppError::new(ErrorCode::NotFound, "That item was not handled."))?;
    let records: Vec<_> = handled
        .targets
        .iter()
        .flat_map(|t| t.records.iter().cloned())
        .collect();
    let already: Vec<_> = activity
        .undone(&scope, &records)?
        .into_iter()
        .map(|u| u.record)
        .collect();
    let mut results = Vec::new();
    for record in records.iter().rev().filter(|r| !already.contains(r)) {
        match activity.undo(&mut scope, record) {
            Ok(result) => results.push(result),
            // Nothing left to put back, or the record is gone: the handling still comes off.
            Err(e) if matches!(e.code, ErrorCode::Validation | ErrorCode::NotFound) => {}
            Err(e) => return Err(e),
        }
    }
    let now = physical_now(&scope);
    undismiss_next(&scope, key, now)?;
    scope.commit()?;
    Ok(results)
}

/// Called after an Undo from Activity: an item whose every record is now undone is shown as it
/// was again. Handled-ness follows what stands, so Home never says "Added a step" for a step
/// that was taken out elsewhere. Redo does not hand the item back (the person can act again).
/// The key is shared by every Reflection naming the same Task or Entry: that is one thing to act
/// on, so it is one handling.
pub fn release_undone(conn: &mut Connection, activity: &Activity) -> AppResult<()> {
    let scope = Scope::begin(conn)?;
    for (key, handled) in handled_next_keys(&scope)? {
        let records: Vec<_> = handled
            .targets
            .iter()
            .flat_map(|t| t.records.iter().cloned())
            .collect();
        if records.is_empty() {
            continue;
        }
        if activity.undone(&scope, &records)?.len() == records.len() {
            undismiss_next(&scope, &key, physical_now(&scope))?;
        }
    }
    Ok(scope.commit()?)
}
