//! The Activity page as the window reads it: the query the page sends, and a page of rows grouped
//! into local days, with the device names filled in. Commands only hand state to this.

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::tool::weekday_of;
use super::{Activity, Cursor, Devices, ItemRef, Query, Row, Status, page};
use crate::error::{AppError, AppResult, ErrorCode};
use crate::local_time;

/// The end of "no end": year 2100, in milliseconds.
const FAR_FUTURE_MS: i64 = 4_102_444_800_000;
/// Most rows a page may hold.
pub const MAX_PAGE: u32 = 200;

fn refused(message: &str) -> AppError {
    AppError::new(ErrorCode::Validation, message)
}

/// What the Activity page asks for. Every field narrows; none means no narrowing.
#[derive(Debug, Clone, Default, Deserialize, Type)]
#[serde(default)]
pub struct ActivityQuery {
    /// Modules to read; empty is all.
    pub modules: Vec<String>,
    /// Kinds to keep, as `module:kind` (`todo:deleted`) or a bare kind for every Module; none keeps
    /// every kind that is not hidden by default.
    pub kinds: Option<Vec<String>>,
    /// Devices (by id) to keep; empty is all.
    pub devices: Vec<String>,
    /// Sources to keep: `widget`, `quick_add`, `automatic`, `sync`; empty is all.
    pub sources: Vec<String>,
    /// Only this item's rows: its History.
    pub item: Option<ItemRef>,
    /// Words every row must hold in its line, excerpt or title.
    pub words: Option<String>,
    /// First day, `YYYY-MM-DD` in the client's zone.
    pub from: Option<String>,
    /// Last day, `YYYY-MM-DD` in the client's zone.
    pub to: Option<String>,
}

impl ActivityQuery {
    /// The query the engine reads, over the days named in the client's `zone`.
    pub fn to_query(&self, zone: &str) -> AppResult<Query> {
        let day_error = || refused("The days could not be read in this time zone.");
        let from = match &self.from {
            Some(day) => local_time::day_start(day, zone).ok_or_else(day_error)?,
            None => 0,
        };
        let to = match &self.to {
            Some(day) => local_time::day_end(day, zone).ok_or_else(day_error)?,
            None => FAR_FUTURE_MS,
        };
        Ok(Query {
            from,
            to,
            modules: self.modules.clone(),
            kinds: self.kinds.clone(),
            devices: self.devices.clone(),
            sources: self.sources.clone(),
            item: self.item.clone(),
            item_id: None,
            words: self.words.clone().filter(|w| !w.trim().is_empty()),
        })
    }
}

/// One row of the page, ready to draw.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityRowView {
    /// A place in the newest-first order that no other row shares; what "N new" compares.
    pub key: String,
    /// What it is about.
    pub item: ItemRef,
    /// The Module's kind, such as `done`.
    pub kind: String,
    /// The kind's short label, such as "Moved": the bold start of the row's second line.
    pub label: String,
    /// The rest of the change line after the label, such as "Inbox → Work"; empty when the label
    /// says it all.
    pub detail: String,
    /// When it was done, UTC milliseconds.
    #[specta(type = u32)]
    pub at: i64,
    /// What changed, as it was then, in one piece (the label and detail together, as the AI reads
    /// it).
    pub line: String,
    /// A passage of text: an Entry's start or edit, a Comment's snippet.
    pub excerpt: Option<String>,
    /// The item's current title.
    pub title: String,
    /// The Page date or Due date it touches, `YYYY-MM-DD`.
    pub date: Option<String>,
    /// Where the item stands now.
    pub status: Status,
    /// The device that made it.
    pub device_id: String,
    /// What that device is called.
    pub device: String,
    /// Made on the device showing this.
    pub this_device: bool,
    /// `widget`, `quick_add` or `automatic`, when it was not typed in the app.
    pub source: Option<String>,
    /// The item existed before the log did: an "Already existed" row.
    pub existed: bool,
    /// Where opening it goes, when it has a place.
    pub link: Option<String>,
    /// The Conflict still waiting for the person, by id: the row is tinted and Resolve opens it.
    pub conflict: Option<String>,
}

/// One local day of the page.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityDay {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// `Wed`.
    pub weekday: String,
    /// Its rows, newest first.
    pub rows: Vec<ActivityRowView>,
}

