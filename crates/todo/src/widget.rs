//! What the Todo widget shows: a view turned into display-ready rows and text. Every word in a
//! snapshot is final, so the Android side does no date or wording logic. The groups, order and
//! done-hiding are the app's own (`today`); this module only picks and words them.

use std::collections::HashMap;

use mnemora_core::error::AppResult;
use rusqlite::Connection;
use serde::Serialize;

use crate::arrange::{
    DueBucket, GroupBy, GroupContext, GroupKey, TaskGroup, TaskSort, ViewPrefs, compare,
    group_tasks,
};
use crate::error::TodoError;
use crate::list::TodoList;
use crate::list_repo;
use crate::list_service::ordered_lists;
use crate::repo;
use crate::schedule::{counts, today, week_ahead};
use crate::service::inbox;
use crate::task::Task;
use crate::when::LocalNow;
use crate::widget_text::{
    TimeFormat, day_heading, format_hm, plain_title, row_date_label, when_look,
};

/// How many days ahead the Upcoming view looks.
const UPCOMING_DAYS: i64 = 7;

/// Which Todo view a widget shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WidgetView {
    /// Overdue, then what is due today.
    Today,
    /// Overdue, then today and each day of the next 7.
    Upcoming,
    /// Tasks with no List, then the undated Tasks that sit in a List.
    Inbox,
    /// Every open Task, by List with the Inbox first.
    All,
    /// One List, by id.
    List(String),
}

impl WidgetView {
    /// Reads the view's name as the widget stores it: `today`, `upcoming`, `inbox`, `all` or
    /// `list:<id>`.
    pub fn parse(name: &str) -> Result<Self, TodoError> {
        match name {
            "today" => Ok(Self::Today),
            "upcoming" => Ok(Self::Upcoming),
            "inbox" => Ok(Self::Inbox),
            "all" => Ok(Self::All),
            _ => match name.strip_prefix("list:") {
                Some(id) if !id.is_empty() => Ok(Self::List(id.to_owned())),
                _ => Err(TodoError::Validation("That view is not available")),
            },
        }
    }

    /// The name `parse` reads.
    fn name(&self) -> String {
        match self {
            Self::Today => "today".to_owned(),
            Self::Upcoming => "upcoming".to_owned(),
            Self::Inbox => "inbox".to_owned(),
            Self::All => "all".to_owned(),
            Self::List(id) => format!("list:{id}"),
        }
    }
}

/// How a piece of text should be coloured: the app's colours for a When.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    /// The theme's usual colour.
    Normal,
    /// Red: something is late.
    Overdue,
    /// Green: due today.
    Today,
    /// Amber: due tomorrow.
    Tomorrow,
    /// Violet: due within the six days ahead.
    Week,
}

/// The date on a row's second line: `Tomorrow 11:00`, `9 Dec`, or the time alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WidgetDate {
    /// The words.
    pub text: String,
    /// Their colour.
    pub tone: Tone,
    /// The words are a time alone, with no day beside it: it takes the clock.
    pub time_only: bool,
}

/// The List a row sits in, shown where the view is not that List.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WidgetRowList {
    /// Its name, or `Inbox`.
    pub name: String,
    /// Its emoji. Without one, draw the List glyph (the Inbox glyph when `inbox`).
    pub emoji: Option<String>,
    /// The Task has no List.
    pub inbox: bool,
}

/// One Task row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WidgetRow {
    /// The Task's id: what a tick or a tap acts on.
    pub id: String,
    /// The title without Markdown marks.
    pub title: String,
    /// The diamond's ring: `p1` red, `p2` amber, `p3` violet, `none`.
    pub ring: &'static str,
    /// Whether the Task is Overdue (the diamond's edge turns reddish).
    pub overdue: bool,
    /// The date and time, unless the group's heading already says the day and there is no time.
    pub date: Option<WidgetDate>,
    /// It has a Repeat.
    pub repeats: bool,
    /// It has notes.
    pub has_notes: bool,
    /// How many Comments it has.
    pub comments: u32,
    /// Its List, in a view that is not that List.
    pub list: Option<WidgetRowList>,
    /// The Task it is a Sub-task of, when the view shows it under that Task (ADR 0029).
    pub parent_id: Option<String>,
    /// How deep it sits in the view's tree: 0 for a top-level row.
    pub depth: u32,
    /// How many of its direct Sub-tasks are closed.
    pub child_done: u32,
    /// How many direct Sub-tasks it has: the `⤷ done/total` count.
    pub child_total: u32,
    /// The title (without Markdown marks) of the live parent of a Sub-task shown flat, for the
    /// "↳ Parent" word on its second line: Today, Upcoming, and a Sub-task whose parent is not in
    /// its view.
    pub parent_title: Option<String>,
}

