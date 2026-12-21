//! Attachments' own errors, mapped into the IPC `AppError` at the crate boundary.

use mnemora_core::error::{AppError, ErrorCode};

/// Why an Attachment operation failed.
#[derive(Debug, thiserror::Error)]
pub enum AttachmentError {
    /// The file is over the 25 MB limit (`size` is what was seen, in bytes).
    #[error("That file is over 25 MB")]
    TooLarge {
        /// Bytes seen before the import stopped.
        size: u64,
    },
    /// The file has no bytes.
    #[error("That file is empty")]
    Empty,
    /// Input broke a rule; the message is shown to the user.
    #[error("{0}")]
    Validation(&'static str),
    /// The Attachment does not exist (or is deleted).
    #[error("That attachment no longer exists")]
    NotFound,
    /// A file could not be read or written.
    #[error("Could not read or write the file")]
    Io(#[from] std::io::Error),
    /// The change-log snapshot could not be built.
    #[error("Could not record the change")]
    Snapshot(#[source] serde_json::Error),
}

impl From<AttachmentError> for AppError {
    fn from(e: AttachmentError) -> Self {
        let code = match &e {
            AttachmentError::TooLarge { .. }
            | AttachmentError::Empty
            | AttachmentError::Validation(_) => ErrorCode::Validation,
            AttachmentError::NotFound => ErrorCode::NotFound,
            AttachmentError::Io(_) => ErrorCode::Io,
            AttachmentError::Snapshot(_) => ErrorCode::Internal,
        };
        let error = Self::new(code, e.to_string());
        match e {
            AttachmentError::Io(source) => error.with_details(source),
            AttachmentError::Snapshot(source) => error.with_details(source),
            AttachmentError::TooLarge { .. } => error.with_details("too_large"),
            _ => error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_to_the_wire_codes_the_ui_relies_on() {
        let big: AppError = AttachmentError::TooLarge { size: 26_000_000 }.into();
        assert_eq!(big.code, ErrorCode::Validation);
        assert_eq!(big.details.as_deref(), Some("too_large"));
        let gone: AppError = AttachmentError::NotFound.into();
        assert_eq!(gone.code, ErrorCode::NotFound);
        let io: AppError = AttachmentError::Io(std::io::Error::other("x")).into();
        assert_eq!(io.code, ErrorCode::Io);
    }
}
