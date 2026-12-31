//! The session manager over real loopback sockets, between two in-memory devices with nothing to
//! sync: what is tested here is which connection survives and that a session runs over it.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use mnemora_core::blobs::{BlobKind, BlobStore};
use mnemora_core::db::{self, migrate};
use mnemora_core::env::Environment;
use mnemora_core::error::AppResult;
use mnemora_core::events::EventBus;
use mnemora_core::hlc;
use mnemora_core::module::{CoreModule, Module};
use mnemora_core::settings::SettingsRegistry;
use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};
use tokio::sync::Notify;

use super::{Host, Live, Pace, Schedule};
use crate::discovery::Fixed;
use crate::local_network::{LocalNetwork, Rhythm};
use crate::net::{
    DeviceIdentity, Handshake, Incoming, Listener, LocalHandshake, NetConfig, PublicKey, Trust,
    dial,
};
use crate::pair::{Paired, PairingHost, PairingView, Stored};
use crate::session::{Endpoint, Session};
use crate::{Registry, SyncError, SyncModule, Who};

const LOCALHOST: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

struct TestHost {
    device: String,
    conn: Mutex<Connection>,
    /// The next session this device starts panics (a bug in a connection task).
    fault: Arc<AtomicBool>,
    /// How often the Devices tab was told to read again.
    announced: Arc<AtomicUsize>,
    /// This device keeps files (it says so in its Hello).
    files: bool,
    store: Shared,
}

/// A Module that keeps files, in memory: enough to take part in the file exchange.
struct Files(Shared);

impl Module for Files {
    fn id(&self) -> &'static str {
        "files"
    }
    fn migrations(&self) -> Migrations<'static> {
        Migrations::new(vec![M::up(
            "CREATE TABLE files_nothing(id TEXT PRIMARY KEY) STRICT",
        )])
    }
    fn register_settings(&self, _: &mut SettingsRegistry) {}
    fn blobs(&self, _: &Connection) -> Option<Box<dyn BlobStore>> {
        Some(Box::new(MemBlobs(Arc::clone(&self.0))))
    }
}

/// One device's files: what it holds, the parts it is still receiving and the hashes it lacks.
#[derive(Default)]
struct MemFiles {
    held: HashMap<String, Vec<u8>>,
    parts: HashMap<String, Vec<u8>>,
    wanted: Vec<String>,
    /// The offset of every chunk received, in order.
    offsets: Vec<u64>,
    /// How long taking in a chunk takes, so a test can cut in while a transfer runs.
    receive_delay: Duration,
}

type Shared = Arc<Mutex<MemFiles>>;

fn mem(shared: &Shared) -> std::sync::MutexGuard<'_, MemFiles> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

fn sha_of(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    ring::digest::digest(&ring::digest::SHA256, bytes)
        .as_ref()
        .iter()
        .fold(String::new(), |mut hex, b| {
            let _ = write!(hex, "{b:02x}");
            hex
        })
}

struct MemBlobs(Shared);

