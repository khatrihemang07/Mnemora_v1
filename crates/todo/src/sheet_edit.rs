//! The Task sheet's Edit task view and Notes card, as the app does them: title and notes saved
//! together by one Save (the title read like Quick edit, only its new words), and a Checklist item
//! ticked in place. A port of `TaskSheetBody.svelte`, `CaptureBox.svelte`'s edit save and
//! `capture.ts`. Task text must never reach a log line.

use std::collections::HashMap;

use mnemora_core::error::AppResult;
use mnemora_core::settings;
use mnemora_core::util::new_id;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::capture::{QuickEdit, parse_text, quick_edit};
use crate::error::TodoError;
use crate::list_service::create_list;
use crate::parse::{ParseRequest, ParseSpan, Parsed, TextRange};
use crate::quick_add::{Base, Hand, Marked, marked, resolve_fields, title_limit};
use crate::repeat::rule_of;
use crate::task::{Task, validate_notes, validate_title};
use crate::task_service::{task, update_task};
use crate::understood::{Held, Understood, merge_record, parse_record, serialize_record};
use crate::when::LocalNow;
use crate::widget_text::{TimeFormat, WeekStart};

/// What the Edit task view holds: the text as typed, the text it started from, and the decisions
/// made about words in the title.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Draft {
    /// The title field.
    pub title: String,
    /// The notes field.
    pub notes: String,
    /// The title when the view opened: a field left as it was is not written.
    pub base_title: String,
    /// The notes when the view opened.
    pub base_notes: String,
    /// Keys of words kept as text.
    #[serde(default)]
    pub ignored: Vec<String>,
    /// Per kind, the key of the word chosen over the last one.
    #[serde(default)]
    pub prefer: HashMap<String, String>,
}

/// The draft as the view shows it: whether Save is offered, and the words read in the title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EditReading {
    /// The title or the notes differ from what the view opened with: leaving asks.
    pub dirty: bool,
    /// Save is offered.
    pub savable: bool,
    /// `Title limit: 510 / 500` while the title is too long, else null.
    pub title_limit: Option<String>,
    /// The new words that are understood.
    pub spans: Vec<Marked>,
    /// The words that lost ("use instead").
    pub alternatives: Vec<Marked>,
    /// The words kept as text.
    pub ignored: Vec<Marked>,
}

/// A title is one line: a line break that got in becomes a space.
fn single_line(text: &str) -> String {
    text.replace("\r\n", " ").replace(['\r', '\n'], " ")
}

/// The stretches of the edited title that are the old title's words, untouched, in UTF-16 units:
/// they are not read again. Port of `unchangedRanges`.
pub fn unchanged_ranges(old: &str, new: &str) -> Vec<TextRange> {
    let old: Vec<u16> = old.encode_utf16().collect();
    let new: Vec<u16> = new.encode_utf16().collect();
    let space = |u: Option<&u16>| {
        u.and_then(|&u| char::from_u32(u32::from(u)))
            .is_some_and(char::is_whitespace)
    };
    let word_end = |t: &[u16], i: usize| i == t.len() || space(t.get(i));
    let word_start = |t: &[u16], i: usize| i == 0 || space(t.get(i - 1));
    let max = old.len().min(new.len());
    let mut prefix = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    while prefix > 0 && !(word_end(&old, prefix) && word_end(&new, prefix)) {
        prefix -= 1;
    }
    let mut suffix = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(max - prefix)
        .take_while(|(a, b)| a == b)
        .count();
    while suffix > 0
        && !(word_start(&old, old.len() - suffix) && word_start(&new, new.len() - suffix))
    {
        suffix -= 1;
    }
    let range = |start: usize, end: usize| TextRange {
        start: u32::try_from(start).unwrap_or(u32::MAX),
        end: u32::try_from(end).unwrap_or(u32::MAX),
    };
    let mut out = Vec::new();
    if prefix > 0 {
        out.push(range(0, prefix));
    }
    if suffix > 0 {
        out.push(range(new.len() - suffix, new.len()));
    }
    out
}

