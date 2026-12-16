//! The `digest` Tool: how a period went, from what the Journal and the Tasks are now. It reads
//! `from` and `to` like `activity` does, asks [`build`] for the sections of the Modules that are
//! on, and keeps the result under the room the Run has left.

use rusqlite::Connection;

use super::{Digester, Period, build};
use crate::tool::{Args, Kind, Output, Param, Spec, Tool, ToolCx, body_room, fits_within};

/// The Tool's name.
pub const NAME: &str = "digest";

/// The most bytes of one result: the same cap as `activity`'s combined result.
pub const RESULT_BYTES: usize = 48 * 1024;
/// The least room the Run's prompt budget must have left. Below it the Tool is refused.
const MIN_ROOM: usize = 4 * 1024;
/// What the Model reads when the Run has used the room its prompt budget leaves for results.
const BUDGET_SPENT: &str = "This Run has read as much as it can hold. Answer from what you have already read, and say what is incomplete.";

/// The Tool's description, as the Model reads it.
const ABOUT: &str = "Start here for any question about how a period went, what was done or what mattered: it is the picture of the days as they are now, already weighed. Journal Entries are listed in full (an Entry that was deleted is not there) with Page date, weekday, local written time and word count. Tasks come sorted: finished in the period (with how long each waited and how often its due date was pushed), Slipping (pushed later 2+ times, or overdue 3+ days), triage (many due dates cleared or moved at once, one line, not a push), due next, created and still open, the open Tasks overall (so you can see whether something an Entry says the person will do already has a Task) and Comments. A short note says what was cut and how to read it in full (journal_read). Use activity only for exact when or what-changed lookups.";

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
];

/// The Tool that reads a Digest. It holds the Digesters of the Modules that are on, so it is
/// offered only when there is one.
pub struct DigestTool {
    digesters: Vec<Box<dyn Digester>>,
}

impl DigestTool {
    /// A Tool over these Modules' Digesters.
    pub fn new(digesters: Vec<Box<dyn Digester>>) -> Self {
        Self { digesters }
    }
}

impl Tool for DigestTool {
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
        let period = match Period::new(
            args.text("from").unwrap_or_default(),
            args.text("to").unwrap_or_default(),
            &cx.calendar.time_zone,
        ) {
            Ok(period) => period,
            Err(refusal) => return Output::error(refusal),
        };
        let cap = RESULT_BYTES.min(cx.result_room);
        let Ok(digest) = build(conn, &self.digesters, cx.activity, &period, body_room(cap)) else {
            return Output::error("The digest could not be read just now.");
        };
        let body = digest.json();
        if !fits_within(&body, cap) {
            return Output::error("The digest is too large for what is left of this Run.");
        }
        let items = digest.items();
        let summary = format!(
            "Digest of {} to {}, {} items",
            period.from,
            period.to,
            items.len()
        );
        Output::ok(body, summary, items).capped(cap)
    }
}