impl BlobStore for MemBlobs {
    fn wanted(&self, _: &Connection, kind: BlobKind) -> AppResult<Vec<String>> {
        let f = mem(&self.0);
        Ok(if kind == BlobKind::File {
            f.wanted
                .iter()
                .filter(|sha| !f.held.contains_key(*sha))
                .cloned()
                .collect()
        } else {
            Vec::new()
        })
    }
    fn held_len(&self, kind: BlobKind, sha: &str) -> Option<u64> {
        if kind != BlobKind::File {
            return None;
        }
        mem(&self.0).held.get(sha).map(|b| b.len() as u64)
    }
    fn read(&self, _: BlobKind, sha: &str, offset: u64, max: usize) -> AppResult<Vec<u8>> {
        let f = mem(&self.0);
        let bytes = f.held.get(sha).map_or(&[][..], Vec::as_slice);
        let start = usize::try_from(offset)
            .unwrap_or(usize::MAX)
            .min(bytes.len());
        Ok(bytes[start..(start + max).min(bytes.len())].to_vec())
    }
    fn received_len(&self, _: BlobKind, sha: &str) -> u64 {
        mem(&self.0).parts.get(sha).map_or(0, |p| p.len() as u64)
    }
    fn receive(&self, _: BlobKind, sha: &str, offset: u64, bytes: &[u8]) -> AppResult<()> {
        let delay = mem(&self.0).receive_delay;
        std::thread::sleep(delay);
        let mut f = mem(&self.0);
        f.offsets.push(offset);
        let part = f.parts.entry(sha.to_owned()).or_default();
        if offset == 0 {
            part.clear();
        } else if offset != part.len() as u64 {
            return Err(mnemora_core::error::AppError::new(
                mnemora_core::error::ErrorCode::Validation,
                "out of order",
            ));
        }
        part.extend_from_slice(bytes);
        Ok(())
    }
    fn finish(&self, _: BlobKind, sha: &str) -> AppResult<()> {
        let mut f = mem(&self.0);
        let part = f.parts.remove(sha).unwrap_or_default();
        if sha_of(&part) != sha {
            return Err(mnemora_core::error::AppError::new(
                mnemora_core::error::ErrorCode::Validation,
                "not intact",
            ));
        }
        f.held.insert(sha.to_owned(), part);
        Ok(())
    }
    fn discard(&self, _: BlobKind, sha: &str) {
        mem(&self.0).parts.remove(sha);
    }
}

impl PairingHost for TestHost {
    fn me(&self) -> Result<Who, SyncError> {
        Err(SyncError::NotReady)
    }

    fn handshake(&self) -> Result<Handshake, SyncError> {
        let conn = self.conn.lock().unwrap_or_else(PoisonError::into_inner);
        Handshake::local(
            &conn,
            "1",
            Environment::Production,
            &self.device,
            None,
            vec![],
        )
    }

    fn visible(&self) -> bool {
        false
    }

    fn pinned(&self) -> Vec<(PublicKey, String)> {
        Vec::new()
    }

    fn store(&self, _: &Paired) -> Result<Stored, SyncError> {
        Err(SyncError::NotReady)
    }

    fn show(&self, _: &PairingView) {}
}

