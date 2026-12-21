//! Attachment commands and the `attachment:` URL scheme. Thin: the rules live in
//! `mnemora-attachments`; what a Comment, Entry or Task note needs of its own (text or a file)
//! lives with its Module.

use std::path::{Path, PathBuf};

use mnemora_attachments::{Attachment, Store, protocol};
use mnemora_core::attach::{self, StagedFile};
use mnemora_core::db::Connection;
use mnemora_core::error::{AppError, AppResult, ErrorCode};
use mnemora_core::paths::{AppPaths, temp_dir};
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_plugin_opener::OpenerExt;

use crate::state::{AppState, lock};

/// The scheme the webview loads thumbnails and images through (`attachment://localhost/<sha>`,
/// `http://attachment.localhost/<sha>` on Windows and Android).
pub(crate) const SCHEME: &str = "attachment";

fn store(state: &AppState) -> Store {
    Store::new(state.paths.attachments_dir.clone())
}

/// Whether the screen may name `path` for import: a regular file (a link is followed to the file
/// it leads to) that is not one of the app's own: its database, backups, settings, keys or logs.
/// The app's copies for the system (`attachments/temp`: a pasted picture) are the one exception.
pub(crate) fn check_importable(path: &Path, paths: &AppPaths) -> Result<(), AppError> {
    let refuse = |what: &'static str| AppError::new(ErrorCode::Validation, what);
    let real = std::fs::canonicalize(path).map_err(|_| refuse("That file cannot be read"))?;
    if !real.is_file() {
        return Err(refuse("That isn't a file"));
    }
    let known = |dir: &Path| std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let temp = known(&temp_dir(&paths.attachments_dir));
    if real.starts_with(&temp) {
        return Ok(());
    }
    let own = [&paths.data_dir, &paths.config_dir, &paths.log_dir];
    if own.iter().any(|dir| real.starts_with(known(dir))) {
        return Err(refuse("That file belongs to the app"));
    }
    Ok(())
}

/// Brings a file from disk into the store and returns what the screen needs to show it as a
/// pending chip. Nothing is attached yet: pass it to a create or edit command. A file over 25 MB
/// is refused (`validation`, details `too_large`), and so is a folder or one of the app's own
/// files. The same bytes are stored once.
#[tauri::command]
#[specta::specta]
pub fn attachment_import_path(
    state: State<'_, AppState>,
    path: String,
) -> Result<StagedFile, AppError> {
    let path = Path::new(&path);
    check_importable(path, &state.paths)?;
    Ok(store(&state).import_path(path)?)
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
    let bytes = mnemora_core::base64::decode_lenient(&data)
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

/// The folder under the attachments folder for the copies made for the system to use; the
/// start-up clean-up sweeps what is a day old.
pub(crate) fn temp_folder(state: &AppState, which: &str) -> PathBuf {
    temp_dir(&state.paths.attachments_dir).join(which)
}

/// What the system needs to open a file: its stored copy under the name a person gave it.
pub(crate) fn named_copy(state: &AppState, sha: &str) -> Result<PathBuf, AppError> {
    let name = mnemora_attachments::name_of(&lock(&state.db), sha)?;
    Ok(store(state).expose(
        sha,
        name.as_deref().unwrap_or("file"),
        &temp_folder(state, "open"),
    )?)
}

/// What `attachment_open` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum OpenedAs {
    /// The system's app for the file was started.
    Opened,
    /// The file is of a kind that can run, so it was shown in the file manager instead ("Shown
    /// in Finder").
    Shown,
}

/// Opens a file in the system's app for it, when it is a document, picture, media or archive. The
/// file is shown under its own name, so the system finds the right app by its extension. Any
/// other kind (a script, an app, a package) is shown in the file manager instead and never
/// launched: it came from a person's own device or a peer, and a tap must not run it. Says which
/// happened. Fails with `not_found` while the file has not arrived.
#[tauri::command]
#[specta::specta]
pub fn attachment_open<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    sha: String,
) -> Result<OpenedAs, AppError> {
    let path = named_copy(&state, &sha)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if mnemora_attachments::open::may_launch(&name) {
        app.opener()
            .open_path(path.display().to_string(), None::<&str>)
            .map_err(|e| AppError::new(ErrorCode::Io, "Could not open the file").with_details(e))?;
        Ok(OpenedAs::Opened)
    } else {
        app.opener()
            .reveal_item_in_dir(path)
            .map_err(|e| AppError::new(ErrorCode::Io, "Could not show the file").with_details(e))?;
        Ok(OpenedAs::Shown)
    }
}

/// Shows a file in the system file manager ("Show in Finder"), selected, under its own name.
#[tauri::command]
#[specta::specta]
pub fn attachment_reveal<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    sha: String,
) -> Result<(), AppError> {
    let path = named_copy(&state, &sha)?;
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| AppError::new(ErrorCode::Io, "Could not show the file").with_details(e))
}

/// What the desktop needs to start a drag of a file out to Finder.
#[derive(Debug, Clone, Serialize, Type)]
pub struct DragSource {
    /// The copy to drag, under the file's own name (never the stored blob, which is named by hash).
    pub path: String,
    /// The thumbnail to show under the pointer, when the file has one.
    pub icon: Option<String>,
}

/// The copy of a file to drag out of the window to Finder, and its thumbnail for the drag image.
/// Fails with `not_found` while the file has not arrived, so a cloud-badged file cannot be dragged.
#[tauri::command]
#[specta::specta]
pub fn attachment_drag_path(
    state: State<'_, AppState>,
    sha: String,
) -> Result<DragSource, AppError> {
    let path = named_copy(&state, &sha)?;
    let icon = store(&state)
        .thumb_path(&sha)
        .filter(|p| p.is_file())
        .map(|p| p.display().to_string());
    Ok(DragSource {
        path: path.display().to_string(),
        icon,
    })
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
    let mut response = tauri::http::Response::builder().status(served.status);
    for (key, value) in served.headers() {
        response = response.header(key, value);
    }
    response.body(served.body).unwrap_or_default()
}
