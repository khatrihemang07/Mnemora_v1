//! Reads what the Model sent for a Reflection and checks it against the input it was given. A
//! reply is JSON (`{verdict, body, next, sources}`), possibly in a code fence or after a line of
//! talk, inside the Wrapper's envelope or as plain text. Nothing is kept that cites an id the
//! input did not hold. The error is worded for the Model: it is sent back once to try again.

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::Value;

use crate::reflections_next::NEXT_ITEMS;
use crate::reflections_proposal::Grounds;
use crate::types::{NextItem, NextKind, Source};

/// A reply that passed every check, before the carry-over rules stamp it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draft {
    /// One sentence.
    pub verdict: String,
    /// The paragraphs.
    pub body: String,
    /// The Next, as the Model gave it, at most [`NEXT_ITEMS`].
    pub next: Vec<NextItem>,
    /// What the verdict and body rest on, and what the Next is about, each once.
    pub sources: Vec<Source>,
}

/// Text or a list of paragraphs: Models send a body either way.
#[derive(Deserialize)]
#[serde(untagged)]
enum Text {
    One(String),
    Many(Vec<String>),
}

impl Text {
    fn join(self) -> String {
        match self {
            Self::One(text) => text,
            Self::Many(parts) => parts.join("\n\n"),
        }
    }
}

#[derive(Deserialize)]
struct RawNext {
    kind: String,
    line: String,
    #[serde(default)]
    source_id: Option<String>,
    /// Read loosely: a Proposal that is not good is dropped, the item stays.
    #[serde(default)]
    proposal: Option<Value>,
}

#[derive(Deserialize)]
struct Raw {
    verdict: Text,
    body: Text,
    #[serde(default)]
    next: Vec<RawNext>,
    #[serde(default)]
    sources: Vec<String>,
}

/// The JSON object in a reply: fenced or bare, with or without words around it.
fn object_in(reply: &str) -> Option<&str> {
    let start = reply.find('{')?;
    let end = reply.rfind('}')?;
    (end > start).then(|| &reply[start..=end])
}

/// Whether `text` holds more than one sentence: a full stop, `!` or `?` followed by more words.
fn is_many_sentences(text: &str) -> bool {
    let chars: Vec<char> = text.trim().chars().collect();
    chars.iter().enumerate().any(|(at, c)| {
        matches!(c, '.' | '!' | '?')
            && chars.get(at + 1).is_some_and(|n| n.is_whitespace())
            && chars[at + 1..].iter().any(|n| n.is_alphanumeric())
            // An abbreviation or a number ("1.") is not the end of a sentence.
            && at > 1
            && !chars[at - 1].is_ascii_digit()
    })
}

const NOT_JSON: &str = "Your reply was not one JSON object. Send only the JSON object with verdict, body, next and sources.";