/// A run of rows under one heading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WidgetGroup {
    /// `Overdue`, `Today`, a day...
    pub heading: Option<String>,
    /// Red for Overdue.
    pub tone: Tone,
    /// The heading carries the red "Reschedule" link: the Overdue group of Today and Upcoming.
    pub reschedule: bool,
    /// Its Tasks, in the app's order.
    pub rows: Vec<WidgetRow>,
}

/// What shows when there is nothing to list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EmptyState {
    /// The big line.
    pub title: String,
    /// The helpful line under it.
    pub line: String,
}

/// A view as the widget draws it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WidgetSnapshot {
    /// The view's name as asked for (`today`, `list:<id>`).
    pub view: String,
    /// Settings ▸ Theme (`system`, `light`, `dark`, `oled`): what "Same as app" follows. The theme
    /// is a Device setting, so the app's bridge fills it in; empty here.
    pub app_theme: String,
    /// The header's name for it.
    pub title: String,
    /// Rows by heading; empty when `empty` is set.
    pub groups: Vec<WidgetGroup>,
    /// Set when there is nothing to list.
    pub empty: Option<EmptyState>,
}

/// The rows' facts shared by every row of one snapshot.
struct Context<'a> {
    local: &'a LocalNow,
    format: TimeFormat,
    lists: HashMap<String, TodoList>,
}

impl Context<'_> {
    /// `show_list` in a view that mixes places; `day_said` when the group's heading already
    /// names the day the rows are due.
    fn row(&self, task: &Task, show_list: bool, day_said: bool) -> WidgetRow {
        WidgetRow {
            id: task.id.clone(),
            title: plain_title(&task.title),
            ring: match task.priority {
                1 => "p1",
                2 => "p2",
                3 => "p3",
                _ => "none",
            },
            overdue: task
                .due_date
                .as_deref()
                .is_some_and(|d| d < self.local.today.as_str()),
            date: self.date(task, day_said),
            repeats: task.repeat_freq.is_some(),
            has_notes: !task.notes.trim().is_empty(),
            comments: task.comment_count,
            list: show_list.then(|| self.row_list(task)).flatten(),
            parent_id: task.parent_id.clone(),
            depth: task.depth,
            child_done: task.child_done,
            child_total: task.child_total,
            parent_title: task.parent_title.as_deref().map(plain_title),
        }
    }

    /// The row's date line: the app's word and colour for the day, then the time. A time that has
    /// passed today is red, as in the app.
    fn date(&self, task: &Task, day_said: bool) -> Option<WidgetDate> {
        let due = task.due_date.as_deref();
        let day = due
            .filter(|_| !day_said)
            .map(|d| when_look(d, &self.local.today));
        let time = task.due_time.as_deref();
        let passed = due == Some(self.local.today.as_str())
            && time.is_some_and(|t| t < self.local.now.as_str());
        let tone = match &day {
            _ if passed => Tone::Overdue,
            Some((_, tone)) => *tone,
            None => Tone::Normal,
        };
        let time_only = day.is_none() && time.is_some();
        let parts: Vec<String> = [
            day.map(|(label, _)| label),
            time.map(|t| format_hm(t, self.format)),
        ]
        .into_iter()
        .flatten()
        .collect();
        (!parts.is_empty()).then(|| WidgetDate {
            text: parts.join(" "),
            tone,
            time_only,
        })
    }

    /// The Task's List, or the Inbox. A List that is gone shows nothing.
    fn row_list(&self, task: &Task) -> Option<WidgetRowList> {
        match &task.list_id {
            None => Some(WidgetRowList {
                name: "Inbox".to_owned(),
                emoji: None,
                inbox: true,
            }),
            Some(id) => self.lists.get(id).map(|list| WidgetRowList {
                name: list.name.clone(),
                emoji: list.emoji.clone().filter(|e| !e.is_empty()),
                inbox: false,
            }),
        }
    }
}

