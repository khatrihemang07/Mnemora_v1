//! Which questions are being answered right now, on this device. Whether a question has no answer
//! yet or never got one is not in the Conversation, so Activity reads it from here: a question
//! whose Run is still going reads "answering", not "failed".

use std::sync::{Mutex, PoisonError};

static RUNNING: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// A question marked as being answered, until this is dropped (the Run ends, however it ends).
pub(crate) struct Answering(String);

/// Marks the question `entry_id` as being answered.
pub(crate) fn mark(entry_id: &str) -> Answering {
    RUNNING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(entry_id.to_owned());
    Answering(entry_id.to_owned())
}

/// Whether a Run on this device is answering the question `entry_id`.
pub(crate) fn is_answering(entry_id: &str) -> bool {
    RUNNING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .any(|id| id == entry_id)
}

impl Drop for Answering {
    fn drop(&mut self) {
        let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = running.iter().position(|id| *id == self.0) {
            running.remove(at);
        }
    }
}
