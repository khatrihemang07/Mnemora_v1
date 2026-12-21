//! Freeing files nothing refers to (ADR 0030): a file goes when no live Attachment row has
//! referred to it for 30 days. A file no row has ever named (one staged and never attached)
//! goes when it has sat unused for 30 days. Run once at startup; nothing polls.

use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use mnemora_core::error::AppResult;
use mnemora_core::paths::{staging_dir, temp_dir};
use rusqlite::Connection;

use crate::store::{INCOMING, Store};

/// How long a file is kept after nothing live refers to it: 30 days.
pub const GRACE_MS: i64 = 30 * 24 * 60 * 60 * 1000;
/// How long a half-written import is kept: a day.
const PARTIAL_MS: i64 = 24 * 60 * 60 * 1000;
/// How long a file that arrived only in part is kept for the next session to finish: a week.
const INCOMING_MS: i64 = 7 * PARTIAL_MS;

/// What a clean-up did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Collected {
    /// Files removed (each with its thumbnail).
    pub files: usize,
    /// Half-written imports removed.
    pub partial: usize,
}

/// Removes the files nothing refers to any more. `now_ms` is the clock, injected for tests.
pub fn collect(conn: &Connection, store: &Store, now_ms: i64) -> AppResult<Collected> {
    // Per file: is any live row on it, and when did the last row that named it go.
    let mut refs: HashMap<String, (bool, i64)> = HashMap::new();
    let mut stmt = conn.prepare(
        "SELECT sha256, MAX(deleted_at IS NULL), COALESCE(MAX(deleted_at), 0)
         FROM attachments GROUP BY sha256",
    )?;
    for found in stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, bool>(1)?,
            r.get::<_, i64>(2)?,
        ))
    })? {
        let (sha, live, newest) = found?;
        refs.insert(sha, (live, newest));
    }

    let mut done = Collected::default();
    for sha in store.present() {
        let unused_since = match refs.get(&sha) {
            Some((true, _)) => continue,
            Some((false, newest)) => *newest,
            None => modified_ms(store, &sha).unwrap_or(now_ms),
        };
        if now_ms - unused_since > GRACE_MS {
            store.remove(&sha)?;
            done.files += 1;
        }
    }
    done.partial = clear_partial(store, now_ms);
    if done.files + done.partial > 0 {
        tracing::info!(
            files = done.files,
            partial = done.partial,
            "freed unused attachment files"
        );
    }
    Ok(done)
}

/// When a file was last written or wanted, in UTC milliseconds.
fn modified_ms(store: &Store, sha: &str) -> Option<i64> {
    let modified = std::fs::metadata(store.blob_path(sha)?)
        .ok()?
        .modified()
        .ok()?;
    millis(modified)
}

fn millis(time: SystemTime) -> Option<i64> {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
    i64::try_from(since.as_millis()).ok()
}

/// Removes imports a crash left half written.
fn clear_partial(store: &Store, now_ms: i64) -> usize {
    let mut removed = 0;
    // A file part way here waits for the next session, which may be days away.
    for (folder, keep_ms) in [
        (staging_dir(store.dir()), PARTIAL_MS),
        (store.dir().join(INCOMING), INCOMING_MS),
    ] {
        let Ok(entries) = std::fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let old = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(millis)
                .is_some_and(|at| now_ms - at > keep_ms);
            if old && std::fs::remove_file(entry.path()).is_ok() {
                removed += 1;
            }
        }
    }
    removed + clear_temp(&temp_dir(store.dir()), now_ms, true)
}

/// Removes files a day old under `folder`, and the folders that empties (not `folder` itself).
fn clear_temp(folder: &std::path::Path, now_ms: i64, root: bool) -> usize {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            removed += clear_temp(&path, now_ms, false);
        } else {
            let old = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(millis)
                .is_some_and(|at| now_ms - at > PARTIAL_MS);
            if old && std::fs::remove_file(&path).is_ok() {
                removed += 1;
            }
        }
    }
    if !root {
        // Only an empty folder goes; a folder that still holds a young file stays.
        let _ = std::fs::remove_dir(folder);
    }
    removed
}
