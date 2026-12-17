//! How the AI Module's records read as Activity (ADR 0008, 0021): the questions asked, a
//! Conversation renamed or deleted, a question that branched, and Saved questions added, edited
//! or removed. The item is the Conversation (or the Saved question), so a row opens it.
//!
//! A question is one row, its outcome read from the entries that follow it in its Conversation:
//! answered, stopped, or failed (no answer was saved). A question whose parent is not the newest
//! entry of the Conversation at that moment also gets a `branched` row. Providers are not
//! logged and never appear. A question's text is the row's excerpt, never a log line.

use mnemora_core::activity::text::{EXCERPT_CHARS, excerpt, text_of};
use mnemora_core::activity::{
    Describer, ItemRef, KindSpec, Row, Standing, Status, advance, is_deleted,
};
use mnemora_core::changelog::{self, EntityRecord, Record};
use mnemora_core::error::AppResult;
use mnemora_core::local_time::{short_day, short_month};
use mnemora_harness::StopReason;
use rusqlite::Connection;
use serde_json::Value;

use crate::MODULE_ID;
use crate::sync::{CONVERSATION, ENTRY, REFLECTION, SAVED};
use crate::types::EntryPayload;

/// What a Conversation is called in an [`ItemRef`].
const CONVERSATION_ITEM: &str = "conversation";
/// What a Saved question is called in an [`ItemRef`].
const SAVED_ITEM: &str = "saved_question";
/// What a Reflection is called in an [`ItemRef`].
const REFLECTION_ITEM: &str = "reflection";
/// Characters of a title a line quotes.
const TITLE_QUOTE: usize = 60;

const fn kind(name: &'static str, label: &'static str) -> KindSpec {
    KindSpec {
        name,
        label,
        hidden: false,
    }
}

const KINDS: &[KindSpec] = &[
    kind("asked", "Asked"),
    kind("conversation_renamed", "Renamed"),
    kind("conversation_deleted", "Deleted"),
    kind("branched", "Branched"),
    kind("saved_question_added", "Saved a question"),
    kind("saved_question_edited", "Edited a saved question"),
    kind("saved_question_removed", "Removed a saved question"),
    kind("reflection_made", "Reflection made"),
    kind("reflection_updated", "Reflection updated"),
];

/// The AI Module's describer.
pub(crate) struct AiActivity;

impl Describer for AiActivity {
    fn module(&self) -> &'static str {
        MODULE_ID
    }

    fn kinds(&self) -> &'static [KindSpec] {
        KINDS
    }

    fn item_of(&self, rec: &EntityRecord) -> Option<ItemRef> {
        let (entity, id) = match rec.entity.as_str() {
            CONVERSATION => (CONVERSATION_ITEM, rec.entity_id.as_str()),
            ENTRY => (
                CONVERSATION_ITEM,
                text_of(&rec.record.snapshot, "conversation_id")?,
            ),
            SAVED => (SAVED_ITEM, rec.entity_id.as_str()),
            REFLECTION => (REFLECTION_ITEM, rec.entity_id.as_str()),
            _ => return None,
        };
        Some(ItemRef {
            module: MODULE_ID.to_owned(),
            entity: entity.to_owned(),
            id: id.to_owned(),
        })
    }

    fn describe(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
        let mut rows = match item.entity.as_str() {
            CONVERSATION_ITEM => conversation_rows(conn, item)?,
            SAVED_ITEM => saved_rows(conn, item)?,
            REFLECTION_ITEM => reflection_rows(conn, item)?,
            _ => Vec::new(),
        };
        rows.sort_by(|a, b| {
            (a.clock, &a.record.device, a.record.seq).cmp(&(
                b.clock,
                &b.record.device,
                b.record.seq,
            ))
        });
        Ok(rows)
    }
}

/// Where opening an item goes: the AI page with the Conversation shown (a Saved question has no
/// page of its own, so it opens the AI page).
fn link_of(item: &ItemRef) -> String {
    if item.entity == CONVERSATION_ITEM {
        format!("mnemora://ai?conversation={}", item.id)
    } else if item.entity == REFLECTION_ITEM {
        format!("mnemora://ai?reflection={}", item.id)
    } else {
        "mnemora://ai".to_owned()
    }
}

