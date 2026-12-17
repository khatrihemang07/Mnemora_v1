//! The Todo Module's write Tools for the AI (ADR 0028): create a Task, change one (its fields, or
//! done / Won't do / reopen / reschedule / move / Checklist steps) and delete one. Each calls the
//! same service function the app does, so the change is logged, synced and can be undone like any
//! other. The caller marks the log as made by the AI and counts the change against the Run's cap.
//! Task text is untrusted: it is data the Model reads, and these Tools only act on what the
//! person's question asked for (the system prompt says so). Task text never reaches a log line.

use mnemora_core::error::AppError;
use mnemora_core::local_time;
use mnemora_core::tool::{Args, Kind, Made, Output, Param, Spec, Tool, ToolCx, cut};
use mnemora_core::util::{new_id, now_ms};
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::recurrence::RepeatRule;
use crate::repeat::rule_of;
use crate::schedule::set_when;
use crate::service::{complete_task, create_task, move_task, reopen_task};
use crate::steps::{add_step, open_steps, tick_step};
use crate::task::{NewTaskDetails, Task};
use crate::task_service::{delete_task, set_priority, task, update_task, wont_do};
use crate::tools::{ListPick, item, list_filter, list_label, list_names};
use crate::when::{LocalNow, NewWhen};

/// The Module's id, as the change log and the AI name it.
const MODULE_ID: &str = "todo";
/// The change log's entity kind of a Task.
const ENTITY: &str = crate::service::ENTITY;
/// Characters of a Task's notes returned after a change.
const NOTES_SHOWN: usize = 1500;

const REPEATS: &[&str] = &["none", "daily", "weekly", "monthly", "yearly"];
const ACTIONS: &[&str] = &["done", "wont_do", "reopen"];

const CREATE_PARAMS: &[Param] = &[
    Param {
        name: "title",
        kind: Kind::Text { max_chars: 500 },
        required: true,
        about: "The Task's title: one line.",
    },
    Param {
        name: "notes",
        kind: Kind::Text { max_chars: 20_000 },
        required: false,
        about: "Markdown notes. A Checklist is lines like '- [ ] step'.",
    },
    Param {
        name: "due_date",
        kind: Kind::Date,
        required: false,
        about: "Due date, YYYY-MM-DD, today or later.",
    },
    Param {
        name: "due_time",
        kind: Kind::Text { max_chars: 5 },
        required: false,
        about: "Due time, HH:MM (24 hours). Without due_date it means today if still ahead, otherwise tomorrow.",
    },
    Param {
        name: "priority",
        kind: Kind::Integer { min: 1, max: 4 },
        required: false,
        about: "1 is most urgent, 4 is none (the default).",
    },
    Param {
        name: "list",
        kind: Kind::Text { max_chars: 60 },
        required: false,
        about: "An existing List's name. Inbox when not sent.",
    },
    Param {
        name: "repeat",
        kind: Kind::Choice(REPEATS),
        required: false,
        about: "How often it repeats. Needs a due date, or starts today.",
    },
];

const UPDATE_PARAMS: &[Param] = &[
    Param {
        name: "id",
        kind: Kind::Text { max_chars: 64 },
        required: true,
        about: "The Task's id, as a Tool returned it.",
    },
    Param {
        name: "action",
        kind: Kind::Choice(ACTIONS),
        required: false,
        about: "done, wont_do (Won't do) or reopen. Done on a repeating Task moves it to its next date.",
    },
    Param {
        name: "title",
        kind: Kind::Text { max_chars: 500 },
        required: false,
        about: "New title: one line.",
    },
    Param {
        name: "notes",
        kind: Kind::Text { max_chars: 20_000 },
        required: false,
        about: "New notes that replace all the notes. Use add_step to add a Checklist step.",
    },
    Param {
        name: "add_step",
        kind: Kind::Text { max_chars: 200 },
        required: false,
        about: "A Checklist step to add at the end of the notes.",
    },
    Param {
        name: "tick_step",
        kind: Kind::Text { max_chars: 200 },
        required: false,
        about: "The text of an open Checklist step to tick.",
    },
    Param {
        name: "due_date",
        kind: Kind::Date,
        required: false,
        about: "New due date (reschedule), YYYY-MM-DD, today or later.",
    },
    Param {
        name: "due_time",
        kind: Kind::Text { max_chars: 5 },
        required: false,
        about: "New due time, HH:MM (24 hours).",
    },
    Param {
        name: "clear_due",
        kind: Kind::Flag,
        required: false,
        about: "true removes the due date, time and repeat.",
    },
    Param {
        name: "repeat",
        kind: Kind::Choice(REPEATS),
        required: false,
        about: "New repeat; none stops it repeating.",
    },
    Param {
        name: "priority",
        kind: Kind::Integer { min: 1, max: 4 },
        required: false,
        about: "1 is most urgent, 4 is none.",
    },
    Param {
        name: "list",
        kind: Kind::Text { max_chars: 60 },
        required: false,
        about: "Move it to this existing List by name, or inbox.",
    },
];

