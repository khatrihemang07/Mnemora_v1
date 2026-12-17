//! Digest: the picture of a period, built from what the Journal and the Tasks are now (ADR 0002,
//! 0021). State first, Activity as context: a deleted Entry is simply not there, and the change
//! log only explains how a Task got where it is (pushes, how long it waited). The app does the
//! sorting and weighing, so the Model (or a Reflection, later) only has to understand.
//!
//! A Module gives a [`Digester`] through `Module::digest` and returns its own section of a
//! period. [`build`] asks the Modules that are on and puts the sections together within a byte
//! room; the `digest` Tool ([`tool`]) is a thin reader over it, and Rust callers use [`build`]
//! directly.

pub mod tool;

use std::collections::BTreeSet;

use rusqlite::Connection;
use serde_json::{Map, Value, json};

use crate::activity::Activity;
use crate::activity::tool::weekday_of;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::local_time;
use crate::tool::Item;

/// Bytes kept free for what the Digest adds around its sections (the period and the notes).
const FRAME_BYTES: usize = 1024;

/// A run of local days, in the zone the client reads them in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Period {
    /// First local day, `YYYY-MM-DD`.
    pub from: String,
    /// Last local day, `YYYY-MM-DD`.
    pub to: String,
    /// The day after `to`: what "due next" means.
    pub next_day: String,
    /// The IANA zone the days and times are read in.
    pub zone: String,
    /// The instant `from` starts, UTC milliseconds.
    pub start_ms: i64,
    /// The instant after `to` ends, UTC milliseconds (not included).
    pub end_ms: i64,
}

impl Period {
    /// The period from `from` to `to` (both local days, `YYYY-MM-DD`) in `zone`. A reversed range,
    /// or a day the zone cannot read, is a refusal worded for the Model.
    pub fn new(from: &str, to: &str, zone: &str) -> Result<Self, &'static str> {
        if from > to {
            return Err("The start date is after the end date.");
        }
        let refused = "The days could not be read in the device's time zone.";
        let start_ms = local_time::day_start(from, zone).ok_or(refused)?;
        let end_ms = local_time::day_end(to, zone).ok_or(refused)?;
        let next_day = to
            .parse::<jiff::civil::Date>()
            .ok()
            .and_then(|day| day.tomorrow().ok())
            .ok_or(refused)?
            .to_string();
        Ok(Self {
            from: from.to_owned(),
            to: to.to_owned(),
            next_day,
            zone: zone.to_owned(),
            start_ms,
            end_ms,
        })
    }

    /// Whether the instant falls inside the period.
    pub const fn contains(&self, ms: i64) -> bool {
        ms >= self.start_ms && ms < self.end_ms
    }

    /// Whether the local day (`YYYY-MM-DD`) is one of the period's.
    pub fn has_day(&self, day: &str) -> bool {
        self.from.as_str() <= day && day <= self.to.as_str()
    }

    fn json(&self) -> Value {
        json!({
            "from": self.from,
            "from_weekday": weekday_of(&self.from),
            "to": self.to,
            "to_weekday": weekday_of(&self.to),
            "next_day": self.next_day,
            "next_day_weekday": weekday_of(&self.next_day),
        })
    }
}

/// What a Module reads besides the database when it builds its section.
pub struct DigestCx<'a> {
    /// The days to describe.
    pub period: &'a Period,
    /// Every Module's Activity, for a Module that needs the log's own reading.
    pub activity: &'a Activity,
    /// The most bytes this section may take once serialised. A Module that has more to say keeps
    /// the most meaningful and says what it left out in `notes`.
    pub room: usize,
}

/// One Module's part of a Digest.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    /// The section as the Model reads it.
    pub body: Value,
    /// Every Entry or Task the body names, so an answer may cite them.
    pub items: Vec<Item>,
    /// Short sentences about what was cut, and how to read it in full.
    pub notes: Vec<String>,
}

/// How a Module describes a period. Returned by `Module::digest`; only the Modules that are on are
/// asked.
pub trait Digester: Send + Sync {
    /// The Module's id: the key its section has in the Digest.
    fn module(&self) -> &'static str;

    /// Whether the section takes whatever room the other sections leave (the Journal's text) and
    /// not a share of it. Compact sections are built first.
    fn greedy(&self) -> bool {
        false
    }

