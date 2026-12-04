//! The `activity` Tool (ADR 0021): everything done in a range of days, across every Module, as one
//! timeline. It reads the arguments, asks [`Activity`] for the rows, puts them in reading order
//! (days newest first, a day's rows oldest first), counts them, pages them and keeps the result
//! under the cap. Days and times are local, in the zone the client sends. The read Tools of the
//! Modules carry one item's latest rows through [`item_block`], in the same row shape.

use std::collections::{BTreeMap, HashSet};

use rusqlite::Connection;
use serde_json::{Map, Value, json};

use super::text::PREVIEW_CHARS;
use super::{Activity, ItemRef, Query, Row, Status, text};
use crate::batch::{self, Batch};
use crate::local_time;
use crate::tool::{
    Args, Item, Kind, Output, Param, Spec, Tool, ToolCx, body_room, count, cut, number,
};

/// Rows one result of the Tool holds by default: the app fetches batches itself, following
/// `next_offset`, until it has this many or [`RESULT_BYTES`] is reached, and gives the Model one
/// combined result.
pub const DEFAULT_ROWS: usize = 300;
/// The most rows one result may hold, whatever `limit` asks.
pub const MAX_ROWS: i64 = 300;
/// The most bytes of one result, over [`RESULT_CAP`] (16 KB) because it combines several batches.
/// Three of these would not fit the Run's prompt budget (`MAX_PROMPT_BYTES`, 100,000 bytes, for the
/// prompt, the Tool schemas and every Tool result together), so the AI Module hands the Tool the
/// room that is left in `ToolCx::result_room`, and the cap is the smaller of the two.
pub const RESULT_BYTES: usize = 48 * 1024;
/// The least room the Run's prompt budget must have left for a result. Below it the Tool is refused
/// and the Model answers from what it has read.
const MIN_ROOM: usize = 4 * 1024;
/// What the Model reads when the Run has used the room its prompt budget leaves for results.
const BUDGET_SPENT: &str = "This Run has read as much as it can hold. Answer from what you have already read, and say what is incomplete.";
/// The Module whose rows the Tool leaves out unless they are asked for: the AI Module's own
/// Conversations and Saved questions.
pub const OWN_MODULE: &str = "ai";
/// Rows of an item's own Activity a read Tool carries.
pub const ITEM_ROWS: usize = 30;

/// The Tool's name.
pub const NAME: &str = "activity";

/// The Tool's description, as the Model reads it.
const ABOUT: &str = "Everything done in a date range across every Module, as one timeline: each row has id, module, kind, at (HH:MM local), line, title, date (the Page or Due date it touched), status_now (the item's state today, not at this event: open, done, wont or deleted), device and source. Rows are grouped by day, newest day first, oldest first within a day. Filter with modules, kinds, id (one item's story) and words. Counts cover the whole range by module and kind. Reorders and settings are left out unless named in kinds. Your own Conversations are left out unless modules includes ai. A result holds up to 300 rows; if it starts with NOT COMPLETE, call again with the offset given before summarising. Each day carries its own counts by kind; check your answer covers them.";

const PARAMS: &[Param] = &[
    Param {
        name: "from",
        kind: Kind::Date,
        required: true,
        about: "First day, YYYY-MM-DD, in the device's time zone.",
    },
    Param {
        name: "to",
        kind: Kind::Date,
        required: true,
        about: "Last day, YYYY-MM-DD, in the device's time zone.",
    },
    Param {
        name: "modules",
        kind: Kind::Text { max_chars: 100 },
        required: false,
        about: "Only these Modules, comma-separated, such as journal,todo.",
    },
    Param {
        name: "kinds",
        kind: Kind::Text { max_chars: 300 },
        required: false,
        about: "Only these kinds, comma-separated, such as written,done,commented. Counts still cover the whole range.",
    },
    Param {
        name: "id",
        kind: Kind::Text { max_chars: 64 },
        required: false,
        about: "Only the rows of the Entry, Task, List, Conversation or Saved question with this id.",
    },
    Param {
        name: "words",
        kind: Kind::Text { max_chars: 200 },
        required: false,
        about: "Only rows whose line, excerpt or title holds every one of these words.",
    },
    Param {
        name: "offset",
        kind: Kind::Integer {
            min: 0,
            max: 1_000_000,
        },
        required: false,
        about: "Rows to skip: the next_offset of the batch before, 0 for the first.",
    },
    Param {
        name: "limit",
        kind: Kind::Integer {
            min: 1,
            max: MAX_ROWS,
        },
        required: false,
        about: "Rows in one result, 300 by default, at most 300.",
    },
];

