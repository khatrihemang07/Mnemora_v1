//! The file store: files kept once, by the SHA-256 of their bytes, under
//! `attachments/<sha[0..2]>/<sha>` with a `<sha>.thumb.jpg` beside an image (ADR 0030).
//!
//! An import streams the file through the hash into a temporary file in the same folder tree and
//! renames it into place, so a crash never leaves half a file under a real name and the whole
//! file is never held in memory. A file that is already there is not written again. Originals are
//! stored exactly as given; only the thumbnail is a new image.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use mnemora_core::attach::{MAX_FILE_BYTES, StagedFile};
use mnemora_core::paths;
use mnemora_core::util::new_id;
use ring::digest::{Context, SHA256};
use rusqlite::Connection;

use crate::error::AttachmentError;
use crate::mime::{self, SNIFF_BYTES};
use crate::thumb;

/// Longest file name kept, in characters.
const MAX_NAME_CHARS: usize = 200;
/// The folder (under the attachments folder) holding files that are part way here.
pub const INCOMING: &str = "incoming";
/// What an import reads at a time.
const CHUNK: usize = 64 * 1024;

/// The attachments folder of one data directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    /// A store rooted at `dir` (the folder is made on the first import).
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// The store that belongs to the database `conn` is open on; `None` for an in-memory one that
    /// was told nothing.
    pub fn beside(conn: &Connection) -> Option<Self> {
        mnemora_core::db::attachments_dir(conn).map(Self::new)
    }

    /// The folder everything is under.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Where the file with hash `sha` is (or would be); `None` unless `sha` is a real digest.
    pub fn blob_path(&self, sha: &str) -> Option<PathBuf> {
        paths::blob_path(&self.dir, sha)
    }

    /// Where its thumbnail is (or would be).
    pub fn thumb_path(&self, sha: &str) -> Option<PathBuf> {
        paths::thumb_path(&self.dir, sha)
    }

    /// Whether the file is here, whole.
    pub fn has(&self, sha: &str) -> bool {
        self.blob_path(sha).is_some_and(|p| p.is_file())
    }

    /// Whether the thumbnail is here.
    pub fn has_thumb(&self, sha: &str) -> bool {
        self.thumb_path(sha).is_some_and(|p| p.is_file())
    }

    /// Every file held, by hash: what this device has to offer another (the sync "have" list).
    pub fn present(&self) -> Vec<String> {
        let mut found = Vec::new();
        let Ok(top) = std::fs::read_dir(&self.dir) else {
            return found;
        };
        for shard in top.filter_map(Result::ok) {
            let name = shard.file_name();
            let name = name.to_string_lossy();
            if name.len() != 2 || !shard.path().is_dir() {
                continue;
            }
            let Ok(files) = std::fs::read_dir(shard.path()) else {
                continue;
            };
            for file in files.filter_map(Result::ok) {
                let file_name = file.file_name();
                let file_name = file_name.to_string_lossy();
                if paths::is_sha256_hex(&file_name) && file_name.starts_with(&*name) {
                    found.push(file_name.into_owned());
                }
            }
        }
        found.sort();
        found
    }

    /// Every thumbnail held, by the hash of the file it is of.
    pub fn present_thumbs(&self) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        let Ok(top) = std::fs::read_dir(&self.dir) else {
            return found;
        };
        for shard in top.filter_map(Result::ok).filter(|d| d.path().is_dir()) {
            let Ok(files) = std::fs::read_dir(shard.path()) else {
                continue;
            };
            for file in files.filter_map(Result::ok) {
                let name = file.file_name().to_string_lossy().into_owned();
                if let Some(sha) = name.strip_suffix(".thumb.jpg")
                    && paths::is_sha256_hex(sha)
                {
                    found.push(sha.to_owned());
                }
            }
        }
        found.sort();
        found
    }

    /// Imports the file at `path`: its name is the path's last part.
    pub fn import_path(&self, path: &Path) -> Result<StagedFile, AttachmentError> {
        let meta = std::fs::metadata(path)?;
        if !meta.is_file() {
            return Err(AttachmentError::Validation("That isn't a file"));
        }
        // Refuse a big file before reading any of it; the stream checks again as it goes.
        if meta.len() > MAX_FILE_BYTES {
            return Err(AttachmentError::TooLarge { size: meta.len() });
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.import_reader(std::fs::File::open(path)?, &name, None)
    }

    /// Imports bytes the screen holds (a pasted image).
    pub fn import_bytes(
        &self,
        name: &str,
        mime_hint: Option<&str>,
        bytes: &[u8],
    ) -> Result<StagedFile, AttachmentError> {
        if bytes.len() as u64 > MAX_FILE_BYTES {
            return Err(AttachmentError::TooLarge {
                size: bytes.len() as u64,
            });
        }
        self.import_reader(bytes, name, mime_hint)
    }

    /// Streams `reader` into the store, hashing as it goes.
    pub fn import_reader(
        &self,
        mut reader: impl Read,
        name: &str,
        mime_hint: Option<&str>,
    ) -> Result<StagedFile, AttachmentError> {
        let staging = paths::staging_dir(&self.dir);
        std::fs::create_dir_all(&staging)?;
        let part = staging.join(format!("{}.part", new_id()));
        let outcome = Self::stream_to(&mut reader, &part);
        let (sha, size, head) = match outcome {
            Ok(done) => done,
            Err(e) => {
                let _ = std::fs::remove_file(&part);
                return Err(e);
            }
        };
        let dest = self
            .blob_path(&sha)
            .ok_or(AttachmentError::Validation("Not a file"))?;
        if dest.is_file() {
            // Already stored: keep the one copy, and mark it as freshly wanted so the clean-up
            // that frees unreferenced files does not take it right back.
            let _ = std::fs::remove_file(&part);
            touch(&dest);
        } else {
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::rename(&part, &dest).inspect_err(|_| {
                let _ = std::fs::remove_file(&part);
            })?;
        }
        let name = clean_name(name);
        let mime = mime::detect(&head, &name, mime_hint);
        let (width, height, thumb) = self.look(&sha, &dest, &mime);
        Ok(StagedFile {
            sha256: sha,
            name,
            mime,
            size: u32::try_from(size).unwrap_or(u32::MAX),
            width,
            height,
            thumb,
        })
    }

    /// Copies `reader` to `part`, returning the hex hash, the size and the first bytes.
    fn stream_to(
        reader: &mut impl Read,
        part: &Path,
    ) -> Result<(String, u64, Vec<u8>), AttachmentError> {
        let mut file = std::fs::File::create(part)?;
        let mut hash = Context::new(&SHA256);
        let mut buf = vec![0_u8; CHUNK];
        let mut head = Vec::with_capacity(SNIFF_BYTES);
        let mut size = 0_u64;
        loop {
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            size += n as u64;
            if size > MAX_FILE_BYTES {
                return Err(AttachmentError::TooLarge { size });
            }
            if head.len() < SNIFF_BYTES {
                let take = (SNIFF_BYTES - head.len()).min(n);
                head.extend_from_slice(&buf[..take]);
            }
            hash.update(&buf[..n]);
            file.write_all(&buf[..n])?;
        }
        if size == 0 {
            return Err(AttachmentError::Empty);
        }
        // Durable before it takes its real name.
        file.sync_all()?;
        Ok((hex(hash.finish().as_ref()), size, head))
    }

    /// Image size and thumbnail for a stored file, making the thumbnail when it is missing.
    fn look(&self, sha: &str, blob: &Path, mime: &str) -> (Option<u32>, Option<u32>, bool) {
        if !mime::is_thumbnailable(mime) {
            return (None, None, false);
        }
        let Some(thumb_path) = self.thumb_path(sha) else {
            return (None, None, false);
        };
        let looked = if thumb_path.is_file() {
            thumb::dimensions(blob)
        } else {
            thumb::make(blob, &thumb_path)
        };
        let has_thumb = thumb_path.is_file();
        (looked.map(|l| l.width), looked.map(|l| l.height), has_thumb)
    }

    /// Takes a file that arrived from another device into the store, after checking it is what
    /// its hash says (a wrong or cut-short file is refused and nothing is kept). Makes the
    /// thumbnail too when `thumb_for_mime` says it is an image.
    pub fn adopt(&self, sha: &str, bytes: &[u8]) -> Result<(), AttachmentError> {
        let actual = hex(ring::digest::digest(&SHA256, bytes).as_ref());
        if actual != sha || bytes.is_empty() || bytes.len() as u64 > MAX_FILE_BYTES {
            return Err(AttachmentError::Validation(
                "That file did not arrive intact",
            ));
        }
        self.import_bytes("", None, bytes).map(|_| ())
    }

    /// Takes a file that arrived from another device in pieces and was kept at `part`: its
    /// bytes are hashed from disk (never held whole), and only a file that is what `sha` says is
    /// moved into place, with its thumbnail made. On any failure `part` is removed, so the next
    /// session fetches the file again.
    pub fn adopt_part(&self, sha: &str, part: &Path) -> Result<(), AttachmentError> {
        let result = self.adopt_part_inner(sha, part);
        if result.is_err() {
            let _ = std::fs::remove_file(part);
        }
        result
    }

    fn adopt_part_inner(&self, sha: &str, part: &Path) -> Result<(), AttachmentError> {
        const BAD: AttachmentError = AttachmentError::Validation("That file did not arrive intact");
        let dest = self
            .blob_path(sha)
            .ok_or(AttachmentError::Validation("Not a file"))?;
        let mut file = std::fs::File::open(part)?;
        let mut hash = Context::new(&SHA256);
        let mut buf = vec![0_u8; CHUNK];
        let mut head = Vec::with_capacity(SNIFF_BYTES);
        let mut size = 0_u64;
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            size += n as u64;
            if size > MAX_FILE_BYTES {
                return Err(BAD);
            }
            if head.len() < SNIFF_BYTES {
                head.extend_from_slice(&buf[..(SNIFF_BYTES - head.len()).min(n)]);
            }
            hash.update(&buf[..n]);
        }
        if size == 0 || hex(hash.finish().as_ref()) != sha {
            return Err(BAD);
        }
        if dest.is_file() {
            let _ = std::fs::remove_file(part);
            touch(&dest);
        } else {
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::rename(part, &dest)?;
        }
        let mime = mime::detect(&head, "", None);
        self.look(sha, &dest, &mime);
        Ok(())
    }

    /// Where a file or thumbnail that is arriving in pieces is kept until it is whole.
    pub fn incoming_path(&self, sha: &str, thumb: bool) -> Option<PathBuf> {
        paths::is_sha256_hex(sha).then(|| {
            self.dir
                .join(INCOMING)
                .join(format!("{sha}.{}", if thumb { "thumb" } else { "file" }))
        })
    }

    /// Takes a thumbnail that arrived from another device: it must be a small JPEG that decodes.
    /// Its hash is the file's, which the thumbnail cannot prove, so only its shape is checked.
    pub fn adopt_thumb(&self, sha: &str, bytes: &[u8]) -> Result<(), AttachmentError> {
        const MAX_THUMB_BYTES: usize = 1024 * 1024;
        let path = self
            .thumb_path(sha)
            .ok_or(AttachmentError::Validation("Not a file"))?;
        let valid = bytes.len() <= MAX_THUMB_BYTES
            && bytes.starts_with(&[0xFF, 0xD8, 0xFF])
            && image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg).is_ok();
        if !valid {
            return Err(AttachmentError::Validation(
                "That thumbnail did not arrive intact",
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let partial = path.with_extension("partial");
        std::fs::write(&partial, bytes)?;
        std::fs::rename(&partial, &path).inspect_err(|_| {
            let _ = std::fs::remove_file(&partial);
        })?;
        Ok(())
    }

    /// Puts the file where a system app can open it under its own name (an extension is how the
    /// system picks the app, and a hash has none): a copy at `dir/<sha prefix>/<name>`.
    /// Returns that path. The file is never changed.
    pub fn expose(&self, sha: &str, name: &str, dir: &Path) -> Result<PathBuf, AttachmentError> {
        let blob = self
            .blob_path(sha)
            .filter(|p| p.is_file())
            .ok_or(AttachmentError::NotFound)?;
        let folder = dir.join(&sha[..16]);
        std::fs::create_dir_all(&folder)?;
        let target = folder.join(clean_name(name));
        // A copy, never a hard link: an app that saves in place (Preview) would otherwise change
        // the stored file without its hash changing. `std::fs::copy` clones on APFS.
        if !target.exists() {
            std::fs::copy(&blob, &target)?;
        }
        Ok(target)
    }

    /// Removes a file and its thumbnail. Missing files are fine.
    pub fn remove(&self, sha: &str) -> Result<(), AttachmentError> {
        for path in [self.blob_path(sha), self.thumb_path(sha)]
            .into_iter()
            .flatten()
        {
            match std::fs::remove_file(path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }
}

/// Marks a file as just used by moving its modified time to now.
fn touch(path: &Path) {
    if let Ok(file) = std::fs::OpenOptions::new().write(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
}

/// The name a person sees: no folders, no control characters, never empty, never long.
pub fn clean_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let cleaned: String = last.chars().filter(|c| !c.is_control()).collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        return "file".to_owned();
    }
    cleaned.chars().take(MAX_NAME_CHARS).collect()
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::with_capacity(64), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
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

    const HELLO_SHA: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

    #[test]
    fn bytes_are_stored_under_their_hash_and_described() {
        let (store, _dir) = store();
        let staged = store.import_bytes("hello.txt", None, b"hello").unwrap();
        assert_eq!(staged.sha256, HELLO_SHA);
        assert_eq!(
            (staged.name.as_str(), staged.mime.as_str()),
            ("hello.txt", "text/plain")
        );
        assert_eq!((staged.size, staged.width, staged.thumb), (5, None, false));
        let path = store.blob_path(HELLO_SHA).unwrap();
        assert!(path.ends_with(format!("2c/{HELLO_SHA}")));
        assert_eq!(std::fs::read(path).unwrap(), b"hello");
        assert!(store.has(HELLO_SHA));
        assert_eq!(store.present(), [HELLO_SHA]);
    }

    #[test]
    fn a_path_import_is_the_same_file_as_bytes_and_is_stored_once() {
        let (store, dir) = store();
        let src = dir.path().join("note.txt");
        std::fs::write(&src, b"hello").unwrap();
        let first = store.import_path(&src).unwrap();
        let again = store.import_bytes("other-name.md", None, b"hello").unwrap();
        assert_eq!(first.sha256, again.sha256);
        assert_eq!(first.name, "note.txt");
        assert_eq!(again.name, "other-name.md");
        assert_eq!(store.present().len(), 1);
        let staging: Vec<_> = std::fs::read_dir(paths::staging_dir(store.dir()))
            .unwrap()
            .collect();
        assert!(staging.is_empty(), "no temporary file is left behind");
    }

    #[test]
    fn a_file_already_stored_is_not_written_again() {
        let (store, _dir) = store();
        store.import_bytes("a", None, b"hello").unwrap();
        let path = store.blob_path(HELLO_SHA).unwrap();
        let old = SystemTime::now() - std::time::Duration::from_secs(40 * 86_400);
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(old)
            .unwrap();
        let inode = std::fs::metadata(&path).unwrap();
        store.import_bytes("b", None, b"hello").unwrap();
        let after = std::fs::metadata(&path).unwrap();
        // The same file (not replaced), but marked as freshly wanted for the clean-up.
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(inode.ino(), after.ino());
        }
        assert!(after.modified().unwrap() > old + std::time::Duration::from_secs(86_400));
    }

    #[test]
    fn anything_over_25_mb_is_refused_with_a_typed_error_and_nothing_is_kept() {
        let (store, dir) = store();
        let big = vec![7_u8; 25 * 1024 * 1024 + 1];
        let err = store.import_bytes("big", None, &big).unwrap_err();
        assert!(matches!(err, AttachmentError::TooLarge { .. }), "{err:?}");
        let src = dir.path().join("big.bin");
        std::fs::write(&src, &big).unwrap();
        let err = store.import_path(&src).unwrap_err();
        assert!(matches!(err, AttachmentError::TooLarge { size } if size == big.len() as u64));
        // A stream whose length was not known up front stops at the limit too.
        let err = store
            .import_reader(std::io::repeat(1).take(30 * 1024 * 1024), "x", None)
            .unwrap_err();
        assert!(matches!(err, AttachmentError::TooLarge { .. }));
        assert!(store.present().is_empty());
        let staging: Vec<_> = std::fs::read_dir(paths::staging_dir(store.dir()))
            .unwrap()
            .collect();
        assert!(staging.is_empty());
        // Exactly 25 MB is fine.
        let max = vec![9_u8; 25 * 1024 * 1024];
        assert!(store.import_bytes("max", None, &max).is_ok());
    }

    #[test]
    fn an_empty_file_or_a_folder_is_refused() {
        let (store, dir) = store();
        assert!(matches!(
            store.import_bytes("x", None, b""),
            Err(AttachmentError::Empty)
        ));
        assert!(matches!(
            store.import_path(dir.path()),
            Err(AttachmentError::Validation(_))
        ));
        assert!(store.import_path(&dir.path().join("missing")).is_err());
    }

    #[test]
    fn an_image_gets_its_size_and_a_thumbnail_and_the_original_is_byte_identical() {
        let (store, _dir) = store();
        let original = image_bytes(1600, 900, ImageFormat::Jpeg);
        let staged = store
            .import_bytes("Screenshot.PNG", Some("image/png"), &original)
            .unwrap();
        // Magic bytes win over the name and the hint.
        assert_eq!(staged.mime, "image/jpeg");
        assert_eq!(
            (staged.width, staged.height, staged.thumb),
            (Some(1600), Some(900), true)
        );
        assert_eq!(
            std::fs::read(store.blob_path(&staged.sha256).unwrap()).unwrap(),
            original
        );
        let thumb = image::open(store.thumb_path(&staged.sha256).unwrap()).unwrap();
        assert_eq!((thumb.width(), thumb.height()), (512, 288));
        // Importing it again keeps its size and thumbnail in the answer.
        let again = store.import_bytes("again.jpg", None, &original).unwrap();
        assert_eq!(
            (again.width, again.height, again.thumb),
            (Some(1600), Some(900), true)
        );
    }

    #[test]
    fn a_heic_photo_is_a_plain_file_without_a_thumbnail() {
        let (store, _dir) = store();
        let mut heic = b"\0\0\0\x18ftypheic".to_vec();
        heic.extend_from_slice(&[1; 100]);
        let staged = store.import_bytes("IMG_1.HEIC", None, &heic).unwrap();
        assert_eq!(staged.mime, "image/heic");
        assert_eq!((staged.width, staged.thumb), (None, false));
    }

    #[test]
    fn a_broken_image_is_kept_as_a_file_without_a_thumbnail() {
        let (store, _dir) = store();
        let mut broken = vec![0xFF, 0xD8, 0xFF, 0xE0];
        broken.extend_from_slice(&[0; 50]);
        let staged = store.import_bytes("bad.jpg", None, &broken).unwrap();
        assert_eq!(staged.mime, "image/jpeg");
        assert_eq!((staged.width, staged.thumb), (None, false));
        assert!(store.has(&staged.sha256));
    }

    #[test]
    fn names_lose_folders_and_control_characters_and_are_never_empty() {
        assert_eq!(clean_name("../../etc/passwd"), "passwd");
        assert_eq!(clean_name("C:\\Users\\me\\photo.jpg"), "photo.jpg");
        assert_eq!(clean_name("  a\nb\t.txt "), "ab.txt");
        assert_eq!(clean_name(""), "file");
        assert_eq!(clean_name(".."), "file");
        assert_eq!(clean_name(&"x".repeat(500)).chars().count(), MAX_NAME_CHARS);
    }

    #[test]
    fn a_file_from_another_device_is_adopted_only_if_it_matches_its_hash() {
        let (store, _dir) = store();
        assert!(store.adopt(HELLO_SHA, b"hellO").is_err());
        assert!(!store.has(HELLO_SHA));
        store.adopt(HELLO_SHA, b"hello").unwrap();
        assert!(store.has(HELLO_SHA));
    }

    #[test]
    fn a_thumbnail_from_another_device_is_adopted_only_if_it_is_a_real_small_jpeg() {
        let (store, _dir) = store();
        let sha = "ab".repeat(32);
        let jpeg = image_bytes(30, 20, ImageFormat::Jpeg);
        assert!(store.adopt_thumb(&sha, b"not a jpeg").is_err());
        assert!(store.adopt_thumb(&sha, &jpeg[..20]).is_err());
        assert!(store.adopt_thumb("../x", &jpeg).is_err());
        assert!(!store.has_thumb(&sha));
        store.adopt_thumb(&sha, &jpeg).unwrap();
        assert!(store.has_thumb(&sha) && !store.has(&sha));
        assert_eq!(store.present_thumbs(), [sha]);
        assert!(store.present().is_empty(), "a thumbnail is not a file");
    }

    #[test]
    fn a_file_is_exposed_under_its_own_name_and_one_that_is_not_here_is_not_found() {
        let (store, dir) = store();
        let staged = store
            .import_bytes("Plan.pdf", None, b"%PDF-1.4 plan")
            .unwrap();
        let open = dir.path().join("open");
        let path = store.expose(&staged.sha256, "../Plan.pdf", &open).unwrap();
        assert!(path.starts_with(&open) && path.ends_with("Plan.pdf"));
        assert_eq!(std::fs::read(&path).unwrap(), b"%PDF-1.4 plan");
        assert_eq!(
            store.expose(&staged.sha256, "Plan.pdf", &open).unwrap(),
            path
        );
        let missing = store.expose(&"ab".repeat(32), "x", &open);
        assert!(matches!(missing, Err(AttachmentError::NotFound)));
        assert!(store.expose("nope", "x", &open).is_err());
    }

    #[test]
    fn writing_to_an_exposed_file_leaves_the_stored_one_intact() {
        let (store, dir) = store();
        let staged = store.import_bytes("Plan.txt", None, b"original").unwrap();
        let path = store
            .expose(&staged.sha256, "Plan.txt", &dir.path().join("open"))
            .unwrap();
        std::fs::write(&path, b"edited in place").unwrap();
        let blob = store.blob_path(&staged.sha256).unwrap();
        assert_eq!(std::fs::read(blob).unwrap(), b"original");
    }

    #[test]
    fn remove_takes_the_file_and_its_thumbnail_and_a_bad_hash_names_no_path() {
        let (store, _dir) = store();
        let staged = store
            .import_bytes("p.png", None, &image_bytes(20, 20, ImageFormat::Png))
            .unwrap();
        assert!(store.has_thumb(&staged.sha256));
        store.remove(&staged.sha256).unwrap();
        assert!(!store.has(&staged.sha256) && !store.has_thumb(&staged.sha256));
        store.remove(&staged.sha256).unwrap();
        assert!(store.blob_path("../x").is_none());
        assert!(store.remove("../../x").is_ok());
    }
}
