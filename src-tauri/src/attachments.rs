//! Attachment commands and the `attachment:` URL scheme. Thin: the rules live in
//! `mnemora-attachments`; what a Comment, Entry or Task note needs of its own (text or a file)
//! lives with its Module.

use mnemora_attachments::{Attachment, Store, protocol};
use mnemora_core::attach::{self, StagedFile};
use mnemora_core::db::Connection;
use mnemora_core::error::{AppError, AppResult, ErrorCode};
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_plugin_opener::OpenerExt;

use crate::state::{AppState, lock};

/// The scheme the webview loads thumbnails and images through (`attachment://localhost/<sha>`,
/// `http://attachment.localhost/<sha>` on Windows and Android).
pub(crate) const SCHEME: &str = "attachment";

fn store(state: &AppState) -> Store {
    Store::new(state.paths.attachments_dir.clone())
}

/// Brings a file from disk into the store and returns what the screen needs to show it as a
/// pending chip. Nothing is attached yet: pass it to a create or edit command. A file over 25 MB
/// is refused (`validation`, details `too_large`). The same bytes are stored once.
#[tauri::command]
#[specta::specta]
pub fn attachment_import_path(
    state: State<'_, AppState>,
    path: String,
) -> Result<StagedFile, AppError> {
    Ok(store(&state).import_path(std::path::Path::new(&path))?)
}

/// The command name the screen calls for pasted or dropped bytes. It has no generated binding
/// (see `attachment_import_bytes`); `src/lib/ipc/import-bytes.ts` is its typed wrapper.
pub(crate) const IMPORT_BYTES: &str = "attachment_import_bytes";

/// Reads a header the screen percent-encoded (names carry any character; header values do not).
fn header_text(headers: &tauri::http::HeaderMap, key: &str) -> Option<String> {
    let raw = headers.get(key)?.as_bytes();
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let hex = raw
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (raw[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

/// Brings pasted or dropped bytes into the store, as `attachment_import_path` does a file.
///
/// The bytes are the raw request body, not an argument: a `Vec<u8>` argument travels as a JSON
/// number array, so a 25 MB paste would be about 100 MB of JSON. The name and the clipboard's own
/// type (used only when the bytes say nothing) ride in the `x-name` and `x-mime` headers,
/// percent-encoded. tauri-specta cannot type a raw-body command, so this one sits outside the
/// generated bindings and outside `collect_commands!`: `invoke_handler_for!` routes it, and
/// `src/lib/ipc/import-bytes.ts` is its small typed wrapper. A file the person picks has a path
/// and goes through `attachment_import_path`, never through here.
#[tauri::command]
pub fn attachment_import_bytes(
    state: State<'_, AppState>,
    request: tauri::ipc::Request<'_>,
) -> Result<StagedFile, AppError> {
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err(AppError::new(
            ErrorCode::Validation,
            "The file's bytes must be sent as the raw request body",
        ));
    };
    let name = header_text(request.headers(), "x-name").unwrap_or_else(|| "file".to_owned());
    let mime = header_text(request.headers(), "x-mime").filter(|m| !m.is_empty());
    Ok(store(&state).import_bytes(&name, mime.as_deref(), bytes)?)
}

/// Standard base64 (padding optional, whitespace ignored) to bytes; `None` for anything else.
fn from_base64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut acc, mut bits) = (0_u32, 0_u32);
    for c in text
        .bytes()
        .filter(|c| !c.is_ascii_whitespace() && *c != b'=')
    {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((acc >> bits) & 0xFF).ok()?);
        }
    }
    Some(out)
}

/// `attachment_import_bytes` for a webview whose IPC cannot carry a raw body (Android's): the
/// bytes arrive as a base64 string argument. Larger on the wire, so the screen uses it only there.
#[tauri::command]
#[specta::specta]
pub fn attachment_import_base64(
    state: State<'_, AppState>,
    name: String,
    mime: Option<String>,
    data: String,
) -> Result<StagedFile, AppError> {
    let bytes = from_base64(&data)
        .ok_or_else(|| AppError::new(ErrorCode::Validation, "The file's bytes are not valid"))?;
    Ok(store(&state).import_bytes(&name, mime.as_deref().filter(|m| !m.is_empty()), &bytes)?)
}

/// The live Attachments of many owners of one kind (`comment`, `entry` or `task_notes`) in one
/// query, grouped by owner in each owner's order. `file_present` is false while a file has not
/// arrived by sync yet.
#[tauri::command]
#[specta::specta]
pub fn attachment_list(
    state: State<'_, AppState>,
    owner_kind: String,
    owner_ids: Vec<String>,
) -> Result<Vec<Attachment>, AppError> {
    mnemora_attachments::list(&lock(&state.db), &owner_kind, &owner_ids)
}

