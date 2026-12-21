//! What this device has of the files its Attachment rows refer to, and what it still lacks: the
//! two lists the file sync channel trades ("have" and "want", ADR 0030). Rows arrive first, so a
//! row can name a file that has not come yet.

use std::collections::HashSet;

use mnemora_core::error::AppResult;
use rusqlite::Connection;

use crate::mime::is_thumbnailable;
use crate::store::Store;

/// The hashes of the files on this device: what it can offer.
pub fn have(store: &Store) -> Vec<String> {
    store.present()
}

/// The hashes live rows refer to that this device does not hold: what it wants, sorted.
pub fn wanted(conn: &Connection, store: &Store) -> AppResult<Vec<String>> {
    let held: HashSet<String> = store.present().into_iter().collect();
    let mut stmt = conn.prepare(
        "SELECT DISTINCT sha256 FROM attachments WHERE deleted_at IS NULL ORDER BY sha256",
    )?;
    let referred = stmt.query_map([], |r| r.get::<_, String>(0))?;
    let mut missing = Vec::new();
    for sha in referred {
        let sha = sha?;
        if !held.contains(&sha) {
            missing.push(sha);
        }
    }
    Ok(missing)
}

/// The hashes of live images (that have thumbnails) whose thumbnail this device lacks: sent
/// before the full files, so a screen shows something while a big file is still on its way.
pub fn thumbs_wanted(conn: &Connection, store: &Store) -> AppResult<Vec<String>> {
    let held: HashSet<String> = store.present_thumbs().into_iter().collect();
    let mut stmt = conn.prepare(
        "SELECT DISTINCT sha256, mime FROM attachments WHERE deleted_at IS NULL ORDER BY sha256",
    )?;
    let referred = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut missing = Vec::new();
    for row in referred {
        let (sha, mime) = row?;
        if is_thumbnailable(&mime) && !held.contains(&sha) {
            missing.push(sha);
        }
    }
    Ok(missing)
}
