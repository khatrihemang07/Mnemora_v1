//! Due dates and the date views: setting a Task's When, moving Overdue Tasks, and the ready-made
//! groups behind Today and Upcoming. The UI says what today is (`LocalNow`); nothing here reads a
//! clock for dates. Task text must never reach a log line.

use std::cmp::Ordering;

use mnemora_core::changelog::ChangeOp;
use mnemora_core::error::AppResult;
use mnemora_core::util::now_ms;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::arrange::{GroupBy, GroupContext, GroupKey, TaskGroup, ViewPrefs, group_tasks};
use crate::error::TodoError;
use crate::list_service::ordered_lists;
use crate::recurrence::{RepeatRule, Rule};
use crate::repeat::rule_of;
use crate::repo;
use crate::service::record_at;
use crate::subtask;
use crate::task::{Task, TaskState};
use crate::when::{LocalNow, add_days, resolve_when, validate_date, validate_time};

/// Today: what is late, what is due, and what is already done.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct TodayView {
    /// How today's Tasks are grouped (a Preference).
    pub group_by: GroupBy,
    /// Overdue on top (open Tasks due before today, oldest date first), then today's Tasks in
    /// groups: timed ones by time, then the rest in manual order, a more urgent Priority first
    /// inside one time block. A timed Task whose time has passed stays here. Priority groups
    /// appear only when some Task due today has a Priority.
    pub groups: Vec<TaskGroup>,
    /// Tasks done today, earliest first. Won't do is not counted.
    pub done: Vec<Task>,
    /// Overdue, due and done today together: the "of M" in "N of M done".
    pub total: u32,
}

/// How many Tasks `TodoCounts::card` shows at most.
pub const CARD_TASKS: usize = 5;

/// What the badge and the Home card show, in one read.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct TodoCounts {
    /// Open Tasks due today.
    pub due_today: u32,
    /// Open Tasks due before today: the badge turns red while this is above zero.
    pub overdue: u32,
    /// Up to five of the open Tasks due today, in Today's order (timed ones first).
    pub card: Vec<Task>,
    /// The soonest open Task due after today, for "Nothing due today · next: ...".
    pub next: Option<Task>,
    /// Whether any Task exists, done or not: false only on a first run.
    pub any_tasks: bool,
}

/// Upcoming: Overdue on top, then the Tasks from today on in groups.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct UpcomingView {
    /// How the coming Tasks are grouped (a Preference): by day unless changed.
    pub group_by: GroupBy,
    /// Overdue first, then the groups. By day, only days that have Tasks (today included), earliest first; inside
    /// any group Tasks run by date, timed ones by time, then the manual order.
    pub groups: Vec<TaskGroup>,
}

/// The number of open Tasks due on one date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct DayCount {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// Open Tasks due that day.
    pub count: u32,
}

/// A Task's Due date, time and Repeat as they were, for Undo. A past date can only come back this
/// way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DueChange {
    /// The Task.
    pub id: String,
    /// Due date, `YYYY-MM-DD`.
    pub due_date: Option<String>,
    /// Due time, `HH:MM`.
    pub due_time: Option<String>,
    /// The Repeat, which goes with the date.
    pub repeat: Option<RepeatRule>,
}

