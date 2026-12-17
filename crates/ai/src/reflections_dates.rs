//! Which days, Weeks and Months in a range have something to read, for the date picker. Pure: the
//! days with something to read (a Day whose Digest is not quiet) are an argument.

use std::collections::BTreeSet;

use crate::reflections_period::{Period, WeekStart};
use crate::types::ReflectionKind;

/// The days with something to read, and the Weeks and Months that touch the range and hold one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Marks {
    /// The days of the range with something to read.
    pub days: Vec<String>,
    /// First days of the Weeks that touch the range and have such a day (whole Week counted).
    pub weeks: Vec<String>,
    /// First days of the Months that touch the range and have such a day (whole Month counted).
    pub months: Vec<String>,
}

/// The days to look at so that every Week and Month touching `from` to `to` is judged whole.
pub fn reach(from: &str, to: &str, week_start: WeekStart) -> Option<(String, String)> {
    let first = [ReflectionKind::Week, ReflectionKind::Month]
        .map(|k| Period::containing(k, from, week_start).map(|p| p.start))
        .into_iter()
        .flatten()
        .min()?;
    let last = [ReflectionKind::Week, ReflectionKind::Month]
        .map(|k| Period::containing(k, to, week_start).map(|p| p.end))
        .into_iter()
        .flatten()
        .max()?;
    Some((first, last))
}

/// What `active` (read over [`reach`]) says about the range.
pub fn marks(active: &BTreeSet<String>, from: &str, to: &str, week_start: WeekStart) -> Marks {
    let days = active
        .range(from.to_owned()..=to.to_owned())
        .cloned()
        .collect();
    let mut weeks = BTreeSet::new();
    let mut months = BTreeSet::new();
    for day in active {
        for (kind, set) in [
            (ReflectionKind::Week, &mut weeks),
            (ReflectionKind::Month, &mut months),
        ] {
            if let Some(p) = Period::containing(kind, day, week_start)
                && p.start.as_str() <= to
                && p.end.as_str() >= from
            {
                set.insert(p.start);
            }
        }
    }
    Marks {
        days,
        weeks: weeks.into_iter().collect(),
        months: months.into_iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn active(days: &[&str]) -> BTreeSet<String> {
        days.iter().map(|d| (*d).to_owned()).collect()
    }

    #[test]
    fn the_reach_covers_whole_weeks_and_months_around_the_range() {
        // 9 to 15 Dec 2026: the Week of Mon 7 Dec starts first, December starts the 1st; the
        // Week of Mon 14 Dec ends the 20th and December the 31st.
        assert_eq!(
            reach("2026-12-09", "2026-12-15", WeekStart::Monday),
            Some(("2026-12-01".to_owned(), "2026-12-31".to_owned()))
        );
        assert_eq!(
            reach("2026-12-09", "2026-12-15", WeekStart::Sunday),
            Some(("2026-12-01".to_owned(), "2026-12-31".to_owned()))
        );
        assert_eq!(reach("nonsense", "2026-12-15", WeekStart::Monday), None);
    }

    #[test]
    fn a_week_can_be_made_when_any_of_its_days_has_records_even_outside_the_range() {
        // Range: the 9th to the 10th. A record on the 13th is in the same Week and the Month, not
        // in the range.
        let marks = marks(
            &active(&["2026-12-02", "2026-12-10", "2026-12-13", "2026-12-14"]),
            "2026-12-09",
            "2026-12-10",
            WeekStart::Monday,
        );
        assert_eq!(marks.days, ["2026-12-10"]);
        // The Week of the 14th does not touch the range; the Week of the 7th does.
        assert_eq!(marks.weeks, ["2026-12-07"]);
        assert_eq!(marks.months, ["2026-12-01"]);
    }

    #[test]
    fn a_week_across_two_months_marks_both_when_the_range_touches_both() {
        let marks = marks(
            &active(&["2026-11-30", "2026-12-02"]),
            "2026-11-30",
            "2026-12-03",
            WeekStart::Monday,
        );
        assert_eq!(marks.weeks, ["2026-11-30"]);
        assert_eq!(marks.months, ["2026-11-01", "2026-12-01"]);
    }
}
