//! The Todo widget's Date sheet: the app's When sheet (`WhenSheet.svelte`, without Custom repeat)
//! as data. The Todo widget sends what is picked and what was just done; the reply is the new pick
//! and every word, day and menu entry to draw, so Kotlin does no date or wording logic. Nothing
//! here writes: the pick reaches the Task through `add`'s `hand`. Task text must never reach a log
//! line.

use std::collections::HashMap;
use std::fmt::Write as _;

use mnemora_core::error::AppResult;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::capture::parse_text;
use crate::parse::ParseRequest;
use crate::recurrence::RepeatRule;
use crate::schedule::day_counts;
use crate::when::{LocalNow, validate_date, validate_time};
use crate::when_sheet_rules::{
    FIRST_MONTHS, MAX_MONTHS, QuickRow, RepeatOption, info_line, months, open_week, pick_text,
    quick_rows, repeat_options, rings, short_repeat_label, time_suggestions, when_from_parse,
};
use crate::widget_text::{TimeFormat, WeekStart, day_text, format_hm, weekday_index};

/// A date, time and Repeat.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pick {
    /// `YYYY-MM-DD`.
    #[serde(default)]
    pub date: Option<String>,
    /// `HH:MM`.
    #[serde(default)]
    pub time: Option<String>,
    /// The Repeat.
    #[serde(default)]
    pub repeat: Option<RepeatRule>,
}

impl Pick {
    fn check(&self) -> AppResult<()> {
        self.date.as_deref().map(validate_date).transpose()?;
        self.time.as_deref().map(validate_time).transpose()?;
        self.repeat.as_ref().map(RepeatRule::check).transpose()?;
        Ok(())
    }

    /// A time or a Repeat on no date dates the pick today.
    fn date_if_none(&mut self, today: &str) {
        self.date.get_or_insert_with(|| today.to_owned());
    }
}

/// What was just done in the sheet.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SheetAction {
    /// A quick row or a day of the calendar; null is No date.
    Day {
        /// The day.
        date: Option<String>,
    },
    /// The Time sheet, or the time chip's ×.
    Time {
        /// The time; null removes it.
        time: Option<String>,
    },
    /// The Repeat menu, or the Repeat chip's ×.
    Repeat {
        /// The Repeat; null removes it.
        repeat: Option<RepeatRule>,
    },
    /// The field's text, on every change.
    Typed {
        /// All of it.
        text: String,
    },
}

const fn first_months() -> u32 {
    FIRST_MONTHS
}

/// One look at the sheet.
#[derive(Debug, Clone, Deserialize)]
pub struct SheetRequest {
    /// The Task the date is for, left out of the calendar's counts, as the app's When sheet does.
    #[serde(default)]
    pub exclude: Option<String>,
    /// What the Task had when the sheet opened (`parse`'s `fields`).
    pub value: Pick,
    /// The pick so far; left out on opening, which starts from `value`, or Today when undated.
    pub selection: Option<Pick>,
    /// What was just done, applied to the pick.
    pub action: Option<SheetAction>,
    /// Reschedule mode: opens with nothing picked and always offers "No date", because it
    /// clears many Tasks at once.
    #[serde(default)]
    pub always_clear: bool,
    /// The first month wanted, 0 being this one.
    #[serde(default)]
    pub month_from: u32,
    /// How many months.
    #[serde(default = "first_months")]
    pub month_count: u32,
    /// The device's clock.
    pub local: LocalNow,
}

/// One day of the calendar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
// A flat record for the Todo widget to draw: each flag is its own look.
#[allow(clippy::struct_excessive_bools)]
pub struct SheetDay {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// The number drawn.
    pub day: u32,
    /// Today.
    pub today: bool,
    /// Saturday or Sunday.
    pub weekend: bool,
    /// The pick.
    pub selected: bool,
    /// Open Tasks due then.
    pub tasks: u32,
    /// The Repeat lands here.
    pub ring: bool,
    /// What a screen reader says.
    pub label: String,
}

/// One month of the calendar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetMonth {
    /// `YYYY-MM`.
    pub key: String,
    /// `December 2026`.
    pub title: String,
    /// Rows of seven; null is a blank (past, or another month's day).
    pub weeks: Vec<Vec<Option<SheetDay>>>,
}

/// The Repeat menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RepeatMenu {
    /// The presets.
    pub options: Vec<RepeatOption>,
    /// A Repeat is picked, so Clear is offered.
    pub clear: bool,
}