/// A page of Activity, newest first.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityTimeline {
    /// Days, newest first. A day continues on the next page when it was cut.
    pub days: Vec<ActivityDay>,
    /// Pass this as the cursor for the next page; none at the end.
    pub next: Option<String>,
    /// The newest row of the log under the query (first page only): "N new" counts from it.
    pub top: Option<String>,
}

/// The part of a row's `line` after its kind's `label`: a line that starts with the label ("Moved
/// 📥 Inbox → 💼 Work") is cut after it and its separators; one that does not ("+4 words") is all
/// detail.
pub fn detail_of(label: &str, line: &str) -> String {
    let starts = line
        .get(..label.len())
        .is_some_and(|head| head.to_lowercase() == label.to_lowercase());
    if starts {
        line[label.len()..]
            .trim_start_matches(|c: char| c.is_whitespace() || c == '·' || c == ':')
            .to_owned()
    } else {
        line.to_owned()
    }
}

fn view(activity: &Activity, row: &Row, devices: &Devices, this_device: &str) -> ActivityRowView {
    let label = activity.label_of(&row.item.module, row.kind);
    let line = devices.fill(&row.line);
    ActivityRowView {
        key: Cursor::of(row).encode(),
        item: row.item.clone(),
        kind: row.kind.to_owned(),
        detail: detail_of(&label, &line),
        label,
        at: row.at,
        line,
        excerpt: row.excerpt.clone(),
        title: row.title.clone(),
        date: row.date.clone(),
        status: row.status,
        device_id: row.device.clone(),
        device: devices.name_of(&row.device),
        this_device: row.device == this_device,
        source: row.source.map(|s| s.as_str().to_owned()),
        existed: row.existed,
        link: row.link.clone(),
        conflict: row.conflict.clone(),
    }
}

/// Rows grouped by local day, in the order given. A row whose day cannot be read in `zone` is
/// left out.
pub fn days_of(
    activity: &Activity,
    rows: &[Row],
    devices: &Devices,
    this_device: &str,
    zone: &str,
) -> Vec<ActivityDay> {
    let mut days: Vec<ActivityDay> = Vec::new();
    for row in rows {
        let Some(date) = local_time::day(row.at, zone) else {
            continue;
        };
        let shown = view(activity, row, devices, this_device);
        match days.last_mut() {
            Some(day) if day.date == date => day.rows.push(shown),
            _ => days.push(ActivityDay {
                weekday: weekday_of(&date),
                date,
                rows: vec![shown],
            }),
        }
    }
    days
}

/// Which page of Activity to read.
#[derive(Debug, Clone, Copy)]
pub struct PageRequest<'a> {
    /// What to read.
    pub query: &'a Query,
    /// The previous page's `next`.
    pub cursor: Option<&'a str>,
    /// How many rows (at most [`MAX_PAGE`]).
    pub limit: u32,
    /// The client's time zone: where the days begin.
    pub zone: &'a str,
}

/// The page `req` asks for, newest first, grouped into days, with device names filled in.
/// `this_device` is the device reading.
pub fn timeline(
    activity: &Activity,
    conn: &Connection,
    devices: &Devices,
    this_device: &str,
    req: PageRequest<'_>,
) -> AppResult<ActivityTimeline> {
    let after = match req.cursor {
        Some(text) => Some(Cursor::decode(text).ok_or_else(|| refused("That page is not known."))?),
        None => None,
    };
    let size = usize::try_from(req.limit.clamp(1, MAX_PAGE)).unwrap_or(1);
    let found = page(activity, conn, this_device, req.query, after.as_ref(), size)?;
    Ok(ActivityTimeline {
        days: days_of(activity, &found.rows, devices, this_device, req.zone),
        next: found.next,
        top: found.top,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_that_starts_with_its_label_is_cut_after_it_and_any_other_is_all_detail() {
        assert_eq!(
            detail_of("Moved", "Moved 📥 Inbox → 💼 Work"),
            "📥 Inbox → 💼 Work"
        );
        assert_eq!(
            detail_of("Written", "Written · Entry on Wed 2 Dec Page · 4 words"),
            "Entry on Wed 2 Dec Page · 4 words"
        );
        assert_eq!(detail_of("Edited", "+4 words"), "+4 words");
        assert_eq!(detail_of("Done", "Done"), "");
        assert_eq!(detail_of("Won’t do", "won’t do: later"), "later");
    }
}
