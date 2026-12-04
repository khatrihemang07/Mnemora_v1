//! Activity: what was done, across every Module, read from the change log (ADR 0008, 0021).
//! There is no table of it. A Module describes its own records through a [`Describer`]; the
//! [`Activity`] engine finds the records of a range, asks each item's Module what they read as,
//! nets out undos and applies the filters. The raw log never leaves Rust.

pub mod engine;
pub mod page;
pub mod summary;
pub mod text;
pub mod tool;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::changelog::{EntityRecord, RecordRef, Source};
use crate::error::AppResult;
use crate::hlc;

pub use engine::{Activity, Query};
pub use page::{Cursor, Page, page};

/// A Task, List or Entry: what a row is about, and what a History shows.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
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
    /// The item existed before the log did: an "Already existed" row.
    pub existed: bool,
    /// The record was written by a back-fill.
    pub backfilled: bool,
    /// Where opening it goes, when it has a place.
    pub link: Option<String>,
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
}