/// Timed Tasks first, by time; then the rest. Within one time block (the same time, or no time)
/// the more urgent Priority goes first; ties keep the manual order.
fn in_day(a: &Task, b: &Task) -> Ordering {
    let by_time = match (&a.due_time, &b.due_time) {
        (Some(x), Some(y)) => x.cmp(y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    };
    by_time
        .then_with(|| a.priority.cmp(&b.priority))
        .then_with(|| a.sort_key.cmp(&b.sort_key))
        .then_with(|| a.id.cmp(&b.id))
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// A Task's Repeat as it is stored, settled.
fn stored_rule(task: &Task) -> AppResult<Option<Rule>> {
    rule_of(task)
}

/// Puts a new When and Repeat on a Task in memory and says whether anything changed. Without a
/// date there is no Repeat. A month or year Repeat keeps to the day of the month of its date, so
/// a new date is the new anchor; `keep_day` leaves the day it has.
pub(crate) fn assign_when(
    task: &mut Task,
    date: Option<String>,
    time: Option<String>,
    rule: Option<Rule>,
    keep_day: bool,
) -> AppResult<bool> {
    let rule = match (&date, rule) {
        (Some(date), Some(rule)) if !(keep_day && rule.has_day()) => Some(rule.anchored_on(date)),
        (Some(_), rule) => rule,
        (None, _) => None,
    };
    let wire = rule.map(Rule::to_wire);
    let before = stored_rule(task)?.map(Rule::to_wire);
    if task.due_date == date && task.due_time == time && before == wire {
        return Ok(false);
    }
    task.due_date = date;
    task.due_time = time;
    task.repeat_freq = wire.as_ref().map(|r| r.freq.clone());
    task.repeat_every = wire.as_ref().map(|r| r.every);
    task.repeat_days = wire.as_ref().and_then(|r| r.days);
    task.repeat_mode = wire.map(|r| r.mode);
    Ok(true)
}

/// Writes a new When and Repeat onto an open Task; logs it unless nothing changes. Returns
/// whether it did.
fn apply(
    conn: &Connection,
    task: &mut Task,
    date: Option<String>,
    time: Option<String>,
    rule: Option<Rule>,
    keep_day: bool,
) -> AppResult<bool> {
    if !assign_when(task, date, time, rule, keep_day)? {
        return Ok(false);
    }
    task.updated_at = now_ms();
    repo::update_when(conn, task)?;
    record_at(conn, task, ChangeOp::Update, None)?;
    Ok(true)
}

/// Turns a pick into what a Task stores: a time without a date means today if still ahead,
/// otherwise tomorrow; a Repeat without a date gives the first day it lands on; past dates are
/// refused.
pub(crate) fn settle_when(
    date: Option<&str>,
    time: Option<&str>,
    repeat: Option<&RepeatRule>,
    local: &LocalNow,
) -> AppResult<(Option<String>, Option<String>, Option<Rule>)> {
    let rule = repeat.map(RepeatRule::check).transpose()?;
    let (date, time) = match (date, rule) {
        (None, Some(rule)) => {
            local.check()?;
            let time = time.map(validate_time).transpose()?.map(str::to_owned);
            let first = rule
                .first_match(&local.today)
                .ok_or(TodoError::Validation("Not a valid date"))?;
            (Some(first), time)
        }
        _ => resolve_when(date, time, local)?,
    };
    Ok((date, time, rule))
}

/// Sets a Task's Due date, time and Repeat, or clears them (no date, no time, no Repeat). A time
/// without a date means today if still ahead, otherwise tomorrow; a Repeat without a date gives
/// the first day it lands on. A past date is refused, unless it is the Task's own date and time,
/// which are kept (so an Overdue Task can stop repeating). Setting what is already there changes and
/// logs nothing. A date changed by hand is the new anchor of its Repeat; removing the date
/// removes the Repeat.
pub fn set_when(
    conn: &mut Connection,
    id: &str,
    date: Option<&str>,
    time: Option<&str>,
    repeat: Option<&RepeatRule>,
    local: &LocalNow,
) -> AppResult<Task> {
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut task = repo::get(&tx, id)?.ok_or(TodoError::TaskNotFound)?;
    // Only a new pick is held to "not in the past": what the Task already has may stay.
    let kept =
        date.is_some() && task.due_date.as_deref() == date && task.due_time.as_deref() == time;
    let (date, time, rule) = if kept {
        local.check()?;
        let rule = repeat.map(RepeatRule::check).transpose()?;
        (task.due_date.clone(), task.due_time.clone(), rule)
    } else {
        settle_when(date, time, repeat, local)?
    };
    if task.state != TaskState::Open {
        return Err(TodoError::Validation("That Task is already closed").into());
    }
    let keep_day = task.due_date == date;
    apply(&tx, &mut task, date, time, rule, keep_day)?;
    tx.commit()?;
    Ok(task)
}

/// Puts Due dates and times back as they were (Undo), past dates included. Tasks that are gone
/// are skipped. Each change is logged.
pub fn restore_when(conn: &mut Connection, changes: &[DueChange]) -> AppResult<Vec<Task>> {
    let mut rules = Vec::with_capacity(changes.len());
    for c in changes {
        c.due_date.as_deref().map(validate_date).transpose()?;
        c.due_time.as_deref().map(validate_time).transpose()?;
        if c.due_time.is_some() && c.due_date.is_none() {
            return Err(TodoError::Validation("A time needs a date").into());
        }
        rules.push(c.repeat.as_ref().map(RepeatRule::check).transpose()?);
    }
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut restored = Vec::with_capacity(changes.len());
    for (c, rule) in changes.iter().zip(rules) {
        let Some(mut task) = repo::get(&tx, &c.id)? else {
            continue;
        };
        subtask::unreset_below(&tx, &task, now_ms())?;
        apply(
            &tx,
            &mut task,
            c.due_date.clone(),
            c.due_time.clone(),
            rule,
            true,
        )?;
        restored.push(task);
    }
    tx.commit()?;
    Ok(restored)
}

/// What Reschedule sets on every Overdue Task.
#[derive(Debug, Clone, Copy, Default)]
pub struct Reschedule<'a> {
    /// The new Due date (today or later); `None` with no time or Repeat clears the date, time and
    /// Repeat (No date).
    pub date: Option<&'a str>,
    /// A time for every Task; `None` leaves each Task's own time.
    pub time: Option<&'a str>,
    /// A Repeat for every Task; `None` leaves each Task's own rule, counted from the new date.
    pub repeat: Option<&'a RepeatRule>,
}

/// What Reschedule did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct Rescheduled {
    /// How many Tasks changed.
    pub moved: u32,
    /// The date they now have after settling the pick (a time alone or a Repeat alone is dated),
    /// or none when their dates were cleared. The toast names it.
    pub date: Option<String>,
}

