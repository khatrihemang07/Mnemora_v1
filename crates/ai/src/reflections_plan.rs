//! Which Reflections are due now. Pure: the clock, the settings and what is stored are arguments,
//! so the rules are tested without a Provider or a database. The loop that makes them is thin
//! and asks this again after every one it makes, because a Day made makes its Week eligible.
//!
//! A Reflection is due when its period is finished and
//! - none is kept and it is in the window (`reflections_period::window`), the Day or the Week has
//!   something to read (a kept Reflection of its Days, of its Weeks), or
//! - one is kept and a change dated in its period came after it was made (stale), or a
//!   Reflection it is made from was made after it (the cascade).

use std::collections::{HashMap, HashSet};

use crate::reflections_period::{Period, WeekStart, last_finished_day, rank, shift, window};
use crate::types::ReflectionKind;

/// Days back from the last finished Day that a kept Reflection is still checked for staleness.
pub const REFRESH_DAYS: i64 = 35;

/// A kept Reflection, as far as planning needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    /// Its period.
    pub period: Period,
    /// When it was made, in milliseconds.
    pub made_at: i64,
    /// The newest change it was made from, in milliseconds.
    pub made_from: Option<i64>,
    /// The ids of the Entries and Tasks it read.
    pub sources: Vec<String>,
    /// How far this device's change log had been read when it made it (local sequence): what
    /// counts as a change since, however old the change's own time. None for one another device
    /// made, which falls back to `made_from`.
    pub read_seq: Option<i64>,
}

/// One change of an Entry, Task or Comment, as far as staleness needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// When it was made, in milliseconds.
    pub at: i64,
    /// The Page date or Due date it touches, when it has one.
    pub date: Option<String>,
    /// The Entry or Task it is about.
    pub item: String,
    /// Where it reached this device's change log (local sequence), when known. A change Sync
    /// brought keeps its origin's time but gets a fresh sequence.
    pub seq: Option<i64>,
}

/// What planning needs to know.
pub struct Facts<'a> {
    /// The clock, in milliseconds.
    pub now: i64,
    /// The device's zone.
    pub zone: &'a str,
    /// The first day of the week.
    pub week_start: WeekStart,
    /// Every Reflection kept (older ones than the refresh span are ignored).
    pub kept: &'a [Kept],
    /// The changes made since the oldest kept Reflection in the refresh span was made from.
    pub changes: &'a [Change],
    /// Periods to leave out: ones that gave nothing to say, or failed, this time round.
    pub skip: &'a HashSet<Period>,
}

/// The Reflections due now, oldest first (Days before their Week, Weeks before their Month).
pub fn due(facts: &Facts<'_>) -> Vec<Period> {
    let Some(last) = last_finished_day(facts.now, facts.zone) else {
        return Vec::new();
    };
    let by_period: HashMap<&Period, &Kept> = facts.kept.iter().map(|k| (&k.period, k)).collect();
    let refresh_from = shift(&last, -REFRESH_DAYS).unwrap_or_default();
    let mut candidates = window(facts.now, facts.zone, facts.week_start);
    for kept in facts.kept {
        let recent = kept.period.end >= refresh_from;
        let finished = kept.period.is_finished(facts.now, facts.zone);
        if recent && finished && !candidates.contains(&kept.period) {
            candidates.push(kept.period.clone());
        }
    }
    let mut out: Vec<Period> = candidates
        .into_iter()
        .filter(|p| !facts.skip.contains(p))
        .filter(|p| match by_period.get(p) {
            None => has_material(facts, p),
            Some(kept) => is_stale(facts, kept) || made_from_newer(facts, kept),
        })
        .collect();
    out.sort_by(|a, b| (&a.end, rank(a.kind), &a.start).cmp(&(&b.end, rank(b.kind), &b.start)));
    out
}

/// Whether a missing Reflection has anything to be made from. A Day always has its own Digest to
/// read; a Week or a Month waits until a Reflection it is made from exists.
fn has_material(facts: &Facts<'_>, period: &Period) -> bool {
    match period.kind {
        ReflectionKind::Day => true,
        ReflectionKind::Week => facts
            .kept
            .iter()
            .any(|k| k.period.kind == ReflectionKind::Day && period.has_day(&k.period.start)),
        ReflectionKind::Month => facts.kept.iter().any(|k| {
            k.period.kind == ReflectionKind::Week
                && k.period.owner_month(facts.week_start).as_ref() == Some(period)
        }),
    }
}

/// Whether a change dated in the period (or about something the Reflection read) was made after
/// the Reflection's newest change. A Reflection that says nothing about when keeps its making.
pub fn is_stale(facts: &Facts<'_>, kept: &Kept) -> bool {
    let since = kept.made_from.unwrap_or(kept.made_at);
    let span = kept.period.span_ms(facts.zone);
    facts.changes.iter().any(|change| {
        let newer = match (kept.read_seq, change.seq) {
            (Some(read), Some(seq)) => seq > read,
            _ => change.at > since,
        };
        newer
            && (change
                .date
                .as_deref()
                .is_some_and(|d| kept.period.has_day(d))
                || span.is_some_and(|(from, to)| (from..to).contains(&change.at))
                || kept.sources.contains(&change.item))
    })
}

