//! What the controls of the Todo widget's Task sheet do. Each goes through the same rule function
//! as the app's command, and answers with what the app says afterwards: the toast and how to undo
//! it, or the open-steps question. Task text must never reach a log line.

use mnemora_core::attach::{self, StagedFile};
use mnemora_core::error::AppResult;
use mnemora_core::util::new_id;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::attachments::change_notes_files;
use crate::comment_service::{
    add_comment_with, comments, delete_comment, edit_comment_with, restore_comment,
};
use crate::error::TodoError;
use crate::recurrence::{RepeatRule, Rule};
use crate::repeat::{Completion, rule_of, skip_task};
use crate::schedule::{DueChange, restore_when, set_when};
use crate::service::{complete_task, move_task, reopen_task};
use crate::sheet_edit::{Draft, save_edit, tick_step};
use crate::sheet_text;
use crate::steps::{open_steps, tick_all_steps};
use crate::subtask::{reopen_cascade, tree_counts};
use crate::task::{Task, TaskState};
use crate::task_service::{delete_task, restore_task, set_priority, task, update_task, wont_do};
use crate::when::LocalNow;
use crate::when_sheet::Pick;
use crate::widget_text::plain_title;
use crate::{list_repo, repo};

/// The part of the Edit task view a hold covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoldScope {
    /// The title and the words understood in it.
    Title,
    /// The notes.
    Notes,
}

impl HoldScope {
    /// The Sync field unit.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Notes => "notes",
        }
    }
}

/// What reverses a toast's change. The sheet sends it back as it got it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Undo {
    /// Reopens what was completed or marked Won't do; `notes` are put back after "Tick all".
    Reopen {
        /// The Task, or the occurrence copy of a repeating one.
        id: String,
        /// The notes before they were all ticked.
        notes: Option<String>,
    },
    /// Reopens a Task and the Sub-tasks closed together with it: the Undo of a cascade.
    ReopenCascade {
        /// The parent.
        id: String,
    },
    /// Brings a deleted Task back, with the Sub-tasks deleted with it.
    RestoreTask {
        /// The Task.
        id: String,
    },
    /// Moves the Task back.
    Move {
        /// The Task.
        id: String,
        /// The List it was in; null is the Inbox.
        list_id: Option<String>,
    },
    /// Puts the date back after a Skip.
    RestoreWhen {
        /// The Task.
        id: String,
        /// Due date before.
        due_date: Option<String>,
        /// Due time before.
        due_time: Option<String>,
        /// Repeat before.
        repeat: Option<RepeatRule>,
    },
    /// Brings back a file taken off a Comment or the notes.
    RestoreFile {
        /// The Attachment.
        id: String,
    },
    /// Brings a deleted Comment back.
    RestoreComment {
        /// The Comment.
        id: String,
    },
}

/// One thing done in the Task sheet.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SheetWrite {
    /// The checkbox, or "Complete this one". With open steps it asks unless `tick_steps` answers.
    Complete {
        /// True ticks every step first; false completes as it is.
        #[serde(default)]
        tick_steps: Option<bool>,
    },
    /// The ticked checkbox of a closed Task. A Sub-task's brings its closed parents back.
    Reopen,
    /// The checkbox of a Sub-task row in the Sub-tasks section: as `Complete`, on that Sub-task.
    ChildComplete {
        /// The Sub-task, a direct child of the sheet's Task.
        child_id: String,
        /// True ticks every step first; false completes as it is.
        #[serde(default)]
        tick_steps: Option<bool>,
    },
    /// The ticked checkbox of a closed Sub-task row: as `Reopen`, on that Sub-task.
    ChildReopen {
        /// The Sub-task, a direct child of the sheet's Task.
        child_id: String,
    },
    /// The Edit task view's Save.
    Save {
        /// What the view holds.
        #[serde(flatten)]
        draft: Draft,
        /// One per opening of the sheet: the change log keeps one record for it.
        session_id: String,
    },
    /// A Checklist box in the Notes card.
    TickStep {
        /// The item's line.
        line: usize,
        /// What it should be.
        checked: bool,
        /// The notes as drawn.
        base_notes: String,
        /// The sheet's editing session.
        #[serde(default)]
        session_id: Option<String>,
    },
    /// The Date sheet's pick.
    SetWhen {
        /// Date, time and Repeat; all null clears them.
        selection: Pick,
    },
    /// A Priority tile.
    SetPriority {
        /// 1 to 4.
        priority: u32,
    },
    /// A row of the List picker.
    Move {
        /// Null is the Inbox.
        #[serde(default)]
        list_id: Option<String>,
    },
    /// "Won't do".
    WontDo,
    /// "Skip to ‹date›".
    Skip,
    /// "Stop repeating".
    StopRepeating,
    /// "Delete task".
    Delete,
    /// Send in the Comments composer. The text may be blank when there are files.
    CommentAdd {
        /// The text.
        body: String,
        /// Files already imported into the store, attached with it.
        #[serde(default)]
        files: Vec<StagedFile>,
    },
    /// Send while editing a Comment.
    CommentEdit {
        /// The Comment.
        comment_id: String,
        /// Its new text.
        body: String,
        /// Files already imported into the store, added to it.
        #[serde(default)]
        add: Vec<StagedFile>,
        /// Attachment ids taken off it.
        #[serde(default)]
        remove: Vec<String>,
    },
    /// The notes' paperclip: files already imported, attached at once.
    NotesFiles {
        /// The staged files.
        add: Vec<StagedFile>,
    },
    /// One file's long-press Remove, on a Comment or on the notes: with Undo.
    FileRemove {
        /// Whose file it is: a Comment or the Task's notes.
        owner: FileOwner,
        /// The Comment's id (ignored for the notes: the Task's own).
        #[serde(default)]
        comment_id: Option<String>,
        /// The Attachment's id.
        attachment_id: String,
        /// Its name, for the toast.
        name: String,
    },
    /// A Comment's Delete.
    CommentDelete {
        /// The Comment.
        comment_id: String,
    },
    /// A toast's Undo.
    Undo {
        /// What the toast carried.
        undo: Undo,
    },
}

