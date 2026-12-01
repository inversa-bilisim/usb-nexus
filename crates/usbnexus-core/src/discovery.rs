// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

//! LAN discovery of USB Nexus servers via mDNS / DNS-SD.
//!
//! Servers advertise `_usbnexus._tcp.local.` with their certificate fingerprint
//! in the TXT record. Discovery only finds candidates: trust is always
//! established by the TLS fingerprint check, never by mDNS data.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use anyhow::{Context, Result};
use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};

pub const SERVICE_TYPE: &str = "_usbnexus._tcp.local.";

/// Keeps a service registered while alive.
pub struct Advertiser {
    daemon: ServiceDaemon,
    fullname: String,
    port: u16,
    fingerprint: String,
}

impl Drop for Advertiser {
    fn drop(&mut self) {
        let _ = self.daemon.unregister(&self.fullname);
        let _ = self.daemon.shutdown();
    }
}

/// Makes a string safe to use as a DNS label.
fn label(name: &str) -> String {
    let s: String =
        name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' }).take(40).collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() {
        "usbnexus".into()
    } else {
        s
    }
}

/// The DNS-SD instance name: unique on the network as long as host names
/// are (chosen names may repeat), and readable by 1.0 and older, which show
/// it as the computer's name. At most 63 bytes.
fn instance(name: &str, hostname: &str) -> String {
    let full = match crate::name::distinct_host(name, Some(hostname)) {
        Some(host) => format!("{name} ({host})"),
        None => name.to_string(),
    };
    let mut out = String::new();
    for c in full.chars() {
        if out.len() + c.len_utf8() > 63 {
            break;
        }
        out.push(c);
    }
    out
}

fn record(name: &str, port: u16, fingerprint: &str) -> Result<ServiceInfo> {
    let hostname = crate::name::hostname();
    let host = format!("{}-{}.local.", label(&hostname), &fingerprint[..8.min(fingerprint.len())]);
    // The full names travel in the TXT record (values up to 255 bytes).
    let props = [("fp", fingerprint), ("v", "1"), ("name", name), ("host", hostname.as_str())];
    Ok(ServiceInfo::new(SERVICE_TYPE, &instance(name, &hostname), &host, "", port, &props[..])
        .context("building mDNS record")?
        .enable_addr_auto())
}

pub fn advertise(name: &str, port: u16, fingerprint: &str) -> Result<Advertiser> {
    let daemon = ServiceDaemon::new().context("starting mDNS")?;
    let info = record(name, port, fingerprint)?;
    let fullname = info.get_fullname().to_string();
    daemon.register(info).context("registering mDNS service")?;
    Ok(Advertiser { daemon, fullname, port, fingerprint: fingerprint.to_string() })
}

impl Advertiser {
    /// Announces a new name of this computer.
    pub fn rename(&mut self, name: &str) -> Result<()> {
        let info = record(name, self.port, &self.fingerprint)?;
        let _ = self.daemon.unregister(&self.fullname);
        self.fullname = info.get_fullname().to_string();
        self.daemon.register(info).context("registering mDNS service")?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovered {
    pub name: String,
    /// Host name (not announced by 1.0 and older).
    pub hostname: Option<String>,
    pub fingerprint: String,
    pub addrs: Vec<SocketAddr>,
}

fn to_discovered(info: &ServiceInfo) -> Option<Discovered> {
    let fingerprint = info.get_property_val_str("fp")?.to_string();
    let instance = info.get_fullname().strip_suffix(SERVICE_TYPE)?.trim_end_matches('.').to_string();
    let name =
        info.get_property_val_str("name").map(crate::name::from_peer).filter(|n| !n.is_empty()).unwrap_or(instance);
    let hostname = info.get_property_val_str("host").and_then(crate::name::host_from_peer);
    let port = info.get_port();
    let mut addrs: Vec<SocketAddr> = info.get_addresses().iter().map(|ip| SocketAddr::new(*ip, port)).collect();
    // Prefer IPv4, then global IPv6; link-local IPv6 needs a scope id we do not have.
    addrs.retain(|a| match a.ip() {
        IpAddr::V6(v6) => (v6.segments()[0] & 0xffc0) != 0xfe80,
        IpAddr::V4(_) => true,
    });
    addrs.sort_by_key(|a| a.is_ipv6());
    Some(Discovered { name, hostname, fingerprint, addrs })
}

async fn run_browse(wait: Duration, stop_on: Option<&str>) -> Result<Vec<Discovered>> {
    let daemon = ServiceDaemon::new().context("starting mDNS")?;
    let rx = daemon.browse(SERVICE_TYPE).context("browsing mDNS")?;
    let mut found: HashMap<String, Discovered> = HashMap::new();
    let deadline = tokio::time::Instant::now() + wait;
    loop {
        let ev = tokio::time::timeout_at(deadline, rx.recv_async()).await;
        match ev {
            Ok(Ok(ServiceEvent::ServiceResolved(info))) => {
                if let Some(d) = to_discovered(&info) {
                    let hit = stop_on == Some(d.fingerprint.as_str());
                    found.insert(d.fingerprint.clone(), d);
                    if hit {
                        break;
                    }
                }
            }
            Ok(Ok(_)) => {}
            Ok(Err(_)) | Err(_) => break,
        }
    }
    let _ = daemon.stop_browse(SERVICE_TYPE);
    let _ = daemon.shutdown();
    let mut v: Vec<_> = found.into_values().collect();
    v.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(v)
}

/// Lists servers seen on the LAN within `wait`.
pub async fn browse(wait: Duration) -> Result<Vec<Discovered>> {
    run_browse(wait, None).await
}

/// Looks for a server with the given fingerprint, returning as soon as found.
pub async fn find(fingerprint: &str, wait: Duration) -> Result<Option<Discovered>> {
    Ok(run_browse(wait, Some(fingerprint)).await?.into_iter().find(|d| d.fingerprint == fingerprint))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(label("Ofis PC (1)"), "Ofis-PC--1");
        assert_eq!(label("***"), "usbnexus");
    }

    #[test]
    fn instances() {
        assert_eq!(instance("WIN11-EV", "win11-ev"), "WIN11-EV");
        assert_eq!(instance("Muhasebe", "WIN11-EV"), "Muhasebe (WIN11-EV)");
        let long = instance(&"ş".repeat(40), "HOST");
        assert!(long.len() <= 63 && long.starts_with('ş'));
    }
}
