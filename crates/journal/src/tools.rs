//! The Journal's read-only Tools for the AI (ADR 0002 amendment, ADR 0018): list Entries by date,
//! read one in full (with its Activity) and search with the app's own Search. They never write, skip deleted Entries and return refusals as data.

use mnemora_core::activity::text::preview;
use mnemora_core::activity::tool::item_block;
use mnemora_core::attach;
use mnemora_core::batch::{self, Batch, READ_BATCH_BYTES};
use mnemora_core::local_time;
use mnemora_core::search::Span;
use mnemora_core::tool::{Args, Item, Kind, Output, Param, Spec, Tool, ToolCx, count, cut, number};
use rusqlite::{Connection, OptionalExtension};
use serde_json::{Value, json};

use crate::MODULE_ID;
use crate::activity::entry_item;

/// Characters of an Entry's text shown in a list row or a title.
const PREVIEW_CHARS: usize = 120;
/// Characters of a search snippet.
const SNIPPET_CHARS: usize = 200;
/// An Entry at most this many characters long comes back whole in a search result.
const WHOLE_ENTRY_CHARS: usize = 1500;
/// Rows a list returns by default, and at most.
const LIST_DEFAULT: usize = 30;
const LIST_MAX: i64 = 100;
/// Rows a search returns by default, and at most.
const SEARCH_DEFAULT: usize = 10;
const SEARCH_MAX: i64 = 25;

const LIST_PARAMS: &[Param] = &[
    Param {
        name: "from",
        kind: Kind::Date,
        required: false,
        about: "First Page date to include, YYYY-MM-DD.",
    },
    Param {
        name: "to",
        kind: Kind::Date,
        required: false,
        about: "Last Page date to include, YYYY-MM-DD.",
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
            max: LIST_MAX,
        },
        required: false,
        about: "Rows in one batch, 30 by default.",
    },
];

const READ_PARAMS: &[Param] = &[
    Param {
        name: "id",
        kind: Kind::Text { max_chars: 64 },
        required: true,
        about: "The Entry's id, as a list or search returned it.",
    },
    Param {
        name: "offset",
        kind: Kind::Integer {
            min: 0,
            max: 10_000_000,
        },
        required: false,
        about: "Bytes of the text to skip: the next_offset of the batch before, 0 for the first.",
    },
    Param {
        name: "activity_offset",
        kind: Kind::Integer {
            min: 0,
            max: 1_000_000,
        },
        required: false,
        about: "Activity rows to skip, newest first: the activity.next_offset of the result before, 0 for the first.",
    },
];

const SEARCH_PARAMS: &[Param] = &[
    Param {
        name: "query",
        kind: Kind::Text { max_chars: 200 },
        required: true,
        about: "Words to find. Every word must match; quotes make a phrase.",
    },
    Param {
        name: "from",
        kind: Kind::Date,
        required: false,
        about: "First Page date to include, YYYY-MM-DD.",
    },
    Param {
        name: "to",
        kind: Kind::Date,
        required: false,
        about: "Last Page date to include, YYYY-MM-DD.",
    },
    Param {
        name: "offset",
        kind: Kind::Integer {
            min: 0,
            max: 1_000_000,
        },
        required: false,
        about: "Results to skip: the next_offset of the batch before, 0 for the first.",
    },
    Param {
        name: "limit",
        kind: Kind::Integer {
            min: 1,
            max: SEARCH_MAX,
        },
        required: false,
        about: "Results in one batch, 10 by default.",
    },
];

/// The Tools the Journal offers.
pub(crate) fn all() -> Vec<Box<dyn Tool>> {
    vec![Box::new(List), Box::new(Read), Box::new(Search)]
}

