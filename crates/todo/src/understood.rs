//! What the parser understood in a Task's title, as stored in `Task.understood`: a Rust port of
//! `understood.ts` and the word marking of `mark-words.ts`, for the Todo widget's Task sheet.
//! Text must never reach a log line.

use serde::{Deserialize, Serialize};

use crate::markdown::Inline;
use crate::recurrence::RepeatRule;
use crate::widget_text::{TimeFormat, meaning_text};

/// One recognised word in the record stored with a Task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Understood {
    /// The words as typed.
    pub word: String,
    /// `date`, `time`, `repeat`, `prio` or `list`.
    pub kind: String,
    /// What they set.
    pub value: String,
}

/// The fields of a Task an understood word can have set.
#[derive(Debug, Clone)]
pub struct Held<'a> {
    /// Due date.
    pub due_date: Option<&'a str>,
    /// Due time.
    pub due_time: Option<&'a str>,
    /// The Repeat.
    pub repeat: Option<RepeatRule>,
    /// 1 to 4.
    pub priority: u32,
    /// The List.
    pub list_id: Option<&'a str>,
}

/// The stored record; anything unreadable is no record.
pub fn parse_record(json: Option<&str>) -> Vec<Understood> {
    json.and_then(|j| serde_json::from_str::<Vec<serde_json::Value>>(j).ok())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| serde_json::from_value::<Understood>(v).ok())
        .filter(|u| {
            matches!(
                u.kind.as_str(),
                "date" | "time" | "repeat" | "prio" | "list"
            )
        })
        .collect()
}

/// Whether two Repeats are the same rule: only weekly ones keep their days.
fn same_repeat(a: Option<&RepeatRule>, b: Option<&RepeatRule>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            a.freq == b.freq
                && a.every == b.every
                && a.mode == b.mode
                && (a.freq != "week" || a.days.unwrap_or(0) == b.days.unwrap_or(0))
        }
        _ => false,
    }
}

/// The drift rule: a word is still understood while the field it set still has its value.
pub fn still_holds(u: &Understood, fields: &Held<'_>) -> bool {
    let value = u.value.as_str();
    match u.kind.as_str() {
        "date" => fields.due_date == Some(value),
        "time" => fields.due_time == Some(value),
        "prio" => fields.priority.to_string() == value,
        "list" => fields.list_id == Some(value),
        "repeat" => same_repeat(
            serde_json::from_str::<RepeatRule>(value).ok().as_ref(),
            fields.repeat.as_ref(),
        ),
        _ => false,
    }
}

/// A word to underline and what its tooltip says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    word: String,
    note: String,
}

/// The marks for a title: each word still understood, with `Understood as …`. Words that share
/// their text share one mark.
pub fn title_marks(
    record: Option<&str>,
    fields: &Held<'_>,
    today: &str,
    format: TimeFormat,
    list_name: impl Fn(&str) -> Option<String>,
) -> Vec<Mark> {
    let mut words: Vec<(String, Vec<String>)> = Vec::new();
    for u in parse_record(record) {
        if !still_holds(&u, fields) {
            continue;
        }
        let meaning = if u.kind == "list" {
            list_name(&u.value).unwrap_or_else(|| "a List that is gone".to_owned())
        } else {
            meaning_text(&u.kind, &u.value, today, format)
        };
        let word = u.word.to_lowercase();
        match words.iter_mut().find(|(w, _)| *w == word) {
            Some((_, meanings)) => meanings.push(meaning),
            None => words.push((word, vec![meaning])),
        }
    }
    words
        .into_iter()
        .map(|(word, meanings)| Mark {
            word,
            note: format!("Understood as {}", meanings.join(" · ")),
        })
        .collect()
}

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Where `word` (lower case) last occurs in `text` as a whole word, case ignored.
fn last_whole(text: &[char], word: &[char]) -> Option<usize> {
    let end = text.len().checked_sub(word.len())?;
    (0..=end).rev().find(|&at| {
        let same = text
            .get(at..at + word.len())
            .is_some_and(|part| part.iter().map(|&c| lower(c)).eq(word.iter().copied()));
        let before = at.checked_sub(1).and_then(|p| text.get(p)).copied();
        let after = text.get(at + word.len()).copied();
        let starts = !before.is_some_and(is_word)
            || !word.first().copied().is_some_and(is_word)
            || word.first() == Some(&'#');
        let ends = !after.is_some_and(is_word) || !word.last().copied().is_some_and(is_word);
        same && starts && ends
    })
}

