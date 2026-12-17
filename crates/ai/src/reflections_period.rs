//! The calendar of Reflections: which Day, Week or Month a date belongs to, and when a period is
//! finished. Pure: the clock and the zone are arguments. A Day is finished at 01:00 the next local
//! day; a Week at 01:00 after its last day; a Month at 01:00 on the 1st. The hour is the same in
//! every zone, read as local time, so a night owl's late Entries still count for the day.

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan};
use mnemora_core::local_time;

use crate::types::ReflectionKind;

/// The hour after midnight at which a period counts as finished.
pub const FINISH_HOUR: i8 = 1;
/// Days in a Week.
const WEEK_DAYS: i64 = 7;
/// The day of a Week (counting from its first, from 0) that decides which Month owns it: the
/// Week belongs to the Month most of its days are in.
const OWNER_DAY: i64 = 3;

/// The first day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeekStart {
    /// Weeks run Monday to Sunday.
    Monday,
    /// Weeks run Sunday to Saturday.
    Sunday,
}

impl WeekStart {
    /// Reads the Preference's word (`mon` or `sun`).
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "mon" => Some(Self::Monday),
            "sun" => Some(Self::Sunday),
            _ => None,
        }
    }
}

/// One Day, Week or Month, by its first and last local day.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Period {
    /// The span.
    pub kind: ReflectionKind,
    /// First day, `YYYY-MM-DD`.
    pub start: String,
    /// Last day, `YYYY-MM-DD`.
    pub end: String,
}

impl From<&Period> for crate::types::PeriodRef {
    fn from(period: &Period) -> Self {
        Self {
            kind: period.kind,
            start_date: period.start.clone(),
        }
    }
}

fn date(day: &str) -> Option<Date> {
    day.parse().ok()
}

fn plus(day: Date, days: i64) -> Option<Date> {
    day.checked_add(days.days()).ok()
}

/// `day` moved by `days` (negative goes back), or `None` when it is not a real date.
pub fn shift(day: &str, days: i64) -> Option<String> {
    Some(plus(date(day)?, days)?.to_string())
}

/// Whole days from `from` to `to` (negative when `to` is first).
pub fn days_between(from: &str, to: &str) -> Option<i64> {
    let (from, to) = (date(from)?, date(to)?);
    Some(i64::from(from.until(to).ok()?.get_days()))
}

/// Where kinds sort among periods that end on the same day: Days, then Weeks, then Months.
pub const fn rank(kind: ReflectionKind) -> u8 {
    match kind {
        ReflectionKind::Day => 0,
        ReflectionKind::Week => 1,
        ReflectionKind::Month => 2,
    }
}

impl Period {
    /// The Day `day`.
    pub fn day(day: &str) -> Option<Self> {
        date(day)?;
        Some(Self {
            kind: ReflectionKind::Day,
            start: day.to_owned(),
            end: day.to_owned(),
        })
    }

    /// The period of `kind` that holds `day`.
    pub fn containing(kind: ReflectionKind, day: &str, week_start: WeekStart) -> Option<Self> {
        let d = date(day)?;
        let (start, end) = match kind {
            ReflectionKind::Day => (d, d),
            ReflectionKind::Week => {
                let back = i64::from(match week_start {
                    WeekStart::Monday => d.weekday().to_monday_zero_offset(),
                    WeekStart::Sunday => d.weekday().to_sunday_zero_offset(),
                });
                let first = plus(d, -back)?;
                (first, plus(first, WEEK_DAYS - 1)?)
            }
            ReflectionKind::Month => (d.first_of_month(), d.last_of_month()),
        };
        Some(Self {
            kind,
            start: start.to_string(),
            end: end.to_string(),
        })
    }

    /// The period of `kind` that starts on `start`, or `None` when `start` is not where such a
    /// period begins (a Week must begin on the week-start day, a Month on the 1st).
    pub fn starting(kind: ReflectionKind, start: &str, week_start: WeekStart) -> Option<Self> {
        let period = Self::containing(kind, start, week_start)?;
        (period.start == start).then_some(period)
    }

