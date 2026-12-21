//! What the desktop shell does with files that the webview cannot: the system file dialogs, files
//! and pictures copied in Finder, Copy of an Attachment as an image or a file, and the plain-text
//! paste. The screen reaches them through `src/lib/attachments/native.ts`. The `AppKit` calls are in
//! `pasteboard`; the rules around them (what counts as a file, where a copy goes) are here.

use std::path::{Path, PathBuf};

use mnemora_core::error::{AppError, ErrorCode};
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Runtime, State};

use crate::state::AppState;

/// A file on disk the person chose, pasted or dropped: what `attachment_import_path` takes, with
/// what a chip shows before the import finishes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct PickedFile {
    /// Absolute path.
    pub path: String,
    /// The file's name.
    pub name: String,
    /// Size in bytes (capped at `u32::MAX`; the 25 MB limit is far below).
    pub size: u32,
}

/// The regular files among `paths`, with their names and sizes. Folders and paths that cannot be
/// read are left out: only a file can be attached.
pub(crate) fn picked(paths: impl IntoIterator<Item = PathBuf>) -> Vec<PickedFile> {
    paths
        .into_iter()
        .filter_map(|path| {
            let meta = std::fs::metadata(&path)
                .ok()
                .filter(std::fs::Metadata::is_file)?;
            Some(PickedFile {
                name: path.file_name()?.to_string_lossy().into_owned(),
                size: u32::try_from(meta.len()).unwrap_or(u32::MAX),
                path: path.to_string_lossy().into_owned(),
            })
        })
        .collect()
}

/// Writes pasted picture bytes to a fresh folder under `root` as `pasted.png`, so the picture
/// travels as a path like any other file (no bytes cross the IPC).
pub(crate) fn write_pasted_png(root: &Path, bytes: &[u8]) -> std::io::Result<PathBuf> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = root.join(stamp.to_string());
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("pasted.png");
    std::fs::write(&path, bytes)?;
    Ok(path)
}

/// Copies a stored file to where the person asked ("Save to…").
pub(crate) fn copy_to(from: &Path, to: &Path) -> Result<(), AppError> {
    std::fs::copy(from, to)
        .map(|_| ())
        .map_err(|e| AppError::new(ErrorCode::Io, "Could not save the file").with_details(e))
}

fn io_error(what: &str, e: impl std::fmt::Display) -> AppError {
    AppError::new(ErrorCode::Io, what).with_details(e)
}

/// The system "Open" dialog, any number of files. Empty when cancelled.
#[tauri::command]
#[specta::specta]
pub async fn native_pick_files<R: Runtime>(app: AppHandle<R>) -> Vec<PickedFile> {
    #[cfg(desktop)]
    {
        use tauri_plugin_dialog::DialogExt;
        // The dialog waits for the person: on a thread of its own, not the async runtime's.
        let chosen = tauri::async_runtime::spawn_blocking(move || {
            app.dialog()
                .file()
                .blocking_pick_files()
                .unwrap_or_default()
        })
        .await
        .unwrap_or_default();
        picked(chosen.into_iter().filter_map(|p| p.into_path().ok()))
    }
    #[cfg(not(desktop))]
    {
        let _ = app;
        Vec::new()
    }
}

/// The system "Save" dialog for a stored file, then a copy of it. False when cancelled.
#[tauri::command]
#[specta::specta]
pub async fn native_save_attachment<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    sha: String,
) -> Result<bool, AppError> {
    let source = crate::attachments::named_copy(&state, &sha)?;
    #[cfg(desktop)]
    {
        use tauri_plugin_dialog::DialogExt;
        let name = source.file_name().map(|n| n.to_string_lossy().into_owned());
        let picked = tauri::async_runtime::spawn_blocking(move || {
            let mut dialog = app.dialog().file();
            if let Some(name) = name {
                dialog = dialog.set_file_name(name);
            }
            dialog.blocking_save_file()
        })
        .await
        .map_err(|e| io_error("Could not save the file", e))?;
        let Some(dest) = picked else {
            return Ok(false);
        };
        let dest = dest
            .into_path()
            .map_err(|e| io_error("Could not save the file", e))?;
        copy_to(&source, &dest)?;
        Ok(true)
    }
    #[cfg(not(desktop))]
    {
        let _ = source;
        Ok(false)
    }
}

