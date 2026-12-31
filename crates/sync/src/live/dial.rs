//! Reaching a device: a TCP connection is opened to every address we know for it at once, each for
//! a few seconds, and TLS runs over the first that connects (the next one if that fails or stays
//! silent while another is connected). The first socket through TLS is the only one the handshake
//! is sent on: the others are dropped unspoken, and once our handshake is sent the race stays with
//! that socket, even if it is slow or fails. A stale address therefore never delays the good one,
//! and the device dialled never holds a connection this side dropped.
//!
//! Nothing here waits for discovery: a remembered or typed address is dialled whether or not mDNS
//! found anything, which is what keeps a Mac that macOS keeps off the local network reachable (it
//! still accepts connections, and the phone dials it). Tailscale addresses (outside the Local
//! Network permission) are started before the LAN ones.

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::net::TcpStream;
use tokio::task::JoinSet;
use tokio::time::error::Elapsed;
use tokio::time::{Instant, sleep_until};

use crate::addresses;
use crate::local_network::LocalNetwork;
use crate::net::{
    Established, NetConfig, NetError, Secured, connect_tcp, establish, secure_pinned,
};

/// The addresses to try for a device: Tailscale ones first, then what discovery just found, then
/// what worked before (the most recent first), then an address the person typed. Each only once.
pub(super) fn candidates(
    found: &[SocketAddr],
    remembered: &[SocketAddr],
    typed: &[SocketAddr],
) -> Vec<SocketAddr> {
    let mut out: Vec<SocketAddr> = Vec::new();
    for addr in found.iter().chain(remembered).chain(typed) {
        if !out.contains(addr) {
            out.push(*addr);
        }
    }
    // Stable: the order inside each group stays.
    out.sort_by_key(|addr| !addresses::is_tailscale(addr.ip()));
    out
}

/// How long TLS may be silent before it gives way to another socket that is already connected.
/// With nothing else waiting it is given the whole of `each`.
const STALL: Duration = Duration::from_millis(500);

type Connected = (SocketAddr, Result<Result<TcpStream, NetError>, Elapsed>);
type Secure = (SocketAddr, Result<Result<Secured, NetError>, Elapsed>);

/// Tells `local` that a dial to `addr` failed with `error`, and logs it.
fn failed(local: &LocalNetwork, addr: SocketAddr, error: &NetError) {
    local.dial_failed(addr, error);
    tracing::debug!(target: "sync", error = %error, "dial failed");
}