    /// The Month that owns this Week: the one its middle day is in.
    pub fn owner_month(&self, week_start: WeekStart) -> Option<Self> {
        let middle = shift(&self.start, OWNER_DAY)?;
        Self::containing(ReflectionKind::Month, &middle, week_start)
    }

    /// Whether `day` is one of the period's days.
    pub fn has_day(&self, day: &str) -> bool {
        self.start.as_str() <= day && day <= self.end.as_str()
    }

    /// The instant the period counts as finished, in `zone`.
    pub fn finished_at(&self, zone: &str) -> Option<i64> {
        finish_instant(&shift(&self.end, 1)?, zone)
    }

    /// Whether the period is finished at `now`.
    pub fn is_finished(&self, now: i64, zone: &str) -> bool {
        self.finished_at(zone).is_some_and(|at| at <= now)
    }

    /// The instants the period spans, `[start, end)` in UTC milliseconds.
    pub fn span_ms(&self, zone: &str) -> Option<(i64, i64)> {
        Some((
            local_time::day_start(&self.start, zone)?,
            local_time::day_end(&self.end, zone)?,
        ))
    }
}

/// The instant 01:00 starts on `day`, in `zone`.
fn finish_instant(day: &str, zone: &str) -> Option<i64> {
    let at = date(day)?.at(FINISH_HOUR, 0, 0, 0);
    let zoned = at.to_zoned(TimeZone::get(zone).ok()?).ok()?;
    Some(zoned.timestamp().as_millisecond())
}

/// The local day `ms` falls on.
fn local_day(ms: i64, zone: &str) -> Option<Date> {
    let zoned = Timestamp::from_millisecond(ms)
        .ok()?
        .to_zoned(TimeZone::get(zone).ok()?);
    Some(zoned.date())
}

/// The newest Day that is finished at `now`.
pub fn last_finished_day(now: i64, zone: &str) -> Option<String> {
    let today = local_day(now, zone)?;
    let yesterday = plus(today, -1)?;
    let day = if finish_instant(&today.to_string(), zone)? <= now {
        yesterday
    } else {
        plus(yesterday, -1)?
    };
    Some(day.to_string())
}

/// The next instant after `now` at which some period finishes (01:00 local).
pub fn next_finish(now: i64, zone: &str) -> Option<i64> {
    let today = local_day(now, zone)?;
    [today, plus(today, 1)?]
        .iter()
        .filter_map(|day| finish_instant(&day.to_string(), zone))
        .find(|at| *at > now)
}

/// Days of the window Reflections are made for by themselves.
pub const WINDOW_DAYS: i64 = 7;

