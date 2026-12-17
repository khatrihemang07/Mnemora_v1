//! How a Next carries over from one Day to the next. An Intention stays in the Next until it looks
//! done (the Model judges that and leaves it out), the person dismisses it, or it is three days
//! old counted from the Day it was first seen; after that the Week names it once as possibly
//! dropped. Everything here is pure, so the rules are tested without a Provider.

use crate::reflections::next_key;
use crate::reflections_period::days_between;
use crate::types::{NextItem, NextKind, Reflection};

/// How many days an Intention stays in the Next, counting the Day it was first seen as the first:
/// it shows in the Next of its first Day and the two after, and is gone from the third day after.
pub const INTENTION_DAYS: i64 = 3;
/// The most items a Reflection's Next keeps.
pub const NEXT_ITEMS: usize = 7;

/// Whole days from the Day `item` was first seen to `day`.
fn age(item: &NextItem, day: &str) -> Option<i64> {
    days_between(item.since.as_deref()?, day)
}

/// The items of a Reflection's Next with the Day each was first seen filled in: a Reflection
/// from before `since` existed counts its items from its own first day.
pub fn with_since(reflection: &Reflection) -> Vec<NextItem> {
    reflection
        .next
        .iter()
        .map(|item| {
            let mut item = item.clone();
            if item.since.is_none() {
                item.since = Some(reflection.start_date.clone());
            }
            item
        })
        .collect()
}

/// Gives each of `items` the Day it was first seen: the Day of the item of `previous` with the
/// same key, or `day` when it is new. What the Model sent as `since` is never trusted.
pub fn stamp(items: Vec<NextItem>, previous: &[NextItem], day: &str) -> Vec<NextItem> {
    items
        .into_iter()
        .map(|mut item| {
            let key = next_key(&item);
            item.since = previous
                .iter()
                .find(|p| next_key(p) == key)
                .and_then(|p| p.since.clone())
                .or_else(|| Some(day.to_owned()));
            item
        })
        .collect()
}

/// The Next of a Week or a Month with the Day each item was first seen: an item the Reflections
/// it is made from carried keeps their earliest day; any other is first seen on the period's last
/// day, `last_day`.
pub fn carry_into_period(
    items: Vec<NextItem>,
    parts: &[Reflection],
    last_day: &str,
) -> Vec<NextItem> {
    let earlier: Vec<NextItem> = parts.iter().flat_map(with_since).collect();
    stamp(items, &earlier, last_day)
}

/// Whether an Intention is too old to be in the Next of `day`.
pub fn expired(item: &NextItem, day: &str) -> bool {
    item.kind == NextKind::Intention && age(item, day).is_some_and(|days| days >= INTENTION_DAYS)
}

/// `items` without the Intentions that expired by `day`, and at most [`NEXT_ITEMS`] of them (the
/// Model puts the most important first).
pub fn settle(items: Vec<NextItem>, day: &str) -> Vec<NextItem> {
    items
        .into_iter()
        .filter(|item| !expired(item, day))
        .take(NEXT_ITEMS)
        .collect()
}

/// An Intention on its last showing, with the Day it was first seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dropped {
    /// The line the person read.
    pub line: String,
    /// The Entry it came from, when it came from one.
    pub source_id: Option<String>,
    /// The Day it was first seen.
    pub first_seen: String,
}

/// The Intentions of a Week that were still open on their last day in a Next: the Next of the
/// following day no longer has them, so the Week names them once as possibly dropped. Each is
/// listed once, whatever Days it showed in.
pub fn dropped(days: &[Reflection]) -> Vec<Dropped> {
    let mut out: Vec<Dropped> = Vec::new();
    for day in days {
        for item in with_since(day) {
            let last_showing = item.kind == NextKind::Intention
                && age(&item, &day.start_date) == Some(INTENTION_DAYS - 1);
            let first_seen = item.since.clone().unwrap_or_default();
            if last_showing && !out.iter().any(|d| same(d, &item)) {
                out.push(Dropped {
                    line: item.line,
                    source_id: item.source_id,
                    first_seen,
                });
            }
        }
    }
    out
}

