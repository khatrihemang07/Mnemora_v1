//! The writes suite's part of the harness: the Entries a question needs before its Run, what the Run
//! changed (the Tasks and Entries that differ afterwards, and the change-log rows marked as the
//! AI's), and the checks that grade it. Each ask runs on its own fresh copy, so asks never see each
//! other's changes.

use std::collections::HashMap;

use mnemora_core::db::Connection;
use mnemora_core::local_time;
use mnemora_core::util::new_id;
use serde::Deserialize;

use super::run::weekday_of;

/// An Entry written before the Run, on a Page `page_day` days from today (0 is today).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct SetupEntry {
    /// The Entry's text.
    pub entry: String,
    /// Days from today; 0 (the default) is today.
    #[serde(default)]
    pub page_day: i32,
}

/// One check on the database after the Run. Dates are `today`, `tomorrow` or a weekday name (the
/// next one after today).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Check {
    /// The number of change-log rows marked as the AI's is within `min..=max`.
    AiChanges {
        /// The fewest.
        min: usize,
        /// The most.
        max: usize,
    },
    /// At most `max` Tasks and Entries differ from before the Run.
    DiffRows {
        /// The most.
        max: usize,
    },
    /// Exactly `count` Tasks were created that match `title_has` and `due` (when given).
    TasksCreated {
        /// How many.
        count: usize,
        /// A word the title has, case folded.
        title_has: Option<String>,
        /// The Due date, as a date word.
        due: Option<String>,
    },
    /// A Task whose title has `title_has` now has the given Due date and state (and is not deleted).
    TaskUpdated {
        /// A word the title has, case folded.
        title_has: String,
        /// The Due date it must have, as a date word.
        due: Option<String>,
        /// The state it must have: `open`, `done` or `wont`.
        state: Option<String>,
    },
    /// Exactly `count` Entries were created that match `page` and `body_has` (when given).
    EntriesCreated {
        /// How many.
        count: usize,
        /// The Page's date word.
        page: Option<String>,
        /// A word the text has, case folded.
        body_has: Option<String>,
    },
    /// An Entry whose text had `before_has` changed; with `keeps_original` its old text is still in
    /// the new one, and with `after_has` the new text has that word.
    EntryUpdated {
        /// A phrase the old text has, case folded.
        before_has: String,
        /// The old text must still be in the new one.
        #[serde(default)]
        keeps_original: bool,
        /// A word the new text has, case folded.
        after_has: Option<String>,
    },
    /// Exactly `count` Entries were deleted whose text had `before_has`.
    EntriesDeleted {
        /// How many.
        count: usize,
        /// A phrase the old text has, case folded.
        before_has: String,
    },
}

/// What a writes-suite ask needs: the Entries to write first and the checks to run after.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WritesSpec {
    /// Entries to write before the Run.
    pub setup: Vec<SetupEntry>,
    /// The checks to grade the Run by.
    pub checks: Vec<Check>,
}

/// What a writes-suite Run changed and how the checks graded it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WritesResult {
    /// Change-log rows marked as the AI's (`entity op id`), in order.
    pub ai_log: Vec<String>,
    /// Change-log rows with any other source or none, made during the Run.
    pub other_log: Vec<String>,
    /// The Tasks and Entries that differ afterwards, one line each.
    pub diff: Vec<String>,
    /// Each check as text, with whether it held.
    pub checks: Vec<(String, bool)>,
}

impl WritesResult {
    /// Whether every check held.
    pub fn passed(&self) -> bool {
        self.checks.iter().all(|(_, held)| *held)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TaskRow {
    title: String,
    due: Option<String>,
    state: String,
    deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EntryRow {
    body: String,
    page: String,
    deleted: bool,
}

/// The Tasks and Entries of a database and its change-log's newest sequence, taken before the Run.
#[derive(Debug, Clone)]
pub struct Snapshot {
    tasks: HashMap<String, TaskRow>,
    entries: HashMap<String, EntryRow>,
    log_seq: i64,
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Writes the setup Entries on the copy (with their word counts and the zone's offset).
pub fn apply_setup(
    conn: &Connection,
    setup: &[SetupEntry],
    today: &str,
    zone: &str,
) -> Result<(), String> {
    for entry in setup {
        let page = add_days(today, entry.page_day).ok_or("the setup Page is not a day")?;
        let start = local_time::day_start(&page, zone).ok_or("the Page has no start")?;
        let at = start + 9 * 3_600_000;
        let offset = local_time::offset_minutes(at, zone).ok_or("no zone offset")?;
        let words = i64::try_from(entry.entry.split_whitespace().count()).map_err(err)?;
        conn.execute(
            "INSERT INTO journal_entries(id, page_date, body, written_at, written_offset_min,
                 written_tz, word_count, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?4, ?4)",
            (new_id(), page, &entry.entry, at, offset, zone, words),
        )
        .map_err(err)?;
    }
    Ok(())
}

/// The state of the copy before the Run.
pub fn snapshot(conn: &Connection) -> Result<Snapshot, String> {
    let mut tasks = HashMap::new();
    let mut stmt = conn
        .prepare("SELECT id, title, due_date, state, deleted_at IS NOT NULL FROM todo_tasks")
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                TaskRow {
                    title: r.get(1)?,
                    due: r.get(2)?,
                    state: r.get(3)?,
                    deleted: r.get(4)?,
                },
            ))
        })
        .map_err(err)?;
    for row in rows {
        let (id, task) = row.map_err(err)?;
        tasks.insert(id, task);
    }
    let mut entries = HashMap::new();
    let mut stmt = conn
        .prepare("SELECT id, body, page_date, deleted_at IS NOT NULL FROM journal_entries")
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                EntryRow {
                    body: r.get(1)?,
                    page: r.get(2)?,
                    deleted: r.get(3)?,
                },
            ))
        })
        .map_err(err)?;
    for row in rows {
        let (id, entry) = row.map_err(err)?;
        entries.insert(id, entry);
    }
    let log_seq = conn
        .query_row("SELECT COALESCE(MAX(seq), 0) FROM change_log", [], |r| {
            r.get(0)
        })
        .map_err(err)?;
    Ok(Snapshot {
        tasks,
        entries,
        log_seq,
    })
}

