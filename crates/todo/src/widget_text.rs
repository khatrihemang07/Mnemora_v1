//! The words the Todo widget shows: Rust ports of the app's TypeScript text rules, so Kotlin does
//! no date or wording logic. `src/lib/ipc/fixtures/widget-text.json` runs the same cases here and
//! in Vitest.

use mnemora_core::error::AppResult;
use mnemora_core::settings;
use rusqlite::Connection;

use crate::history::repeat_label;
use crate::recurrence::RepeatRule;
use crate::when::epoch_day;
use crate::widget::Tone;

const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const WEEKDAY_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// How a time of day is written: the `core.time_format` Setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeFormat {
    /// `21:30`.
    H24,
    /// `9:30 PM`.
    H12,
}

impl TimeFormat {
    /// Reads the Setting's value; anything but `24h` is the 12-hour default.
    pub fn from_setting(value: Option<&str>) -> Self {
        if value == Some("24h") {
            Self::H24
        } else {
            Self::H12
        }
    }

    /// The saved `core.time_format`; the one place it is read for the Todo widget and Quick add.
    pub fn read(conn: &Connection) -> AppResult<Self> {
        let stored = settings::stored(conn, "core", "time_format")?;
        Ok(Self::from_setting(stored.as_ref().and_then(|v| v.as_str())))
    }

    /// The Setting's value for this format: `12h` or `24h`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::H12 => "12h",
            Self::H24 => "24h",
        }
    }
}

/// The first day of the week: the `core.week_start` Setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeekStart {
    Mon,
    Sun,
}

impl WeekStart {
    /// The saved `core.week_start`; anything but `sun` is Monday.
    pub fn read(conn: &Connection) -> AppResult<Self> {
        let stored = settings::stored(conn, "core", "week_start")?;
        Ok(if stored.as_ref().and_then(|v| v.as_str()) == Some("sun") {
            Self::Sun
        } else {
            Self::Mon
        })
    }

    /// The Setting's value: `mon` or `sun`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mon => "mon",
            Self::Sun => "sun",
        }
    }
}

/// Longest title shown in a toast before it is cut with an ellipsis.
const TOAST_TITLE_CHARS: usize = 34;

/// A title without its marks in curly quotes, cut at 34 characters: port of `quotedTitle`.
pub(crate) fn quoted_title(title: &str) -> String {
    quoted(&plain_title(title))
}

/// A name in curly quotes, cut at 34 characters: port of `quoted`.
pub(crate) fn quoted(plain: &str) -> String {
    let cut: String = plain.chars().take(TOAST_TITLE_CHARS).collect();
    let more = if plain.chars().count() > TOAST_TITLE_CHARS {
        "…"
    } else {
        ""
    };
    format!("“{}{more}”", cut.trim_end())
}

/// Where a just-added Task landed, for the toast: `Today`, `Upcoming · Thu 22 Oct`, or its List (or
/// the Inbox) when it has no date. Port of `landedIn`.
pub fn landed_in(due_date: Option<&str>, list_name: Option<&str>, today: &str) -> String {
    match due_date {
        None => list_name.unwrap_or("Inbox").to_owned(),
        Some(date) if date <= today => "Today".to_owned(),
        Some(date) => format!("Upcoming · {}", day_text(date, today)),
    }
}

/// The toast after a Quick add from outside Todo: `Added “Call plumber” to Today`. Port of
/// `quickAddedMessage`.
pub fn quick_added_message(title: &str, place: &str) -> String {
    format!("Added {} to {place}", quoted_title(title))
}

/// A Repeat in words: `Every 3 days after done`, `Every Mon, Thu`. Port of `repeatLabel`.
pub fn repeat_text(rule: &RepeatRule) -> String {
    repeat_label(
        &rule.freq,
        u64::from(rule.every),
        u64::from(rule.days.unwrap_or(0)),
        &rule.mode,
    )
}

/// What a recognised value means in the user's terms, for the chip: `Fri 23 Oct`, `9:30 PM`,
/// `P1`, `Every 2 weeks`. A List is not handled here (its chip names it). Port of `meaningText`.
pub fn meaning_text(kind: &str, value: &str, today: &str, format: TimeFormat) -> String {
    match kind {
        "date" => day_text(value, today),
        "time" => format_hm(value, format),
        "prio" => format!("P{value}"),
        "repeat" => serde_json::from_str::<RepeatRule>(value)
            .map_or_else(|_| value.to_owned(), |rule| repeat_text(&rule)),
        _ => value.to_owned(),
    }
}

