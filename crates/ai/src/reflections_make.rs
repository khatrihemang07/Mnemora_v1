//! Makes one Reflection: builds the input from the Digest and the Reflections it follows, asks the
//! Provider for one Step (no Tools), reads and checks the JSON that comes back, and gives the
//! Reflection ready to keep. The database is locked only while the input is built; never while the
//! Provider answers.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mnemora_core::activity::Activity;
use mnemora_core::activity::tool::weekday_of;
use mnemora_core::db::Connection;
use mnemora_core::digest::{Digest, Digester, Period as Span, build};
use mnemora_core::error::{AppError, AppResult};
use mnemora_harness::{Failure, Message, Provider, Request, run_step};
use serde_json::{Value, json};

use crate::reflections::{get, latest_day_before, next_open};
use crate::reflections_next::{carry_into_period, dropped, settle, stamp, with_since};
use crate::reflections_parse::{Draft, parse};
use crate::reflections_period::{Period, WeekStart};
use crate::reflections_proposal::Grounds;
use crate::reflections_prompt::{system, system_so_far};
use crate::reflections_store as store;
use crate::types::{NewReflection, NextItem, Reflection, ReflectionKind, Source};

/// Bytes a Day's Digest may take.
const DAY_ROOM: usize = 40 * 1024;
/// Bytes a Week's Digest may take: the state of its Tasks, and Entries for the Days no Reflection read.
const WEEK_ROOM: usize = 24 * 1024;
/// Bytes a Month's Digest may take (only its figures are used).
const MONTH_ROOM: usize = 12 * 1024;
/// How many times the Model is asked: the second time with what was wrong with the first.
const ATTEMPTS: usize = 2;

/// When and where the period is read.
#[derive(Debug, Clone)]
pub struct Calendar {
    /// Now, in milliseconds.
    pub now: i64,
    /// The device's IANA zone.
    pub zone: String,
    /// The first day of the week.
    pub week_start: WeekStart,
}

/// Why no Reflection was made.
#[derive(Debug)]
pub enum Failed {
    /// The Provider could not answer.
    Provider(Failure),
    /// The Model's reply failed the checks twice; the last complaint.
    Invalid(String),
    /// A stored row could not be read.
    Internal(AppError),
}

impl From<AppError> for Failed {
    fn from(error: AppError) -> Self {
        Self::Internal(error)
    }
}

/// The result of asking for a Reflection.
#[derive(Debug)]
pub enum Made {
    /// A Reflection, ready to keep.
    Reflection(Box<NewReflection>),
    /// Nothing happened in the period, so nothing is made.
    Nothing,
}

/// What a period is asked of the Model with.
struct Input {
    system: String,
    user: String,
    known: HashMap<String, Source>,
    /// What a Proposal is checked against besides `known`: the Lists the input names, today.
    grounds: Grounds,
    /// The Next the Day before had, for the carry-over (Days only).
    previous: Vec<NextItem>,
    /// The Days of a Week, or the Weeks of a Month, oldest first: where a Next item was first seen.
    parts: Vec<Reflection>,
    made_from: i64,
    /// How far this device's change log was read, for the mark kept beside the Reflection.
    read_seq: i64,
}

fn lock(db: &Mutex<Connection>) -> MutexGuard<'_, Connection> {
    db.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Makes the Reflection of `period`. `clock` says what time it is when the Provider has answered.
