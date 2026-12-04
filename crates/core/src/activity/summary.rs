//! The one sentence of what was done, for the Home card.

use std::collections::BTreeMap;

use rusqlite::Connection;

use super::Activity;
use super::view::ActivityQuery;
use crate::error::AppResult;

/// What a Module and kind of row reads as in the sentence: a singular and a plural phrase with
/// `{}` for the count. Kinds not listed are left out of the sentence.
const PHRASES: &[(&str, &str, &str, &str)] = &[
    (
        "journal",
        "written",
        "{} Entry written",
        "{} Entries written",
    ),
    ("todo", "done", "{} Task done", "{} Tasks done"),
    ("todo", "created", "{} added", "{} added"),
    ("ai", "asked", "{} question asked", "{} questions asked"),
];

/// "Today so far: 2 Entries written, 5 Tasks done, 1 question asked." from the counts of a day's rows;
/// a gentle line when there is nothing to say.
pub fn sentence(counts: &BTreeMap<(String, &'static str), usize>) -> String {
    let parts: Vec<String> = PHRASES
        .iter()
        .filter_map(|(module, kind, one, many)| {
            let n = *counts.get(&((*module).to_owned(), *kind))?;
            (n > 0).then(|| if n == 1 { one } else { many }.replace("{}", &n.to_string()))
        })
        .collect();
    if parts.is_empty() {
        "Today so far: nothing yet.".to_owned()
    } else {
        format!("Today so far: {}.", parts.join(", "))
    }
}

/// The sentence for `today` (`YYYY-MM-DD`, the client's day in its `zone`): what the device
/// `this_device` can read of that day.
pub fn today_sentence(
    activity: &Activity,
    conn: &Connection,
    this_device: &str,
    zone: &str,
    today: &str,
) -> AppResult<String> {
    let day = Some(today.to_owned());
    let q = ActivityQuery {
        from: day.clone(),
        to: day,
        ..ActivityQuery::default()
    }
    .to_query(zone)?;
    let rows = activity.rows(conn, this_device, &q)?;
    Ok(sentence(&Activity::counts(&rows)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts(of: &[(&str, &'static str, usize)]) -> BTreeMap<(String, &'static str), usize> {
        of.iter()
            .map(|(m, k, n)| (((*m).to_owned(), *k), *n))
            .collect()
    }

    #[test]
    fn the_sentence_counts_what_was_done_in_a_fixed_order() {
        let sentence = sentence(&counts(&[
            ("ai", "asked", 1),
            ("todo", "done", 5),
            ("journal", "written", 2),
            ("todo", "reordered", 9),
        ]));
        assert_eq!(
            sentence,
            "Today so far: 2 Entries written, 5 Tasks done, 1 question asked."
        );
    }

    #[test]
    fn a_single_one_reads_in_the_singular_and_an_empty_day_gently() {
        assert_eq!(
            sentence(&counts(&[("todo", "created", 1)])),
            "Today so far: 1 added."
        );
        assert_eq!(sentence(&counts(&[])), "Today so far: nothing yet.");
    }
}