    /// The Module's section of the period, within `cx.room`.
    fn section(&self, conn: &Connection, cx: &DigestCx<'_>) -> AppResult<Section>;

    /// Whether `body` (the section it gave) says nothing happened in the period: nothing written,
    /// finished, created or commented. What stands open is not activity. A Reflection is made only
    /// for a period where something happened.
    fn is_quiet(&self, _body: &Value) -> bool {
        false
    }

    /// The earliest local day the Module has anything dated, or none. The default knows nothing.
    fn earliest_day(&self, _conn: &Connection, _zone: &str) -> AppResult<Option<String>> {
        Ok(None)
    }

    /// The local days from `from` to `to` (inclusive) on which this Module's section is not
    /// quiet. The default reads each day's section; a Module overrides it with a cheaper query
    /// that gives the same answer.
    fn active_days(
        &self,
        conn: &Connection,
        activity: &Activity,
        from: &str,
        to: &str,
        zone: &str,
    ) -> AppResult<BTreeSet<String>> {
        let mut out = BTreeSet::new();
        for day in days_between(from, to) {
            let period = Period::new(&day, &day, zone)
                .map_err(|refused| AppError::new(ErrorCode::Validation, refused))?;
            let section = self.section(
                conn,
                &DigestCx {
                    period: &period,
                    activity,
                    room: usize::MAX / 2,
                },
            )?;
            if !self.is_quiet(&section.body) {
                out.insert(day);
            }
        }
        Ok(out)
    }
}

/// The earliest local day any Module has something dated (an Entry's Page or time, a Task's
/// creation), or none when nothing is.
pub fn earliest_day(
    conn: &Connection,
    digesters: &[Box<dyn Digester>],
    zone: &str,
) -> AppResult<Option<String>> {
    let mut best: Option<String> = None;
    for digester in digesters {
        if let Some(day) = digester.earliest_day(conn, zone)?
            && best.as_ref().is_none_or(|b| day < *b)
        {
            best = Some(day);
        }
    }
    Ok(best)
}

/// Every local day from `from` to `to`, inclusive (none when reversed or not dates).
pub fn days_between(from: &str, to: &str) -> Vec<String> {
    let (Ok(mut day), Ok(last)) = (
        from.parse::<jiff::civil::Date>(),
        to.parse::<jiff::civil::Date>(),
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    while day <= last {
        out.push(day.to_string());
        match day.tomorrow() {
            Ok(next) => day = next,
            Err(_) => break,
        }
    }
    out
}

/// The local days from `from` to `to` (inclusive) on which a Digest of that day would not be
/// quiet, across the Modules given: the days with something to read.
pub fn active_days(
    conn: &Connection,
    digesters: &[Box<dyn Digester>],
    activity: &Activity,
    from: &str,
    to: &str,
    zone: &str,
) -> AppResult<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    for digester in digesters {
        out.extend(digester.active_days(conn, activity, from, to, zone)?);
    }
    Ok(out)
}

/// The sections of every Module that is on, for one period.
#[derive(Debug, Clone, PartialEq)]
pub struct Digest {
    /// The period described.
    pub period: Period,
    /// Each Module's section, in the order the Modules were given.
    pub sections: Vec<(&'static str, Section)>,
    /// Every section says the period was quiet (see [`Digester::is_quiet`]); also true when no
    /// Module gave one.
    pub quiet: bool,
}

impl Digest {
    /// The Digest as the Model reads it: `period`, one key per Module, and `notes` when anything
    /// was cut.
    pub fn json(&self) -> Value {
        let mut out = Map::new();
        out.insert("period".to_owned(), self.period.json());
        for (module, section) in &self.sections {
            out.insert((*module).to_owned(), section.body.clone());
        }
        let notes = self.notes();
        if !notes.is_empty() {
            out.insert("notes".to_owned(), json!(notes));
        }
        Value::Object(out)
    }

    /// Every Entry and Task the Digest names, each once.
    pub fn items(&self) -> Vec<Item> {
        let mut seen = std::collections::HashSet::new();
        self.sections
            .iter()
            .flat_map(|(_, section)| section.items.iter())
            .filter(|item| seen.insert(item.id.as_str()))
            .cloned()
            .collect()
    }