/// Reschedules every Overdue Task (see [`Reschedule`]) in one transaction, logging each change.
/// Nothing overdue changes nothing. A pick is settled as for one Task (`settle_when`): a past date
/// is refused, a time or Repeat without a date is dated.
pub fn move_overdue(
    conn: &mut Connection,
    to: Reschedule<'_>,
    local: &LocalNow,
) -> AppResult<Rescheduled> {
    let (date, time, rule) = settle_when(to.date, to.time, to.repeat, local)?;
    let tx = mnemora_core::db::Scope::begin(conn)?;
    let mut moved = 0;
    for mut task in repo::overdue(&tx, &local.today)? {
        let (time, rule) = if date.is_some() {
            let rule = match rule {
                Some(picked) => Some(picked),
                None => stored_rule(&task)?,
            };
            (time.clone().or_else(|| task.due_time.clone()), rule)
        } else {
            (None, None)
        };
        if apply(&tx, &mut task, date.clone(), time, rule, false)? {
            moved += 1;
        }
    }
    tx.commit()?;
    Ok(Rescheduled { moved, date })
}

/// The toast after Reschedule: `Scheduled for Tue 15 Dec.`, or `Date removed.` for No date. The
/// app's `rescheduledMessage` says the same.
pub fn rescheduled_message(date: Option<&str>) -> String {
    date.map_or_else(
        || "Date removed.".to_owned(),
        |d| format!("Scheduled for {}.", crate::history::day_text(d)),
    )
}

/// The group of Tasks that are late, which only reorders: Overdue never takes a past date.
fn overdue_group(tasks: Vec<Task>) -> Option<TaskGroup> {
    (!tasks.is_empty()).then(|| TaskGroup {
        key: GroupKey::Overdue,
        adopt: Vec::new(),
        tasks,
    })
}

/// Today's groups. Overdue is only ever by date: a Task due today stays in Today when its time
/// has passed.
pub fn today(conn: &Connection, local: &LocalNow) -> AppResult<TodayView> {
    local.check()?;
    let prefs = ViewPrefs::read(conn)?;
    let (start, end) = local.today_range_ms()?;
    let (mut overdue, mut tasks) = (Vec::new(), Vec::new());
    for task in repo::open_dated(conn)? {
        match task
            .due_date
            .as_deref()
            .map(|d| d.cmp(local.today.as_str()))
        {
            Some(Ordering::Less) => overdue.push(task),
            Some(Ordering::Equal) => tasks.push(task),
            _ => {}
        }
    }
    overdue.sort_by(by_date_then_day);
    let done = repo::done_between(conn, start, end)?;
    let total = count(overdue.len() + tasks.len() + done.len());
    // Priority groups only mean something when a Task has a Priority.
    let by = match prefs.group_today {
        GroupBy::Priority if tasks.iter().all(|t| t.priority == 4) => GroupBy::None,
        by => by,
    };
    let lists = ordered_lists(conn, prefs.lists_sort)?;
    let lists: Vec<_> = lists.into_iter().map(|e| e.list).collect();
    let ctx = GroupContext {
        lists: &lists,
        today: &local.today,
    };
    let day = GroupKey::Day {
        date: local.today.clone(),
    };
    let mut groups: Vec<TaskGroup> = overdue_group(overdue).into_iter().collect();
    for mut group in group_tasks(tasks, by, &ctx, &in_day) {
        // Everything here is due today; the plain group is that day.
        if group.key == GroupKey::Plain {
            group.key = day.clone();
        }
        group.adopt.insert(0, day.clone());
        groups.push(group);
    }
    Ok(TodayView {
        group_by: prefs.group_today,
        groups,
        done,
        total,
    })
}

