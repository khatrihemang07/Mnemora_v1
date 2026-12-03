//! Which of this device's addresses may be shown and shared. Only private IPv4, Tailscale's
//! 100.64.0.0/10 and its `fd7a:115c:a1e0::/48`; never loopback, link-local or public ones, so a
//! public address never ends up in anyone's data.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Whether `ip` may be shown to the user and gossiped to paired devices.
pub fn shareable(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private() || is_tailscale_v4(v4),
        IpAddr::V6(v6) => is_tailscale_v6(v6),
    }
}

fn is_tailscale_v4(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    a == 100 && (64..=127).contains(&b)
}

fn is_tailscale_v6(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    s[0] == 0xfd7a && s[1] == 0x115c && s[2] == 0xa1e0
}

/// Whether `ip` is routable on the internet (a public IPv4, a global IPv6) and so could point at
/// the person. Loopback, link-local, private and unique-local addresses never do.
pub fn identifies(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            !(v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_unspecified()
                || is_tailscale_v4(v4))
        }
        IpAddr::V6(v6) => v6.segments()[0] & 0xe000 == 0x2000,
    }
}

/// Whether `ip` is a Tailscale address.
pub fn is_tailscale(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_tailscale_v4(v4),
        IpAddr::V6(v6) => is_tailscale_v6(v6),
    }
}

/// Interface name prefixes of virtual networks (VM bridges, containers, VPN tunnels). Another
/// device cannot reach this one through them, and dialling their addresses only wastes attempts.
const VIRTUAL_INTERFACES: [&str; 7] = [
    "bridge", "vmnet", "vboxnet", "docker", "br-", "veth", "utun",
];

/// Whether the address `ip` of the interface `name` is one to tell other devices about: a
/// Tailscale address always (Tailscale runs on a `utun`), any other only if the interface is not
/// virtual and the address is [`shareable`].
pub fn advertised(name: &str, ip: IpAddr) -> bool {
    if is_tailscale(ip) {
        return true;
    }
    !VIRTUAL_INTERFACES.iter().any(|p| name.starts_with(p)) && shareable(ip)
}

/// This device's addresses to advertise, IPv4 first, Tailscale last.
pub fn local() -> Vec<IpAddr> {
    let mut found: Vec<IpAddr> = if_addrs::get_if_addrs()
        .map(|all| {
            all.into_iter()
                .filter(|i| advertised(&i.name, i.ip()))
                .map(|i| i.ip())
                .collect()
        })
        .unwrap_or_default();
    found.sort_by_key(|ip| (is_tailscale(*ip), ip.is_ipv6(), *ip));
    found.dedup();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    #[test]
    fn virtual_machine_and_container_interfaces_are_not_advertised() {
        for (name, address) in [
            ("bridge100", "192.168.139.3"),
            ("vmnet8", "192.168.139.1"),
            ("vboxnet0", "192.168.56.1"),
            ("docker0", "172.17.0.1"),
            ("br-1a2b3c", "172.18.0.1"),
            ("veth9f", "172.19.0.1"),
            ("utun3", "10.8.0.2"),
        ] {
            assert!(!advertised(name, ip(address)), "{name} {address}");
        }
    }

    #[test]
    fn real_networks_and_tailscale_are_advertised() {
        for (name, address) in [
            ("en0", "192.168.18.219"),
            ("wlan0", "192.168.18.132"),
            ("utun4", "100.106.24.91"),
            ("utun4", "fd7a:115c:a1e0::7"),
        ] {
            assert!(advertised(name, ip(address)), "{name} {address}");
        }
    }

    #[test]
    fn private_and_tailscale_addresses_are_shareable() {
        for ok in [
            "192.168.1.20",
            "10.0.0.7",
            "172.16.5.5",
            "172.31.255.1",
            "100.64.0.1",
            "100.101.4.7",
            "100.127.255.254",
            "fd7a:115c:a1e0::1",
            "fd7a:115c:a1e0:ab12::7",
        ] {
            assert!(shareable(ip(ok)), "{ok}");
        }
    }

    #[test]
    fn what_this_device_gives_out_always_passes_the_filter() {
        assert!(local().into_iter().all(shareable));
    }

    #[test]
    fn only_internet_routable_addresses_identify_the_person() {
        for yes in ["8.8.8.8", "2001:db8::1", "2a00:1450::5", "203.0.113.9"] {
            assert!(identifies(ip(yes)), "{yes}");
        }
        for no in [
            "192.168.1.4",
            "10.1.1.1",
            "100.101.4.7",
            "127.0.0.1",
            "169.254.1.1",
            "::1",
            "fe80::1",
            "fd00::1",
            "fd7a:115c:a1e0::1",
        ] {
            assert!(!identifies(ip(no)), "{no}");
        }
    }

    #[test]
    fn the_route_is_told_by_range() {
        assert!(is_tailscale(ip("100.100.1.1")));
        assert!(is_tailscale(ip("fd7a:115c:a1e0::5")));
        assert!(!is_tailscale(ip("192.168.1.9")));
        assert!(!is_tailscale(ip("10.0.0.1")));
    }

    #[test]
    fn loopback_link_local_and_public_addresses_are_not() {
        for bad in [
            "127.0.0.1",
            "169.254.1.1",
            "8.8.8.8",
            "100.63.255.255",
            "100.128.0.1",
            "172.32.0.1",
            "::1",
            "fe80::1",
            "2001:db8::1",
            "fd7a:115c:a1e1::1",
            "fd00::1",
            "172.15.255.255",
            "192.169.0.1",
            "0.0.0.0",
            "::",
            "::ffff:192.168.1.1",
            "::ffff:8.8.8.8",
        ] {
            assert!(!shareable(ip(bad)), "{bad}");
        }
    }
}