/// Where the character between the brackets of a Checklist line is: port of `TASK_LINE`.
fn box_at(line: &str) -> Option<usize> {
    let b = line.as_bytes();
    let skip = |mut i: usize, keep: &[u8]| {
        while b.get(i).is_some_and(|c| keep.contains(c)) {
            i += 1;
        }
        i
    };
    let mut i = skip(0, b" \t>");
    if matches!(b.get(i), Some(b'-' | b'*' | b'+')) {
        i += 1;
    } else {
        let digits = skip(i, b"0123456789");
        if digits == i || !matches!(b.get(digits), Some(b'.' | b')')) {
            return None;
        }
        i = digits + 1;
    }
    let open = skip(i, b" \t");
    let item = open > i
        && b.get(open) == Some(&b'[')
        && matches!(b.get(open + 1), Some(b' ' | b'x' | b'X'))
        && b.get(open + 2) == Some(&b']')
        && matches!(b.get(open + 3), None | Some(b' ' | b'\t' | b'\r'));
    item.then_some(open + 1)
}

/// The notes with the box on the 0-based `line` flipped, or none when it is not a Checklist item.
pub fn toggle_line(notes: &str, line: usize) -> Option<String> {
    let mut lines: Vec<String> = notes.split('\n').map(str::to_owned).collect();
    let text = lines.get_mut(line)?;
    let at = box_at(text)?;
    let flipped = if text.as_bytes().get(at) == Some(&b' ') {
        "x"
    } else {
        " "
    };
    text.replace_range(at..=at, flipped);
    Some(lines.join("\n"))
}

fn base_of(task: &Task) -> AppResult<Base> {
    Ok(Base {
        list_id: task.list_id.clone(),
        date: task.due_date.clone(),
        time: task.due_time.clone(),
        repeat: rule_of(task)?.map(crate::recurrence::Rule::to_wire),
        priority: task.priority,
    })
}

/// Reads the new words of `typed`, the edited title of `old`.
fn read_title(
    conn: &Connection,
    old: &Task,
    typed: &str,
    draft: &Draft,
    local: &LocalNow,
) -> AppResult<Option<Parsed>> {
    local.check()?;
    let parse_dates = settings::stored(conn, "todo", "parse_dates")?.and_then(|v| v.as_bool());
    if parse_dates == Some(false) || typed.trim().is_empty() {
        return Ok(None);
    }
    parse_text(
        conn,
        &ParseRequest {
            text: typed.to_owned(),
            ignored: draft.ignored.clone(),
            prefer: draft.prefer.clone(),
            frozen: unchanged_ranges(&old.title, typed),
            today: local.today.clone(),
            now: local.now.clone(),
            week_start: WeekStart::read(conn)?.as_str().to_owned(),
        },
    )
    .map(Some)
}

/// What the Edit task view shows for the draft so far. Writes nothing.
pub fn read_edit(
    conn: &Connection,
    id: &str,
    draft: &Draft,
    local: &LocalNow,
) -> AppResult<EditReading> {
    let stored = task(conn, id)?;
    let title = single_line(&draft.title);
    let parsed = read_title(conn, &stored, &title, draft, local)?;
    let format = TimeFormat::read(conn)?;
    let chip = |s: &ParseSpan, reason: Option<&str>| marked(s, reason, &local.today, format);
    let dirty = title != draft.base_title || draft.notes != draft.base_notes;
    let limit = title_limit(&title);
    let savable = dirty && !title.trim().is_empty() && limit.is_none();
    let (spans, alternatives, ignored) = parsed.map_or_else(Default::default, |p| {
        (
            p.spans.iter().map(|s| chip(s, None)).collect(),
            p.alternatives
                .iter()
                .map(|a| chip(&a.span, Some(&a.reason)))
                .collect(),
            p.ignored.iter().map(|s| chip(s, None)).collect(),
        )
    });
    Ok(EditReading {
        dirty,
        savable,
        title_limit: limit,
        spans,
        alternatives,
        ignored,
    })
}

