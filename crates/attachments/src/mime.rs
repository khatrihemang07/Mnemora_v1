//! The MIME type of a file: its first bytes first (a renamed `.txt` that is really a PNG is a
//! PNG), then its extension, then what the sender said. Pure, no I/O.

/// How many leading bytes [`detect`] looks at.
pub const SNIFF_BYTES: usize = 512;

const FALLBACK: &str = "application/octet-stream";

/// The type of a file from its first bytes `head`, its `name` and a `hint` from the sender
/// (a clipboard type, a picker's answer), in that order of trust.
pub fn detect(head: &[u8], name: &str, hint: Option<&str>) -> String {
    sniff(head)
        .or_else(|| from_extension(name))
        .or_else(|| {
            hint.map(|h| h.trim().to_lowercase())
                .filter(|h| plausible(h) && h != FALLBACK)
        })
        .unwrap_or_else(|| FALLBACK.to_owned())
}

/// A `type/subtype` shape, nothing more.
fn plausible(mime: &str) -> bool {
    let mut parts = mime.split('/');
    let (Some(a), Some(b), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    let token = |s: &str| {
        !s.is_empty()
            && s.len() <= 100
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-+._".contains(&c))
    };
    token(a) && token(b)
}

/// Whether a thumbnail can be made from this type.
pub fn is_thumbnailable(mime: &str) -> bool {
    matches!(
        mime,
        "image/jpeg" | "image/png" | "image/gif" | "image/webp"
    )
}

fn sniff(head: &[u8]) -> Option<String> {
    let starts = |magic: &[u8]| head.starts_with(magic);
    let at = |offset: usize, magic: &[u8]| head.get(offset..offset + magic.len()) == Some(magic);
    let found = if starts(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if starts(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if starts(b"GIF87a") || starts(b"GIF89a") {
        "image/gif"
    } else if starts(b"RIFF") && at(8, b"WEBP") {
        "image/webp"
    } else if starts(b"%PDF-") {
        "application/pdf"
    } else if at(4, b"ftyp") {
        return heif_or_media(head);
    } else if starts(&[0x49, 0x49, 0x2A, 0x00]) || starts(&[0x4D, 0x4D, 0x00, 0x2A]) {
        "image/tiff"
    } else if starts(b"OggS") {
        "audio/ogg"
    } else if starts(b"ID3") {
        "audio/mpeg"
    } else if starts(b"RIFF") && at(8, b"WAVE") {
        "audio/wav"
    } else {
        // Zip containers (Office files) tell themselves apart by name, not here.
        return None;
    };
    Some(found.to_owned())
}

/// `ftyp` boxes: `HEIC`/`HEIF` photos, `MP4` and `QuickTime` video, `M4A` audio.
fn heif_or_media(head: &[u8]) -> Option<String> {
    let brand = head.get(8..12)?;
    let found = match brand {
        b"heic" | b"heix" | b"hevc" | b"hevx" => "image/heic",
        b"mif1" | b"msf1" | b"heim" | b"heis" => "image/heif",
        b"avif" => "image/avif",
        b"qt  " => "video/quicktime",
        b"M4A " | b"M4B " => "audio/mp4",
        _ => "video/mp4",
    };
    Some(found.to_owned())
}

fn from_extension(name: &str) -> Option<String> {
    let (_, ext) = name.rsplit_once('.')?;
    let found = match ext.to_ascii_lowercase().as_str() {
        "jpg" | "jpeg" | "jpe" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "heic" => "image/heic",
        "heif" => "image/heif",
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" | "log" => "text/plain",
        "md" | "markdown" => "text/markdown",
        "csv" => "text/csv",
        "html" | "htm" => "text/html",
        "json" => "application/json",
        "xml" => "application/xml",
        "zip" => "application/zip",
        "gz" => "application/gzip",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "ppt" => "application/vnd.ms-powerpoint",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "mp4" | "m4v" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        _ => return None,
    };
    Some(found.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_bytes_beat_the_extension_and_the_hint() {
        let png = b"\x89PNG\r\n\x1a\n....";
        assert_eq!(detect(png, "notes.txt", Some("text/plain")), "image/png");
        assert_eq!(detect(&[0xFF, 0xD8, 0xFF, 0xE0], "x", None), "image/jpeg");
        assert_eq!(detect(b"GIF89a..", "x", None), "image/gif");
        assert_eq!(detect(b"RIFF\0\0\0\0WEBPVP8 ", "x", None), "image/webp");
        assert_eq!(detect(b"%PDF-1.7", "x", None), "application/pdf");
        assert_eq!(detect(b"\0\0\0\x18ftypheic....", "x", None), "image/heic");
        assert_eq!(detect(b"\0\0\0\x18ftypisom....", "x", None), "video/mp4");
    }

    #[test]
    fn without_magic_the_extension_then_the_hint_then_a_plain_file() {
        assert_eq!(detect(b"hello", "report.PDF", None), "application/pdf");
        assert_eq!(
            detect(b"PK\x03\x04..", "plan.docx", None),
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        );
        assert_eq!(detect(b"hello", "noext", Some("Text/Plain")), "text/plain");
        assert_eq!(detect(b"hello", "noext", Some("not a mime")), FALLBACK);
        assert_eq!(detect(b"hello", "noext", Some(FALLBACK)), FALLBACK);
        assert_eq!(detect(b"", "noext", None), FALLBACK);
    }

    #[test]
    fn only_four_image_types_get_thumbnails() {
        for m in ["image/jpeg", "image/png", "image/gif", "image/webp"] {
            assert!(is_thumbnailable(m));
        }
        assert!(!is_thumbnailable("image/heic"));
    }
}