impl Host for TestHost {
    fn with_db(
        &self,
        f: &mut dyn FnMut(&Connection) -> Result<(), SyncError>,
    ) -> Result<(), SyncError> {
        f(&self.conn.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn registry(&self) -> Registry {
        assert!(!self.fault.swap(false, Ordering::SeqCst), "test fault");
        let modules: Vec<Box<dyn Module>> = if self.files {
            vec![Box::new(Files(Arc::clone(&self.store)))]
        } else {
            Vec::new()
        };
        Registry::new(Arc::new(modules))
    }

    fn bus(&self) -> EventBus {
        EventBus::new()
    }

    fn automatic(&self) -> bool {
        true
    }

    fn local_changes(&self) -> Arc<Notify> {
        Arc::default()
    }

    fn status_changed(&self) {
        self.announced.fetch_add(1, Ordering::SeqCst);
    }
}

struct Device {
    id: &'static str,
    config: NetConfig,
    listener: Listener,
    live: Live,
    fault: Arc<AtomicBool>,
    announced: Arc<AtomicUsize>,
    /// The files this device keeps, when it moves files.
    store: Shared,
}

impl Device {
    async fn new(id: &'static str) -> Self {
        Self::paced(id, Duration::from_secs(3)).await
    }

    async fn paced(id: &'static str, dial_each: Duration) -> Self {
        Self::build(id, dial_each, LocalNetwork::off()).await
    }

    async fn build(
        id: &'static str,
        dial_each: Duration,
        local_network: Arc<LocalNetwork>,
    ) -> Self {
        Self::build_with(id, dial_each, local_network, None, |_| {}).await
    }

    /// A device whose pace is adjusted by `tune`.
    async fn tuned(id: &'static str, tune: impl FnOnce(&mut Pace)) -> Self {
        Self::build_with(id, Duration::from_secs(3), LocalNetwork::off(), None, tune).await
    }

    /// A device that moves files, and gives up a connection silent for `silence`.
    async fn with_files(id: &'static str, silence: Duration) -> Self {
        Self::build_with(
            id,
            Duration::from_secs(3),
            LocalNetwork::off(),
            Some(silence),
            |_| {},
        )
        .await
    }

    async fn build_with(
        id: &'static str,
        dial_each: Duration,
        local_network: Arc<LocalNetwork>,
        files: Option<Duration>,
        tune: impl FnOnce(&mut Pace),
    ) -> Self {
        let mut conn = db::open_in_memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &SyncModule], dir.path()).unwrap();
        hlc::set_device_id(&conn, id).unwrap();
        let fault = Arc::new(AtomicBool::new(false));
        let announced = Arc::new(AtomicUsize::new(0));
        let store = Shared::default();
        let host = Arc::new(TestHost {
            device: id.to_owned(),
            conn: Mutex::new(conn),
            fault: Arc::clone(&fault),
            announced: Arc::clone(&announced),
            files: files.is_some(),
            store: Arc::clone(&store),
        });
        let local = LocalHandshake::new({
            let host = Arc::clone(&host);
            move || host.handshake()
        });
        let config = NetConfig {
            identity: Arc::new(DeviceIdentity::generate().unwrap()),
            trust: Trust::new(),
            local,
        };
        let listener = Listener::bind(config.clone(), LOCALHOST, 0).await.unwrap();
        let mut pace = Pace {
            dial_each,
            // No retries during the test.
            retry: Schedule {
                steps: vec![Duration::from_mins(10)],
                steady: Duration::from_mins(10),
            },
            silence: files.unwrap_or(Pace::default().silence),
            ..Pace::default()
        };
        tune(&mut pace);
        let live = Live::start(
            host,
            config.clone(),
            Fixed::new(),
            pace,
            id.to_owned(),
            local_network,
            &tokio::runtime::Handle::current(),
        );
        Self {
            id,
            config,
            listener,
            live,
            fault,
            announced,
            store,
        }
    }

    fn addr(&self) -> SocketAddr {
        SocketAddr::new(LOCALHOST, self.listener.local_addr().port())
    }

    fn pair_with(&self, other: &Self) {
        self.config
            .trust
            .pin(other.config.identity.public_key(), other.id);
        self.live
            .host()
            .with_db(&mut |conn| {
                conn.execute(
                "INSERT INTO sync_peers(id, name, paired_at, public_key) VALUES (?1, ?1, 1, ?2)",
                rusqlite::params![other.id, other.config.identity.public_key().to_hex()],
            )?;
                Ok(())
            })
            .unwrap();
        self.live.refresh_peers();
    }
}

