//! Reflections: the AI's kept account of one finished Day, Week or Month, and the Next items the
//! person dismissed. One Reflection per period: its id comes from the kind and the start date, so
//! two devices that make the same period meet in one row, and the one made last wins. Nothing here
//! asks a Provider (the engine makes them).

use mnemora_core::error::AppResult;
use mnemora_core::local_time::{is_day, previous_day};

use crate::error::AiError;
use crate::reflections_store::{self as store, Did};
use crate::title::collapse;
use crate::types::{
    Handled, NewReflection, NextItem, NextKind, Reflection, ReflectionKind, ReflectionNext,
};

/// Longest verdict, in characters.
pub const VERDICT_CHARS: usize = 400;
/// Longest body, in characters.
pub const BODY_CHARS: usize = 8000;
/// Most Next items a Reflection keeps.
pub const NEXT_MAX: usize = 30;
/// Longest Next line, in characters.
pub const NEXT_LINE_CHARS: usize = 300;
/// Most Sources a Reflection keeps.
pub const SOURCES_MAX: usize = 200;
/// Characters of a line that count when an item with no source is keyed.
const KEY_LINE_CHARS: usize = 120;

/// The id of the Reflection of a period: the same on every device.
pub fn reflection_id(kind: ReflectionKind, start_date: &str) -> String {
    format!("reflection:{}:{start_date}", kind.as_str())
}

/// A key as it is stored and looked up: without the spaces a caller may have around it. `next_key`
/// makes keys that already are, so every command that takes one meets the same row.
pub fn normalise_key(key: &str) -> &str {
    key.trim()
}

/// What a dismissal of a Next item is keyed by. An item about an Entry or Task is its kind and that
/// id; any other is its kind and its line in lower case with only letters and digits, so a Reflection
/// made again that words it the same way meets the same dismissal.
pub fn next_key(item: &NextItem) -> String {
    let kind = item.kind.as_str();
    if let Some(source) = item.source_id.as_deref().filter(|s| !s.is_empty()) {
        return format!("{kind}:{source}");
    }
    let line: String = item
        .line
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(KEY_LINE_CHARS)
        .collect();
    // The cut can end on a space; `act` and `undo` trim the key they get, so it never has one.
    format!("{kind}:~{}", line.trim_end())
}

