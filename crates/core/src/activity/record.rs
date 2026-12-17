//! Building rows from change-log records, the one way every describer does it, and replaying an
//! item's state record by record.

use serde_json::{Map, Value};

use super::{ItemRef, Row, Status};
use crate::changelog::{Record, Source};

/// The text of a row of an item that existed before the log did.
pub const ALREADY_EXISTED: &str = "Already existed";

impl Row {
    /// A row of `record`: the fields every row takes from its record (when, clock, who, where
    /// from). What the item reads as now (`title`, `status`, `link`) is left blank, for the engine
    /// or a [`Standing`] to fill.
    pub fn of_record(item: &ItemRef, record: &Record, kind: &'static str, line: String) -> Self {
        Self {
            item: item.clone(),
            kind,
            at: record.at,
            clock: record.clock,
            record: record.origin.clone(),
            part: 0,
            undo_of: record.undo_of.clone(),
            line,
            excerpt: None,
            title: String::new(),
            date: None,
            status: Status::None,
            device: record.device.clone(),
            source: record.source_kind(),
            origin: record.source_origin(),
            existed: false,
            backfilled: record.backfilled,
            link: None,
            conflict: None,
        }
    }
}

/// What a row takes from the item it is about: its current title, status and link.
#[derive(Debug, Clone)]
pub struct Standing {
    /// The item.
    pub item: ItemRef,
    /// Its current title.
    pub title: String,
    /// Where it stands now.
    pub status: Status,
    /// Where opening it goes.
    pub link: Option<String>,
}

impl Standing {
    /// The row of one change `record` made, as `kind` reading `line`. A back-filled `create` is
    /// an "Already existed" row, dated when the item came to exist.
    pub fn row(
        &self,
        record: &Record,
        kind: &'static str,
        line: String,
        excerpt: Option<String>,
        date: Option<String>,
    ) -> Row {
        let existed = record.backfilled && record.op == "create";
        let mut row = Row::of_record(&self.item, record, kind, line);
        if existed {
            row.at = record.existed_at.unwrap_or(record.at);
            ALREADY_EXISTED.clone_into(&mut row.line);
        }
        row.existed = existed;
        row.excerpt = excerpt;
        row.title.clone_from(&self.title);
        row.date = date;
        row.status = self.status;
        row.link.clone_from(&self.link);
        row
    }
}

/// The state after `record`: its own fields over what came before, or its snapshot when it has no
/// fields (a record from before Sync).
pub fn advance(state: &Value, record: &Record) -> Value {
    let Some(fields) = &record.fields else {
        return record.snapshot.clone();
    };
    let mut next = match state {
        Value::Object(map) => map.clone(),
        _ => Map::new(),
    };
    next.extend(fields.iter().map(|(k, v)| (k.clone(), v.clone())));
    Value::Object(next)
}

/// Whether a state is of a deleted item.
pub fn is_deleted(state: &Value) -> bool {
    state.get("deleted_at").is_some_and(|v| !v.is_null())
}

impl Record {
    /// Where the record came from, when it was not typed in the app.
    pub fn source_kind(&self) -> Option<Source> {
        self.source.as_deref().and_then(Source::parse)
    }

    /// What made the change, for a source that keeps one (an AI Run or a Reflection).
    pub fn source_origin(&self) -> Option<String> {
        self.source
            .as_deref()
            .and_then(Source::split)
            .and_then(|(_, origin)| origin.map(str::to_owned))
    }

    /// Whether the app made the change itself (Sync settling, upgrades, rebalancing).
    pub fn is_automatic(&self) -> bool {
        self.source_kind() == Some(Source::Automatic)
    }
}
