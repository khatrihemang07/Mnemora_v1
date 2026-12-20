//! The Journal's section of a Digest (ADR 0002): every live Entry whose Page date is in the
//! period, in full, so the Model reads what was written. A deleted Entry is simply not there.
//! A long period stays within the room it is given: every Entry first takes its short form, then
//! the most recent ones are given back their full text while room is left.

use mnemora_core::activity::text::preview;
use mnemora_core::activity::tool::weekday_of;
use std::collections::BTreeSet;

use mnemora_core::activity::Activity;
use mnemora_core::attach;
use mnemora_core::digest::{DigestCx, Digester, Section};
use mnemora_core::error::AppResult;
use mnemora_core::local_time;
use mnemora_core::tool::Item;
use rusqlite::Connection;
use serde_json::{Value, json};

use crate::MODULE_ID;

/// Characters of an Entry that is shown cut.
pub(crate) const CUT_CHARS: usize = 300;
/// Characters of an Entry's text a cited item is labelled with.
const TITLE_CHARS: usize = 80;
/// Bytes kept for the section's own frame (counts and keys).
const FRAME_BYTES: usize = 256;

/// The Journal's Digester.
pub(crate) struct JournalDigest;

struct Entry {
    id: String,
    page_date: String,
    written_at: i64,
    word_count: i64,
    body: String,
    /// `Attached: name (type), ...` when it has files: names and types, never contents.
    attached: Option<String>,
}

impl Entry {
    fn json(&self, zone: &str, text: &str, cut: bool) -> Value {
        let mut out = json!({
            "id": self.id,
            "date": self.page_date,
            "weekday": weekday_of(&self.page_date),
            "written": local_time::clock(self.written_at, zone),
            "words": self.word_count,
            "text": text,
        });
        if let Some(line) = &self.attached {
            out["attached"] = json!(line);
        }
        // Written after midnight onto the day before, or moved to another Page.
        if let Some(day) = local_time::day(self.written_at, zone)
            && day != self.page_date
        {
            out["written_on"] = json!(day);
        }
        if cut {
            out["cut"] = json!(true);
        }
        out
    }

    /// An Entry written in the period but sitting on another Page: its Page instead of a date.
    fn elsewhere_json(&self, zone: &str, text: &str, cut: bool) -> Value {
        let mut out = self.json(zone, text, cut);
        if let Some(fields) = out.as_object_mut() {
            fields.remove("date");
            fields.remove("weekday");
            fields.insert("page".into(), json!(self.page_date));
        }
        out
    }

    fn item(&self) -> Item {
        Item {
            id: self.id.clone(),
            module: MODULE_ID,
            title: preview(&self.body, TITLE_CHARS),
            date: Some(self.page_date.clone()),
        }
    }

    /// The first [`CUT_CHARS`] characters, with "…" when something was left out.
    fn short(&self) -> (String, bool) {
        if self.body.chars().count() <= CUT_CHARS {
            return (self.body.clone(), false);
        }
        let kept: String = self.body.chars().take(CUT_CHARS).collect();
        (format!("{}…", kept.trim_end()), true)
    }
}

fn size_of(value: &Value) -> usize {
    value.to_string().len() + 1
}

