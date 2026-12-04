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

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::mpsc;

    use mnemora_core::changelog::{self, Change, ChangeOp};
    use mnemora_core::db::{self, Connection, migrate};
    use mnemora_core::module::CoreModule;
    use serde_json::json;

    use super::*;

    const SLOW_COMMIT: Duration = Duration::from_millis(400);

    fn rows(conn: &Connection) -> i64 {
        conn.query_row("SELECT COUNT(*) FROM change_log", [], |r| r.get(0))
            .unwrap()
    }

    /// A writer whose commit takes far longer than the debounce, and a second connection (the
    /// window's read) that counts the rows it can see at the moment the event fires.
    fn rows_readable_when_the_event_fires(wait_for_the_writer: bool) -> i64 {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.db");
        let mut conn = db::open(&path).unwrap();
        migrate::run(&mut conn, &[&CoreModule], dir.path()).unwrap();
        let reader = Mutex::new(db::open(&path).unwrap());
        let writer = Arc::new(Mutex::new(conn));

        let (sent, fired) = mpsc::channel();
        let gate = Arc::clone(&writer);
        let notifier = Notifier::new(
            move || {
                if wait_for_the_writer {
                    drop(lock(&gate));
                }
            },
            move || {
                sent.send(rows(&lock(&reader))).unwrap();
            },
        );
        db::on_change_log_write(&lock(&writer), move || notifier.notify()).unwrap();

        let slow = Arc::clone(&writer);
        let write = std::thread::spawn(move || {
            let mut conn = lock(&slow);
            let tx = conn.transaction().unwrap();
            changelog::record(
                &tx,
                &Change {
                    module: "demo".into(),
                    entity: "thing".into(),
                    entity_id: "t1".into(),
                    op: ChangeOp::Create,
                    session_id: None,
                    snapshot: json!({"title": "T"}),
                },
            )
            .unwrap();
            std::thread::sleep(SLOW_COMMIT);
            tx.commit().unwrap();
        });
        let seen = fired.recv_timeout(Duration::from_secs(5)).unwrap();
        write.join().unwrap();
        seen
    }

    #[test]
    fn a_slow_commit_cannot_fire_the_event_before_the_row_is_readable() {
        assert_eq!(rows_readable_when_the_event_fires(true), 1);
    }

    #[test]
    fn without_waiting_for_the_writer_the_event_would_beat_the_commit() {
        assert_eq!(rows_readable_when_the_event_fires(false), 0);
    }
}
