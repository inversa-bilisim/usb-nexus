// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

//! USB Nexus client: connects to servers, pairs, lists and attaches devices.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::client::TlsStream;
use tokio_rustls::TlsConnector;
use tracing::{debug, info, warn};
use usbnexus_proto::DeviceInfo;

use crate::backend::ImportBackend;
use crate::backoff::Backoff;
use crate::control::{ClientMsg, ErrorCode, ExportedDevice, RemoteError, ServerMsg};
use crate::frame::{read_frame, write_frame};
use crate::identity::Identity;
use crate::name::LocalName;
use crate::pairing::{approval_code, approval_commitment, approval_nonce, Pake, Role, APPROVAL_TIMEOUT};
use crate::relay::{relay, RelayEnd};
use crate::trust::{now_unix, Peer, TrustStore};
use crate::{discovery, tls, CONTROL_VERSION, DEFAULT_PORT};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REPLY_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone)]
pub struct ClientConfig {
    /// This computer's chosen name (see [`crate::name`]).
    pub name: LocalName,
    pub identity: Identity,
    /// Servers this computer may use.
    pub trust: TrustStore,
    /// Computers that may use this computer's devices. Pairing works both
    /// ways: a server paired with a PIN is added here as well.
    pub clients: TrustStore,
}

/// Errors callers may want to handle specifically.
#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error("pairing required with server {name} ({fingerprint})")]
    PairingRequired { name: String, fingerprint: String },
    #[error("server {0} could not be found")]
    NotFound(String),
    /// The server is too old to pair without a PIN.
    #[error("the server only pairs with a PIN")]
    ApprovalUnsupported,
}

/// An authenticated control session with a server.
pub struct Session {
    stream: TlsStream<TcpStream>,
    pub server_name: String,
    pub server_fingerprint: String,
    pub addr: String,
}

/// Adds the default port when `addr` has none.
pub fn with_default_port(addr: &str) -> String {
    let has_port =
        if let Some(rest) = addr.strip_prefix('[') { rest.contains("]:") } else { addr.matches(':').count() == 1 };
    if has_port {
        addr.to_string()
    } else if addr.contains(':') {
        format!("[{addr}]:{DEFAULT_PORT}")
    } else {
        format!("{addr}:{DEFAULT_PORT}")
    }
}

fn remote(code: ErrorCode, message: String) -> anyhow::Error {
    RemoteError { code, message, queue_position: None }.into()
}

async fn expect<T>(s: &mut TlsStream<TcpStream>, f: impl FnOnce(ServerMsg) -> Option<T>) -> Result<T> {
    let msg: ServerMsg = timeout(REPLY_TIMEOUT, read_frame(s)).await.context("server did not reply")??;
    if let ServerMsg::Error { code, message, queue_position } = msg {
        return Err(RemoteError { code, message, queue_position }.into());
    }
    f(msg).ok_or_else(|| remote(ErrorCode::Protocol, "unexpected reply".into()))
}

/// A TLS connection to a server after Hello/Welcome.
struct Handshake {
    stream: TlsStream<TcpStream>,
    addr: String,
    server_fp: String,
    server_name: String,
    server_host: Option<String>,
    /// TLS exporter value of this session.
    binding: [u8; 32],
    client_trusted: bool,
    approval: bool,
}

