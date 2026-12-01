// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

//! Finding USB Nexus computers on networks mDNS does not reach.
//!
//! mDNS stays inside one network segment; computers behind a router (e.g.
//! a firewall joining 192.168.2.x and 192.168.12.x) are found by probing
//! the address blocks the user listed. A probe opens the TLS tunnel and
//! reads the Welcome (name, certificate fingerprint), then closes it:
//! nothing is paired or changed on either side. As with mDNS, what is
//! found is only a candidate; trust comes from pairing.

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;

use crate::api::ApiError;
use crate::client::{self, ClientConfig};
use crate::discovery::Discovered;

/// Largest block accepted (a /22).
pub const MAX_HOSTS: u64 = 1024;
/// How long one address may take to answer.
const PROBE_TIMEOUT: Duration = Duration::from_millis(1500);
/// Addresses probed at the same time.
const PARALLEL: usize = 256;

fn invalid(network: &str, why: &str) -> anyhow::Error {
    ApiError::new("invalid_network", format!("{network}: {why}")).into()
}

/// Parses `192.168.12.0/24` (or a single address) into its base address
/// and prefix length.
fn parse(network: &str) -> Result<(Ipv4Addr, u8)> {
    let s = network.trim();
    let (ip, prefix) = match s.split_once('/') {
        Some((ip, p)) => (ip, p.parse::<u8>().map_err(|_| invalid(s, "bad prefix length"))?),
        None => (s, 32),
    };
    let ip: Ipv4Addr = ip.parse().map_err(|_| invalid(s, "not an IPv4 address"))?;
    if prefix > 32 {
        return Err(invalid(s, "bad prefix length"));
    }
    if (1u64 << (32 - prefix)) > MAX_HOSTS {
        return Err(invalid(s, "too large (at most /22, 1024 addresses)"));
    }
    let mask = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };
    Ok((Ipv4Addr::from(u32::from(ip) & mask), prefix))
}

/// The canonical form of a block, e.g. `192.168.12.7/24` → `192.168.12.0/24`.
pub fn normalize(network: &str) -> Result<String> {
    let (base, prefix) = parse(network)?;
    Ok(if prefix == 32 { base.to_string() } else { format!("{base}/{prefix}") })
}

/// The addresses of a block worth probing (without the network and
/// broadcast addresses of blocks larger than two).
pub fn hosts(network: &str) -> Result<Vec<Ipv4Addr>> {
    let (base, prefix) = parse(network)?;
    let first = u64::from(u32::from(base));
    let size = 1u64 << (32 - prefix);
    let (lo, hi) = if prefix >= 31 { (first, first + size) } else { (first + 1, first + size - 1) };
    Ok((lo..hi).map(|n| Ipv4Addr::from(n as u32)).collect())
}

/// Probes every address of `networks` on `port`; returns the USB Nexus
/// computers that answered (each once).
pub async fn scan(cfg: &ClientConfig, networks: &[String], port: u16) -> Vec<Discovered> {
    let mut addrs = vec![];
    for n in networks {
        match hosts(n) {
            Ok(h) => addrs.extend(h),
            Err(e) => tracing::warn!("not scanning {n}: {e:#}"),
        }
    }
    addrs.sort();
    addrs.dedup();
    let limit = Arc::new(tokio::sync::Semaphore::new(PARALLEL));
    let mut tasks = tokio::task::JoinSet::new();
    for ip in addrs {
        let (cfg, limit) = (cfg.clone(), limit.clone());
        tasks.spawn(async move {
            let _permit = limit.acquire_owned().await.ok()?;
            let addr = SocketAddr::from((ip, port));
            let found =
                tokio::time::timeout(PROBE_TIMEOUT, client::identify(&cfg, &addr.to_string())).await.ok()?.ok()?;
            Some(Discovered {
                name: found.name,
                hostname: found.hostname,
                fingerprint: found.fingerprint,
                addrs: vec![addr],
            })
        });
    }
    let mut found: Vec<Discovered> = vec![];
    while let Some(r) = tasks.join_next().await {
        if let Ok(Some(d)) = r {
            if !found.iter().any(|f| f.fingerprint == d.fingerprint) {
                found.push(d);
            }
        }
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks() {
        assert_eq!(normalize("192.168.12.7/24").unwrap(), "192.168.12.0/24");
        assert_eq!(normalize(" 10.0.0.5 ").unwrap(), "10.0.0.5");
        let h = hosts("192.168.12.0/24").unwrap();
        assert_eq!(h.len(), 254);
        assert_eq!(h[0], Ipv4Addr::new(192, 168, 12, 1));
        assert_eq!(h[253], Ipv4Addr::new(192, 168, 12, 254));
        assert_eq!(hosts("10.1.0.0/22").unwrap().len(), 1022);
        assert_eq!(hosts("10.0.0.5").unwrap(), [Ipv4Addr::new(10, 0, 0, 5)]);
        assert_eq!(hosts("10.0.0.4/31").unwrap().len(), 2);
    }

    #[test]
    fn bad_blocks() {
        for bad in ["10.0.0.0/21", "10.0.0.0/33", "fe80::1/64", "nonsense", "10.0.0.0/x"] {
            let e = normalize(bad).unwrap_err();
            assert_eq!(ApiError::from_anyhow(&e).code, "invalid_network", "{bad}");
        }
    }
}
