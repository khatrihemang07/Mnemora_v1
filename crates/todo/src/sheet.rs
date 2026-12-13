//! The Todo widget's Task sheet as data: everything the app's phone Task sheet draws, worded and
//! toned here (`TaskSheetBody.svelte` and its parts), so Kotlin does no date or wording logic.
//! Task and Comment text must never reach a log line.

use mnemora_core::activity::view::{ActivityQuery, PageRequest, timeline};
use mnemora_core::activity::{Activity, Devices, ItemRef};
use mnemora_core::error::{AppError, AppResult, ErrorCode};
use mnemora_core::local_time;
use mnemora_core::module::Module;
use rusqlite::Connection;
use serde::Serialize;

use crate::comment_service::comments;
use crate::list_repo;
use crate::markdown::{Block, Inline, parse_blocks, parse_inline};
use crate::recurrence::Rule;
use crate::repeat::rule_of;
use crate::sheet_text::Clock;
use crate::task::{Task, TaskState};
use crate::task_service::task;
use crate::understood::{Held, mark_title, title_marks};
use crate::when::LocalNow;
use crate::when_sheet::Pick;
use crate::widget::Tone;
use crate::widget_text::{TimeFormat, day_text, format_hm, plain_title, when_look};
use crate::{MODULE_ID, TodoModule};

/// The most History lines the app asks for.
const HISTORY_ROWS: u32 = 200;

/// What the sheet is read with: the device's clock and zone, and the devices History names.
#[derive(Debug, Clone)]
pub struct SheetContext<'a> {
    /// The device's clock.
    pub local: &'a LocalNow,
    /// The device's IANA time zone.
    pub zone: &'a str,
    /// Names of this device and the paired ones.
    pub devices: &'a Devices,
    /// This device's id.
    pub this_device: &'a str,
}

/// The Task's List, or the Inbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetList {
    /// Null is the Inbox.
    pub id: Option<String>,
    /// Its name, or `Inbox`.
    pub name: String,
    /// Its emoji; none shows the list icon (the inbox icon for the Inbox).
    pub emoji: Option<String>,
}

/// The title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetTitle {
    /// As stored: what the Edit task view's field starts with.
    pub raw: String,
    /// Without its Markdown marks.
    pub plain: String,
    /// As drawn, with understood words noted.
    pub spans: Vec<Inline>,
}

/// The checkbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetCheckbox {
    /// The Task is closed.
    pub checked: bool,
    /// Closed as Won't do.
    pub wont: bool,
    /// `plain`, `p1`, `p2`, `p3` or `overdue`.
    pub tone: &'static str,
}

/// The When card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetWhen {
    /// `Date`, `Today`, `Friday`, `18 Dec`.
    pub label: String,
    /// `none`, `today`, `tomorrow`, `week`, `far` or `overdue`.
    pub tone: &'static str,
    /// The time, as the Setting writes it.
    pub time: Option<String>,
    /// It repeats.
    pub repeats: bool,
    /// A closed Task's date cannot be changed.
    pub enabled: bool,
    /// The date, time and Repeat: `when_sheet`'s `value`.
    pub value: Pick,
}

/// One Priority tile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PriorityOption {
    /// 1 to 4.
    pub value: u32,
    /// `P1`.
    pub tile: String,
    /// `Priority 1`, `No priority`.
    pub name: &'static str,
    /// The Task has it.
    pub current: bool,
}

/// The Priority card, or its chip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetPriority {
    /// 1 to 4.
    pub value: u32,
    /// `Priority 1`, `No priority`.
    pub name: &'static str,
    /// Set, so it has its own card; else it is a chip.
    pub show_card: bool,
    /// Only an open Task's Priority can be changed.
    pub enabled: bool,
    /// The tiles of the Priority sheet.
    pub options: Vec<PriorityOption>,
}

/// The chips for what is unset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetChips {
    /// "Notes": there are none.
    pub notes: bool,
    /// "Priority": there is none.
    pub priority: bool,
}

/// The notes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetNotes {
    /// Markdown, as stored.
    pub raw: String,
    /// Nothing to show: no card.
    pub empty: bool,
    /// As drawn.
    pub blocks: Vec<Block>,
}

/// One Comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetComment {
    /// Its id.
    pub id: String,
    /// As stored: what editing starts with.
    pub raw: String,
    /// As drawn.
    pub spans: Vec<Inline>,
    /// On its card in the Comments sheet: `Today, 5:26 PM · edited`.
    pub stamp: String,
    /// On the card in the Task sheet: `Today 5:26 PM · edited`.
    pub fold_stamp: String,
}

/// The Comments, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetComments {
    /// How many.
    pub count: usize,
    /// "Show all" under the newest one.
    pub show_all: bool,
    /// All of them; the last is the newest.
    pub list: Vec<SheetComment>,
}