/// The states a log goes through, one per record.
fn states(records: &[Record]) -> Vec<Value> {
    let mut state = Value::Null;
    records
        .iter()
        .map(|record| {
            state = advance(&state, record);
            state.clone()
        })
        .collect()
}

/// How a question ended, read from what follows it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Outcome {
    /// The Run is still going.
    Answering,
    Answered,
    Stopped,
    Failed,
}

impl Outcome {
    const fn word(self) -> &'static str {
        match self {
            Self::Answering => "answering",
            Self::Answered => "Answered",
            Self::Stopped => "Stopped",
            Self::Failed => "Failed",
        }
    }
}

/// One entry of a Conversation as the Activity reads it.
struct Entry {
    id: String,
    parent: Option<String>,
    payload: Option<EntryPayload>,
}

/// The entries of a Conversation, oldest first (the order a new entry finds its leaf in).
fn entries(conn: &Connection, conversation: &str) -> AppResult<Vec<Entry>> {
    let mut stmt = conn.prepare(
        "SELECT id, parent_id, payload FROM ai_entries WHERE conversation_id = ?1
         ORDER BY created_at, rowid",
    )?;
    let rows = stmt.query_map([conversation], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, Option<String>>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (id, parent, payload) = row?;
        out.push(Entry {
            id,
            parent,
            payload: serde_json::from_str(&payload).ok(),
        });
    }
    Ok(out)
}

fn is_question(entry: &Entry) -> bool {
    matches!(entry.payload, Some(EntryPayload::User { .. }))
}

/// How the question at `at` ended: the last answer-bearing entry after it, before the next
/// question on its way. A question whose Run is still going is Answering. An answer that was cut short is Stopped; no answer saved is Failed.
fn outcome_of(all: &[Entry], at: usize) -> Outcome {
    if crate::running::is_answering(&all[at].id) {
        return Outcome::Answering;
    }
    let mut last: Option<&EntryPayload> = None;
    let mut frontier = vec![all[at].id.as_str()];
    while let Some(parent) = frontier.pop() {
        for entry in all.iter().filter(|e| e.parent.as_deref() == Some(parent)) {
            if is_question(entry) {
                continue;
            }
            if let Some(payload @ EntryPayload::Assistant { .. }) = &entry.payload {
                last = Some(payload);
            }
            frontier.push(entry.id.as_str());
        }
    }
    match last {
        Some(EntryPayload::Assistant {
            stop: StopReason::Aborted,
            ..
        }) => Outcome::Stopped,
        Some(EntryPayload::Assistant { calls, .. }) if calls.is_empty() => Outcome::Answered,
        _ => Outcome::Failed,
    }
}

/// Whether the question at `at` follows an entry that was not the newest one then. A Model
/// change entry the question follows does not count as the entry it branched from: the one
/// before it does.
fn is_branch(all: &[Entry], at: usize) -> bool {
    let question = &all[at];
    let direct = question
        .parent
        .as_deref()
        .and_then(|p| all[..at].iter().position(|e| e.id == p));
    let (parent, before) = match direct {
        Some(i) if matches!(all[i].payload, Some(EntryPayload::ModelChange { .. })) => {
            (all[i].parent.as_deref(), i)
        }
        _ => (question.parent.as_deref(), at),
    };
    let leaf = all[..before].last().map(|e| e.id.as_str());
    parent != leaf
}

