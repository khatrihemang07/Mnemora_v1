//! The pure rules of the app's Date sheet, ported for the Todo widget's copy of it:
//! `when-sheet.ts`, `when-grid.ts`, `when-repeat.ts`, `when-time.ts` and `when-typed.ts`.
//! `src/lib/ipc/fixtures/when-sheet.json` runs the same cases here and in Vitest.

use serde::Serialize;

use crate::parse::Parsed;
use crate::recurrence::RepeatRule;
use crate::when::{add_days, epoch_day};
use crate::widget_text::{
    TimeFormat, WeekStart, day_text, format_hm, month_short, repeat_text, short_date,
    weekday_index, weekday_short,
};

/// Months drawn when the sheet opens.
pub const FIRST_MONTHS: u32 = 3;
/// The furthest the calendar goes: ten years of months.
pub const MAX_MONTHS: u32 = 120;
/// Weekday bits for "every weekday": Monday to Friday, Sunday being bit 0.
const WEEKDAYS_MASK: u32 = 0b011_1110;
/// The most dates one Repeat is walked for its rings.
const MAX_RINGS: usize = 4000;

const MONTHS_LONG: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A quick row: `today`, `tomorrow`, `weekend`, `next_week` or `none` (No date).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct QuickRow {
    /// Which row, for its icon and colour.
    pub key: &'static str,
    /// Its words.
    pub label: &'static str,
    /// The day it picks; none for No date.
    pub date: Option<String>,
    /// The weekday on the right; empty for No date.
    pub hint: &'static str,
}

/// The first day of the week that holds `date`.
fn week_start_of(date: &str, week_start: WeekStart) -> Option<String> {
    let weekday = i64::try_from(weekday_index(date)?).ok()?;
    let first = i64::from(week_start == WeekStart::Mon);
    add_days(date, -((weekday - first + 7) % 7))
}

/// The quick rows: Today, Tomorrow, Weekend and Next week, each without the one that is the current
/// pick, Weekend also without when it is Today or Tomorrow, then "No date" when the Task had a date
/// and one is still picked (`always_clear`: also when it had none, for Reschedule). Port of
/// `phoneQuickRows`.
pub fn quick_rows(
    today: &str,
    week_start: WeekStart,
    picked: Option<&str>,
    had_date: bool,
    always_clear: bool,
) -> Vec<QuickRow> {
    let weekday = weekday_index(today).unwrap_or(0);
    let tomorrow = add_days(today, 1);
    let weekend = if weekday == 0 || weekday == 6 {
        Some(today.to_owned())
    } else {
        add_days(today, i64::try_from(6 - weekday).unwrap_or(0))
    };
    let next_week = week_start_of(today, week_start).and_then(|d| add_days(&d, 7));
    let weekend_taken = weekend.as_deref() == Some(today) || weekend == tomorrow;
    let mut rows: Vec<QuickRow> = [
        ("today", "Today", Some(today.to_owned())),
        ("tomorrow", "Tomorrow", tomorrow),
        ("weekend", "Weekend", weekend),
        ("next_week", "Next week", next_week),
    ]
    .into_iter()
    .filter(|(key, _, date)| date.as_deref() != picked && !(*key == "weekend" && weekend_taken))
    .filter_map(|(key, label, date)| {
        let date = date?;
        Some(QuickRow {
            key,
            label,
            hint: weekday_short(&date).unwrap_or(""),
            date: Some(date),
        })
    })
    .collect();
    if (had_date || always_clear) && picked.is_some() {
        rows.push(QuickRow {
            key: "none",
            label: "No date",
            date: None,
            hint: "",
        });
    }
    rows
}

/// One month of the endless calendar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthBlock {
    /// `YYYY-MM`.
    pub key: String,
    /// `December 2026`.
    pub title: String,
    /// Weeks of seven cells in week order: a date, or none for a day outside the month or past.
    pub weeks: Vec<Vec<Option<String>>>,
}

/// `count` months, the first being `from` months after the one holding `today`. This month's first
/// week is the current week; past days and the neighbouring months' days are blank. Port of
/// `endlessMonths`.
pub fn months(today: &str, week_start: WeekStart, from: u32, count: u32) -> Vec<MonthBlock> {
    let (Some(year), Some(month)) = (
        today.get(0..4).and_then(|y| y.parse::<u32>().ok()),
        today.get(5..7).and_then(|m| m.parse::<u32>().ok()),
    ) else {
        return Vec::new();
    };
    let first_index = year * 12 + month.saturating_sub(1);
    let key_of = |index: u32| format!("{:04}-{:02}", index / 12, index % 12 + 1);
    (from..from.saturating_add(count))
        .filter_map(|i| {
            let index = first_index + i;
            let key = key_of(index);
            let first = format!("{key}-01");
            let last = add_days(&format!("{}-01", key_of(index + 1)), -1)?;
            let mut week = week_start_of(if i == 0 { today } else { &first }, week_start)?;
            let mut weeks = Vec::new();
            while week <= last {
                weeks.push(
                    (0..7)
                        .map(|d| {
                            add_days(&week, d)
                                .filter(|date| date.starts_with(&key) && date.as_str() >= today)
                        })
                        .collect(),
                );
                week = add_days(&week, 7)?;
            }
            let name = MONTHS_LONG.get((index % 12) as usize)?;
            Some(MonthBlock {
                title: format!("{name} {}", index / 12),
                key,
                weeks,
            })
        })
        .collect()
}

