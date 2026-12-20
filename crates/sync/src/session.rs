//! One sync exchange between two devices, as a state machine that does no I/O of its own.
//!
//! Both sides say Hello with their version vector, then each streams what the other lacks in
//! batches, waiting for an Ack after every batch (so neither side buffers a whole database).
//! Each received batch is applied in one transaction that also advances the vector, so a
//! dropped connection costs at most the batch in flight and the next session resumes from the
//! vector. A driver ([`Endpoint`]) moves messages between a session and a [`Transport`].

use std::collections::BTreeSet;

use std::collections::BTreeMap;

use mnemora_core::events::{
    ConflictsRaised, DeviceRenamed, EntryDeletedRemotely, EventBus, ListsMerged, RemoteChanged,
    RemoteSessionEnded, SettingsChanged, TaskDeletedRemotely,
};
use mnemora_core::syncable::SyncEvent;
use rusqlite::Connection;

use crate::apply::apply_batch;
use crate::blobs::Blobs;
use crate::error::SyncError;
use crate::peers;
use crate::registry::Registry;
use crate::resolutions;
use crate::stream::{Cursor, next_batch, pending};
use crate::sync_log::{self, Local, Part};
use crate::transport::Transport;
use crate::vector;
use crate::wire::{Message, Vector};

/// What a session moved.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SessionStats {
    /// Records sent to the other device.
    pub sent: usize,
    /// Records received and stored.
    pub received: usize,
    /// Modules whose data the session changed here.
    pub changed: BTreeSet<String>,
    /// Sync log records the session received. They are not counted in `received` (nor are those
    /// it sent in `sent`): a sync that moved only those is quiet.
    pub sync_log: usize,
    /// This device wrote the session's line in the Sync log.
    pub logged: bool,
}

/// Whether each device can move files after the records.
#[derive(Debug, Default)]
struct FileCapability {
    here: bool,
    there: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Outbound {
    /// Waiting for the other device's Hello.
    Idle,
    /// A batch is out; `last` says whether it ends the stream.
    AwaitingAck { last: bool },
    /// Everything was sent and acknowledged.
    Finished,
}

/// One exchange with one other device. Created through `SyncRuntime::session`, which refuses
/// while Sync is off.
pub struct Session {
    me: String,
    registry: Registry,
    bus: EventBus,
    peer: Option<(String, Vector)>,
    /// This device keeps files it can move (told in its Hello), and the peer said it can too.
    blobs: FileCapability,
    cursor: Cursor,
    outbound: Outbound,
    inbound_done: bool,
    stats: SessionStats,
    /// Records the other side said it will send, and this side will send.
    in_total: usize,
    out_total: usize,
    /// Records of the batch in flight, counted once acknowledged.
    in_flight: usize,
    acked: usize,
    announced: bool,
    first_sent: bool,
    /// The id of this session's "Order & preferences" line.
    fold: String,
    /// This device's name, for what it logs.
    name: String,
    /// Records moved by Module and kind (not Activity), both ways, for the Sync log breakdown.
    moved: BTreeMap<(String, String), i64>,
}

impl Session {
    pub(crate) fn new(me: String, registry: Registry, bus: EventBus) -> Self {
        Self {
            me,
            registry,
            bus,
            peer: None,
            blobs: FileCapability::default(),
            cursor: Cursor::default(),
            outbound: Outbound::Idle,
            inbound_done: false,
            stats: SessionStats::default(),
            in_total: 0,
            out_total: 0,
            in_flight: 0,
            acked: 0,
            announced: false,
            first_sent: false,
            fold: mnemora_core::util::new_id(),
            name: String::new(),
            moved: BTreeMap::new(),
        }
    }

    /// Signs what the session logs with this device's name.
    #[must_use]
    pub fn named(mut self, name: &str) -> Self {
        name.clone_into(&mut self.name);
        self
    }

    /// The message that opens the exchange.
    pub fn hello(&mut self, conn: &Connection) -> Result<Message, SyncError> {
        self.blobs.here = self.registry.blobs(conn).is_some();
        Ok(Message::Hello {
            device: self.me.clone(),
            vector: vector::all(conn, &self.registry, &self.me)?,
            blobs: self.blobs.here,
        })
    }