async fn until(what: &str, mut done: impl FnMut() -> bool) {
    // A minute: on a busy Mac a sound test takes several times its usual time.
    for _ in 0..6000 {
        if done() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("never saw {what}");
}

/// Both devices dial each other at the same moment, so each holds two connections to the other.
/// `own_first`: whether each sees the connection it dialled before the one it accepted.
async fn both_dial(own_first: bool) {
    let (mut a, mut b) = (Device::new("dev-a").await, Device::new("dev-b").await);
    a.pair_with(&b);
    b.pair_with(&a);

    let a_to_b = dial(&a.config, b.addr()).await.unwrap();
    let b_to_a = dial(&b.config, a.addr()).await.unwrap();
    let Some(Incoming::Peer(at_b)) = b.listener.accept().await else {
        panic!("b did not get a's connection");
    };
    let Some(Incoming::Peer(at_a)) = a.listener.accept().await else {
        panic!("a did not get b's connection");
    };
    if own_first {
        a.live.adopt(a_to_b);
        a.live.accept(*at_a);
        b.live.adopt(b_to_a);
        b.live.accept(*at_b);
    } else {
        a.live.accept(*at_a);
        a.live.adopt(a_to_b);
        b.live.accept(*at_b);
        b.live.adopt(b_to_a);
    }

    // "dev-a" is the lower id: the connection it dialled stays on both devices.
    until("the lower id's connection kept on both", || {
        a.live.dialled_by_me("dev-b") == Some(true) && b.live.dialled_by_me("dev-a") == Some(false)
    })
    .await;
    until("a session over it", || {
        let up = |live: &Live, peer: &str| {
            live.snapshot()
                .get(peer)
                .is_some_and(|l| l.reachable && !l.syncing)
        };
        a.live.sessions() >= 1 && up(&a.live, "dev-b") && up(&b.live, "dev-a")
    })
    .await;
    // Nothing flips back later.
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(a.live.dialled_by_me("dev-b"), Some(true));
    assert_eq!(b.live.dialled_by_me("dev-a"), Some(false));
}

#[tokio::test]
async fn when_both_devices_dial_the_connection_dialled_by_the_lower_id_is_kept() {
    both_dial(true).await;
}

#[tokio::test]
async fn the_same_holds_when_each_sees_the_other_connection_first() {
    both_dial(false).await;
}

#[tokio::test]
async fn a_connection_task_that_panics_does_not_leave_its_device_marked_connected() {
    let (a, mut b) = (Device::new("dev-a").await, Device::new("dev-b").await);
    a.pair_with(&b);
    b.pair_with(&a);
    let a_to_b = dial(&a.config, b.addr()).await.unwrap();
    let Some(Incoming::Peer(at_b)) = b.listener.accept().await else {
        panic!("b did not get a's connection");
    };
    a.fault.store(true, Ordering::SeqCst);
    a.live.adopt(a_to_b);
    b.live.accept(*at_b);

    until("the fault to strike", || !a.fault.load(Ordering::SeqCst)).await;
    until("the dead connection to be let go", || {
        a.live.dialled_by_me("dev-b").is_none()
            && a.live.snapshot().get("dev-b").is_some_and(|l| !l.reachable)
    })
    .await;
}

/// A dial that was still racing addresses when the other device's own connection was adopted must
/// not, when it gives up, mark the device as not nearby: a connection is open (DV2).
#[tokio::test]
async fn a_dial_that_fails_after_a_connection_was_adopted_leaves_the_device_reachable() {
    let (mut a, b) = (
        Device::paced("dev-a", Duration::from_millis(400)).await,
        Device::new("dev-b").await,
    );
    b.pair_with(&a);
    // An address that accepts and never answers: a's dial of b takes its whole 400 ms.
    let silent = tokio::net::TcpListener::bind((LOCALHOST, 0)).await.unwrap();
    let silent_addr = silent.local_addr().unwrap();
    let held = tokio::spawn(async move {
        let mut open = Vec::new();
        while let Ok((s, _)) = silent.accept().await {
            open.push(s);
        }
    });
    a.config.trust.pin(b.config.identity.public_key(), b.id);
    a.live
        .host()
        .with_db(&mut |conn| {
            conn.execute(
                "INSERT INTO sync_peers(id, name, paired_at, public_key) VALUES ('dev-b', 'dev-b', 1, ?1)",
                [b.config.identity.public_key().to_hex()],
            )?;
            conn.execute(
                "INSERT INTO sync_peer_addresses(device, address, last_ok_at) VALUES ('dev-b', ?1, NULL)",
                [silent_addr.to_string()],
            )?;
            Ok(())
        })
        .unwrap();
    a.live.refresh_peers();

    // b's own dial arrives while a is still dialling.
    let b_to_a = dial(&b.config, a.addr()).await.unwrap();
    let Some(Incoming::Peer(at_a)) = a.listener.accept().await else {
        panic!("a did not get b's connection");
    };
    a.live.accept(*at_a);
    b.live.adopt(b_to_a);
    until("a session over b's connection", || {
        a.live.snapshot().get("dev-b").is_some_and(|l| l.reachable)
    })
    .await;

    // a's dial gives up (400 ms); the connection is still open.
    tokio::time::sleep(Duration::from_millis(900)).await;
    assert_eq!(a.live.dialled_by_me("dev-b"), Some(false));
    assert!(
        a.live.snapshot().get("dev-b").is_some_and(|l| l.reachable),
        "a failed dial must not clear the presence of an open connection"
    );
    held.abort();
}

/// Discovery finds nothing (the Mac that macOS keeps off the local network cannot browse), yet a
/// device is dialled at the address remembered for it, so it still syncs through the other
/// device's incoming connection (D14).
#[tokio::test]
async fn a_remembered_address_is_dialled_when_discovery_finds_nothing() {
    let (a, mut b) = (Device::new("dev-a").await, Device::new("dev-b").await);
    b.pair_with(&a);
    a.config.trust.pin(b.config.identity.public_key(), b.id);
    a.live
        .host()
        .with_db(&mut |conn| {
            conn.execute(
                "INSERT INTO sync_peers(id, name, paired_at, public_key) VALUES ('dev-b', 'dev-b', 1, ?1)",
                [b.config.identity.public_key().to_hex()],
            )?;
            conn.execute(
                "INSERT INTO sync_peer_addresses(device, address, last_ok_at) VALUES ('dev-b', ?1, NULL)",
                [b.addr().to_string()],
            )?;
            Ok(())
        })
        .unwrap();
    a.live.refresh_peers();

    let Some(Incoming::Peer(at_b)) = b.listener.accept().await else {
        panic!("b was not dialled");
    };
    b.live.accept(*at_b);
    until("a connection a dialled", || {
        a.live.dialled_by_me("dev-b") == Some(true)
            && a.live.snapshot().get("dev-b").is_some_and(|l| l.reachable)
    })
    .await;
}

fn denied() -> std::io::Result<()> {
    Err(std::io::Error::from(std::io::ErrorKind::HostUnreachable))
}

fn quickly() -> Rhythm {
    Rhythm {
        grace: Duration::from_millis(150),
        fast: Duration::from_millis(20),
        slow: Duration::from_millis(20),
        steady: Duration::from_millis(20),
    }
}

fn blocked_lines(device: &Device) -> i64 {
    let mut n = 0;
    device
        .live
        .host()
        .with_db(&mut |conn| {
            n = conn.query_row(
                "SELECT COUNT(*) FROM sync_activity WHERE kind = 'blocked'",
                [],
                |r| r.get(0),
            )?;
            Ok(())
        })
        .unwrap();
    n
}

/// A probe that keeps being refused marks the local network blocked once, tells the window, writes
/// one line in Activity, and clears (and tells the window again) when it works (D13).
#[tokio::test]
async fn a_probe_that_keeps_failing_blocks_once_and_a_working_one_clears_it() {
    let works = Arc::new(AtomicBool::new(false));
    let local = LocalNetwork::with_rhythm(
        {
            let works = Arc::clone(&works);
            move || {
                if works.load(Ordering::SeqCst) {
                    Ok(())
                } else {
                    denied()
                }
            }
        },
        quickly(),
    );
    let a = Device::build("dev-a", Duration::from_secs(3), Arc::clone(&local)).await;
    assert!(
        !local.blocked(),
        "the first refusals are the prompt being answered"
    );
    until("blocked", || local.blocked()).await;
    until("the window told", || {
        a.announced.load(Ordering::SeqCst) >= 1
    })
    .await;
    until("one line in Activity", || blocked_lines(&a) == 1).await;
    // Many more refusals later it is still one line and one announcement.
    let told = a.announced.load(Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(blocked_lines(&a), 1);
    assert_eq!(a.announced.load(Ordering::SeqCst), told);

    works.store(true, Ordering::SeqCst);
    until("cleared", || !local.blocked()).await;
    until("the window told again", || {
        a.announced.load(Ordering::SeqCst) > told
    })
    .await;
    assert_eq!(blocked_lines(&a), 1);
}

/// With no probe a working network is never reported blocked, and dials to loopback (not a LAN
/// address) say nothing about the permission either way.
#[tokio::test]
async fn loopback_dials_do_not_touch_the_local_network_state() {
    let local = LocalNetwork::off();
    let a = Device::build("dev-a", Duration::from_millis(300), Arc::clone(&local)).await;
    let refused = std::net::TcpListener::bind((LOCALHOST, 0)).unwrap();
    let addr = refused.local_addr().unwrap();
    drop(refused);
    let race = super::dial::race(&a.config, vec![addr; 5], Duration::from_millis(300), &local);
    assert!(race.await.is_none());
    assert!(!local.blocked());
}

/// One device reachable over two routes at once (Wi-Fi and Tailscale, here two loopback ports that
/// lead to the same app): the dialler races both and keeps one, and the device it dialled must end
/// up holding that same one, so the two stay connected.
#[tokio::test]
async fn a_device_reachable_over_two_routes_at_once_stays_connected() {
    reachable_over(true).await;
}

/// The control: the same with one route.
#[tokio::test]
async fn a_device_reachable_over_one_route_stays_connected() {
    reachable_over(false).await;
}

/// A second address for the listener on `target`: a TCP forwarder on another loopback port.
async fn second_route(target: SocketAddr) -> SocketAddr {
    let front = tokio::net::TcpListener::bind((LOCALHOST, 0)).await.unwrap();
    let addr = front.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut from, _)) = front.accept().await {
            tokio::spawn(async move {
                if let Ok(mut to) = tokio::net::TcpStream::connect(target).await {
                    let _ = tokio::io::copy_bidirectional(&mut from, &mut to).await;
                }
            });
        }
    });
    addr
}