/// What a file is attached to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileOwner {
    /// One of the Task's Comments.
    Comment,
    /// The Task's notes.
    Notes,
}

/// A toast with Undo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Toast {
    /// `Deleted “Pay rent”`.
    pub message: String,
    /// What Undo sends back; none for a toast that only says what happened.
    pub undo: Option<Undo>,
}

/// The question before completing a Task with open steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ask {
    /// Always `open_steps`.
    pub kind: &'static str,
    /// `2 steps are still open`.
    pub title: String,
    /// `“Pack” has unticked Checklist items.`
    pub message: String,
    /// How many.
    pub count: usize,
}

/// What a write came to.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Outcome {
    /// The toast to show, if the app shows one.
    pub toast: Option<Toast>,
    /// A question to answer before anything is done.
    pub ask: Option<Ask>,
    /// Nothing was written because the sheet drew something older.
    pub stale: bool,
}

impl Outcome {
    /// Whether Todo data may have changed.
    pub const fn wrote(&self) -> bool {
        self.ask.is_none() && !self.stale
    }

    fn toast(message: String, undo: Undo) -> Self {
        Self {
            toast: Some(Toast {
                message,
                undo: Some(undo),
            }),
            ..Self::default()
        }
    }

    /// A toast with nothing to undo.
    fn said(message: String) -> Self {
        Self {
            toast: Some(Toast {
                message,
                undo: None,
            }),
            ..Self::default()
        }
    }
}

/// Completes a Task, with every step ticked first when `tick_all`, as "Tick all and complete"
/// does: the steps are one save, then the Task is completed; a failed completion puts them back.
pub fn complete_steps(
    conn: &mut Connection,
    id: &str,
    tick_all: bool,
    local: &LocalNow,
) -> AppResult<Completion> {
    let before = task(conn, id)?;
    let ticked = tick_all && open_steps(&before.notes) > 0;
    if ticked {
        let notes = tick_all_steps(&before.notes);
        update_task(conn, id, &before.title, &notes, &new_id())?;
    }
    complete_task(conn, id, local).inspect_err(|_| {
        if ticked {
            let _ = update_task(conn, id, &before.title, &before.notes, &new_id());
        }
    })
}

fn complete(
    conn: &mut Connection,
    id: &str,
    tick_steps: Option<bool>,
    local: &LocalNow,
) -> AppResult<Outcome> {
    let before = task(conn, id)?;
    let count = open_steps(&before.notes);
    if tick_steps.is_none() && before.state == TaskState::Open && count > 0 {
        let steps = if count == 1 { "step is" } else { "steps are" };
        return Ok(Outcome {
            ask: Some(Ask {
                kind: "open_steps",
                title: format!("{count} {steps} still open"),
                message: format!(
                    "“{}” has unticked Checklist items.",
                    plain_title(&before.title)
                ),
                count,
            }),
            ..Outcome::default()
        });
    }
    let done = complete_steps(conn, id, tick_steps == Some(true), local)?;
    // A parent takes its open Sub-tasks with it: the toast says how many, and Undo reopens all.
    if done.occurrence.is_none() && done.cascaded > 0 {
        return Ok(Outcome::toast(
            sheet_text::cascaded("Completed", &before.title, done.cascaded),
            Undo::ReopenCascade { id: id.to_owned() },
        ));
    }
    let next = done.occurrence.as_ref().and(done.task.due_date.as_deref());
    let notes = (tick_steps == Some(true) && count > 0 && done.occurrence.is_none())
        .then(|| before.notes.clone());
    Ok(Outcome::toast(
        sheet_text::completed(&before.title, next, &local.today),
        Undo::Reopen {
            id: done.occurrence.map_or_else(|| id.to_owned(), |o| o.id),
            notes,
        },
    ))
}