/// The id a dismissal of `key` has in the change log: derived, so two devices that dismiss the same
/// item meet in one row, and not the key itself, which may hold the person's words.
pub fn dismissal_id(key: &str) -> String {
    let fnv = |seed: u64| {
        key.bytes().fold(seed, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    };
    format!(
        "dismissed:{:016x}{:016x}",
        fnv(0xcbf2_9ce4_8422_2325),
        fnv(0x8422_2325_cbf2_9ce4)
    )
}

/// Checks a Reflection and puts it in the shape that is kept: text collapsed or trimmed, every Next
/// item keyed, repeats of a key dropped. What a person reads is never cut, only refused.
pub fn validate(new: &NewReflection) -> Result<NewReflection, AiError> {
    let mut new = new.clone();
    if !is_day(&new.start_date) || !is_day(&new.end_date) || new.end_date < new.start_date {
        return Err(AiError::Validation("A Reflection needs a real period."));
    }
    new.verdict = collapse(&new.verdict);
    if new.verdict.is_empty() || new.verdict.chars().count() > VERDICT_CHARS {
        return Err(AiError::Validation(
            "A Reflection needs a verdict of one sentence.",
        ));
    }
    let trimmed = new.body.trim().to_owned();
    new.body = trimmed;
    if new.body.is_empty() || new.body.chars().count() > BODY_CHARS {
        return Err(AiError::Validation(
            "A Reflection needs a body that is not too long.",
        ));
    }
    new.provider_name = collapse(&new.provider_name);
    new.model = collapse(&new.model);
    if new.provider_name.is_empty() || new.model.is_empty() {
        return Err(AiError::Validation(
            "A Reflection says which Provider and Model made it.",
        ));
    }
    if new.sources.len() > SOURCES_MAX {
        return Err(AiError::Validation("A Reflection has too many Sources."));
    }
    let mut seen = std::collections::HashSet::new();
    let mut items = Vec::new();
    for mut item in std::mem::take(&mut new.next) {
        item.line = collapse(&item.line);
        if item.line.is_empty() || item.line.chars().count() > NEXT_LINE_CHARS {
            return Err(AiError::Validation("A Next item needs a short line."));
        }
        item.source_id = item.source_id.filter(|s| !s.is_empty());
        item.source_module = item.source_module.filter(|_| item.source_id.is_some());
        item.proposal = item.proposal.filter(crate::reflections_proposal::sound);
        item.handled = None;
        item.key = next_key(&item);
        if seen.insert(item.key.clone()) {
            items.push(item);
        }
    }
    if items.len() > NEXT_MAX {
        return Err(AiError::Validation("A Reflection has too many Next items."));
    }
    new.next = items;
    Ok(new)
}

/// Keeps a Reflection, replacing the one of its period when this was made later. Made at the same
/// instant, the one with the greater body wins, so every device chooses alike. Returns whether
/// what is kept changed.
pub fn upsert(conn: &rusqlite::Connection, new: &NewReflection, now: i64) -> AppResult<bool> {
    let new = validate(new)?;
    let id = reflection_id(new.kind, &new.start_date);
    let Some(kept) = store::get(conn, new.kind, &new.start_date)? else {
        store::insert(conn, &id, &new, now)?;
        return Ok(true);
    };
    let wins = (new.made_at, &new.body) > (kept.made_at, &kept.body);
    if wins {
        store::replace(conn, &id, &new, now)?;
    }
    Ok(wins)
}

/// The Reflection of a period, if one is kept.
pub fn get(
    conn: &rusqlite::Connection,
    kind: ReflectionKind,
    start_date: &str,
) -> AppResult<Option<Reflection>> {
    store::get(conn, kind, start_date)
}

/// The Reflection of a period, if one is kept, with what was done with its Next items.
pub fn get_handled(
    conn: &rusqlite::Connection,
    kind: ReflectionKind,
    start_date: &str,
) -> AppResult<Option<Reflection>> {
    store::get(conn, kind, start_date)?
        .map(|r| with_handled(conn, r))
        .transpose()
}

/// The newest Day Reflection that starts before `date`.
pub fn latest_day_before(conn: &rusqlite::Connection, date: &str) -> AppResult<Option<Reflection>> {
    store::latest_before(conn, ReflectionKind::Day, date)
}

/// Dismisses a Next item by its key, on the day `today`. Dismissing again moves the day.
pub fn dismiss(conn: &rusqlite::Connection, key: &str, today: &str, now: i64) -> AppResult<()> {
    let key = normalise_key(key);
    if key.is_empty() || key.chars().count() > NEXT_LINE_CHARS + 40 || !is_day(today) {
        return Err(AiError::Validation("There is nothing to dismiss.").into());
    }
    store::put_dismissal(conn, &dismissal_id(key), key, today, now)
}

/// Takes a dismissal or a handling back, so the item shows again. A key never dismissed or
/// handled is not found.
pub fn undismiss(conn: &rusqlite::Connection, key: &str, now: i64) -> AppResult<()> {
    let id = dismissal_id(normalise_key(key));
    match store::dismissal(conn, &id)? {
        Some(d) if !d.taken_back => store::take_back(conn, &id, now),
        _ => Err(AiError::NotFound.into()),
    }
}

/// Records that the person did `action` with the item `key` on `today`: it counts as dismissed
/// for the carry-over and shows what was done. Handling again replaces what was done.
pub fn handle(
    conn: &rusqlite::Connection,
    key: &str,
    today: &str,
    did: Did<'_>,
    now: i64,
) -> AppResult<()> {
    let key = normalise_key(key);
    let fine = |t: &str| !t.trim().is_empty() && t.chars().count() <= 200;
    if key.is_empty()
        || key.chars().count() > NEXT_LINE_CHARS + 40
        || !is_day(today)
        || did.targets.len() > MAX_TARGETS
        || did.targets.iter().any(|t| !fine(&t.id))
        || did.detail.is_some_and(|d| d.chars().count() > 80)
    {
        return Err(AiError::Validation("There is nothing to mark as handled.").into());
    }
    let did = Did {
        detail: did.detail.map(str::trim).filter(|d| !d.is_empty()),
        ..did
    };
    store::put_handled(conn, &dismissal_id(key), key, today, now, &did)
}

/// What was done with the item `key` and still stands, when something was.
pub fn handled_of(conn: &rusqlite::Connection, key: &str) -> AppResult<Option<Handled>> {
    Ok(store::standing(conn)?
        .remove(&dismissal_id(normalise_key(key)))
        .and_then(|s| s.handled))
}

/// Every handled item that stands, by key.
pub fn handled_keys(conn: &rusqlite::Connection) -> AppResult<Vec<(String, Handled)>> {
    store::handled_keys(conn)
}

/// The most Tasks one handling can point at (a split makes three).
const MAX_TARGETS: usize = 10;

/// Whether the person dismissed the item with this key.
pub fn is_dismissed(conn: &rusqlite::Connection, key: &str) -> AppResult<bool> {
    store::is_dismissed(conn, &dismissal_id(key))
}

/// Whether a dismissal made on `dismissed_on` hides `item` in a Reflection that ends on `end`.
/// An Intention, thread, question, wellbeing note or win is handled once the person says so, and
/// stays hidden. A Slipping or Due item is only put aside for the Next it was dismissed from
/// (the day after the period): the Next of a later day may show it again.
pub fn hides(item: &NextItem, dismissed_on: &str, end: &str) -> bool {
    match item.kind {
        NextKind::Slipping | NextKind::Due => dismissed_on > end,
        _ => true,
    }
}

/// The dismissal or handling that applies to `item` of a Reflection that ends on `end`.
fn standing_of<'a>(
    item: &NextItem,
    standing: &'a std::collections::HashMap<String, store::Standing>,
    end: &str,
) -> Option<&'a store::Standing> {
    standing
        .get(&dismissal_id(&next_key(item)))
        .filter(|s| hides(item, &s.day, end))
}