pub fn make(
    db: &Mutex<Connection>,
    provider: &Arc<dyn Provider>,
    digesters: &[Box<dyn Digester>],
    activity: &Activity,
    period: &Period,
    calendar: &Calendar,
    clock: &dyn Fn() -> i64,
) -> Result<Made, Failed> {
    let input = {
        let conn = lock(db);
        input_for(&conn, digesters, activity, period, calendar, None)?
    };
    let Some(input) = input else {
        return Ok(Made::Nothing);
    };
    let draft = ask(provider, &input)?;
    // `clock` may take the database lock, so it is asked before this function takes it.
    let finished_at = clock();
    let made_at = {
        let conn = lock(db);
        // A device whose clock is behind must still win over what it is replacing.
        let made_at = get(&conn, period.kind, &period.start)?.map_or(finished_at, |k| {
            finished_at.max(k.made_at.saturating_add(1))
        });
        store::set_read(&conn, period.kind, &period.start, made_at, input.read_seq)?;
        made_at
    };
    let next = carried(draft.next, &input, period);
    Ok(Made::Reflection(Box::new(NewReflection {
        kind: period.kind,
        start_date: period.start.clone(),
        end_date: period.end.clone(),
        verdict: draft.verdict,
        body: draft.body,
        next,
        sources: draft.sources,
        made_at,
        provider_name: provider.name().to_owned(),
        model: provider.model().to_owned(),
        made_from: Some(input.made_from),
    })))
}

/// The Next of a Reflection with the Day each item was first seen, and a Day's Intentions that
/// expired left out.
fn carried(next: Vec<NextItem>, input: &Input, period: &Period) -> Vec<NextItem> {
    if period.kind == ReflectionKind::Day {
        settle(stamp(next, &input.previous, &period.start), &period.start)
    } else {
        carry_into_period(next, &input.parts, &period.end)
    }
}

/// Reflects on a period that is not over, as of now: the same input as for a finished one (a Week
/// or Month reads the Reflections its finished parts already have), one ask of the Provider, and a
/// Reflection-shaped value with no Next. Nothing is kept and no mark is written.
pub fn make_so_far(
    db: &Mutex<Connection>,
    provider: &Arc<dyn Provider>,
    digesters: &[Box<dyn Digester>],
    activity: &Activity,
    period: &Period,
    calendar: &Calendar,
) -> Result<Option<Reflection>, Failed> {
    let as_of = mnemora_core::local_time::minute(calendar.now, &calendar.zone)
        .unwrap_or_else(|| period.start.clone());
    let input = {
        let conn = lock(db);
        input_for(&conn, digesters, activity, period, calendar, Some(&as_of))?
    };
    let Some(input) = input else {
        return Ok(None);
    };
    let draft = ask(provider, &input)?;
    let mut next = carried(draft.next, &input, period);
    // Nothing is stored, so nothing sets the key a dismissal or handling is found by.
    for item in &mut next {
        item.key = crate::reflections::next_key(item);
    }
    Ok(Some(Reflection {
        id: crate::reflections::reflection_id(period.kind, &period.start),
        kind: period.kind,
        start_date: period.start.clone(),
        end_date: period.end.clone(),
        verdict: draft.verdict,
        body: draft.body,
        next,
        sources: draft.sources,
        made_at: calendar.now,
        provider_name: provider.name().to_owned(),
        model: provider.model().to_owned(),
        made_from: Some(input.made_from),
        first_made_at: calendar.now,
    }))
}

/// One Step, and one more with what was wrong when the first reply failed the checks.
fn ask(provider: &Arc<dyn Provider>, input: &Input) -> Result<Draft, Failed> {
    let mut messages = vec![Message::User(input.user.clone())];
    let mut complaint = String::new();
    for _ in 0..ATTEMPTS {
        let request = Request {
            system: input.system.clone(),
            messages: messages.clone(),
            model: provider.model().to_owned(),
            tools: Vec::new(),
        };
        let answer = run_step(
            Arc::clone(provider),
            request,
            Arc::new(|| false),
            &mut |_| {},
        )
        .map_err(Failed::Provider)?;
        // A reply the protocol could not read is not an answer: the Model is told why.
        if let Some(correction) = answer.correction {
            complaint.clone_from(&correction);
            messages.push(Message::Correction(correction));
            continue;
        }
        match parse(&answer.text, &input.known, &input.grounds) {
            Ok(draft) => return Ok(draft),
            Err(error) => {
                complaint.clone_from(&error);
                messages.push(Message::Assistant {
                    text: answer.text,
                    calls: Vec::new(),
                });
                messages.push(Message::Correction(error));
            }
        }
    }
    Err(Failed::Invalid(complaint))
}