    /// Both devices can move files after the records (ADR 0030). Known once the peer has said
    /// Hello.
    pub fn blobs_negotiated(&self) -> bool {
        self.blobs.here && self.blobs.there
    }

    /// The file exchange that follows this session's records.
    pub fn blobs(&self) -> Blobs {
        Blobs::new(self.registry.clone(), self.bus.clone())
    }

    /// The device id of the other side, once it has said Hello.
    pub fn peer(&self) -> Option<&str> {
        self.peer.as_ref().map(|p| p.0.as_str())
    }

    /// Everything was sent, acknowledged and received.
    pub fn is_done(&self) -> bool {
        self.inbound_done && self.outbound == Outbound::Finished
    }

    /// How far the exchange has got: records moved (either way) of the records it will move.
    pub fn progress(&self) -> (usize, usize) {
        (
            self.stats.received + self.acked,
            self.in_total + self.out_total,
        )
    }

    /// What has moved so far.
    pub fn stats(&self) -> &SessionStats {
        &self.stats
    }

    /// Reacts to a message from the other device; returns what to send back. An error leaves
    /// the database as it was before that message.
    pub fn handle(
        &mut self,
        conn: &Connection,
        message: Message,
    ) -> Result<Vec<Message>, SyncError> {
        let replies = self.step(conn, message)?;
        self.announce_end(conn);
        Ok(replies)
    }

    /// Tells the bus once, when the exchange is over, which Modules it changed.
    fn announce_end(&mut self, conn: &Connection) {
        if self.is_done() && !self.announced {
            self.announced = true;
            self.log(conn);
            if !self.stats.changed.is_empty() {
                self.bus.publish(&RemoteSessionEnded {
                    modules: self.stats.changed.iter().cloned().collect(),
                });
            }
        }
    }

    /// Writes the session's line in the Sync log, if this device is the one that does and the session
    /// moved anything. A failure costs the line, never the session.
    fn log(&mut self, conn: &Connection) {
        let Some((peer, _)) = &self.peer else {
            return;
        };
        let parts: Vec<Part> = self
            .moved
            .iter()
            .map(|((m, e), n)| Part {
                m: m.clone(),
                e: e.clone(),
                n: *n,
            })
            .collect();
        let local = Local {
            device: &self.me,
            name: &self.name,
        };
        let n_in = i64::try_from(self.stats.received).unwrap_or(i64::MAX);
        let n_out = i64::try_from(self.stats.sent).unwrap_or(i64::MAX);
        match sync_log::log_session(conn, local, peer, n_in, n_out, parts) {
            Ok(made) => {
                if made {
                    self.stats.logged = true;
                    self.bus.publish(&RemoteChanged {
                        module: crate::MODULE_ID.to_owned(),
                    });
                }
            }
            Err(e) => {
                tracing::warn!(target: "sync", error = %e, "could not log the session");
            }
        }
    }