/// The live Entries matching `filter`, in `order`.
fn load(
    conn: &Connection,
    filter: &str,
    order: &str,
    params: impl rusqlite::Params,
) -> AppResult<Vec<Entry>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT id, page_date, written_at, word_count, body FROM journal_entries
         WHERE deleted_at IS NULL AND {filter} ORDER BY {order}"
    ))?;
    let rows = stmt
        .query_map(params, |r| {
            Ok(Entry {
                id: r.get(0)?,
                page_date: r.get(1)?,
                written_at: r.get(2)?,
                word_count: r.get(3)?,
                body: r.get(4)?,
                attached: None,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut rows = rows;
    for entry in &mut rows {
        entry.attached = attach::attached_line(conn, attach::ENTRY, &entry.id)?;
    }
    Ok(rows)
}

/// The Entries written elsewhere, in short form, while room is left; each can be cited.
fn apart_rows(
    elsewhere: &[Entry],
    zone: &str,
    room: &mut usize,
    items: &mut Vec<Item>,
) -> Vec<Value> {
    let mut apart = Vec::new();
    for entry in elsewhere {
        let (text, cut) = entry.short();
        let row = entry.elsewhere_json(zone, &text, cut);
        if size_of(&row) > *room {
            break;
        }
        *room -= size_of(&row);
        apart.push(row);
        items.push(entry.item());
    }
    apart
}

impl Digester for JournalDigest {
    fn module(&self) -> &'static str {
        MODULE_ID
    }

    fn greedy(&self) -> bool {
        true
    }

    fn is_quiet(&self, body: &Value) -> bool {
        body["total"].as_u64().unwrap_or(0) == 0
            && body["written_on_other_pages"]
                .as_array()
                .is_none_or(Vec::is_empty)
    }

    fn earliest_day(&self, conn: &Connection, zone: &str) -> AppResult<Option<String>> {
        let (page, written): (Option<String>, Option<i64>) = conn.query_row(
            "SELECT MIN(page_date), MIN(written_at) FROM journal_entries WHERE deleted_at IS NULL",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let written = written.and_then(|ms| local_time::day(ms, zone));
        Ok([page, written].into_iter().flatten().min())
    }

    fn active_days(
        &self,
        conn: &Connection,
        _activity: &Activity,
        from: &str,
        to: &str,
        zone: &str,
    ) -> AppResult<BTreeSet<String>> {
        let mut days = BTreeSet::new();
        let (Some(start), Some(end)) = (
            local_time::day_start(from, zone),
            local_time::day_end(to, zone),
        ) else {
            return Ok(days);
        };
        let mut stmt = conn.prepare(
            "SELECT page_date, written_at FROM journal_entries
             WHERE deleted_at IS NULL
               AND (page_date BETWEEN ?1 AND ?2 OR (written_at >= ?3 AND written_at < ?4))",
        )?;
        let rows = stmt.query_map(rusqlite::params![from, to, start, end], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })?;
        for row in rows {
            let (page, written_at) = row?;
            if (from..=to).contains(&page.as_str()) {
                days.insert(page.clone());
            }
            // Written in the range onto a Page that is not that day's.
            if let Some(day) = local_time::day(written_at, zone)
                && day != page
                && (from..=to).contains(&day.as_str())
            {
                days.insert(day);
            }
        }
        Ok(days)
    }

    fn section(&self, conn: &Connection, cx: &DigestCx<'_>) -> AppResult<Section> {
        let zone = cx.period.zone.as_str();
        let entries = load(
            conn,
            "page_date BETWEEN ?1 AND ?2",
            "page_date, written_at, id",
            [&cx.period.from, &cx.period.to],
        )?;
        // Written in the period but sitting on a Page outside it (planned ahead, added to an old
        // Page): an Entry belongs to its Page, so they are listed apart, in short form.
        let elsewhere = load(
            conn,
            "written_at >= ?1 AND written_at < ?2 AND page_date NOT BETWEEN ?3 AND ?4",
            "written_at, id",
            rusqlite::params![
                cx.period.start_ms,
                cx.period.end_ms,
                cx.period.from,
                cx.period.to
            ],
        )?;

        // Short form first: every Entry that fits takes it, newest Entries first when they do not.
        let short: Vec<(String, bool)> = entries.iter().map(Entry::short).collect();
        let short_json: Vec<Value> = entries
            .iter()
            .zip(&short)
            .map(|(e, (text, cut))| e.json(zone, text, *cut))
            .collect();
        let mut room = cx.room.saturating_sub(FRAME_BYTES);
        let mut kept = vec![false; entries.len()];
        for at in (0..entries.len()).rev() {
            let size = size_of(&short_json[at]);
            if size > room {
                break;
            }
            room -= size;
            kept[at] = true;
        }
        // Then full text, most recent first, while room is left; one that does not fit is skipped
        // so a shorter, older one still may.
        let mut full = vec![false; entries.len()];
        for at in (0..entries.len()).rev() {
            if !kept[at] || !short[at].1 {
                continue;
            }
            let whole = size_of(&entries[at].json(zone, &entries[at].body, false));
            let extra = whole.saturating_sub(size_of(&short_json[at]));
            if extra <= room {
                room -= extra;
                full[at] = true;
            }
        }

        let mut shown = Vec::new();
        let mut items = Vec::new();
        let mut cut_count = 0;
        for (at, entry) in entries.iter().enumerate() {
            if !kept[at] {
                continue;
            }
            shown.push(if full[at] {
                entry.json(zone, &entry.body, false)
            } else {
                if short[at].1 {
                    cut_count += 1;
                }
                short_json[at].clone()
            });
            items.push(entry.item());
        }

        let apart = apart_rows(&elsewhere, zone, &mut room, &mut items);

        let mut notes = Vec::new();
        if apart.len() < elsewhere.len() {
            notes.push(format!(
                "{} of {} Entries written in the period on other Pages are listed.",
                apart.len(),
                elsewhere.len()
            ));
        }
        if cut_count > 0 {
            notes.push(format!(
                "{cut_count} Entries are shown cut to their first {CUT_CHARS} characters (cut: true); read one in full with journal_read and its id."
            ));
        }
        let dropped = kept.iter().filter(|k| !**k).count();
        if dropped > 0 {
            let first = entries.first().map_or("", |e| e.page_date.as_str());
            let last_dropped = entries
                .iter()
                .zip(&kept)
                .rfind(|(_, k)| !**k)
                .map_or("", |(e, _)| e.page_date.as_str());
            notes.push(format!(
                "{dropped} older Entries ({first} to {last_dropped}) are not listed: there is no room. Ask for a shorter period, or use journal_list."
            ));
        }
        Ok(Section {
            body: if apart.is_empty() {
                json!({ "entries": shown, "total": entries.len() })
            } else {
                json!({ "entries": shown, "total": entries.len(), "written_on_other_pages": apart })
            },
            items,
            notes,
        })
    }
}

#[cfg(test)]
mod tests {
    use mnemora_core::activity::Activity;
    use mnemora_core::db::{self, migrate};
    use mnemora_core::digest::Period;
    use mnemora_core::module::CoreModule;

    use super::*;
    use crate::{JournalModule, NewEntry, create_entry, delete_entry};

    fn migrated() -> Connection {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &JournalModule], dir.path()).unwrap();
        conn
    }

    /// Writes an Entry on `date` at `hour`:00 UTC.
    fn write(conn: &mut Connection, date: &str, hour: i64, text: &str) -> String {
        let entry = create_entry(
            conn,
            NewEntry {
                page_date: date.into(),
                text: text.into(),
                written_tz: "UTC".into(),
                written_offset_min: 0,
                session_id: format!("s-{date}-{hour}-{}", text.len()),
            },
        )
        .unwrap();
        let ms = local_time::day_start(date, "UTC").unwrap() + hour * 3_600_000;
        conn.execute(
            "UPDATE journal_entries SET written_at = ?1 WHERE id = ?2",
            rusqlite::params![ms, entry.id],
        )
        .unwrap();
        entry.id
    }

    fn section(conn: &Connection, from: &str, to: &str, room: usize) -> Section {
        let period = Period::new(from, to, "UTC").unwrap();
        let activity = Activity::new(Vec::new());
        JournalDigest
            .section(
                conn,
                &DigestCx {
                    period: &period,
                    activity: &activity,
                    room,
                },
            )
            .unwrap()
    }

    fn texts(section: &Section) -> Vec<String> {
        section.body["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["text"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn active_days_are_the_pages_with_a_live_entry_and_the_days_one_was_written_elsewhere() {
        let mut conn = migrated();
        write(&mut conn, "2026-10-20", 9, "On its page");
        let gone = write(&mut conn, "2026-10-21", 9, "asdf");
        delete_entry(&mut conn, &gone).unwrap();
        write(&mut conn, "2026-10-19", 9, "Before the range");
        // Written on the 23rd at 14:00 onto the 27th's Page (outside the range).
        let ahead = write(&mut conn, "2026-10-27", 9, "Planned ahead");
        let ms = local_time::day_start("2026-10-23", "UTC").unwrap() + 14 * 3_600_000;
        conn.execute(
            "UPDATE journal_entries SET written_at = ?1 WHERE id = ?2",
            rusqlite::params![ms, ahead],
        )
        .unwrap();
        let days = JournalDigest
            .active_days(
                &conn,
                &Activity::new(Vec::new()),
                "2026-10-20",
                "2026-10-26",
                "UTC",
            )
            .unwrap();
        assert_eq!(
            days.into_iter().collect::<Vec<_>>(),
            ["2026-10-20", "2026-10-23"]
        );
        assert_eq!(
            JournalDigest.earliest_day(&conn, "UTC").unwrap().as_deref(),
            Some("2026-10-19")
        );
    }

    #[test]
    fn a_deleted_entry_is_absent_and_the_rest_are_in_full_with_their_facts_in_page_order() {
        let mut conn = migrated();
        let later = write(&mut conn, "2026-10-21", 9, "Second page, morning.");
        let long = "word ".repeat(200);
        let first = write(&mut conn, "2026-10-20", 22, &long);
        let early = write(&mut conn, "2026-10-20", 8, "First thing.");
        let gone = write(&mut conn, "2026-10-20", 12, "asdf");
        write(&mut conn, "2026-10-19", 12, "Before the period");
        delete_entry(&mut conn, &gone).unwrap();

        let s = section(&conn, "2026-10-20", "2026-10-21", 100_000);
        assert_eq!(s.body["total"], 3);
        assert_eq!(
            texts(&s),
            ["First thing.", long.as_str(), "Second page, morning."]
        );
        let entries = s.body["entries"].as_array().unwrap();
        assert_eq!(entries[0]["id"], early.as_str());
        assert_eq!(entries[1]["id"], first.as_str());
        assert_eq!(entries[2]["id"], later.as_str());
        assert_eq!(entries[0]["date"], "2026-10-20");
        assert_eq!(entries[0]["weekday"], "Tue");
        assert_eq!(entries[0]["written"], "08:00");
        assert_eq!(entries[1]["words"], 200);
        assert!(entries[1].get("cut").is_none());
        assert!(s.notes.is_empty());
        let ids: Vec<_> = s.items.iter().map(|i| i.id.as_str()).collect();
        assert_eq!(ids, [early.as_str(), first.as_str(), later.as_str()]);
        assert!(!ids.contains(&gone.as_str()));
    }

    #[test]
    fn entries_written_in_the_period_onto_other_pages_are_listed_apart_with_their_page() {
        let mut conn = migrated();
        write(&mut conn, "2026-10-20", 9, "On its page");
        // Written on the 20th at 14:00, but sitting on the 25th's Page and on the 15th's.
        let ahead = write(&mut conn, "2026-10-25", 9, "Planned ahead");
        let back = write(&mut conn, "2026-10-15", 9, "Added to an old page");
        for (id, day) in [(&ahead, "2026-10-20"), (&back, "2026-10-20")] {
            let ms = local_time::day_start(day, "UTC").unwrap() + 14 * 3_600_000;
            conn.execute(
                "UPDATE journal_entries SET written_at = ?1 WHERE id = ?2",
                rusqlite::params![ms, id],
            )
            .unwrap();
        }
        let s = section(&conn, "2026-10-20", "2026-10-20", 100_000);
        assert_eq!(s.body["total"], 1);
        let apart = s.body["written_on_other_pages"].as_array().unwrap();
        let mut got: Vec<(&str, &str, &str, &str)> = apart
            .iter()
            .map(|e| {
                (
                    e["text"].as_str().unwrap(),
                    e["page"].as_str().unwrap(),
                    e["written_on"].as_str().unwrap(),
                    e["written"].as_str().unwrap(),
                )
            })
            .collect();
        got.sort_unstable();
        assert_eq!(
            got,
            [
                ("Added to an old page", "2026-10-15", "2026-10-20", "14:00"),
                ("Planned ahead", "2026-10-25", "2026-10-20", "14:00"),
            ]
        );
        assert!(s.items.iter().any(|i| i.id == ahead));
        // Entries on the period's own Pages never repeat there.
        assert_eq!(s.body["entries"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn an_entry_written_after_midnight_says_which_day_it_was_written_on() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-10-20", 25, "up late");
        let s = section(&conn, "2026-10-20", "2026-10-20", 100_000);
        let entry = &s.body["entries"][0];
        assert_eq!(entry["id"], id.as_str());
        assert_eq!(entry["written"], "01:00");
        assert_eq!(entry["written_on"], "2026-10-21");
    }

    #[test]
    fn over_budget_the_recent_entries_keep_their_full_text_and_the_rest_are_cut_and_marked() {
        let mut conn = migrated();
        let big = |c: char| c.to_string().repeat(2_000);
        let oldest = write(&mut conn, "2026-10-20", 9, &big('a'));
        write(&mut conn, "2026-10-21", 9, &big('b'));
        let newest = write(&mut conn, "2026-10-22", 9, &big('c'));

        // Room for one full Entry and two short ones.
        let s = section(&conn, "2026-10-20", "2026-10-22", 3_400);
        let entries = s.body["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[2]["text"].as_str().unwrap().len(), 2_000);
        assert!(entries[2].get("cut").is_none());
        for cut in &entries[..2] {
            assert_eq!(cut["cut"], true);
            assert!(cut["text"].as_str().unwrap().ends_with('…'));
            assert!(cut["text"].as_str().unwrap().chars().count() <= CUT_CHARS + 1);
        }
        assert_eq!(entries[0]["id"], oldest.as_str());
        assert_eq!(entries[2]["id"], newest.as_str());
        assert!(
            s.notes[0].contains("2 Entries are shown cut") && s.notes[0].contains("journal_read")
        );
        assert!(s.body.to_string().len() <= 3_400);
        assert_eq!(
            s.items.len(),
            3,
            "every shown Entry can be cited, cut or not"
        );
    }

    #[test]
    fn with_no_room_for_all_the_oldest_entries_are_left_out_and_said_so() {
        let mut conn = migrated();
        for day in 10..20 {
            write(&mut conn, &format!("2026-10-{day}"), 9, &"x".repeat(400));
        }
        let s = section(&conn, "2026-10-10", "2026-10-19", 2_000);
        let shown = s.body["entries"].as_array().unwrap();
        assert!(shown.len() < 10 && !shown.is_empty());
        assert_eq!(s.body["total"], 10);
        assert_eq!(shown.last().unwrap()["date"], "2026-10-19");
        assert!(s.notes.iter().any(|n| n.contains("older Entries")));
        assert!(s.body.to_string().len() <= 2_000);
    }
}