/// Whether a Reflection this one is made from was made after it.
fn made_from_newer(facts: &Facts<'_>, kept: &Kept) -> bool {
    let newer = |child: &Kept| child.made_at > kept.made_at;
    match kept.period.kind {
        ReflectionKind::Day => false,
        ReflectionKind::Week => facts.kept.iter().any(|k| {
            k.period.kind == ReflectionKind::Day && kept.period.has_day(&k.period.start) && newer(k)
        }),
        ReflectionKind::Month => facts.kept.iter().any(|k| {
            k.period.kind == ReflectionKind::Week
                && k.period.owner_month(facts.week_start).as_ref() == Some(&kept.period)
                && newer(k)
        }),
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    use jiff::tz::TimeZone;

    use super::*;

    const ZONE: &str = "America/New_York";
    const HOUR: i64 = 3_600_000;

    fn at(day: &str, hour: i8) -> i64 {
        let date: Date = day.parse().unwrap();
        date.at(hour, 0, 0, 0)
            .to_zoned(TimeZone::get(ZONE).unwrap())
            .unwrap()
            .timestamp()
            .as_millisecond()
    }

    fn kept(kind: ReflectionKind, start: &str, made_at: i64) -> Kept {
        let period = Period::containing(kind, start, WeekStart::Monday).unwrap();
        Kept {
            period,
            made_at,
            made_from: Some(made_at - HOUR),
            sources: Vec::new(),
            read_seq: None,
        }
    }

    fn run(now: i64, kept: &[Kept], changes: &[Change], skip: &HashSet<Period>) -> Vec<String> {
        due(&Facts {
            now,
            zone: ZONE,
            week_start: WeekStart::Monday,
            kept,
            changes,
            skip,
        })
        .iter()
        .map(|p| format!("{}:{}", p.kind.as_str(), p.start))
        .collect()
    }

    /// The Days due: these tests keep Days only, so their Weeks are missing and not the point.
    fn days(now: i64, kept: &[Kept], changes: &[Change]) -> Vec<String> {
        let mut due = run(now, kept, changes, &none());
        due.retain(|p| p.starts_with("day:"));
        due
    }

    fn none() -> HashSet<Period> {
        HashSet::new()
    }

    #[test]
    fn with_nothing_kept_the_last_seven_finished_days_are_due_oldest_first_and_no_week_yet() {
        let got = run(at("2026-12-16", 12), &[], &[], &none());
        let days: Vec<String> = (9..=15).map(|d| format!("day:2026-12-{d:02}")).collect();
        assert_eq!(got, days, "a Week waits for a Day Reflection to exist");
    }

    #[test]
    fn a_week_is_due_once_a_day_of_it_is_kept_and_a_month_once_a_week_of_it_is() {
        let now = at("2026-12-02", 9);
        let day = kept(ReflectionKind::Day, "2026-11-26", at("2026-11-27", 2));
        let got = run(now, std::slice::from_ref(&day), &[], &none());
        assert!(got.contains(&"week:2026-11-23".to_owned()), "{got:?}");
        assert!(!got.contains(&"month:2026-11-01".to_owned()), "{got:?}");
        let week = kept(ReflectionKind::Week, "2026-11-23", at("2026-12-02", 2));
        let got = run(now, &[day, week], &[], &none());
        assert!(got.contains(&"month:2026-11-01".to_owned()), "{got:?}");
    }

    #[test]
    fn a_current_reflection_is_skipped_made_here_or_synced_in() {
        let now = at("2026-12-16", 12);
        let all: Vec<Kept> = (9..=15)
            .map(|d| {
                let day = format!("2026-12-{d:02}");
                kept(
                    ReflectionKind::Day,
                    &day,
                    at(&format!("2026-12-{:02}", d + 1), 2),
                )
            })
            .collect();
        let got = run(now, &all, &[], &none());
        assert!(!got.iter().any(|p| p.starts_with("day:")), "{got:?}");
    }

    #[test]
    fn a_change_dated_in_the_period_after_it_was_made_makes_it_stale() {
        let now = at("2026-12-16", 12);
        let made = at("2026-12-14", 2);
        let day = kept(ReflectionKind::Day, "2026-12-12", made);
        let dated = |at: i64, date: &str| Change {
            at,
            date: Some(date.to_owned()),
            item: "e1".into(),
            seq: None,
        };
        let mut kept_days: Vec<Kept> = (9..=15)
            .filter(|d| *d != 12)
            .map(|d| {
                kept(
                    ReflectionKind::Day,
                    &format!("2026-12-{d:02}"),
                    at("2026-12-16", 2),
                )
            })
            .collect();
        kept_days.push(day);
        // An Entry of the 12th edited today: stale. One dated beyond the days: not.
        let got = days(now, &kept_days, &[dated(now - HOUR, "2026-12-12")]);
        assert_eq!(got, ["day:2026-12-12"]);
        let got = days(now, &kept_days, &[dated(now - HOUR, "2026-12-30")]);
        assert!(got.is_empty(), "{got:?}");
        // A change before it was made from is already in it.
        let got = days(now, &kept_days, &[dated(made - 2 * HOUR, "2026-12-12")]);
        assert!(got.is_empty(), "{got:?}");
    }

    #[test]
    fn a_task_finished_in_the_period_or_one_the_reflection_read_makes_it_stale() {
        let now = at("2026-12-16", 12);
        let mut day = kept(ReflectionKind::Day, "2026-12-12", at("2026-12-14", 2));
        day.sources = vec!["task-9".into()];
        let rest: Vec<Kept> = (9..=15)
            .filter(|d| *d != 12)
            .map(|d| {
                kept(
                    ReflectionKind::Day,
                    &format!("2026-12-{d:02}"),
                    at("2026-12-16", 2),
                )
            })
            .collect();
        let all = [rest, vec![day]].concat();
        // Finished on the 12th (the change's own time is in the period) but recorded late.
        let in_period = Change {
            at: at("2026-12-12", 15),
            date: None,
            item: "t".into(),
            seq: None,
        };
        let late = Change {
            at: at("2026-12-15", 15),
            date: None,
            item: "task-9".into(),
            seq: None,
        };
        let other = Change {
            at: at("2026-12-15", 15),
            date: Some("2026-12-30".into()),
            item: "elsewhere".into(),
            seq: None,
        };
        assert!(days(now, &all, &[in_period]).is_empty(), "before made_from");
        assert_eq!(days(now, &all, &[late]), ["day:2026-12-12"]);
        assert!(days(now, &all, &[other]).is_empty());
    }

    #[test]
    fn a_refreshed_day_makes_its_week_stale_and_a_refreshed_week_its_month() {
        let now = at("2026-12-02", 9);
        let day = |d: &str, made: i64| kept(ReflectionKind::Day, d, made);
        let mut all = vec![
            // Days of the Week 23-29 Nov, then the Week, then the Month, each made after the last.
            day("2026-11-25", at("2026-11-26", 2)),
            day("2026-11-26", at("2026-11-30", 1)),
            day("2026-11-27", at("2026-11-30", 1)),
            day("2026-11-28", at("2026-11-30", 1)),
            day("2026-11-29", at("2026-11-30", 1)),
            kept(ReflectionKind::Week, "2026-11-23", at("2026-11-30", 2)),
            kept(ReflectionKind::Month, "2026-11-01", at("2026-12-01", 2)),
            day("2026-11-30", at("2026-12-01", 2)),
            day("2026-12-01", at("2026-12-02", 2)),
        ];
        assert!(
            run(now, &all, &[], &none()).is_empty(),
            "everything is current"
        );
        // The 25th is made again: its Week is stale, and nothing else.
        all[0].made_at = at("2026-12-02", 3);
        assert_eq!(run(now, &all, &[], &none()), ["week:2026-11-23"]);
        // The Week made again makes the Month stale.
        all[5].made_at = at("2026-12-02", 4);
        assert_eq!(run(now, &all, &[], &none()), ["month:2026-11-01"]);
    }

    #[test]
    fn a_period_skipped_this_round_is_left_out() {
        let now = at("2026-12-16", 12);
        let mut skip = none();
        skip.insert(Period::day("2026-12-09").unwrap());
        let got = run(now, &[], &[], &skip);
        assert!(!got.contains(&"day:2026-12-09".to_owned()));
        assert_eq!(got.len(), 6);
    }

    #[test]
    fn nothing_is_due_before_the_cut_over() {
        let got = run(at("2026-12-16", 0), &[], &[], &none());
        assert_eq!(got.last().unwrap(), "day:2026-12-14", "{got:?}");
    }

    #[test]
    fn a_reflection_older_than_the_refresh_span_is_not_checked() {
        let now = at("2026-12-16", 12);
        let old = kept(ReflectionKind::Day, "2026-10-01", at("2026-10-02", 2));
        let change = Change {
            at: now - HOUR,
            date: Some("2026-10-01".into()),
            item: "e".into(),
            seq: None,
        };
        let got = run(now, &[old], &[change], &none());
        assert!(!got.contains(&"day:2026-10-01".to_owned()));
    }

    #[test]
    fn a_marked_reflection_goes_by_arrival_not_by_the_age_of_a_change() {
        let now = at("2026-12-16", 12);
        let mut day = kept(ReflectionKind::Day, "2026-12-12", at("2026-12-14", 2));
        day.read_seq = Some(50);
        let change = |seq: i64| Change {
            at: day.made_at - 5 * HOUR, // dated long before it was made
            date: Some("2026-12-12".into()),
            item: "e".into(),
            seq: Some(seq),
        };
        assert!(
            !days(now, std::slice::from_ref(&day), &[change(50)])
                .contains(&"day:2026-12-12".to_owned())
        );
        assert!(
            days(now, std::slice::from_ref(&day), &[change(51)])
                .contains(&"day:2026-12-12".to_owned())
        );
    }
}
