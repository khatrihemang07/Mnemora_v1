//! The Attachments Module: files on Comments, Entries and Task notes, kept once by the hash of
//! their bytes (ADR 0030).

#![forbid(unsafe_code)]

mod error;
mod mime;
mod store;
mod thumb;

pub use error::AttachmentError;
pub use store::Store;