/// A Task's date, time and Repeat, for an Undo.
fn when_of(task: &Task) -> AppResult<Undo> {
    Ok(Undo::RestoreWhen {
        id: task.id.clone(),
        due_date: task.due_date.clone(),
        due_time: task.due_time.clone(),
        repeat: rule_of(task)?.map(Rule::to_wire),
    })
}

fn skipped(before: &Task, after: &Task, local: &LocalNow) -> AppResult<Outcome> {
    let Some(next) = after.due_date.as_deref() else {
        return Ok(Outcome::default());
    };
    Ok(Outcome::toast(
        sheet_text::skipped(&before.title, next, &local.today),
        when_of(before)?,
    ))
}

fn run_undo(conn: &mut Connection, undo: Undo) -> AppResult<()> {
    match undo {
        Undo::Reopen { id, notes } => {
            let reopened = reopen_task(conn, &id)?;
            if let Some(notes) = notes.filter(|n| *n != reopened.notes) {
                update_task(conn, &reopened.id, &reopened.title, &notes, &new_id())?;
            }
        }
        Undo::ReopenCascade { id } => {
            reopen_cascade(conn, &id)?;
        }
        Undo::RestoreTask { id } => {
            restore_task(conn, &id)?;
        }
        Undo::Move { id, list_id } => {
            move_task(conn, &id, list_id.as_deref())?;
        }
        Undo::RestoreWhen {
            id,
            due_date,
            due_time,
            repeat,
        } => {
            restore_when(
                conn,
                &[DueChange {
                    id,
                    due_date,
                    due_time,
                    repeat,
                }],
            )?;
        }
        Undo::RestoreComment { id } => {
            restore_comment(conn, &id)?;
        }
        Undo::RestoreFile { id } => attach::restore(conn, &id)?,
    }
    Ok(())
}

/// Takes one file off a Comment or the notes. A Comment that is only files keeps its last one
/// (Rust refuses the edit, so the Comment is never left empty).
fn remove_file(
    conn: &mut Connection,
    task_id: &str,
    owner: FileOwner,
    comment_id: Option<&str>,
    attachment_id: String,
    name: &str,
) -> AppResult<Outcome> {
    let remove = [attachment_id.clone()];
    match owner {
        FileOwner::Notes => change_notes_files(conn, task_id, &[], &remove)?,
        FileOwner::Comment => {
            let comment_id = comment_id.ok_or(TodoError::Validation("Which comment?"))?;
            let comment = comments(conn, task_id)?
                .into_iter()
                .find(|c| c.id == comment_id)
                .ok_or(TodoError::CommentNotFound)?;
            edit_comment_with(conn, comment_id, &comment.body, &[], &remove)?;
        }
    }
    Ok(Outcome::toast(
        sheet_text::file_removed(name),
        Undo::RestoreFile { id: attachment_id },
    ))
}

/// A row of the List picker: nothing when the Task is already there.
fn move_to(conn: &mut Connection, id: &str, list_id: Option<&str>) -> AppResult<Outcome> {
    let from = task(conn, id)?.list_id;
    if from.as_deref() == list_id {
        return Ok(Outcome::default());
    }
    move_task(conn, id, list_id)?;
    let name = match list_id {
        Some(to) => list_repo::get(conn, to)?.map(|l| l.name),
        None => None,
    };
    Ok(Outcome::toast(
        sheet_text::moved(name.as_deref()),
        Undo::Move {
            id: id.to_owned(),
            list_id: from,
        },
    ))
}

/// "Won't do": on a repeating Task the rule makes it a Skip, and the app says so.
fn wont(conn: &mut Connection, id: &str, local: &LocalNow) -> AppResult<Outcome> {
    let before = task(conn, id)?;
    if before.state != TaskState::Open {
        return Ok(Outcome::default());
    }
    // Read before: Won't do returns the Task, not what it took along.
    let taken = tree_counts(conn, id)?.open;
    let after = wont_do(conn, id, local)?;
    if before.repeat_freq.is_some() {
        return skipped(&before, &after, local);
    }
    if taken > 0 {
        return Ok(Outcome::toast(
            sheet_text::cascaded("Won’t do", &before.title, taken),
            Undo::ReopenCascade { id: id.to_owned() },
        ));
    }
    Ok(Outcome::toast(
        sheet_text::wont(&before.title),
        Undo::Reopen {
            id: id.to_owned(),
            notes: None,
        },
    ))
}