/// The List chip's text: emoji and name.
fn chip(emoji: Option<&str>, name: &str) -> String {
    match emoji {
        Some(e) if !e.is_empty() => format!("{e} {name}"),
        _ => name.to_owned(),
    }
}

pub(crate) fn list_chip(list: &TodoList) -> String {
    chip(list.emoji.as_deref(), &list.name)
}

/// A List the setup screen can offer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WidgetList {
    /// The List's id: what `list:<id>` names.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its emoji, if it has one.
    pub emoji: Option<String>,
    /// Emoji and name together, as a chip or a title.
    pub label: String,
}

/// What the setup screen needs: the Lists to pick from, and the app's theme to dress itself in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WidgetLists {
    /// Settings ▸ Theme (`system`, `light`, `dark`, `oled`). A Device setting: the app's bridge
    /// fills it in; empty here.
    pub app_theme: String,
    /// The Lists in the sidebar's order.
    pub lists: Vec<WidgetList>,
}

/// The Lists for the setup screen, in the order the sidebar shows them.
pub fn lists(conn: &Connection) -> AppResult<WidgetLists> {
    let prefs = ViewPrefs::read(conn)?;
    let lists = ordered_lists(conn, prefs.lists_sort)?
        .into_iter()
        .map(|e| WidgetList {
            label: list_chip(&e.list),
            id: e.list.id,
            name: e.list.name,
            emoji: e.list.emoji,
        })
        .collect();
    Ok(WidgetLists {
        app_theme: String::new(),
        lists,
    })
}

/// Whether saving `keys` of Module `module` changes what the Todo widget draws: the app's theme,
/// the time format and week start, and how Todo views group and sort.
pub fn settings_affect_widget(module: &str, keys: &[String]) -> bool {
    let draws = |key: &str| match module {
        "core" => matches!(key, "theme" | "time_format" | "week_start"),
        crate::MODULE_ID => crate::arrange::PREF_KEYS.contains(&key),
        _ => false,
    };
    keys.iter().any(|k| draws(k))
}

/// Builds `view` for the widget as of `local`. A List that no longer exists is `NotFound`.
pub fn snapshot(
    conn: &Connection,
    view: &WidgetView,
    local: &LocalNow,
) -> AppResult<WidgetSnapshot> {
    local.check()?;
    let format = TimeFormat::read(conn)?;
    let lists = list_repo::all(conn)?
        .into_iter()
        .map(|l| (l.id.clone(), l))
        .collect();
    let cx = Context {
        local,
        format,
        lists,
    };
    let mut snap = match view {
        WidgetView::Today => today_snapshot(conn, &cx)?,
        WidgetView::Upcoming => upcoming_snapshot(conn, &cx)?,
        WidgetView::Inbox => inbox_snapshot(conn, &cx)?,
        WidgetView::All => all_snapshot(conn, &cx)?,
        WidgetView::List(id) => list_snapshot(conn, &cx, id)?,
    };
    snap.view = view.name();
    Ok(snap)
}

/// The Overdue run of one snapshot: red heading, then its rows.
fn overdue_group(rows: Vec<WidgetRow>) -> Option<WidgetGroup> {
    (!rows.is_empty()).then(|| WidgetGroup {
        heading: Some("Overdue".to_owned()),
        tone: Tone::Overdue,
        reschedule: true,
        rows,
    })
}