/// A Reflection's Next items without the ones dismissed or handled, in the order the Reflection
/// gave them: what carries over to the next Reflection.
pub fn next_open(conn: &rusqlite::Connection, reflection: &Reflection) -> AppResult<Vec<NextItem>> {
    let standing = store::standing(conn)?;
    Ok(reflection
        .next
        .iter()
        .filter(|item| standing_of(item, &standing, &reflection.end_date).is_none())
        .cloned()
        .collect())
}

/// What the person sees of a Reflection's Next: the items not dismissed, each with what was done
/// with it when it was handled (a handled item stays, so it can say so).
pub fn next_shown(
    conn: &rusqlite::Connection,
    reflection: &Reflection,
) -> AppResult<Vec<NextItem>> {
    let standing = store::standing(conn)?;
    Ok(reflection
        .next
        .iter()
        .filter_map(
            |item| match standing_of(item, &standing, &reflection.end_date) {
                None => Some(item.clone()),
                Some(s) => s.handled.clone().map(|handled| NextItem {
                    handled: Some(handled),
                    ..item.clone()
                }),
            },
        )
        .collect())
}

/// The Reflection of a period as the person sees it: its Next items without the dismissed ones,
/// each with what was done with it when it was handled (the same as [`next_shown`]).
pub fn with_handled(
    conn: &rusqlite::Connection,
    mut reflection: Reflection,
) -> AppResult<Reflection> {
    let standing = store::standing(conn)?;
    let end = reflection.end_date.clone();
    reflection.next = reflection
        .next
        .into_iter()
        .filter_map(|item| match standing_of(&item, &standing, &end) {
            None => Some(NextItem {
                handled: None,
                ..item
            }),
            Some(s) => s.handled.clone().map(|handled| NextItem {
                handled: Some(handled),
                ..item
            }),
        })
        .collect();
    Ok(reflection)
}

/// The open Next of the newest Day Reflection before `today`; `current` says it is yesterday's.
pub fn latest_next(conn: &rusqlite::Connection, today: &str) -> AppResult<Option<ReflectionNext>> {
    if !is_day(today) {
        return Err(AiError::Validation("Today is not a real date.").into());
    }
    let Some(day) = latest_day_before(conn, today)? else {
        return Ok(None);
    };
    Ok(Some(ReflectionNext {
        items: next_shown(conn, &day)?,
        current: previous_day(today).as_deref() == Some(day.start_date.as_str()),
        date: day.start_date,
        reflection_id: day.id,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(line: &str) -> NextItem {
        NextItem {
            key: String::new(),
            kind: NextKind::Wellbeing,
            line: line.to_owned(),
            source_id: None,
            source_module: None,
            since: None,
            proposal: None,
            handled: None,
        }
    }

    #[test]
    fn a_line_cut_at_a_space_gives_a_key_that_is_already_normalised() {
        let line = format!(
            "{} and then some more words",
            "a".repeat(KEY_LINE_CHARS - 1)
        );
        let key = next_key(&item(&line));
        assert!(!key.ends_with(' '));
        assert_eq!(normalise_key(&key), key);
        assert_eq!(
            key,
            format!("wellbeing:~{}", "a".repeat(KEY_LINE_CHARS - 1))
        );
    }

    #[test]
    fn normalising_drops_the_spaces_around_a_key() {
        assert_eq!(
            normalise_key(
                "  due:~a b 
"
            ),
            "due:~a b"
        );
    }
}