fn conversation_rows(conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
    let records = changelog::read(conn, CONVERSATION, &item.id)?;
    let states = states(&records);
    let Some(latest) = states.last() else {
        return Ok(Vec::new());
    };
    let standing = Standing {
        item: item.clone(),
        title: text_of(latest, "title").unwrap_or_default().to_owned(),
        status: if is_deleted(latest) {
            Status::Deleted
        } else {
            Status::None
        },
        link: Some(link_of(item)),
    };
    let mut rows = Vec::new();
    let mut old = &Value::Null;
    for (record, new) in records.iter().zip(&states) {
        if !old.is_null() {
            if let (Some(from), Some(to)) = (text_of(old, "title"), text_of(new, "title"))
                && from != to
            {
                let line = format!(
                    "Renamed · {} → {}",
                    excerpt(from, TITLE_QUOTE),
                    excerpt(to, TITLE_QUOTE)
                );
                rows.push(standing.row(record, "conversation_renamed", line, None, None));
            }
            if !is_deleted(old) && is_deleted(new) {
                rows.push(standing.row(
                    record,
                    "conversation_deleted",
                    "Deleted".to_owned(),
                    None,
                    None,
                ));
            }
        }
        old = new;
    }
    let all = entries(conn, &item.id)?;
    for (at, entry) in all.iter().enumerate() {
        let Some(EntryPayload::User { text }) = &entry.payload else {
            continue;
        };
        let Some(record) = changelog::read(conn, ENTRY, &entry.id)?.into_iter().next() else {
            continue;
        };
        let line = format!("Asked · {}", outcome_of(&all, at).word());
        let quoted = Some(excerpt(text, EXCERPT_CHARS));
        rows.push(standing.row(&record, "asked", line, quoted, None));
        if is_branch(&all, at) {
            rows.push(standing.row(
                &record,
                "branched",
                "Branched · from an earlier answer".to_owned(),
                None,
                None,
            ));
        }
    }
    Ok(rows)
}

fn saved_rows(conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
    let records = changelog::read(conn, SAVED, &item.id)?;
    let states = states(&records);
    let Some(latest) = states.last() else {
        return Ok(Vec::new());
    };
    let standing = Standing {
        item: item.clone(),
        title: excerpt(text_of(latest, "text").unwrap_or_default(), EXCERPT_CHARS),
        status: if is_deleted(latest) {
            Status::Deleted
        } else {
            Status::None
        },
        link: Some(link_of(item)),
    };
    let mut rows = Vec::new();
    let mut old = &Value::Null;
    for (record, new) in records.iter().zip(&states) {
        if old.is_null() {
            if record.op == "create" {
                rows.push(standing.row(
                    record,
                    "saved_question_added",
                    "Saved a question".to_owned(),
                    None,
                    None,
                ));
            }
        } else {
            if text_of(old, "text") != text_of(new, "text") {
                rows.push(standing.row(
                    record,
                    "saved_question_edited",
                    "Edited a saved question".to_owned(),
                    None,
                    None,
                ));
            }
            if !is_deleted(old) && is_deleted(new) {
                rows.push(standing.row(
                    record,
                    "saved_question_removed",
                    "Removed a saved question".to_owned(),
                    None,
                    None,
                ));
            }
        }
        old = new;
    }
    Ok(rows)
}

/// How a Reflection's period reads: `Day Tue 15 Dec`, `Week Mon 14 Dec`, `Month Dec 2026`.
fn period_words(state: &Value) -> String {
    let start = text_of(state, "start_date").unwrap_or_default();
    let (word, date) = match text_of(state, "kind") {
        Some("week") => ("Week", short_day(start)),
        Some("month") => ("Month", short_month(start)),
        _ => ("Day", short_day(start)),
    };
    format!("{word} {}", date.unwrap_or_else(|| start.to_owned()))
}

