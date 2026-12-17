//! How Entry records read as Activity (ADR 0008, 0021): an Entry written, edited, moved, deleted
//! or restored, one row per thing a record changed. The whole log of an Entry is replayed so each
//! row reads as it did then; the title is the Entry's current preview.
//!
//! An editing session is one record, so it is one row however many saves it held. A text change
//! counts as an edit only when it is made more than ten minutes after the Entry was written
//! (the glossary's Editing session rule; a Checklist tick always counts).

use mnemora_core::activity::text::{
    EXCERPT_CHARS, PREVIEW_CHARS, changed_passage, day_text, excerpt, preview, text_of,
};
use mnemora_core::activity::{
    Describer, ItemRef, KindSpec, Row, Standing, Status, advance, is_deleted,
};
use mnemora_core::changelog::{self, EntityRecord, Record, Source};
use mnemora_core::error::AppResult;
use mnemora_core::search::plain;
use rusqlite::Connection;
use serde_json::Value;

use crate::MODULE_ID;
use crate::service::{EDIT_GRACE_MS, ENTITY};

/// What an Entry's items are called in an [`ItemRef`].
const ITEM: &str = "entry";

const KINDS: &[KindSpec] = &[
    KindSpec {
        name: "written",
        label: "Written",
        hidden: false,
    },
    KindSpec {
        name: "edited",
        label: "Edited",
        hidden: false,
    },
    KindSpec {
        name: "moved",
        label: "Moved",
        hidden: false,
    },
    KindSpec {
        name: "deleted",
        label: "Deleted",
        hidden: false,
    },
    KindSpec {
        name: "restored",
        label: "Restored",
        hidden: false,
    },
];

/// The Entry `id` as Activity names it.
pub(crate) fn entry_item(id: &str) -> ItemRef {
    ItemRef {
        module: MODULE_ID.to_owned(),
        entity: ITEM.to_owned(),
        id: id.to_owned(),
    }
}

/// The Journal's describer.
pub(crate) struct EntryActivity;

impl Describer for EntryActivity {
    fn module(&self) -> &'static str {
        MODULE_ID
    }

    fn kinds(&self) -> &'static [KindSpec] {
        KINDS
    }

    fn item_of(&self, rec: &EntityRecord) -> Option<ItemRef> {
        (rec.entity == ENTITY).then(|| ItemRef {
            module: MODULE_ID.to_owned(),
            entity: ITEM.to_owned(),
            id: rec.entity_id.clone(),
        })
    }

    fn describe(&self, conn: &Connection, item: &ItemRef) -> AppResult<Vec<Row>> {
        let records = changelog::read(conn, ENTITY, &item.id)?;
        let mut state = Value::Null;
        let mut steps = Vec::with_capacity(records.len());
        for record in &records {
            let next = advance(&state, record);
            steps.push((std::mem::replace(&mut state, next.clone()), next));
        }
        let Some((_, current)) = steps.last() else {
            return Ok(Vec::new());
        };
        // Without Markdown syntax: a Reply starts with a linked quote, which reads as a link, not text.
        let title = preview(
            &plain::plain_text(text_of(current, "body").unwrap_or_default()),
            PREVIEW_CHARS,
        );
        let status = if is_deleted(current) {
            Status::Deleted
        } else {
            Status::None
        };
        let standing = Standing {
            item: item.clone(),
            title,
            status,
            link: None,
        };
        let mut rows = Vec::new();
        for (record, (old, new)) in records.iter().zip(&steps) {
            for (kind, line, excerpt, date) in changes(record, old, new) {
                rows.push(standing.row(record, kind, line, excerpt, date));
            }
        }
        Ok(rows)
    }
}

fn words(state: &Value) -> i64 {
    i64::from(plain::word_count(
        text_of(state, "body").unwrap_or_default(),
    ))
}