    fn step(&mut self, conn: &Connection, message: Message) -> Result<Vec<Message>, SyncError> {
        match message {
            Message::Hello {
                device,
                vector,
                blobs,
            } => {
                if self.peer.is_some() || self.outbound != Outbound::Idle {
                    return Err(SyncError::Protocol("a second Hello".into()));
                }
                if device == self.me {
                    return Err(SyncError::Protocol(
                        "this device is talking to itself".into(),
                    ));
                }
                self.out_total = pending(conn, &self.registry, &self.me, &vector)?;
                self.peer = Some((device, vector));
                self.blobs.there = blobs;
                Ok(vec![self.next_outbound(conn)?])
            }
            Message::Batch {
                records,
                last,
                total,
            } => {
                if self.peer.is_none() || self.inbound_done {
                    return Err(SyncError::Protocol("a batch out of turn".into()));
                }
                if let Some(total) = total {
                    self.in_total = total;
                }
                let applied = apply_batch(conn, &self.registry, &self.me, records)?;
                for (module, entity) in &applied.moved {
                    if entity == sync_log::ENTITY {
                        self.stats.sync_log += 1;
                    } else {
                        self.stats.received += 1;
                        *self
                            .moved
                            .entry((module.clone(), entity.clone()))
                            .or_default() += 1;
                    }
                }
                if let Some((peer, _)) = &self.peer {
                    resolutions::fold_add(conn, &self.fold, peer, &applied.folded)?;
                }
                // First, so a screen on a List that merged away is moved before it refreshes and
                // finds the List gone.
                self.announce(conn, applied.events);
                for module in &applied.changed {
                    self.bus.publish(&RemoteChanged {
                        module: module.clone(),
                    });
                }
                self.stats.changed.extend(applied.changed);
                self.inbound_done = last;
                Ok(vec![Message::Ack])
            }
            Message::BlobWant { .. }
            | Message::BlobData { .. }
            | Message::BlobAck { .. }
            | Message::BlobDone => Err(SyncError::Protocol(
                "a file message reached the record session".into(),
            )),
            Message::Ack => match self.outbound {
                Outbound::AwaitingAck { last: true } => {
                    self.acked += self.in_flight;
                    self.in_flight = 0;
                    self.outbound = Outbound::Finished;
                    Ok(Vec::new())
                }
                Outbound::AwaitingAck { last: false } => {
                    self.acked += self.in_flight;
                    Ok(vec![self.next_outbound(conn)?])
                }
                _ => Err(SyncError::Protocol("an Ack out of turn".into())),
            },
        }
    }

    /// Turns what the Modules reported into events for the app: Preferences that changed, and
    /// Lists that merged (named after the other device when it is a paired one).
    fn announce(&self, conn: &Connection, events: Vec<SyncEvent>) {
        let mut settings: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut raised = 0_u32;
        for event in events {
            match event {
                SyncEvent::SettingChanged { module, key } => {
                    settings.entry(module).or_default().push(key);
                }
                SyncEvent::ListsMerged {
                    from_id,
                    from_name,
                    from_device,
                    into_id,
                    into_name,
                    into_device,
                } => {
                    // The device that is not this one: the survivor's, else the other List's.
                    let other = [into_device, from_device]
                        .into_iter()
                        .flatten()
                        .find(|d| *d != self.me);
                    let device = other.and_then(|d| peers::name_of(conn, &d).ok().flatten());
                    tracing::debug!(target: "sync", "two Lists with the same name merged");
                    self.bus.publish(&ListsMerged {
                        from_id,
                        from_name,
                        into_id,
                        into_name,
                        device,
                    });
                }
                SyncEvent::ConflictRaised { .. } => {
                    raised += 1;
                    tracing::debug!(target: "sync", "a text clash was recorded");
                }
                SyncEvent::ConflictAutoResolved { .. } => {
                    tracing::debug!(target: "sync", "a text clash was resolved on its own");
                }
                SyncEvent::TaskDeleted {
                    task_id,
                    title,
                    device,
                } => {
                    // The origin's id was put in `device` by the engine; a name if it is paired.
                    let device = device
                        .filter(|d| *d != self.me)
                        .and_then(|d| peers::name_of(conn, &d).ok().flatten());
                    tracing::debug!(target: "sync", "a Task was deleted on another device");
                    self.bus.publish(&TaskDeletedRemotely {
                        task_id,
                        title,
                        device,
                    });
                }
                SyncEvent::TaskToInbox { .. } => {
                    tracing::debug!(target: "sync", "a Task went to the Inbox: its List is gone");
                }
                SyncEvent::EntryDeleted {
                    entry_id,
                    page_date,
                    device,
                } => {
                    let device = device
                        .filter(|d| *d != self.me)
                        .and_then(|d| peers::name_of(conn, &d).ok().flatten());
                    tracing::debug!(target: "sync", "an Entry was deleted on another device");
                    self.bus.publish(&EntryDeletedRemotely {
                        entry_id,
                        page_date,
                        device,
                    });
                }
                SyncEvent::DeviceRenamed { name } => {
                    tracing::debug!(target: "sync", "another device renamed this one");
                    self.bus.publish(&DeviceRenamed { name });
                }
            }
        }
        for (module, keys) in settings {
            self.bus.publish(&SettingsChanged { module, keys });
        }
        if raised > 0 {
            let device = self
                .peer()
                .and_then(|p| peers::name_of(conn, p).ok().flatten());
            self.bus.publish(&ConflictsRaised {
                count: raised,
                device,
            });
        }
    }

