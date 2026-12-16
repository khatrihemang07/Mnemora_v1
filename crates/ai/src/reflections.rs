//! Reflections: the AI's kept account of one finished Day, Week or Month, and the Next items the
//! person dismissed. One Reflection per period: its id comes from the kind and the start date, so
//! two devices that make the same period meet in one row, and the one made last wins. Nothing here
//! asks a Provider (the engine makes them).

use mnemora_core::error::AppResult;
use mnemora_core::local_time::{is_day, previous_day};

use crate::error::AiError;
use crate::reflections_store as store;
use crate::title::collapse;
use crate::types::{
    NewReflection, NextItem, NextKind, Reflection, ReflectionKind, ReflectionNext, ReflectionPage,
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
/// The most Reflections a page holds.
pub const PAGE_MAX: u32 = 100;
/// Characters of a line that count when an item with no source is keyed.
const KEY_LINE_CHARS: usize = 120;

/// The id of the Reflection of a period: the same on every device.
pub fn reflection_id(kind: ReflectionKind, start_date: &str) -> String {
    format!("reflection:{}:{start_date}", kind.as_str())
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
    format!("{kind}:~{line}")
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

/// One page of the Reflections of a kind, newest period first.
pub fn list(
    conn: &rusqlite::Connection,
    kind: ReflectionKind,
    offset: u32,
    limit: u32,
) -> AppResult<ReflectionPage> {
    let limit = limit.clamp(1, PAGE_MAX) as usize;
    let mut items = store::list(conn, kind, offset as usize, limit + 1)?;
    let more = items.len() > limit;
    items.truncate(limit);
    Ok(ReflectionPage { items, more })
}

/// The newest Day Reflection that starts before `date`.
pub fn latest_day_before(conn: &rusqlite::Connection, date: &str) -> AppResult<Option<Reflection>> {
    store::latest_before(conn, ReflectionKind::Day, date)
}

/// Dismisses a Next item by its key, on the day `today`. Dismissing again moves the day.
pub fn dismiss(conn: &rusqlite::Connection, key: &str, today: &str, now: i64) -> AppResult<()> {
    let key = key.trim();
    if key.is_empty() || key.chars().count() > NEXT_LINE_CHARS + 40 || !is_day(today) {
        return Err(AiError::Validation("There is nothing to dismiss.").into());
    }
    store::put_dismissal(conn, &dismissal_id(key), key, today, now)
}

/// Takes a dismissal back, so the item shows again. A key never dismissed is not found.
pub fn undismiss(conn: &rusqlite::Connection, key: &str, now: i64) -> AppResult<()> {
    let id = dismissal_id(key.trim());
    match store::dismissal(conn, &id)? {
        Some(d) if !d.taken_back => store::take_back(conn, &id, now),
        _ => Err(AiError::NotFound.into()),
    }
}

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

/// A Reflection's Next items without the ones dismissed, in the order the Reflection gave them.
pub fn next_open(conn: &rusqlite::Connection, reflection: &Reflection) -> AppResult<Vec<NextItem>> {
    let dismissed = store::dismissed_days(conn)?;
    Ok(reflection
        .next
        .iter()
        .filter(|item| {
            dismissed
                .get(&dismissal_id(&next_key(item)))
                .is_none_or(|day| !hides(item, day, &reflection.end_date))
        })
        .cloned()
        .collect())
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
        items: next_open(conn, &day)?,
        current: previous_day(today).as_deref() == Some(day.start_date.as_str()),
        date: day.start_date,
        reflection_id: day.id,
    }))
}