const DELETE_PARAMS: &[Param] = &[Param {
    name: "id",
    kind: Kind::Text { max_chars: 64 },
    required: true,
    about: "The Task's id, as a Tool returned it.",
}];

/// The write Tools Todo offers.
pub(crate) fn all() -> Vec<Box<dyn Tool>> {
    vec![Box::new(Create), Box::new(Update), Box::new(Delete)]
}

fn refused(error: &AppError) -> Output {
    Output::error(&error.message)
}

/// The device's clock, from the calendar the Run was sent and the zone's offset now.
fn local_now(cx: &ToolCx<'_>) -> LocalNow {
    let zone = &cx.calendar.time_zone;
    let now = now_ms();
    LocalNow {
        today: cx.calendar.today.clone(),
        now: local_time::clock(now, zone).unwrap_or_else(|| "00:00".to_owned()),
        offset_min: local_time::offset_minutes(now, zone).unwrap_or(0),
    }
}

/// A Repeat of the kind the Model named, every one interval, from the Due date.
fn repeat_rule(word: &str) -> Option<RepeatRule> {
    let freq = match word {
        "daily" => "day",
        "weekly" => "week",
        "monthly" => "month",
        "yearly" => "year",
        _ => return None,
    };
    Some(RepeatRule {
        freq: freq.to_owned(),
        every: 1,
        days: None,
        mode: "fixed".to_owned(),
    })
}

/// A List named by the Model, as the id to put a Task in: `None` for the Inbox.
fn resolve_list(conn: &Connection, name: &str) -> Result<Option<String>, Output> {
    match list_filter(conn, Some(name))? {
        ListPick::List(id) => Ok(Some(id)),
        ListPick::Inbox | ListPick::Any => Ok(None),
    }
}

/// The Task as the Model reads it back after a change.
fn state(conn: &Connection, task: &Task) -> Value {
    let list =
        list_names(conn).map_or_else(|_| "Inbox".to_owned(), |names| list_label(&names, task));
    let notes = cut(&task.notes, NOTES_SHOWN);
    json!({
        "id": task.id,
        "title": task.title,
        "list": list,
        "state": task.state.as_str(),
        "due": task.due_date,
        "due_time": task.due_time,
        "repeats": task.repeat_freq,
        "priority": task.priority,
        "open_steps": open_steps(&task.notes),
        "notes": notes,
        "notes_cut": notes.len() < task.notes.len(),
    })
}

fn made(task: &Task, verb: &'static str, detail: Option<String>) -> Made {
    Made {
        module: MODULE_ID,
        entity: ENTITY,
        id: task.id.clone(),
        verb,
        title: cut(&task.title, 120).to_owned(),
        detail,
        date: None,
    }
}

fn due_text(task: &Task) -> String {
    match (&task.due_date, &task.due_time) {
        (Some(date), Some(time)) => format!("Due {date} {time}"),
        (Some(date), None) => format!("Due {date}"),
        (None, _) => "No due date".to_owned(),
    }
}

struct Create;

impl Tool for Create {
    fn spec(&self) -> Spec {
        Spec {
            name: "todo_create",
            about: "Create a Task, in the Inbox unless a List is named. Only when the person asked for it. Returns the Task and its id.",
            params: CREATE_PARAMS,
        }
    }

    fn writes(&self) -> bool {
        true
    }

    fn run(&self, _conn: &Connection, _args: &Args, _cx: &ToolCx<'_>) -> Output {
        Output::error("This Tool changes things and is not run as a read.")
    }