async fn handshake(cfg: &ClientConfig, addr: &str) -> Result<Handshake> {
    let addr = with_default_port(addr);
    let tcp = timeout(CONNECT_TIMEOUT, TcpStream::connect(&addr))
        .await
        .with_context(|| format!("connecting to {addr} timed out"))?
        .with_context(|| format!("connecting to {addr}"))?;
    tcp.set_nodelay(true)?;
    let connector = TlsConnector::from(tls::client_config(&cfg.identity)?);
    let mut stream = timeout(CONNECT_TIMEOUT, connector.connect(tls::server_name(), tcp))
        .await
        .context("TLS handshake timed out")??;
    let (server_fp, binding) = {
        let conn = stream.get_ref().1;
        (tls::peer_fingerprint(conn)?, tls::session_binding_client(conn)?)
    };

    let hello = ClientMsg::Hello { version: CONTROL_VERSION, name: cfg.name.get(), hostname: crate::name::hostname() };
    write_frame(&mut stream, &hello).await?;
    let (server_name, server_host, client_trusted, approval) = expect(&mut stream, |m| match m {
        ServerMsg::Welcome { version, name, hostname, client_trusted, approval, .. } if version == CONTROL_VERSION => {
            Some((name, hostname, client_trusted, approval))
        }
        _ => None,
    })
    .await?;
    let server_name = crate::name::from_peer(&server_name);
    let server_host = crate::name::host_from_peer(&server_host);
    // A paired server is shown with the name it gives itself now.
    for store in [&cfg.trust, &cfg.clients] {
        if let Err(e) = store.set_names(&server_fp, &server_name, server_host.as_deref()) {
            warn!("could not save the name of {server_name}: {e:#}");
        }
    }
    Ok(Handshake { stream, addr, server_fp, server_name, server_host, binding, client_trusted, approval })
}

/// Who answers at a probed address.
#[derive(Debug, Clone)]
pub struct Identified {
    pub name: String,
    pub hostname: Option<String>,
    pub fingerprint: String,
}

/// Who answers at `addr`. Nothing is paired on either side (a paired
/// server's name is updated); used to scan networks mDNS does not reach.
pub async fn identify(cfg: &ClientConfig, addr: &str) -> Result<Identified> {
    let h = handshake(cfg, addr).await?;
    Ok(Identified { name: h.server_name, hostname: h.server_host, fingerprint: h.server_fp })
}

/// Records a freshly paired server, both ways: this computer may use its
/// devices, and it may use this computer's devices.
fn trust_server(cfg: &ClientConfig, name: &str, hostname: Option<&str>, fingerprint: &str, addr: &str) -> Result<()> {
    let paired_at = now_unix();
    cfg.trust.add(Peer {
        name: name.to_string(),
        hostname: hostname.map(str::to_string),
        fingerprint: fingerprint.to_string(),
        last_addr: Some(addr.to_string()),
        paired_at,
    })?;
    if !cfg.clients.is_trusted(fingerprint) {
        cfg.clients.add(Peer {
            name: name.to_string(),
            hostname: hostname.map(str::to_string),
            fingerprint: fingerprint.to_string(),
            last_addr: None,
            paired_at,
        })?;
    }
    info!(server = %name, "paired with server");
    Ok(())
}

/// Connects to `addr` and authenticates. When the server is not yet paired
/// (in either direction) `pin` is required and pairing is performed.
pub async fn connect(cfg: &ClientConfig, addr: &str, pin: Option<&str>) -> Result<Session> {
    let Handshake { mut stream, addr, server_fp, server_name, server_host, binding, client_trusted, .. } =
        handshake(cfg, addr).await?;
    let server_trusted = cfg.trust.is_trusted(&server_fp);
    if !(server_trusted && client_trusted) {
        let Some(pin) = pin else {
            return Err(ClientError::PairingRequired { name: server_name, fingerprint: server_fp }.into());
        };
        let (pake, msg) = Pake::start(Role::Client, pin);
        write_frame(&mut stream, &ClientMsg::PairStart { spake: msg }).await?;
        let server_msg = expect(&mut stream, |m| match m {
            ServerMsg::PairStart { spake } => Some(spake),
            _ => None,
        })
        .await?;
        let confirm = pake.finish(&server_msg, &binding)?;
        write_frame(&mut stream, &ClientMsg::PairConfirm { mac: confirm.own_mac() }).await?;
        let mac = expect(&mut stream, |m| match m {
            ServerMsg::PairConfirm { mac } => Some(mac),
            _ => None,
        })
        .await?;
        if !confirm.verify_peer(&mac) {
            return Err(remote(ErrorCode::PairingFailed, "server confirmation invalid".into()));
        }
        trust_server(cfg, &server_name, server_host.as_deref(), &server_fp, &addr)?;
    } else {
        cfg.trust.set_last_addr(&server_fp, &addr)?;
    }

    Ok(Session { stream, server_name, server_fingerprint: server_fp, addr })
}