/// The Date chip of the Quick add card: the date as [`when_look`] words it (Today, Tomorrow, the
/// full weekday up to six days ahead, `26 Dec`), then the time and the Repeat, with the look's
/// tone; `Date` in the plain tone while nothing is set. Port of `dateChip`.
pub fn date_chip(
    date: Option<&str>,
    time: Option<&str>,
    repeat: Option<&RepeatRule>,
    today: &str,
    format: TimeFormat,
) -> (String, Tone) {
    let look = date.map(|d| when_look(d, today));
    let tone = look.as_ref().map_or(Tone::Normal, |l| l.1);
    let parts: Vec<String> = [
        look.map(|l| l.0),
        time.map(|t| format_hm(t, format)),
        repeat.map(repeat_text),
    ]
    .into_iter()
    .flatten()
    .collect();
    if parts.is_empty() {
        ("Date".to_owned(), Tone::Normal)
    } else {
        (parts.join(" · "), tone)
    }
}

/// `21:30` as the Setting wants it: `21:30` or `9:30 PM`. A malformed time is returned as given.
pub fn format_hm(hm: &str, format: TimeFormat) -> String {
    if format == TimeFormat::H24 {
        return hm.to_owned();
    }
    let parsed = hm
        .split_once(':')
        .and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?)));
    let Some((h, m)) = parsed else {
        return hm.to_owned();
    };
    let hour = if h % 12 == 0 { 12 } else { h % 12 };
    let mark = if h < 12 { "AM" } else { "PM" };
    format!("{hour}:{m:02} {mark}")
}

/// Whole days from `a` to `b` (negative when `b` is earlier), or none for a malformed date.
fn days_between(a: &str, b: &str) -> Option<i64> {
    Some(epoch_day(b)? - epoch_day(a)?)
}

/// Where a real date falls in its week, Sunday first.
pub(crate) fn weekday_index(date: &str) -> Option<usize> {
    // 1970-01-01 was a Thursday.
    usize::try_from((epoch_day(date)? + 4).rem_euclid(7)).ok()
}

/// `Mon`, `Tue`, ... of a real date.
pub(crate) fn weekday_short(date: &str) -> Option<&'static str> {
    WEEKDAYS.get(weekday_index(date)?).copied()
}

/// `(year, month, day)` of a real date.
fn ymd(date: &str) -> Option<(i64, usize, i64)> {
    epoch_day(date)?;
    let year = date.get(0..4)?.parse().ok()?;
    let month = date.get(5..7)?.parse().ok()?;
    let day = date.get(8..10)?.parse().ok()?;
    Some((year, month, day))
}

pub(crate) fn month_short(month: usize) -> &'static str {
    MONTHS.get(month.wrapping_sub(1)).copied().unwrap_or("")
}

/// `28 Oct`, with the year when it is not `today`'s year.
pub(crate) fn short_date(date: &str, today: &str) -> String {
    let Some((y, m, d)) = ymd(date) else {
        return date.to_owned();
    };
    let this_year = ymd(today).map(|t| t.0);
    let year = if this_year == Some(y) {
        String::new()
    } else {
        format!(" {y}")
    };
    format!("{d} {}{year}", month_short(m))
}

/// `Fri 23 Oct`, with the year when it is not `today`'s year: port of `dayText`.
pub(crate) fn day_text(date: &str, today: &str) -> String {
    match weekday_short(date) {
        Some(weekday) => format!("{weekday} {}", short_date(date, today)),
        None => date.to_owned(),
    }
}

/// A row's date: Today, Tomorrow, Yesterday, a weekday within the week ahead, then `28 Oct` with
/// the year when it is not this year. Port of `rowDateLabel`.
pub fn row_date_label(date: &str, today: &str) -> String {
    match days_between(today, date) {
        Some(0) => "Today".to_owned(),
        Some(1) => "Tomorrow".to_owned(),
        Some(-1) => "Yesterday".to_owned(),
        Some(n) if (2..7).contains(&n) => weekday_short(date).unwrap_or("").to_owned(),
        _ => short_date(date, today),
    }
}

/// A due date's word and colour on a row: Today, Tomorrow, the full weekday up to six days
/// ahead, then `18 Dec`; before today, Yesterday or `9 Dec`. Port of `whenLook`.
pub fn when_look(date: &str, today: &str) -> (String, Tone) {
    match days_between(today, date) {
        Some(0) => ("Today".to_owned(), Tone::Today),
        Some(1) => ("Tomorrow".to_owned(), Tone::Tomorrow),
        Some(-1) => ("Yesterday".to_owned(), Tone::Overdue),
        Some(n) if (2..7).contains(&n) => {
            let name = weekday_index(date).and_then(|i| WEEKDAY_NAMES.get(i));
            (name.copied().unwrap_or("").to_owned(), Tone::Week)
        }
        Some(n) if n < 0 => (row_date_label(date, today), Tone::Overdue),
        _ => (row_date_label(date, today), Tone::Normal),
    }
}