    fn write(&self, conn: &mut Connection, args: &Args, cx: &ToolCx<'_>) -> Output {
        let Some(title) = args.text("title") else {
            return Output::error("Missing parameter: title.");
        };
        let list_id = match args.text("list").map(|name| resolve_list(conn, name)) {
            Some(Ok(id)) => id,
            Some(Err(refusal)) => return refusal,
            None => None,
        };
        let repeat = args.text("repeat").and_then(repeat_rule);
        let (date, time) = (args.text("due_date"), args.text("due_time"));
        let when = (date.is_some() || time.is_some() || repeat.is_some()).then(|| NewWhen {
            date: date.map(str::to_owned),
            time: time.map(str::to_owned),
            local: local_now(cx),
        });
        let details = NewTaskDetails {
            notes: args.text("notes").unwrap_or_default().to_owned(),
            priority: args.int("priority").and_then(|p| u32::try_from(p).ok()),
            repeat,
            understood: None,
        };
        match create_task(
            conn,
            title,
            list_id.as_deref(),
            when.as_ref(),
            Some(&details),
        ) {
            Ok(created) => {
                let change = made(
                    &created,
                    "created",
                    created.due_date.as_ref().map(|_| due_text(&created)),
                );
                Output::ok(
                    state(conn, &created),
                    "Created a Task".to_owned(),
                    vec![item(&created)],
                )
                .made(vec![change])
            }
            Err(error) => refused(&error),
        }
    }
}

struct Update;

impl Tool for Update {
    fn spec(&self) -> Spec {
        Spec {
            name: "todo_update",
            about: "Change a Task: its title, notes, Checklist steps, due date or time (reschedule), repeat, priority, List (move), or mark it done, Won't do or open again. Only when the person asked for it. Several fields may be sent at once. Returns the Task as it is now.",
            params: UPDATE_PARAMS,
        }
    }

    fn writes(&self) -> bool {
        true
    }

    fn run(&self, _conn: &Connection, _args: &Args, _cx: &ToolCx<'_>) -> Output {
        Output::error("This Tool changes things and is not run as a read.")
    }

    fn write(&self, conn: &mut Connection, args: &Args, cx: &ToolCx<'_>) -> Output {
        let Some(id) = args.text("id") else {
            return Output::error("Missing parameter: id.");
        };
        let before = match task(conn, id) {
            Ok(before) => before,
            Err(error) => return refused(&error),
        };
        let mut edit = Edit::default();
        let outcome = edit.apply(conn, args, cx, &before);
        let changes = edit.changes(&before, conn);
        match outcome {
            Err(error) => refused(&error).made(changes),
            Ok(()) if changes.is_empty() => {
                Output::error("Nothing changed. Send a field that differs from the Task.")
            }
            Ok(()) => match task(conn, id) {
                Ok(now) => Output::ok(
                    state(conn, &now),
                    "Changed a Task".to_owned(),
                    vec![item(&now)],
                )
                .made(changes),
                Err(error) => refused(&error).made(changes),
            },
        }
    }
}

/// What an update has done so far, so a refusal part-way still reports it.
#[derive(Default)]
struct Edit {
    text: bool,
    when: bool,
    priority: bool,
    list: Option<String>,
    action: Option<&'static str>,
}

impl Edit {
    fn apply(
        &mut self,
        conn: &mut Connection,
        args: &Args,
        cx: &ToolCx<'_>,
        before: &Task,
    ) -> Result<(), AppError> {
        let id = before.id.as_str();
        let notes_given = args.text("notes").is_some()
            || args.text("add_step").is_some()
            || args.text("tick_step").is_some();
        if args.text("title").is_some() || notes_given {
            let title = args.text("title").unwrap_or(&before.title);
            let mut notes = args.text("notes").unwrap_or(&before.notes).to_owned();
            if let Some(step) = args.text("add_step") {
                notes = add_step(&notes, step);
            }
            if let Some(step) = args.text("tick_step") {
                notes = tick_step(&notes, step).map_err(|why| {
                    AppError::new(mnemora_core::error::ErrorCode::Validation, why)
                })?;
            }
            if title != before.title || notes != before.notes {
                update_task(conn, id, title, &notes, &new_id())?;
                self.text = true;
            }
        }
        if let Some(priority) = args
            .int("priority")
            .and_then(|p| u32::try_from(p).ok())
            .filter(|p| *p != before.priority)
        {
            set_priority(conn, id, priority)?;
            self.priority = true;
        }
        self.reschedule(conn, args, cx, before)?;
        if let Some(name) = args.text("list") {
            let target = resolve_list(conn, name).map_err(|refusal| {
                let message = refusal.body["error"]
                    .as_str()
                    .unwrap_or("No List has that name.");
                AppError::new(mnemora_core::error::ErrorCode::Validation, message)
            })?;
            if target != before.list_id {
                move_task(conn, id, target.as_deref())?;
                self.list = Some(name.trim().to_owned());
            }
        }
        let local = local_now(cx);
        match args.text("action") {
            Some("done") => {
                complete_task(conn, id, &local)?;
                self.action = Some("done");
            }
            Some("wont_do") => {
                wont_do(conn, id, &local)?;
                self.action = Some("wont_do");
            }
            Some("reopen") => {
                reopen_task(conn, id)?;
                self.action = Some("reopened");
            }
            _ => {}
        }
        Ok(())
    }