/// A Comment or Entry with no text must keep a file: removing its last one is refused. Owners
/// are asked through their own Modules, here where the Modules meet.
fn may_leave(conn: &Connection, kind: &str, owner_id: &str, left: u32) -> AppResult<()> {
    if left > 0 {
        return Ok(());
    }
    let blank = match kind {
        attach::COMMENT => mnemora_todo::comment_is_blank(conn, owner_id)?,
        attach::ENTRY => mnemora_journal::entry_is_blank(conn, owner_id)?,
        _ => false,
    };
    if blank {
        let what = if kind == attach::ENTRY {
            "An Entry"
        } else {
            "A comment"
        };
        return Err(AppError::new(
            ErrorCode::Validation,
            format!("{what} needs text or a file. Delete it instead."),
        ));
    }
    Ok(())
}

/// Removes one file from its owner (the row stays; `attachment_restore` is Undo). Refused when
/// it is the last file of a Comment or Entry that has no text.
#[tauri::command]
#[specta::specta]
pub fn attachment_remove(state: State<'_, AppState>, id: String) -> Result<Attachment, AppError> {
    let removed = mnemora_attachments::remove(&mut lock(&state.db), &id, &may_leave)?;
    state.widgets.todo_changed();
    Ok(removed)
}

/// Undoes `attachment_remove`.
#[tauri::command]
#[specta::specta]
pub fn attachment_restore(
    state: State<'_, AppState>,
    id: String,
    undo: Option<bool>,
) -> Result<Attachment, AppError> {
    let restored = mnemora_core::changelog::undoing(undo, || {
        mnemora_attachments::restore(&mut lock(&state.db), &id)
    })?;
    state.widgets.todo_changed();
    Ok(restored)
}

/// Moves a file to sit right after another file of the same owner (`after`), or first when
/// `after` is none.
#[tauri::command]
#[specta::specta]
pub fn attachment_reorder(
    state: State<'_, AppState>,
    id: String,
    after: Option<String>,
) -> Result<Attachment, AppError> {
    mnemora_attachments::reorder(&mut lock(&state.db), &id, after.as_deref())
}

/// What the system needs to open a file: its stored copy under the name a person gave it.
pub(crate) fn named_copy<R: Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
    sha: &str,
) -> Result<std::path::PathBuf, AppError> {
    let name: Option<String> = lock(&state.db)
        .query_row(
            "SELECT name FROM attachments WHERE sha256 = ?1
             ORDER BY deleted_at IS NOT NULL, updated_at DESC LIMIT 1",
            [sha],
            |r| r.get(0),
        )
        .ok();
    let open_dir = app
        .path()
        .temp_dir()
        .map_err(|e| AppError::new(ErrorCode::Io, "Could not open the file").with_details(e))?
        .join(format!("{}-open", app.config().identifier));
    Ok(store(state).expose(sha, name.as_deref().unwrap_or("file"), &open_dir)?)
}

/// Opens a file in the system's app for it. The file is shown under its own name, so the system
/// finds the right app by its extension. Fails with `not_found` while the file has not arrived.
#[tauri::command]
#[specta::specta]
pub fn attachment_open<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    sha: String,
) -> Result<(), AppError> {
    let path = named_copy(&app, &state, &sha)?;
    app.opener()
        .open_path(path.display().to_string(), None::<&str>)
        .map_err(|e| AppError::new(ErrorCode::Io, "Could not open the file").with_details(e))
}

/// Shows a file in the system file manager ("Show in Finder"), selected, under its own name.
#[tauri::command]
#[specta::specta]
pub fn attachment_reveal<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    sha: String,
) -> Result<(), AppError> {
    let path = named_copy(&app, &state, &sha)?;
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| AppError::new(ErrorCode::Io, "Could not show the file").with_details(e))
}

/// The absolute path of a file's stored copy, to hand to a native share or save dialog. `None`
/// while the file has not arrived. Read it, never write it: files are named by their content.
#[tauri::command]
#[specta::specta]
pub fn attachment_path(state: State<'_, AppState>, sha: String) -> Option<String> {
    store(&state)
        .blob_path(&sha)
        .filter(|p| p.is_file())
        .map(|p| p.display().to_string())
}

/// Answers a request for the `attachment:` scheme. Only the attachments folder is ever read.
pub(crate) fn respond<R: Runtime>(
    app: &AppHandle<R>,
    request: &tauri::http::Request<Vec<u8>>,
) -> tauri::http::Response<Vec<u8>> {
    let served = match app.try_state::<AppState>() {
        Some(state) => protocol::serve(&store(&state), request.uri().path()),
        None => protocol::Served {
            status: 503,
            content_type: "text/plain".to_owned(),
            immutable: false,
            body: Vec::new(),
        },
    };
    let mut response = tauri::http::Response::builder()
        .status(served.status)
        .header("Content-Type", served.content_type)
        // Whatever it holds is shown as data, never as a page.
        .header("X-Content-Type-Options", "nosniff")
        .header("Content-Security-Policy", "sandbox");
    if served.immutable {
        // A hash never names other bytes.
        response = response.header("Cache-Control", "private, max-age=31536000, immutable");
    }
    response.body(served.body).unwrap_or_default()
}
