// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

//! Control protocol spoken inside the TLS tunnel before the URB phase.
//!
//! ```text
//! client                                   server
//!   Hello ─────────────────────────────────▶
//!   ◀──────────────────────────────── Welcome (tells whether client is trusted)
//!   [PairStart ──▶ ◀── PairStart]            only when either side is untrusted
//!   [PairConfirm ──▶ ◀── PairConfirm]
//!   or, without a PIN (when Welcome says `approval`):
//!   [PairRequest ──▶ ◀── PairCommit
//!    PairNonce ──▶ ◀── PairReveal            both show the code
//!                  ◀── PairAccepted]         once the server's user accepts
//!   ListDevices ──▶ ◀── Devices              any number of requests
//!   Import ──▶ ◀── Imported                  after this the stream carries raw USB/IP URBs
//! ```

use serde::{Deserialize, Serialize};
use usbnexus_proto::DeviceInfo;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    Hello {
        version: u32,
        name: String,
        /// The operating system's computer name (see [`crate::name`]);
        /// not sent by 1.0 and older.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        hostname: String,
    },
    PairStart {
        spake: Vec<u8>,
    },
    PairConfirm {
        mac: Vec<u8>,
    },
    /// Asks to pair without a PIN; the server's user accepts or rejects.
    PairRequest,
    PairNonce {
        nonce: Vec<u8>,
    },
    ListDevices,
    /// `device` is a device identity (see [`crate::device_id::DeviceId`]);
    /// older clients send a bus id.
    Import {
        #[serde(alias = "busid")]
        device: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    Welcome {
        version: u32,
        name: String,
        /// The operating system's computer name; not sent by 1.0 and older.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        hostname: String,
        client_trusted: bool,
        pairing_open: bool,
        /// The server accepts pairing requests without a PIN.
        #[serde(default)]
        approval: bool,
    },
    PairStart {
        spake: Vec<u8>,
    },
    PairConfirm {
        mac: Vec<u8>,
    },
    PairCommit {
        commitment: Vec<u8>,
    },
    PairReveal {
        nonce: Vec<u8>,
    },
    /// The server's user accepted the pairing request.
    PairAccepted,
    Devices {
        devices: Vec<ExportedDevice>,
    },
    Imported {
        device: DeviceInfo,
        /// Identity of the imported device; clients asking by bus id should
        /// use it from now on.
        #[serde(default)]
        id: Option<String>,
    },
    Error {
        code: ErrorCode,
        message: String,
        /// With `DeviceBusy`: this client's place in the queue for the
        /// device (1 = next).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        queue_position: Option<u32>,
    },
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExportedDevice {
    /// Device identity (see [`crate::device_id::DeviceId`]).
    #[serde(default)]
    pub id: String,
    /// Description of the device. While it is unplugged only the vendor and
    /// product id are filled in.
    pub info: DeviceInfo,
    /// Whether the device is plugged in.
    #[serde(default = "yes")]
    pub present: bool,
    /// Whether the asking computer may use the device.
    #[serde(default = "yes")]
    pub allowed: bool,
    /// Human readable product name, when known.
    #[serde(default)]
    pub product: Option<String>,
    #[serde(default)]
    pub manufacturer: Option<String>,
    /// Whether another client is currently using the device.
    pub in_use: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    Version,
    NotTrusted,
    PairingClosed,
    PairingFailed,
    NoSuchDevice,
    DeviceBusy,
    /// The computer is paired but not allowed to use the device.
    AccessDenied,
    Internal,
    Protocol,
    /// The server's user rejected the pairing request (or blocked this
    /// computer).
    PairingRejected,
    /// Nobody answered the pairing request in time.
    PairingTimeout,
    /// Too many pairing requests; ask again later.
    TryLater,
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ErrorCode::Version => "incompatible version",
            ErrorCode::NotTrusted => "not paired",
            ErrorCode::PairingClosed => "pairing is not open on the server",
            ErrorCode::PairingFailed => "pairing failed (wrong PIN?)",
            ErrorCode::NoSuchDevice => "no such device",
            ErrorCode::DeviceBusy => "device is in use",
            ErrorCode::AccessDenied => "not allowed to use this device",
            ErrorCode::Internal => "internal server error",
            ErrorCode::Protocol => "protocol error",
            ErrorCode::PairingRejected => "pairing request rejected",
            ErrorCode::PairingTimeout => "pairing request not answered",
            ErrorCode::TryLater => "too many pairing requests, try again later",
        })
    }
}

/// Error returned by the server, surfaced to client callers.
#[derive(Debug, thiserror::Error)]
#[error("{code}: {message}")]
pub struct RemoteError {
    pub code: ErrorCode,
    pub message: String,
    /// See [`ServerMsg::Error`].
    pub queue_position: Option<u32>,
}