/// A day's heading, as Upcoming lists it: `Saturday, 12 Dec • Today`, `Sunday, 13 Dec •
/// Tomorrow`, then `Monday, 14 Dec`, with the year when it is not this year.
pub fn day_heading(date: &str, today: &str) -> String {
    let Some(weekday) = weekday_index(date).and_then(|i| WEEKDAY_NAMES.get(i)) else {
        return date.to_owned();
    };
    let day = format!("{weekday}, {}", short_date(date, today));
    match days_between(today, date) {
        Some(0) => format!("{day} • Today"),
        Some(1) => format!("{day} • Tomorrow"),
        _ => day,
    }
}

/// A title without its Markdown marks, for a sentence or a widget row that shows it as text.
/// Bold, italic, code and links lose their marks; block syntax (`#`, `-`) and `~~`/`==` stay as
/// the text they are, like the app's `plainTitle`.
pub fn plain_title(title: &str) -> String {
    let chars: Vec<char> = title.chars().collect();
    strip(&chars)
}

fn is_word(c: Option<char>) -> bool {
    c.is_some_and(char::is_alphanumeric)
}

/// Index of the next `needle` in `chars` at or after `from`.
fn find(chars: &[char], from: usize, needle: &[char]) -> Option<usize> {
    let end = chars.len().checked_sub(needle.len())?;
    (from..=end).find(|&i| chars.get(i..i + needle.len()) == Some(needle))
}

/// A closing run of `mark` that may end an emphasis opened at `open_end`.
fn closing(chars: &[char], open_end: usize, mark: &[char], underscore: bool) -> Option<usize> {
    let mut from = open_end;
    while let Some(found) = find(chars, from, mark) {
        // In a run such as `***`, the last marks close; the earlier ones belong to what is inside.
        let mut i = found;
        while chars.get(i + mark.len()) == mark.first() {
            i += 1;
        }
        let before = i.checked_sub(1).and_then(|p| chars.get(p)).copied();
        let after = chars.get(i + mark.len()).copied();
        let flanks = before.is_some_and(|c| !c.is_whitespace()) && i > open_end;
        let boundary = !underscore || !is_word(after);
        if flanks && boundary {
            return Some(i);
        }
        from = i + 1;
    }
    None
}