fn today_snapshot(conn: &Connection, cx: &Context<'_>) -> AppResult<WidgetSnapshot> {
    let app = today(conn, cx.local)?;
    let (mut late, mut due) = (Vec::new(), Vec::new());
    for group in &app.groups {
        if group.key == GroupKey::Overdue {
            late.extend(group.tasks.iter().map(|t| cx.row(t, true, false)));
        } else {
            // The app may split Today by Priority or List; the widget shows one run, in that order.
            due.extend(group.tasks.iter().map(|t| cx.row(t, true, true)));
        }
    }
    let mut groups = Vec::new();
    groups.extend(overdue_group(late));
    if !due.is_empty() {
        groups.push(WidgetGroup {
            heading: Some("Today".to_owned()),
            tone: Tone::Normal,
            reschedule: false,
            rows: due,
        });
    }
    let empty = if groups.is_empty() {
        let line = match counts(conn, cx.local)?.next {
            Some(next) => next_line(&next, cx),
            None => "Anything to add?".to_owned(),
        };
        Some(EmptyState {
            title: "No tasks".to_owned(),
            line,
        })
    } else {
        None
    };
    Ok(finish("Today".to_owned(), groups, empty))
}

/// Overdue, then today and each day of the next seven, empty ones too, so it is never empty.
/// Always by day, in the app's date order.
fn upcoming_snapshot(conn: &Connection, cx: &Context<'_>) -> AppResult<WidgetSnapshot> {
    let (late, days) = week_ahead(conn, cx.local, UPCOMING_DAYS)?;
    let mut groups = Vec::new();
    groups.extend(overdue_group(
        late.iter().map(|t| cx.row(t, true, false)).collect(),
    ));
    groups.extend(days.iter().map(|(date, tasks)| WidgetGroup {
        heading: Some(day_heading(date, &cx.local.today)),
        tone: Tone::Normal,
        reschedule: false,
        rows: tasks.iter().map(|t| cx.row(t, true, true)).collect(),
    }));
    Ok(finish("Upcoming".to_owned(), groups, None))
}

/// The Inbox as the app groups and sorts it, then its "No date, in a List" group.
fn inbox_snapshot(conn: &Connection, cx: &Context<'_>) -> AppResult<WidgetSnapshot> {
    let app = inbox(conn, cx.local)?;
    let mut shown = app.groups;
    parents_only(&mut shown);
    let groups = shown
        .iter()
        .map(|g| {
            // Tasks in the Inbox have no List to name; the undated ones in a List do.
            let show_list = g.key == GroupKey::NoDateInList;
            cx.group(g, show_list)
        })
        .collect::<Vec<_>>();
    let empty = EmptyState {
        title: "Inbox zero".to_owned(),
        line: "Everything has a List".to_owned(),
    };
    Ok(listed("Inbox".to_owned(), groups, empty))
}

/// Every open Task by List, the Inbox first, in the sidebar's order of Lists.
fn all_snapshot(conn: &Connection, cx: &Context<'_>) -> AppResult<WidgetSnapshot> {
    let prefs = ViewPrefs::read(conn)?;
    let lists: Vec<TodoList> = ordered_lists(conn, prefs.lists_sort)?
        .into_iter()
        .map(|e| e.list)
        .collect();
    let ctx = GroupContext {
        lists: &lists,
        today: &cx.local.today,
    };
    let mut tasks = repo::inbox(conn)?;
    tasks.extend(repo::open_in_lists(conn)?);
    let mut shown = group_tasks(tasks, GroupBy::List, &ctx, &compare(TaskSort::Manual));
    parents_only(&mut shown);
    let groups = shown.iter().map(|g| cx.group(g, false)).collect::<Vec<_>>();
    let empty = EmptyState {
        title: "No open Tasks".to_owned(),
        line: "Everything is done".to_owned(),
    };
    Ok(listed("All".to_owned(), groups, empty))
}

/// One List, grouped and sorted as its own page does.
fn list_snapshot(conn: &Connection, cx: &Context<'_>, id: &str) -> AppResult<WidgetSnapshot> {
    let list = list_repo::get(conn, id)?.ok_or(TodoError::ListNotFound)?;
    let ctx = GroupContext {
        lists: &[],
        today: &cx.local.today,
    };
    let mut shown = group_tasks(
        repo::open_in_list(conn, id)?,
        list.group_by,
        &ctx,
        &compare(list.task_sort),
    );
    parents_only(&mut shown);
    let groups = shown.iter().map(|g| cx.group(g, false)).collect::<Vec<_>>();
    let title = list_chip(&list);
    let empty = EmptyState {
        title: "No open Tasks".to_owned(),
        line: format!("in {title}"),
    };
    Ok(listed(title, groups, empty))
}

