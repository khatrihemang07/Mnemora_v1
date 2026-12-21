//! The contract between Sync and a Module that keeps files beside its records (ADR 0030): the
//! Attachments Module. Sync moves the files after every record, in chunks, and knows nothing of
//! what a file is; the Module says which files it still lacks, hands out the ones it holds and
//! takes in the ones that arrive.
//!
//! A file is named by its SHA-256 (lowercase hex). A [`BlobKind::Thumb`] is the small preview of
//! an image and is sent before any [`BlobKind::File`].

use rusqlite::Connection;

use crate::error::AppResult;

/// What is moved: a file, or the small preview of an image file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BlobKind {
    /// An image's thumbnail (small; sent first).
    Thumb,
    /// The file as it was attached.
    File,
}

/// One device's files, as Sync sees them. Made per use from the connection it is given, so it
/// holds no state of its own: a partly received file lives on disk and a later session
/// continues it.
pub trait BlobStore: Send {
    /// The hashes live rows refer to whose `kind` is not here, in any order.
    fn wanted(&self, conn: &Connection, kind: BlobKind) -> AppResult<Vec<String>>;

    /// The size in bytes of the whole `kind` held for `sha`; `None` when it is not here.
    fn held_len(&self, kind: BlobKind, sha: &str) -> Option<u64>;

    /// Up to `max` bytes of what is held, from `offset`.
    fn read(&self, kind: BlobKind, sha: &str, offset: u64, max: usize) -> AppResult<Vec<u8>>;

    /// How many bytes of `sha` already arrived and are kept for the next session (0 when none).
    fn received_len(&self, kind: BlobKind, sha: &str) -> u64;

    /// Keeps `bytes` that arrived at `offset`. An `offset` of 0 starts over; any other must equal
    /// [`Self::received_len`]. The part is on disk, not in memory.
    fn receive(&self, kind: BlobKind, sha: &str, offset: u64, bytes: &[u8]) -> AppResult<()>;

    /// All of `sha` has arrived: checks it is what its hash says and takes it in. A part that
    /// fails the check is thrown away (so the next session fetches it again) and this errors.
    fn finish(&self, kind: BlobKind, sha: &str) -> AppResult<()>;

    /// Throws away what arrived of `sha` so far.
    fn discard(&self, kind: BlobKind, sha: &str);
}
