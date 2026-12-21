//! What the `attachment:` URL scheme answers (the webview shows thumbnails and images through
//! it). It serves only files in the attachments folder, by hash, and nothing else: the path is
//! a SHA-256 digest, optionally followed by `.thumb`, and anything that is not one is not found.

use crate::mime::{self, SNIFF_BYTES};
use crate::store::Store;

/// The answer to one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Served {
    /// HTTP status.
    pub status: u16,
    /// `Content-Type`.
    pub content_type: String,
    /// Whether the browser may keep it for good (a hash never names other bytes).
    pub immutable: bool,
    /// The file.
    pub body: Vec<u8>,
}

impl Served {
    /// Every header of the response. Whatever the body holds is shown as data, never as a page:
    /// no sniffing, and a sandboxed policy that runs nothing even if a browser opened it.
    pub fn headers(&self) -> Vec<(&'static str, String)> {
        let mut headers = vec![
            ("Content-Type", self.content_type.clone()),
            ("X-Content-Type-Options", "nosniff".to_owned()),
            ("Content-Security-Policy", "sandbox".to_owned()),
        ];
        if self.immutable {
            // A hash never names other bytes.
            headers.push((
                "Cache-Control",
                "private, max-age=31536000, immutable".to_owned(),
            ));
        }
        headers
    }

    fn not_found() -> Self {
        Self {
            status: 404,
            content_type: "text/plain".to_owned(),
            immutable: false,
            body: Vec::new(),
        }
    }
}

/// Answers a request for `path` (the URL's path, such as `/<sha>` or `/<sha>.thumb`).
///
/// Only images are shown as what they are; any other file is sent as opaque bytes, so nothing a
/// person attached can ever run in the app's window.
pub fn serve(store: &Store, path: &str) -> Served {
    let name = path.trim_start_matches('/');
    let (sha, thumb) = match name.strip_suffix(".thumb") {
        Some(sha) => (sha, true),
        None => (name, false),
    };
    let file = if thumb {
        store.thumb_path(sha)
    } else {
        store.blob_path(sha)
    };
    let Some(Ok(body)) = file.map(std::fs::read) else {
        return Served::not_found();
    };
    let content_type = if thumb {
        "image/jpeg".to_owned()
    } else {
        let found = mime::detect(&body[..body.len().min(SNIFF_BYTES)], "", None);
        if matches!(
            found.as_str(),
            "image/jpeg" | "image/png" | "image/gif" | "image/webp"
        ) {
            found
        } else {
            "application/octet-stream".to_owned()
        }
    };
    Served {
        status: 200,
        content_type,
        immutable: true,
        body,
    }
}

#[cfg(test)]
mod tests {
    use image::ImageFormat;

    use super::*;
    use crate::thumb::fixtures::image_bytes;

    fn store() -> (Store, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        (Store::new(dir.path().join("attachments")), dir)
    }

    #[test]
    fn a_stored_image_and_its_thumbnail_are_served_by_hash() {
        let (store, _dir) = store();
        let png = image_bytes(900, 600, ImageFormat::Png);
        let staged = store.import_bytes("a.png", None, &png).unwrap();
        let full = serve(&store, &format!("/{}", staged.sha256));
        assert_eq!(
            (full.status, full.content_type.as_str()),
            (200, "image/png")
        );
        assert_eq!(full.body, png);
        assert!(full.immutable);
        let small = serve(&store, &format!("/{}.thumb", staged.sha256));
        assert_eq!(
            (small.status, small.content_type.as_str()),
            (200, "image/jpeg")
        );
        assert!(small.body.len() < png.len() || small.body.starts_with(&[0xFF, 0xD8]));
    }

    #[test]
    fn other_files_are_opaque_bytes_so_nothing_attached_can_run() {
        let (store, _dir) = store();
        let staged = store
            .import_bytes("x.html", None, b"<script>alert(1)</script>")
            .unwrap();
        let served = serve(&store, &format!("/{}", staged.sha256));
        assert_eq!(served.content_type, "application/octet-stream");
    }

    #[test]
    fn svg_and_html_are_never_served_as_what_they_claim() {
        let (store, _dir) = store();
        let svg = b"<svg xmlns='http://www.w3.org/2000/svg'><script>alert(1)</script></svg>";
        for name in ["x.svg", "x.html", "x.xhtml"] {
            let staged = store
                .import_bytes(name, Some("image/svg+xml"), svg)
                .unwrap();
            let served = serve(&store, &format!("/{}", staged.sha256));
            assert_eq!(served.content_type, "application/octet-stream", "{name}");
        }
    }

    #[test]
    fn every_answer_carries_nosniff_and_a_sandbox_policy() {
        let (store, _dir) = store();
        let staged = store.import_bytes("a.txt", None, b"hello").unwrap();
        for served in [
            serve(&store, &format!("/{}", staged.sha256)),
            serve(&store, "/nope"),
        ] {
            let headers = served.headers();
            let has = |k: &str, v: &str| headers.iter().any(|(hk, hv)| *hk == k && hv == v);
            assert!(has("X-Content-Type-Options", "nosniff"));
            assert!(has("Content-Security-Policy", "sandbox"));
            assert!(has("Content-Type", &served.content_type));
        }
    }

    #[test]
    fn only_digests_are_found_and_nothing_outside_the_folder_is_ever_read() {
        let (store, dir) = store();
        std::fs::write(dir.path().join("secret.txt"), b"secret").unwrap();
        for bad in [
            "/",
            "/../secret.txt",
            "/..%2Fsecret.txt",
            "/ab/../../secret.txt",
            &format!("/{}", "ab".repeat(31)),
            &format!("/{}", "AB".repeat(32)),
            &format!("/{}.thumb", "ab".repeat(32)),
            &format!("/{}", "ab".repeat(32)),
            &format!("/{}.txt", "ab".repeat(32)),
        ] {
            assert_eq!(serve(&store, bad).status, 404, "{bad}");
        }
    }
}