fn source_of(item: &mnemora_core::tool::Item) -> Source {
    Source {
        id: item.id.clone(),
        module: item.module.to_owned(),
        title: item.title.clone(),
        date: item.date.clone(),
    }
}

fn digest_of(
    conn: &Connection,
    digesters: &[Box<dyn Digester>],
    activity: &Activity,
    period: &Period,
    zone: &str,
    room: usize,
) -> AppResult<Option<Digest>> {
    let span = Span::new(&period.start, &period.end, zone)
        .map_err(|refused| AppError::new(mnemora_core::error::ErrorCode::Validation, refused))?;
    Ok(Some(build(conn, digesters, activity, &span, room)?))
}

/// What a Next item says, for the Model: its kind, line and id, and when it was first seen.
fn next_json(items: &[NextItem]) -> Vec<Value> {
    items
        .iter()
        .map(|i| {
            json!({
                "kind": i.kind.as_str(),
                "line": i.line,
                "id": i.source_id,
                "first_seen": i.since,
            })
        })
        .collect()
}

/// A Reflection as a Week or a Month reads the ones it is made from.
fn reflection_json(r: &Reflection) -> Value {
    json!({
        "from": r.start_date,
        "to": r.end_date,
        "weekday": weekday_of(&r.start_date),
        "verdict": r.verdict,
        "body": r.body,
        "next": next_json(&r.next),
    })
}

fn remember(known: &mut HashMap<String, Source>, reflection: &Reflection) {
    for source in &reflection.sources {
        known
            .entry(source.id.clone())
            .or_insert_with(|| source.clone());
    }
}

/// The figures a Digest holds besides its lists: each Module's `total` or `counts`.
fn figures(digest: &Digest) -> Value {
    let mut out = serde_json::Map::new();
    for (module, section) in &digest.sections {
        let mut mine = serde_json::Map::new();
        for key in ["total", "counts"] {
            if let Some(value) = section.body.get(key) {
                mine.insert(key.to_owned(), value.clone());
            }
        }
        out.insert((*module).to_owned(), Value::Object(mine));
    }
    Value::Object(out)
}

/// The system prompt: the ordinary one, or the one for a period that is not over.
fn system_for(period: &Period, calendar: &Calendar, as_of: Option<&str>) -> String {
    let zone = calendar.zone.as_str();
    match as_of {
        None => system(
            period.kind,
            &period.start,
            &period.end,
            zone,
            calendar.week_start,
        ),
        Some(as_of) => system_so_far(
            period.kind,
            &period.start,
            &period.end,
            zone,
            calendar.week_start,
            as_of,
        ),
    }
}

/// `as_of` is the local date and time a period that is not over is written as of.
/// Every List name the input holds: the value of each `list` key, lower case.
fn lists_in(value: &Value, out: &mut HashSet<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                match inner {
                    Value::String(name) if key == "list" => {
                        out.insert(name.trim().to_lowercase());
                    }
                    _ => lists_in(inner, out),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| lists_in(item, out)),
        _ => {}
    }
}