/// Connects to every address in parallel (each for at most `each`), then runs TLS over the first
/// socket that connected, one at a time. The first socket to pass TLS (and the pinned check) is
/// the one: every other socket, connected or still connecting, is dropped before it has said
/// anything, and the handshake runs on it alone. A socket whose TLS fails, or stalls while another
/// is connected, gives way to the next one in the order they connected.
///
/// Giving way is only possible before our handshake frame is sent. From then on the device on the
/// other end may adopt the connection, and a newer one from this device replaces it there, so
/// abandoning a socket after that point would make it close the connection kept here. The race
/// therefore commits to the socket whose handshake is sent: if the exchange fails or times out it
/// returns `None`, and the next dial (newer, from the same device) replaces whatever the other end
/// holds. What the dials to LAN addresses show is told to `local`, which decides whether the
/// system keeps this device off the local network.
pub(super) async fn race(
    config: &NetConfig,
    addrs: Vec<SocketAddr>,
    each: Duration,
    local: &Arc<LocalNetwork>,
) -> Option<Established> {
    let mut connecting: JoinSet<Connected> = JoinSet::new();
    for addr in addrs {
        connecting
            .spawn(async move { (addr, tokio::time::timeout(each, connect_tcp(addr)).await) });
    }
    let mut ready: VecDeque<(SocketAddr, TcpStream)> = VecDeque::new();
    let mut securing: JoinSet<Secure> = JoinSet::new();
    let mut started = Instant::now();
    let secured = loop {
        if securing.is_empty() {
            if let Some((addr, tcp)) = ready.pop_front() {
                let config = config.clone();
                started = Instant::now();
                securing.spawn(async move {
                    (
                        addr,
                        tokio::time::timeout(each, secure_pinned(&config, tcp, addr)).await,
                    )
                });
            } else if connecting.is_empty() {
                return None;
            }
        }
        tokio::select! {
            Some(joined) = connecting.join_next(), if !connecting.is_empty() => {
                match joined {
                    Ok((addr, Ok(Ok(tcp)))) => ready.push_back((addr, tcp)),
                    Ok((addr, Ok(Err(e)))) => failed(local, addr, &e),
                    Ok((_, Err(_))) => tracing::debug!(target: "sync", "dial timed out"),
                    Err(_) => {}
                }
            }
            Some(joined) = securing.join_next(), if !securing.is_empty() => {
                match joined {
                    Ok((addr, Ok(Ok(secured)))) => break (addr, secured),
                    Ok((addr, Ok(Err(e)))) => failed(local, addr, &e),
                    Ok((_, Err(_))) => tracing::debug!(target: "sync", "dial timed out"),
                    Err(_) => {}
                }
            }
            () = sleep_until(started + STALL), if !securing.is_empty() && !ready.is_empty() => {
                tracing::debug!(target: "sync", "a silent socket gives way to the next");
                securing.shutdown().await;
            }
        }
    };
    // Committed: nothing else may say anything to the other device.
    drop((connecting, ready, securing));
    let (addr, secured) = secured;
    match tokio::time::timeout(each, establish(config, secured)).await {
        Ok(Ok(established)) => {
            local.dial_worked(addr);
            Some(established)
        }
        Ok(Err(e)) => {
            failed(local, addr, &e);
            None
        }
        Err(_) => {
            tracing::debug!(target: "sync", "dial timed out");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(s: &str) -> SocketAddr {
        s.parse().unwrap()
    }

    #[test]
    fn tailscale_addresses_come_first_then_found_remembered_and_typed_without_repeats() {
        let found = [a("192.168.1.9:47311")];
        let remembered = [a("100.64.0.2:47311"), a("192.168.1.9:47311")];
        let typed = [a("100.64.0.7:47311"), a("10.0.0.4:47311")];
        assert_eq!(
            candidates(&found, &remembered, &typed),
            [
                a("100.64.0.2:47311"),
                a("100.64.0.7:47311"),
                a("192.168.1.9:47311"),
                a("10.0.0.4:47311"),
            ]
        );
    }

    #[test]
    fn a_tailscale_address_in_ipv6_is_early_too() {
        let found = [a("192.168.1.9:47311")];
        let remembered = [a("[fd7a:115c:a1e0::7]:47311")];
        assert_eq!(
            candidates(&found, &remembered, &[]),
            [a("[fd7a:115c:a1e0::7]:47311"), a("192.168.1.9:47311")]
        );
    }

    use std::net::{IpAddr, Ipv4Addr};
    use std::sync::Arc;
    use std::time::Instant;

    use mnemora_core::db::{self, migrate};
    use mnemora_core::env::Environment;
    use mnemora_core::hlc;
    use mnemora_core::module::CoreModule;

    use crate::SyncModule;
    use crate::net::{DeviceIdentity, Handshake, Incoming, Listener, LocalHandshake, Trust};

    fn config(name: &'static str) -> NetConfig {
        let dir = tempfile::tempdir().unwrap();
        let mut conn = db::open_in_memory().unwrap();
        migrate::run(&mut conn, &[&CoreModule, &SyncModule], dir.path()).unwrap();
        hlc::set_device_id(&conn, name).unwrap();
        let local =
            Handshake::local(&conn, "1", Environment::Production, name, None, vec![]).unwrap();
        NetConfig {
            identity: Arc::new(DeviceIdentity::generate().unwrap()),
            trust: Trust::new(),
            local: LocalHandshake::fixed(local),
        }
    }

    const LOCALHOST: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

    #[tokio::test]
    async fn a_stale_or_silent_address_does_not_delay_the_good_one() {
        let (mine, theirs) = (config("mine"), config("theirs"));
        mine.trust.pin(theirs.identity.public_key(), "theirs");
        theirs.trust.pin(mine.identity.public_key(), "mine");
        let mut listener = Listener::bind(theirs.clone(), LOCALHOST, 0).await.unwrap();
        let good = listener.local_addr();
        // Refused at once, and accepted by a socket that never answers the handshake.
        let refused = std::net::TcpListener::bind((LOCALHOST, 0)).unwrap();
        let refused = refused.local_addr().unwrap();
        let silent = std::net::TcpListener::bind((LOCALHOST, 0)).unwrap();
        let (silent_addr, _hold) = (silent.local_addr().unwrap(), &silent);
        let each = Duration::from_secs(3);

        let started = Instant::now();
        let local = LocalNetwork::off();
        let (won, accepted) = tokio::join!(
            race(&mine, vec![silent_addr, refused, good], each, &local),
            listener.accept()
        );
        assert!(won.is_some(), "the good address connects");
        assert!(matches!(accepted, Some(Incoming::Peer(_))));
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "{:?}",
            started.elapsed()
        );
    }

    #[tokio::test]
    async fn every_address_is_given_only_its_own_few_seconds() {
        let mine = config("mine");
        let silent = std::net::TcpListener::bind((LOCALHOST, 0)).unwrap();
        let addrs = vec![silent.local_addr().unwrap(); 1];
        let started = Instant::now();
        let won = race(
            &mine,
            addrs,
            Duration::from_millis(300),
            &LocalNetwork::off(),
        )
        .await;
        assert!(won.is_none());
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "{:?}",
            started.elapsed()
        );
    }

    fn paired() -> (NetConfig, NetConfig) {
        let (mine, theirs) = (config("mine"), config("theirs"));
        mine.trust.pin(theirs.identity.public_key(), "theirs");
        theirs.trust.pin(mine.identity.public_key(), "mine");
        (mine, theirs)
    }

    #[tokio::test]
    async fn an_address_that_connects_but_fails_tls_gives_way_to_the_next() {
        let (mine, theirs) = paired();
        let mut listener = Listener::bind(theirs, LOCALHOST, 0).await.unwrap();
        let good = listener.local_addr();
        // Accepts the connection first, answers with bytes that are not TLS, and closes.
        let garbage = tokio::net::TcpListener::bind((LOCALHOST, 0)).await.unwrap();
        let bad = garbage.local_addr().unwrap();
        let serving = tokio::spawn(async move {
            while let Ok((mut socket, _)) = garbage.accept().await {
                let _ = tokio::io::AsyncWriteExt::write_all(&mut socket, b"not tls at all\n").await;
            }
        });
        let local = LocalNetwork::off();
        let (won, accepted) = tokio::join!(
            race(&mine, vec![bad, good], Duration::from_secs(3), &local),
            listener.accept()
        );
        serving.abort();
        assert!(won.is_some(), "the next address connects");
        assert!(matches!(accepted, Some(Incoming::Peer(_))));
    }

    #[tokio::test]
    async fn two_good_addresses_to_one_device_open_one_connection_it_accepts() {
        let (mine, theirs) = paired();
        let mut listener = Listener::bind(theirs, LOCALHOST, 0).await.unwrap();
        let good = listener.local_addr();
        let won = race(
            &mine,
            vec![good, good],
            Duration::from_secs(3),
            &LocalNetwork::off(),
        )
        .await;
        assert!(won.is_some());
        let mut accepted = 0;
        while let Ok(Some(Incoming::Peer(_))) =
            tokio::time::timeout(Duration::from_millis(500), listener.accept()).await
        {
            accepted += 1;
        }
        assert_eq!(
            accepted, 1,
            "the device dialled held a connection that was dropped"
        );
    }

    #[tokio::test]
    async fn the_first_address_to_connect_being_an_unpinned_device_gives_way_to_the_next() {
        let (mine, theirs) = paired();
        let mut good_listener = Listener::bind(theirs, LOCALHOST, 0).await.unwrap();
        let good = good_listener.local_addr();
        // Answers TLS first, but its key is not one this device has pinned.
        let stranger = config("stranger");
        let mut odd = Listener::bind(stranger, LOCALHOST, 0).await.unwrap();
        let unpinned = odd.local_addr();
        let local = LocalNetwork::off();
        let (won, accepted, stranger_saw) = tokio::join!(
            race(&mine, vec![unpinned, good], Duration::from_secs(3), &local),
            good_listener.accept(),
            tokio::time::timeout(Duration::from_millis(800), odd.accept()),
        );
        assert!(won.is_some(), "the next address connects");
        assert!(matches!(accepted, Some(Incoming::Peer(_))));
        assert!(
            !matches!(stranger_saw, Ok(Some(Incoming::Peer(_)))),
            "the unpinned device took no part in a handshake"
        );
    }

    /// A device that passes TLS as a pinned one, reads our handshake and answers only after
    /// `pause`: our frame is sent, but the exchange is slow.
    async fn slow_to_answer(theirs: NetConfig, pause: Duration) -> SocketAddr {
        let socket = tokio::net::TcpListener::bind((LOCALHOST, 0)).await.unwrap();
        let addr = socket.local_addr().unwrap();
        let acceptor = tokio_rustls::TlsAcceptor::from(
            crate::net::tls::server_config(&theirs.identity, &theirs.trust).unwrap(),
        );
        tokio::spawn(async move {
            let (tcp, _) = socket.accept().await.unwrap();
            let stream = acceptor.accept(tcp).await.unwrap();
            let mut channel = crate::net::Channel::new(stream);
            let _: Handshake = channel.recv().await.unwrap();
            tokio::time::sleep(pause).await;
            channel.send(&theirs.local.get().unwrap()).await.unwrap();
            tokio::time::sleep(Duration::from_secs(5)).await;
        });
        addr
    }

    #[tokio::test]
    async fn once_our_handshake_is_sent_the_race_stays_with_that_socket() {
        let (mine, theirs) = paired();
        let slow = slow_to_answer(theirs.clone(), Duration::from_secs(1)).await;
        let mut listener = Listener::bind(theirs, LOCALHOST, 0).await.unwrap();
        let good = listener.local_addr();

        let local = LocalNetwork::off();
        let won = race(&mine, vec![slow, good], Duration::from_secs(3), &local).await;
        let won = won.expect("the slow device still answers within the time");
        assert_eq!(
            won.peer.remote, slow,
            "the socket the handshake went out on"
        );
        let adopted = tokio::time::timeout(Duration::from_millis(500), listener.accept()).await;
        assert!(
            adopted.is_err(),
            "the other address was never shaken hands on"
        );
    }

    #[tokio::test]
    async fn a_handshake_that_fails_after_it_was_sent_does_not_move_on_to_another_socket() {
        let (mine, theirs) = paired();
        // Answers after the race has given up on it (each = 300 ms).
        let slow = slow_to_answer(theirs.clone(), Duration::from_secs(2)).await;
        let mut listener = Listener::bind(theirs, LOCALHOST, 0).await.unwrap();
        let good = listener.local_addr();

        let local = LocalNetwork::off();
        let won = race(&mine, vec![slow, good], Duration::from_millis(300), &local).await;
        assert!(
            won.is_none(),
            "committed to the slow socket, which timed out"
        );
        let adopted = tokio::time::timeout(Duration::from_millis(500), listener.accept()).await;
        assert!(
            adopted.is_err(),
            "no second connection was made to the other address"
        );
    }

    #[test]
    fn nothing_known_means_nothing_to_try() {
        assert!(candidates(&[], &[], &[]).is_empty());
    }
}
