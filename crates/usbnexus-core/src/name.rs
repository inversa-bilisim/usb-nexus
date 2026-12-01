// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

//! Names of computers.
//!
//! Every computer has a name its user chooses (by default its host name),
//! which other computers show, and its host name (the operating system's
//! computer name), shown next to its address so the computer can be told
//! apart even when two have the same chosen name. Both are sent in the
//! control handshake and the mDNS record; paired computers update what they
//! remember on every connection.

use std::sync::{Arc, RwLock};

use anyhow::Result;

use crate::api::ApiError;

/// Longest name a user may choose, in characters.
pub const MAX_NAME_CHARS: usize = 40;
/// Longest name accepted from another computer, in characters.
const MAX_REMOTE_CHARS: usize = 64;

/// This computer's chosen name, shared by the server, the client and the
/// service, so a new name applies to the next connection at once.
#[derive(Clone)]
pub struct LocalName(Arc<RwLock<String>>);

impl LocalName {
    pub fn new(name: impl Into<String>) -> Self {
        LocalName(Arc::new(RwLock::new(name.into())))
    }

    pub fn get(&self) -> String {
        self.0.read().unwrap().clone()
    }

    pub fn set(&self, name: String) {
        *self.0.write().unwrap() = name;
    }
}

impl From<String> for LocalName {
    fn from(s: String) -> Self {
        LocalName::new(s)
    }
}

impl From<&str> for LocalName {
    fn from(s: &str) -> Self {
        LocalName::new(s)
    }
}

impl std::fmt::Debug for LocalName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.get())
    }
}

/// Checks a name chosen by the user and returns it without surrounding
/// spaces: not empty, at most [`MAX_NAME_CHARS`] characters, no control
/// characters.
pub fn validate(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(ApiError::new("invalid_name", "the name is empty").into());
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(ApiError::new("invalid_name", format!("at most {MAX_NAME_CHARS} characters")).into());
    }
    if name.chars().any(char::is_control) {
        return Err(ApiError::new("invalid_name", "the name contains control characters").into());
    }
    Ok(name.to_string())
}

/// Makes a name received from another computer safe to show and store.
pub fn from_peer(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).take(MAX_REMOTE_CHARS).collect::<String>().trim().to_string()
}

/// Like [`from_peer`]; `None` for an empty host name (older versions do
/// not send one).
pub fn host_from_peer(hostname: &str) -> Option<String> {
    Some(from_peer(hostname)).filter(|h| !h.is_empty())
}

/// The operating system's name of this computer (without a domain), read
/// once per process (renaming a computer needs a restart anyway).
pub fn hostname() -> String {
    static HOSTNAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    HOSTNAME.get_or_init(read_hostname).clone()
}

fn read_hostname() -> String {
    let clean = |s: String| {
        let s = s.trim();
        let s = s.split('.').next().unwrap_or(s).trim().to_string();
        Some(s).filter(|s| !s.is_empty())
    };
    let from_file = |p: &str| std::fs::read_to_string(p).ok().and_then(clean);
    let from_env = |v: &str| std::env::var(v).ok().and_then(clean);
    #[cfg(windows)]
    let found = from_env("COMPUTERNAME");
    #[cfg(target_os = "macos")]
    let found = std::process::Command::new("scutil")
        .args(["--get", "LocalHostName"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| clean(String::from_utf8_lossy(&o.stdout).into_owned()));
    #[cfg(not(any(windows, target_os = "macos")))]
    let found = from_file("/proc/sys/kernel/hostname").or_else(|| from_file("/etc/hostname"));
    found
        .or_else(|| from_env("COMPUTERNAME"))
        .or_else(|| from_env("HOSTNAME"))
        .or_else(|| from_file("/etc/hostname"))
        .unwrap_or_else(|| "usbnexus".into())
}

/// The name to show for a computer next to its address: its host name,
/// unless that is just its chosen name again.
pub fn distinct_host<'a>(name: &str, hostname: Option<&'a str>) -> Option<&'a str> {
    hostname.filter(|h| !h.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation() {
        assert_eq!(validate("  Muhasebe Yazıcısı ").unwrap(), "Muhasebe Yazıcısı");
        for bad in ["", "   ", "a\tb", &"ş".repeat(MAX_NAME_CHARS + 1)] {
            let e = validate(bad).unwrap_err();
            assert_eq!(ApiError::from_anyhow(&e).code, "invalid_name", "{bad:?}");
        }
        assert!(validate(&"ş".repeat(MAX_NAME_CHARS)).is_ok());
    }

    #[test]
    fn peer_names() {
        assert_eq!(from_peer(" Ofis\u{7}PC "), "OfisPC");
        assert_eq!(host_from_peer(""), None);
        assert_eq!(host_from_peer("WIN11-EV").as_deref(), Some("WIN11-EV"));
        assert_eq!(distinct_host("win11-ev", Some("WIN11-EV")), None);
        assert_eq!(distinct_host("Ofis", Some("WIN11-EV")), Some("WIN11-EV"));
    }

    #[test]
    fn shared_name() {
        let a = LocalName::from("eski");
        let b = a.clone();
        b.set("yeni".into());
        assert_eq!(a.get(), "yeni");
    }
}
