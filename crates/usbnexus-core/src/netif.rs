// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

//! This computer's network addresses, the one other computers on the local
//! network most likely use first.
//!
//! The operating system lists interfaces in no useful order; a VPN or a
//! virtual switch may come before the real network card. Addresses of a
//! card with a default gateway (Windows) or the one the default route
//! leaves from come first, those of VPNs and virtual adapters (WireGuard,
//! OpenVPN, Tailscale, ZeroTier, Hyper-V, VirtualBox, VMware, Docker, ...)
//! last. IPv4 comes before IPv6; loopback and link-local addresses are left
//! out.

use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// One address of an interface.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Candidate {
    ip: IpAddr,
    /// VPN or virtual adapter.
    is_virtual: bool,
    /// The adapter has a default gateway (known on Windows only).
    gateway: bool,
}

/// Names (or descriptions) of virtual adapters start with one of these.
const VIRTUAL_PREFIXES: &[&str] = &[
    "wg", "tun", "tap", "utun", "zt", "ppp", "veth", "br-", "docker", "virbr", "vboxnet", "vmnet", "lxc", "lxd", "cni",
    "flannel", "podman", "awdl", "llw", "ipsec",
];
/// ... or contain one of these.
const VIRTUAL_WORDS: &[&str] = &[
    "wireguard",
    "wintun",
    "tailscale",
    "zerotier",
    "vethernet",
    "hyper-v",
    "virtualbox",
    "vmware",
    "openvpn",
    "tap-windows",
    "nordlynx",
    "fortinet",
    "cisco anyconnect",
    "loopback",
];

fn is_virtual_name(name: &str) -> bool {
    let n = name.trim().to_lowercase();
    VIRTUAL_PREFIXES.iter().any(|p| n.starts_with(p)) || VIRTUAL_WORDS.iter().any(|w| n.contains(w))
}

/// The local address the default route leaves from (no packet is sent).
fn route_source() -> Option<IpAddr> {
    let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    s.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    Some(s.local_addr().ok()?.ip())
}

fn usable(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => !a.is_loopback() && !a.is_link_local() && !a.is_unspecified(),
        IpAddr::V6(a) => !a.is_loopback() && (a.segments()[0] & 0xffc0) != 0xfe80 && !a.is_unspecified(),
    }
}

