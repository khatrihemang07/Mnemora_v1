//! The native Task sheet's Attachments (ADR 0030, ADR 0025): the files under a Comment and under
//! the notes, read as paths the sheet can decode (it runs over the home screen without the
//! webview), and the import of a file the person picked. The rules are `mnemora-attachments`'s
//! and Todo's; this file only reads and imports.

use std::path::Path;

use mnemora_attachments::{Attachment, Store};
use mnemora_core::attach::{self, MAX_FILE_BYTES};
use mnemora_core::db::Connection;
use mnemora_core::error::{AppError, ErrorCode};
use mnemora_todo::{Sheet, SheetFile, arrives_text, file_size_text};
use serde_json::json;

use super::{Outcome, Source, encode};

/// What a chip says of a file over the limit, as the app does.
pub(super) const OVER_LIMIT: &str = "Over 25 MB: not sent";

fn sheet_file(store: Option<&Store>, file: &Attachment, arrives: &str) -> SheetFile {
    let path = |thumb: bool| {
        let store = store?;
        let found = if thumb {
            store.thumb_path(&file.sha256)
        } else {
            store.blob_path(&file.sha256)
        }?;
        found.is_file().then(|| found.display().to_string())
    };
    SheetFile {
        id: file.id.clone(),
        sha256: file.sha256.clone(),
        name: file.name.clone(),
        mime: file.mime.clone(),
        size: file.size,
        size_text: file_size_text(file.size),
        is_image: file.mime.starts_with("image/"),
        path: file.file_present.then(|| path(false)).flatten(),
        thumb_path: file.thumb_present.then(|| path(true)).flatten(),
        file_present: file.file_present,
        arrives: arrives.to_owned(),
    }
}

/// Puts each Comment's files and the notes' files into the sheet, in their order.
pub(super) fn fill(conn: &Connection, sheet: &mut Sheet) -> Result<(), AppError> {
    let store = Store::beside(conn);
    // As the app: the device's name when exactly one is paired.
    let peers = mnemora_sync::list_peers(conn)?;
    let arrives = arrives_text(match peers.as_slice() {
        [only] => Some(only.name.as_str()),
        _ => None,
    });
    let comment_ids: Vec<String> = sheet.comments.list.iter().map(|c| c.id.clone()).collect();
    let on_comments = mnemora_attachments::list(conn, attach::COMMENT, &comment_ids)?;
    for comment in &mut sheet.comments.list {
        comment.files = on_comments
            .iter()
            .filter(|f| f.owner_id == comment.id)
            .map(|f| sheet_file(store.as_ref(), f, &arrives))
            .collect();
    }
    let on_notes =
        mnemora_attachments::list(conn, attach::TASK_NOTES, std::slice::from_ref(&sheet.id))?;
    sheet.notes.files = on_notes
        .iter()
        .map(|f| sheet_file(store.as_ref(), f, &arrives))
        .collect();
    Ok(())
}

/// Brings the file at `path` (a copy Kotlin made of what the person picked) into the store, and
/// answers with the staged file for a later Comment write, and where its thumbnail is. Nothing is
/// attached yet.
pub(super) fn import(source: &dyn Source, path: &str) -> Outcome {
    source.run(&mut |conn| {
        let store = Store::beside(conn)
            .ok_or_else(|| AppError::new(ErrorCode::Internal, "No place for files"))?;
        let staged = store.import_path(Path::new(path)).map_err(|e| {
            let error = AppError::from(e);
            if error.details.as_deref() == Some("too_large") {
                AppError::new(ErrorCode::Validation, OVER_LIMIT)
            } else {
                error
            }
        })?;
        let thumb = staged
            .thumb
            .then(|| store.thumb_path(&staged.sha256))
            .flatten()
            .filter(|p| p.is_file())
            .map(|p| p.display().to_string());
        Ok(json!({
            "staged": encode(&staged)?,
            "size_text": file_size_text(staged.size),
            "thumb_path": thumb,
            "limit": MAX_FILE_BYTES,
        }))
    })
}
