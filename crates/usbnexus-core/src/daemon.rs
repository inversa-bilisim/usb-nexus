// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

//! The USB Nexus service: one long-running process that shares local devices,
//! keeps remote devices attached, and answers the local API.
//!
//! Its settings (shared devices and who may use them, attachments) are saved in
//! `config.json` in the state directory and restored on start-up, so shares
//! and attachments survive reboots. Configurations of older versions, which
//! refer to devices by bus id, are migrated as the devices are seen.
//!
//! Shared devices are looked up every few seconds, so a device that is
//! unplugged stays shared and is offered again when it comes back.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tracing::{debug, warn};

use crate::access::{DeviceAccess, DeviceMode, Policy};
use crate::api::{
    ApiError, AttachState, AttachmentView, DiscoveredView, IncomingPairView, LocalDeviceView, OutgoingPairState,
    OutgoingPairView, PairingView, PeersView, QueueEntry, ReleaseView, RemoteDeviceView, Request, Response, Roles,
    SetupIssue, StatusView, UpdateView, UsageView, WebStatusView,
};
use crate::backend::{DeviceHost, ImportBackend, SharedDevice, SharedExport};
use crate::client::{self, AttachEvent, ClientConfig, Target};
use crate::device_id::DeviceId;
use crate::discovery;
use crate::handover::{DeviceKind, Handover};
use crate::identity::Identity;
use crate::name::LocalName;
use crate::server::{DeviceUse, Server, ServerConfig, ServerEvent};
use crate::trust::{Peer, TrustStore};
use crate::update::{self, UpdateSettings};
use crate::usage::{UsageEntry, UsageKind, UsageLog, DEFAULT_RETENTION_DAYS};
use crate::web::{self, WebServer, WebSettings};

/// How often connected devices are looked up.
const POLL_INTERVAL: Duration = Duration::from_secs(3);
/// How often old usage log entries are dropped.
const PRUNE_INTERVAL: Duration = Duration::from_secs(3600);
/// Repeated refusals of the same device to the same computer are recorded
/// at most this often.
const DENIED_LOG_INTERVAL: Duration = Duration::from_secs(3600);

pub struct DaemonOptions {
    pub state_dir: PathBuf,
    pub name: String,
    pub listen: String,
    pub mdns: bool,
    pub host: Arc<dyn DeviceHost>,
    pub import: Arc<dyn ImportBackend>,
    /// Optional observer of server activity (pairings, exports).
    pub events: Option<Arc<dyn Fn(ServerEvent) + Send + Sync>>,
}

/// Reports what the computer still needs for `roles`.
pub type SetupCheck = Arc<dyn Fn(Roles) -> Vec<SetupIssue> + Send + Sync>;
/// Applies a new log level to the running process (set by the binary,
/// which owns the logging setup).
pub type LogHook = Arc<dyn Fn(&str) + Send + Sync>;

/// Builds the backends for a set of roles, installing what they need first
/// (drivers); also returns whether that needs a restart of the computer.
pub type BackendFactory =
    Arc<dyn Fn(Roles) -> Result<(Arc<dyn DeviceHost>, Arc<dyn ImportBackend>, bool)> + Send + Sync>;