/// Pairs with `addr` without a PIN: asks the server's user to accept.
/// `on_code` gets the code both computers show (and the server's name)
/// as soon as it is known; then this waits for the answer, up to
/// [`APPROVAL_TIMEOUT`]. Already paired servers are simply connected.
pub async fn request_pairing(cfg: &ClientConfig, addr: &str, on_code: impl FnOnce(&str, &str)) -> Result<Session> {
    let Handshake { mut stream, addr, server_fp, server_name, server_host, binding, client_trusted, approval } =
        handshake(cfg, addr).await?;
    if cfg.trust.is_trusted(&server_fp) && client_trusted {
        cfg.trust.set_last_addr(&server_fp, &addr)?;
        return Ok(Session { stream, server_name, server_fingerprint: server_fp, addr });
    }
    if !approval {
        return Err(ClientError::ApprovalUnsupported.into());
    }
    write_frame(&mut stream, &ClientMsg::PairRequest).await?;
    let commitment = expect(&mut stream, |m| match m {
        ServerMsg::PairCommit { commitment } => Some(commitment),
        _ => None,
    })
    .await?;
    let nonce = approval_nonce();
    write_frame(&mut stream, &ClientMsg::PairNonce { nonce: nonce.to_vec() }).await?;
    let server_nonce = expect(&mut stream, |m| match m {
        ServerMsg::PairReveal { nonce } => Some(nonce),
        _ => None,
    })
    .await?;
    if approval_commitment(&server_nonce)[..] != commitment[..] {
        return Err(remote(ErrorCode::PairingFailed, "server nonce does not match its commitment".into()));
    }
    on_code(&approval_code(&binding, &nonce, &server_nonce), &server_name);
    let msg: ServerMsg = timeout(APPROVAL_TIMEOUT + REPLY_TIMEOUT, read_frame(&mut stream))
        .await
        .context("the server did not answer")??;
    match msg {
        ServerMsg::PairAccepted => {}
        ServerMsg::Error { code, message, queue_position } => {
            return Err(RemoteError { code, message, queue_position }.into())
        }
        _ => return Err(remote(ErrorCode::Protocol, "unexpected reply".into())),
    }
    trust_server(cfg, &server_name, server_host.as_deref(), &server_fp, &addr)?;
    Ok(Session { stream, server_name, server_fingerprint: server_fp, addr })
}

impl Session {
    pub async fn list(&mut self) -> Result<Vec<ExportedDevice>> {
        write_frame(&mut self.stream, &ClientMsg::ListDevices).await?;
        expect(&mut self.stream, |m| match m {
            ServerMsg::Devices { devices } => Some(devices),
            _ => None,
        })
        .await
    }

    /// Imports `device` (a device identity, or a bus id). Returns the
    /// device, its identity, and the stream, which from now on carries raw
    /// USB/IP URB traffic.
    pub async fn import(mut self, device: &str) -> Result<(DeviceInfo, String, TlsStream<TcpStream>)> {
        write_frame(&mut self.stream, &ClientMsg::Import { device: device.to_string() }).await?;
        let (info, id) = expect(&mut self.stream, |m| match m {
            ServerMsg::Imported { device, id } => Some((device, id)),
            _ => None,
        })
        .await?;
        // Older servers do not report the identity.
        Ok((info, id.unwrap_or_else(|| device.to_string()), self.stream))
    }
}

/// How to reach a server.
#[derive(Debug, Clone)]
pub enum Target {
    /// A fixed `host[:port]`.
    Addr(String),
    /// A paired server, found via mDNS by fingerprint, falling back to its
    /// last known address. Survives DHCP address changes.
    Peer { fingerprint: String },
}