/// The line under the weekday letters: `Fri 11 Dec · 2 tasks`, `Fri 11 Dec · No tasks`, `No date`.
/// A past day is named alone. Port of `infoLine`.
pub fn info_line(date: Option<&str>, today: &str, count: u32) -> String {
    let Some(date) = date else {
        return "No date".to_owned();
    };
    let day = day_text(date, today);
    if date < today {
        return day;
    }
    match count {
        0 => format!("{day} · No tasks"),
        1 => format!("{day} · 1 task"),
        n => format!("{day} · {n} tasks"),
    }
}

/// 1, 2, 3 → `1st`, `2nd`, `3rd`; 11 → `11th`.
fn ordinal(n: u32) -> String {
    let suffix = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// The day of the month of a real date.
fn day_of(date: &str) -> u32 {
    date.get(8..10).and_then(|d| d.parse().ok()).unwrap_or(0)
}

fn month_of(date: &str) -> &'static str {
    month_short(date.get(5..7).and_then(|m| m.parse().ok()).unwrap_or(0))
}

/// Which preset a rule is, or none for a custom one. The mode does not matter. Port of
/// `presetKey`, as far as the menu's five go.
fn preset_key(rule: &RepeatRule) -> Option<&'static str> {
    let days = rule.days.unwrap_or(0);
    if rule.every != 1 {
        return None;
    }
    match rule.freq.as_str() {
        "day" => Some("day"),
        "week" if days == WEEKDAYS_MASK => Some("weekday"),
        "week" => (days == 0).then_some("week"),
        "month" => Some("month"),
        "year" => Some("year"),
        _ => None,
    }
}

/// One entry of the Repeat menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RepeatOption {
    /// `day`, `week`, `weekday`, `month` or `year`.
    pub key: &'static str,
    /// Its words, for the picked day.
    pub label: String,
    /// The Repeat it sets.
    pub repeat: RepeatRule,
    /// The pick is this one.
    pub checked: bool,
}

/// The Repeat menu's presets, worded for `date`, the one `current` is ticked. A rule that counts
/// from the day it is done is none of them. Port of `phoneRepeatPresets` and the menu's ticking.
pub fn repeat_options(date: &str, current: Option<&RepeatRule>) -> Vec<RepeatOption> {
    let ticked = current.filter(|r| r.mode == "fixed").and_then(preset_key);
    let day = day_of(date);
    [
        ("day", "Every day".to_owned(), "day", None),
        (
            "week",
            format!("Every week on {}", weekday_short(date).unwrap_or("")),
            "week",
            None,
        ),
        (
            "weekday",
            "Every weekday (Mon–Fri)".to_owned(),
            "week",
            Some(WEEKDAYS_MASK),
        ),
        (
            "month",
            format!("Every month on the {}", ordinal(day)),
            "month",
            None,
        ),
        (
            "year",
            format!("Every year on {} {day}", month_of(date)),
            "year",
            None,
        ),
    ]
    .into_iter()
    .map(|(key, label, freq, days)| RepeatOption {
        key,
        label,
        repeat: RepeatRule {
            freq: freq.to_owned(),
            every: 1,
            days,
            mode: "fixed".to_owned(),
        },
        checked: ticked == Some(key),
    })
    .collect()
}

/// The Repeat chip's text: `Every Fri`, `Every 11th`, `Every Dec 11` for a preset counted from
/// `date`, the full wording for anything else. Port of `shortRepeatLabel`.
pub fn short_repeat_label(rule: &RepeatRule, date: &str) -> String {
    let key = (rule.mode == "fixed").then(|| preset_key(rule)).flatten();
    match key {
        Some("week") => format!("Every {}", weekday_short(date).unwrap_or("")),
        Some("month") => format!("Every {}", ordinal(day_of(date))),
        Some("year") => format!("Every {} {}", month_of(date), day_of(date)),
        _ => repeat_text(rule),
    }
}