/// The text of every text node, in reading order.
fn texts(nodes: &[Inline], out: &mut Vec<Vec<char>>) {
    for node in nodes {
        match node {
            Inline::Text { s, .. } => out.push(s.chars().collect()),
            Inline::Strong { c }
            | Inline::Em { c }
            | Inline::Del { c }
            | Inline::Mark { c }
            | Inline::Link { c, .. } => texts(c, out),
            Inline::Code { .. } => {}
        }
    }
}

/// A marked stretch of one text node: start and end in characters, and its note.
type Range = (usize, usize, String);

fn apply(nodes: Vec<Inline>, ranges: &[Vec<Range>], next: &mut usize) -> Vec<Inline> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Inline::Text { s, note } => {
                let mine = ranges.get(*next).map(Vec::as_slice).unwrap_or_default();
                *next += 1;
                if mine.is_empty() {
                    out.push(Inline::Text { s, note });
                    continue;
                }
                let chars: Vec<char> = s.chars().collect();
                let piece = |from: usize, to: usize, note: Option<String>| Inline::Text {
                    s: chars.get(from..to).unwrap_or_default().iter().collect(),
                    note,
                };
                let mut at = 0;
                for (start, end, note) in mine {
                    if *start > at {
                        out.push(piece(at, *start, None));
                    }
                    out.push(piece(*start, *end, Some(note.clone())));
                    at = *end;
                }
                if at < chars.len() {
                    out.push(piece(at, chars.len(), None));
                }
            }
            Inline::Strong { c } => out.push(Inline::Strong {
                c: apply(c, ranges, next),
            }),
            Inline::Em { c } => out.push(Inline::Em {
                c: apply(c, ranges, next),
            }),
            Inline::Del { c } => out.push(Inline::Del {
                c: apply(c, ranges, next),
            }),
            Inline::Mark { c } => out.push(Inline::Mark {
                c: apply(c, ranges, next),
            }),
            Inline::Link { href, c } => out.push(Inline::Link {
                href,
                c: apply(c, ranges, next),
            }),
            code @ Inline::Code { .. } => out.push(code),
        }
    }
    out
}

/// A title's inline nodes with each mark's last whole-word occurrence cut out and noted.
pub fn mark_title(nodes: Vec<Inline>, marks: &[Mark]) -> Vec<Inline> {
    let mut all = Vec::new();
    texts(&nodes, &mut all);
    let mut ranges: Vec<Vec<Range>> = vec![Vec::new(); all.len()];
    for mark in marks {
        let word: Vec<char> = mark.word.chars().map(lower).collect();
        if word.is_empty() {
            continue;
        }
        let found = all
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, text)| Some((i, last_whole(text, &word)?)));
        let Some((i, start)) = found else { continue };
        let end = start + word.len();
        let Some(mine) = ranges.get_mut(i) else {
            continue;
        };
        if !mine.iter().any(|(s, e, _)| start < *e && end > *s) {
            mine.push((start, end, mark.note.clone()));
            mine.sort_by_key(|r| r.0);
        }
    }
    apply(nodes, &ranges, &mut 0)
}

/// The record after an edit of the title: the old words still in it and still holding, plus what
/// the edit's new words meant. A kind the new words set replaces the old words of that kind.
pub fn merge_record(
    old: Vec<Understood>,
    fresh: Vec<Understood>,
    title: &str,
    fields: &Held<'_>,
) -> Vec<Understood> {
    let low = title.to_lowercase();
    let mut kept: Vec<Understood> = old
        .into_iter()
        .filter(|u| {
            !fresh.iter().any(|f| f.kind == u.kind)
                && low.contains(&u.word.to_lowercase())
                && still_holds(u, fields)
        })
        .collect();
    kept.extend(fresh);
    kept
}

/// The record to store, or none when nothing was understood.
pub fn serialize_record(entries: &[Understood]) -> Option<String> {
    if entries.is_empty() {
        None
    } else {
        serde_json::to_string(entries).ok()
    }
}