fn default_retention() -> u32 {
    DEFAULT_RETENTION_DAYS
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Config {
    /// Shared devices (older versions saved bus ids).
    #[serde(default)]
    shared: Vec<SharedDevice>,
    /// Server-wide access policy of 0.1.x; migrated into the devices'
    /// own settings at start-up and not written again.
    #[serde(default, skip_serializing)]
    policy: Option<Policy>,
    #[serde(default)]
    attachments: Vec<SavedAttachment>,
    #[serde(default)]
    web: WebSettings,
    #[serde(default = "default_retention")]
    usage_retention_days: u32,
    /// Set by the installer; `None` (older versions): both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    roles: Option<Roles>,
    /// How much the service logs; `None`: info.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    log_level: Option<String>,
    #[serde(default)]
    updates: UpdateSettings,
    /// Address blocks to scan besides the local network (mDNS).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    networks: Vec<String>,
    /// The name other computers see; `None`: the host name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            shared: vec![],
            policy: None,
            attachments: vec![],
            web: WebSettings::default(),
            usage_retention_days: DEFAULT_RETENTION_DAYS,
            roles: None,
            log_level: None,
            updates: UpdateSettings::default(),
            networks: vec![],
            name: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct SavedAttachment {
    server: String,
    /// Device identity on the server (older versions saved a bus id).
    #[serde(alias = "busid")]
    device: String,
    /// Device name as listed by the server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    /// Paused by the user: not attached until resumed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    paused: bool,
}

/// (server fingerprint, device identity)
type Key = (String, String);

/// What the service knows about updates.
#[derive(Default)]
struct UpdateState {
    latest: Option<update::Release>,
    checked_at: Option<u64>,
    error: Option<String>,
    installing: bool,
}

/// A pairing request this computer made, see [`Request::RequestPairing`].
struct Outgoing {
    /// (code, server name), once known.
    code: Arc<Mutex<Option<(String, String)>>>,
    result: Arc<Mutex<Option<std::result::Result<Peer, ApiError>>>>,
    started: Instant,
    task: JoinHandle<()>,
}

impl Outgoing {
    fn view(&self, id: u64) -> OutgoingPairView {
        let (code, server_name) = self.code.lock().unwrap().clone().unzip();
        let state = match self.result.lock().unwrap().clone() {
            Some(Ok(peer)) => OutgoingPairState::Accepted { peer },
            Some(Err(error)) => OutgoingPairState::Failed { error },
            None => OutgoingPairState::Waiting {
                remaining_secs: crate::pairing::APPROVAL_TIMEOUT.saturating_sub(self.started.elapsed()).as_secs(),
            },
        };
        OutgoingPairView { id, code, server_name, state }
    }
}

struct Slot {
    state: Arc<Mutex<AttachState>>,
    /// Vendor id, product id and bus id when last attached.
    seen: Arc<Mutex<Option<(u16, u16, String)>>>,
    task: JoinHandle<()>,
}

struct Inner {
    name: LocalName,
    fingerprint: String,
    listen: String,
    config_path: PathBuf,
    config: Mutex<Config>,
    server: Server,
    export: Arc<SharedExport>,
    client: ClientConfig,
    clients: TrustStore,
    blocked: TrustStore,
    outgoing: Mutex<HashMap<u64, Outgoing>>,
    next_outgoing: std::sync::atomic::AtomicU64,
    /// Replaced when the roles change (see [`BackendFactory`]).
    import: Mutex<Arc<dyn ImportBackend>>,
    backends: Mutex<Option<BackendFactory>>,
    setup_check: Mutex<Option<SetupCheck>>,
    log_hook: Mutex<Option<LogHook>>,
    reboot_required: std::sync::atomic::AtomicBool,
    attachments: Mutex<HashMap<Key, Slot>>,
    usage: Arc<UsageLog>,
    poller: Mutex<Option<JoinHandle<()>>>,
    update: Mutex<UpdateState>,
    /// Looks for releases in the background (see [`Daemon::check_updates_daily`]).
    update_checker: Mutex<Option<JoinHandle<()>>>,
    mdns: Mutex<Option<discovery::Advertiser>>,
    state_dir: PathBuf,
    /// Running web interface, or why it could not start.
    web: tokio::sync::Mutex<Result<Option<WebServer>, String>>,
}

#[derive(Clone)]
pub struct Daemon {
    inner: Arc<Inner>,
}

fn ok<T: Serialize>(v: T) -> Response {
    match serde_json::to_value(v) {
        Ok(data) => Response::Ok { data },
        Err(e) => Response::Error { error: ApiError::new("internal", e.to_string()) },
    }
}

fn err(e: anyhow::Error) -> Response {
    Response::Error { error: ApiError::from_anyhow(&e) }
}

/// Usage log entry for a server event.
fn usage_entry(ev: &ServerEvent) -> UsageEntry {
    let with_use = |kind, u: &DeviceUse| UsageEntry {
        computer: Some(u.client.clone()),
        fingerprint: Some(u.fingerprint.clone()),
        address: Some(u.addr.ip().to_string()),
        device: Some(u.device.clone()),
        device_name: u.device_name.clone(),
        ..UsageEntry::now(kind)
    };
    match ev {
        ServerEvent::Paired { name, fingerprint, addr } => UsageEntry {
            computer: Some(name.clone()),
            fingerprint: Some(fingerprint.clone()),
            address: Some(addr.ip().to_string()),
            ..UsageEntry::now(UsageKind::Paired)
        },
        ServerEvent::PairingFailed { addr, name, fingerprint } => UsageEntry {
            computer: Some(name.clone()),
            fingerprint: Some(fingerprint.clone()),
            address: Some(addr.ip().to_string()),
            ..UsageEntry::now(UsageKind::PairingFailed)
        },
        ServerEvent::Exported(u) => with_use(UsageKind::Attached, u),
        ServerEvent::Released { usage, duration } => {
            UsageEntry { duration_secs: Some(duration.as_secs()), ..with_use(UsageKind::Detached, usage) }
        }
        ServerEvent::Denied(u) => with_use(UsageKind::Denied, u),
    }
}

/// Whether a saved attachment key refers to a device listed by a server.
fn refers_to(saved: &str, id: &str, busid: Option<&str>) -> bool {
    saved == id || (DeviceId::parse(saved).is_legacy() && Some(saved) == busid)
}

fn read_config(path: &Path) -> Result<Config> {
    match std::fs::read(path) {
        Ok(data) => serde_json::from_slice(&data).with_context(|| format!("parsing {}", path.display())),
        Err(_) => Ok(Config::default()),
    }
}

fn write_config(path: &Path, config: &Config) -> Result<()> {
    let data = serde_json::to_vec_pretty(config)?;
    let tmp = path.with_extension("tmp");
    // Holds the web password hash: owner-only.
    crate::identity::write_private(&tmp, &data)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Settings an installer applies while the service is stopped; `None`
/// fields keep their current value.
#[derive(Debug, Default)]
pub struct Setup {
    pub roles: Option<Roles>,
    /// Turns the web interface on or off.
    pub web_enabled: Option<bool>,
    pub web_lan: Option<bool>,
    pub web_port: Option<u16>,
    /// New web password (at least 8 characters).
    pub web_password: Option<String>,
    /// The name other computers see; an unusable one is ignored.
    pub name: Option<String>,
}

/// Roles saved in `state_dir`; both if none were chosen.
pub fn saved_roles(state_dir: &Path) -> Roles {
    read_config(&state_dir.join("config.json")).ok().and_then(|c| c.roles).unwrap_or_default()
}

/// The name chosen for this computer, if any.
pub fn saved_name(state_dir: &Path) -> Option<String> {
    read_config(&state_dir.join("config.json")).ok().and_then(|c| c.name)
}

/// The log level saved in `state_dir` (`info` by default), for setting up
/// logging before the daemon starts.
pub fn saved_log_level(state_dir: &Path) -> String {
    read_config(&state_dir.join("config.json"))
        .ok()
        .and_then(|c| c.log_level)
        .unwrap_or_else(crate::api::default_log_level)
}

/// Web settings saved in `state_dir`.
pub fn saved_web(state_dir: &Path) -> WebSettings {
    read_config(&state_dir.join("config.json")).map(|c| c.web).unwrap_or_default()
}

/// Writes `setup` into the configuration in `state_dir`, for the next
/// start of the service. Enabling the web interface needs a password,
/// given now or set before.
pub fn apply_setup(state_dir: &Path, setup: Setup) -> Result<()> {
    std::fs::create_dir_all(state_dir).with_context(|| format!("creating {}", state_dir.display()))?;
    let path = state_dir.join("config.json");
    let mut config = read_config(&path)?;
    if let Some(roles) = setup.roles {
        config.roles = Some(roles);
    }
    if let Some(name) = setup.name {
        match crate::name::validate(&name) {
            Ok(name) => config.name = Some(name),
            Err(e) => warn!("name not changed: {e:#}"),
        }
    }
    let web = &mut config.web;
    if let Some(password) = setup.web_password {
        web.password_hash = Some(web::hash_password(&password)?);
    }
    if let Some(lan) = setup.web_lan {
        web.lan = lan;
    }
    if let Some(port) = setup.web_port {
        web.port = Some(port);
    }
    if let Some(enabled) = setup.web_enabled {
        if enabled && web.password_hash.is_none() {
            return Err(ApiError::new("password_required", "set a web password first").into());
        }
        web.enabled = enabled;
    }
    write_config(&path, &config)
}

impl Daemon {
    /// Loads state, starts the server and restores saved attachments.
    pub async fn start(opts: DaemonOptions) -> Result<Daemon> {
        std::fs::create_dir_all(&opts.state_dir).with_context(|| format!("creating {}", opts.state_dir.display()))?;
        let identity = Identity::load_or_create(&opts.state_dir, &opts.name)?;
        let clients = TrustStore::load(&opts.state_dir.join("trusted-clients.json"))?;
        let servers = TrustStore::load(&opts.state_dir.join("trusted-servers.json"))?;
        let blocked = TrustStore::load(&opts.state_dir.join("blocked.json"))?;
        let config_path = opts.state_dir.join("config.json");
        let mut config = read_config(&config_path)?;
        // 0.1.x: a restricted server-wide policy becomes the setting of each
        // device that followed it.
        if let Some(policy) = config.policy.take() {
            for s in &mut config.shared {
                s.access.migrate(policy);
            }
            write_config(&config_path, &config)?;
        }
        let usage = Arc::new(UsageLog::open(&opts.state_dir.join("usage.log"), config.usage_retention_days));
        // A name chosen in the installer or the app wins over the default.
        let name = LocalName::new(config.name.clone().unwrap_or(opts.name));

        let export = Arc::new(SharedExport::new(opts.host.clone(), config.shared.clone()));
        let events = {
            let (log, forward) = (usage.clone(), opts.events.clone());
            // A client waiting for permission asks again and again; its
            // refusals are recorded once per DENIED_LOG_INTERVAL.
            let denied: Mutex<HashMap<(String, String), Instant>> = Mutex::default();
            Arc::new(move |ev: ServerEvent| {
                let record = match &ev {
                    ServerEvent::Denied(u) => {
                        let mut denied = denied.lock().unwrap();
                        denied.retain(|_, t| t.elapsed() < DENIED_LOG_INTERVAL);
                        denied.insert((u.fingerprint.clone(), u.device.clone()), Instant::now()).is_none()
                    }
                    _ => true,
                };
                if record {
                    log.record(usage_entry(&ev));
                }
                if let Some(f) = &forward {
                    f(ev);
                }
            })
        };
        let server = Server::with_events(
            ServerConfig {
                name: name.clone(),
                identity: identity.clone(),
                trust: clients.clone(),
                servers: servers.clone(),
                blocked: blocked.clone(),
                backend: export.clone(),
            },
            events,
        )?;
        let listener =
            TcpListener::bind(&opts.listen).await.with_context(|| format!("listening on {}", opts.listen))?;
        let listen = listener.local_addr()?.to_string();
        let port = listener.local_addr()?.port();
        {
            let server = server.clone();
            tokio::spawn(async move {
                if let Err(e) = server.serve(listener).await {
                    warn!("server stopped: {e:#}");
                }
            });
        }
        let mdns = if opts.mdns {
            discovery::advertise(&name.get(), port, server.fingerprint())
                .map_err(|e| warn!("mDNS unavailable: {e:#}"))
                .ok()
        } else {
            None
        };

        let saved = config.attachments.clone();
        let daemon = Daemon {
            inner: Arc::new(Inner {
                name: name.clone(),
                fingerprint: identity.fingerprint(),
                listen,
                config_path,
                config: Mutex::new(config),
                server,
                export,
                client: ClientConfig { name, identity, trust: servers, clients: clients.clone() },
                clients,
                blocked,
                outgoing: Mutex::new(HashMap::new()),
                next_outgoing: Default::default(),
                import: Mutex::new(opts.import),
                backends: Mutex::new(None),
                setup_check: Mutex::new(None),
                log_hook: Mutex::new(None),
                reboot_required: Default::default(),
                attachments: Mutex::new(HashMap::new()),
                usage,
                poller: Mutex::new(None),
                update: Mutex::default(),
                update_checker: Mutex::new(None),
                mdns: Mutex::new(mdns),
                state_dir: opts.state_dir.clone(),
                web: tokio::sync::Mutex::new(Ok(None)),
            }),
        };
        {
            let d = daemon.clone();
            tokio::task::spawn_blocking(move || d.poll_devices()).await?;
        }
        *daemon.inner.poller.lock().unwrap() = Some(daemon.spawn_poller());
        if daemon.roles().client {
            for a in saved.iter().filter(|a| !a.paused) {
                daemon.spawn_attachment(&a.server, &a.device);
            }
        }
        daemon.restart_web().await;
        Ok(daemon)
    }

    /// Looks for a new release once a day while automatic checks are on.
    /// Not started by [`Daemon::start`] (tests and `serve` stay offline);
    /// the service calls it.
    pub fn check_updates_daily(&self) {
        let weak = Arc::downgrade(&self.inner);
        let task = tokio::spawn(async move {
            // Let the computer finish starting up first.
            tokio::time::sleep(Duration::from_secs(60)).await;
            loop {
                let Some(inner) = weak.upgrade() else { return };
                let daemon = Daemon { inner };
                let due = {
                    let auto = daemon.inner.config.lock().unwrap().updates.auto_check;
                    let last = daemon.inner.update.lock().unwrap().checked_at;
                    let now = crate::trust::now_unix();
                    auto && last.map_or(true, |t| now.saturating_sub(t) >= update::CHECK_INTERVAL.as_secs())
                };
                if due {
                    if let Err(e) = daemon.check_updates().await {
                        debug!("update check failed: {e:#}");
                    }
                }
                drop(daemon);
                tokio::time::sleep(Duration::from_secs(3600)).await;
            }
        });
        if let Some(old) = self.inner.update_checker.lock().unwrap().replace(task) {
            old.abort();
        }
    }

    /// Asks GitHub for a newer release.
    async fn check_updates(&self) -> Result<()> {
        let prereleases = self.inner.config.lock().unwrap().updates.prereleases;
        let found = tokio::task::spawn_blocking(move || update::check(prereleases)).await?;
        let mut st = self.inner.update.lock().unwrap();
        st.checked_at = Some(crate::trust::now_unix());
        match found {
            Ok(latest) => {
                if let Some(r) = &latest {
                    tracing::info!(version = %r.version, "a new release is available");
                }
                st.latest = latest;
                st.error = None;
                Ok(())
            }
            Err(e) => {
                st.error = Some(format!("{e:#}"));
                Err(e)
            }
        }
    }

    fn update_view(&self) -> UpdateView {
        let settings = self.inner.config.lock().unwrap().updates.clone();
        let st = self.inner.update.lock().unwrap();
        let installable = st.latest.as_ref().is_some_and(|r| !update::pick(r, update::installer()).is_empty());
        UpdateView {
            current: update::CURRENT.to_string(),
            latest: st.latest.as_ref().map(|r| ReleaseView {
                version: r.version.clone(),
                prerelease: r.prerelease,
                notes_url: r.notes_url.clone(),
            }),
            installable,
            checked_at: st.checked_at,
            error: st.error.clone(),
            installing: st.installing,
            auto_check: settings.auto_check,
            prereleases: settings.prereleases,
        }
    }

    /// Downloads and checks the newest release, then starts its installer.
    fn install_update(&self) -> Result<()> {
        let release = {
            let mut st = self.inner.update.lock().unwrap();
            if st.installing {
                return Err(ApiError::new("busy", "an update is already being installed").into());
            }
            let Some(r) = st.latest.clone() else {
                return Err(ApiError::new("no_update", "no newer release was found").into());
            };
            st.installing = true;
            st.error = None;
            r
        };
        let daemon = self.clone();
        let dir = self.inner.state_dir.join("updates");
        tokio::task::spawn_blocking(move || {
            let installer = update::installer();
            let assets = update::pick(&release, installer);
            let result = update::download(&release, &assets, &dir).and_then(|files| {
                tracing::info!(version = %release.version, "installing the update");
                update::install(installer, &files)
            });
            if let Err(e) = result {
                warn!("update failed: {e:#}");
                let mut st = daemon.inner.update.lock().unwrap();
                st.installing = false;
                st.error = Some(format!("{e:#}"));
            }
            // On success the installer restarts the service; until then the
            // state says "installing".
        });
        Ok(())
    }

    pub fn server(&self) -> &Server {
        &self.inner.server
    }

    fn roles(&self) -> Roles {
        self.inner.config.lock().unwrap().roles.unwrap_or_default()
    }

    /// Lets the service switch backends when the roles change; without it,
    /// `set_roles` only records them.
    pub fn set_backend_factory(&self, factory: BackendFactory) {
        *self.inner.backends.lock().unwrap() = Some(factory);
    }

    /// Lets the service report what the computer still needs for its
    /// roles (asked on every status request, so keep it cheap).
    pub fn set_setup_check(&self, check: SetupCheck) {
        *self.inner.setup_check.lock().unwrap() = Some(check);
    }

    /// Lets `set_log_level` requests change the running process's logging.
    pub fn set_log_hook(&self, hook: LogHook) {
        *self.inner.log_hook.lock().unwrap() = Some(hook);
    }

    /// Applies new roles: prepares and switches the backends, ends what the
    /// dropped roles were doing and resumes saved attachments for a new
    /// client role. Returns whether the computer needs a restart.
    async fn set_roles(&self, roles: Roles) -> Result<bool> {
        if !roles.server && !roles.client {
            return Err(ApiError::new("invalid", "at least one role is needed").into());
        }
        let old = self.roles();
        let factory = self.inner.backends.lock().unwrap().clone();
        if let Some(factory) = factory {
            // Installing drivers can take a while.
            let (host, import, reboot) = tokio::task::spawn_blocking(move || factory(roles)).await??;
            if old.server && !roles.server {
                self.inner.server.disconnect(|_, _| true);
                self.release_shared();
            }
            if old.client && !roles.client {
                for (_, slot) in self.inner.attachments.lock().unwrap().drain() {
                    // Closing the relay makes the OS detach the device.
                    slot.task.abort();
                }
            }
            self.inner.export.set_host(host);
            *self.inner.import.lock().unwrap() = import;
            if reboot {
                self.inner.reboot_required.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            let d = self.clone();
            tokio::task::spawn_blocking(move || d.poll_devices()).await?;
        }
        self.inner.config.lock().unwrap().roles = Some(roles);
        self.save()?;
        if !old.client && roles.client {
            let saved = self.inner.config.lock().unwrap().attachments.clone();
            for a in saved.iter().filter(|a| !a.paused) {
                self.spawn_attachment(&a.server, &a.device);
            }
        }
        Ok(self.inner.reboot_required.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// Returns shared devices that are plugged in to their normal drivers.
    fn release_shared(&self) {
        let Ok((_, resolved)) = self.inner.export.snapshot() else { return };
        let host = self.inner.export.host();
        for busid in resolved.into_iter().filter_map(|r| r.device).map(|d| d.info.busid) {
            if let Err(e) = host.release(&busid) {
                warn!(busid, "could not release device: {e:#}");
            }
        }
    }

    /// Stops attachments and returns shared devices to their drivers.
    pub fn shutdown(&self) {
        if let Ok(mut web) = self.inner.web.try_lock() {
            *web = Ok(None);
        }
        if let Some(p) = self.inner.poller.lock().unwrap().take() {
            p.abort();
        }
        if let Some(c) = self.inner.update_checker.lock().unwrap().take() {
            c.abort();
        }
        for (_, slot) in self.inner.attachments.lock().unwrap().drain() {
            slot.task.abort();
        }
        self.release_shared();
    }

    fn save(&self) -> Result<()> {
        // The lock is held until the file is replaced, so saves from the
        // device poller and API requests do not interleave.
        let config = self.inner.config.lock().unwrap();
        write_config(&self.inner.config_path, &config)
    }

    /// Saves the shared devices after a change and ends sessions the new
    /// settings no longer allow.
    fn shares_changed(&self) -> Result<()> {
        self.inner.config.lock().unwrap().shared = self.inner.export.shared();
        self.save()?;
        if let Err(e) = self.inner.server.enforce() {
            warn!("could not check active sessions: {e:#}");
        }
        Ok(())
    }

    /// Looks at the connected devices: remembers names of shared devices,
    /// migrates bus ids of older configurations, and ends the sessions of
    /// devices that were unplugged.
    fn poll_devices(&self) {
        match self.inner.export.refresh() {
            Ok(true) => {
                if let Err(e) = self.shares_changed() {
                    warn!("could not save the configuration: {e:#}");
                }
            }
            Ok(false) => {}
            Err(e) => {
                debug!("listing devices failed: {e:#}");
                return;
            }
        }
        self.end_sessions_of_unplugged_devices();
    }

    /// A device that is no longer plugged in cannot serve its session: end
    /// it now, so its port is cleaned up before the device comes back
    /// (possibly elsewhere) and the client asks for it again. Sessions
    /// younger than a few seconds are left alone: right after a capture
    /// the device may still be re-enumerating.
    fn end_sessions_of_unplugged_devices(&self) {
        const YOUNG: Duration = Duration::from_secs(5);
        let Ok((_, resolved)) = self.inner.export.snapshot() else { return };
        let gone: Vec<String> = self
            .inner
            .server
            .sessions()
            .into_iter()
            .filter(|(_, s)| s.since.elapsed().map_or(true, |age| age >= YOUNG))
            .filter(|(id, _)| resolved.iter().any(|r| r.shared.id.to_string() == *id && r.device.is_none()))
            .map(|(id, _)| id)
            .collect();
        if gone.is_empty() {
            return;
        }
        for id in &gone {
            tracing::info!(device = %id, "device unplugged; ending its session");
        }
        self.inner.server.disconnect(|id, _| gone.iter().any(|g| g == id));
    }

    fn spawn_poller(&self) -> JoinHandle<()> {
        let weak = Arc::downgrade(&self.inner);
        tokio::spawn(async move {
            let mut last_prune = tokio::time::Instant::now();
            loop {
                tokio::time::sleep(POLL_INTERVAL).await;
                let Some(inner) = weak.upgrade() else { return };
                let daemon = Daemon { inner };
                // Listing devices may block (e.g. opening hubs on Windows).
                let d = daemon.clone();
                let _ = tokio::task::spawn_blocking(move || d.poll_devices()).await;
                if last_prune.elapsed() >= PRUNE_INTERVAL {
                    last_prune = tokio::time::Instant::now();
                    let usage = daemon.inner.usage.clone();
                    let _ = tokio::task::spawn_blocking(move || usage.prune()).await;
                }
            }
        })
    }

    fn spawn_attachment(&self, server: &str, device: &str) {
        let key = (server.to_string(), device.to_string());
        let mut map = self.inner.attachments.lock().unwrap();
        if map.get(&key).is_some_and(|s| !s.task.is_finished()) {
            return;
        }
        let state = Arc::new(Mutex::new(AttachState::Connecting));
        let seen = Arc::new(Mutex::new(None));
        let (cfg, import) = (self.inner.client.clone(), self.inner.import.lock().unwrap().clone());
        let (st, seen2) = (state.clone(), seen.clone());
        let weak = Arc::downgrade(&self.inner);
        let (fp, dev) = key.clone();
        let task = tokio::spawn(async move {
            let target = Target::Peer { fingerprint: fp.clone() };
            // The key changes when an attachment saved by bus id learns the
            // device identity.
            let current = Mutex::new(dev.clone());
            let events = |ev: AttachEvent| {
                let next = match ev {
                    AttachEvent::Connecting { .. } => AttachState::Connecting,
                    AttachEvent::Attached { port, device, id } => {
                        *seen2.lock().unwrap() = Some((device.id_vendor, device.id_product, device.busid.clone()));
                        let mut cur = current.lock().unwrap();
                        if *cur != id {
                            if let Some(inner) = weak.upgrade() {
                                Daemon { inner }.rekey(&fp, &cur, &id);
                            }
                            cur.clone_from(&id);
                        }
                        AttachState::Attached { port }
                    }
                    AttachEvent::Retrying { delay } => {
                        let seconds = delay.as_secs_f64().ceil() as u64;
                        match &*st.lock().unwrap() {
                            AttachState::Waiting { error, .. } => {
                                AttachState::Waiting { seconds, error: error.clone() }
                            }
                            AttachState::Retrying { error, .. } => {
                                AttachState::Retrying { seconds, error: error.clone() }
                            }
                            _ => AttachState::Retrying { seconds, error: ApiError::new("connection_lost", "") },
                        }
                    }
                    AttachEvent::Disconnected { error } => match error.code.as_str() {
                        "no_such_device" | "access_denied" => AttachState::Waiting { seconds: 0, error },
                        _ => AttachState::Retrying { seconds: 0, error },
                    },
                    AttachEvent::Queued { position } => AttachState::Queued { position },
                    AttachEvent::Detached => AttachState::Stopped,
                };
                *st.lock().unwrap() = next;
            };
            let result = client::attach_forever(&cfg, &target, &dev, import, events).await;
            *st.lock().unwrap() = match result {
                Ok(()) => AttachState::Stopped,
                Err(e) => AttachState::Failed { error: ApiError::from_anyhow(&e) },
            };
        });
        map.insert(key, Slot { state, seen, task });
    }

    /// Renames an attachment saved by bus id once the device identity is known.
    fn rekey(&self, server: &str, old: &str, new: &str) {
        {
            let mut map = self.inner.attachments.lock().unwrap();
            let new_key = (server.to_string(), new.to_string());
            if map.contains_key(&new_key) {
                return;
            }
            if let Some(slot) = map.remove(&(server.to_string(), old.to_string())) {
                map.insert(new_key, slot);
            }
        }
        {
            let mut cfg = self.inner.config.lock().unwrap();
            for a in cfg.attachments.iter_mut().filter(|a| a.server == server && a.device == old) {
                a.device = new.to_string();
            }
        }
        if let Err(e) = self.save() {
            warn!("could not save the configuration: {e:#}");
        }
    }

    fn remove_attachment(&self, server: &str, device: &str) -> Result<()> {
        let busid = DeviceId::parse(device).busid().map(str::to_string);
        let matches = |s: &str, d: &str| s == server && refers_to(d, device, busid.as_deref());
        self.inner.attachments.lock().unwrap().retain(|(s, d), slot| {
            let remove = matches(s, d);
            if remove {
                // Dropping the relay closes the socket; the OS detaches the device.
                slot.task.abort();
            }
            !remove
        });
        self.inner.config.lock().unwrap().attachments.retain(|a| !matches(&a.server, &a.device));
        self.save()
    }

    /// Saves the names of attached devices listed by `server`, so they can
    /// be shown while the server is unreachable.
    fn remember_names(&self, server: &str, devices: &[RemoteDeviceView]) {
        let mut changed = false;
        {
            let mut cfg = self.inner.config.lock().unwrap();
            for a in cfg.attachments.iter_mut().filter(|a| a.server == server) {
                let Some(d) = devices.iter().find(|d| refers_to(&a.device, &d.id, d.busid.as_deref())) else {
                    continue;
                };
                let name =
                    [d.manufacturer.clone(), d.product.clone()].into_iter().flatten().reduce(|a, b| a + " " + &b);
                if name.is_some() && a.name != name {
                    a.name = name;
                    changed = true;
                }
            }
        }
        if changed {
            if let Err(e) = self.save() {
                warn!("could not save the configuration: {e:#}");
            }
        }
    }

    /// Devices of `server` attached (or being attached, or paused) here.
    fn attached_here(&self, server: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .inner
            .attachments
            .lock()
            .unwrap()
            .iter()
            .filter(|((s, _), slot)| s == server && !matches!(*slot.state.lock().unwrap(), AttachState::Stopped))
            .map(|((_, d), _)| d.clone())
            .collect();
        let config = self.inner.config.lock().unwrap();
        out.extend(config.attachments.iter().filter(|a| a.server == server && a.paused).map(|a| a.device.clone()));
        out
    }

    /// Pauses (lets the device go, keeps the entry) or resumes an attachment.
    fn set_paused(&self, server: &str, device: &str, paused: bool) -> Result<()> {
        {
            let mut cfg = self.inner.config.lock().unwrap();
            let Some(a) = cfg.attachments.iter_mut().find(|a| a.server == server && a.device == device) else {
                return Err(ApiError::new("not_found", "no such attachment").into());
            };
            a.paused = paused;
        }
        self.save()?;
        if paused {
            if let Some(slot) = self.inner.attachments.lock().unwrap().remove(&(server.to_string(), device.to_string()))
            {
                // Dropping the relay closes the socket; the OS detaches the device.
                slot.task.abort();
            }
        } else if self.roles().client {
            self.spawn_attachment(server, device);
        }
        Ok(())
    }

    /// (Re)starts or stops the web interface according to the settings.
    async fn restart_web(&self) {
        let settings = self.inner.config.lock().unwrap().web.clone();
        let mut slot = self.inner.web.lock().await;
        // Stop the old one first; its sessions carry over so whoever changed
        // the settings from the web interface stays signed in.
        let mut sessions = None;
        if let Ok(Some(old)) = std::mem::replace(&mut *slot, Ok(None)) {
            sessions = Some(old.sessions.clone());
            old.stop().await;
        }
        if !settings.enabled {
            return;
        }
        let started = async {
            let id = web::web_identity(&self.inner.state_dir, &crate::name::hostname())?;
            let mut server = web::start(self.clone(), self.inner.name.clone(), &id, &settings, sessions).await?;
            // Let this computer's browsers trust the certificate (Windows,
            // macOS). Failing is not fatal: the interface still works, with
            // a warning.
            if web::can_trust_locally() {
                let path = web::cert_path(&self.inner.state_dir);
                server.trusted_locally = match tokio::task::spawn_blocking(move || web::trust_locally(&path)).await {
                    Ok(Ok(trusted)) => trusted,
                    Ok(Err(e)) => {
                        warn!("web certificate not added to the trusted store: {e:#}");
                        false
                    }
                    Err(_) => false,
                };
            }
            Ok::<_, anyhow::Error>(server)
        }
        .await;
        *slot = match started {
            Ok(server) => Ok(Some(server)),
            Err(e) => {
                warn!("web interface not started: {e:#}");
                Err(format!("{e:#}"))
            }
        };
    }

    async fn web_status(&self) -> WebStatusView {
        let settings = self.inner.config.lock().unwrap().web.clone();
        let slot = self.inner.web.lock().await;
        let (running, error) = match &*slot {
            Ok(Some(s)) => (Some((s.fingerprint.clone(), s.addr.port())), None),
            Ok(None) => (None, None),
            Err(e) => (None, Some(e.clone())),
        };
        let trusted_locally = matches!(&*slot, Ok(Some(s)) if s.trusted_locally);
        let port = running.as_ref().map(|r| r.1).unwrap_or(settings.port());
        WebStatusView {
            enabled: settings.enabled,
            lan: settings.lan,
            port,
            password_set: settings.password_hash.is_some(),
            urls: if running.is_some() { web::urls(&settings, port, &crate::name::hostname()) } else { vec![] },
            fingerprint: running.map(|r| r.0),
            trusted_locally,
            error,
        }
    }

    /// Devices of this computer: every connected device, then shared
    /// devices that are not plugged in.
    fn local_devices(&self) -> Result<Vec<LocalDeviceView>> {
        let inner = &self.inner;
        let (connected, resolved) = inner.export.snapshot()?;
        let sessions = inner.server.sessions();
        // Sharing state of one device: access, whether everyone may use it,
        // who does (and since when) and who waits.
        let shared_view = |id: &DeviceId, shared: Option<&SharedDevice>, kind: Option<DeviceKind>| {
            let key = id.to_string();
            let session = sessions.get(&key);
            let queue = if shared.is_some() {
                inner
                    .server
                    .queue(&key)
                    .into_iter()
                    .map(|(name, fingerprint)| QueueEntry { name, fingerprint })
                    .collect()
            } else {
                vec![]
            };
            let handover = shared.map(|s| s.handover);
            let handover_seconds = match (handover, kind) {
                (Some(h), Some(k)) => h.idle_time(k).map(|d| d.as_secs() as u32),
                _ => None,
            };
            (
                shared.map(|s| s.access.clone()),
                shared.is_some_and(|s| s.access.is_open()),
                session.map(|s| s.client.clone()),
                session.map(|s| s.fingerprint.clone()),
                session.and_then(|s| s.since.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()),
                queue,
                handover,
                handover_seconds,
            )
        };
        let mut out = vec![];
        for d in &connected {
            let entry = resolved.iter().find(|r| r.device.as_ref() == Some(d)).map(|r| &r.shared);
            let id = entry.map(|e| e.id.clone()).unwrap_or_else(|| DeviceId::of(d));
            let kind = DeviceKind::of(d);
            let (access, open_to_all, used_by, used_by_fingerprint, used_since, queue, handover, handover_seconds) =
                shared_view(&id, entry, Some(kind));
            out.push(LocalDeviceView {
                id: id.to_string(),
                busid: Some(d.info.busid.clone()),
                vendor_id: d.info.id_vendor,
                product_id: d.info.id_product,
                product: d.product.clone(),
                manufacturer: d.manufacturer.clone(),
                speed: d.info.speed.label().to_string(),
                present: true,
                by_port: id.by_port(),
                shared: entry.is_some(),
                access,
                open_to_all,
                used_by,
                used_by_fingerprint,
                used_since,
                queue,
                kind: Some(kind),
                handover,
                handover_seconds,
            });
        }
        for r in resolved.iter().filter(|r| r.device.is_none()) {
            let s = &r.shared;
            let (vendor_id, product_id) = s.id.ids().unwrap_or_default();
            let (access, open_to_all, used_by, used_by_fingerprint, used_since, queue, handover, handover_seconds) =
                shared_view(&s.id, Some(s), None);
            out.push(LocalDeviceView {
                id: s.id.to_string(),
                busid: None,
                vendor_id,
                product_id,
                product: s.product.clone(),
                manufacturer: s.manufacturer.clone(),
                speed: String::new(),
                present: false,
                by_port: s.id.by_port(),
                shared: true,
                access,
                open_to_all,
                used_by,
                used_by_fingerprint,
                used_since,
                queue,
                kind: None,
                handover,
                handover_seconds,
            });
        }
        Ok(out)
    }

    pub async fn handle(&self, req: Request) -> Response {
        match self.dispatch(req).await {
            Ok(r) => r,
            Err(e) => err(e),
        }
    }

    async fn dispatch(&self, req: Request) -> Result<Response> {
        let inner = &self.inner;
        Ok(match req {
            Request::Status => {
                // One lock: a guard taken inside the struct expression lives
                // until its end, so locking twice there would deadlock.
                let (roles, log_level, networks) = {
                    let config = inner.config.lock().unwrap();
                    (
                        config.roles.unwrap_or_default(),
                        config.log_level.clone().unwrap_or_else(crate::api::default_log_level),
                        config.networks.clone(),
                    )
                };
                let check = inner.setup_check.lock().unwrap().clone();
                let setup_issues = check.map(|c| c(roles)).unwrap_or_default();
                ok(StatusView {
                    name: inner.name.get(),
                    hostname: crate::name::hostname(),
                    roles,
                    reboot_required: inner.reboot_required.load(std::sync::atomic::Ordering::Relaxed),
                    setup_issues,
                    fingerprint: inner.fingerprint.clone(),
                    version: env!("CARGO_PKG_VERSION").to_string(),
                    listen: inner.listen.clone(),
                    addresses: crate::netif::local_addresses(),
                    pairing: inner
                        .server
                        .pairing()
                        .map(|(pin, left)| PairingView { pin, remaining_secs: left.as_secs() }),
                    update_available: inner.update.lock().unwrap().latest.as_ref().map(|r| r.version.clone()),
                    networks,
                    pair_requests: inner
                        .server
                        .pair_requests()
                        .into_iter()
                        .map(|r| IncomingPairView {
                            id: r.id,
                            name: r.name,
                            hostname: r.hostname,
                            fingerprint: r.fingerprint,
                            address: r.addr.ip().to_canonical().to_string(),
                            code: r.code,
                            remaining_secs: r.remaining.as_secs(),
                        })
                        .collect(),
                    log_level,
                })
            }
            Request::LocalDevices => ok(self.local_devices()?),
            Request::SetShared { device, shared, access, allowed } => {
                let access = match access {
                    Some(DeviceMode::Selected) => DeviceAccess::only(allowed.unwrap_or_default()),
                    _ => DeviceAccess::everyone(),
                };
                if inner.export.share_with(&device, shared, access)? {
                    self.shares_changed()?;
                }
                ok(())
            }
            Request::SetDeviceAccess { device, mode, allowed } => {
                let current = inner.export.shared().into_iter().find(|s| s.id.to_string() == device);
                let mut access = current.map(|s| s.access).unwrap_or_default();
                access.mode = mode;
                if let Some(list) = allowed {
                    access.allowed = list.into_iter().collect();
                }
                inner.export.set_access(&device, access)?;
                self.shares_changed()?;
                ok(())
            }
            Request::SetClientAccess { fingerprint, devices } => {
                if !inner.clients.is_trusted(&fingerprint) {
                    return Err(ApiError::new("not_found", "no such paired computer").into());
                }
                inner.export.set_client_devices(&fingerprint, &devices)?;
                self.shares_changed()?;
                ok(())
            }
            Request::Usage { limit } => {
                let usage = inner.usage.clone();
                let mut entries = tokio::task::spawn_blocking(move || usage.entries()).await?;
                entries.reverse();
                entries.truncate(limit.unwrap_or(usize::MAX));
                ok(UsageView { entries, retention_days: inner.usage.retention_days() })
            }
            Request::SetLogLevel { level } => {
                let level = level.to_ascii_lowercase();
                if !crate::api::LOG_LEVELS.contains(&level.as_str()) {
                    return Err(ApiError::new("invalid", format!("unknown log level {level}")).into());
                }
                inner.config.lock().unwrap().log_level = Some(level.clone());
                self.save()?;
                let hook = inner.log_hook.lock().unwrap().clone();
                if let Some(hook) = hook {
                    hook(&level);
                }
                ok(())
            }
            Request::SetUsageRetention { days } => {
                let days = days.clamp(1, 3650);
                let usage = inner.usage.clone();
                tokio::task::spawn_blocking(move || usage.set_retention_days(days)).await?;
                inner.config.lock().unwrap().usage_retention_days = days;
                self.save()?;
                ok(())
            }
            Request::OpenPairing { seconds } => {
                let seconds = seconds.clamp(30, 3600);
                let pin = inner.server.open_pairing(Duration::from_secs(seconds));
                ok(PairingView { pin, remaining_secs: seconds })
            }
            Request::ClosePairing => {
                inner.server.close_pairing();
                ok(())
            }
            Request::Discover { seconds } => {
                // The local network via mDNS, other networks by probing.
                let networks = inner.config.lock().unwrap().networks.clone();
                let (local, scanned) = tokio::join!(
                    discovery::browse(Duration::from_secs(seconds.clamp(1, 15))),
                    crate::scan::scan(&inner.client, &networks, crate::DEFAULT_PORT)
                );
                let mut found = match local {
                    Ok(f) => f,
                    Err(e) if !networks.is_empty() => {
                        debug!("mDNS unavailable: {e:#}");
                        vec![]
                    }
                    Err(e) => return Err(e),
                };
                for d in scanned {
                    // A paired computer that moved is found at its new address.
                    if let Some(addr) = d.addrs.first() {
                        if inner.client.trust.is_trusted(&d.fingerprint) {
                            let _ = inner.client.trust.set_last_addr(&d.fingerprint, &addr.to_string());
                        }
                    }
                    if !found.iter().any(|f| f.fingerprint == d.fingerprint) {
                        found.push(d);
                    }
                }
                let views: Vec<DiscoveredView> = found
                    .into_iter()
                    .filter(|d| d.fingerprint != inner.fingerprint)
                    .map(|d| DiscoveredView {
                        paired: inner.client.trust.is_trusted(&d.fingerprint),
                        address: d.addrs.first().map(|a| a.to_string()),
                        name: d.name,
                        hostname: d.hostname,
                        fingerprint: d.fingerprint,
                    })
                    .collect();
                ok(views)
            }
            Request::Pair { address, pin } => {
                let s = client::connect(&inner.client, &address, Some(&pin)).await?;
                ok(inner.client.trust.get(&s.server_fingerprint))
            }
            Request::RequestPairing { address } => {
                let id = inner.next_outgoing.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                let code = Arc::new(Mutex::new(None));
                let result = Arc::new(Mutex::new(None));
                let task = {
                    let (cfg, code, result) = (inner.client.clone(), code.clone(), result.clone());
                    tokio::spawn(async move {
                        let r = client::request_pairing(&cfg, &address, |c, name| {
                            *code.lock().unwrap() = Some((c.to_string(), name.to_string()));
                        })
                        .await;
                        *result.lock().unwrap() = Some(match r {
                            Ok(s) => cfg
                                .trust
                                .get(&s.server_fingerprint)
                                .ok_or_else(|| ApiError::new("other", "paired server not recorded")),
                            Err(e) => Err(ApiError::from_anyhow(&e)),
                        });
                    })
                };
                {
                    let mut out = inner.outgoing.lock().unwrap();
                    // Forget requests that ended a while ago.
                    out.retain(|_, o| o.started.elapsed() < Duration::from_secs(600) || !o.task.is_finished());
                    out.insert(
                        id,
                        Outgoing { code: code.clone(), result: result.clone(), started: Instant::now(), task },
                    );
                }
                // The code is known after a few round trips.
                for _ in 0..200 {
                    if code.lock().unwrap().is_some() || result.lock().unwrap().is_some() {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
                let view = inner.outgoing.lock().unwrap().get(&id).map(|o| o.view(id));
                ok(view)
            }
            Request::PairingProgress { id } => {
                let view = inner.outgoing.lock().unwrap().get(&id).map(|o| o.view(id));
                match view {
                    Some(v) => ok(v),
                    None => return Err(ApiError::new("not_found", "no such pairing request").into()),
                }
            }
            Request::CancelPairing { id } => {
                if let Some(o) = inner.outgoing.lock().unwrap().remove(&id) {
                    // Closing the connection withdraws the request.
                    o.task.abort();
                }
                ok(())
            }
            Request::AnswerPairRequest { id, answer } => {
                if !inner.server.answer_pair_request(id, answer) {
                    return Err(ApiError::new("not_found", "the request is no longer waiting").into());
                }
                ok(())
            }
            Request::Unblock { fingerprint } => {
                inner.blocked.remove(&fingerprint)?;
                ok(())
            }
            Request::SetName { name } => {
                let name = crate::name::validate(&name)?;
                inner.config.lock().unwrap().name = Some(name.clone());
                self.save()?;
                inner.name.set(name.clone());
                if let Some(mdns) = inner.mdns.lock().unwrap().as_mut() {
                    if let Err(e) = mdns.rename(&name) {
                        warn!("could not announce the new name: {e:#}");
                    }
                }
                tracing::info!(%name, "computer renamed");
                ok(())
            }
            Request::SetNetworks { networks } => {
                let mut list = vec![];
                for n in &networks {
                    let n = crate::scan::normalize(n)?;
                    if !list.contains(&n) {
                        list.push(n);
                    }
                }
                inner.config.lock().unwrap().networks = list.clone();
                self.save()?;
                ok(list)
            }
            Request::UpdateStatus => ok(self.update_view()),
            Request::CheckUpdates => {
                // A failed check is reported in the view.
                let _ = self.check_updates().await;
                ok(self.update_view())
            }
            Request::InstallUpdate => {
                self.install_update()?;
                ok(self.update_view())
            }
            Request::SetUpdateSettings { auto_check, prereleases } => {
                {
                    let mut cfg = inner.config.lock().unwrap();
                    if let Some(a) = auto_check {
                        cfg.updates.auto_check = a;
                    }
                    if let Some(p) = prereleases {
                        cfg.updates.prereleases = p;
                    }
                }
                self.save()?;
                if prereleases.is_some() {
                    // What counts as newer changed.
                    inner.update.lock().unwrap().latest = None;
                }
                ok(self.update_view())
            }
            Request::RemoteDevices { server } => {
                let target = Target::Peer { fingerprint: server.clone() };
                let mut s = target.connect(&inner.client, &|_| {}).await?;
                let here = self.attached_here(&server);
                let devices: Vec<RemoteDeviceView> = s
                    .list()
                    .await?
                    .into_iter()
                    .map(|d| RemoteDeviceView {
                        attached_here: here
                            .iter()
                            .any(|h| refers_to(h, &d.id, d.present.then_some(d.info.busid.as_str()))),
                        by_port: DeviceId::parse(&d.id).by_port(),
                        in_use: d.in_use,
                        present: d.present,
                        allowed: d.allowed,
                        // Older servers do not report identities.
                        id: if d.id.is_empty() { d.info.busid.clone() } else { d.id },
                        busid: d.present.then_some(d.info.busid),
                        vendor_id: d.info.id_vendor,
                        product_id: d.info.id_product,
                        product: d.product,
                        manufacturer: d.manufacturer,
                        speed: if d.present { d.info.speed.label().to_string() } else { String::new() },
                    })
                    .collect();
                self.remember_names(&server, &devices);
                ok(devices)
            }
            Request::Attach { server, device } => {
                if !inner.client.trust.is_trusted(&server) {
                    return Err(ApiError::new("not_trusted", "server is not paired").into());
                }
                {
                    let mut cfg = inner.config.lock().unwrap();
                    match cfg.attachments.iter_mut().find(|a| a.server == server && a.device == device) {
                        Some(a) => a.paused = false,
                        None => cfg.attachments.push(SavedAttachment {
                            server: server.clone(),
                            device: device.clone(),
                            name: None,
                            paused: false,
                        }),
                    }
                }
                self.save()?;
                self.spawn_attachment(&server, &device);
                ok(())
            }
            Request::Detach { server, device } => {
                self.remove_attachment(&server, &device)?;
                ok(())
            }
            Request::SetAttachmentPaused { server, device, paused } => {
                self.set_paused(&server, &device, paused)?;
                ok(())
            }
            Request::Attachments => {
                let map = inner.attachments.lock().unwrap();
                let mut views: Vec<AttachmentView> = map
                    .iter()
                    .map(|((server, device), slot)| {
                        let seen = slot.seen.lock().unwrap().clone();
                        let ids = seen.as_ref().map(|s| (s.0, s.1)).or_else(|| DeviceId::parse(device).ids());
                        AttachmentView {
                            server_name: inner.client.trust.get(server).map(|p| p.name).unwrap_or_default(),
                            server: server.clone(),
                            device: device.clone(),
                            busid: seen.map(|s| s.2),
                            name: None,
                            vendor_id: ids.map(|i| i.0),
                            product_id: ids.map(|i| i.1),
                            state: slot.state.lock().unwrap().clone(),
                        }
                    })
                    .collect();
                drop(map);
                let saved = inner.config.lock().unwrap().attachments.clone();
                // Paused attachments have no running task.
                for a in saved.iter().filter(|a| a.paused) {
                    let ids = DeviceId::parse(&a.device).ids();
                    views.push(AttachmentView {
                        server_name: inner.client.trust.get(&a.server).map(|p| p.name).unwrap_or_default(),
                        server: a.server.clone(),
                        device: a.device.clone(),
                        busid: None,
                        name: None,
                        vendor_id: ids.map(|i| i.0),
                        product_id: ids.map(|i| i.1),
                        state: AttachState::Paused,
                    });
                }
                let names: HashMap<(String, String), String> = saved
                    .iter()
                    .filter_map(|a| Some(((a.server.clone(), a.device.clone()), a.name.clone()?)))
                    .collect();
                for v in &mut views {
                    v.name = names.get(&(v.server.clone(), v.device.clone())).cloned();
                }
                views.sort_by(|a, b| (&a.server_name, &a.device).cmp(&(&b.server_name, &b.device)));
                ok(views)
            }
            Request::Peers => ok(PeersView {
                servers: inner.client.trust.peers(),
                clients: inner.clients.peers(),
                blocked: inner.blocked.peers(),
            }),
            Request::Forget { fingerprint } => {
                let devices: Vec<String> = inner
                    .config
                    .lock()
                    .unwrap()
                    .attachments
                    .iter()
                    .filter(|a| a.server == fingerprint)
                    .map(|a| a.device.clone())
                    .collect();
                for d in devices {
                    self.remove_attachment(&fingerprint, &d)?;
                }
                inner.client.trust.remove(&fingerprint)?;
                inner.clients.remove(&fingerprint)?;
                inner.export.forget_client(&fingerprint);
                // Also ends the sessions of the forgotten computer.
                self.shares_changed()?;
                ok(())
            }
            Request::WebStatus => ok(self.web_status().await),
            Request::Disconnect { device } => {
                let wanted = DeviceId::parse(&device);
                let n = inner.server.disconnect(|id, _| DeviceId::parse(id) == wanted);
                ok(serde_json::json!({ "disconnected": n }))
            }
            Request::SetDeviceHandover { device, mode, seconds } => {
                inner.export.set_handover(&device, Handover { mode, seconds })?;
                self.shares_changed()?;
                ok(())
            }
            Request::SetRoles { server, client } => {
                let reboot_required = self.set_roles(Roles { server, client }).await?;
                ok(serde_json::json!({ "reboot_required": reboot_required }))
            }
            Request::WebConfigure { enabled, lan, port, password } => {
                let hash = match password {
                    Some(p) => Some(tokio::task::spawn_blocking(move || web::hash_password(&p)).await??),
                    None => None,
                };
                let mut new = inner.config.lock().unwrap().web.clone();
                if let Some(h) = hash {
                    new.password_hash = Some(h);
                }
                if let Some(l) = lan {
                    new.lan = l;
                }
                if let Some(p) = port {
                    new.port = Some(p);
                }
                if let Some(e) = enabled {
                    if e && new.password_hash.is_none() {
                        return Err(ApiError::new("password_required", "set a web password first").into());
                    }
                    new.enabled = e;
                }
                // Refuse a port another program holds instead of saving a
                // configuration that cannot start. Our own running
                // interface on that port does not count.
                if new.enabled {
                    let ours = match &*inner.web.lock().await {
                        Ok(Some(s)) => s.addr.port() == new.port(),
                        _ => false,
                    };
                    if !ours && !web::port_available(new.listen_addr()) {
                        return Err(ApiError::new("port_in_use", format!("port {} is in use", new.port())).into());
                    }
                }
                inner.config.lock().unwrap().web = new;
                self.save()?;
                self.restart_web().await;
                ok(self.web_status().await)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installer_setup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        assert_eq!(saved_roles(dir.path()), Roles { server: true, client: true }, "both by default");

        // Other settings survive.
        let config = Config { usage_retention_days: 30, ..Config::default() };
        write_config(&path, &config).unwrap();

        let client_only = Roles { server: false, client: true };
        apply_setup(dir.path(), Setup { roles: Some(client_only), ..Setup::default() }).unwrap();
        assert_eq!(saved_roles(dir.path()), client_only);
        assert_eq!(read_config(&path).unwrap().usage_retention_days, 30);

        // The web interface needs a password.
        let enable = || Setup { web_enabled: Some(true), web_lan: Some(false), ..Setup::default() };
        let e = apply_setup(dir.path(), enable()).unwrap_err();
        assert_eq!(ApiError::from_anyhow(&e).code, "password_required");
        let short = Setup { web_password: Some("short".into()), ..enable() };
        assert_eq!(ApiError::from_anyhow(&apply_setup(dir.path(), short).unwrap_err()).code, "weak_password");
        let first = Setup { web_password: Some("correct horse".into()), web_port: Some(4000), ..enable() };
        apply_setup(dir.path(), first).unwrap();
        let web = saved_web(dir.path());
        assert!(web.enabled && !web.lan);
        assert_eq!(web.port(), 4000);
        let hash = web.password_hash.clone().unwrap();

        // An upgrade without a new password keeps the old one.
        apply_setup(dir.path(), Setup { web_lan: Some(true), ..enable() }).unwrap();
        let web = saved_web(dir.path());
        assert!(web.enabled && web.lan);
        assert_eq!(web.password_hash, Some(hash));

        apply_setup(dir.path(), Setup { web_enabled: Some(false), ..Setup::default() }).unwrap();
        assert!(!saved_web(dir.path()).enabled);
        assert_eq!(saved_roles(dir.path()), client_only, "roles untouched");
    }
}