/// What the sheet's field shows for the pick: `12 Dec, every Fri at 9:30 PM`. Empty with no date.
/// Port of `pickText`.
pub fn pick_text(
    date: Option<&str>,
    time: Option<&str>,
    repeat: Option<&RepeatRule>,
    today: &str,
    format: TimeFormat,
) -> String {
    let Some(date) = date else {
        return String::new();
    };
    let mut text = short_date(date, today);
    if let Some(rule) = repeat {
        let label = short_repeat_label(rule, date);
        match label.strip_prefix("Every") {
            Some(rest) => text = format!("{text}, every{rest}"),
            None => text = format!("{text}, {label}"),
        }
    }
    if let Some(time) = time {
        text = format!("{text} at {}", format_hm(time, format));
    }
    text
}

/// The dates the Repeat lands on after `from`, up to `to`, that are not before `start`: the rings.
/// Port of `datesBetween`.
pub(crate) fn rings(rule: &RepeatRule, from: &str, start: &str, to: &str) -> Vec<String> {
    let Ok(rule) = rule.check() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut date = from.to_owned();
    for _ in 0..MAX_RINGS {
        let Some(next) = rule.step(&date) else { break };
        if next.as_str() > to {
            break;
        }
        if next.as_str() >= start {
            out.push(next.clone());
        }
        date = next;
    }
    out
}

/// Which row of the calendar the sheet opens through: the second, or the one holding the second
/// upcoming ring (the first when there is only one) when that is later. Never past the last row.
/// Port of `openWeekIndex`.
pub fn open_week(blocks: &[MonthBlock], rings: &[String]) -> usize {
    let weeks: Vec<&Vec<Option<String>>> = blocks.iter().flat_map(|m| &m.weeks).collect();
    let last = weeks.len().saturating_sub(1);
    let index = 1.min(last);
    let Some(ring) = rings.get(1).or_else(|| rings.first()) else {
        return index;
    };
    weeks
        .iter()
        .position(|w| w.iter().any(|d| d.as_deref() == Some(ring.as_str())))
        .map_or(index, |at| at.max(index))
}

/// What a typed time can mean, best guess first: `9` is 09:00 or 21:00, `930p` is 21:30, `noon` a
/// word. Anything else gives nothing. Port of `timeSuggestions`.
pub fn time_suggestions(input: &str) -> Vec<String> {
    let s: String = input
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    match s.as_str() {
        "noon" => return vec!["12:00".to_owned()],
        "midnight" => return vec!["00:00".to_owned()],
        _ => {}
    }
    let digits_end = s
        .find(|c: char| !c.is_ascii_digit() && c != ':')
        .unwrap_or(s.len());
    let (body, mark) = s.split_at(digits_end);
    let pm = match mark {
        "" => None,
        "a" | "am" => Some(false),
        "p" | "pm" => Some(true),
        _ => return Vec::new(),
    };
    let (hour, minute) = match body.split_once(':') {
        Some((h, m)) if (1..=2).contains(&h.len()) && m.len() == 2 => (h, m),
        Some(_) => return Vec::new(),
        None => match body.len() {
            1 | 2 => (body, "0"),
            3 => body.split_at(1),
            4 => body.split_at(2),
            _ => return Vec::new(),
        },
    };
    let (Ok(hour), Ok(minute)) = (hour.parse::<u32>(), minute.parse::<u32>()) else {
        return Vec::new();
    };
    if hour > 23 || minute > 59 {
        return Vec::new();
    }
    let hm = |h: u32| format!("{h:02}:{minute:02}");
    match pm {
        Some(_) if !(1..=12).contains(&hour) => Vec::new(),
        Some(pm) => vec![hm(hour % 12 + if pm { 12 } else { 0 })],
        // A bare hour could be either half of the day; 13 and 21 can only be one.
        None if (1..=12).contains(&hour) => {
            vec![hm(hour), hm(if hour == 12 { 0 } else { hour + 12 })]
        }
        None => vec![hm(hour)],
    }
}

/// A date, a time or both, read from the sheet's field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TypedWhen {
    /// None when only a time was typed.
    pub date: Option<String>,
    /// `HH:MM`.
    pub time: Option<String>,
}

