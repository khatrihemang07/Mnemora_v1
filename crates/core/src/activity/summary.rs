//! The one sentence of what was done, for the Home card.

use std::collections::BTreeMap;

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
    ("todo", "created", "{} Task added", "{} Tasks added"),
    ("ai", "asked", "{} question asked", "{} questions asked"),
];

/// "Today: 2 Entries written, 5 Tasks done, 1 question asked." from the counts of a day's rows;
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
        "Nothing yet today.".to_owned()
    } else {
        format!("Today: {}.", parts.join(", "))
    }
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
            "Today: 2 Entries written, 5 Tasks done, 1 question asked."
        );
    }

    #[test]
    fn a_single_one_reads_in_the_singular_and_an_empty_day_gently() {
        assert_eq!(
            sentence(&counts(&[("todo", "created", 1)])),
            "Today: 1 Task added."
        );
        assert_eq!(sentence(&counts(&[])), "Nothing yet today.");
    }
}