fn plain(spans: &[Span]) -> String {
    let text: String = spans.iter().map(|span| span.text.as_str()).collect();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The Entry's whole text, whitespace tidied, when it is short enough to carry in a search result.
fn whole_text(conn: &Connection, id: &str) -> Option<String> {
    let body: String = conn
        .query_row(
            "SELECT body FROM journal_entries WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            |r| r.get(0),
        )
        .ok()?;
    let text = body.split_whitespace().collect::<Vec<_>>().join(" ");
    (text.chars().count() <= WHOLE_ENTRY_CHARS).then_some(text)
}

/// A live Entry's row: id, Page date, written instant, word count and body.
struct Row {
    id: String,
    page_date: String,
    written_at: i64,
    word_count: i64,
    body: String,
}

fn row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Row> {
    Ok(Row {
        id: r.get(0)?,
        page_date: r.get(1)?,
        written_at: r.get(2)?,
        word_count: r.get(3)?,
        body: r.get(4)?,
    })
}

fn item(row: &Row) -> Item {
    Item {
        id: row.id.clone(),
        module: MODULE_ID,
        title: preview(&row.body, PREVIEW_CHARS),
        date: Some(row.page_date.clone()),
    }
}

fn list_json(row: &Row, zone: &str) -> Value {
    json!({
        "id": row.id,
        "page_date": row.page_date,
        "written_at": row.written_at,
        "written_at_local": local_time::minute(row.written_at, zone),
        "word_count": row.word_count,
        "preview": preview(&row.body, PREVIEW_CHARS),
    })
}

fn unreadable() -> Output {
    Output::error("The Journal could not be read just now.")
}

struct List;

impl Tool for List {
    fn spec(&self) -> Spec {
        Spec {
            name: "journal_list",
            about: "List Journal Entries by Page date, newest first. Timestamps are epoch milliseconds (UTC); each has a _local twin, YYYY-MM-DD HH:MM in the device's time zone. Each batch has shown (its rows) and total (the rows the query matches). If next_offset is not null the list is incomplete: fetch the next batch with that offset before summarising.",
            params: LIST_PARAMS,
        }
    }

    fn run(&self, conn: &Connection, args: &Args, cx: &ToolCx<'_>) -> Output {
        let from = args.text("from").unwrap_or("0000-01-01");
        let to = args.text("to").unwrap_or("9999-12-31");
        if from > to {
            return Output::error("The start date is after the end date.");
        }
        let offset = count(args.int("offset"), 0);
        let limit = count(args.int("limit"), LIST_DEFAULT);
        // The same range counts every live Entry, so the batch can say how many there are.
        let counted = conn.query_row(
            "SELECT COUNT(*) FROM journal_entries WHERE deleted_at IS NULL AND page_date BETWEEN ?1 AND ?2",
            rusqlite::params![from, to],
            |r| r.get::<_, i64>(0),
        );
        let Ok(total) = counted else {
            return unreadable();
        };
        let total = count(Some(total), 0);
        let fetched = conn
            .prepare(
                "SELECT id, page_date, written_at, word_count, body FROM journal_entries
                 WHERE deleted_at IS NULL AND page_date BETWEEN ?1 AND ?2
                 ORDER BY page_date DESC, written_at DESC LIMIT ?3 OFFSET ?4",
            )
            .and_then(|mut stmt| {
                stmt.query_map(
                    rusqlite::params![from, to, number(limit + 1), number(offset)],
                    row,
                )?
                .collect::<rusqlite::Result<Vec<Row>>>()
            });
        let Ok(mut rows) = fetched else {
            return unreadable();
        };
        rows.truncate(limit);
        let zone = cx.calendar.time_zone.as_str();
        let json_rows: Vec<Value> = rows.iter().map(|row| list_json(row, zone)).collect();
        let Some((body, shown)) =
            batch::page("entries", &json_rows, offset, total, "entries", None)
        else {
            return Output::error(batch::ROW_TOO_LARGE);
        };
        let items = rows.iter().take(shown).map(item).collect();
        Output::ok(
            body,
            match shown {
                0 => "Listed entries, none".to_owned(),
                n => format!("Listed entries, {n} entries"),
            },
            items,
        )
    }
}

struct Read;

impl Tool for Read {
    fn spec(&self) -> Spec {
        Spec {
            name: "journal_read",
            about: "Read one Journal Entry in full, a batch of its text at a time, with its latest Activity (what was done to it: activity has a counts line, days of rows and its own next_offset; pass it as activity_offset for older rows). Each batch has shown and total (bytes). If next_offset is not null the text is incomplete: fetch the next batch with that offset before summarising. Timestamps are epoch milliseconds (UTC); each has a _local twin, YYYY-MM-DD HH:MM in the device's time zone.",
            params: READ_PARAMS,
        }
    }

    fn run(&self, conn: &Connection, args: &Args, cx: &ToolCx<'_>) -> Output {
        let id = args.text("id").unwrap_or_default();
        let offset = count(args.int("offset"), 0);
        let found = conn
            .query_row(
                "SELECT id, page_date, written_at, word_count, body FROM journal_entries
                 WHERE id = ?1 AND deleted_at IS NULL",
                [id],
                row,
            )
            .optional();
        let row = match found {
            Ok(Some(row)) => row,
            Ok(None) => return Output::error("No Entry has that id."),
            Err(_) => return unreadable(),
        };
        if offset > row.body.len() {
            return Output::error("The offset is past the end of the Entry.");
        }
        let mut start = offset;
        while !row.body.is_char_boundary(start) {
            start += 1;
        }
        let rest = &row.body[start..];
        let page = cut(rest, READ_BATCH_BYTES);
        let summary = format!("Read an entry, {}", row.page_date);
        let mut body = json!({
            "id": row.id,
            "page_date": row.page_date,
            "written_at": row.written_at,
            "written_at_local": local_time::minute(row.written_at, &cx.calendar.time_zone),
            "word_count": row.word_count,
            "body": page,
        });
        if let Some(fields) = body.as_object_mut() {
            fields.extend(
                Batch::new(start, page.len(), row.body.len()).byte_fields("bytes of the Entry"),
            );
        }
        // The AI is told a file is attached (its name and type), never its contents.
        if let Ok(Some(line)) = attach::attached_line(conn, attach::ENTRY, &row.id) {
            body["attached"] = json!(line);
        }
        let block = item_block(
            conn,
            cx,
            entry_item(&row.id),
            count(args.int("activity_offset"), 0),
        );
        if let Some(block) = block {
            let (fitted, _) = batch::fit(block.len(), |shown| {
                let mut with = body.clone();
                with["activity"] = block.json(shown);
                with
            });
            body = fitted;
        }
        Output::ok(body, summary, vec![item(&row)])
    }
}

struct Search;

impl Tool for Search {
    fn spec(&self) -> Spec {
        Spec {
            name: "journal_search",
            about: "Find Journal Entries with the app's Search, exact matches first. A short Entry comes back whole as text; a long one has a snippet and text_cut, and journal_read opens it. Each batch has shown (its rows) and total (the rows the query matches). If next_offset is not null the list is incomplete: fetch the next batch with that offset before summarising.",
            params: SEARCH_PARAMS,
        }
    }

    fn run(&self, conn: &Connection, args: &Args, _cx: &ToolCx<'_>) -> Output {
        let query = args.text("query").unwrap_or_default();
        let from = args.text("from");
        let to = args.text("to");
        let offset = count(args.int("offset"), 0);
        let limit = count(args.int("limit"), SEARCH_DEFAULT);
        let Ok(results) = crate::search(conn, query, from, to) else {
            return Output::error("Search could not run. Check the words and dates.");
        };
        let all: Vec<(&str, &crate::Hit)> = results
            .exact
            .iter()
            .map(|hit| ("exact", hit))
            .chain(results.similar.iter().map(|hit| ("similar", hit)))
            .collect();
        let total = all.len();
        let page: Vec<&(&str, &crate::Hit)> = all.iter().skip(offset).take(limit).collect();
        let rows: Vec<Value> = page
            .iter()
            .map(|(kind, hit)| {
                let mut found = json!({
                    "id": hit.id,
                    "page_date": hit.page_date,
                    "match": kind,
                });
                if let Some(text) = whole_text(conn, &hit.id) {
                    found["text"] = Value::String(text);
                } else {
                    found["snippet"] = json!(cut(&plain(&hit.snippet), SNIPPET_CHARS));
                    found["text_cut"] = json!(
                        "Only part of the Entry is shown. Call journal_read with this id for the whole text."
                    );
                }
                found
            })
            .collect();
        let Some((body, shown)) = batch::page("results", &rows, offset, total, "matches", None)
        else {
            return Output::error(batch::ROW_TOO_LARGE);
        };
        let items = page
            .iter()
            .take(shown)
            .map(|(_, hit)| Item {
                id: hit.id.clone(),
                module: MODULE_ID,
                title: cut(&plain(&hit.snippet), SNIPPET_CHARS).to_owned(),
                date: Some(hit.page_date.clone()),
            })
            .collect();
        Output::ok(body, format!("Searched entries, {total} found"), items)
    }
}