/// Orders the candidates, best first, without duplicates.
fn rank(mut list: Vec<Candidate>, route: Option<IpAddr>) -> Vec<String> {
    list.retain(|c| usable(&c.ip));
    let class = |c: &Candidate| match (c.is_virtual, c.gateway || Some(c.ip) == route) {
        (false, true) => 0,
        (false, false) => 1,
        (true, _) => 2,
    };
    // Stable: equal addresses keep the operating system's order.
    list.sort_by_key(|c| (c.ip.is_ipv6(), class(c)));
    let mut out: Vec<String> = vec![];
    for c in list {
        let s = c.ip.to_string();
        if !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

/// This computer's addresses, best first (see the module documentation).
pub fn local_addresses() -> Vec<String> {
    rank(candidates(), route_source())
}

#[cfg(not(windows))]
fn candidates() -> Vec<Candidate> {
    let Ok(ifs) = if_addrs::get_if_addrs() else { return vec![] };
    ifs.into_iter().map(|i| Candidate { ip: i.ip(), is_virtual: is_virtual_name(&i.name), gateway: false }).collect()
}

/// Windows tells adapter types, descriptions and gateways apart.
#[cfg(windows)]
fn candidates() -> Vec<Candidate> {
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetAdaptersAddresses, GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER,
        GAA_FLAG_SKIP_MULTICAST, IP_ADAPTER_ADDRESSES_LH,
    };
    use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    use windows_sys::Win32::Networking::WinSock::AF_UNSPEC;
    const ERROR_BUFFER_OVERFLOW: u32 = 111;
    /// IF_TYPE_PROP_VIRTUAL (WireGuard, Wintun) and IF_TYPE_TUNNEL.
    const VIRTUAL_TYPES: [u32; 2] = [53, 131];

    let flags = GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
    let mut size: u32 = 16 * 1024;
    // u64 elements keep the structures aligned.
    let mut buf: Vec<u64>;
    let mut tries = 0;
    loop {
        buf = vec![0u64; (size as usize).div_ceil(8)];
        // SAFETY: the buffer holds `size` bytes; the call writes at most that.
        let rc = unsafe {
            GetAdaptersAddresses(AF_UNSPEC as u32, flags, std::ptr::null(), buf.as_mut_ptr().cast(), &mut size)
        };
        if rc == 0 {
            break;
        }
        tries += 1;
        if rc != ERROR_BUFFER_OVERFLOW || tries > 3 {
            return vec![];
        }
    }
    let mut out = vec![];
    let mut p = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
    while !p.is_null() {
        // SAFETY: a linked list inside `buf`, filled in by the call above.
        let a = unsafe { &*p };
        if a.OperStatus == IfOperStatusUp {
            // SAFETY: null or NUL-terminated strings inside `buf`.
            let (desc, friendly) = unsafe { (wide(a.Description), wide(a.FriendlyName)) };
            let is_virtual = VIRTUAL_TYPES.contains(&a.IfType) || is_virtual_name(&desc) || is_virtual_name(&friendly);
            let gateway = !a.FirstGatewayAddress.is_null();
            let mut u = a.FirstUnicastAddress;
            while !u.is_null() {
                // SAFETY: as above.
                let ua = unsafe { &*u };
                // SAFETY: the address points into `buf`.
                if let Some(ip) = unsafe { sockaddr_ip(ua.Address.lpSockaddr) } {
                    out.push(Candidate { ip, is_virtual, gateway });
                }
                u = ua.Next;
            }
        }
        p = a.Next;
    }
    out
}

/// Reads a NUL-terminated UTF-16 string.
///
/// # Safety
/// `p` must be null or point to a NUL-terminated string.
#[cfg(windows)]
unsafe fn wide(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut len = 0;
    while *p.add(len) != 0 {
        len += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
}

/// # Safety
/// `sa` must be null or point to a socket address of its family's size.
#[cfg(windows)]
unsafe fn sockaddr_ip(sa: *const windows_sys::Win32::Networking::WinSock::SOCKADDR) -> Option<IpAddr> {
    use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6, SOCKADDR_IN, SOCKADDR_IN6};
    if sa.is_null() {
        return None;
    }
    match (*sa).sa_family {
        AF_INET => {
            let v4 = &*(sa as *const SOCKADDR_IN);
            Some(IpAddr::V4(Ipv4Addr::from(u32::from_be(v4.sin_addr.S_un.S_addr))))
        }
        AF_INET6 => {
            let v6 = &*(sa as *const SOCKADDR_IN6);
            Some(IpAddr::V6(std::net::Ipv6Addr::from(v6.sin6_addr.u.Byte)))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(ip: &str, is_virtual: bool, gateway: bool) -> Candidate {
        Candidate { ip: ip.parse().unwrap(), is_virtual, gateway }
    }

    #[test]
    fn names() {
        for v in ["wg0", "WireGuard Tunnel", "tun0", "vEthernet (WSL)", "docker0", "VirtualBox Host-Only Network"] {
            assert!(is_virtual_name(v), "{v}");
        }
        for real in ["eth0", "enp3s0", "wlp2s0", "Ethernet 2", "Wi-Fi", "en0", "Intel(R) Ethernet I219-V"] {
            assert!(!is_virtual_name(real), "{real}");
        }
    }

    #[test]
    fn vpn_goes_last() {
        // The WireGuard address came first on a Windows computer.
        let list = vec![
            c("10.8.0.9", true, false),
            c("127.0.0.1", false, false),
            c("fe80::1", false, false),
            c("2001:db8::5", false, true),
            c("192.168.1.50", false, true),
        ];
        assert_eq!(rank(list, None), ["192.168.1.50", "10.8.0.9", "2001:db8::5"]);
    }

    #[test]
    fn default_route_first() {
        let list = vec![c("172.17.5.1", false, false), c("192.168.2.20", false, false)];
        assert_eq!(rank(list, Some("192.168.2.20".parse().unwrap())), ["192.168.2.20", "172.17.5.1"]);
    }
}