/// The periods Reflections are made for by themselves at `now`, finished ones only, oldest first
/// (Days before their Week, Weeks before their Month): the last [`WINDOW_DAYS`] finished Days, the
/// Weeks of this Month that have finished and the Weeks those Days are in, and the last finished
/// Month (and the Month the oldest of those Days is in). Older periods are made when opened.
pub fn window(now: i64, zone: &str, week_start: WeekStart) -> Vec<Period> {
    let Some(last) = last_finished_day(now, zone) else {
        return Vec::new();
    };
    let Some(today) = local_day(now, zone) else {
        return Vec::new();
    };
    let today = today.to_string();
    let mut out: Vec<Period> = Vec::new();
    let mut add = |period: Option<Period>| {
        if let Some(p) = period.filter(|p| p.end <= last && !out.contains(p)) {
            out.push(p);
        }
    };
    let first_day = shift(&last, 1 - WINDOW_DAYS).unwrap_or_else(|| last.clone());
    let mut day = first_day.clone();
    loop {
        add(Period::day(&day));
        add(Period::containing(ReflectionKind::Week, &day, week_start));
        match shift(&day, 1) {
            Some(next) if next <= last => day = next,
            _ => break,
        }
    }
    // The Weeks of this Month that have finished.
    if let Some(month) = Period::containing(ReflectionKind::Month, &today, week_start) {
        let mut week = Period::containing(ReflectionKind::Week, &month.start, week_start);
        while let Some(w) = week {
            if w.end > last {
                break;
            }
            let next = shift(&w.end, 1)
                .and_then(|d| Period::containing(ReflectionKind::Week, &d, week_start));
            add(Some(w));
            week = next;
        }
        // The Month before this one.
        let before = shift(&month.start, -1);
        add(before.and_then(|d| Period::containing(ReflectionKind::Month, &d, week_start)));
    }
    add(Period::containing(
        ReflectionKind::Month,
        &first_day,
        week_start,
    ));
    out.sort_by(|a, b| (&a.end, rank(a.kind), &a.start).cmp(&(&b.end, rank(b.kind), &b.start)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const NY: &str = "America/New_York";

    fn at(day: &str, hour: i8, minute: i8, zone: &str) -> i64 {
        let date: Date = day.parse().unwrap();
        date.at(hour, minute, 0, 0)
            .to_zoned(TimeZone::get(zone).unwrap())
            .unwrap()
            .timestamp()
            .as_millisecond()
    }

    fn ids(periods: &[Period]) -> Vec<String> {
        periods
            .iter()
            .map(|p| format!("{}:{}", p.kind.as_str(), p.start))
            .collect()
    }

    #[test]
    fn a_day_is_finished_at_one_the_next_morning_and_not_before() {
        let day = Period::day("2026-12-15").unwrap();
        assert!(!day.is_finished(at("2026-12-16", 0, 59, NY), NY));
        assert!(day.is_finished(at("2026-12-16", 1, 0, NY), NY));
        assert_eq!(
            last_finished_day(at("2026-12-16", 0, 59, NY), NY).unwrap(),
            "2026-12-14"
        );
        assert_eq!(
            last_finished_day(at("2026-12-16", 1, 0, NY), NY).unwrap(),
            "2026-12-15"
        );
        assert_eq!(
            last_finished_day(at("2026-12-16", 23, 59, NY), NY).unwrap(),
            "2026-12-15"
        );
    }

    #[test]
    fn the_cut_over_is_local_so_the_same_instant_is_a_different_day_in_another_zone() {
        // 2026-12-16 05:30 UTC is 00:30 in New York and 11:00 in Kolkata.
        let instant = 1_797_399_000_000;
        assert_eq!(last_finished_day(instant, NY).unwrap(), "2026-12-14");
        assert_eq!(
            last_finished_day(instant, "Asia/Kolkata").unwrap(),
            "2026-12-15"
        );
    }

    #[test]
    fn a_week_follows_the_week_start_and_is_finished_at_one_after_its_last_day() {
        let mon = Period::containing(ReflectionKind::Week, "2026-12-16", WeekStart::Monday);
        let mon = mon.unwrap();
        assert_eq!(
            (mon.start.as_str(), mon.end.as_str()),
            ("2026-12-14", "2026-12-20")
        );
        let sun = Period::containing(ReflectionKind::Week, "2026-12-16", WeekStart::Sunday);
        let sun = sun.unwrap();
        assert_eq!(
            (sun.start.as_str(), sun.end.as_str()),
            ("2026-12-13", "2026-12-19")
        );
        // A Sunday starts its own Week under Sunday weeks, and ends the Week under Monday weeks.
        let sunday = Period::containing(ReflectionKind::Week, "2026-12-20", WeekStart::Sunday);
        assert_eq!(sunday.unwrap().start, "2026-12-20");
        assert!(!mon.is_finished(at("2026-12-21", 0, 59, NY), NY));
        assert!(mon.is_finished(at("2026-12-21", 1, 0, NY), NY));
        assert!(Period::starting(ReflectionKind::Week, "2026-12-14", WeekStart::Monday).is_some());
        assert!(Period::starting(ReflectionKind::Week, "2026-12-15", WeekStart::Monday).is_none());
    }

    #[test]
    fn a_month_is_calendar_and_finished_at_one_on_the_first() {
        let feb = Period::containing(ReflectionKind::Month, "2028-02-10", WeekStart::Monday);
        let feb = feb.unwrap();
        assert_eq!(
            (feb.start.as_str(), feb.end.as_str()),
            ("2028-02-01", "2028-02-29")
        );
        let dec = Period::containing(ReflectionKind::Month, "2026-12-16", WeekStart::Monday);
        let dec = dec.unwrap();
        assert_eq!(dec.end, "2026-12-31");
        assert!(!dec.is_finished(at("2027-01-01", 0, 30, NY), NY));
        assert!(dec.is_finished(at("2027-01-01", 1, 0, NY), NY));
        assert!(Period::starting(ReflectionKind::Month, "2026-12-02", WeekStart::Monday).is_none());
    }

    #[test]
    fn a_week_belongs_to_the_month_its_middle_day_is_in() {
        let ws = WeekStart::Monday;
        let across = Period::containing(ReflectionKind::Week, "2026-11-30", ws).unwrap();
        assert_eq!(across.start, "2026-11-30");
        assert_eq!(across.owner_month(ws).unwrap().start, "2026-12-01");
        let early = Period::containing(ReflectionKind::Week, "2026-11-24", ws).unwrap();
        assert_eq!(early.owner_month(ws).unwrap().start, "2026-11-01");
    }

    #[test]
    fn the_next_finish_is_the_coming_one_oclock() {
        assert_eq!(
            next_finish(at("2026-12-16", 0, 10, NY), NY).unwrap(),
            at("2026-12-16", 1, 0, NY)
        );
        assert_eq!(
            next_finish(at("2026-12-16", 1, 0, NY), NY).unwrap(),
            at("2026-12-17", 1, 0, NY)
        );
    }

    #[test]
    fn the_window_is_seven_days_this_months_finished_weeks_and_the_last_finished_month() {
        // Wed 2026-12-16 12:00: Days 9-15 are finished; Weeks (Mon) 7-13 and 14-20; the Week
        // 14-20 is not finished, and 30 Nov - 6 Dec and 7-13 Dec are.
        let now = at("2026-12-16", 12, 0, NY);
        let out = window(now, NY, WeekStart::Monday);
        let got = ids(&out);
        for day in 9..=15 {
            assert!(got.contains(&format!("day:2026-12-{day:02}")), "{got:?}");
        }
        assert!(!got.contains(&"day:2026-12-16".to_owned()));
        assert!(!got.contains(&"day:2026-12-08".to_owned()));
        assert!(got.contains(&"week:2026-11-30".to_owned()), "{got:?}");
        assert!(got.contains(&"week:2026-12-07".to_owned()));
        assert!(!got.contains(&"week:2026-12-14".to_owned()), "unfinished");
        assert!(got.contains(&"month:2026-11-01".to_owned()), "{got:?}");
        assert!(!got.contains(&"month:2026-12-01".to_owned()));
        // Oldest first; a Day before its Week.
        let at_of = |id: &str| got.iter().position(|g| g == id).unwrap();
        assert!(at_of("day:2026-12-13") < at_of("week:2026-12-07"));
        assert!(at_of("week:2026-12-07") < at_of("day:2026-12-14"));
    }

    #[test]
    fn the_window_waits_for_the_one_oclock_cut_over() {
        let before = window(at("2026-12-21", 0, 30, NY), NY, WeekStart::Monday);
        let after = window(at("2026-12-21", 1, 0, NY), NY, WeekStart::Monday);
        assert!(!ids(&before).contains(&"week:2026-12-14".to_owned()));
        assert!(ids(&after).contains(&"week:2026-12-14".to_owned()));
    }
}