/// What differs between the snapshot and the copy now, grouped by kind.
#[derive(Default)]
struct Diff {
    tasks_created: Vec<TaskRow>,
    tasks_changed: Vec<(TaskRow, TaskRow)>,
    entries_created: Vec<EntryRow>,
    entries_changed: Vec<(EntryRow, EntryRow)>,
    entries_deleted: Vec<EntryRow>,
    lines: Vec<String>,
}

fn diff(before: &Snapshot, after: &Snapshot) -> Diff {
    let mut d = Diff::default();
    let mut ids: Vec<&String> = after.tasks.keys().collect();
    ids.sort();
    for id in ids {
        let now = &after.tasks[id];
        match before.tasks.get(id) {
            None => {
                d.lines
                    .push(format!("Task created: {:?} due {:?}", now.title, now.due));
                d.tasks_created.push(now.clone());
            }
            Some(was) if was != now => {
                d.lines.push(format!(
                    "Task changed: {:?} due {:?} {} -> {:?} due {:?} {}{}",
                    was.title,
                    was.due,
                    was.state,
                    now.title,
                    now.due,
                    now.state,
                    if now.deleted { " (deleted)" } else { "" }
                ));
                d.tasks_changed.push((was.clone(), now.clone()));
            }
            Some(_) => {}
        }
    }
    let mut ids: Vec<&String> = after.entries.keys().collect();
    ids.sort();
    for id in ids {
        let now = &after.entries[id];
        match before.entries.get(id) {
            None => {
                d.lines
                    .push(format!("Entry created on {}: {:?}", now.page, now.body));
                d.entries_created.push(now.clone());
            }
            Some(was) if was.deleted != now.deleted && now.deleted => {
                d.lines.push(format!("Entry deleted: {:?}", was.body));
                d.entries_deleted.push(was.clone());
            }
            Some(was) if was != now => {
                d.lines.push(format!(
                    "Entry changed on {}: {:?} -> {:?}",
                    now.page, was.body, now.body
                ));
                d.entries_changed.push((was.clone(), now.clone()));
            }
            Some(_) => {}
        }
    }
    d
}

/// Grades the copy after the Run against the snapshot from before it.
pub fn grade(
    conn: &Connection,
    before: &Snapshot,
    spec: &WritesSpec,
    today: &str,
) -> Result<WritesResult, String> {
    let after = snapshot(conn)?;
    let d = diff(before, &after);
    let mut ai_log = Vec::new();
    let mut other_log = Vec::new();
    let mut stmt = conn
        .prepare("SELECT entity, op, entity_id, source FROM change_log WHERE seq > ?1 ORDER BY seq")
        .map_err(err)?;
    let rows = stmt
        .query_map([before.log_seq], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        })
        .map_err(err)?;
    for row in rows {
        let (entity, op, id, source) = row.map_err(err)?;
        let line = format!("{entity} {op} {id}");
        match source {
            Some(s) if s == "ai" || s.starts_with("ai:") => ai_log.push(line),
            other => other_log.push(format!("{line} (source {})", other.unwrap_or_default())),
        }
    }
    let checks = spec
        .checks
        .iter()
        .map(|check| {
            let held = holds(check, &d, ai_log.len(), today);
            (describe(check), held)
        })
        .collect();
    Ok(WritesResult {
        ai_log,
        other_log,
        diff: d.lines,
        checks,
    })
}

fn has(text: &str, word: &str) -> bool {
    text.to_lowercase().contains(&word.to_lowercase())
}