/// The counts behind Todo's badge and the Home card. The badge is `due_today + overdue`.
pub fn counts(conn: &Connection, local: &LocalNow) -> AppResult<TodoCounts> {
    local.check()?;
    let (overdue, due_today) = repo::due_counts(conn, &local.today)?;
    let (mut today, mut later) = (Vec::new(), Vec::new());
    for task in repo::open_dated(conn)? {
        match task
            .due_date
            .as_deref()
            .map(|d| d.cmp(local.today.as_str()))
        {
            Some(Ordering::Equal) => today.push(task),
            Some(Ordering::Greater) => later.push(task),
            _ => {}
        }
    }
    today.sort_by(in_day);
    today.truncate(CARD_TASKS);
    later.sort_by(by_date_then_day);
    let any_tasks = conn.query_row("SELECT EXISTS (SELECT 1 FROM todo_tasks)", [], |r| {
        r.get::<_, bool>(0)
    })?;
    Ok(TodoCounts {
        due_today,
        overdue,
        card: today,
        next: later.into_iter().next(),
        any_tasks,
    })
}

pub(crate) fn by_date_then_day(a: &Task, b: &Task) -> Ordering {
    a.due_date.cmp(&b.due_date).then_with(|| in_day(a, b))
}

/// Upcoming's groups: Overdue, then the Tasks from today on.
pub fn upcoming(conn: &Connection, local: &LocalNow) -> AppResult<UpcomingView> {
    local.check()?;
    let prefs = ViewPrefs::read(conn)?;
    let mut overdue = Vec::new();
    let mut future = Vec::new();
    for task in repo::open_dated(conn)? {
        match task
            .due_date
            .as_deref()
            .map(|d| d.cmp(local.today.as_str()))
        {
            Some(Ordering::Less) => overdue.push(task),
            Some(Ordering::Greater | Ordering::Equal) => future.push(task),
            _ => {}
        }
    }
    overdue.sort_by(by_date_then_day);
    let lists: Vec<_> = ordered_lists(conn, prefs.lists_sort)?
        .into_iter()
        .map(|e| e.list)
        .collect();
    let ctx = GroupContext {
        lists: &lists,
        today: &local.today,
    };
    let mut groups: Vec<TaskGroup> = overdue_group(overdue).into_iter().collect();
    groups.extend(group_tasks(
        future,
        prefs.group_upcoming,
        &ctx,
        &by_date_then_day,
    ));
    Ok(UpcomingView {
        group_by: prefs.group_upcoming,
        groups,
    })
}

/// One day of the Todo widget's Upcoming: `YYYY-MM-DD` and what is due on it.
pub(crate) type DayAhead = (String, Vec<Task>);

/// Upcoming as the Todo widget draws it: the Overdue Tasks, then every day from today up to
/// `days` ahead with what is due on it, empty days included. Always by day and in the date order,
/// whatever the Upcoming Preference says.
pub(crate) fn week_ahead(
    conn: &Connection,
    local: &LocalNow,
    days: i64,
) -> AppResult<(Vec<Task>, Vec<DayAhead>)> {
    local.check()?;
    let mut ahead = (0..=days)
        .map(|n| add_days(&local.today, n).map(|date| (date, Vec::new())))
        .collect::<Option<Vec<DayAhead>>>()
        .ok_or(TodoError::Validation("Not a valid date"))?;
    let mut overdue = Vec::new();
    for task in repo::open_dated(conn)? {
        let Some(due) = task.due_date.as_deref() else {
            continue;
        };
        if due < local.today.as_str() {
            overdue.push(task);
        } else if let Some((_, tasks)) = ahead.iter_mut().find(|(date, _)| date == due) {
            tasks.push(task);
        }
    }
    overdue.sort_by(by_date_then_day);
    for (_, tasks) in &mut ahead {
        tasks.sort_by(by_date_then_day);
    }
    Ok((overdue, ahead))
}

/// Open Tasks per date in `[from, to]` (only dates that have any), leaving out one Task: the When
/// picker's dots, which should not count the Task being dated.
pub fn day_counts(
    conn: &Connection,
    from: &str,
    to: &str,
    exclude: Option<&str>,
) -> AppResult<Vec<DayCount>> {
    validate_date(from)?;
    validate_date(to)?;
    if from > to {
        return Err(TodoError::Validation("The range ends before it starts").into());
    }
    Ok(repo::day_counts(conn, from, to, exclude)?
        .into_iter()
        .map(|(date, count)| DayCount { date, count })
        .collect())
}
