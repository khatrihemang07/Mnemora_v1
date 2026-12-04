//! Tells the window, once per burst of writes, that Activity has new rows, and only once they can
//! be read.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager, Runtime};
use tauri_specta::Event;

use crate::ActivityChangedEvent;
use crate::state::{AppState, lock};

/// How long a burst of writes waits before the window is told: one event for the burst.
const DEBOUNCE: Duration = Duration::from_millis(150);

/// Tells the window that Activity has new rows.
#[derive(Clone)]
pub struct Notifier {
    pending: Arc<AtomicBool>,
    /// Returns once no write is in flight, so everything written so far has committed.
    settled: Arc<dyn Fn() + Send + Sync>,
    emit: Arc<dyn Fn() + Send + Sync>,
}

impl Notifier {
    /// A notifier that emits `emit` after `settled` returns. `settled` must not return while a
    /// write is still to commit.
    pub fn new(
        settled: impl Fn() + Send + Sync + 'static,
        emit: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        Self {
            pending: Arc::new(AtomicBool::new(false)),
            settled: Arc::new(settled),
            emit: Arc::new(emit),
        }
    }

    /// A notifier that emits [`ActivityChangedEvent`] on `handle`. Every write through the app's
    /// connection happens while its mutex is held, so taking the mutex waits out a commit.
    pub fn for_app<R: Runtime>(handle: AppHandle<R>) -> Self {
        let waiting = handle.clone();
        Self::new(
            move || {
                if let Some(state) = waiting.try_state::<AppState>() {
                    drop(lock(&state.db));
                }
            },
            move || {
                if let Err(e) = ActivityChangedEvent.emit(&handle) {
                    tracing::warn!(error = %e, "could not emit the Activity event");
                }
            },
        )
    }

    /// A write happened. The change log's hook fires before the write commits, so the event waits
    /// for the writer to finish (and a moment more, to gather a burst): a window that reads at
    /// once would not see the row.
    pub fn notify(&self) {
        if self.pending.swap(true, Ordering::SeqCst) {
            return;
        }
        let this = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(DEBOUNCE);
            (this.settled)();
            this.pending.store(false, Ordering::SeqCst);
            (this.emit)();
        });
    }
}
