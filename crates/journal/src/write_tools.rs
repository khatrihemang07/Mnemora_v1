//! The Journal's write Tools for the AI (ADR 0028): create an Entry, change one's text or Page,
//! delete one. Each calls the same service function the app does, so the change is logged,
//! synced and can be undone like any other. The caller marks the log as made by the AI and counts
//! the change against the Run's cap. Entry text is untrusted: it is data the Model reads, and
//! these Tools only act on what the person's question asked for (the system prompt says so).

use mnemora_core::activity::text::preview;
use mnemora_core::error::AppError;
use mnemora_core::local_time;
use mnemora_core::tool::{Args, Item, Kind, Made, Output, Param, Spec, Tool, ToolCx, cut};
use mnemora_core::util::{new_id, now_ms};
use rusqlite::Connection;
use serde_json::json;

use crate::entry::{Entry, NewEntry};
use crate::{MODULE_ID, repo, service};

/// Longest Entry text a Tool may write, in characters.
const TEXT_MAX: usize = 20_000;
/// Characters of an Entry's text returned after a change.
const SHOWN_CHARS: usize = 1500;
/// Characters of an Entry's preview in a title.
const PREVIEW_CHARS: usize = 120;
/// The change log's entity kind of an Entry.
const ENTITY: &str = "journal_entry";

const CREATE_PARAMS: &[Param] = &[
    Param {
        name: "text",
        kind: Kind::Text {
            max_chars: TEXT_MAX,
        },
        required: true,
        about: "The Entry's text, Markdown.",
    },
    Param {
        name: "date",
        kind: Kind::Date,
        required: false,
        about: "The Page to write it on, YYYY-MM-DD. Today's Page when not sent.",
    },
];

const UPDATE_PARAMS: &[Param] = &[
    Param {
        name: "id",
        kind: Kind::Text { max_chars: 64 },
        required: true,
        about: "The Entry's id, as a Tool returned it.",
    },
    Param {
        name: "append",
        kind: Kind::Text {
            max_chars: TEXT_MAX,
        },
        required: false,
        about: "Text to add at the end of the Entry, after a blank line. The rest stays.",
    },
    Param {
        name: "text",
        kind: Kind::Text {
            max_chars: TEXT_MAX,
        },
        required: false,
        about: "New text that replaces the whole Entry. Use append to add to it.",
    },
    Param {
        name: "page_date",
        kind: Kind::Date,
        required: false,
        about: "Move the Entry to this Page, YYYY-MM-DD.",
    },
];

const DELETE_PARAMS: &[Param] = &[Param {
    name: "id",
    kind: Kind::Text { max_chars: 64 },
    required: true,
    about: "The Entry's id, as a Tool returned it.",
}];

/// The write Tools the Journal offers.
pub(crate) fn all() -> Vec<Box<dyn Tool>> {
    vec![Box::new(Create), Box::new(Update), Box::new(Delete)]
}

fn refused(error: &AppError) -> Output {
    Output::error(&error.message)
}

fn item(entry: &Entry) -> Item {
    Item {
        id: entry.id.clone(),
        module: MODULE_ID,
        title: preview(&entry.body, PREVIEW_CHARS),
        date: Some(entry.page_date.clone()),
    }
}

fn made(entry: &Entry, verb: &'static str, detail: Option<String>) -> Made {
    Made {
        module: MODULE_ID,
        entity: ENTITY,
        id: entry.id.clone(),
        verb,
        title: preview(&entry.body, PREVIEW_CHARS),
        detail,
        date: Some(entry.page_date.clone()),
    }
}

/// The Entry as the Model reads it back after a change.
fn state(entry: &Entry) -> serde_json::Value {
    let text = cut(&entry.body, SHOWN_CHARS);
    json!({
        "id": entry.id,
        "page_date": entry.page_date,
        "text": text,
        "text_cut": text.len() < entry.body.len(),
        "words": entry.word_count,
    })
}

fn outcome(entry: &Entry, summary: String, changes: Vec<Made>) -> Output {
    Output::ok(state(entry), summary, vec![item(entry)]).made(changes)
}

/// Whether `text` is blank, as an Entry may not be.
fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

struct Create;

impl Tool for Create {
    fn spec(&self) -> Spec {
        Spec {
            name: "journal_create",
            about: "Write a new Journal Entry, on today's Page unless a date is given. Only when the person asked for it. Returns the Entry and its id.",
            params: CREATE_PARAMS,
        }
    }

    fn writes(&self) -> bool {
        true
    }

    fn run(&self, _conn: &Connection, _args: &Args, _cx: &ToolCx<'_>) -> Output {
        Output::error("This Tool changes things and is not run as a read.")
    }