    /// Due date, time and Repeat: one `set_when`, keeping what was not sent.
    fn reschedule(
        &mut self,
        conn: &mut Connection,
        args: &Args,
        cx: &ToolCx<'_>,
        before: &Task,
    ) -> Result<(), AppError> {
        let (date, time) = (args.text("due_date"), args.text("due_time"));
        let (clear, repeat) = (args.flag("clear_due") == Some(true), args.text("repeat"));
        if date.is_none() && time.is_none() && !clear && repeat.is_none() {
            return Ok(());
        }
        let kept_rule = rule_of(before)?.map(crate::recurrence::Rule::to_wire);
        let (new_date, new_time, rule) = if clear {
            (None, None, None)
        } else {
            let rule = match repeat {
                Some(word) => repeat_rule(word),
                None => kept_rule,
            };
            let date = date.map(str::to_owned).or_else(|| before.due_date.clone());
            // A new date without a time keeps the Task's time; a new time keeps its date.
            let time = time.map(str::to_owned).or_else(|| before.due_time.clone());
            (date, time, rule)
        };
        let local = local_now(cx);
        let after = set_when(
            conn,
            &before.id,
            new_date.as_deref(),
            new_time.as_deref(),
            rule.as_ref(),
            &local,
        )?;
        self.when = after.due_date != before.due_date
            || after.due_time != before.due_time
            || after.repeat_freq != before.repeat_freq;
        Ok(())
    }

    /// The changes made, as one entry: the verb says what kind when it was only one thing.
    fn changes(&self, before: &Task, conn: &Connection) -> Vec<Made> {
        let kinds = usize::from(self.text)
            + usize::from(self.when)
            + usize::from(self.priority)
            + usize::from(self.list.is_some())
            + usize::from(self.action.is_some());
        if kinds == 0 {
            return Vec::new();
        }
        let Ok(now) = task(conn, &before.id) else {
            return vec![made(before, "changed", None)];
        };
        let (verb, detail) = match (kinds, self.action) {
            (1, Some(action)) => (action, None),
            (1, None) if self.when => ("rescheduled", Some(due_text(&now))),
            (1, None) if self.list.is_some() => {
                ("moved", self.list.as_ref().map(|l| format!("To {l}")))
            }
            _ => ("changed", Some(self.summary(&now))),
        };
        vec![made(&now, verb, detail)]
    }

    fn summary(&self, now: &Task) -> String {
        let mut parts = Vec::new();
        if self.text {
            parts.push("text".to_owned());
        }
        if self.when {
            parts.push(due_text(now));
        }
        if self.priority {
            parts.push(format!("priority {}", now.priority));
        }
        if let Some(list) = &self.list {
            parts.push(format!("List {list}"));
        }
        if let Some(action) = self.action {
            parts.push(action.replace('_', " "));
        }
        parts.join(", ")
    }
}

struct Delete;

impl Tool for Delete {
    fn spec(&self) -> Spec {
        Spec {
            name: "todo_delete",
            about: "Delete a Task. Only when the person asked for it. The person can undo it.",
            params: DELETE_PARAMS,
        }
    }

    fn writes(&self) -> bool {
        true
    }

    fn run(&self, _conn: &Connection, _args: &Args, _cx: &ToolCx<'_>) -> Output {
        Output::error("This Tool changes things and is not run as a read.")
    }

    fn write(&self, conn: &mut Connection, args: &Args, _cx: &ToolCx<'_>) -> Output {
        let Some(id) = args.text("id") else {
            return Output::error("Missing parameter: id.");
        };
        let found = match task(conn, id) {
            Ok(found) => found,
            Err(error) => return refused(&error),
        };
        match delete_task(conn, id) {
            Ok(()) => Output::ok(
                json!({ "id": found.id, "title": found.title, "deleted": true }),
                "Deleted a Task".to_owned(),
                vec![item(&found)],
            )
            .made(vec![made(&found, "deleted", None)]),
            Err(error) => refused(&error),
        }
    }
}