fn strip(chars: &[char]) -> String {
    let mut out = String::with_capacity(chars.len());
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        let next = chars.get(i + 1).copied();
        match c {
            '\\' if next.is_some_and(|n| n.is_ascii_punctuation()) => {
                out.extend(next);
                i += 2;
            }
            '`' => {
                if let Some(end) = find(chars, i + 1, &['`']).filter(|&e| e > i + 1) {
                    out.extend(chars.get(i + 1..end).unwrap_or(&[]));
                    i = end + 1;
                } else {
                    out.push(c);
                    i += 1;
                }
            }
            '[' => {
                // `[text](url)`: keep the text.
                let link = find(chars, i + 1, &[']', '('])
                    .and_then(|close| Some((close, find(chars, close + 2, &[')'])?)));
                if let Some((close, end)) = link {
                    out.push_str(&strip(chars.get(i + 1..close).unwrap_or(&[])));
                    i = end + 1;
                } else {
                    out.push(c);
                    i += 1;
                }
            }
            '*' | '_' => {
                let underscore = c == '_';
                let before = i.checked_sub(1).and_then(|p| chars.get(p)).copied();
                let strong = next == Some(c);
                let width = if strong { 2 } else { 1 };
                let mark = [c; 2];
                let mark = mark.get(..width).unwrap_or(&[]);
                let after = chars.get(i + width).copied();
                let opens = after.is_some_and(|a| !a.is_whitespace() && a != c)
                    && (!underscore || !is_word(before));
                let close = if opens {
                    closing(chars, i + width, mark, underscore)
                } else {
                    None
                };
                if let Some(end) = close {
                    out.push_str(&strip(chars.get(i + width..end).unwrap_or(&[])));
                    i = end + width;
                } else {
                    out.push(c);
                    i += 1;
                }
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    const FIXTURE: &str = include_str!("../../../src/lib/ipc/fixtures/widget-text.json");

    fn cases(name: &str) -> Vec<Value> {
        let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
        fixture[name].as_array().unwrap().clone()
    }

    fn text<'a>(case: &'a Value, key: &str) -> &'a str {
        case[key].as_str().unwrap()
    }

    #[test]
    fn plain_titles_match_the_app() {
        for case in cases("plain_title") {
            assert_eq!(
                plain_title(text(&case, "title")),
                text(&case, "plain"),
                "{case}"
            );
        }
    }

    fn format_of(case: &Value) -> TimeFormat {
        TimeFormat::from_setting(case["format"].as_str())
    }

    #[test]
    fn the_quick_add_toast_matches_the_app() {
        for case in cases("landed_in") {
            assert_eq!(
                landed_in(
                    case["due_date"].as_str(),
                    case["list"].as_str(),
                    text(&case, "today")
                ),
                text(&case, "text"),
                "{case}"
            );
        }
        for case in cases("quick_added_message") {
            assert_eq!(
                quick_added_message(text(&case, "title"), text(&case, "where")),
                text(&case, "message"),
                "{case}"
            );
        }
    }

    #[test]
    fn the_12_hour_clock_is_the_default_and_24_hour_a_choice() {
        assert_eq!(TimeFormat::from_setting(None), TimeFormat::H12);
        assert_eq!(TimeFormat::from_setting(Some("12h")), TimeFormat::H12);
        assert_eq!(TimeFormat::from_setting(Some("24h")), TimeFormat::H24);
    }

    #[test]
    fn the_date_chip_words_the_date_as_a_row_does() {
        let today = "2026-12-15";
        let chip = |d, t| date_chip(d, t, None, today, TimeFormat::H24);
        assert_eq!(chip(None, None), ("Date".to_owned(), Tone::Normal));
        assert_eq!(
            chip(Some("2026-12-15"), None),
            ("Today".to_owned(), Tone::Today)
        );
        assert_eq!(
            chip(Some("2026-12-16"), Some("09:00")),
            ("Tomorrow · 09:00".to_owned(), Tone::Tomorrow)
        );
        assert_eq!(
            chip(Some("2026-12-21"), None),
            ("Monday".to_owned(), Tone::Week)
        );
        assert_eq!(
            chip(Some("2026-12-26"), None),
            ("26 Dec".to_owned(), Tone::Normal)
        );
        assert_eq!(
            chip(None, Some("18:30")),
            ("18:30".to_owned(), Tone::Normal)
        );
    }

    #[test]
    fn the_quick_add_chips_match_the_app() {
        for case in cases("meaning_text") {
            assert_eq!(
                meaning_text(
                    text(&case, "kind"),
                    text(&case, "value"),
                    text(&case, "today"),
                    format_of(&case)
                ),
                text(&case, "text"),
                "{case}"
            );
        }
    }

    #[test]
    fn row_date_labels_match_the_app() {
        for case in cases("row_date_label") {
            assert_eq!(
                row_date_label(text(&case, "date"), text(&case, "today")),
                text(&case, "label"),
                "{case}"
            );
        }
    }

    #[test]
    fn a_rows_due_date_is_worded_and_toned_as_the_app_does() {
        for case in cases("when_look") {
            let (label, tone) = when_look(text(&case, "date"), text(&case, "today"));
            assert_eq!(label, text(&case, "label"), "{case}");
            // The app calls a plain far date `far`; the widget's plain tone is `normal`.
            let tone = match tone {
                Tone::Normal => "far",
                Tone::Overdue => "overdue",
                Tone::Today => "today",
                Tone::Tomorrow => "tomorrow",
                Tone::Week => "week",
            };
            assert_eq!(tone, text(&case, "tone"), "{case}");
        }
        assert_eq!(when_look("nope", "2026-10-21").0, "nope");
    }

    #[test]
    fn times_match_the_app() {
        for case in cases("format_hm") {
            let format = if text(&case, "format") == "12h" {
                TimeFormat::H12
            } else {
                TimeFormat::H24
            };
            assert_eq!(
                format_hm(text(&case, "hm"), format),
                text(&case, "text"),
                "{case}"
            );
        }
    }

    #[test]
    fn upcoming_days_have_a_heading() {
        let today = "2026-12-12"; // a Saturday
        assert_eq!(day_heading(today, today), "Saturday, 12 Dec • Today");
        assert_eq!(
            day_heading("2026-12-13", today),
            "Sunday, 13 Dec • Tomorrow"
        );
        assert_eq!(day_heading("2026-12-14", today), "Monday, 14 Dec");
        assert_eq!(day_heading("2027-01-01", today), "Friday, 1 Jan 2027");
        assert_eq!(day_heading("nope", today), "nope");
    }

    #[test]
    fn malformed_input_never_panics() {
        assert_eq!(row_date_label("nope", "2026-10-21"), "nope");
        assert_eq!(format_hm("junk", TimeFormat::H12), "junk");
        assert_eq!(
            plain_title("[unclosed](link and `tick"),
            "[unclosed](link and `tick"
        );
        assert_eq!(plain_title(""), "");
    }
}