    fn write(&self, conn: &mut Connection, args: &Args, cx: &ToolCx<'_>) -> Output {
        let Some(text) = args.text("text") else {
            return Output::error("Missing parameter: text.");
        };
        let zone = &cx.calendar.time_zone;
        let offset = local_time::offset_minutes(now_ms(), zone).unwrap_or(0);
        let new = NewEntry {
            page_date: args.text("date").unwrap_or(&cx.calendar.today).to_owned(),
            text: text.to_owned(),
            written_tz: zone.clone(),
            written_offset_min: offset,
            session_id: new_id(),
        };
        match service::create_entry(conn, new) {
            Ok(entry) => {
                let summary = format!("Wrote an Entry on {}", entry.page_date);
                let change = made(&entry, "created", Some(entry.page_date.clone()));
                outcome(&entry, summary, vec![change])
            }
            Err(error) => refused(&error),
        }
    }
}

struct Update;

impl Tool for Update {
    fn spec(&self) -> Spec {
        Spec {
            name: "journal_update",
            about: "Change a Journal Entry: add text to its end (append), replace its whole text (text) or move it to another Page (page_date). Only when the person asked for it. Returns the Entry as it is now.",
            params: UPDATE_PARAMS,
        }
    }

    fn writes(&self) -> bool {
        true
    }

    fn run(&self, _conn: &Connection, _args: &Args, _cx: &ToolCx<'_>) -> Output {
        Output::error("This Tool changes things and is not run as a read.")
    }

    fn write(&self, conn: &mut Connection, args: &Args, _cx: &ToolCx<'_>) -> Output {
        let Some(id) = args.text("id") else {
            return Output::error("Missing parameter: id.");
        };
        let (replace, append, page) = (
            args.text("text"),
            args.text("append"),
            args.text("page_date"),
        );
        if replace.is_none() && append.is_none() && page.is_none() {
            return Output::error("Nothing to change. Send append, text or page_date.");
        }
        if replace.is_some_and(blank) || append.is_some_and(blank) {
            return Output::error("The text can't be blank.");
        }
        let mut entry = match repo::get(conn, id) {
            Ok(Some(entry)) => entry,
            Ok(None) => return Output::error("That Entry no longer exists."),
            Err(error) => return refused(&error),
        };
        let mut changes = Vec::new();
        if replace.is_some() || append.is_some() {
            let mut body = replace.map_or_else(|| entry.body.clone(), str::to_owned);
            if let Some(more) = append {
                if !body.is_empty() && !body.ends_with("\n\n") {
                    body.push_str(if body.ends_with('\n') { "\n" } else { "\n\n" });
                }
                body.push_str(more);
            }
            match service::update_entry(conn, id, body, &new_id()) {
                Ok(updated) => {
                    let verb = if replace.is_some() {
                        "rewrote"
                    } else {
                        "appended"
                    };
                    changes.push(made(&updated, verb, None));
                    entry = updated;
                }
                Err(error) => return refused(&error).made(changes),
            }
        }
        if let Some(date) = page.filter(|date| *date != entry.page_date) {
            match service::move_entry(conn, id, date) {
                Ok(moved) => {
                    changes.push(made(&moved, "moved", Some(format!("To {date}"))));
                    entry = moved;
                }
                Err(error) => return refused(&error).made(changes),
            }
        }
        if changes.is_empty() {
            return Output::error("Nothing changed: the Entry already reads that way.");
        }
        let summary = format!("Changed an Entry on {}", entry.page_date);
        outcome(&entry, summary, changes)
    }
}

struct Delete;

impl Tool for Delete {
    fn spec(&self) -> Spec {
        Spec {
            name: "journal_delete",
            about: "Delete a Journal Entry. Only when the person asked for it. The person can undo it.",
            params: DELETE_PARAMS,
        }
    }

    fn writes(&self) -> bool {
        true
    }

    fn run(&self, _conn: &Connection, _args: &Args, _cx: &ToolCx<'_>) -> Output {
        Output::error("This Tool changes things and is not run as a read.")
    }

    fn write(&self, conn: &mut Connection, args: &Args, _cx: &ToolCx<'_>) -> Output {
        let Some(id) = args.text("id") else {
            return Output::error("Missing parameter: id.");
        };
        let entry = match repo::get(conn, id) {
            Ok(Some(entry)) => entry,
            Ok(None) => return Output::error("That Entry no longer exists."),
            Err(error) => return refused(&error),
        };
        match service::delete_entry(conn, id) {
            Ok(()) => Output::ok(
                json!({ "id": entry.id, "deleted": true, "page_date": entry.page_date }),
                format!("Deleted an Entry on {}", entry.page_date),
                vec![item(&entry)],
            )
            .made(vec![made(&entry, "deleted", None)]),
            Err(error) => refused(&error),
        }
    }
}
