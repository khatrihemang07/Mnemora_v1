//! One open connection to a paired device. It starts a session when it opens, answers the other
//! device's sessions, and starts another when told to (new local changes, "Sync now"). Between
//! sessions it just waits, which is what keeps the connection "open and pushing".
//!
//! Each session is a fresh [`Session`]: a side that has something to say sends its Hello, and a
//! side that is idle and receives a Hello answers with its own. When both start at once the two
//! Hellos simply cross. Database work runs on blocking threads, one batch per transaction.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use super::shared::Shared;
use super::status::Progress;
use super::{Host, blocking};
use crate::blobs::Blobs;
use crate::error::SyncError;
use crate::net::NetTransport;
use crate::peer_state;
use crate::session::{Session, SessionStats};
use crate::transport::Transport;
use crate::wire::Message;

/// What the supervisor can ask of a connection.
#[derive(Debug)]
pub(super) enum ConnCmd {
    /// Start a session now (or right after the running one).
    Round,
    /// Close the connection.
    Close,
    /// Start a session now, a fresh one even if one is running, and say when it has finished:
    /// this device is leaving and what it wrote just before must reach the other side.
    Farewell(tokio::sync::oneshot::Sender<()>),
}

/// Why a session starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RoundKind {
    /// Something asked for it, or the other device did: the Devices tab shows "Syncing".
    Real,
    /// Only a check that the line is alive: it does not announce itself to the Devices tab (it
    /// would flicker "Syncing" every half minute); [`Conn::finish`] speaks up if it moved anything.
    Heartbeat,
}

/// What a connection tells the supervisor.
#[derive(Debug)]
pub(super) struct RoundDone {
    pub peer: String,
    /// Records the session stored, the line it wrote in Activity or Activity it took in: news
    /// for the other devices (see `news`).
    pub received: usize,
}

/// How much of what a session did is news to the other devices. Nothing hooks the sync
/// connection's own writes, so the supervisor is told: stored records, the line this device wrote
/// in Activity and Activity that merely arrived (a device the sender cannot reach may be reached
/// from here). A round that brought nothing new ends the chain; Activity is written once, so
/// passing it on cannot go round for ever.
fn news(stats: &SessionStats) -> usize {
    stats.received + stats.sync_log + usize::from(stats.logged)
}

pub(super) struct Conn {
    pub shared: Arc<Shared>,
    pub peer: String,
    pub transport: NetTransport,
    pub cmds: UnboundedReceiver<ConnCmd>,
    pub done: UnboundedSender<RoundDone>,
    /// Stay open after a session; off for a "Sync now" with Sync automatically off.
    pub keep_open: bool,
    /// This connection already took the first-merge backup (or none was due).
    pub backed_up: bool,
    /// The file exchange that follows each round of records; made when the connection runs.
    pub blobs: Option<Blobs>,
    /// A session or file exchange that hears nothing for this long is given up on and the
    /// connection is closed.
    pub silence: Duration,
    /// Idle this long, the connection starts a session to check the line is alive.
    pub heartbeat: Duration,
}

impl Conn {
    fn host(&self) -> &Arc<dyn Host> {
        &self.shared.host
    }

    fn new_session(&self) -> Session {
        self.shared.sessions.fetch_add(1, Ordering::SeqCst);
        let host = self.host();
        Session::new(self.shared.me.clone(), host.registry(), host.bus()).named(&host.device_name())
    }

    /// Runs `f` on the file exchange, on a blocking thread (it reads and writes files), and sends
    /// what it answers.
    async fn blobs_do(
        &mut self,
        f: impl FnOnce(&mut Blobs, &rusqlite::Connection) -> Result<Vec<Message>, SyncError>
        + Send
        + 'static,
    ) -> Result<(), SyncError> {
        let Some(mut blobs) = self.blobs.take() else {
            return Ok(());
        };
        let (blobs, replies) = blocking(self.host(), move |conn| {
            let replies = f(&mut blobs, conn)?;
            Ok((blobs, replies))
        })
        .await?;
        self.blobs = Some(blobs);
        for reply in replies {
            self.transport.send(reply)?;
        }
        Ok(())
    }

