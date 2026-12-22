//! Activity: what was done, across every Module, read from the change log (ADR 0008, 0021).
//! There is no table of it. A Module describes its own records through a [`Describer`]; the
//! [`Activity`] engine finds the records of a range, asks each item's Module what they read as,
//! nets out undos and applies the filters. The raw log never leaves Rust.

pub mod engine;
pub mod options;
pub mod page;
pub mod record;
pub mod summary;
pub mod text;
pub mod tool;
pub mod undo;
pub mod view;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::changelog::{EntityRecord, RecordRef, Source};
use crate::error::AppResult;
use crate::hlc;

pub use engine::{Activity, Query};
pub use page::{Cursor, Page, page};
pub use record::{ALREADY_EXISTED, Standing, advance, is_deleted};
pub use undo::{Clash, Reverter, UndoResult, UndoneRecord};

/// A Task, List or Entry: what a row is about, and what a History shows.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, specta::Type,
)]
pub struct ItemRef {
    /// The owning Module's id.
    pub module: String,
    /// The kind of item the Module names it by, such as `task`, `list` or `entry`.
    pub entity: String,
    /// The item's id: what a Source is cited by.
    pub id: String,
}

/// Where an item stands now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// An open Task.
    Open,
    /// A done Task.
    Done,
    /// A Task marked Won't do.
    Wont,
    /// Deleted: its rows stay, marked.
    Deleted,
    /// Nothing to say (an Entry or a List that exists).
    None,
}

/// One kind of row a Module describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct KindSpec {
    /// The word a `kinds` argument names, such as `done`.
    pub name: &'static str,
    /// What the filter shows, such as "Done".
    pub label: &'static str,
    /// Left out unless named (reorders).
    pub hidden: bool,
}

/// One action, ready to read.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    /// What it is about.
    pub item: ItemRef,
    /// One of the Module's kinds.
    pub kind: &'static str,
    /// When it was done: UTC milliseconds. For an "already existed" row, when the item came to
    /// exist.
    pub at: i64,
    /// Its place in the log: the clock its record was stamped with.
    pub clock: hlc::Timestamp,
    /// The record it comes from.
    pub record: RecordRef,
    /// Which of the rows one record makes this is, counting down to 0 in the order the Module
    /// lists them (a question that branched is an "asked" row and a "branched" row of one record).
    /// It keeps every row's place in the log its own.
    pub part: u16,
    /// The record it reverses, when it is an Undo.
    pub undo_of: Option<RecordRef>,
    /// What changed, as the person reads it, with the values as they were then.
    pub line: String,
    /// A passage of text: an Entry's start or edit, a Comment's snippet.
    pub excerpt: Option<String>,
    /// The item's current title, or an Entry's preview.
    pub title: String,
    /// The Page date or Due date it touches, `YYYY-MM-DD`.
    pub date: Option<String>,
    /// The item's current status.
    pub status: Status,
    /// The device that made the record.
    pub device: String,
    /// Where it came from, when it was not typed in the app.
    pub source: Option<Source>,
    /// What made an AI or Next change: `run/<conversation>/<run>` or `reflection/<id>`.
    pub origin: Option<String>,
    /// The item existed before the log did: an "Already existed" row.
    pub existed: bool,
    /// The record was written by a back-fill.
    pub backfilled: bool,
    /// Where opening it goes, when it has a place.
    pub link: Option<String>,
    /// The Conflict that still waits for the person, by id: where a Resolve link goes.
    pub conflict: Option<String>,
}

/// How a Module's records read as Activity.
pub trait Describer: Send + Sync {
    /// The Module's id.
    fn module(&self) -> &'static str;

    /// Every kind of row it describes.
    fn kinds(&self) -> &'static [KindSpec];

    /// The item a record belongs to (a Comment belongs to its Task), or `None` for a record
    /// that is not Activity.
    fn item_of(&self, rec: &EntityRecord) -> Option<ItemRef>;

