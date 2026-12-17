//! What the person does with a Reflection's Next item: apply its Proposal (a tap, never the
//! Reflection itself), and mark the item handled or take that back. The rules live in
//! `mnemora-ai` and the Modules; the writes go through the Modules' own services, marked as the
//! AI with the Reflection (or So far) that suggested them.

use mnemora_ai::{
    HandledAction, HandledDid, HandledTarget, Proposal, ReflectionKind, TaskChange,
    proposal_is_sound,
};
use mnemora_core::changelog::{self, Source};
use mnemora_core::db::{Connection, physical_now};
use mnemora_core::error::{AppError, ErrorCode};
use mnemora_core::local_time::is_day;
use mnemora_core::util::new_id;
use mnemora_todo::{LocalNow, NewWhen, TaskState};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::state::{AppState, lock};

/// Which Reflection a Next item is in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
pub struct NextRef {
    /// The span.
    pub kind: ReflectionKind,
    /// Its first day, `YYYY-MM-DD`.
    pub start_date: String,
    /// For a So far (which is not kept): the local time it was written as of, `HH:MM`.
    pub so_far_at: Option<String>,
    /// For a So far: the item's Proposal, as the screen holds it. A kept Reflection's own
    /// Proposal is read from the Reflection and this is ignored.
    pub proposal: Option<Proposal>,
}

/// What applying a Proposal did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Applied {
    /// A line saying what was done, for the toast.
    pub summary: String,
    /// What it made or changed, for the handled line (the first Task of several).
    pub target: Option<HandledTarget>,
    /// Every Task it made or changed.
    pub task_ids: Vec<String>,
    /// A few words for the handled line, such as the new Due date of a Reschedule.
    pub detail: Option<String>,
}

fn refused(message: &str) -> AppError {
    AppError::new(ErrorCode::Validation, message)
}

fn is_time(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 5
        && b[2] == b':'
        && b[..2].iter().chain(&b[3..]).all(u8::is_ascii_digit)
        && text[..2].parse::<u32>().is_ok_and(|h| h < 24)
        && text[3..].parse::<u32>().is_ok_and(|m| m < 60)
}

/// The origin an applied Proposal carries in the change log (stored after `ai:` in the source
/// column): the Reflection, or the So far with the time it was written as of.
fn origin_of(reflection: &NextRef) -> Result<String, AppError> {
    let (kind, start) = (reflection.kind.as_str(), &reflection.start_date);
    if !is_day(start) {
        return Err(refused("That is not a real period."));
    }
    match reflection.so_far_at.as_deref() {
        None => Ok(changelog::reflection_origin(kind, start)),
        Some(at) if is_time(at) => Ok(changelog::so_far_origin(kind, start, at)),
        Some(_) => Err(refused("That is not a time of day.")),
    }
}

/// The Proposal of the item `key`: read from the kept Reflection, or the one a So far sent.
fn proposal_of(conn: &Connection, key: &str, reflection: &NextRef) -> Result<Proposal, AppError> {
    let proposal = if reflection.so_far_at.is_some() {
        reflection.proposal.clone()
    } else {
        mnemora_ai::get_reflection(conn, reflection.kind, &reflection.start_date)?
            .and_then(|r| r.next.into_iter().find(|i| i.key == key))
            .and_then(|i| i.proposal)
    };
    proposal
        .filter(proposal_is_sound)
        .ok_or_else(|| refused("That item has no Proposal."))
}

/// An open Task, or why it cannot be changed.
fn open_task(conn: &Connection, id: &str) -> Result<mnemora_todo::Task, AppError> {
    let task = mnemora_todo::task(conn, id)?;
    if task.state == TaskState::Open {
        Ok(task)
    } else {
        Err(refused("That Task is not open any more."))
    }
}

fn task_target(id: &str) -> HandledTarget {
    HandledTarget {
        kind: "task".to_owned(),
        id: id.to_owned(),
    }
}