/// The Tool that reads Activity. It is offered always, whatever Modules are on.
pub struct ActivityTool;

impl Tool for ActivityTool {
    fn spec(&self) -> Spec {
        Spec {
            name: NAME,
            about: ABOUT,
            params: PARAMS,
        }
    }

    fn run(&self, conn: &Connection, args: &Args, cx: &ToolCx<'_>) -> Output {
        if cx.result_room < MIN_ROOM {
            return Output::error(BUDGET_SPENT);
        }
        let zone = cx.calendar.time_zone.as_str();
        let (from, to) = match bounds(args, zone) {
            Ok(bounds) => bounds,
            Err(refusal) => return refusal,
        };
        let modules = match words_of(args.text("modules"), &cx.activity.modules(), "Module") {
            Ok(modules) => modules,
            Err(refusal) => return refusal,
        };
        let all_kinds = cx.activity.kinds();
        let kind_names: Vec<&'static str> = all_kinds.iter().map(|k| k.name).collect();
        let chosen = match words_of(args.text("kinds"), &kind_names, "kind") {
            Ok(chosen) => chosen,
            Err(refusal) => return refusal,
        };
        let hidden: HashSet<&str> = all_kinds
            .iter()
            .filter(|k| k.hidden)
            .map(|k| k.name)
            .collect();
        let own = asks_for_own_rows(cx.activity, modules.as_deref(), chosen.as_deref());
        let query = Query {
            from,
            to,
            modules: modules.unwrap_or_default(),
            // Every kind is read, so the counts can cover the hidden ones that were named.
            kinds: Some(kind_names.iter().map(|n| (*n).to_owned()).collect()),
            item_id: args.text("id").map(str::to_owned),
            words: args.text("words").map(str::to_owned),
            ..Query::default()
        };
        let Ok(mut rows) = cx.activity.rows(conn, cx.this_device, &query) else {
            return Output::error("Activity could not be read just now.");
        };
        rows.retain(|r| readable(r, own, cx));
        let counted = |row: &Row| {
            !hidden.contains(row.kind)
                || chosen
                    .as_ref()
                    .is_some_and(|n| n.iter().any(|k| k == row.kind))
        };
        let counts = counts_json(rows.iter().filter(|r| counted(r)));
        let mut placed: Vec<(String, String, &Row)> = rows
            .iter()
            .filter(|r| match &chosen {
                Some(kinds) => kinds.iter().any(|k| k == r.kind),
                None => !hidden.contains(r.kind),
            })
            .filter_map(|r| {
                Some((
                    local_time::day(r.at, zone)?,
                    local_time::clock(r.at, zone)?,
                    r,
                ))
            })
            .collect();
        // Days newest first; the rows of a day keep their log order, oldest first.
        placed.sort_by(|a, b| b.0.cmp(&a.0));
        let total = placed.len();
        let offset = count(args.int("offset"), 0);
        let limit = count(args.int("limit"), DEFAULT_ROWS);
        let page: Vec<&(String, String, &Row)> = placed.iter().skip(offset).take(limit).collect();
        let lines: Vec<(&str, Value)> = page
            .iter()
            .map(|(day, time, row)| (day.as_str(), row_json(row, time, cx)))
            .collect();

        // One combined result: as many leading rows as fit the cap, the next batch's worth too.
        let cap = RESULT_BYTES.min(cx.result_room);
        let upper = rows_within(&lines, cap);
        let (body, shown) = batch::fit_within(cap, upper, |shown| {
            let mut body = json!({ "days": days_of(&lines[..shown]), "counts": counts });
            if let Some(fields) = body.as_object_mut() {
                fields.extend(Batch::new(offset, shown, total).list_fields("changes", None));
            }
            body
        });
        if shown == 0 && !lines.is_empty() {
            return Output::error(batch::ROW_TOO_LARGE);
        }
        let more = total.saturating_sub(offset + shown);
        let items = items_of(page[..shown].iter().map(|p| p.2), cx.activity);
        let output = Output::ok(
            body,
            match shown {
                0 => "Listed activity, none".to_owned(),
                n => format!("Listed activity, {n} rows"),
            },
            items,
        )
        .capped(cap);
        if more > 0 {
            let next = offset + shown;
            output.led_by(format!(
                "NOT COMPLETE: {more} more, call activity again with offset={next}"
            ))
        } else {
            output
        }
    }
}