impl Target {
    /// Resolves a user-supplied string: a paired peer's name or fingerprint,
    /// otherwise an address.
    pub fn parse(s: &str, trust: &TrustStore) -> Target {
        match trust.find(s) {
            Some(p) => Target::Peer { fingerprint: p.fingerprint },
            None => Target::Addr(s.to_string()),
        }
    }

    /// Connects to the target. For a paired peer the last known address is
    /// tried first; if it is unreachable the peer is looked up via mDNS. The
    /// server must present the expected fingerprint.
    pub async fn connect(&self, cfg: &ClientConfig, events: &impl Fn(AttachEvent)) -> Result<Session> {
        let fingerprint = match self {
            Target::Addr(a) => {
                events(AttachEvent::Connecting { addr: a.clone() });
                return connect(cfg, a, None).await;
            }
            Target::Peer { fingerprint } => fingerprint,
        };
        let check = |s: Session| -> Result<Session> {
            if s.server_fingerprint != *fingerprint {
                return Err(ClientError::NotFound(fingerprint.clone()).into());
            }
            Ok(s)
        };
        let last = cfg.trust.get(fingerprint).and_then(|p| p.last_addr);
        let mut last_err = None;
        if let Some(addr) = &last {
            events(AttachEvent::Connecting { addr: addr.clone() });
            match connect(cfg, addr, None).await.and_then(check) {
                Ok(s) => return Ok(s),
                Err(e) => last_err = Some(e),
            }
        }
        match discovery::find(fingerprint, Duration::from_secs(3)).await {
            Ok(Some(found)) => {
                for addr in found.addrs.iter().map(|a| a.to_string()).filter(|a| Some(a) != last.as_ref()) {
                    events(AttachEvent::Connecting { addr: addr.clone() });
                    match connect(cfg, &addr, None).await.and_then(check) {
                        Ok(s) => return Ok(s),
                        Err(e) => last_err = Some(e),
                    }
                }
            }
            Ok(None) => {}
            Err(e) => debug!("mDNS lookup failed: {e:#}"),
        }
        Err(last_err.unwrap_or_else(|| ClientError::NotFound(fingerprint.clone()).into()))
    }
}

/// Progress of [`attach_forever`], for display in the CLI or GUI.
#[derive(Debug, Clone)]
pub enum AttachEvent {
    Connecting {
        addr: String,
    },
    Attached {
        port: u32,
        device: DeviceInfo,
        /// Identity of the device on the server. When the attachment was
        /// asked for by bus id, later attempts use this instead.
        id: String,
    },
    /// The connection failed or dropped; `error.code` says why.
    Disconnected {
        error: crate::api::ApiError,
    },
    Retrying {
        delay: Duration,
    },
    /// Another computer uses the device; this one is `position` in its
    /// queue (1 = next) and asks again soon.
    Queued {
        position: u32,
    },
    /// The device was detached locally; the loop has ended.
    Detached,
}

/// How often to ask again for a device that is not plugged in.
const DEVICE_WAIT: Duration = Duration::from_secs(5);
/// How often a queued client asks again: well within the server's queue
/// lifetime and its reservation for the next in line.
const QUEUE_WAIT: Duration = Duration::from_secs(2);
/// Pause after a connection was lost while a device was attached, so the
/// local USB stack has removed the old virtual device (and, after a
/// hotplug, the server's operating system has finished enumerating the
/// device) before it is attached again.
const REATTACH_GRACE: Duration = Duration::from_secs(3);

/// Whether an error cannot be fixed by retrying. A missing device or a
/// missing permission is not permanent: the device may be plugged in, or
/// permission granted, later.
fn is_permanent(e: &anyhow::Error) -> bool {
    if e.downcast_ref::<ClientError>().is_some_and(|c| matches!(c, ClientError::PairingRequired { .. })) {
        return true;
    }
    if let Some(r) = e.downcast_ref::<RemoteError>() {
        return matches!(r.code, ErrorCode::NotTrusted | ErrorCode::Version | ErrorCode::PairingFailed);
    }
    false
}

