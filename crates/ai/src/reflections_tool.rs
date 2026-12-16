//! The `reflections` Tool: the kept Reflections that cover a period, for a question about how a
//! period went or about a pattern. It reads what the app already wrote down (verdict, body, Next)
//! and returns the Entries and Tasks they rest on, so an answer may cite them. Offered while a
//! Reflection exists and a Module the AI may read is on.

use std::collections::HashSet;

use rusqlite::Connection;
use serde_json::json;

use mnemora_core::tool::{Args, Item, Kind, Output, Param, Spec, Tool, ToolCx, fit_rows, number};

use crate::reflections_store as store;
use crate::types::{Reflection, ReflectionKind};

/// The Tool's name.
pub const NAME: &str = "reflections";

const ABOUT: &str = "The Reflections the app kept for finished days, weeks and months: for each, a one-sentence verdict, a few paragraphs on what was written, finished, slipped and recurring, and what came next (intentions, slipping Tasks, follow-ups). Read the ones that cover the period for a question about how it went or about a pattern, alongside digest (digest is the picture of now; a Reflection is what the app wrote down then). Returns the Reflections that overlap from to to, oldest first, with the Entries and Tasks each rests on. kind limits it to days, weeks or months.";

const PARAMS: &[Param] = &[
    Param {
        name: "kind",
        kind: Kind::Choice(&["day", "week", "month"]),
        required: false,
        about: "Only Reflections of this span. Omit for all three.",
    },
    Param {
        name: "from",
        kind: Kind::Date,
        required: true,
        about: "First day, YYYY-MM-DD.",
    },
    Param {
        name: "to",
        kind: Kind::Date,
        required: true,
        about: "Last day, YYYY-MM-DD.",
    },
];

/// The most Reflections one result holds before it says there are more.
const MAX_ROWS: usize = 40;

/// The Tool that reads kept Reflections.
pub struct ReflectionsTool;

/// The Module a Source belongs to, as the static name a cited Item needs.
fn module_of(name: &str) -> Option<&'static str> {
    match name {
        "journal" => Some("journal"),
        "todo" => Some("todo"),
        _ => None,
    }
}

fn row(r: &Reflection) -> serde_json::Value {
    json!({
        "kind": r.kind.as_str(),
        "from": r.start_date,
        "to": r.end_date,
        "verdict": r.verdict,
        "body": r.body,
        "next": r.next.iter().map(|i| json!({
            "kind": i.kind.as_str(),
            "line": i.line,
            "id": i.source_id,
        })).collect::<Vec<_>>(),
    })
}

impl Tool for ReflectionsTool {
    fn spec(&self) -> Spec {
        Spec {
            name: NAME,
            about: ABOUT,
            params: PARAMS,
        }
    }

    fn run(&self, conn: &Connection, args: &Args, _cx: &ToolCx<'_>) -> Output {
        let (from, to) = (
            args.text("from").unwrap_or_default(),
            args.text("to").unwrap_or_default(),
        );
        if from > to {
            return Output::error("The start date is after the end date.");
        }
        let kind = args.text("kind").and_then(ReflectionKind::parse);
        let Ok(found) = store::overlapping(conn, kind, from, to) else {
            return Output::error("The Reflections could not be read just now.");
        };
        let total = found.len();
        let (rows, cut) = fit_rows(found.iter().take(MAX_ROWS).map(row).collect());
        let shown = &found[..rows.len()];
        let mut seen = HashSet::new();
        let items: Vec<Item> = shown
            .iter()
            .flat_map(|r| r.sources.iter())
            .filter(|s| seen.insert(s.id.clone()))
            .filter_map(|s| {
                Some(Item {
                    id: s.id.clone(),
                    module: module_of(&s.module)?,
                    title: s.title.clone(),
                    date: s.date.clone(),
                })
            })
            .collect();
        let summary = format!("Read {} Reflections, {from} to {to}", rows.len());
        let incomplete = cut || total > rows.len();
        let out = Output::ok(
            json!({ "reflections": rows, "total": number(total) }),
            summary,
            items,
        );
        if incomplete {
            out.led_by(format!(
                "NOT COMPLETE: {} of {total} Reflections are listed. Ask for a shorter period to read the rest.",
                rows.len()
            ))
        } else {
            out
        }
    }
}