/// Whether a row may be returned: AI rows only when asked for, and never the Run's own question.
fn readable(row: &Row, own: bool, cx: &ToolCx<'_>) -> bool {
    (own || row.item.module != OWN_MODULE) && cx.running != Some(&row.record)
}

/// Whether the call names the AI Module (`modules`) or one of its kinds (`kinds`), so that its rows
/// are read.
fn asks_for_own_rows(
    activity: &Activity,
    modules: Option<&[String]>,
    kinds: Option<&[String]>,
) -> bool {
    let named_module = modules.is_some_and(|m| m.iter().any(|x| x == OWN_MODULE));
    let named_kind = kinds.is_some_and(|chosen| {
        activity
            .kinds_by_module()
            .iter()
            .filter(|(module, _)| *module == OWN_MODULE)
            .any(|(_, kind)| chosen.iter().any(|k| k == kind.name))
    });
    named_module || named_kind
}

/// How many leading rows of `lines` their own JSON takes under `cap`, an upper bound for the
/// batch that also holds the counts and the day groups.
fn rows_within(lines: &[(&str, Value)], cap: usize) -> usize {
    let mut room = body_room(cap);
    let mut kept = 0;
    for (_, row) in lines {
        let size = row.to_string().len() + 1;
        if size > room {
            break;
        }
        room -= size;
        kept += 1;
    }
    kept
}

/// The instants a `from` and `to` argument cover in `zone`, in UTC milliseconds (end excluded). A
/// reversed range, or a day the zone cannot read, is a refusal.
fn bounds(args: &Args, zone: &str) -> Result<(i64, i64), Output> {
    let from = args.text("from").unwrap_or_default();
    let to = args.text("to").unwrap_or_default();
    if from > to {
        return Err(Output::error("The start date is after the end date."));
    }
    let refused = || Output::error("The days could not be read in the device's time zone.");
    let start = local_time::day_start(from, zone).ok_or_else(refused)?;
    let end = local_time::day_end(to, zone).ok_or_else(refused)?;
    Ok((start, end))
}

