//! Attachments' side of the file channel (ADR 0030): what Sync asks of the store while it moves
//! files between devices. Sync never learns what a file is; it names hashes, reads chunks of the
//! ones held and hands over chunks of the ones that arrive. A file part way here sits in
//! `attachments/incoming/` until it is whole, so the next session continues it.

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

use mnemora_core::attach::MAX_FILE_BYTES;
use mnemora_core::blobs::{BlobKind, BlobStore};
use mnemora_core::error::AppResult;
use rusqlite::Connection;

use crate::availability;
use crate::error::AttachmentError;
use crate::store::Store;

/// The largest thumbnail kept (the same bound `adopt_thumb` checks).
const MAX_THUMB_BYTES: u64 = 1024 * 1024;

/// The store, as Sync moves files in and out of it.
pub(crate) struct FileBlobs(pub Store);

impl FileBlobs {
    fn blob(&self, kind: BlobKind, sha: &str) -> Option<PathBuf> {
        match kind {
            BlobKind::File => self.0.blob_path(sha),
            BlobKind::Thumb => self.0.thumb_path(sha),
        }
    }

    fn part(&self, kind: BlobKind, sha: &str) -> Result<PathBuf, AttachmentError> {
        self.0
            .incoming_path(sha, kind == BlobKind::Thumb)
            .ok_or(AttachmentError::Validation("Not a file"))
    }
}

impl BlobStore for FileBlobs {
    fn wanted(&self, conn: &Connection, kind: BlobKind) -> AppResult<Vec<String>> {
        match kind {
            BlobKind::File => availability::wanted(conn, &self.0),
            BlobKind::Thumb => availability::thumbs_wanted(conn, &self.0),
        }
    }

    fn held_len(&self, kind: BlobKind, sha: &str) -> Option<u64> {
        let meta = std::fs::metadata(self.blob(kind, sha)?).ok()?;
        meta.is_file().then_some(meta.len())
    }

    fn read(&self, kind: BlobKind, sha: &str, offset: u64, max: usize) -> AppResult<Vec<u8>> {
        let path = self.blob(kind, sha).ok_or(AttachmentError::NotFound)?;
        let mut file = std::fs::File::open(path).map_err(|_| AttachmentError::NotFound)?;
        file.seek(SeekFrom::Start(offset))
            .map_err(AttachmentError::Io)?;
        let mut out = Vec::new();
        file.take(max as u64)
            .read_to_end(&mut out)
            .map_err(AttachmentError::Io)?;
        Ok(out)
    }

    fn received_len(&self, kind: BlobKind, sha: &str) -> u64 {
        self.part(kind, sha)
            .ok()
            .and_then(|p| std::fs::metadata(p).ok())
            .map_or(0, |m| m.len())
    }

    fn receive(&self, kind: BlobKind, sha: &str, offset: u64, bytes: &[u8]) -> AppResult<()> {
        let path = self.part(kind, sha)?;
        let limit = if kind == BlobKind::Thumb {
            MAX_THUMB_BYTES
        } else {
            MAX_FILE_BYTES
        };
        let Some(end) = offset.checked_add(bytes.len() as u64) else {
            self.discard(kind, sha);
            return Err(AttachmentError::Validation("That piece is out of range").into());
        };
        if end > limit {
            self.discard(kind, sha);
            return Err(AttachmentError::TooLarge { size: end }.into());
        }
        if offset != 0 && offset != self.received_len(kind, sha) {
            return Err(AttachmentError::Validation("That piece is out of order").into());
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(AttachmentError::Io)?;
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(offset == 0)
            .append(offset != 0)
            .open(&path)
            .map_err(AttachmentError::Io)?;
        file.write_all(bytes).map_err(AttachmentError::Io)?;
        Ok(())
    }

    fn finish(&self, kind: BlobKind, sha: &str) -> AppResult<()> {
        let part = self.part(kind, sha)?;
        match kind {
            BlobKind::File => self.0.adopt_part(sha, &part)?,
            BlobKind::Thumb => {
                let bytes = std::fs::read(&part).map_err(AttachmentError::Io);
                let _ = std::fs::remove_file(&part);
                self.0.adopt_thumb(sha, &bytes?)?;
            }
        }
        Ok(())
    }

    fn discard(&self, kind: BlobKind, sha: &str) {
        if let Ok(part) = self.part(kind, sha) {
            let _ = std::fs::remove_file(part);
        }
    }
}

#[cfg(test)]
mod tests {
    use ring::digest::{SHA256, digest};

    use super::*;

    fn sha_of(bytes: &[u8]) -> String {
        digest(&SHA256, bytes)
            .as_ref()
            .iter()
            .fold(String::new(), |mut hex, b| {
                use std::fmt::Write as _;
                let _ = write!(hex, "{b:02x}");
                hex
            })
    }

    fn blobs() -> (FileBlobs, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        (FileBlobs(Store::new(dir.path().join("attachments"))), dir)
    }

    #[test]
    fn a_file_that_arrives_in_pieces_is_checked_and_taken_in_whole() {
        let (b, _dir) = blobs();
        let bytes = b"the plan, in two pieces".to_vec();
        let sha = sha_of(&bytes);
        b.receive(BlobKind::File, &sha, 0, &bytes[..10]).unwrap();
        assert_eq!(b.received_len(BlobKind::File, &sha), 10);
        assert_eq!(b.held_len(BlobKind::File, &sha), None);
        b.receive(BlobKind::File, &sha, 10, &bytes[10..]).unwrap();
        b.finish(BlobKind::File, &sha).unwrap();
        assert_eq!(b.held_len(BlobKind::File, &sha), Some(bytes.len() as u64));
        assert_eq!(b.received_len(BlobKind::File, &sha), 0, "the part is gone");
        assert_eq!(b.read(BlobKind::File, &sha, 4, 4).unwrap(), b"plan");
    }

    #[test]
    fn a_piece_at_the_wrong_offset_is_refused_and_zero_starts_over() {
        let (b, _dir) = blobs();
        let sha = sha_of(b"x");
        b.receive(BlobKind::File, &sha, 0, b"abc").unwrap();
        assert!(b.receive(BlobKind::File, &sha, 5, b"d").is_err());
        b.receive(BlobKind::File, &sha, 0, b"z").unwrap();
        assert_eq!(b.received_len(BlobKind::File, &sha), 1);
    }

    #[test]
    fn a_piece_whose_offset_overflows_is_refused_and_drops_the_part() {
        let (b, _dir) = blobs();
        let sha = sha_of(b"x");
        b.receive(BlobKind::File, &sha, 0, b"abc").unwrap();
        assert!(b.receive(BlobKind::File, &sha, u64::MAX, b"de").is_err());
        assert_eq!(b.received_len(BlobKind::File, &sha), 0);
    }

    #[test]
    fn a_file_that_is_not_what_its_hash_says_is_thrown_away() {
        let (b, _dir) = blobs();
        let sha = sha_of(b"real");
        b.receive(BlobKind::File, &sha, 0, b"fake").unwrap();
        assert!(b.finish(BlobKind::File, &sha).is_err());
        assert_eq!(b.received_len(BlobKind::File, &sha), 0);
        assert_eq!(b.held_len(BlobKind::File, &sha), None);
    }

    #[test]
    fn nothing_but_a_digest_names_a_file() {
        let (b, _dir) = blobs();
        assert!(b.receive(BlobKind::File, "../../x", 0, b"a").is_err());
        assert_eq!(b.held_len(BlobKind::File, "../x"), None);
        assert!(b.read(BlobKind::File, "../x", 0, 1).is_err());
    }
}