fn same(dropped: &Dropped, item: &NextItem) -> bool {
    match (&dropped.source_id, &item.source_id) {
        (Some(a), Some(b)) => a == b,
        _ => dropped.line == item.line,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::ReflectionKind;

    fn item(kind: NextKind, line: &str, source: Option<&str>, since: Option<&str>) -> NextItem {
        let mut item = NextItem {
            key: String::new(),
            kind,
            line: line.to_owned(),
            source_id: source.map(str::to_owned),
            source_module: None,
            since: since.map(str::to_owned),
            proposal: None,
            handled: None,
        };
        item.key = next_key(&item);
        item
    }

    fn day(start: &str, next: Vec<NextItem>) -> Reflection {
        Reflection {
            id: format!("reflection:day:{start}"),
            kind: ReflectionKind::Day,
            start_date: start.to_owned(),
            end_date: start.to_owned(),
            verdict: "v".into(),
            body: "b".into(),
            next,
            sources: Vec::new(),
            made_at: 0,
            provider_name: "p".into(),
            model: "m".into(),
            made_from: None,
            first_made_at: 0,
        }
    }

    #[test]
    fn a_new_item_is_first_seen_today_and_a_carried_one_keeps_its_day() {
        let previous = vec![item(
            NextKind::Intention,
            "Call the dentist",
            Some("e1"),
            Some("2026-12-13"),
        )];
        let made = vec![
            // The Model rewords it and tries to set its own date; the key (kind and source) is what matches.
            item(
                NextKind::Intention,
                "Ring the dentist",
                Some("e1"),
                Some("2026-12-16"),
            ),
            item(NextKind::Intention, "Send the parcel", Some("e2"), None),
        ];
        let stamped = stamp(made, &previous, "2026-12-15");
        assert_eq!(stamped[0].since.as_deref(), Some("2026-12-13"));
        assert_eq!(stamped[1].since.as_deref(), Some("2026-12-15"));
    }

    #[test]
    fn a_week_or_month_next_keeps_the_first_seen_day_of_what_its_days_carried() {
        let days = vec![
            day(
                "2026-12-08",
                vec![item(
                    NextKind::Intention,
                    "Call",
                    Some("e1"),
                    Some("2026-12-07"),
                )],
            ),
            day(
                "2026-12-09",
                vec![item(
                    NextKind::Intention,
                    "Call",
                    Some("e1"),
                    Some("2026-12-07"),
                )],
            ),
        ];
        let made = vec![
            item(NextKind::Intention, "Ring", Some("e1"), Some("2026-12-14")),
            item(NextKind::Slipping, "Parcel", Some("t1"), None),
        ];
        let stamped = carry_into_period(made, &days, "2026-12-14");
        assert_eq!(stamped[0].since.as_deref(), Some("2026-12-07"));
        assert_eq!(stamped[1].since.as_deref(), Some("2026-12-14"));
    }

    #[test]
    fn an_intention_shows_in_three_nexts_then_goes() {
        let first_seen = "2026-12-12";
        let intention = item(NextKind::Intention, "Call", Some("e1"), Some(first_seen));
        let on = |d: &str| settle(vec![intention.clone()], d).len();
        assert_eq!(
            (on("2026-12-12"), on("2026-12-13"), on("2026-12-14")),
            (1, 1, 1)
        );
        assert_eq!(on("2026-12-15"), 0, "three days old");
        // Only Intentions expire; a Slipping Task is made again from the Digest each day.
        let slipping = item(NextKind::Slipping, "Parcel", Some("t1"), Some(first_seen));
        assert_eq!(settle(vec![slipping], "2026-12-20").len(), 1);
    }

    #[test]
    fn a_next_keeps_at_most_seven_items_most_important_first() {
        let many: Vec<NextItem> = (0..10)
            .map(|n| item(NextKind::Win, &format!("win {n}"), None, Some("2026-12-15")))
            .collect();
        let kept = settle(many, "2026-12-15");
        assert_eq!(kept.len(), NEXT_ITEMS);
        assert_eq!(kept[0].line, "win 0");
    }

    #[test]
    fn an_old_reflection_counts_its_items_from_its_own_day() {
        let old = day(
            "2026-12-10",
            vec![item(NextKind::Intention, "Call", Some("e1"), None)],
        );
        assert_eq!(with_since(&old)[0].since.as_deref(), Some("2026-12-10"));
    }

    #[test]
    fn the_week_names_an_intention_once_on_its_last_showing() {
        let seen = Some("2026-12-14");
        let week = vec![
            day(
                "2026-12-14",
                vec![item(NextKind::Intention, "Call", Some("e1"), seen)],
            ),
            day(
                "2026-12-15",
                vec![item(NextKind::Intention, "Call", Some("e1"), seen)],
            ),
            day(
                "2026-12-16",
                vec![item(NextKind::Intention, "Call", Some("e1"), seen)],
            ),
            // One that was done on the second day never reached its last showing.
            day(
                "2026-12-14",
                vec![item(NextKind::Intention, "Post", Some("e2"), seen)],
            ),
            day(
                "2026-12-16",
                vec![item(
                    NextKind::Slipping,
                    "Parcel",
                    Some("t1"),
                    Some("2026-12-14"),
                )],
            ),
        ];
        let dropped = dropped(&week);
        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].source_id.as_deref(), Some("e1"));
        assert_eq!(dropped[0].first_seen, "2026-12-14");
    }
}