/// Everything the sheet draws.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SheetModel {
    /// The pick after the action: send it back, and on Save into `add`'s `hand`.
    pub selection: Pick,
    /// The field's text for the pick.
    pub field_text: String,
    /// The typed text could not be read: keep it on show with a warning, and do not save.
    pub typed_unreadable: bool,
    /// The quick rows, in order.
    pub quick: Vec<QuickRow>,
    /// `Sat 12 Dec · 2 tasks`.
    pub info: String,
    /// The column letters.
    pub weekdays: [&'static str; 7],
    /// The months asked for.
    pub months: Vec<SheetMonth>,
    /// There are months after these.
    pub more_months: bool,
    /// The week row (counted from the first month) the sheet opens through; null past month 0.
    pub open_week: Option<usize>,
    /// The time chip, or null for "Add time".
    pub time_chip: Option<String>,
    /// The Repeat chip, or null for "Repeat".
    pub repeat_chip: Option<String>,
    /// The Repeat menu for the picked day.
    pub repeat_menu: RepeatMenu,
}

/// Reads the field's text with the capture box's parser, whatever "Recognise dates in titles" says,
/// and applies it. False when it is not a date or time, or a past date.
fn apply_typed(
    conn: &Connection,
    text: &str,
    pick: &mut Pick,
    local: &LocalNow,
    week_start: WeekStart,
) -> AppResult<bool> {
    if text.trim().is_empty() {
        return Ok(true);
    }
    let parsed = parse_text(
        conn,
        &ParseRequest {
            text: text.to_owned(),
            ignored: Vec::new(),
            prefer: HashMap::new(),
            frozen: Vec::new(),
            today: local.today.clone(),
            now: local.now.clone(),
            week_start: week_start.as_str().to_owned(),
        },
    )?;
    let Some(read) = when_from_parse(text, &parsed) else {
        return Ok(false);
    };
    if read
        .date
        .as_deref()
        .is_some_and(|d| d < local.today.as_str())
    {
        return Ok(false);
    }
    if let Some(date) = read.date {
        pick.date = Some(date);
    }
    pick.date_if_none(&local.today);
    pick.time = read.time.or_else(|| pick.time.take());
    Ok(true)
}

/// Applies `action` to the pick; false when typed text could not be read.
fn apply(
    conn: &Connection,
    action: &SheetAction,
    pick: &mut Pick,
    local: &LocalNow,
    week_start: WeekStart,
) -> AppResult<bool> {
    match action {
        SheetAction::Day { date: None } => *pick = Pick::default(),
        SheetAction::Day { date: Some(date) } => {
            // A past day is not pickable.
            if validate_date(date)? >= local.today.as_str() {
                pick.date = Some(date.clone());
            }
        }
        SheetAction::Time { time } => {
            time.as_deref().map(validate_time).transpose()?;
            pick.date_if_none(&local.today);
            pick.time.clone_from(time);
        }
        SheetAction::Repeat { repeat } => {
            repeat.as_ref().map(RepeatRule::check).transpose()?;
            pick.date_if_none(&local.today);
            pick.repeat.clone_from(repeat);
        }
        SheetAction::Typed { text } => {
            return apply_typed(conn, text, pick, local, week_start);
        }
    }
    Ok(true)
}

/// The calendar part of the model.
struct Calendar {
    months: Vec<SheetMonth>,
    more_months: bool,
    open_week: Option<usize>,
}

/// The months asked for, each day marked with the pick, its open Tasks and the Repeat's rings.
fn calendar(
    conn: &Connection,
    req: &SheetRequest,
    pick: &Pick,
    week_start: WeekStart,
) -> AppResult<Calendar> {
    let today = req.local.today.as_str();
    let date = pick.date.as_deref();
    let from = req.month_from.min(MAX_MONTHS);
    let count = req.month_count.min(MAX_MONTHS - from);
    let blocks = months(today, week_start, from, count);
    let mut drawn = blocks
        .iter()
        .flat_map(|m| &m.weeks)
        .flatten()
        .flatten()
        .map(String::as_str);
    let first = drawn.next();
    let span = first.map(|first| (first, drawn.next_back().unwrap_or(first)));
    let (ringed, counts) = match span {
        Some((first, last)) => {
            let ringed = match (&pick.repeat, date) {
                (Some(rule), Some(date)) => rings(rule, date, today, last),
                _ => Vec::new(),
            };
            let counts: HashMap<String, u32> =
                day_counts(conn, first, last, req.exclude.as_deref())?
                    .into_iter()
                    .map(|c| (c.date, c.count))
                    .collect();
            (ringed, counts)
        }
        None => (Vec::new(), HashMap::new()),
    };

    let cell = |day: &String| {
        let tasks = counts.get(day).copied().unwrap_or(0);
        let ring = ringed.contains(day);
        let mut label = day_text(day, today);
        if tasks > 0 {
            let noun = if tasks == 1 { "Task" } else { "Tasks" };
            // Writing to a String cannot fail.
            let _ = write!(label, ", {tasks} {noun}");
        }
        if ring {
            label.push_str(", repeats");
        }
        SheetDay {
            date: day.clone(),
            day: day.get(8..10).and_then(|d| d.parse().ok()).unwrap_or(0),
            today: day == today,
            weekend: matches!(weekday_index(day), Some(0 | 6)),
            selected: date == Some(day.as_str()),
            tasks,
            ring,
            label,
        }
    };
    Ok(Calendar {
        months: blocks
            .iter()
            .map(|m| SheetMonth {
                key: m.key.clone(),
                title: m.title.clone(),
                weeks: m
                    .weeks
                    .iter()
                    .map(|w| w.iter().map(|d| d.as_ref().map(cell)).collect())
                    .collect(),
            })
            .collect(),
        more_months: from + count < MAX_MONTHS,
        open_week: (from == 0).then(|| open_week(&blocks, &ringed)),
    })
}