async fn reachable_over(two_routes: bool) {
    let (a, b) = (Device::new("dev-a").await, Device::new("dev-b").await);
    let direct = b.addr();
    let forwarded = second_route(direct).await;
    b.pair_with(&a);
    // b hands every connection it accepts on either listener to its session manager, as the
    // app's accept loop does.
    let acceptor = b.live.acceptor();
    let mut listener = b.listener;
    let accepting = tokio::spawn(async move {
        while let Some(incoming) = listener.accept().await {
            if let Incoming::Peer(established) = incoming {
                acceptor.accept(*established);
            }
        }
    });
    a.config.trust.pin(b.config.identity.public_key(), b.id);
    let (first, second) = (direct.to_string(), forwarded.to_string());
    a.live
        .host()
        .with_db(&mut |conn| {
            conn.execute(
                "INSERT INTO sync_peers(id, name, paired_at, public_key) VALUES ('dev-b', 'dev-b', 1, ?1)",
                [b.config.identity.public_key().to_hex()],
            )?;
            let addrs: Vec<&String> = if two_routes { vec![&first, &second] } else { vec![&first] };
            for addr in addrs {
                conn.execute(
                    "INSERT INTO sync_peer_addresses(device, address, last_ok_at) VALUES ('dev-b', ?1, NULL)",
                    [addr],
                )?;
            }
            Ok(())
        })
        .unwrap();
    a.live.refresh_peers();

    let up = |live: &Live, peer: &str| live.snapshot().get(peer).is_some_and(|l| l.reachable);
    until("both connected", || {
        up(&a.live, "dev-b") && up(&b.live, "dev-a")
    })
    .await;
    // Whatever the race left half-open on b's side has closed by now.
    tokio::time::sleep(Duration::from_millis(500)).await;
    let (a_up, b_up) = (up(&a.live, "dev-b"), up(&b.live, "dev-a"));
    accepting.abort();
    assert!(
        a_up && b_up,
        "after the race: a sees b reachable = {a_up}, b sees a reachable = {b_up}"
    );
}

