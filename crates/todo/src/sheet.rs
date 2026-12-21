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
use crate::sheet_text::{Clock, subtask_count};
use crate::subtask::{children, tree_counts};
use crate::task::{Task, TaskState};
use crate::task_service::task;
use crate::when::LocalNow;
use crate::when_sheet::Pick;
use crate::widget::Tone;
use crate::widget_text::{TimeFormat, day_text, format_hm, plain_title, quoted_title, when_look};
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
    /// As drawn.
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

/// One file attached to a Comment or to the notes, as the native sheet draws it (ADR 0030). The
/// native sheet runs over the home screen without the webview, so it reads thumbnails and files
/// from disk by path: the host (`src-tauri`) fills the paths in, the sheet's rules never touch the
/// store.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetFile {
    /// The Attachment's id: what Remove and a pending removal name.
    pub id: String,
    /// SHA-256 of the file, lowercase hex.
    pub sha256: String,
    /// The file's name.
    pub name: String,
    /// Its MIME type.
    pub mime: String,
    /// Size in bytes.
    pub size: u32,
    /// `1.4 MB`, as the app words a size.
    pub size_text: String,
    /// A picture: it shows as a thumbnail, any other file as a chip.
    pub is_image: bool,
    /// Where the file is on this phone; none while it has not arrived by sync.
    pub path: Option<String>,
    /// Where its thumbnail is; none when it has none here.
    pub thumb_path: Option<String>,
    /// The file is on this phone. False shows the cloud badge.
    pub file_present: bool,
    /// What a tap says while the file has not arrived.
    pub arrives: String,
}

/// What a tap on a file that has not arrived says: the paired device's name when exactly one is
/// paired, as the app does, else "your other device".
pub fn arrives_text(peer: Option<&str>) -> String {
    format!("Arrives when {} syncs", peer.unwrap_or("your other device"))
}

/// `1.4 MB`, `820 KB`, `12 B`: decimal units, as the app's `formatSize`.
pub fn file_size_text(bytes: u32) -> String {
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let units = ["KB", "MB", "GB"];
    let mut value = f64::from(bytes) / 1000.0;
    let mut unit = 0;
    while value >= 1000.0 && unit < units.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    let text = if value >= 100.0 || (value.fract() == 0.0) {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    };
    format!("{text} {}", units[unit])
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
    /// The files attached to the notes, in order.
    pub files: Vec<SheetFile>,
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
    /// The files attached to it, in order.
    pub files: Vec<SheetFile>,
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

/// The Task a Sub-task hangs below: the `List › Parent ›` header's second crumb.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetParent {
    /// Its id: tapping the crumb opens its sheet.
    pub id: String,
    /// Its title without Markdown marks.
    pub title: String,
}

/// A Sub-task's date on its row: shown for an open Sub-task with a date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetSubtaskDate {
    /// `Today`, `Friday`, `18 Dec`.
    pub label: String,
    /// `today`, `tomorrow`, `week`, `far` or `overdue`.
    pub tone: &'static str,
}

/// One Sub-task row: a checkbox, the title and its date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetSubtask {
    /// Its id: a tap on the title opens its own sheet, the checkbox ticks it.
    pub id: String,
    /// Without its Markdown marks.
    pub plain: String,
    /// As drawn.
    pub spans: Vec<Inline>,
    /// Its checkbox, toned as a list row's.
    pub checkbox: SheetCheckbox,
    /// `open`, `done` or `wont`.
    pub state: TaskState,
    /// Its date, when it is open and has one.
    pub date: Option<SheetSubtaskDate>,
}

/// The "Sub-tasks n/m" section: the direct Sub-tasks in order, closed ones too.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetSubtasks {
    /// How many are closed.
    pub done: usize,
    /// How many there are. With none the section is a single "Add sub-task" row.
    pub total: usize,
    /// The rows.
    pub rows: Vec<SheetSubtask>,
}