/// The ticked checkbox: a Sub-task's brings its closed parents back, and the app says so.
fn reopen(conn: &mut Connection, id: &str) -> AppResult<Outcome> {
    let before = task(conn, id)?;
    let closed = closed_above(conn, &before)?;
    reopen_task(conn, id)?;
    Ok(sheet_text::reopened_too(&closed).map_or_else(Outcome::default, Outcome::said))
}

/// The titles of the closed Tasks above a Sub-task, nearest first: what reopening it reopens.
fn closed_above(conn: &Connection, task: &Task) -> AppResult<Vec<String>> {
    if task.parent_id.is_none() || task.repeat_of.is_some() {
        return Ok(Vec::new());
    }
    Ok(repo::ancestors(conn, &task.id)?
        .into_iter()
        .filter(|t| t.state != TaskState::Open)
        .map(|t| t.title)
        .collect())
}

/// A Sub-task row acts only on a direct child of the sheet's Task.
fn check_child(conn: &Connection, id: &str, child_id: &str) -> AppResult<()> {
    if task(conn, child_id)?.parent_id.as_deref() == Some(id) {
        Ok(())
    } else {
        Err(TodoError::Validation("That is not a Sub-task of this Task").into())
    }
}

/// Does `write` to the Task `id`. The caller marks the change log with where it came from.
pub fn sheet_write(
    conn: &mut Connection,
    id: &str,
    write: SheetWrite,
    local: &LocalNow,
) -> AppResult<Outcome> {
    local.check()?;
    match write {
        SheetWrite::Complete { tick_steps } => return complete(conn, id, tick_steps, local),
        SheetWrite::Reopen => return reopen(conn, id),
        SheetWrite::ChildComplete {
            child_id,
            tick_steps,
        } => {
            check_child(conn, id, &child_id)?;
            return complete(conn, &child_id, tick_steps, local);
        }
        SheetWrite::ChildReopen { child_id } => {
            check_child(conn, id, &child_id)?;
            return reopen(conn, &child_id);
        }
        SheetWrite::Save { draft, session_id } => {
            save_edit(conn, id, &draft, &session_id, local)?;
        }
        SheetWrite::TickStep {
            line,
            checked,
            base_notes,
            session_id,
        } => {
            let drawn = tick_step(conn, id, line, checked, &base_notes, session_id.as_deref())?;
            return Ok(Outcome {
                stale: !drawn,
                ..Outcome::default()
            });
        }
        SheetWrite::SetWhen { selection } => {
            set_when(
                conn,
                id,
                selection.date.as_deref(),
                selection.time.as_deref(),
                selection.repeat.as_ref(),
                local,
            )?;
        }
        SheetWrite::SetPriority { priority } => {
            set_priority(conn, id, priority)?;
        }
        SheetWrite::Move { list_id } => return move_to(conn, id, list_id.as_deref()),
        SheetWrite::WontDo => return wont(conn, id, local),
        SheetWrite::Skip => {
            let before = task(conn, id)?;
            let after = skip_task(conn, id, local)?;
            return skipped(&before, &after, local);
        }
        SheetWrite::StopRepeating => {
            let now = task(conn, id)?;
            set_when(
                conn,
                id,
                now.due_date.as_deref(),
                now.due_time.as_deref(),
                None,
                local,
            )?;
        }
        SheetWrite::Delete => {
            let before = task(conn, id)?;
            // Its Sub-tasks go with it: the toast names how many.
            let below = tree_counts(conn, id)?.descendants;
            delete_task(conn, id)?;
            return Ok(Outcome::toast(
                sheet_text::deleted(&before.title, below),
                Undo::RestoreTask { id: id.to_owned() },
            ));
        }
        SheetWrite::CommentAdd { body, files } => {
            add_comment_with(conn, id, &body, &files)?;
        }
        SheetWrite::CommentEdit {
            comment_id,
            body,
            add,
            remove,
        } => {
            edit_comment_with(conn, &comment_id, &body, &add, &remove)?;
        }
        SheetWrite::NotesFiles { add } => change_notes_files(conn, id, &add, &[])?,
        SheetWrite::FileRemove {
            owner,
            comment_id,
            attachment_id,
            name,
        } => return remove_file(conn, id, owner, comment_id.as_deref(), attachment_id, &name),
        SheetWrite::CommentDelete { comment_id } => {
            delete_comment(conn, &comment_id)?;
            return Ok(Outcome::toast(
                "Comment deleted".to_owned(),
                Undo::RestoreComment { id: comment_id },
            ));
        }
        SheetWrite::Undo { undo } => run_undo(conn, undo)?,
    }
    Ok(Outcome::default())
}