    /// What every section says it cut.
    pub fn notes(&self) -> Vec<String> {
        self.sections
            .iter()
            .flat_map(|(_, section)| section.notes.iter().cloned())
            .collect()
    }
}

/// The Digest of `period` from the Modules that are on, in `room` bytes. The compact sections are
/// built first; a greedy one (the Journal's text) gets what they leave.
pub fn build(
    conn: &Connection,
    digesters: &[Box<dyn Digester>],
    activity: &Activity,
    period: &Period,
    room: usize,
) -> AppResult<Digest> {
    let mut left = room.saturating_sub(FRAME_BYTES);
    let mut sections: Vec<Option<Section>> = digesters.iter().map(|_| None).collect();
    for greedy in [false, true] {
        for (at, digester) in digesters.iter().enumerate() {
            if digester.greedy() != greedy {
                continue;
            }
            let section = digester.section(
                conn,
                &DigestCx {
                    period,
                    activity,
                    room: left,
                },
            )?;
            left = left.saturating_sub(section.body.to_string().len());
            sections[at] = Some(section);
        }
    }
    let quiet = digesters
        .iter()
        .zip(&sections)
        .all(|(d, section)| section.as_ref().is_none_or(|s| d.is_quiet(&s.body)));
    Ok(Digest {
        period: period.clone(),
        sections: digesters
            .iter()
            .zip(sections)
            .filter_map(|(d, section)| Some((d.module(), section?)))
            .collect(),
        quiet,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    struct Fixed {
        module: &'static str,
        greedy: bool,
        text: &'static str,
    }

    impl Digester for Fixed {
        fn module(&self) -> &'static str {
            self.module
        }
        fn greedy(&self) -> bool {
            self.greedy
        }
        fn section(&self, _: &Connection, cx: &DigestCx<'_>) -> AppResult<Section> {
            Ok(Section {
                body: json!({ "text": self.text, "room": cx.room }),
                items: vec![Item {
                    id: self.module.to_owned(),
                    module: "journal",
                    title: String::new(),
                    date: None,
                }],
                notes: vec![format!("{} cut", self.module)],
            })
        }
    }

    /// Says a day is busy when its date ends in an odd digit, by the default per-day reading.
    struct OddDays;

    impl Digester for OddDays {
        fn module(&self) -> &'static str {
            "todo"
        }
        fn section(&self, _: &Connection, cx: &DigestCx<'_>) -> AppResult<Section> {
            Ok(Section {
                body: json!({ "day": cx.period.from }),
                items: Vec::new(),
                notes: Vec::new(),
            })
        }
        fn is_quiet(&self, body: &Value) -> bool {
            let day = body["day"].as_str().unwrap_or("0");
            day.as_bytes()[day.len() - 1].is_multiple_of(2)
        }
    }

    #[test]
    fn active_days_are_the_days_a_digest_would_not_call_quiet_and_default_to_reading_each_day() {
        let conn = db::open_in_memory().unwrap();
        let digesters: Vec<Box<dyn Digester>> = vec![Box::new(OddDays)];
        assert_eq!(earliest_day(&conn, &digesters, "UTC").unwrap(), None);
        let days = active_days(
            &conn,
            &digesters,
            &Activity::new(Vec::new()),
            "2026-10-29",
            "2026-11-02",
            "UTC",
        )
        .unwrap();
        assert_eq!(
            days.into_iter().collect::<Vec<_>>(),
            ["2026-10-29", "2026-10-31", "2026-11-01"]
        );
    }

    #[test]
    fn a_period_is_local_days_and_a_reversed_or_unreadable_one_is_refused() {
        let p = Period::new("2026-10-27", "2026-10-31", "America/New_York").unwrap();
        assert_eq!(p.next_day, "2026-11-01");
        assert!(p.contains(p.start_ms) && !p.contains(p.end_ms));
        assert!(p.has_day("2026-10-31") && !p.has_day("2026-11-01"));
        assert!(Period::new("2026-10-28", "2026-10-27", "UTC").is_err());
        assert!(Period::new("2026-10-27", "2026-10-27", "Mars/Olympus").is_err());
    }

    #[test]
    fn compact_sections_are_built_first_and_a_greedy_one_gets_the_rest_in_module_order() {
        let conn = db::open_in_memory().unwrap();
        let digesters: Vec<Box<dyn Digester>> = vec![
            Box::new(Fixed {
                module: "journal",
                greedy: true,
                text: "long long long",
            }),
            Box::new(Fixed {
                module: "todo",
                greedy: false,
                text: "short",
            }),
        ];
        let period = Period::new("2026-10-27", "2026-10-27", "UTC").unwrap();
        let digest = build(
            &conn,
            &digesters,
            &Activity::new(Vec::new()),
            &period,
            5_000,
        )
        .unwrap();
        let names: Vec<_> = digest.sections.iter().map(|(m, _)| *m).collect();
        assert_eq!(names, ["journal", "todo"]);
        let todo_room = digest.sections[1].1.body["room"].as_u64().unwrap();
        let journal_room = digest.sections[0].1.body["room"].as_u64().unwrap();
        assert_eq!(todo_room, 5_000 - 1024);
        assert!(journal_room < todo_room, "the greedy section got the rest");
        assert_eq!(digest.items().len(), 2);
        let json = digest.json();
        assert_eq!(json["period"]["from_weekday"], "Tue");
        assert_eq!(json["notes"], json!(["journal cut", "todo cut"]));
    }
}