/// The other device dies in the middle of the file exchange without closing its end (a phone
/// force-stopped, a Wi-Fi that dropped): the line is half-dead. This device must not hold it for
/// good, or it refuses that device's next connection ("keeping the connection dialled by the
/// lower id") and neither side ever syncs again.
#[tokio::test]
async fn a_connection_that_goes_silent_in_the_file_exchange_is_let_go() {
    let (a, mut b) = (
        Device::with_files("dev-a", Duration::from_millis(300)).await,
        Device::with_files("dev-b", Duration::from_mins(1)).await,
    );
    a.pair_with(&b);
    b.pair_with(&a);
    let a_to_b = dial(&a.config, b.addr()).await.unwrap();
    let Some(Incoming::Peer(at_b)) = b.listener.accept().await else {
        panic!("b did not get a's connection");
    };
    a.live.adopt(a_to_b);

    // b speaks the records by hand, then stops answering with its end of the line left open.
    let session = Session::new(
        "dev-b".to_owned(),
        b.live.host().registry(),
        b.live.host().bus(),
    );
    let mut end = Endpoint::new(session, at_b.transport);
    for _ in 0..300 {
        let polled = b.live.host().with_db(&mut |conn| {
            end.poll(conn)?;
            Ok(())
        });
        polled.unwrap();
        if end.is_done() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(end.is_done(), "the records did not finish");
    until("a to hold the connection", || {
        a.live.dialled_by_me("dev-b") == Some(true)
    })
    .await;

    until("the silent connection to be let go", || {
        a.live.dialled_by_me("dev-b").is_none()
    })
    .await;
    drop(end);
}

/// A connection replaced in the middle of a file transfer: what arrived of the file is kept, the
/// new connection goes on from there (not from 0) and the file arrives whole and intact.
#[tokio::test]
async fn a_connection_replaced_in_the_middle_of_a_file_transfer_resumes_on_the_new_one() {
    let (a, mut b) = (
        Device::with_files("dev-a", Duration::from_mins(1)).await,
        Device::with_files("dev-b", Duration::from_mins(1)).await,
    );
    a.pair_with(&b);
    b.pair_with(&a);
    // a holds a file of five chunks; b lacks it and takes a while over each chunk.
    let bytes: Vec<u8> = (0..5 * crate::blobs::CHUNK)
        .map(|i| u8::try_from(i % 251).unwrap())
        .collect();
    let sha = sha_of(&bytes);
    mem(&a.store).held.insert(sha.clone(), bytes);
    {
        let mut f = mem(&b.store);
        f.wanted.push(sha.clone());
        f.receive_delay = Duration::from_millis(150);
    }
    let a_to_b = dial(&a.config, b.addr()).await.unwrap();
    let Some(Incoming::Peer(at_b)) = b.listener.accept().await else {
        panic!("b did not get a's connection");
    };
    a.live.adopt(a_to_b);
    b.live.accept(*at_b);
    until("part of the file to arrive", || {
        mem(&b.store).parts.get(&sha).is_some_and(|p| !p.is_empty())
    })
    .await;
    assert!(!mem(&b.store).held.contains_key(&sha), "still in flight");

    // a dials again, as a restarted device would: both ends replace the connection they hold.
    let kept_before = mem(&b.store).offsets.len();
    let again = dial(&a.config, b.addr()).await.unwrap();
    let Some(Incoming::Peer(at_b)) = b.listener.accept().await else {
        panic!("b did not get a's second connection");
    };
    a.live.adopt(again);
    b.live.accept(*at_b);

    until("the whole file on b", || {
        mem(&b.store).held.contains_key(&sha)
    })
    .await;
    let f = mem(&b.store);
    assert_eq!(sha_of(&f.held[&sha]), sha, "the same bytes");
    assert!(
        f.offsets[kept_before..].iter().all(|o| *o != 0),
        "the new connection went on from what was kept: {:?}",
        f.offsets
    );
    assert!(f.parts.is_empty(), "no part left");
}

/// b finishes the records of the first session over `at_b` by hand, then stops answering with
/// its end of the line left open: a phone force-stopped, a Wi-Fi that dropped. The returned end
/// keeps the socket open for as long as it lives.
async fn go_silent_after_first_session(
    b: &Device,
    at_b: crate::net::Established,
) -> Endpoint<crate::net::NetTransport> {
    let session = Session::new(
        b.id.to_owned(),
        b.live.host().registry(),
        b.live.host().bus(),
    );
    let mut end = Endpoint::new(session, at_b.transport);
    for _ in 0..300 {
        b.live
            .host()
            .with_db(&mut |conn| {
                end.poll(conn)?;
                Ok(())
            })
            .unwrap();
        if end.is_done() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(end.is_done(), "the records did not finish");
    end
}

/// The Mac held a connection to a phone that then died without a word (no FIN). The phone
/// restarts and dials again. Whoever dialled the held one, and whichever id is lower, the new
/// connection must be taken: refusing it (the old tie rule, "the lower id's connection is kept")
/// left both sides unable to sync until "Sync now" dialled the other way.
#[tokio::test]
async fn a_restarted_device_that_dials_again_replaces_the_dead_connection_held() {
    let (mut a, mut b) = (
        Device::tuned("dev-a", |p| p.race_window = Duration::from_millis(100)).await,
        Device::new("dev-b").await,
    );
    a.pair_with(&b);
    b.pair_with(&a);
    // a (the lower id, whose connection the old rule kept against b's) dialled the held one.
    let a_to_b = dial(&a.config, b.addr()).await.unwrap();
    let Some(Incoming::Peer(at_b)) = b.listener.accept().await else {
        panic!("b did not get a's connection");
    };
    a.live.adopt(a_to_b);
    let silent_end = go_silent_after_first_session(&b, *at_b).await;
    until("a to hold its own connection", || {
        a.live.dialled_by_me("dev-b") == Some(true)
    })
    .await;
    // Long enough that it is no longer a race.
    tokio::time::sleep(Duration::from_millis(250)).await;

    // b comes back and dials again.
    let again = dial(&b.config, a.addr()).await.unwrap();
    let Some(Incoming::Peer(at_a)) = a.listener.accept().await else {
        panic!("a did not get b's second connection");
    };
    a.live.accept(*at_a);
    until("a to hold b's new connection", || {
        a.live.dialled_by_me("dev-b") == Some(false)
    })
    .await;
    drop((silent_end, again));
}

/// The control: two connections made together are still a race, and the lower id's is kept.
#[tokio::test]
async fn a_simultaneous_dial_is_still_a_race_with_the_default_window() {
    both_dial(true).await;
}

/// A held connection whose other end went away while it was idle must not stay "reachable" for
/// ever: the heartbeat starts a session, nothing answers, and the connection is given up (which
/// is what the Devices tab reads, so it stops saying "Up to date").
#[tokio::test]
async fn an_idle_connection_whose_other_end_vanished_is_noticed_and_shown_as_away() {
    let (a, mut b) = (
        Device::tuned("dev-a", |p| {
            p.heartbeat = Duration::from_millis(100);
            p.silence = Duration::from_millis(300);
        })
        .await,
        Device::new("dev-b").await,
    );
    a.pair_with(&b);
    b.pair_with(&a);
    let a_to_b = dial(&a.config, b.addr()).await.unwrap();
    let Some(Incoming::Peer(at_b)) = b.listener.accept().await else {
        panic!("b did not get a's connection");
    };
    a.live.adopt(a_to_b);
    let end = go_silent_after_first_session(&b, *at_b).await;
    until("a to show b reachable", || {
        a.live.snapshot().get("dev-b").is_some_and(|l| l.reachable)
    })
    .await;

    until("a to notice b is gone", || {
        a.live.snapshot().get("dev-b").is_some_and(|l| !l.reachable)
    })
    .await;
    drop(end);
}