/// The words of a comma list, each one of `known` (case ignored), as the known spelling. `None`
/// when none was named. An unknown word is a refusal that lists the known ones.
fn words_of(
    text: Option<&str>,
    known: &[&'static str],
    what: &str,
) -> Result<Option<Vec<String>>, Output> {
    let Some(text) = text else {
        return Ok(None);
    };
    let mut found: Vec<String> = Vec::new();
    for word in text.split(',').map(str::trim).filter(|w| !w.is_empty()) {
        let Some(known) = known.iter().find(|k| k.eq_ignore_ascii_case(word)) else {
            let mut unique: Vec<&str> = Vec::new();
            for k in known {
                if !unique.contains(k) {
                    unique.push(k);
                }
            }
            return Err(Output::error(&format!(
                "Unknown {what}: {word}. Use: {}.",
                unique.join(", ")
            )));
        };
        if !found.iter().any(|f| f == known) {
            found.push((*known).to_owned());
        }
    }
    Ok((!found.is_empty()).then_some(found))
}

/// How many rows each Module and kind has: `{"todo": {"done": 3}}`. Kinds with no rows are left
/// out.
fn counts_json<'a>(rows: impl Iterator<Item = &'a Row>) -> Value {
    let mut modules: BTreeMap<&str, BTreeMap<&str, i64>> = BTreeMap::new();
    for row in rows {
        *modules
            .entry(row.item.module.as_str())
            .or_default()
            .entry(row.kind)
            .or_insert(0) += 1;
    }
    let mut out = Map::new();
    for (module, kinds) in modules {
        let kinds: Map<String, Value> = kinds
            .into_iter()
            .map(|(kind, n)| (kind.to_owned(), Value::from(n)))
            .collect();
        out.insert(module.to_owned(), Value::Object(kinds));
    }
    Value::Object(out)
}

/// One row as the Model reads it. `time` is its local `HH:MM`.
fn row_json(row: &Row, time: &str, cx: &ToolCx<'_>) -> Value {
    let mut out = Map::new();
    out.insert("id".into(), json!(row.item.id));
    out.insert("module".into(), json!(row.item.module));
    out.insert("kind".into(), json!(row.kind));
    out.insert("at".into(), json!(time));
    out.insert(
        "line".into(),
        json!(super::fill_devices(&row.line, cx.device_names)),
    );
    if let Some(excerpt) = &row.excerpt {
        out.insert("excerpt".into(), json!(excerpt));
    }
    out.insert(
        "title".into(),
        json!(cut(&row.title, PREVIEW_CHARS * 4).to_owned()),
    );
    if let Some(date) = &row.date {
        out.insert("date".into(), json!(date));
    }
    if let Some(status) = status_word(row.status) {
        out.insert("status_now".into(), json!(status));
    }
    out.insert("device".into(), json!((cx.device_names)(&row.device)));
    if let Some(source) = source_word(row, cx.this_device) {
        out.insert("source".into(), json!(source));
    }
    Value::Object(out)
}

fn status_word(status: Status) -> Option<&'static str> {
    match status {
        Status::Open => Some("open"),
        Status::Done => Some("done"),
        Status::Wont => Some("wont"),
        Status::Deleted => Some("deleted"),
        Status::None => None,
    }
}

/// Where a row came from: the mark it carries, or `sync` when another device made it.
fn source_word(row: &Row, this_device: &str) -> Option<&'static str> {
    match row.source {
        Some(source) => Some(source.as_str()),
        None if row.device != this_device => Some("sync"),
        None => None,
    }
}

/// Rows grouped by day, each `(day, row)` in the order given.
fn days_of(lines: &[(&str, Value)]) -> Vec<Value> {
    let mut days: Vec<(&str, Vec<Value>)> = Vec::new();
    for (day, line) in lines {
        match days.last_mut() {
            Some((last, rows)) if last == day => rows.push(line.clone()),
            _ => days.push((day, vec![line.clone()])),
        }
    }
    days.into_iter()
        .map(|(day, rows)| {
            let mut counts = Map::new();
            for kind in rows.iter().filter_map(|r| r["kind"].as_str()) {
                let n = counts.get(kind).and_then(Value::as_i64).unwrap_or(0);
                counts.insert(kind.to_owned(), Value::from(n + 1));
            }
            json!({ "date": day, "weekday": weekday_of(day), "counts": counts, "rows": rows })
        })
        .collect()
}

/// `Wed` for `2026-12-02`: the Model is given the weekday, never left to work it out.
pub fn weekday_of(day: &str) -> String {
    text::day_text(day)
        .split_once(' ')
        .map_or_else(String::new, |(weekday, _)| weekday.to_owned())
}

