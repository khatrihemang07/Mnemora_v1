//! Comments on a Task: the type and the rule that decides whether a body is acceptable.

use serde::Serialize;
use specta::Type;

use crate::error::TodoError;

/// Longest Comment, in characters.
pub const MAX_COMMENT_CHARS: usize = 5000;

/// A note left on a Task. It belongs to the Task row it was written on: for a repeating Task, the
/// current occurrence (completing moves it to the done copy).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Comment {
    /// `UUIDv7`.
    pub id: String,
    /// The Task it is on.
    pub task_id: String,
    /// Text with inline Markdown marks (line breaks allowed), up to 5000 characters.
    pub body: String,
    /// Whether it was changed after it was written.
    pub edited: bool,
    /// When it was written: UTC milliseconds.
    #[specta(type = u32)]
    pub created_at: i64,
    /// When it was last edited: UTC milliseconds.
    #[specta(type = u32)]
    pub updated_at: i64,
}

/// A live Comment with the title of its Task, as the Journal shows it on the day it was written.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct CommentOnDay {
    /// The Comment itself.
    pub comment: Comment,
    /// The title of the Task it is on.
    pub task_title: String,
}

/// A body that is allowed given whether the Comment has files: with at least one Attachment the
/// text may be blank (ADR 0030), without one it needs something visible. Returns it trimmed.
pub fn validate_text(body: &str, has_files: bool) -> Result<&str, TodoError> {
    let body = body.trim();
    if body.is_empty() && !has_files {
        return Err(TodoError::Validation("A comment can't be blank"));
    }
    if body.chars().count() > MAX_COMMENT_CHARS {
        return Err(TodoError::Validation(
            "A comment can be at most 5000 characters",
        ));
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bodies_are_trimmed_multi_line_and_bounded() {
        assert_eq!(validate_text("  hi \t", false).unwrap(), "hi");
        assert_eq!(validate_text("a\n\nb\n", false).unwrap(), "a\n\nb");
        for bad in ["", "  ", "\n\n"] {
            assert!(validate_text(bad, false).is_err(), "{bad:?}");
        }
        assert!(validate_text(&"é".repeat(5000), false).is_ok());
        assert!(validate_text(&"é".repeat(5001), false).is_err());
    }

    #[test]
    fn a_comment_with_a_file_may_have_no_text() {
        assert_eq!(validate_text("  ", true).unwrap(), "");
        assert_eq!(validate_text(" hi ", true).unwrap(), "hi");
        assert!(validate_text("", false).is_err());
        assert!(validate_text(&"é".repeat(5001), true).is_err());
    }
}
