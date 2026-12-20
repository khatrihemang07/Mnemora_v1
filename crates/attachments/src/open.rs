//! Whether a file a peer sent may be handed to the system to open. Opening runs whatever the
//! system maps the type to, so a `.command`, `.app` or `.jar` that arrived by sync must never be
//! launched by a tap: only documents, pictures, media and archives are. Anything else (and any
//! name with no known extension) is shown in the file manager instead, where the person decides.

/// Extensions (lowercase) that are opened by the system's app for them.
const LAUNCHABLE: &[&str] = &[
    // documents and text
    "pdf", "txt", "md", "rtf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp",
    "pages", "numbers", "key", "epub", "csv", "tsv", "json", "log", "yaml", "yml", "toml",
    // pictures
    "png", "jpg", "jpeg", "gif", "webp", "heic", "heif", "tif", "tiff", "bmp", "ico", "avif",
    // audio and video
    "mp3", "m4a", "wav", "aac", "flac", "ogg", "opus", "aiff", "mp4", "m4v", "mov", "webm", "mkv",
    "avi",
    // archives (opening one only unpacks it)
    "zip", "gz", "tgz", "tar", "7z", "rar", "bz2", "xz",
];

/// Whether `name` (the file's name as exposed to the system) may be opened rather than shown.
pub fn may_launch(name: &str) -> bool {
    let name = name.trim();
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => {
            LAUNCHABLE.contains(&ext.to_ascii_lowercase().as_str())
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documents_pictures_media_and_archives_open() {
        for name in [
            "plan.pdf",
            "Notes.TXT",
            "a.b.docx",
            "shot.PNG",
            "song.m4a",
            "clip.mov",
            "all.zip",
        ] {
            assert!(may_launch(name), "{name}");
        }
    }

    #[test]
    fn anything_that_can_run_is_shown_not_opened() {
        for name in [
            "x.command",
            "x.app",
            "x.sh",
            "x.terminal",
            "x.workflow",
            "x.pkg",
            "x.dmg",
            "x.jar",
            "x.scpt",
            "x.html",
            "x.svg",
            "x.webloc",
            "x.pdf.command",
            "x.COMMAND",
            "x.command.",
            "noextension",
            ".pdf",
            "",
            "pdf",
        ] {
            assert!(!may_launch(name), "{name}");
        }
    }
}