/// The items the rows are about, each once, so the Sources check can see them.
fn items_of<'a>(rows: impl Iterator<Item = &'a Row>, activity: &Activity) -> Vec<Item> {
    let mut seen = HashSet::new();
    rows.filter(|r| seen.insert(r.item.id.as_str()))
        .filter_map(|r| {
            Some(Item {
                id: r.item.id.clone(),
                module: activity.module_id(&r.item.module)?,
                title: cut(&r.title, PREVIEW_CHARS).to_owned(),
                date: r.date.clone(),
            })
        })
        .collect()
}

/// One item's latest Activity, for a read Tool: the newest rows first by window, a counts line and
/// the offset of the older rows.
pub struct ItemBlock {
    lines: Vec<(String, Value)>,
    counts: String,
    offset: usize,
    total: usize,
}

impl ItemBlock {
    /// How many rows the block holds.
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Whether the block holds no rows.
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// The block's JSON with its `shown` newest rows: `counts`, `days`, `shown`, `total`, and
    /// `next_offset` (the `activity_offset` that reads the older rows) when there are more.
    pub fn json(&self, shown: usize) -> Value {
        // The rows are newest first; the days read newest first and a day's rows oldest first.
        let window = &self.lines[..shown];
        let mut ordered: Vec<(&str, Value)> = window
            .iter()
            .map(|(day, row)| (day.as_str(), row.clone()))
            .collect();
        ordered.reverse();
        ordered.sort_by(|a, b| b.0.cmp(a.0));
        let batch = Batch::new(self.offset, shown, self.total);
        json!({
            "counts": self.counts,
            "days": days_of(&ordered),
            "shown": number(shown),
            "total": number(self.total),
            "next_offset": batch.next_offset,
        })
    }
}

/// The latest [`ITEM_ROWS`] Activity rows of `item` older than the newest `offset` of them. Hidden
/// kinds are left out. `None` when Activity could not be read.
pub fn item_block(
    conn: &Connection,
    cx: &ToolCx<'_>,
    item: ItemRef,
    offset: usize,
) -> Option<ItemBlock> {
    let zone = cx.calendar.time_zone.as_str();
    let query = Query {
        from: 0,
        to: i64::MAX,
        item: Some(item),
        ..Query::default()
    };
    let rows = cx.activity.rows(conn, cx.this_device, &query).ok()?;
    let total = rows.len();
    let counts = counts_line(&rows, cx.activity, zone);
    let lines = rows
        .iter()
        .rev()
        .skip(offset)
        .take(ITEM_ROWS)
        .filter_map(|r| {
            let time = local_time::clock(r.at, zone)?;
            Some((local_time::day(r.at, zone)?, row_json(r, &time, cx)))
        })
        .collect();
    Some(ItemBlock {
        lines,
        counts,
        offset,
        total,
    })
}

/// "Done 312 times, Commented 5 times since 4 Jan": each kind the rows hold, most often first,
/// and the day of the first row. Empty when there are no rows.
fn counts_line(rows: &[Row], activity: &Activity, zone: &str) -> String {
    let Some(first) = rows.first() else {
        return String::new();
    };
    let labels = activity.kinds();
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for row in rows {
        match counts.iter_mut().find(|(kind, _)| *kind == row.kind) {
            Some((_, n)) => *n += 1,
            None => counts.push((row.kind, 1)),
        }
    }
    counts.sort_by_key(|entry| std::cmp::Reverse(entry.1));
    let parts: Vec<String> = counts
        .iter()
        .map(|(kind, n)| {
            let label = labels
                .iter()
                .find(|k| k.name == *kind)
                .map_or(*kind, |k| k.label);
            format!("{label} {n} {}", if *n == 1 { "time" } else { "times" })
        })
        .collect();
    let since = local_time::day(first.at, zone)
        .map(|day| format!(" since {}", short_day(&day)))
        .unwrap_or_default();
    format!("{}{since}", parts.join(", "))
}

/// `4 Jan` for `2026-01-04`.
fn short_day(day: &str) -> String {
    let long = text::day_text(day);
    long.split_once(' ')
        .map_or(long.clone(), |(_, rest)| rest.to_owned())
}