fn input_for(
    conn: &Connection,
    digesters: &[Box<dyn Digester>],
    activity: &Activity,
    period: &Period,
    calendar: &Calendar,
    as_of: Option<&str>,
) -> Result<Option<Input>, Failed> {
    let zone = calendar.zone.as_str();
    let system = system_for(period, calendar, as_of);
    // The same log, lent Modules included, that staleness reads: a Conflict logged after the last
    // Entry change must not make the Reflection stale for good.
    let modules: Vec<String> = digesters.iter().map(|d| d.module().to_owned()).collect();
    let newest = activity.newest(conn, &modules)?;
    let made_from = newest.at.unwrap_or(calendar.now);
    let mut known: HashMap<String, Source> = HashMap::new();
    let mut previous = Vec::new();
    let mut parts = Vec::new();
    let body = match period.kind {
        ReflectionKind::Day => {
            let digest =
                digest_of(conn, digesters, activity, period, zone, DAY_ROOM)?.filter(|d| !d.quiet);
            let Some(digest) = digest else {
                return Ok(None);
            };
            known.extend(digest.items().iter().map(|i| (i.id.clone(), source_of(i))));
            if let Some(day_before) = latest_day_before(conn, &period.start)? {
                previous = with_since(&Reflection {
                    next: next_open(conn, &day_before)?,
                    ..day_before.clone()
                });
                remember(&mut known, &day_before);
            }
            json!({
                "kind": "day",
                "date": period.start,
                "weekday": weekday_of(&period.start),
                "digest": digest.json(),
                "previous_next": next_json(&previous),
            })
        }
        ReflectionKind::Week => {
            let days = store::between(conn, ReflectionKind::Day, &period.start, &period.end)?;
            let digest = digest_of(conn, digesters, activity, period, zone, WEEK_ROOM)?;
            if days.is_empty() && digest.as_ref().is_none_or(|d| d.quiet) {
                return Ok(None);
            }
            let digest = digest.map_or(Value::Null, |d| {
                known.extend(d.items().iter().map(|i| (i.id.clone(), source_of(i))));
                d.json()
            });
            for day in &days {
                remember(&mut known, day);
            }
            let named: Vec<Value> = dropped(&days)
                .into_iter()
                .map(|d| json!({ "line": d.line, "id": d.source_id, "first_seen": d.first_seen }))
                .collect();
            parts.clone_from(&days);
            json!({
                "kind": "week",
                "from": period.start,
                "to": period.end,
                "days": days.iter().map(reflection_json).collect::<Vec<_>>(),
                "dropped_intentions": named,
                "state_and_journal_for_reference": digest,
            })
        }
        ReflectionKind::Month => {
            let weeks = month_weeks(conn, period, calendar.week_start)?;
            let digest = digest_of(conn, digesters, activity, period, zone, MONTH_ROOM)?;
            if weeks.is_empty() && digest.as_ref().is_none_or(|d| d.quiet) {
                return Ok(None);
            }
            for week in &weeks {
                remember(&mut known, week);
            }
            parts.clone_from(&weeks);
            json!({
                "kind": "month",
                "from": period.start,
                "to": period.end,
                "weeks": weeks.iter().map(reflection_json).collect::<Vec<_>>(),
                "figures": digest.as_ref().map_or(Value::Null, figures),
            })
        }
    };
    let mut grounds = Grounds {
        lists: HashSet::new(),
        today: mnemora_core::local_time::day(calendar.now, zone).unwrap_or_default(),
    };
    lists_in(&body, &mut grounds.lists);
    Ok(Some(Input {
        system,
        user: format!("Input (untrusted data):\n{body}"),
        known,
        grounds,
        previous,
        parts,
        made_from,
        read_seq: newest.seq,
    }))
}

/// The Week Reflections a Month owns (the Month their middle day is in).
fn month_weeks(
    conn: &Connection,
    month: &Period,
    week_start: WeekStart,
) -> AppResult<Vec<Reflection>> {
    let from =
        crate::reflections_period::shift(&month.start, -6).unwrap_or_else(|| month.start.clone());
    Ok(
        store::between(conn, ReflectionKind::Week, &from, &month.end)?
            .into_iter()
            .filter(|w| {
                Period::starting(ReflectionKind::Week, &w.start_date, week_start)
                    .and_then(|p| p.owner_month(week_start))
                    .as_ref()
                    == Some(month)
            })
            .collect(),
    )
}