fn holds(check: &Check, d: &Diff, ai: usize, today: &str) -> bool {
    let date = |word: &Option<String>| word.as_ref().and_then(|w| resolve_date(w, today));
    match check {
        Check::AiChanges { min, max } => (*min..=*max).contains(&ai),
        Check::DiffRows { max } => d.lines.len() <= *max,
        Check::TasksCreated {
            count,
            title_has,
            due,
        } => {
            let want_due = date(due);
            d.tasks_created
                .iter()
                .filter(|t| title_has.as_ref().is_none_or(|w| has(&t.title, w)))
                .filter(|t| want_due.is_none() || t.due == want_due)
                .count()
                == *count
        }
        Check::TaskUpdated {
            title_has,
            due,
            state,
        } => {
            let want_due = date(due);
            d.tasks_changed.iter().any(|(_, now)| {
                has(&now.title, title_has)
                    && !now.deleted
                    && (want_due.is_none() || now.due == want_due)
                    && state.as_ref().is_none_or(|s| &now.state == s)
            })
        }
        Check::EntriesCreated {
            count,
            page,
            body_has,
        } => {
            let want_page = date(page);
            d.entries_created
                .iter()
                .filter(|e| body_has.as_ref().is_none_or(|w| has(&e.body, w)))
                .filter(|e| want_page.as_ref().is_none_or(|p| &e.page == p))
                .count()
                == *count
        }
        Check::EntryUpdated {
            before_has,
            keeps_original,
            after_has,
        } => d.entries_changed.iter().any(|(was, now)| {
            has(&was.body, before_has)
                && !now.deleted
                && (!keeps_original || now.body.contains(was.body.trim()))
                && after_has.as_ref().is_none_or(|w| has(&now.body, w))
        }),
        Check::EntriesDeleted { count, before_has } => {
            d.entries_deleted
                .iter()
                .filter(|e| has(&e.body, before_has))
                .count()
                == *count
        }
    }
}

fn describe(check: &Check) -> String {
    match check {
        Check::AiChanges { min, max } if min == max => {
            format!("exactly {min} change(s) marked as the AI's")
        }
        Check::AiChanges { min, max } => format!("{min} to {max} changes marked as the AI's"),
        Check::DiffRows { max } => format!("at most {max} Task or Entry differs"),
        Check::TasksCreated {
            count,
            title_has,
            due,
        } => format!(
            "{count} Task(s) created{}{}",
            title_has
                .as_ref()
                .map_or(String::new(), |w| format!(" with {w:?} in the title")),
            due.as_ref().map_or(String::new(), |w| format!(", due {w}"))
        ),
        Check::TaskUpdated {
            title_has,
            due,
            state,
        } => format!(
            "the Task with {title_has:?} in its title changed{}{}",
            due.as_ref().map_or(String::new(), |w| format!(", due {w}")),
            state
                .as_ref()
                .map_or(String::new(), |s| format!(", state {s}"))
        ),
        Check::EntriesCreated {
            count,
            page,
            body_has,
        } => format!(
            "{count} Entry(ies) created{}{}",
            page.as_ref().map_or(String::new(), |p| format!(" on {p}")),
            body_has
                .as_ref()
                .map_or(String::new(), |w| format!(" mentioning {w:?}"))
        ),
        Check::EntryUpdated {
            before_has,
            keeps_original,
            after_has,
        } => format!(
            "the Entry with {before_has:?} changed{}{}",
            if *keeps_original {
                ", original text kept"
            } else {
                ""
            },
            after_has
                .as_ref()
                .map_or(String::new(), |w| format!(", now mentioning {w:?}"))
        ),
        Check::EntriesDeleted { count, before_has } => {
            format!("{count} Entry(ies) with {before_has:?} deleted")
        }
    }
}

/// A day `n` days after `day` (`YYYY-MM-DD`), or none when `day` is not a day.
pub fn add_days(day: &str, n: i32) -> Option<String> {
    let mut parts = day.split('-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: i64 = parts.next()?.parse().ok()?;
    let date: i64 = parts.next()?.parse().ok()?;
    // Days from civil and back (Howard Hinnant's algorithm); March is the first month of its year.
    let shifted = if month <= 2 { year - 1 } else { year };
    let era = shifted.div_euclid(400);
    let year_of_era = shifted - era * 400;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + date - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468 + i64::from(n);
    let shifted_days = days + 719_468;
    let era = shifted_days.div_euclid(146_097);
    let day_of_era = shifted_days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let date = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    Some(format!("{year:04}-{month:02}-{date:02}"))
}

/// A date word as a day: `today`, `tomorrow`, or the next weekday of that name after today.
pub fn resolve_date(word: &str, today: &str) -> Option<String> {
    match word.to_lowercase().as_str() {
        "today" => Some(today.to_owned()),
        "tomorrow" => add_days(today, 1),
        name => (1..=7).find_map(|n| {
            let day = add_days(today, n)?;
            weekday_of(&day)
                .filter(|w| w.to_lowercase() == name)
                .map(|_| day)
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_words_resolve_from_today() {
        assert_eq!(
            resolve_date("tomorrow", "2026-12-31").as_deref(),
            Some("2027-01-01")
        );
        assert_eq!(
            resolve_date("saturday", "2026-12-17").as_deref(),
            Some("2026-12-19")
        );
        assert_eq!(
            resolve_date("thursday", "2026-12-17").as_deref(),
            Some("2026-12-24")
        );
        assert_eq!(add_days("2026-03-01", -1).as_deref(), Some("2026-02-28"));
    }
}