/// Attaches `device` (a device identity, or a bus id) from `target` and
/// keeps it attached: when the network connection drops, or the device is
/// unplugged, it retries and re-attaches the device when it is back.
/// Returns when the device is detached locally or on a permanent error.
pub async fn attach_forever(
    cfg: &ClientConfig,
    target: &Target,
    device: &str,
    backend: Arc<dyn ImportBackend>,
    events: impl Fn(AttachEvent),
) -> Result<()> {
    let mut backoff = Backoff::default();
    let mut wanted = device.to_string();
    loop {
        let attempt = async {
            let session = target.connect(cfg, &events).await?;
            session.import(&wanted).await
        };
        let (device, id, stream) = match attempt.await {
            Ok(v) => v,
            Err(e) if is_permanent(&e) => return Err(e),
            Err(e) => {
                let error = crate::api::ApiError::from_anyhow(&e);
                let missing = error.code == "no_such_device";
                let queued = e.downcast_ref::<RemoteError>().and_then(|r| r.queue_position);
                if let Some(position) = queued {
                    debug!(position, "waiting in the device queue");
                    events(AttachEvent::Queued { position });
                    tokio::time::sleep(QUEUE_WAIT).await;
                    continue;
                }
                if missing {
                    debug!("waiting for the device: {e:#}");
                } else {
                    warn!("attach attempt failed: {e:#}");
                }
                events(AttachEvent::Disconnected { error });
                let delay = if missing { backoff.next_delay().min(DEVICE_WAIT) } else { backoff.next_delay() };
                events(AttachEvent::Retrying { delay });
                tokio::time::sleep(delay).await;
                continue;
            }
        };

        wanted.clone_from(&id);
        let (port, local) = backend.attach(&device).await.context("attaching device locally")?;
        backoff.reset();
        info!(device = %id, busid = %device.busid, port, "device attached");
        events(AttachEvent::Attached { port, device: device.clone(), id });

        match relay(stream, local).await {
            RelayEnd::Local(err) => {
                info!(port, "device detached locally: {}", describe_end(err.as_ref()));
                events(AttachEvent::Detached);
                return Ok(());
            }
            RelayEnd::Remote(err) => {
                info!(port, "connection to the device lost: {}; attaching again", describe_end(err.as_ref()));
                // Closing our socket already makes the kernel drop the port;
                // an explicit detach is a best-effort cleanup.
                let _ = backend.detach(port);
                let reason = err.map(|e| e.to_string()).unwrap_or_else(|| "connection closed".into());
                events(AttachEvent::Disconnected { error: crate::api::ApiError::new("connection_lost", reason) });
                let delay = backoff.next_delay().max(REATTACH_GRACE);
                events(AttachEvent::Retrying { delay });
                tokio::time::sleep(delay).await;
            }
        }
    }
}

fn describe_end(err: Option<&std::io::Error>) -> String {
    err.map(|e| e.to_string()).unwrap_or_else(|| "connection closed".into())
}

/// Finds a device by identity or bus id in a list, for friendlier error messages.
pub fn find_device<'a>(devices: &'a [ExportedDevice], device: &str) -> Result<&'a ExportedDevice> {
    devices
        .iter()
        .find(|d| d.id == device || (d.present && d.info.busid == device))
        .ok_or_else(|| anyhow!("no device {device} on server"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_port() {
        assert_eq!(with_default_port("10.0.0.1"), "10.0.0.1:3241");
        assert_eq!(with_default_port("host:99"), "host:99");
        assert_eq!(with_default_port("fe80::1"), "[fe80::1]:3241");
        assert_eq!(with_default_port("[fe80::1]:5"), "[fe80::1]:5");
    }
}