type Change = (&'static str, String, Option<String>, Option<String>);

/// What one record changed, as `(kind, line, excerpt, date)`.
fn changes(record: &Record, old: &Value, new: &Value) -> Vec<Change> {
    let page = text_of(new, "page_date").map(str::to_owned);
    if old.is_null() {
        return if record.op == "create" {
            vec![first(new, page)]
        } else {
            Vec::new()
        };
    }
    let mut out = Vec::new();
    match (is_deleted(old), is_deleted(new)) {
        (false, true) => out.push(("deleted", "Deleted".to_owned(), None, page.clone())),
        (true, false) => out.push(("restored", "Restored".to_owned(), None, page.clone())),
        _ => {}
    }
    let (old_body, new_body) = (
        text_of(old, "body").unwrap_or_default(),
        text_of(new, "body").unwrap_or_default(),
    );
    if old_body != new_body && is_edit(record, new) {
        out.push((
            "edited",
            edit_line(words(new) - words(old)),
            changed_passage(old_body, new_body),
            page.clone(),
        ));
    }
    if let (Some(from), Some(to)) = (text_of(old, "page_date"), text_of(new, "page_date"))
        && from != to
    {
        out.push((
            "moved",
            format!("Page {} → {}", day_text(from), day_text(to)),
            None,
            Some(to.to_owned()),
        ));
    }
    out
}

/// The row of an Entry's creation, or of its back-filled existence.
fn first(new: &Value, page: Option<String>) -> Change {
    let body = text_of(new, "body").unwrap_or_default();
    let n = words(new);
    let line = format!(
        "Written · Entry on {} Page · {n} {}",
        day_text(page.as_deref().unwrap_or_default()),
        if n == 1 { "word" } else { "words" }
    );
    (
        "written",
        line,
        Some(excerpt(&plain::plain_text(body), EXCERPT_CHARS)),
        page,
    )
}

/// Whether a change to the text is an edit: a tick always is, a change the AI or an Undo made
/// always is (it must be there to undo), and any other change only more than ten minutes after the
/// Entry was written (a typo fix is not).
fn is_edit(record: &Record, new: &Value) -> bool {
    if record.op == "tick" || matches!(record.source_kind(), Some(Source::Ai | Source::Undo)) {
        return true;
    }
    let written = new.get("written_at").and_then(Value::as_i64);
    written.is_none_or(|w| record.at - w > EDIT_GRACE_MS)
}

/// "+40 words", "−12 words" or "Edited" when the count did not change.
fn edit_line(delta: i64) -> String {
    let noun = if delta.abs() == 1 { "word" } else { "words" };
    match delta {
        0 => "Edited".to_owned(),
        d if d > 0 => format!("+{d} {noun}"),
        d => format!("−{} {noun}", -d),
    }
}

#[cfg(test)]
mod tests {
    use mnemora_core::db::{self, migrate};
    use mnemora_core::module::CoreModule;

    use super::*;
    use crate::JournalModule;
    use crate::entry::NewEntry;
    use crate::service::{
        create_entry, delete_entry, move_entry, restore_entry, toggle_task_line, update_entry,
    };

    fn migrated() -> Connection {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &JournalModule], dir.path()).unwrap();
        conn
    }

    fn write(conn: &mut Connection, date: &str, text: &str) -> String {
        create_entry(
            conn,
            NewEntry {
                page_date: date.into(),
                text: text.into(),
                written_tz: "UTC".into(),
                written_offset_min: 0,
                session_id: "s-write".into(),
            },
        )
        .unwrap()
        .id
    }

    fn rows_of(conn: &Connection, id: &str) -> Vec<Row> {
        EntryActivity
            .describe(
                conn,
                &ItemRef {
                    module: MODULE_ID.into(),
                    entity: ITEM.into(),
                    id: id.into(),
                },
            )
            .unwrap()
    }

    /// Makes every update record look like it happened an hour after the Entry was written.
    fn an_hour_later(conn: &Connection) {
        conn.execute(
            "UPDATE change_log SET at = at + 3600000 WHERE op IN ('update', 'tick')",
            [],
        )
        .unwrap();
    }

    fn brief(rows: &[Row]) -> Vec<(&'static str, &str)> {
        rows.iter().map(|r| (r.kind, r.line.as_str())).collect()
    }

    #[test]
    fn a_reply_entry_reads_without_its_quote_and_link_syntax() {
        let mut conn = migrated();
        let text =
            "> [What next? \u{2014} Next, Tue 16 Dec](mnemora://ai?reflection=x)\n\nMy answer";
        let id = write(&mut conn, "2026-12-02", text);
        let row = rows_of(&conn, &id).remove(0);
        assert!(
            !row.title.contains("](") && !row.title.starts_with('>'),
            "{}",
            row.title
        );
        assert!(row.title.contains("What next?") && row.title.contains("My answer"));
        assert!(!row.excerpt.unwrap().contains("]("));
    }

    #[test]
    fn a_written_entry_names_its_page_and_words_and_starts_with_its_text() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-12-02", "one two three");
        let rows = rows_of(&conn, &id);
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(row.kind, "written");
        assert_eq!(row.line, "Written · Entry on Wed 2 Dec Page · 3 words");
        assert_eq!(row.excerpt.as_deref(), Some("one two three"));
        assert_eq!(row.date.as_deref(), Some("2026-12-02"));
        assert_eq!(row.title, "one two three");
        assert_eq!(row.status, Status::None);
        assert!(!row.existed && !row.backfilled);
    }

    #[test]
    fn a_long_start_is_cut_at_120_characters_with_an_ellipsis() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-12-02", &"lorem ipsum ".repeat(30));
        let rows = rows_of(&conn, &id);
        let excerpt = rows[0].excerpt.as_deref().unwrap();
        assert!(excerpt.chars().count() <= 120 && excerpt.ends_with('…'));
    }

    #[test]
    fn an_edit_reads_the_words_added_with_the_first_changed_passage() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-12-02", "one two three\nfour five");
        update_entry(
            &mut conn,
            &id,
            "one two three\nfour five six seven eight nine".into(),
            "s-edit",
        )
        .unwrap();
        an_hour_later(&conn);
        let rows = rows_of(&conn, &id);
        assert_eq!(
            brief(&rows),
            [
                ("written", "Written · Entry on Wed 2 Dec Page · 5 words"),
                ("edited", "+4 words")
            ]
        );
        assert_eq!(
            rows[1].excerpt.as_deref(),
            Some("four five six seven eight nine")
        );
        assert_eq!(
            rows[1].title,
            "one two three · four five six seven eight nine"
        );
    }

    #[test]
    fn removed_words_read_with_a_minus_and_an_even_edit_reads_edited() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-12-02", "one two three four");
        update_entry(&mut conn, &id, "one two".into(), "s-a").unwrap();
        update_entry(&mut conn, &id, "one 2".into(), "s-b").unwrap();
        an_hour_later(&conn);
        let lines: Vec<String> = rows_of(&conn, &id).into_iter().map(|r| r.line).collect();
        assert_eq!(&lines[1..], ["−2 words", "Edited"]);
    }

    #[test]
    fn a_typo_fix_within_ten_minutes_is_not_an_edit() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-12-02", "teh cat");
        update_entry(&mut conn, &id, "the cat".into(), "s-fix").unwrap();
        assert_eq!(rows_of(&conn, &id).len(), 1);
    }

    #[test]
    fn an_ai_change_within_ten_minutes_is_an_edit_so_it_can_be_undone() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-12-02", "teh cat");
        changelog::marked_by(Source::Ai, "run/c/q", || {
            update_entry(&mut conn, &id, "teh cat\nsecond line".into(), "s-ai").unwrap();
        });
        let rows = rows_of(&conn, &id);
        assert_eq!(rows.len(), 2);
        assert_eq!(brief(&rows)[1].0, "edited");
    }

    #[test]
    fn a_checklist_tick_is_a_plain_edit() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-12-02", "- [ ] milk\n- [ ] eggs");
        toggle_task_line(&mut conn, &id, 1).unwrap();
        let rows = rows_of(&conn, &id);
        assert_eq!(brief(&rows)[1], ("edited", "Edited"));
        assert_eq!(rows[1].excerpt.as_deref(), Some("- [x] eggs"));
    }

    #[test]
    fn moving_an_entry_names_both_pages() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-12-01", "hello");
        move_entry(&mut conn, &id, "2026-12-02").unwrap();
        let rows = rows_of(&conn, &id);
        assert_eq!(brief(&rows)[1], ("moved", "Page Tue 1 Dec → Wed 2 Dec"));
        assert_eq!(rows[1].date.as_deref(), Some("2026-12-02"));
    }

    #[test]
    fn a_deleted_entry_keeps_its_rows_marked_deleted_and_restore_is_a_row() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-12-02", "keep me");
        delete_entry(&mut conn, &id).unwrap();
        let rows = rows_of(&conn, &id);
        assert_eq!(brief(&rows)[1], ("deleted", "Deleted"));
        assert!(rows.iter().all(|r| r.status == Status::Deleted));
        assert_eq!(rows[1].title, "keep me");

        restore_entry(&mut conn, &id).unwrap();
        let rows = rows_of(&conn, &id);
        assert_eq!(brief(&rows)[2], ("restored", "Restored"));
        assert!(rows.iter().all(|r| r.status == Status::None));
    }

    #[test]
    fn a_back_filled_entry_already_existed_on_the_day_it_was_written() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-12-02", "old words");
        conn.execute(
            "UPDATE change_log SET backfilled = 1, existed_at = 1000",
            [],
        )
        .unwrap();
        let rows = rows_of(&conn, &id);
        assert_eq!(rows[0].line, "Already existed");
        assert_eq!((rows[0].existed, rows[0].at), (true, 1000));
    }

    #[test]
    fn the_item_of_an_entry_record_is_the_entry() {
        let mut conn = migrated();
        let id = write(&mut conn, "2026-12-02", "x");
        let record = changelog::read_when(&conn, None, 0, i64::MAX)
            .unwrap()
            .remove(0);
        let item = EntryActivity.item_of(&record).unwrap();
        assert_eq!(
            (item.module.as_str(), item.entity.as_str(), item.id),
            ("journal", "entry", id)
        );
    }
}