/// What a "Type a date" entry means, from the parser's reading of it: a date, a time or both and
/// nothing else. Text with anything more in it, or two dates to choose from, is not a date. Port of
/// `whenFromParse`.
pub fn when_from_parse(text: &str, parsed: &Parsed) -> Option<TypedWhen> {
    let spans = &parsed.spans;
    if spans.is_empty()
        || !parsed.alternatives.is_empty()
        || spans.iter().any(|s| s.kind != "date" && s.kind != "time")
    {
        return None;
    }
    let mut at = 0u32;
    let left = text.chars().any(|c| {
        let here = at;
        at += u32::try_from(c.len_utf16()).unwrap_or(1);
        let read = spans.iter().any(|s| (s.start..s.end).contains(&here));
        !(read || c.is_whitespace() || ".,;:!?".contains(c))
    });
    if left {
        return None;
    }
    let has = |kind: &str| spans.iter().any(|s| s.kind == kind);
    Some(TypedWhen {
        date: has("date")
            .then(|| parsed.date.clone())
            .flatten()
            .filter(|d| epoch_day(d).is_some()),
        time: has("time").then(|| parsed.time.clone()).flatten(),
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::parse::{ParseRequest, parse};

    const FIXTURE: &str = include_str!("../../../src/lib/ipc/fixtures/when-sheet.json");

    fn cases(name: &str) -> Vec<Value> {
        let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
        fixture[name].as_array().unwrap().clone()
    }

    fn text<'a>(case: &'a Value, key: &str) -> &'a str {
        case[key].as_str().unwrap()
    }

    fn week_start(case: &Value) -> WeekStart {
        if case["week_start"] == "sun" {
            WeekStart::Sun
        } else {
            WeekStart::Mon
        }
    }

    fn rule(value: &Value) -> Option<RepeatRule> {
        serde_json::from_value(value.clone()).unwrap()
    }

    #[test]
    fn the_quick_rows_match_the_apps() {
        for case in cases("quick_rows") {
            let rows: Vec<Value> = quick_rows(
                text(&case, "today"),
                week_start(&case),
                case["picked"].as_str(),
                case["had_date"].as_bool().unwrap(),
                false,
            )
            .iter()
            .map(|r| json!([r.key, r.label, r.date, r.hint]))
            .collect();
            assert_eq!(json!(rows), case["rows"], "{}", case["name"]);
        }
    }

    #[test]
    fn the_months_match_the_apps() {
        for case in cases("months") {
            let count = u32::try_from(case["count"].as_u64().unwrap()).unwrap();
            let got: Vec<Value> = months(text(&case, "today"), week_start(&case), 0, count)
                .iter()
                .map(|m| json!({ "key": m.key, "title": m.title, "weeks": m.weeks }))
                .collect();
            assert_eq!(json!(got), case["months"], "{}", case["name"]);
        }
    }

    #[test]
    fn the_info_line_and_field_text_match_the_apps() {
        for case in cases("info_line") {
            let count = u32::try_from(case["count"].as_u64().unwrap()).unwrap();
            assert_eq!(
                info_line(case["date"].as_str(), text(&case, "today"), count),
                text(&case, "text"),
                "{case}"
            );
        }
        for case in cases("pick_text") {
            assert_eq!(
                pick_text(
                    case["date"].as_str(),
                    case["time"].as_str(),
                    rule(&case["repeat"]).as_ref(),
                    text(&case, "today"),
                    TimeFormat::from_setting(case["format"].as_str()),
                ),
                text(&case, "text"),
                "{case}"
            );
        }
    }

    #[test]
    fn the_repeat_words_match_the_apps() {
        for case in cases("repeat_menu") {
            let got: Vec<Value> =
                repeat_options(text(&case, "date"), rule(&case["current"]).as_ref())
                    .iter()
                    .map(|o| json!([o.key, o.label, o.repeat.freq, o.repeat.days, o.checked]))
                    .collect();
            assert_eq!(json!(got), case["options"], "{}", case["name"]);
        }
        for case in cases("short_repeat_label") {
            assert_eq!(
                short_repeat_label(&rule(&case["repeat"]).unwrap(), text(&case, "date")),
                text(&case, "label"),
                "{case}"
            );
        }
    }

    #[test]
    fn the_rings_and_opening_week_match_the_apps() {
        for case in cases("rings") {
            let got = rings(
                &rule(&case["repeat"]).unwrap(),
                text(&case, "from"),
                text(&case, "start"),
                text(&case, "to"),
            );
            assert_eq!(json!(got), case["dates"], "{}", case["name"]);
        }
        for case in cases("open_week") {
            let blocks = months(text(&case, "today"), WeekStart::Mon, 0, FIRST_MONTHS);
            let ringed: Vec<String> = serde_json::from_value(case["rings"].clone()).unwrap();
            assert_eq!(
                json!(open_week(&blocks, &ringed)),
                case["index"],
                "{}",
                case["name"]
            );
        }
    }

    #[test]
    fn typed_times_and_dates_read_as_the_apps() {
        for case in cases("time_suggestions") {
            assert_eq!(
                json!(time_suggestions(text(&case, "text"))),
                case["times"],
                "{case}"
            );
        }
        for case in cases("typed") {
            let request = ParseRequest {
                text: text(&case, "text").to_owned(),
                ignored: Vec::new(),
                prefer: std::collections::HashMap::new(),
                frozen: Vec::new(),
                today: "2026-12-09".to_owned(),
                now: "14:05".to_owned(),
                week_start: "mon".to_owned(),
            };
            let got = when_from_parse(&request.text, &parse(&request, &[]));
            assert_eq!(json!(got), case["expect"], "{case}");
        }
    }
}