/// What the pasteboard holds as files: files copied in Finder, else a picture (a screenshot) as a
/// file when it comes with no text. Empty when it holds neither, or off macOS.
#[tauri::command]
#[specta::specta]
pub async fn native_clipboard_files<R: Runtime>(
    _app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<Vec<PickedFile>, AppError> {
    #[cfg(target_os = "macos")]
    {
        let files = picked(crate::pasteboard::file_paths());
        if !files.is_empty() {
            return Ok(files);
        }
        if crate::pasteboard::has_text() {
            return Ok(Vec::new());
        }
        let Some(png) = crate::pasteboard::image_png() else {
            return Ok(Vec::new());
        };
        let root = crate::attachments::temp_folder(&state, "paste");
        let path = write_pasted_png(&root, &png)
            .map_err(|e| io_error("Could not read the clipboard", e))?;
        Ok(picked([path]))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = state;
        Ok(Vec::new())
    }
}

/// Puts a stored file on the system clipboard: a picture as an image, any other file as a file
/// (it pastes into Finder, Mail and chats as that file, under its own name).
#[tauri::command]
#[specta::specta]
pub async fn native_copy_attachment<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    sha: String,
    is_image: bool,
) -> Result<(), AppError> {
    let path = crate::attachments::named_copy(&state, &sha)?;
    #[cfg(target_os = "macos")]
    {
        let (tx, rx) = std::sync::mpsc::channel();
        app.run_on_main_thread(move || {
            let done = (is_image && crate::pasteboard::write_image(&path))
                || crate::pasteboard::write_file(&path);
            let _ = tx.send(done);
        })
        .map_err(|e| io_error("Could not copy the file", e))?;
        // Waits for the main thread: off the async runtime.
        let done = tauri::async_runtime::spawn_blocking(move || rx.recv().unwrap_or(false))
            .await
            .unwrap_or(false);
        if done {
            Ok(())
        } else {
            Err(AppError::new(ErrorCode::Io, "Could not copy the file"))
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (path, is_image);
        Err(AppError::new(ErrorCode::Io, "Copy is not available here"))
    }
}

/// Paste and Match Style into the focused field (⌘⇧V): the plain text on the clipboard, whatever
/// else it holds. A no-op off macOS, where the webview does this itself.
#[tauri::command]
#[specta::specta]
pub async fn native_paste_plain<R: Runtime>(app: AppHandle<R>) -> Result<(), AppError> {
    #[cfg(target_os = "macos")]
    app.run_on_main_thread(|| {
        crate::pasteboard::paste_as_plain_text();
    })
    .map_err(|e| io_error("Could not paste", e))?;
    #[cfg(not(target_os = "macos"))]
    let _ = app;
    Ok(())
}

/// The clipboard as plain text: its string type, else the text of its RTF (a copy from a rich
/// editor can hold only RTF, which the webview's own plain paste then drops).
pub(crate) fn plain_text(string: Option<String>, rtf: impl FnOnce() -> Option<String>) -> String {
    string
        .filter(|s| !s.is_empty())
        .or_else(rtf)
        .unwrap_or_default()
}

/// The clipboard's text as plain text, empty when it has none or off macOS: what ⌘⇧V inserts when
/// the webview's own paste would give the field nothing.
#[tauri::command]
#[specta::specta]
pub async fn native_clipboard_text<R: Runtime>(_app: AppHandle<R>) -> Result<String, AppError> {
    #[cfg(target_os = "macos")]
    {
        Ok(plain_text(
            crate::pasteboard::string(),
            crate::pasteboard::rtf_text,
        ))
    }
    #[cfg(not(target_os = "macos"))]
    Ok(String::new())
}

/// The id of the "Paste and Match Style" menu item, and the event it sends the screen.
pub(crate) const PASTE_PLAIN_ID: &str = "paste-plain";
/// Sent to the window when ⌘⇧V is chosen from the menu or the keyboard.
pub(crate) const PASTE_PLAIN_EVENT: &str = "native:paste-plain";

/// The app menu: Tauri's default one, with "Paste and Match Style" (⇧⌘V) added under Paste. Tauri
/// 2.13 has `PredefinedMenuItem::paste_and_match_style`, but it sends `pasteAsPlainText:` straight
/// to the focused field and no event, so ⌘⇧V could never attach files copied in Finder. This custom
/// item sends the screen an event, which pastes files when the clipboard holds them and plain text
/// otherwise.
#[cfg(target_os = "macos")]
pub(crate) fn build_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<tauri::menu::Menu<R>> {
    use tauri::menu::{MenuItem, MenuItemKind};
    let menu = tauri::menu::Menu::default(app)?;
    let item = MenuItem::with_id(
        app,
        PASTE_PLAIN_ID,
        "Paste and Match Style",
        true,
        Some("CmdOrCtrl+Shift+V"),
    )?;
    for top in menu.items()? {
        let MenuItemKind::Submenu(sub) = top else {
            continue;
        };
        if sub.text()? != "Edit" {
            continue;
        }
        let at = sub
            .items()?
            .iter()
            .position(|i| matches!(i, MenuItemKind::Predefined(p) if p.text().is_ok_and(|t| t == "Paste")))
            .map_or(sub.items()?.len(), |p| p + 1);
        sub.insert(&item, at)?;
    }
    Ok(menu)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picked_lists_files_with_name_and_size_and_skips_folders_and_missing_paths() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("note ü.txt");
        std::fs::write(&file, "hello").unwrap();
        let folder = dir.path().join("Folder");
        std::fs::create_dir(&folder).unwrap();
        let missing = dir.path().join("gone.txt");
        let got = picked([folder, file.clone(), missing]);
        assert_eq!(
            got,
            vec![PickedFile {
                path: file.to_string_lossy().into_owned(),
                name: "note ü.txt".into(),
                size: 5
            }]
        );
    }

    #[test]
    fn plain_text_prefers_the_string_and_falls_back_to_the_rtf() {
        assert_eq!(plain_text(Some("a".into()), || Some("b".into())), "a");
        assert_eq!(plain_text(None, || Some("b".into())), "b");
        assert_eq!(plain_text(Some(String::new()), || Some("b".into())), "b");
        assert_eq!(plain_text(None, || None), "");
    }

    #[test]
    fn a_pasted_picture_becomes_a_png_file_in_its_own_folder() {
        let root = tempfile::tempdir().unwrap();
        let a = write_pasted_png(root.path(), b"one").unwrap();
        let b = write_pasted_png(root.path(), b"two").unwrap();
        assert_ne!(a.parent(), b.parent());
        assert_eq!(a.file_name().unwrap(), "pasted.png");
        assert_eq!(std::fs::read(&a).unwrap(), b"one");
        assert_eq!(picked([a])[0].size, 3);
    }

    #[test]
    fn save_copies_the_bytes_and_reports_a_failure() {
        let dir = tempfile::tempdir().unwrap();
        let from = dir.path().join("a.bin");
        std::fs::write(&from, [1u8, 2, 3]).unwrap();
        let to = dir.path().join("b.bin");
        copy_to(&from, &to).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), [1, 2, 3]);
        let err = copy_to(&from, &dir.path().join("no-such-dir").join("c.bin")).unwrap_err();
        assert_eq!(err.code, ErrorCode::Io);
    }
}