fn apply_in(
    conn: &mut Connection,
    proposal: &Proposal,
    local: &LocalNow,
) -> Result<Applied, AppError> {
    match proposal {
        Proposal::NewTasks { tasks } => {
            let mut ids = Vec::new();
            for new in tasks {
                let list = match new.list.as_deref() {
                    Some(name) => mnemora_todo::list_named(conn, name)?,
                    None => None,
                };
                // A Due date already past is left off rather than refused.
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
            Ok(Applied {
                summary,
                target: ids.first().map(|id| task_target(id)),
                task_ids: ids,
                detail: None,
            })
        }
        Proposal::Done { task_id } => {
            open_task(conn, task_id)?;
            mnemora_todo::complete_task(conn, task_id, local)?;
            Ok(Applied {
                summary: "Marked done".to_owned(),
                target: Some(task_target(task_id)),
                task_ids: vec![task_id.clone()],
                detail: None,
            })
        }
        Proposal::ChangeTask { task_id, change } => {
            open_task(conn, task_id)?;
            let mut detail = None;
            let summary = match change {
                TaskChange::Reschedule { date } => {
                    mnemora_todo::reschedule_to(conn, task_id, date, local)?;
                    detail = Some(date.clone());
                    "Rescheduled"
                }
                TaskChange::WontDo => {
                    mnemora_todo::wont_do(conn, task_id, local)?;
                    "Marked Won\u{2019}t do"
                }
                TaskChange::Move { list } => {
                    let to = mnemora_todo::list_named(conn, list)?;
                    mnemora_todo::move_task(conn, task_id, to.as_deref())?;
                    detail = Some(list.clone());
                    "Moved"
                }
                TaskChange::AddStep { text } => {
                    mnemora_todo::add_checklist_step(conn, task_id, text, &new_id())?;
                    "Added a step"
                }
            };
            Ok(Applied {
                summary: summary.to_owned(),
                target: Some(task_target(task_id)),
                task_ids: vec![task_id.clone()],
                detail,
            })
        }
        // The screen opens a Reply with the question; nothing is written here.
        Proposal::JournalPrompt { .. } => Ok(Applied {
            summary: "Nothing to apply".to_owned(),
            target: None,
            task_ids: Vec::new(),
            detail: None,
        }),
    }
}

/// Applies the Proposal of a Next item, because the person tapped it. The change is the same
/// one the app makes, logged as made by the AI and naming the Reflection (or So far) that
/// suggested it. A journal prompt is not applied here: the screen opens Reply with it. Does not
/// mark the item handled (`ai_next_handle` does).
#[tauri::command]
#[specta::specta]
pub fn ai_next_apply(
    state: State<'_, AppState>,
    key: String,
    reflection: NextRef,
    local: LocalNow,
) -> Result<Applied, AppError> {
    local.check().map_err(|e| refused(&e.to_string()))?;
    let origin = origin_of(&reflection)?;
    let mut conn = lock(&state.db);
    let proposal = proposal_of(&conn, key.trim(), &reflection)?;
    let applied = changelog::marked_by(Source::Ai, &origin, || {
        apply_in(&mut conn, &proposal, &local)
    })?;
    drop(conn);
    if !applied.task_ids.is_empty() {
        state.widgets.todo_changed();
    }
    Ok(applied)
}

/// Marks a Next item as handled: it dims and says what was done (`detail` is a few words, such as
/// the new Due date; `targets` are everything it made or changed), and counts as dismissed for the
/// carry-over. Works on an item of any Reflection, past ones included.
#[tauri::command]
#[specta::specta]
pub fn ai_next_handle(
    state: State<'_, AppState>,
    key: String,
    today: String,
    action: HandledAction,
    targets: Vec<HandledTarget>,
    detail: Option<String>,
) -> Result<(), AppError> {
    let conn = lock(&state.db);
    let now = physical_now(&conn);
    let did = HandledDid {
        action,
        targets: &targets,
        detail: detail.as_deref(),
    };
    mnemora_ai::handle_next(&conn, &key, &today, did, now)
}

/// Takes a handling back, so the Next item shows as it was (Undo).
#[tauri::command]
#[specta::specta]
pub fn ai_next_unhandle(state: State<'_, AppState>, key: String) -> Result<(), AppError> {
    let conn = lock(&state.db);
    let now = physical_now(&conn);
    mnemora_ai::undismiss_next(&conn, &key, now)
}