/// Saves the Edit task view: the notes first (one record of the editing session `session_id`),
/// then the title as a Quick edit, so its recognised words set fields. Only what differs from what
/// the view opened with is written, so a field changed elsewhere meanwhile and left alone here
/// keeps that change.
pub fn save_edit(
    conn: &mut Connection,
    id: &str,
    draft: &Draft,
    session_id: &str,
    local: &LocalNow,
) -> AppResult<()> {
    let title = single_line(&draft.title);
    let title_changed = title != draft.base_title;
    let notes_changed = draft.notes != draft.base_notes;
    if !title_changed && !notes_changed {
        return Ok(());
    }
    // Refused before anything is written: the app offers no Save for such a title.
    validate_title(&title)?;
    validate_notes(&draft.notes)?;
    if notes_changed {
        let stored = task(conn, id)?;
        update_task(conn, id, &stored.title, &draft.notes, session_id)?;
    }
    let old = task(conn, id)?;
    if title_changed && title != old.title {
        save_title(conn, &old, &title, draft, local)?;
    }
    Ok(())
}

fn save_title(
    conn: &mut Connection,
    old: &Task,
    typed: &str,
    draft: &Draft,
    local: &LocalNow,
) -> AppResult<()> {
    let parsed = read_title(conn, old, typed, draft, local)?;
    let base = base_of(old)?;
    let fields = resolve_fields(parsed.as_ref(), &Hand::default(), &base);
    let title = validate_title(typed)?.to_owned();
    let list_id = match &fields.new_list {
        Some(name) => Some(create_list(conn, name)?.id),
        None => fields.list_id.clone(),
    };
    let fresh: Vec<Understood> = parsed
        .as_ref()
        .map_or(&[][..], |p| p.spans.as_slice())
        .iter()
        .filter_map(|s| {
            Some(Understood {
                word: s.word.clone(),
                kind: s.kind.clone(),
                value: if s.kind == "list" {
                    list_id.clone()?
                } else {
                    s.value.clone()
                },
            })
        })
        .collect();
    let after = Held {
        due_date: fields.date.as_deref(),
        due_time: fields.time.as_deref(),
        repeat: fields.repeat.clone(),
        priority: fields.priority,
        list_id: list_id.as_deref(),
    };
    let record = merge_record(
        parse_record(old.understood.as_deref()),
        fresh,
        &title,
        &after,
    );
    let edit = QuickEdit {
        title,
        understood: serialize_record(&record),
        due_date: fields.date.clone(),
        due_time: fields.time.clone(),
        repeat: fields.repeat.clone(),
        priority: fields.priority,
        list_id,
    };
    let unchanged = edit.title == old.title
        && edit.understood == old.understood
        && edit.due_date == base.date
        && edit.due_time == base.time
        && edit.repeat == base.repeat
        && edit.priority == base.priority
        && edit.list_id == base.list_id;
    if !unchanged {
        quick_edit(conn, &old.id, &edit, local, false)?;
    }
    Ok(())
}

/// Sets the Checklist item on `line` of the notes to `checked`, saved as the sheet saves notes.
/// False, with nothing written, when the notes are no longer the ones the sheet drew
/// (`base_notes`): the line may name another item by now.
pub fn tick_step(
    conn: &mut Connection,
    id: &str,
    line: usize,
    checked: bool,
    base_notes: &str,
    session_id: Option<&str>,
) -> AppResult<bool> {
    let stored = task(conn, id)?;
    if stored.notes != base_notes {
        return Ok(false);
    }
    let not_an_item = TodoError::Validation("That line is not a checklist item");
    let flipped = toggle_line(&stored.notes, line).ok_or(not_an_item)?;
    let now_ticked = stored
        .notes
        .split('\n')
        .nth(line)
        .and_then(|l| box_at(l).map(|at| l.as_bytes().get(at) != Some(&b' ')))
        == Some(true);
    if now_ticked != checked {
        let session = session_id.map_or_else(new_id, str::to_owned);
        update_task(conn, id, &stored.title, &flipped, &session)?;
    }
    Ok(true)
}