/// The question before deleting a Task that has Sub-tasks: they go with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetConfirm {
    /// `Delete “Trip” and 4 sub-tasks?`
    pub title: String,
    /// What it says under the title.
    pub message: &'static str,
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
    /// "Move to…" shows: a Sub-task stays in its parent's List.
    pub can_move: bool,
    /// Delete asks first, naming the Sub-tasks that go with it; none for a Task without any.
    pub delete_confirm: Option<SheetConfirm>,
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
    /// The Task it is a Sub-task of, for the `List › Parent ›` header.
    pub parent: Option<SheetParent>,
    /// Its Sub-tasks.
    pub subtasks: SheetSubtasks,
    /// Its Comments.
    pub comments: SheetComments,
    /// Its ⋯ menu.
    pub menu: SheetMenu,
    /// Its History.
    pub history: Vec<SheetHistory>,
    /// Settings ▸ Theme; the bridge fills it.
    pub app_theme: String,
    /// The largest file that can be attached, in bytes (the app's one limit; the native sheet
    /// reads it here rather than keeping a copy).
    pub file_limit_bytes: u32,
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

/// A date's words and tone, as the sheet and its Sub-task rows draw it.
fn date_look(date: &str, today: &str, open: bool) -> (String, &'static str) {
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

fn when(task: &Task, rule: Option<Rule>, today: &str, format: TimeFormat) -> SheetWhen {
    let open = task.state == TaskState::Open;
    let (label, tone) = match task.due_date.as_deref() {
        None => ("Date".to_owned(), "none"),
        Some(date) => date_look(date, today, open),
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
                files: Vec::new(),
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

/// The Task's parent for the header: only a live one (a deleted or missing parent is no parent).
fn parent_of(task: &Task) -> Option<SheetParent> {
    let id = task.parent_id.clone()?;
    let title = plain_title(task.parent_title.as_deref()?);
    Some(SheetParent { id, title })
}

/// The Sub-tasks section: direct children in order, each with its checkbox and date.
fn subtasks(conn: &Connection, id: &str, today: &str) -> AppResult<SheetSubtasks> {
    let rows: Vec<SheetSubtask> = children(conn, id)?
        .into_iter()
        .map(|child| {
            let open = child.state == TaskState::Open;
            let date = child
                .due_date
                .as_deref()
                .filter(|_| open)
                .map(|d| date_look(d, today, open))
                .map(|(label, tone)| SheetSubtaskDate { label, tone });
            SheetSubtask {
                plain: plain_title(&child.title),
                spans: parse_inline(&child.title),
                checkbox: checkbox(&child, today),
                state: child.state,
                date,
                id: child.id,
            }
        })
        .collect();
    Ok(SheetSubtasks {
        done: rows.iter().filter(|r| r.state != TaskState::Open).count(),
        total: rows.len(),
        rows,
    })
}

/// The title, as stored, plain and drawn.
fn title(task: &Task) -> SheetTitle {
    SheetTitle {
        raw: task.title.clone(),
        plain: plain_title(&task.title),
        spans: parse_inline(&task.title),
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
    let parent = parent_of(&task);
    let below = tree_counts(conn, id)?.descendants;
    Ok(Some(Sheet {
        state: task.state,
        list: list_of(conn, &task)?,
        title: title(&task),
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
            files: Vec::new(),
        },
        subtasks: subtasks(conn, id, today)?,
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
            can_move: parent.is_none(),
            delete_confirm: (below > 0).then(|| SheetConfirm {
                title: format!(
                    "Delete {} and {}?",
                    quoted_title(&task.title),
                    subtask_count(below)
                ),
                message: "Its sub-tasks are deleted with it. Undo brings them all back.",
            }),
        },
        history: history(conn, id, cx)?,
        parent,
        id: task.id,
        app_theme: String::new(),
        file_limit_bytes: u32::try_from(mnemora_core::attach::MAX_FILE_BYTES).unwrap_or(u32::MAX),
    }))
}

#[cfg(test)]
mod file_tests {
    use super::{arrives_text, file_size_text};

    #[test]
    fn a_file_on_its_way_names_the_one_paired_device() {
        assert_eq!(arrives_text(None), "Arrives when your other device syncs");
        assert_eq!(arrives_text(Some("Pixel")), "Arrives when Pixel syncs");
    }

    /// The same cases as the app's `formatSize` (`src/lib/attachments/format.test.ts`).
    #[test]
    fn sizes_read_in_decimal_units_like_the_app() {
        for (bytes, text) in [
            (0, "0 B"),
            (999, "999 B"),
            (1000, "1 KB"),
            (1400, "1.4 KB"),
            (820_000, "820 KB"),
            (1_400_000, "1.4 MB"),
            (25 * 1024 * 1024, "26.2 MB"),
        ] {
            assert_eq!(file_size_text(bytes), text, "{bytes}");
        }
    }
}