    /// No file exchange is under way: nothing to move, or it is finished.
    fn blobs_idle(&self) -> bool {
        self.blobs.as_ref().is_none_or(Blobs::is_done)
    }

    /// Whether the Devices tab shows a session running with this device.
    fn showing_syncing(&self) -> bool {
        self.shared
            .snapshot()
            .get(&self.peer)
            .is_some_and(|l| l.syncing)
    }

    /// Starts a session of `kind` by sending our Hello.
    async fn start_round(&mut self, kind: RoundKind) -> Result<Session, SyncError> {
        // Records first: no file chunk is sent while a round runs.
        if let Some(blobs) = self.blobs.as_mut() {
            blobs.round_started();
        }
        // A device forgotten while this connection was open gets nothing more from it.
        let peer = self.peer.clone();
        let paired = blocking(self.host(), move |conn| {
            Ok(crate::peers::is_paired(conn, &peer)?)
        })
        .await?;
        if !paired {
            return Err(SyncError::Disconnected);
        }
        let session = self.new_session();
        let (session, hello) = blocking(self.host(), move |conn| {
            let mut session = session;
            let hello = session.hello(conn)?;
            Ok((session, hello))
        })
        .await?;
        self.transport.send(hello)?;
        if kind == RoundKind::Real {
            self.shared.update(&self.peer, true, |l| {
                l.syncing = true;
                l.progress = None;
            });
        }
        Ok(session)
    }

    /// A device introduced by another member has never been merged with this one: its first
    /// records are preceded by a backup (the pairing backup covers devices paired directly). A
    /// failed backup ends the session before anything is applied; the next one tries again.
    async fn back_up_before_first_records(&mut self) -> Result<(), SyncError> {
        let (me, peer) = (self.shared.me.clone(), self.peer.clone());
        let due = blocking(self.host(), move |conn| {
            Ok(peer_state::needs_first_backup(conn, &me, &peer)?)
        })
        .await?;
        if due {
            let host = Arc::clone(self.host());
            tokio::task::spawn_blocking(move || host.backup())
                .await
                .map_err(|e| SyncError::Protocol(format!("a backup task failed: {e}")))??;
            tracing::info!(target: "sync", "backed up before the first records of an introduced device");
        }
        self.backed_up = true;
        Ok(())
    }

    /// Feeds `message` to the session, sends what it answers and reports progress. Returns the
    /// session while it still has work to do.
    async fn feed(
        &mut self,
        session: Session,
        message: Message,
    ) -> Result<Option<Session>, SyncError> {
        if !self.backed_up
            && matches!(&message, Message::Batch { records, .. } if !records.is_empty())
        {
            self.back_up_before_first_records().await?;
        }
        if matches!(&message, Message::Batch { records, .. } if !records.is_empty())
            && !self.showing_syncing()
        {
            // A quiet session (a heartbeat) that turned out to carry records.
            self.shared.update(&self.peer, true, |l| l.syncing = true);
        }
        let (session, replies) = blocking(self.host(), move |conn| {
            let mut session = session;
            let replies = session.handle(conn, message)?;
            Ok((session, replies))
        })
        .await?;
        for reply in replies {
            self.transport.send(reply)?;
        }
        if session.is_done() {
            let negotiated = session.blobs_negotiated();
            self.finish(session.stats().clone()).await?;
            // The records are all here and gone: now, and only now, the files.
            self.blobs_do(move |blobs, conn| blobs.round_finished(conn, negotiated))
                .await?;
            return Ok(None);
        }
        let (done, total) = session.progress();
        self.shared.update(&self.peer, false, |l| {
            l.progress = Some(Progress {
                done: u32::try_from(done).unwrap_or(u32::MAX),
                total: u32::try_from(total).unwrap_or(u32::MAX),
            });
        });
        Ok(Some(session))
    }

    async fn finish(&mut self, stats: SessionStats) -> Result<(), SyncError> {
        let peer = self.peer.clone();
        let (received, sent) = (stats.received, stats.sent);
        blocking(self.host(), move |conn| {
            Ok(peer_state::finished(conn, &peer, received, sent)?)
        })
        .await?;
        tracing::info!(target: "sync", received, sent, "session finished");
        // An empty session over a connection that showed nothing running changes nothing visible.
        let unchanged = !self.showing_syncing() && received + sent == 0;
        if !unchanged {
            self.shared.update(&self.peer, true, |l| {
                l.syncing = false;
                l.progress = None;
            });
        }
        let _ = self.done.send(RoundDone {
            peer: self.peer.clone(),
            received: news(&stats),
        });
        Ok(())
    }
}