/// The sheet for `req`.
pub fn when_sheet(conn: &Connection, req: &SheetRequest) -> AppResult<SheetModel> {
    let local = &req.local;
    local.check()?;
    req.value.check()?;
    let today = local.today.as_str();
    let week_start = WeekStart::read(conn)?;
    let format = TimeFormat::read(conn)?;
    let mut pick = match &req.selection {
        Some(selection) => {
            selection.check()?;
            selection.clone()
        }
        // Reschedule opens with nothing picked: Save does nothing until a day is.
        None if req.always_clear => req.value.clone(),
        None => Pick {
            date: Some(
                req.value
                    .date
                    .clone()
                    .unwrap_or_else(|| local.today.clone()),
            ),
            ..req.value.clone()
        },
    };
    let read = match &req.action {
        Some(action) => apply(conn, action, &mut pick, local, week_start)?,
        None => true,
    };
    let date = pick.date.as_deref();
    // Reschedule: a No date picked on purpose reads "No date" in the field; empty keeps the hint.
    let chose_none = req.always_clear
        && matches!(&req.action, Some(SheetAction::Day { date: None }))
        && date.is_none();

    // The picked day is counted even when its month is not drawn.
    let picked_count = match date {
        Some(d) => day_counts(conn, d, d, req.exclude.as_deref())?
            .first()
            .map_or(0, |c| c.count),
        None => 0,
    };
    let calendar = calendar(conn, req, &pick, week_start)?;

    let menu_date = date.unwrap_or(today);
    Ok(SheetModel {
        field_text: if chose_none {
            "No date".to_owned()
        } else {
            pick_text(
                date,
                pick.time.as_deref(),
                pick.repeat.as_ref(),
                today,
                format,
            )
        },
        typed_unreadable: !read,
        quick: quick_rows(
            today,
            week_start,
            date,
            req.value.date.is_some(),
            req.always_clear,
        ),
        info: info_line(date, today, picked_count),
        weekdays: match week_start {
            WeekStart::Mon => ["M", "T", "W", "T", "F", "S", "S"],
            WeekStart::Sun => ["S", "M", "T", "W", "T", "F", "S"],
        },
        months: calendar.months,
        more_months: calendar.more_months,
        open_week: calendar.open_week,
        time_chip: pick.time.as_deref().map(|t| format_hm(t, format)),
        repeat_chip: pick
            .repeat
            .as_ref()
            .zip(date)
            .map(|(rule, date)| short_repeat_label(rule, date)),
        repeat_menu: RepeatMenu {
            options: repeat_options(menu_date, pick.repeat.as_ref()),
            clear: pick.repeat.is_some(),
        },
        selection: pick,
    })
}

/// A time the Time sheet offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TimeChoice {
    /// `HH:MM`, what a tap picks.
    pub time: String,
    /// As the time format Setting writes it.
    pub text: String,
}

/// A named part of the day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DayPart {
    /// `Morning`, …
    pub label: &'static str,
    /// Its time.
    #[serde(flatten)]
    pub choice: TimeChoice,
}

/// What the "Add time" sheet shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TimeSheet {
    /// Morning, Afternoon, Evening, Night.
    pub parts: Vec<DayPart>,
    /// What the typed text can mean, best first.
    pub matches: Vec<TimeChoice>,
    /// Something was typed that is not a time.
    pub unreadable: bool,
}

/// The "Add time" sheet for the text typed in it so far.
pub fn when_times(conn: &Connection, text: &str) -> AppResult<TimeSheet> {
    let format = TimeFormat::read(conn)?;
    let choice = |time: String| TimeChoice {
        text: format_hm(&time, format),
        time,
    };
    let matches: Vec<TimeChoice> = time_suggestions(text).into_iter().map(choice).collect();
    Ok(TimeSheet {
        parts: [
            ("Morning", "09:00"),
            ("Afternoon", "13:00"),
            ("Evening", "18:00"),
            ("Night", "21:00"),
        ]
        .into_iter()
        .map(|(label, time)| DayPart {
            label,
            choice: choice(time.to_owned()),
        })
        .collect(),
        unreadable: matches.is_empty() && !text.trim().is_empty(),
        matches,
    })
}
