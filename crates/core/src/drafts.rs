//! Text typed into an editor and neither saved nor discarded, kept in a small file of this device.
//!
//! The webview's own storage commits about half a second after a write, so quitting right after
//! typing would lose the end of it. What is written here as it is typed is already on its way to
//! disk when the app is told to quit. The text is the screen's own; nothing here reads it.

use std::collections::BTreeMap;
use std::path::Path;

use crate::error::{AppError, AppResult, ErrorCode};

/// Drafts by the screen's own key.
pub type Drafts = BTreeMap<String, String>;

/// Every draft kept at `path`; `None` when none was ever kept (or the file cannot be read), so the
/// caller keeps what it has.
pub fn read(path: &Path) -> Option<Drafts> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(e) => {
            tracing::warn!(error = %e, "kept drafts unreadable");
            return None;
        }
    };
    serde_json::from_str(&text)
        .map_err(|e| tracing::warn!(error = %e, "kept drafts corrupt"))
        .ok()
}

/// Keeps `draft` under `key`, or with `None` drops it. The file is replaced whole (temp file, then
/// rename), and left alone when nothing changes.
pub fn keep(path: &Path, key: &str, draft: Option<&str>) -> AppResult<()> {
    let mut all = read(path).unwrap_or_default();
    if all.get(key).map(String::as_str) == draft {
        return Ok(());
    }
    match draft {
        Some(text) => all.insert(key.to_owned(), text.to_owned()),
        None => all.remove(key),
    };
    let text = serde_json::to_string(&all).map_err(|e| {
        AppError::new(ErrorCode::Internal, "Could not keep the draft").with_details(e)
    })?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}