/// Runs the connection until it ends. `Ok` means it was closed on purpose; an error means the
/// line was lost or the other device sent something unusable.
pub(super) async fn run(mut conn: Conn) -> Result<(), SyncError> {
    conn.blobs = Some(Blobs::new(conn.host().registry(), conn.host().bus()));
    let mut round = Some(conn.start_round(RoundKind::Real).await?);
    // The session to start once the running one ends, and whether it is only a heartbeat (when
    // anything else wants one, it is a real one).
    let mut next: Option<RoundKind> = None;
    // A farewell asked for: waiting for the next session to start, and the session it started.
    let mut farewell = None;
    let mut farewell_round: Option<tokio::sync::oneshot::Sender<()>> = None;
    loop {
        tokio::select! {
            message = conn.transport.recv() => {
                let message = message?;
                if message.is_blob() {
                    // The file exchange has its own state; a record round does not see it.
                    conn.blobs_do(move |blobs, c| blobs.handle(c, message)).await?;
                } else {
                    let session = match round.take() {
                        Some(session) => session,
                        // Idle and spoken to: answer with our own Hello, then deal with theirs.
                        None if matches!(message, Message::Hello { .. }) => {
                            // Perhaps only a heartbeat: `feed` marks it syncing once records come.
                            conn.start_round(RoundKind::Heartbeat).await?
                        }
                        None => {
                            return Err(SyncError::Protocol("a message out of turn".into()));
                        }
                    };
                    round = conn.feed(session, message).await?;
                }
            }
            cmd = conn.cmds.recv() => match cmd {
                Some(ConnCmd::Round) => next = Some(RoundKind::Real),
                Some(ConnCmd::Farewell(tx)) => {
                    next = Some(RoundKind::Real);
                    farewell = Some(tx);
                }
                // Between two messages: a record batch is applied whole or not at all, and what
                // arrived of a file stays on disk (`incoming/`) for the next connection to resume.
                Some(ConnCmd::Close) | None => return Ok(()),
            },
            // Nothing heard or said for a while: ask for a session. If the other end is gone it
            // never answers and the branch below gives the connection up, so the device is shown
            // as away and its next connection is accepted.
            () = tokio::time::sleep(conn.heartbeat), if round.is_none() && conn.keep_open && conn.blobs_idle() => {
                next.get_or_insert(RoundKind::Heartbeat);
            }
            () = tokio::time::sleep(conn.silence), if round.is_some() => {
                return Err(SyncError::Disconnected);
            }
            // The other device went quiet in the middle of the files: the line is as good as dead.
            // Closing it (what arrived of files is kept and resumes) frees this device to take
            // the other's next connection; a half-dead one with a chunk unanswered would
            // otherwise be held until the kernel gives up on it, minutes later, because TCP
            // keepalive does not probe a line that has unacknowledged data.
            () = tokio::time::sleep(conn.silence), if round.is_none() && !conn.blobs_idle() => {
                if let Some(blobs) = conn.blobs.as_mut() {
                    blobs.abandon();
                }
                return Err(SyncError::Disconnected);
            }
        }
        if round.is_none() {
            if let Some(tx) = farewell_round.take() {
                let _ = tx.send(());
            }
            if !conn.keep_open && farewell.is_none() && conn.blobs_idle() {
                return Ok(());
            }
            if let Some(kind) = next.take() {
                // Only a session that starts now carries what was written before the farewell.
                round = Some(conn.start_round(kind).await?);
                farewell_round = farewell.take();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_that_merely_arrived_is_news_and_an_empty_round_is_not() {
        assert_eq!(news(&SessionStats::default()), 0);
        let only_activity = SessionStats {
            sync_log: 2,
            ..SessionStats::default()
        };
        assert!(news(&only_activity) > 0);
        let logged = SessionStats {
            logged: true,
            ..SessionStats::default()
        };
        assert!(news(&logged) > 0);
    }
}
