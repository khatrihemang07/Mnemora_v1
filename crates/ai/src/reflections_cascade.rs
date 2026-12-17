//! What making a Week or a Month sets off: its missing parts are made first, oldest first, so the
//! Week reads real Day Reflections and the Month real Week Reflections. Pure: the periods already
//! kept and the days with something to read are arguments.

use std::collections::{BTreeSet, HashSet};

use mnemora_core::activity::Activity;
use mnemora_core::digest::Digester;
use mnemora_core::error::AppResult;
use rusqlite::Connection;

use crate::reflections_make::Calendar;
use crate::reflections_period::{Period, WeekStart, shift};
use crate::reflections_store as store;
use crate::types::ReflectionKind;

/// The periods to make, in order, for `target`: each missing part that has something to read and
/// is finished (a Week's Days; a Month's Weeks and their Days), then `target` itself, always last.
/// `active` holds the days with something to read and must cover every day of the parts (a Month
/// and the Weeks that overlap it).
pub fn plan(
    target: &Period,
    kept: &HashSet<Period>,
    active: &BTreeSet<String>,
    week_start: WeekStart,
    is_finished: &dyn Fn(&Period) -> bool,
) -> Vec<Period> {
    let mut out = Vec::new();
    match target.kind {
        ReflectionKind::Day => {}
        ReflectionKind::Week => days_of(target, kept, active, is_finished, &mut out),
        ReflectionKind::Month => {
            for week in weeks_of(target, week_start) {
                if !has_records(&week, active) || !is_finished(&week) {
                    continue;
                }
                days_of(&week, kept, active, is_finished, &mut out);
                if !kept.contains(&week) {
                    out.push(week);
                }
            }
        }
    }
    out.push(target.clone());
    out
}

/// [`plan`] from what is stored: the Reflections kept and the days with something to read around
/// `target`, with finished meaning finished at the calendar's `now`.
pub fn plan_for(
    conn: &Connection,
    digesters: &[Box<dyn Digester>],
    activity: &Activity,
    target: &Period,
    calendar: &Calendar,
) -> AppResult<Vec<Period>> {
    // A Month's Weeks reach up to six days past either end.
    let from = shift(&target.start, -6).unwrap_or_else(|| target.start.clone());
    let to = shift(&target.end, 6).unwrap_or_else(|| target.end.clone());
    let kept: HashSet<Period> = store::overlapping(conn, None, &from, &to)?
        .into_iter()
        .map(|r| Period {
            kind: r.kind,
            start: r.start_date,
            end: r.end_date,
        })
        .collect();
    let active =
        mnemora_core::digest::active_days(conn, digesters, activity, &from, &to, &calendar.zone)?;
    let finished = |p: &Period| p.is_finished(calendar.now, &calendar.zone);
    Ok(plan(target, &kept, &active, calendar.week_start, &finished))
}

/// Whether any day of the period has something to read.
pub fn has_records(period: &Period, active: &BTreeSet<String>) -> bool {
    active
        .range(period.start.clone()..=period.end.clone())
        .next()
        .is_some()
}

/// The Weeks a Month owns, oldest first.
pub fn weeks_of(month: &Period, week_start: WeekStart) -> Vec<Period> {
    let mut weeks = Vec::new();
    let mut at = Period::containing(
        ReflectionKind::Week,
        &shift(&month.start, -6).unwrap_or_else(|| month.start.clone()),
        week_start,
    );
    while let Some(week) = at {
        if week.start > month.end {
            break;
        }
        at = shift(&week.end, 1)
            .and_then(|d| Period::containing(ReflectionKind::Week, &d, week_start));
        if week.owner_month(week_start).as_ref() == Some(month) {
            weeks.push(week);
        }
    }
    weeks
}

fn days_of(
    week: &Period,
    kept: &HashSet<Period>,
    active: &BTreeSet<String>,
    is_finished: &dyn Fn(&Period) -> bool,
    out: &mut Vec<Period>,
) {
    for day in active.range(week.start.clone()..=week.end.clone()) {
        if let Some(period) = Period::day(day)
            && !kept.contains(&period)
            && is_finished(&period)
        {
            out.push(period);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn active(days: &[&str]) -> BTreeSet<String> {
        days.iter().map(|d| (*d).to_owned()).collect()
    }

    fn ids(periods: &[Period]) -> Vec<String> {
        periods
            .iter()
            .map(|p| format!("{}:{}", p.kind.as_str(), p.start))
            .collect()
    }

    fn week(start: &str) -> Period {
        Period::starting(ReflectionKind::Week, start, WeekStart::Monday).unwrap()
    }

    fn month(start: &str) -> Period {
        Period::starting(ReflectionKind::Month, start, WeekStart::Monday).unwrap()
    }

    fn all_finished(_: &Period) -> bool {
        true
    }

    #[test]
    fn a_day_is_made_alone() {
        let day = Period::day("2026-12-09").unwrap();
        let steps = plan(
            &day,
            &HashSet::new(),
            &active(&[]),
            WeekStart::Monday,
            &all_finished,
        );
        assert_eq!(ids(&steps), ["day:2026-12-09"]);
    }

    #[test]
    fn a_week_makes_its_missing_days_that_have_records_first_oldest_first() {
        let kept: HashSet<Period> = [Period::day("2026-12-09").unwrap()].into();
        let records = active(&["2026-12-07", "2026-12-09", "2026-12-11", "2026-12-14"]);
        let steps = plan(
            &week("2026-12-07"),
            &kept,
            &records,
            WeekStart::Monday,
            &all_finished,
        );
        // The 9th is kept, the 14th is the next week's; quiet days are left out.
        assert_eq!(
            ids(&steps),
            ["day:2026-12-07", "day:2026-12-11", "week:2026-12-07"]
        );
    }

    #[test]
    fn a_month_makes_the_missing_weeks_it_owns_each_after_its_own_days() {
        // December 2026 owns the Weeks starting 30 Nov (middle day 3 Dec) to 28 Dec.
        let kept: HashSet<Period> = [week("2026-12-07")].into();
        let records = active(&[
            "2026-11-30",
            "2026-12-08",
            "2026-12-15",
            // The week of 21 Dec has nothing; the one of 28 Dec reaches into January.
            "2026-12-29",
        ]);
        let steps = plan(
            &month("2026-12-01"),
            &kept,
            &records,
            WeekStart::Monday,
            &all_finished,
        );
        assert_eq!(
            ids(&steps),
            [
                "day:2026-11-30",
                "week:2026-11-30",
                // The Week of the 7th is kept, so only its Day that is missing is made.
                "day:2026-12-08",
                "day:2026-12-15",
                "week:2026-12-14",
                "day:2026-12-29",
                "week:2026-12-28",
                "month:2026-12-01",
            ]
        );
    }

    #[test]
    fn parts_that_are_not_finished_are_left_out_and_the_target_stays() {
        let records = active(&["2026-12-14", "2026-12-16"]);
        let finished = |p: &Period| p.end.as_str() < "2026-12-16";
        let steps = plan(
            &week("2026-12-14"),
            &HashSet::new(),
            &records,
            WeekStart::Monday,
            &finished,
        );
        assert_eq!(ids(&steps), ["day:2026-12-14", "week:2026-12-14"]);
    }
}