/// Reads `reply`. `known` is every Entry and Task of the input, by id. `Err` is what to tell the
/// Model.
pub fn parse(
    reply: &str,
    known: &HashMap<String, Source>,
    grounds: &Grounds,
) -> Result<Draft, String> {
    let json = object_in(reply).ok_or_else(|| NOT_JSON.to_owned())?;
    let raw: Raw = serde_json::from_str(json).map_err(|e| {
        format!("Your reply was not the JSON asked for ({e}). Send an object with verdict (text), body (text), next (a list of kind, line, source_id) and sources (a list of ids).")
    })?;
    let verdict = raw
        .verdict
        .join()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if verdict.is_empty() {
        return Err(
            "The verdict is empty. Write one sentence that judges how the period went.".to_owned(),
        );
    }
    if is_many_sentences(&verdict) {
        return Err("The verdict must be one sentence. Put the rest in the body.".to_owned());
    }
    let body = raw.body.join().trim().to_owned();
    if body.is_empty() {
        return Err("The body is empty. Write two to four short paragraphs.".to_owned());
    }
    let mut sources: Vec<Source> = Vec::new();
    let mut cite = |id: &str| -> Result<(), String> {
        let source = known.get(id).ok_or_else(|| {
            format!("You cited {id}, which is not an Entry or Task in the input. Use only ids from the input, or none.")
        })?;
        if !sources.iter().any(|s| s.id == id) {
            sources.push(source.clone());
        }
        Ok(())
    };
    for id in &raw.sources {
        cite(id.trim())?;
    }
    let mut next = Vec::new();
    for item in raw.next {
        let kind: NextKind = serde_json::from_value(Value::String(item.kind.trim().to_lowercase()))
            .map_err(|_| {
                format!(
                    "A next item has the kind {:?}. Use one of intention, slipping, due, thread, wellbeing, question, win.",
                    item.kind
                )
            })?;
        let line = item.line.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            return Err("A next item has no line. Write the line the person reads.".to_owned());
        }
        let source_id = item
            .source_id
            .map(|s| s.trim().to_owned())
            // A small Model sometimes writes "null" as a word for no source.
            .filter(|s| {
                !s.is_empty() && !["null", "none", "n/a"].contains(&s.to_lowercase().as_str())
            });
        let mut module = None;
        if let Some(id) = &source_id {
            cite(id)?;
            module = known.get(id).map(|s| s.module.clone());
        }
        next.push(NextItem {
            key: String::new(),
            kind,
            line,
            source_id,
            source_module: module,
            since: None,
            proposal: item
                .proposal
                .as_ref()
                .and_then(|p| crate::reflections_proposal::read(p, known, grounds)),
            handled: None,
        });
    }
    next.truncate(NEXT_ITEMS);
    Ok(Draft {
        verdict,
        body,
        next,
        sources,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known() -> HashMap<String, Source> {
        ["e1", "t1"]
            .iter()
            .map(|id| {
                (
                    (*id).to_owned(),
                    Source {
                        id: (*id).to_owned(),
                        module: if id.starts_with('e') {
                            "journal"
                        } else {
                            "todo"
                        }
                        .to_owned(),
                        title: format!("title of {id}"),
                        date: None,
                    },
                )
            })
            .collect()
    }

    const GOOD: &str = r#"{"verdict":"A slow day that still moved.","body":"You wrote.\n\nYou finished.","next":[{"kind":"Intention","line":"Call the dentist","source_id":"e1"},{"kind":"win","line":"Keep walking","source_id":null}],"sources":["t1"]}"#;

    #[test]
    fn a_good_reply_is_read_with_its_sources_and_the_module_of_each_item() {
        let draft = parse(GOOD, &known(), &Grounds::default()).unwrap();
        assert_eq!(draft.verdict, "A slow day that still moved.");
        assert_eq!(draft.next[0].kind, NextKind::Intention);
        assert_eq!(draft.next[0].source_module.as_deref(), Some("journal"));
        assert_eq!(draft.next[1].source_id, None);
        let ids: Vec<&str> = draft.sources.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(
            ids,
            ["t1", "e1"],
            "listed sources, then what the Next is about"
        );
    }

    #[test]
    fn a_code_fence_or_a_line_of_talk_around_the_json_is_stripped() {
        let fenced = format!("Here you go:\n```json\n{GOOD}\n```\nHope it helps.");
        assert!(parse(&fenced, &known(), &Grounds::default()).is_ok());
        assert!(parse("no json at all", &known(), &Grounds::default()).is_err());
        assert!(parse("{ not json }", &known(), &Grounds::default()).is_err());
    }

    #[test]
    fn a_body_may_be_a_list_of_paragraphs() {
        let reply = r#"{"verdict":"Fine.","body":["One.","Two."],"next":[],"sources":[]}"#;
        assert_eq!(
            parse(reply, &known(), &Grounds::default()).unwrap().body,
            "One.\n\nTwo."
        );
    }

    #[test]
    fn an_id_the_input_did_not_hold_is_refused_whether_in_sources_or_in_the_next() {
        let in_sources = r#"{"verdict":"Fine.","body":"b","next":[],"sources":["nope"]}"#;
        assert!(
            parse(in_sources, &known(), &Grounds::default())
                .unwrap_err()
                .contains("nope")
        );
        let in_next = r#"{"verdict":"Fine.","body":"b","next":[{"kind":"due","line":"x","source_id":"made-up"}],"sources":[]}"#;
        assert!(
            parse(in_next, &known(), &Grounds::default())
                .unwrap_err()
                .contains("made-up")
        );
    }

    #[test]
    fn an_unknown_kind_an_empty_line_or_a_second_sentence_in_the_verdict_is_refused() {
        let kind =
            r#"{"verdict":"Fine.","body":"b","next":[{"kind":"todo","line":"x"}],"sources":[]}"#;
        assert!(
            parse(kind, &known(), &Grounds::default())
                .unwrap_err()
                .contains("kind")
        );
        let line =
            r#"{"verdict":"Fine.","body":"b","next":[{"kind":"win","line":"  "}],"sources":[]}"#;
        assert!(parse(line, &known(), &Grounds::default()).is_err());
        let two = r#"{"verdict":"A good day. You rested too.","body":"b","next":[],"sources":[]}"#;
        assert!(
            parse(two, &known(), &Grounds::default())
                .unwrap_err()
                .contains("one sentence")
        );
        let ok = r#"{"verdict":"A good day, 3.5 hours of focus, nothing else!","body":"b","next":[],"sources":[]}"#;
        assert!(
            parse(ok, &known(), &Grounds::default()).is_ok(),
            "a number's full stop is not a sentence end"
        );
    }

    #[test]
    fn at_most_seven_next_items_are_kept() {
        let items: Vec<String> = (0..10)
            .map(|n| format!(r#"{{"kind":"win","line":"win {n}"}}"#))
            .collect();
        let reply = format!(
            r#"{{"verdict":"Fine.","body":"b","next":[{}],"sources":[]}}"#,
            items.join(",")
        );
        assert_eq!(
            parse(&reply, &known(), &Grounds::default())
                .unwrap()
                .next
                .len(),
            NEXT_ITEMS
        );
    }

    #[test]
    fn the_word_null_or_none_for_a_source_is_no_source() {
        for word in ["null", "None", "", " NULL "] {
            let reply = format!(
                r#"{{"verdict":"Fine.","body":"b","next":[{{"kind":"win","line":"x","source_id":"{word}"}}],"sources":[]}}"#
            );
            assert_eq!(
                parse(&reply, &known(), &Grounds::default()).unwrap().next[0].source_id,
                None,
                "{word:?}"
            );
        }
    }

    #[test]
    fn a_proposal_is_kept_on_its_item_and_a_bad_one_is_dropped_without_failing_the_reply() {
        let reply = r#"{"verdict":"Fine.","body":"b","sources":[],"next":[
            {"kind":"slipping","line":"Parcel","source_id":"t1","proposal":{"kind":"done","task_id":"t1"}},
            {"kind":"due","line":"Rent","source_id":"t1","proposal":{"kind":"done","task_id":"made-up"}},
            {"kind":"win","line":"Walking","proposal":{"kind":"change_task","task_id":"t1","change":"reschedule","date":"2026-02-31"}},
            {"kind":"thread","line":"Dentist","proposal":[{"kind":"journal_prompt","text":"What holds you back?"},{"kind":"done","task_id":"t1"}]}
        ]}"#;
        let next = parse(reply, &known(), &Grounds::default()).unwrap().next;
        assert_eq!(
            next[0].proposal,
            Some(crate::types::Proposal::Done {
                task_id: "t1".into()
            })
        );
        assert_eq!(next[1].proposal, None, "an id from nowhere");
        assert_eq!(next[2].proposal, None, "a date that is not a day");
        assert!(
            matches!(
                next[3].proposal,
                Some(crate::types::Proposal::JournalPrompt { .. })
            ),
            "one Proposal per item: the first of a list"
        );
    }
}
