//! Text helpers Activity describers share: previews, excerpts, the changed passage of an edit and
//! the way a date reads in a line.

use serde_json::Value;

/// Characters of a title or text shown as a preview.
pub const PREVIEW_CHARS: usize = 120;

/// Characters of an excerpt a row shows at most.
pub const EXCERPT_CHARS: usize = 120;

/// The first `chars` characters of `text`, its whitespace collapsed to single spaces.
pub fn preview(text: &str, chars: usize) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(chars)
        .collect()
}

/// The text a change record's snapshot holds under `key`, when it holds one.
pub fn text_of<'a>(snapshot: &'a Value, key: &str) -> Option<&'a str> {
    snapshot.get(key)?.as_str()
}

/// `text` with its whitespace collapsed, cut to at most `chars` characters (the ellipsis counts)
/// at a word boundary and ended with "…" when something was left out.
pub fn excerpt(text: &str, chars: usize) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= chars {
        return flat;
    }
    let kept: String = flat.chars().take(chars.saturating_sub(1)).collect();
    // Cut back to the last whole word, unless that leaves (almost) nothing.
    let cut = match kept.rfind(' ') {
        Some(at) if at > chars / 4 => &kept[..at],
        _ => kept.as_str(),
    };
    format!("{}…", cut.trim_end_matches([' ', ',', ';', ':', '.']))
}

/// How far before the first change a passage starts, in characters.
const LEAD_CHARS: usize = 40;

/// The first passage `new` changed from `old`: the first line that differs, shown from a little
/// before the first changed character. `None` when nothing was added or changed (a pure
/// deletion), or the changed text is blank.
pub fn changed_passage(old: &str, new: &str) -> Option<String> {
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();
    let shared = old_lines
        .iter()
        .zip(&new_lines)
        .take_while(|(a, b)| a == b)
        .count();
    // The tail the two share is not a change either.
    let tail = old_lines[shared..]
        .iter()
        .rev()
        .zip(new_lines[shared..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let changed = &new_lines[shared..new_lines.len() - tail];
    let (offset, line) = changed
        .iter()
        .enumerate()
        .find(|(_, l)| !l.trim().is_empty())?;
    let before = old_lines.get(shared + offset).copied().unwrap_or_default();
    let same: usize = line
        .chars()
        .zip(before.chars())
        .take_while(|(a, b)| a == b)
        .count();
    if same <= LEAD_CHARS {
        return Some(excerpt(line, EXCERPT_CHARS));
    }
    // Start a few words before the first changed character.
    let chars: Vec<char> = line.chars().collect();
    let mut start = same - LEAD_CHARS;
    while start < same && chars[start] != ' ' {
        start += 1;
    }
    let tail: String = chars[start..].iter().collect();
    Some(format!(
        "…{}",
        excerpt(tail.trim_start(), EXCERPT_CHARS.saturating_sub(1))
    ))
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// `Wed 2 Dec` for a `YYYY-MM-DD` date; anything else as it is.
pub fn day_text(date: &str) -> String {
    let Ok(day) = date.parse::<jiff::civil::Date>() else {
        return date.to_owned();
    };
    let weekday = usize::from(day.weekday().to_sunday_zero_offset().unsigned_abs());
    let month = usize::try_from(day.month()).unwrap_or(1);
    format!(
        "{} {} {}",
        WEEKDAYS[weekday % 7],
        day.day(),
        MONTHS[month.clamp(1, 12) - 1]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_text_is_only_flattened() {
        assert_eq!(excerpt("one\n\n  two   three", 120), "one two three");
    }

    #[test]
    fn a_long_text_is_cut_at_a_word_with_an_ellipsis_inside_the_limit() {
        let text = "alpha beta gamma delta ".repeat(20);
        let cut = excerpt(&text, 120);
        assert!(cut.chars().count() <= 120);
        assert!(cut.ends_with("delta…") || cut.ends_with("gamma…") || cut.ends_with("beta…"));
    }

    #[test]
    fn the_changed_passage_is_the_first_changed_line() {
        let old = "first\nsecond\nthird";
        let new = "first\nsecond, changed\nthird\nfourth";
        assert_eq!(
            changed_passage(old, new).as_deref(),
            Some("second, changed")
        );
    }

    #[test]
    fn a_deletion_has_no_passage() {
        assert_eq!(changed_passage("a\nb\nc", "a\nc"), None);
    }

    #[test]
    fn a_change_late_in_a_long_line_starts_before_it() {
        let lead = "word ".repeat(30);
        let old = format!("{lead}end");
        let new = format!("{lead}end and then some more");
        let passage = changed_passage(&old, &new).unwrap();
        assert!(passage.starts_with('…'));
        assert!(passage.contains("then some more"));
    }

    #[test]
    fn days_read_with_their_weekday() {
        assert_eq!(day_text("2026-12-02"), "Wed 2 Dec");
        assert_eq!(day_text("2026-12-01"), "Tue 1 Dec");
        assert_eq!(day_text("nonsense"), "nonsense");
    }
}