    fn next_outbound(&mut self, conn: &Connection) -> Result<Message, SyncError> {
        let Some((_, peer_vector)) = &self.peer else {
            return Err(SyncError::Protocol("no Hello yet".into()));
        };
        let (records, more) = next_batch(
            conn,
            &self.registry,
            &self.me,
            peer_vector,
            &mut self.cursor,
        )?;
        for record in &records {
            if record.entity != sync_log::ENTITY {
                self.stats.sent += 1;
                *self
                    .moved
                    .entry((record.module.clone(), record.entity.clone()))
                    .or_default() += 1;
            }
        }
        self.in_flight = records.len();
        let first = !self.first_sent;
        self.first_sent = true;
        self.outbound = Outbound::AwaitingAck { last: !more };
        Ok(Message::Batch {
            records,
            last: !more,
            total: first.then_some(self.out_total),
        })
    }
}

/// A [`Session`] joined to a [`Transport`]: poll it until it is done. When the records are done
/// both ways, the file exchange of ADR 0030 follows on the same line.
pub struct Endpoint<T: Transport> {
    session: Session,
    blobs: Blobs,
    transport: T,
    opened: bool,
}

impl<T: Transport> Endpoint<T> {
    /// Joins `session` to `transport`.
    pub fn new(session: Session, transport: T) -> Self {
        let blobs = session.blobs();
        Self {
            session,
            blobs,
            transport,
            opened: false,
        }
    }

    /// Sends files in chunks of `bytes` (tests make them small).
    #[must_use]
    pub fn with_blob_chunk(mut self, bytes: usize) -> Self {
        self.blobs = self.blobs.with_chunk(bytes);
        self
    }

    /// Does whatever can be done now: opens the exchange, or takes one received message and
    /// answers it. Returns whether anything happened.
    pub fn poll(&mut self, conn: &Connection) -> Result<bool, SyncError> {
        if !self.opened {
            self.opened = true;
            self.blobs.round_started();
            let hello = self.session.hello(conn)?;
            self.transport.send(hello)?;
            return Ok(true);
        }
        let Some(message) = self.transport.try_recv()? else {
            return Ok(false);
        };
        if message.is_blob() {
            for reply in self.blobs.handle(conn, message)? {
                self.transport.send(reply)?;
            }
            return Ok(true);
        }
        let was_done = self.session.is_done();
        for reply in self.session.handle(conn, message)? {
            self.transport.send(reply)?;
        }
        if !was_done && self.session.is_done() {
            let enabled = self.session.blobs_negotiated();
            for reply in self.blobs.round_finished(conn, enabled)? {
                self.transport.send(reply)?;
            }
        }
        Ok(true)
    }

    /// The records were all sent, acknowledged and received.
    pub fn is_done(&self) -> bool {
        self.session.is_done()
    }

    /// The records and the files are all moved.
    pub fn is_complete(&self) -> bool {
        self.session.is_done() && self.blobs.is_done()
    }

    /// The session, for its stats.
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// What the file exchange moved.
    pub fn blob_stats(&self) -> &crate::blobs::BlobStats {
        self.blobs.stats()
    }
}

/// Runs two endpoints, each over its own database, until both are done: the in-process driver
/// the tests use. Fails with the first error either side meets (a cut line fails both).
pub fn pump<A: Transport, B: Transport>(
    a: (&mut Endpoint<A>, &Connection),
    b: (&mut Endpoint<B>, &Connection),
) -> Result<(), SyncError> {
    let (ea, ca) = a;
    let (eb, cb) = b;
    while !(ea.is_complete() && eb.is_complete()) {
        let moved_a = ea.poll(ca)?;
        let moved_b = eb.poll(cb)?;
        if !moved_a && !moved_b {
            return Err(SyncError::Protocol("the exchange stalled".into()));
        }
    }
    Ok(())
}