/// List, Inbox and All show parents only (ADR 0029): a Sub-task whose parent shows in its group
/// is left out, and the parent's `⤷ done/total` counts it. A Sub-task whose parent is not in
/// the group (another group, a closed parent) stays as a flat row with the parent's name.
fn parents_only(groups: &mut [TaskGroup]) {
    // `nest` links a row to the parent shown above it in the same group, none otherwise.
    crate::service::nest_groups(groups);
    for group in groups {
        group.tasks.retain(|t| t.parent_id.is_none());
    }
}

impl Context<'_> {
    /// One of the app's groups as the widget shows it. Empty groups are dropped by the callers
    /// through `listed`.
    fn group(&self, group: &TaskGroup, show_list: bool) -> WidgetGroup {
        let (heading, tone) = self.heading(&group.key);
        let day_said = matches!(
            group.key,
            GroupKey::Day { .. }
                | GroupKey::Due {
                    bucket: DueBucket::Today | DueBucket::Tomorrow
                }
        );
        WidgetGroup {
            heading,
            tone,
            reschedule: false,
            rows: group
                .tasks
                .iter()
                .map(|t| self.row(t, show_list, day_said))
                .collect(),
        }
    }

    /// What heads a group, in the app's words.
    fn heading(&self, key: &GroupKey) -> (Option<String>, Tone) {
        let plain = |text: &str| (Some(text.to_owned()), Tone::Normal);
        match key {
            GroupKey::Plain => (None, Tone::Normal),
            GroupKey::Overdue => (Some("Overdue".to_owned()), Tone::Overdue),
            GroupKey::Priority { priority: 4 } => plain("No priority"),
            GroupKey::Priority { priority } => (Some(format!("P{priority}")), Tone::Normal),
            GroupKey::List { list_id: None } => plain("Inbox"),
            GroupKey::List { list_id: Some(id) } => {
                (self.lists.get(id).map(list_chip), Tone::Normal)
            }
            GroupKey::Day { date } if *date == self.local.today => plain("Today"),
            GroupKey::Day { date } => (Some(day_heading(date, &self.local.today)), Tone::Normal),
            GroupKey::Due { bucket } => match bucket {
                DueBucket::Overdue => (Some("Overdue".to_owned()), Tone::Overdue),
                DueBucket::Today => plain("Today"),
                DueBucket::Tomorrow => plain("Tomorrow"),
                DueBucket::Week => plain("Next 7 days"),
                DueBucket::Later => plain("Later"),
                DueBucket::NoDate => plain("No date"),
            },
            GroupKey::NoDateInList => plain("No date, in a List"),
        }
    }
}

/// A snapshot of the groups that have Tasks, or `empty` when none has.
fn listed(title: String, mut groups: Vec<WidgetGroup>, empty: EmptyState) -> WidgetSnapshot {
    groups.retain(|g| !g.rows.is_empty());
    let empty = groups.is_empty().then_some(empty);
    finish(title, groups, empty)
}

fn finish(title: String, groups: Vec<WidgetGroup>, empty: Option<EmptyState>) -> WidgetSnapshot {
    WidgetSnapshot {
        // `snapshot` names the view and the app's theme.
        view: String::new(),
        app_theme: String::new(),
        title,
        groups,
        empty,
    }
}

/// `Next: Dentist, tomorrow 11:00`.
fn next_line(next: &Task, cx: &Context<'_>) -> String {
    let day = next
        .due_date
        .as_deref()
        .map(|d| row_date_label(d, &cx.local.today))
        // "Tomorrow" reads as part of a sentence in lower case; weekdays and dates do not.
        .map(|d| if d == "Tomorrow" { "tomorrow".to_owned() } else { d });
    // The time never breaks before its AM or PM on a narrow widget.
    let time = next
        .due_time
        .as_deref()
        .map(|t| format_hm(t, cx.format).replace(' ', "\u{a0}"));
    let when = [day, time]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    format!("Next: {}, {when}", plain_title(&next.title))
}
