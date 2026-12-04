//! A page of Activity, newest first, for the Activity page. Reading goes back in growing day
//! windows until the page is full, so a page costs what its own days hold, never the whole log.

use std::cmp::Ordering;

use rusqlite::Connection;

use super::{Activity, Query, Row};
use crate::error::AppResult;
use crate::hlc::Timestamp;

/// The first window read: a week.
const FIRST_WINDOW_MS: i64 = 7 * 24 * 3_600_000;
/// How much bigger each next window is.
const GROWTH: i64 = 4;

/// A row's place in the newest-first order: when it was done, then its clock, device and
/// sequence, then which of its record's rows it is. Rows never tie, so a page after a cursor is stable while rows arrive above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cursor {
    at: i64,
    clock: Timestamp,
    device: String,
    seq: i64,
    part: u16,
}

impl Cursor {
    /// Where `row` sits.
    pub fn of(row: &Row) -> Self {
        Self {
            at: row.at,
            clock: row.clock,
            device: row.record.device.clone(),
            seq: row.record.seq,
            part: row.part,
        }
    }

    /// The text a client holds. Zero-padded, so two cursors compare as text the way they compare
    /// as places.
    pub fn encode(&self) -> String {
        format!(
            "{:015}.{:015}.{:010}.{}.{:012}.{:05}",
            self.at, self.clock.ms, self.clock.counter, self.device, self.seq, self.part
        )
    }

    /// Reads what [`encode`](Self::encode) made, or `None` for anything else.
    pub fn decode(text: &str) -> Option<Self> {
        let mut parts = text.splitn(6, '.');
        let at = parts.next()?.parse().ok()?;
        let ms = parts.next()?.parse().ok()?;
        let counter = parts.next()?.parse().ok()?;
        let device = parts.next()?.to_owned();
        let seq = parts.next()?.parse().ok()?;
        let part = parts.next()?.parse().ok()?;
        Some(Self {
            at,
            clock: Timestamp { ms, counter },
            device,
            seq,
            part,
        })
    }
}

impl Ord for Cursor {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.at, self.clock, &self.device, self.seq, self.part).cmp(&(
            other.at,
            other.clock,
            &other.device,
            other.seq,
            other.part,
        ))
    }
}

impl PartialOrd for Cursor {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// One page, newest first.
#[derive(Debug, Clone, Default)]
pub struct Page {
    /// The rows.
    pub rows: Vec<Row>,
    /// Where the next page starts (the last row's cursor), when there is more.
    pub next: Option<String>,
    /// The newest row of the log under this query, on the first page only: what "N new" counts
    /// from.
    pub top: Option<String>,
}

/// The `limit` rows of `q` after `after` (the previous page's `next`), newest first. `q.from` and
/// `q.to` bound the log: use a far-off `to` for "no end".
pub fn page(
    activity: &Activity,
    conn: &Connection,
    this_device: &str,
    q: &Query,
    after: Option<&Cursor>,
    limit: usize,
) -> AppResult<Page> {
    let mut end = after.map_or(q.to, |c| q.to.min(c.at.saturating_add(1)));
    // An item's History replays the item's whole log: reading it in windows would repeat that.
    let mut span = if q.item.is_some() {
        i64::MAX
    } else {
        FIRST_WINDOW_MS
    };
    let mut found: Vec<Row> = Vec::new();
    loop {
        let start = end.saturating_sub(span).max(q.from);
        if end > start {
            let window = Query {
                from: start,
                to: end,
                ..q.clone()
            };
            let mut rows = activity.rows(conn, this_device, &window)?;
            rows.retain(|r| after.is_none_or(|c| Cursor::of(r) < *c));
            rows.sort_by_key(|r| std::cmp::Reverse(Cursor::of(r)));
            found.extend(rows);
        }
        if found.len() > limit || start <= q.from {
            break;
        }
        end = start;
        span = span.saturating_mul(GROWTH);
    }
    let more = found.len() > limit;
    found.truncate(limit);
    Ok(Page {
        next: more
            .then(|| found.last().map(|r| Cursor::of(r).encode()))
            .flatten(),
        top: if after.is_none() {
            found.first().map(|r| Cursor::of(r).encode())
        } else {
            None
        },
        rows: found,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cursor(at: i64, device: &str, seq: i64) -> Cursor {
        Cursor {
            at,
            clock: Timestamp { ms: at, counter: 0 },
            device: device.into(),
            seq,
            part: 0,
        }
    }

    #[test]
    fn a_cursor_round_trips_and_orders_as_text_the_way_it_orders_as_a_place() {
        let older = cursor(900, "dev-a", 12);
        let newer = cursor(1_000, "dev-a", 3);
        assert_eq!(Cursor::decode(&newer.encode()), Some(newer.clone()));
        assert!(older < newer);
        assert!(older.encode() < newer.encode());
        assert_eq!(Cursor::decode("nonsense"), None);
    }

    #[test]
    fn two_rows_of_one_record_have_two_places() {
        let first = cursor(5, "a", 1);
        let second = Cursor {
            part: 1,
            ..first.clone()
        };
        assert!(first < second);
        assert!(first.encode() < second.encode());
        assert_eq!(Cursor::decode(&second.encode()), Some(second));
    }

    #[test]
    fn ties_fall_to_the_device_then_the_sequence() {
        assert!(cursor(5, "a", 9) < cursor(5, "b", 1));
        assert!(cursor(5, "a", 1) < cursor(5, "a", 2));
    }
}