/// What the ⋯ menu shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
// Each flag is a row of the menu.
#[allow(clippy::struct_excessive_bools)]
pub struct SheetMenu {
    /// `Created 11 Dec, 12:31`.
    pub created: String,
    /// `Done Today 09:12` or `Won’t do …`, for a closed Task; History shows it.
    pub done: Option<String>,
    /// The "Repeating task" group shows.
    pub repeating: bool,
    /// `Skip to Fri 18 Dec`, in that group.
    pub skip: Option<String>,
    /// "Won't do" shows.
    pub wont_do: bool,
    /// What "Copy link to task" puts on the clipboard.
    pub link: String,
    /// What it says then.
    pub link_copied: &'static str,
}

/// One line of History, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetHistory {
    /// `Due date Thu 22 Oct → Fri 23 Oct`.
    pub line: String,
    /// `Today 09:12`.
    pub at: String,
    /// The kind, for its icon.
    pub kind: String,
    /// The other device that did it.
    pub device: Option<String>,
}

/// Everything the Task sheet draws.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sheet {
    /// The Task.
    pub id: String,
    /// `open`, `done` or `wont`.
    pub state: TaskState,
    /// Its List.
    pub list: SheetList,
    /// Its title.
    pub title: SheetTitle,
    /// Its checkbox.
    pub checkbox: SheetCheckbox,
    /// Its When.
    pub when: SheetWhen,
    /// Its Priority.
    pub priority: SheetPriority,
    /// What is unset.
    pub chips: SheetChips,
    /// Its notes.
    pub notes: SheetNotes,
    /// Its Comments.
    pub comments: SheetComments,
    /// Its ⋯ menu.
    pub menu: SheetMenu,
    /// Its History.
    pub history: Vec<SheetHistory>,
    /// Settings ▸ Theme; the bridge fills it.
    pub app_theme: String,
}

const fn priority_name(priority: u32) -> &'static str {
    match priority {
        1 => "Priority 1",
        2 => "Priority 2",
        3 => "Priority 3",
        _ => "No priority",
    }
}

fn checkbox(task: &Task, today: &str) -> SheetCheckbox {
    let open = task.state == TaskState::Open;
    let overdue = open && task.due_date.as_deref().is_some_and(|d| d < today);
    SheetCheckbox {
        checked: !open,
        wont: task.state == TaskState::Wont,
        tone: match task.priority {
            1 if open => "p1",
            2 if open => "p2",
            3 if open => "p3",
            _ if overdue => "overdue",
            _ => "plain",
        },
    }
}

fn when(task: &Task, rule: Option<Rule>, today: &str, format: TimeFormat) -> SheetWhen {
    let open = task.state == TaskState::Open;
    let (label, tone) = match task.due_date.as_deref() {
        None => ("Date".to_owned(), "none"),
        Some(date) => {
            let (label, tone) = when_look(date, today);
            let tone = match tone {
                Tone::Today => "today",
                Tone::Tomorrow => "tomorrow",
                Tone::Week => "week",
                // Only an open Task is Overdue; a closed one's old date is just a date.
                Tone::Overdue if open => "overdue",
                Tone::Overdue | Tone::Normal => "far",
            };
            (label, tone)
        }
    };
    SheetWhen {
        label,
        tone,
        time: task.due_time.as_deref().map(|t| format_hm(t, format)),
        repeats: rule.is_some(),
        enabled: open,
        value: Pick {
            date: task.due_date.clone(),
            time: task.due_time.clone(),
            repeat: rule.map(Rule::to_wire),
        },
    }
}

fn priority(task: &Task) -> SheetPriority {
    SheetPriority {
        value: task.priority,
        name: priority_name(task.priority),
        show_card: task.priority < 4,
        enabled: task.state == TaskState::Open,
        options: (1..=4)
            .map(|value| PriorityOption {
                value,
                tile: format!("P{value}"),
                name: priority_name(value),
                current: value == task.priority,
            })
            .collect(),
    }
}

fn history(conn: &Connection, id: &str, cx: &SheetContext<'_>) -> AppResult<Vec<SheetHistory>> {
    let clock = Clock {
        today: &cx.local.today,
        zone: cx.zone,
        format: TimeFormat::read(conn)?,
    };
    let query = ActivityQuery {
        item: Some(ItemRef {
            module: MODULE_ID.to_owned(),
            entity: "task".to_owned(),
            id: id.to_owned(),
        }),
        ..ActivityQuery::default()
    }
    .to_query(cx.zone)?;
    let modules: [Box<dyn Module>; 1] = [Box::new(TodoModule)];
    let page = timeline(
        &Activity::of_modules(&modules),
        conn,
        cx.devices,
        cx.this_device,
        PageRequest {
            query: &query,
            cursor: None,
            limit: HISTORY_ROWS,
            zone: cx.zone,
        },
    )?;
    Ok(page
        .days
        .into_iter()
        .flat_map(|day| day.rows)
        .map(|row| SheetHistory {
            line: row.line,
            at: clock.stamp(row.at),
            kind: row.kind,
            device: (!row.this_device).then_some(row.device),
        })
        .collect())
}

