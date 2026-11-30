// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

//! Which paired computers may use which shared devices.
//!
//! Identity is per computer (its paired certificate) and pairing is always
//! required. Each shared device then says who may use it: every paired
//! computer, or only the selected ones (chosen when the device is shared).
//!
//! Up to 0.1.x a server-wide [`Policy`] decided for devices without a
//! setting of their own; configurations with a restricted policy are
//! migrated by [`DeviceAccess::migrate`].

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// The server-wide default of 0.1.x, read from old configurations only.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Policy {
    #[default]
    Open,
    Restricted,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceMode {
    /// No choice made (devices shared by 0.1.x): every paired computer.
    #[default]
    Default,
    /// Every paired computer.
    Open,
    /// Only the computers in the device's list.
    Selected,
}

/// Access settings of one shared device.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceAccess {
    #[serde(default)]
    pub mode: DeviceMode,
    /// Fingerprints of the computers allowed when access is limited.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub allowed: BTreeSet<String>,
}

impl DeviceAccess {
    /// Every paired computer may use the device.
    pub fn everyone() -> Self {
        DeviceAccess { mode: DeviceMode::Open, allowed: BTreeSet::new() }
    }

    /// Only the computers in `allowed`.
    pub fn only(allowed: impl IntoIterator<Item = String>) -> Self {
        DeviceAccess { mode: DeviceMode::Selected, allowed: allowed.into_iter().collect() }
    }

    /// Whether every paired computer may use the device.
    pub fn is_open(&self) -> bool {
        self.mode != DeviceMode::Selected
    }

    /// Whether the computer with `fingerprint` may use the device.
    pub fn allows(&self, fingerprint: &str) -> bool {
        self.is_open() || self.allowed.contains(fingerprint)
    }

    /// Applies an old server-wide policy to a device that had no setting of
    /// its own, so nobody gains access through the upgrade. Returns whether
    /// anything changed.
    pub fn migrate(&mut self, policy: Policy) -> bool {
        if self.mode == DeviceMode::Default && policy == Policy::Restricted {
            self.mode = DeviceMode::Selected;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effective_access() {
        let mut a = DeviceAccess::default();
        assert!(a.allows("pc1"), "no choice made: everyone");
        a.allowed.insert("pc1".into());
        a.mode = DeviceMode::Selected;
        assert!(a.allows("pc1") && !a.allows("pc2"));
        assert!(DeviceAccess::everyone().allows("pc2"));
        assert!(DeviceAccess::only(["pc1".to_string()]).allows("pc1"));
    }

    #[test]
    fn old_restricted_policy_is_kept() {
        let mut a = DeviceAccess { mode: DeviceMode::Default, allowed: ["pc1".to_string()].into() };
        assert!(!a.clone().migrate(Policy::Open));
        assert!(a.migrate(Policy::Restricted));
        assert_eq!(a.mode, DeviceMode::Selected);
        assert!(a.allows("pc1") && !a.allows("pc2"));
        let mut open = DeviceAccess::everyone();
        assert!(!open.migrate(Policy::Restricted), "an explicit choice stays");
    }

    #[test]
    fn wire_format() {
        assert_eq!(serde_json::to_string(&Policy::Restricted).unwrap(), "\"restricted\"");
        let a: DeviceAccess = serde_json::from_str("{}").unwrap();
        assert_eq!(a, DeviceAccess::default());
    }
}