    /// Replays the item's whole log, oldest record first, and returns every row of it. A row
    /// reads as it did then; title and status are the item's current.
    fn describe(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>>;

    /// The rows of the item's own History (one item asked for), which may hold rows the page of
    /// all Activity leaves out because another item already shows them (a Task's History says when
    /// each Sub-task was added to it; the page keeps the Sub-task's own row alone). By default the
    /// same as [`Describer::describe`].
    fn describe_history(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
        self.describe(conn, item)
    }

    /// Whether the Module's records are logged under its own id (`change_log.module`). Settings'
    /// are not: a Preference is logged under the Module that owns the key. The engine reads the
    /// whole log, not only the Modules named, when one named is not logged under its own id.
    fn logs_under_own_id(&self) -> bool {
        true
    }

    /// The words of one of its rows as a person reads them, where they differ from `line`: a time
    /// of day follows the Time format Preference there, while `line` stays 24-hour, which is what
    /// the AI reads.
    fn shown_line(&self, _conn: &Connection, _row: &Row) -> AppResult<Option<String>> {
        Ok(None)
    }
}

/// How a Module that owns no items of its own adds rows to other Modules' items (Sync's
/// Conflicts and automatic decisions). It has no Module of its own on the page: it adds rows to
/// the items of the Modules it lends to, which read as those Modules' own rows do.
pub trait Lender: Send + Sync {
    /// The Module's id: what its records are logged under.
    fn module(&self) -> &'static str;

    /// Every kind of row it adds. They are listed under each Module it lends to.
    fn kinds(&self) -> &'static [KindSpec];

    /// The Modules its rows sit under.
    fn lends_to(&self) -> &'static [&'static str];

    /// The record (entity and id) `rec` is about. The engine resolves it to an item through the
    /// owning Module's `item_of`, so the row lands in that Module.
    fn target_of(&self, rec: &EntityRecord) -> Option<(String, String)>;

    /// Its rows about `item`, which another Module owns. The engine gives them the item's
    /// current title, status and link.
    fn describe_on(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>>;
}

const TOKEN_OPEN: char = '\u{27E6}';
const TOKEN_CLOSE: char = '\u{27E7}';

/// A device named inside a row's `line`, to be filled with its name when the line is shown. A row
/// reads the same on every device, but a device's name is not the same everywhere (this device is
/// named in the device file, the others in the list of paired ones), so a describer puts the
/// device's id here and the screen or the AI Tool fills in the name (see [`fill_devices`]).
pub fn device_token(device: &str) -> String {
    format!("{TOKEN_OPEN}{device}{TOKEN_CLOSE}")
}

/// `text` with every [`device_token`] replaced by what `name` says that device is called.
pub fn fill_devices(text: &str, name: &dyn Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find(TOKEN_OPEN) {
        let after = &rest[open + TOKEN_OPEN.len_utf8()..];
        let Some(close) = after.find(TOKEN_CLOSE) else {
            break;
        };
        out.push_str(&rest[..open]);
        out.push_str(&name(&after[..close]));
        rest = &after[close + TOKEN_CLOSE.len_utf8()..];
    }
    out.push_str(rest);
    out
}

/// What a device is called: this one and the paired ones, by device id. Any other device (one
/// that was unpaired, or whose records only arrived through a relay) reads as "Another device".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Devices {
    names: std::collections::HashMap<String, String>,
}

impl Devices {
    /// The name every unknown device reads as.
    pub const UNKNOWN: &'static str = "Another device";

    /// Devices named by `(id, name)` pairs.
    pub fn new(names: impl IntoIterator<Item = (String, String)>) -> Self {
        Self {
            names: names.into_iter().collect(),
        }
    }

    /// The name of `device`, or "Another device".
    pub fn name_of(&self, device: &str) -> String {
        self.names
            .get(device)
            .cloned()
            .unwrap_or_else(|| Self::UNKNOWN.to_owned())
    }

    /// `line` with the devices it names (see [`device_token`]) called what they are called here.
    pub fn fill(&self, line: &str) -> String {
        fill_devices(line, &|id| self.name_of(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_names_the_devices_it_holds_by_their_ids_and_unknown_ones_read_as_another_device() {
        let devices = Devices::new([("a".to_owned(), "Mac".to_owned())]);
        let line = format!(
            "Kept {}’s, replaced {}’s",
            device_token("a"),
            device_token("zzz")
        );
        assert_eq!(devices.fill(&line), "Kept Mac’s, replaced Another device’s");
        assert_eq!(devices.fill("no devices here"), "no devices here");
        assert_eq!(devices.fill("broken ⟦a"), "broken ⟦a");
    }
}