/// The Task's Comments as drawn, oldest first.
fn written_on(conn: &Connection, id: &str, clock: &Clock<'_>) -> AppResult<Vec<SheetComment>> {
    Ok(comments(conn, id)?
        .into_iter()
        .map(|c| {
            let edited = if c.edited { " · edited" } else { "" };
            SheetComment {
                spans: parse_inline(&c.body),
                stamp: format!("{}{edited}", clock.comment(c.created_at)),
                fold_stamp: format!("{}{edited}", clock.stamp(c.created_at)),
                id: c.id,
                raw: c.body,
            }
        })
        .collect())
}

/// The List the Task is in, or the Inbox.
fn list_of(conn: &Connection, task: &Task) -> AppResult<SheetList> {
    let found = match task.list_id.as_deref() {
        Some(id) => list_repo::get(conn, id)?,
        None => None,
    };
    Ok(match found {
        Some(list) => SheetList {
            id: Some(list.id),
            name: list.name,
            emoji: list.emoji,
        },
        None => SheetList {
            id: None,
            name: "Inbox".to_owned(),
            emoji: None,
        },
    })
}

/// The title with the words capture understood underlined while their fields still match.
fn title(
    conn: &Connection,
    task: &Task,
    rule: Option<Rule>,
    today: &str,
    format: TimeFormat,
) -> SheetTitle {
    let held = Held {
        due_date: task.due_date.as_deref(),
        due_time: task.due_time.as_deref(),
        repeat: rule.map(Rule::to_wire),
        priority: task.priority,
        list_id: task.list_id.as_deref(),
    };
    let marks = title_marks(task.understood.as_deref(), &held, today, format, |id| {
        list_repo::get(conn, id).ok().flatten().map(|l| l.name)
    });
    SheetTitle {
        raw: task.title.clone(),
        plain: plain_title(&task.title),
        spans: mark_title(parse_inline(&task.title), &marks),
    }
}

/// The sheet of the Task `id`; none when it is gone.
pub fn sheet(conn: &Connection, id: &str, cx: &SheetContext<'_>) -> AppResult<Option<Sheet>> {
    cx.local.check()?;
    if local_time::day(0, cx.zone).is_none() {
        return Err(AppError::new(
            ErrorCode::Validation,
            "That time zone is not known",
        ));
    }
    let task = match task(conn, id) {
        Ok(task) => task,
        Err(e) if e.code == ErrorCode::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let today = cx.local.today.as_str();
    let format = TimeFormat::read(conn)?;
    let clock = Clock {
        today,
        zone: cx.zone,
        format,
    };
    let rule = rule_of(&task)?;
    let open = task.state == TaskState::Open;
    let written = written_on(conn, id, &clock)?;
    let next = match (&rule, task.due_date.as_deref()) {
        (Some(rule), Some(due)) => Some(rule.next_due(due, today)?),
        _ => None,
    };
    let done = task.closed_at.filter(|_| !open).map(|at| {
        let what = if task.state == TaskState::Wont {
            "Won’t do"
        } else {
            "Done"
        };
        format!("{what} {}", clock.stamp(at))
    });
    let empty = task.notes.trim().is_empty();
    Ok(Some(Sheet {
        state: task.state,
        list: list_of(conn, &task)?,
        title: title(conn, &task, rule, today, format),
        checkbox: checkbox(&task, today),
        when: when(&task, rule, today, format),
        priority: priority(&task),
        chips: SheetChips {
            notes: empty,
            priority: task.priority == 4,
        },
        notes: SheetNotes {
            empty,
            blocks: parse_blocks(&task.notes),
            raw: task.notes.clone(),
        },
        comments: SheetComments {
            count: written.len(),
            show_all: written.len() > 1,
            list: written,
        },
        menu: SheetMenu {
            created: format!("Created {}", clock.created(task.created_at)),
            done,
            repeating: open && rule.is_some(),
            skip: next
                .filter(|_| open)
                .map(|next| format!("Skip to {}", day_text(&next, today))),
            wont_do: open,
            link: format!("mnemora://todo?task={}", task.id),
            link_copied: "Link copied",
        },
        history: history(conn, id, cx)?,
        id: task.id,
        app_theme: String::new(),
    }))
}