/// A Reflection is made once; each later making that changes what it says is an update. Both read
/// with their period. The row is dated by the period's first day.
fn reflection_rows(conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
    let records = changelog::read(conn, REFLECTION, &item.id)?;
    let states = states(&records);
    let Some(latest) = states.last() else {
        return Ok(Vec::new());
    };
    let standing = Standing {
        item: item.clone(),
        title: excerpt(
            text_of(latest, "verdict").unwrap_or_default(),
            EXCERPT_CHARS,
        ),
        status: Status::None,
        link: Some(link_of(item)),
    };
    let date = text_of(latest, "start_date").map(str::to_owned);
    let mut rows = Vec::new();
    let mut old = &Value::Null;
    for (record, new) in records.iter().zip(&states) {
        let made = |kind: &'static str, word: &str| {
            standing.row(
                record,
                kind,
                format!("{word} \u{b7} {}", period_words(new)),
                None,
                date.clone(),
            )
        };
        if old.is_null() {
            rows.push(made("reflection_made", "Reflection made"));
        } else if old.get("made_at") != new.get("made_at") {
            rows.push(made("reflection_updated", "Reflection updated"));
        }
        old = new;
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use mnemora_core::changelog::{Mark, Source, marked};
    use mnemora_core::db::{self, migrate};
    use mnemora_core::module::CoreModule;

    use super::*;
    use crate::store::{self, NewRow};
    use crate::types::EntryKind;
    use crate::{AiModule, conversations, saved};

    fn migrated() -> Connection {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &AiModule], dir.path()).unwrap();
        conn
    }

    fn conversation(conn: &Connection, id: &str, title: &str) {
        store::insert_conversation(conn, id, title, 1).unwrap();
    }

    /// Writes an entry `id` of `conversation` after `parent`, at `now`.
    fn entry(
        conn: &Connection,
        conversation: &str,
        id: &str,
        parent: Option<&str>,
        payload: &EntryPayload,
        now: i64,
    ) {
        let kind = match payload {
            EntryPayload::User { .. } => EntryKind::User,
            EntryPayload::ModelChange { .. } => EntryKind::ModelChange,
            _ => EntryKind::Assistant,
        };
        store::insert_entry(
            conn,
            NewRow {
                id,
                conversation,
                parent,
                kind,
                now,
            },
            payload,
        )
        .unwrap();
    }

    fn ask(text: &str) -> EntryPayload {
        EntryPayload::User { text: text.into() }
    }

    fn reply(stop: StopReason, with_calls: bool) -> EntryPayload {
        EntryPayload::Assistant {
            text: "ok".into(),
            stop,
            provider: "p".into(),
            model: "m".into(),
            calls: if with_calls {
                vec![crate::types::CallRecord {
                    id: "k".into(),
                    name: "activity".into(),
                    arguments: "{}".into(),
                    thought_signature: None,
                }]
            } else {
                Vec::new()
            },
            sources: Vec::new(),
            budget_note: None,
            changes: Vec::new(),
        }
    }

    fn item(id: &str) -> ItemRef {
        ItemRef {
            module: MODULE_ID.into(),
            entity: CONVERSATION_ITEM.into(),
            id: id.into(),
        }
    }

    fn rows_of(conn: &Connection, id: &str) -> Vec<Row> {
        AiActivity.describe(conn, &item(id)).unwrap()
    }

    fn brief(rows: &[Row]) -> Vec<(&'static str, &str)> {
        rows.iter().map(|r| (r.kind, r.line.as_str())).collect()
    }

    #[test]
    fn a_question_is_one_row_with_its_text_as_the_excerpt_and_its_outcome() {
        let conn = migrated();
        conversation(&conn, "c", "What did I do this week?");
        entry(&conn, "c", "q1", None, &ask("What did I do this week?"), 10);
        entry(
            &conn,
            "c",
            "a1",
            Some("q1"),
            &reply(StopReason::Stop, false),
            11,
        );
        let rows = rows_of(&conn, "c");
        assert_eq!(brief(&rows), [("asked", "Asked · Answered")]);
        assert_eq!(rows[0].excerpt.as_deref(), Some("What did I do this week?"));
        assert_eq!(rows[0].title, "What did I do this week?");
        assert_eq!(rows[0].status, Status::None);
        assert_eq!(rows[0].link.as_deref(), Some("mnemora://ai?conversation=c"));
    }

    #[test]
    fn a_stopped_answer_and_a_question_with_no_answer_read_so() {
        let conn = migrated();
        conversation(&conn, "c", "t");
        entry(&conn, "c", "q1", None, &ask("one"), 10);
        entry(
            &conn,
            "c",
            "a1",
            Some("q1"),
            &reply(StopReason::Aborted, false),
            11,
        );
        entry(&conn, "c", "q2", Some("a1"), &ask("two"), 12);
        // q2 never got an answer: the Run failed.
        let rows = rows_of(&conn, "c");
        assert_eq!(
            brief(&rows),
            [("asked", "Asked · Stopped"), ("asked", "Asked · Failed")]
        );
    }

    #[test]
    fn a_question_whose_run_is_going_reads_answering_until_the_run_ends() {
        let conn = migrated();
        conversation(&conn, "c", "t");
        entry(&conn, "c", "q-going", None, &ask("one"), 10);
        {
            let _run = crate::running::mark("q-going");
            assert_eq!(
                brief(&rows_of(&conn, "c")),
                [("asked", "Asked · answering")]
            );
        }
        // The Run ended and saved no answer: it failed.
        assert_eq!(brief(&rows_of(&conn, "c")), [("asked", "Asked · Failed")]);
    }

    #[test]
    fn steps_that_asked_for_tools_do_not_make_an_answer_and_the_final_reply_does() {
        let conn = migrated();
        conversation(&conn, "c", "t");
        entry(&conn, "c", "q1", None, &ask("one"), 10);
        entry(
            &conn,
            "c",
            "s1",
            Some("q1"),
            &reply(StopReason::Stop, true),
            11,
        );
        assert_eq!(brief(&rows_of(&conn, "c")), [("asked", "Asked · Failed")]);
        entry(
            &conn,
            "c",
            "a1",
            Some("s1"),
            &reply(StopReason::Stop, false),
            12,
        );
        assert_eq!(brief(&rows_of(&conn, "c")), [("asked", "Asked · Answered")]);
    }

    #[test]
    fn each_question_takes_the_outcome_of_its_own_answer() {
        let conn = migrated();
        conversation(&conn, "c", "t");
        entry(&conn, "c", "q1", None, &ask("one"), 10);
        entry(
            &conn,
            "c",
            "a1",
            Some("q1"),
            &reply(StopReason::Stop, false),
            11,
        );
        entry(&conn, "c", "q2", Some("a1"), &ask("two"), 12);
        let rows = rows_of(&conn, "c");
        assert_eq!(
            brief(&rows),
            [("asked", "Asked · Answered"), ("asked", "Asked · Failed")]
        );
    }

    #[test]
    fn a_long_question_is_cut_to_the_excerpt_length() {
        let conn = migrated();
        conversation(&conn, "c", "t");
        let long = "word ".repeat(100);
        entry(&conn, "c", "q1", None, &ask(&long), 10);
        let rows = rows_of(&conn, "c");
        let text = rows[0].excerpt.as_deref().unwrap();
        assert!(text.chars().count() <= EXCERPT_CHARS && text.ends_with('…'));
    }

    #[test]
    fn a_question_that_does_not_follow_the_newest_entry_is_a_branch() {
        let conn = migrated();
        conversation(&conn, "c", "t");
        entry(&conn, "c", "q1", None, &ask("one"), 10);
        entry(
            &conn,
            "c",
            "a1",
            Some("q1"),
            &reply(StopReason::Stop, false),
            11,
        );
        entry(&conn, "c", "q2", Some("a1"), &ask("two"), 12);
        entry(
            &conn,
            "c",
            "a2",
            Some("q2"),
            &reply(StopReason::Stop, false),
            13,
        );
        // Asked again from the first answer, though a2 is the newest entry.
        entry(&conn, "c", "q3", Some("a1"), &ask("two, better"), 14);
        let rows = rows_of(&conn, "c");
        assert_eq!(
            brief(&rows),
            [
                ("asked", "Asked · Answered"),
                ("asked", "Asked · Answered"),
                ("asked", "Asked · Failed"),
                ("branched", "Branched · from an earlier answer"),
            ]
        );
    }

    #[test]
    fn editing_the_first_question_branches_but_a_model_change_between_does_not() {
        let conn = migrated();
        conversation(&conn, "c", "t");
        entry(&conn, "c", "q1", None, &ask("one"), 10);
        entry(
            &conn,
            "c",
            "a1",
            Some("q1"),
            &reply(StopReason::Stop, false),
            11,
        );
        let change = EntryPayload::ModelChange {
            provider_name: "p".into(),
            model: "m2".into(),
        };
        entry(&conn, "c", "m1", Some("a1"), &change, 12);
        entry(&conn, "c", "q2", Some("m1"), &ask("two"), 12);
        assert!(
            !rows_of(&conn, "c").iter().any(|r| r.kind == "branched"),
            "a Model change follows the newest entry"
        );
        // A root question asked again, with entries already there.
        entry(&conn, "c", "q3", None, &ask("one, reworded"), 13);
        let rows = rows_of(&conn, "c");
        assert_eq!(rows.iter().filter(|r| r.kind == "branched").count(), 1);
    }

    #[test]
    fn a_rename_and_a_delete_are_rows_of_their_own_and_the_conversation_reads_deleted() {
        let conn = migrated();
        conversation(&conn, "c", "Summarise my last 7 days");
        conversations::rename(&conn, "c", "Week review").unwrap();
        conversations::delete(&conn, "c", 50).unwrap();
        let rows = rows_of(&conn, "c");
        assert_eq!(
            brief(&rows),
            [
                (
                    "conversation_renamed",
                    "Renamed · Summarise my last 7 days → Week review"
                ),
                ("conversation_deleted", "Deleted"),
            ]
        );
        assert!(rows.iter().all(|r| r.status == Status::Deleted));
        assert!(rows.iter().all(|r| r.title == "Week review"));
    }

    #[test]
    fn saved_questions_are_added_edited_and_removed() {
        let conn = migrated();
        let made = saved::create(&conn, "What is overdue?", 10).unwrap();
        saved::update(&conn, &made.id, "What is overdue today?", 11).unwrap();
        saved::delete(&conn, &made.id, 12).unwrap();
        let rows = AiActivity
            .describe(
                &conn,
                &ItemRef {
                    module: MODULE_ID.into(),
                    entity: SAVED_ITEM.into(),
                    id: made.id.clone(),
                },
            )
            .unwrap();
        assert_eq!(
            brief(&rows),
            [
                ("saved_question_added", "Saved a question"),
                ("saved_question_edited", "Edited a saved question"),
                ("saved_question_removed", "Removed a saved question"),
            ]
        );
        assert!(rows.iter().all(|r| r.title == "What is overdue today?"));
        assert!(rows.iter().all(|r| r.status == Status::Deleted));
    }

    #[test]
    fn reordering_or_restoring_a_saved_question_is_not_a_row() {
        let conn = migrated();
        let a = saved::create(&conn, "A?", 10).unwrap();
        let b = saved::create(&conn, "B?", 11).unwrap();
        saved::reorder(&conn, &b.id, None, Some(&a.id), 12).unwrap();
        saved::delete(&conn, &a.id, 13).unwrap();
        saved::restore(&conn, &a.id, 14).unwrap();
        let rows = AiActivity
            .describe(
                &conn,
                &ItemRef {
                    module: MODULE_ID.into(),
                    entity: SAVED_ITEM.into(),
                    id: a.id.clone(),
                },
            )
            .unwrap();
        assert_eq!(
            brief(&rows),
            [
                ("saved_question_added", "Saved a question"),
                ("saved_question_removed", "Removed a saved question"),
            ]
        );
    }

    #[test]
    fn entries_belong_to_their_conversation_and_other_records_to_none() {
        let conn = migrated();
        conversation(&conn, "c", "t");
        entry(&conn, "c", "q1", None, &ask("one"), 10);
        let found = changelog::read_when(&conn, None, 0, i64::MAX).unwrap();
        let entry_record = found.iter().find(|r| r.entity == ENTRY).unwrap();
        assert_eq!(AiActivity.item_of(entry_record).unwrap(), item("c"));
        let mut other = entry_record.clone();
        other.entity = "journal_entry".into();
        assert!(AiActivity.item_of(&other).is_none());
        // Automatic marks pass through to the row.
        marked(Mark::AUTOMATIC, || {
            conversations::rename(&conn, "c", "Renamed").unwrap();
        });
        let rows = rows_of(&conn, "c");
        let renamed = rows
            .iter()
            .find(|r| r.kind == "conversation_renamed")
            .unwrap();
        assert_eq!(renamed.source, Some(Source::Automatic));
    }

    #[test]
    fn a_back_filled_question_and_saved_question_already_existed_when_they_were_made() {
        let conn = migrated();
        conversation(&conn, "c", "t");
        entry(&conn, "c", "q1", None, &ask("one"), 10);
        let saved = saved::create(&conn, "What is overdue?", 10).unwrap();
        conn.execute(
            "UPDATE change_log SET backfilled = 1, existed_at = 1000",
            [],
        )
        .unwrap();
        let asked = rows_of(&conn, "c");
        let asked = asked.iter().find(|r| r.kind == "asked").unwrap();
        assert_eq!(
            (asked.line.as_str(), asked.existed, asked.at),
            ("Already existed", true, 1000)
        );
        let added = AiActivity
            .describe(
                &conn,
                &ItemRef {
                    module: MODULE_ID.into(),
                    entity: SAVED_ITEM.into(),
                    id: saved.id,
                },
            )
            .unwrap();
        assert_eq!(
            (added[0].line.as_str(), added[0].existed, added[0].at),
            ("Already existed", true, 1000)
        );
    }
}
