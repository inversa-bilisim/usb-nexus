# USB Nexus – project notes for contributors and AI assistants

USB Nexus is a GPL-3.0-or-later, clean-room USB-over-IP product (Rust). It
carries standard USB/IP inside mutually authenticated TLS 1.3, with PIN
pairing, mDNS discovery, automatic reconnection, a desktop app, a web UI and
installers. The GitHub repository is `inversa-bilisim/usb-nexus` (moved from
`lippton/demli`, which is no longer used).

## Ground rules (from the project owner)

- Code comments and docs inside source files are **English**.
- The user interface must support multiple languages; **Turkish is mandatory**.
  All UI text lives in `locales/*.ftl` (Fluent); `cargo test -p usbnexus-i18n`
  fails if any locale is missing a message. Never hard-code UI strings. A new
  message must be added to every locale file (en, tr, de, es, fr, it,
  pt-BR, ru, ja, zh-CN).
- Never copy GPL-2.0-only code (Linux kernel). Other projects (usbipd-win,
  usbip-win2, VirtualBox headers) may be read for ABI/behaviour only.
- Hardware testing is postponed; the owner will test everything at the end
  (see "Pending end-to-end tests").
- Discuss designs with the owner before large features; the owner writes in
  Turkish, reply in Turkish.

## Layout

| Path | What |
|---|---|
| `crates/usbnexus-proto` | USB/IP wire format (op + URB messages) |
| `crates/usbnexus-core` | TLS tunnel, pairing (SPAKE2), trust stores, discovery, client/server, daemon + local API, device identities, access control, usage log, web UI, platform backends |
| `crates/usbnexus-i18n` | Fluent translations, `t!` macro, templates for the UIs |
| `crates/usbnexus-cli` | `usbnexus` binary (CLI, daemon, Windows service) |
| `apps/desktop` | Tauri 2 app; `ui/` is plain HTML/CSS/JS shared with the web UI (`web.js` = browser shim) |
| `packaging/{linux,windows,macos}` | systemd/sysusers + deb/rpm scripts (one `.deb` from `linux/tauri.bundle.json`, one `.rpm` from `cargo generate-rpm`); NSIS hooks + VBoxUSB drivers; launchd + pkg |
| `.github/workflows` | `ci.yml` (fmt, clippy -D warnings, tests on Linux/Windows), `release.yml` (packages on `v*` tags; no macOS since 0.1.2, owner 2026-11-30: runners rarely start, no Mac to test; `.pkg` by hand) |

Windows client needs usbip-win2 ≥ 0.9.7.6 (`attach --once`); its installer is
downloaded by `packaging/windows/fetch-usbip-win2.ps1` (release CI) and offered
by `hooks.nsh` when missing or too old.

Backends: Linux `usbip-host`/`vhci-hcd` via sysfs; Windows client via
usbip-win2 (`windows.rs` + `bridge.rs`), Windows server via VBoxUSB
(`windows_host.rs`); macOS server via libusb (`libusb_host.rs`, also
`--features libusb` elsewhere); userspace URB server `usb_server.rs`;
`backend::demo` for UI work (`usbnexus daemon --demo`).

## Checks before pushing

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings   # needs mingw
CC_x86_64_unknown_freebsd=gcc AR_x86_64_unknown_freebsd=ar \
  cargo clippy --target x86_64-unknown-freebsd -p usbnexus-cli -p usbnexus-core --all-targets -- -D warnings  # macOS-like cfgs
cargo test --workspace
node --check apps/desktop/ui/app.js apps/desktop/ui/web.js
```

## Implemented features (keep in mind when changing related code)

### Hotplug-tolerant sharing and attaching
- `device_id.rs`: `DeviceId` = `vid:pid:serial`, or `vid:pid@busid` for
  devices without a (usable) serial ("tracked by port"), or a bare bus id
  from older configs (`Legacy`, migrated as soon as the device is seen).
- `backend::SharedExport` stores `SharedDevice`s (id, last known names,
  access) and resolves them against `DeviceHost::list_all()`. Unplugged
  shared devices are still offered (`Offered::device == None`, protocol
  `ExportedDevice::present == false`).
- The daemon polls every 3 s (`poll_devices`): remembers names, migrates
  legacy ids and releases ports a shared device left (Linux: removes the
  stale `usbip-host` `match_busid` entry).
- Clients key attachments by (server fingerprint, device id).
  `NoSuchDevice` and `AccessDenied` are not permanent: `AttachState::Waiting`,
  retried every ≤5 s (missing device) or with backoff (no permission).
  An attachment saved by bus id is re-keyed when the server reports the id
  (`ServerMsg::Imported::id`).

### Pairing works both ways (owner, 2026-11-30)
- One PIN pairing makes each computer trust the other as client and as
  server: `client::connect` also adds the server to `ClientConfig::clients`
  (trusted-clients), the server's `pair` also adds the client to
  `ServerConfig::servers` (trusted-servers, `last_addr` = its IP with
  `DEFAULT_PORT`, mDNS otherwise). Access control still decides who may
  use which device. Peers paired one way by 0.1.2 or older are not
  upgraded; pairing again in the missing direction fixes them.
- Reason: the owner paired Windows with the Debian PIN and expected the
  Debian side to see Windows' mouse.

### Access control and usage log
- `access.rs`: per-device `DeviceAccess` (open/selected + allowed
  fingerprints; `default` = devices shared by 0.1.x = open). Chosen when a
  device is shared (`set_shared` with `access`/`allowed`; the UI asks).
  The 0.1.x server-wide `Policy` is only read from old configs:
  `restricted` turns `default` devices into `selected` at start-up
  (`DeviceAccess::migrate`), and is not written again (owner, 2026-11-30).
- Server checks `Offered::allowed` on import (`ErrorCode::AccessDenied`) and
  marks listings (`allowed`). `Server::enforce()` disconnects sessions no
  longer allowed (called after every sharing/access change and `forget`).
- API: `set_device_access`, `set_client_access`, `usage`,
  `set_usage_retention`. CLI: `usbnexus access [DEVICE --everyone |
  --only COMPUTER...]`, `usbnexus history [--csv]`. The UI does not show
  devices a computer may not use.
- `usage.rs`: JSON lines in `usage.log`, retention 90 days (configurable),
  capped at 10 MB. Repeated refusals of one device to one computer are
  logged once per hour.

### Pairing by approval (owner, 2026-11-30)
- `ClientMsg::PairRequest` → `PairCommit` (hash of the server nonce) →
  `PairNonce` → `PairReveal` → both show `pairing::approval_code` (TLS
  exporter + both nonces, server committed first: no grinding by a MITM)
  → server waits for its user (`Server::pair_requests`,
  `answer_pair_request`: accept / reject / block) → `PairAccepted`.
  `Welcome::approval` tells old servers apart (`approval_unsupported` →
  the UI falls back to the PIN dialog).
- Limits: 2 min per request (`APPROVAL_TIMEOUT`); after 3 rejected or
  unanswered requests 10 min wait (`TryLater`); one pending request per
  computer, 5 at most. Blocked computers (`blocked.json`) are refused at
  once, also with a correct PIN; `unblock` lifts it.
- API: `request_pairing` (answers once the code is known) /
  `pairing_progress` / `cancel_pairing`, `answer_pair_request`,
  `status.pair_requests`, `peers.blocked`. The desktop app brings its
  window forward on a new request (`watch_pair_requests`).

### Interface of 1.0 (owner, 2026-11-30; mockup artifact FnZ45p6d1n2jAYJXDhhice)
- Four pages: This computer (name + addresses from `status.addresses`,
  "My USB devices" with shared ones first and a share dialog asking who,
  "Devices I use" with pause/resume/remove), Computers on the network
  (paired list incl. offline, found list with "Pair", blocked list with
  "Unblock"; a paired computer opens a panel with its allowed devices,
  "Add", details with the fingerprint, "Unpair"), History, Settings
  (Updates card first). Sidebar foot: name + address. IP addresses stay
  visible; fingerprints only under "Details".
- Attachments can be paused (`set_attachment_paused`, `paused` in the
  saved attachment, `AttachState::Paused`; not attached at start-up).

### Other networks (owner, 2026-12-01)
- mDNS stays in one segment; `scan.rs` probes the address blocks in
  config `networks` (`set_networks`, canonical CIDR or single IPv4, at
  most /22) on `DEFAULT_PORT` with `client::identify` (TLS + Welcome, no
  pairing), 256 in parallel, 1.5 s each, alongside mDNS in `discover`.
  Paired computers found there get their `last_addr` updated. Real case:
  a factory with 192.168.2.x and 192.168.12.x joined by OPNsense (12.x
  without internet). UI: Settings → Other networks; CLI `usbnexus
  networks [BLOCK... | --clear]`; `usbnexus discover` asks the service.

### Computer names (owner, 2026-12-01)
- Each computer has a chosen name (config `name`, `name.rs`; default the
  host name, at most 40 characters, any letters) and its host name
  (`name::hostname()`: Windows `COMPUTERNAME`). Peers show the chosen
  name; the host name is shown next to the IP address (UI hides it when
  equal to the name). `Hello`/`Welcome` carry `hostname`, mDNS TXT carries
  `name` and `host` (instance name `name (HOST)`, unique like host names);
  `Peer::hostname`. Both trust stores update a paired peer's names on every
  connection (`TrustStore::set_names`), so a rename reaches the others.
  1.0 peers send no host name and do not update names they stored.
- Rename: `Request::SetName` (`LocalName` shared by server, client and
  mDNS re-announce, no restart), pencil on "This computer", `usbnexus
  name [NEW]`. Duplicates are allowed; the rename dialog warns when a
  paired or found computer already has the name. No local nicknames.
- Windows installer: name field at the top of the role page (new exe's
  hidden `saved-name FILE` gives the current name as UTF-16, else
  `COMPUTERNAME`; "Next" disabled while empty), passed as `service
  install --name-file` (UTF-16, like the password). Silent install keeps
  the current name. Linux/macOS: no prompt, rename in the app.
- The web certificate and its `.local` URL keep using the host name.
- Address order (`netif.rs`): the sidebar showed the WireGuard address.
  Addresses of an adapter with a gateway (Windows `GetAdaptersAddresses`)
  or the default-route source come first, VPN/virtual adapters (by
  type 53/131, name or description) last.
- Paired-computer panel: "Online" next to the name, "Unpair" in the
  header, pairing date under "Details"; an attached device shows
  "Connected" next to its name and a "Detach" button.

### Updates from GitHub (owner, 2026-11-30)
- `update.rs`: daily check of the releases (`updates.auto_check`,
  `updates.prereleases`, started by `Daemon::check_updates_daily` in the
  service only); `install_update` downloads the asset that fits
  (`installer()`: Windows setup, deb via dpkg-query, rpm via rpm -qf),
  verifies its `.minisig` against `PUBLIC_KEY` with trusted comment
  `file:<asset name>`, then starts the installer detached (`setup.exe /S`;
  apt/dnf/zypper in a transient `systemd-run` unit so the package scripts
  can restart the service). Hand-made installs and macOS: notice only.
- Signing: the secret key is the repository secret `MINISIGN_SECRET_KEY`
  (a copy is in `~/.config/usbnexus-release/` on the owner's dev machine);
  `release.yml` signs every asset and fails without it.
- Windows in-app update (2026-12-01, first real use 1.0.0 → 1.1.1 failed:
  service stopped, nothing installed): the service starts `setup.exe /S`
  as LocalSystem in session 0, where Tauri's Restart Manager check cannot
  close the desktop app of the user's session, so the silent installer
  aborted right after our PREINSTALL had stopped the service. Now the
  PREINSTALL hook runs the new exe from `$PLUGINSDIR`: `service close-app`
  (ends `usbnexus-desktop.exe`, saves its sessions; silent only) and
  `service stop` (waits up to 60 s); POSTINSTALL `service reopen-app`
  (`WTSQueryUserToken` + `CreateProcessAsUserW`, `winapp.rs`);
  `.onInstFailed` starts the service and the app again. The updater also
  wraps the setup in `cmd /c start /wait ... & sc.exe start usbnexus`.
  The service's console messages go to `service.log` (`ServeOpts::service`).
- API: `update_status`, `check_updates`, `install_update`,
  `set_update_settings`, `status.update_available`. CLI: `usbnexus update
  [--check]`. Desktop: `open_url` (project pages only) for release notes.

## Agreed features (owner, 2026-09-26)

### Language follows the operating system
- Done: installer has no language selector (`displayLanguageSelector:
  false`, English first = fallback); `usbnexus_i18n::detect` falls back to
  the OS preferred UI languages (`sys-locale`) after the `LANG`-style
  variables; the app's language box still wins.
- Installer texts are `setup-*` messages in `locales/*.ftl` (plain text),
  generated into `packaging/windows/usbnexus-strings.nsh`; the web UI
  follows the browser's languages.
- Languages (2026-09-27): en, tr, de, es, fr, it, pt-BR, ru, ja, zh-CN
  (`LOCALES` + `NSIS_LANGUAGES` in the i18n crate, `languages` in
  `packaging/windows/tauri.bundle.json`). `match_locale` matches
  language-region first, then the language alone (`pt` → `pt-BR`,
  `zh-TW` → `zh-CN`). Adding one: new `locales/xx.ftl`, the three lists,
  regenerate `usbnexus-strings.nsh`. The owner decided to stay unsigned for
  now (SmartScreen note in the Windows README).

### Role selection in the Windows installer (implemented; not yet tried on Windows)
- Implementation: `packaging/windows/installer.nsi` is the tauri-cli 2.12.0
  template (pinned in release.yml) + `usbnexus-pages.nsh`; texts are the
  `setup-*` messages, generated into `usbnexus-strings.nsh` (test
  `nsis_strings_are_current`). `service install --no-server --no-client
  --web off|local|network --web-port --web-password-file` applies the
  choices (`daemon::apply_setup`); config `roles` (None = both).
  `Request::SetRoles` + `Daemon::set_backend_factory` switch roles at
  runtime (Windows: `winservice::prepare_roles` installs VBoxUSB drivers or
  the bundled usbip-win2; `status.reboot_required`).
- Custom page after the install directory, all ticked by default:
  - "Use as server": installs VBoxUSB drivers (no extra explanation text).
  - "Use as client": installs the bundled usbip-win2 (replaces today's
    message box). While ticked, a note below says usbip-win2 will be
    installed (USB devices pause briefly, restart needed), or that it is
    already installed; the note disappears when unticked.
  - "Web access": if ticked, the next page configures it: password + repeat
    (min 8, required), port (default 3242, editable, checked for being free
    while still on the page, before installing; our own running service
    holding it counts as free), "only this computer" (default) or "the whole
    network".
- Role page is plain (labels only, no descriptions). "Next" is disabled
  (no message) unless server or client is ticked.
- Web page: access radio ("only this computer" default / "whole network"),
  port with live check message, password + repeat (min 8; "Next" disabled
  until valid). On upgrade with a password already set, empty fields keep
  it. Password only, no user name (single administrator).
- If web access was set up, the finish opens https://localhost:<port> in
  the default browser.
- The service is always installed.
- Upgrades remember the previous choices (registry) and preselect them.
- Silent install (`/S`): server + client, web off.
- In the app: screens of a role that is not installed are hidden
  completely; Settings has a place to set up the missing role later
  (server → drivers, client → usbip-win2) and the reverse.

### Device details, waiting queue and automatic handover (implemented 2026-09-27; not yet tried on hardware)
- Implementation: `handover.rs` (kinds, per-device `Handover` stored on
  `SharedDevice`, `Offered::handover` = effective idle time); server
  `Queues` (FIFO per device, `QUEUE_TTL` 15 s, `RESERVE_FOR` 10 s,
  `handover_due` checks `relay::Activity` every second); busy errors carry
  `queue_position`; clients retry every 2 s in `AttachState::Queued`.
  API: `LocalDeviceView` gained `used_by_fingerprint`, `used_since`,
  `queue`, `kind`, `handover`, `handover_seconds`; `Request::Disconnect`,
  `Request::SetDeviceHandover`. UI: `deviceDialog()` (two columns:
  permissions | status), rows of shared devices are clickable; Settings
  has a web interface card (`webCard()`, also editable from the web UI:
  confirms before cutting the page off, follows a port change; sessions
  survive the restart).
- Clicking a device row on "This computer" opens a details dialog (the row
  switch keeps toggling sharing without opening it): name and ids; "In
  use by" (computer, since when) with a "Disconnect" button (ends the
  session only; blocking is done by unticking the computer); the access
  options and allowed-computer list (the user of the device is marked);
  for unshared devices a share switch (details question still open).
- A USB device serves one computer at a time. Computers that ask for a
  busy device wait in a FIFO queue (client state "queued, n-th"; row:
  "X is using it · 4 computers waiting"; dialog lists the queue).
- Automatic handover: when someone is waiting and the current user has
  had no traffic for the idle time, the session ends and the device is
  reserved for the head of the queue for a few seconds. Never taken away
  when nobody waits; continuously polling software keeps its device.
- Defaults by device kind (per-device override in the dialog: default /
  on / off + seconds; no global settings): storage, HID and others off;
  licence dongles (known vendors: Thales Sentinel/HASP, WIBU CodeMeter,
  Feitian/Rockey, Marx, ...) and printers (class 07) on, 30 s. Unknown
  dongles fall under "others".
- Decided: a computer that handed a device over rejoins the queue by
  itself (two idle computers may pass it back and forth; accepted).
- The device list itself stays as it is (few devices per computer).
- Sidebar entry "Ağ" was renamed "Ağdaki bilgisayarlar" / "Computers on
  the network".

### Linux setup help (implemented 2026-09-27)
- Kernel modules cannot be installed by the packages (kernel-specific
  names, apt locked during dpkg). Instead: rpm `Recommends:
  kernel-modules-extra`; deb/rpm post scripts print a hint; the service
  reports `status.setup_issues` (`kernel_modules_missing` with a
  distro-specific command from `linux_setup::issues`, retrying modprobe
  every 30 s) and the app/web UI show it as a banner.
- Socket permission: the app maps EACCES to `permission_denied` and shows
  an "allow this user" button (`pkexec usbnexus allow-user USER`: usermod
  + setfacl on the socket for immediate effect).
  The packages pull in `acl` (setfacl) and pkexec (deb: `pkexec |
  policykit-1`, rpm recommends `polkit`): on a Debian 12 test without
  `acl` the button only worked after a reboot. The page shows the real
  user name with a copy button, and says "log in again" when access is
  still denied after the button.

### Local certificate trust, tray icon, autostart (implemented 2026-09-27; not yet tried)
- `web::trust_locally` adds `web-cert.der` to the machine's trusted root
  store whenever the web interface starts (Windows: `certutil -addstore
  Root`, macOS: `security add-trusted-cert`; Linux: nothing). New
  certificates carry `ExplicitNoCa` + serverAuth. `service uninstall`
  removes it (`untrust_locally`, SHA-1 thumbprint). `WebStatusView::
  trusted_locally` selects the `gui-web-trusted` / `web-trusted` text.
- Desktop app: Tauri `tray-icon` (menu "Open"/"Quit", left click opens;
  menu re-translated by the `set_language` command), closing the window
  hides it when a tray exists (`HasTray`), `tauri-plugin-single-instance`
  brings the window back on a second launch, `tauri-plugin-autostart`
  (`--hidden` argument starts in the tray; window `visible: false` until
  setup) behind the Settings card `startupCard()` (`autostart_get/set`,
  app only). The .deb depends on libayatana-appindicator3-1 (added by
  Tauri); the RPM requires `libayatana-appindicator3.so.1()(64bit)`.

### Hotplug robustness (2026-09-27, after the first Windows hotplug test)
- Symptom: after moving a shared stick to another port the client
  re-attached by itself but the drive gave errors until detached and
  attached again by hand. Countermeasures: `SharedExport` withholds a
  device that appeared after the first listing for `SETTLE_TIME` (3 s;
  `list()` reports it absent, `export()` answers `no_such_device`), so
  the server OS finishes enumerating before the device is captured;
  the client waits `REATTACH_GRACE` (3 s) after a lost connection before
  attaching again and logs attach/detach at info level. Not yet
  re-tested on hardware.
- Desktop app: the webview cannot download, so the history CSV goes
  through the `save_file` command (tauri-plugin-dialog save dialog).
- Second round (same day, still broken: B showed "Unknown USB Device
  (Device Descriptor Request Failed)" and disk I/O errors after the
  automatic re-attach; A had not ended the session when the stick was
  unplugged, B's connection died without a "connection lost" log line):
  `Daemon::end_sessions_of_unplugged_devices` (every poll; sessions
  younger than 5 s are spared) ends the session of a shared device that
  left the listing, so the port is cleaned up before the device returns.
  Diagnosis aid: `usbnexus log info|debug|trace` (`Request::SetLogLevel`,
  config `log_level`, `StatusView::log_level`); the binary installs a
  reloadable `EnvFilter` (`init_logging`, `LOG_RELOAD`) and the daemon
  calls the `LogHook`, so the level changes at once and survives restarts.

### One Linux .deb (owner, 2026-11-28)
- The Debian/Ubuntu package is a single `.deb` built by `cargo tauri build`
  with `packaging/linux/tauri.bundle.json`: `deb.files` takes in
  `target/release/usbnexus` (build `usbnexus-cli` first), the systemd unit,
  sysusers file, README and copyright; the maintainer scripts are
  `packaging/linux/debian/*`. Reason: users installed only the desktop
  `.deb` (which depended on the separate `usbnexus` package, found in no
  repository) and got a dependency error. `cargo-deb` is no longer used.
- `Conflicts`/`Replaces: usbnexus` let it replace the 0.1.1 pair in place;
  the old `prerm` stops the service before the new `postinst` restarts it,
  `/var/lib/usbnexus` is kept (only `purge` removes it). The replaced
  `usbnexus` stays in the `rc` state with its old `postrm`, whose purge
  would `rm -rf /var/lib/usbnexus` (seen in a Debian 12 test): `postinst`
  overwrites that leftover script with a no-op. The other way round,
  `postrm purge` keeps the directory while a reinstalled 0.1.1
  `usbnexus` is installed. Keep both until 0.1.1 installations are gone.
- Headless Debian servers have no package without GTK/WebKit any more;
  the README points them to the manual installation.
- `libc6 (>= 2.34)` is declared by hand (Tauri does not compute it): keep
  building on Ubuntu 22.04 (glibc 2.35), or raise it. Debian 11 is not
  supported (glibc 2.31, no WebKitGTK 4.1).

### One RPM (owner, 2026-12-01)
- `cargo generate-rpm -p crates/usbnexus-cli` builds the only RPM, named
  `usbnexus`, with the CLI, the service and the desktop files taken from
  the .deb (`dpkg-deb -x ... target/rpm-root`, see release.yml); Tauri
  builds the .deb only. It obsoletes `usb-nexus` (the 1.0 desktop RPM).
- Why this name: RPM erases an obsoleted package after the new one's
  `%post`; an obsoleted `usbnexus` would run its old `%preun` with `$1 = 0`
  and stop/disable the service. As an upgrade of `usbnexus` it does not.
  The 1.0 updater also only picks `usbnexus-*.rpm`. Checked in a Fedora 43
  container with systemd: the 1.0 pair upgrades with the service running,
  removal and fresh install work.
- 1.0's desktop RPM could not be installed with dnf at all: Tauri wrote
  `usbnexus >= 0.1.0` as one dependency name ("nothing provides").
- `auto-req = "no"`: `ldd` lists every indirect library with the build
  machine's sonames (libicuuc.so.70, ...), which Fedora lacks. Direct
  dependencies are listed by hand (gtk3, webkit2gtk-4.1, ayatana
  appindicator, glibc 2.34).

### Releases
- `CHANGELOG.md` holds one section per version (English, `---`, Turkish);
  `release.yml` copies the tagged version's section into the draft
  release (`name: USB Nexus vX`); a tag with `-` (v1.1.0-beta.1) is a
  pre-release, others are releases. Pushing a `v*` tag starts it (needs
  a token with Contents and Workflows write; `gh auth setup-git`); the
  workflow can also be run with the `tag` input. Bump `Cargo.toml` and
  `tauri.conf.json` together. macOS is not built (owner, 2026-11-30).
- 1.0.0 (2026-12-01): first stable version (owner: "tested everywhere").
- 1.1.1 (2026-12-01): the `v1.1.0` tag exists but was never released (makensis
  stopped on `${NSD_LimitText}`, which nsDialogs lacks); 1.1.1 is the same
  version with `EM_LIMITTEXT`. Tags are not moved once pushed.
- 1.1.2 (2026-12-01): Windows in-app update fixed (1.0.0 → 1.1.1 left the
  service stopped; see "Updates from GitHub").
- 1.1.3 (2026-12-01): peer panel shows the attachment's real state (it said
  "Connected" while waiting for an unplugged device); web interface
  addresses beside the settings, clickable (`open_url` also allows the
  URLs from `web_status`).

## Pending end-to-end tests (to run with real hardware)

1. Linux ↔ Linux with a real USB stick.
2. Linux server → Windows client (usbip-win2); check the kernel-peer (PID 4) check.
3. Windows server (VBoxUSB) → Linux client; capture, bus id, release.
4. Device types: bulk (storage), interrupt (keyboard/mouse), isochronous (audio/camera).
   2026-11-30: a laptop camera shared by Windows 11 works on another
   Windows 11; on Debian 13 it attaches but shows no picture (logs of both
   sides at debug level still to be collected).
5. Windows installer (`setup.exe` built on Windows): service, drivers, Turkish texts.
6. Desktop app on Windows.
7. macOS: share a device without a macOS driver; `.pkg`, launchd, Turkish UI.
8. `.rpm` on openSUSE, and the desktop app from the RPM on a real Fedora desktop
   (2026-12-01: install, upgrade from the 1.0 pair and removal checked in a
   Fedora 43 container with systemd).
9. Release workflow with a test tag.
10. Web UI with `web enable --lan` from another computer (e.g. Raspberry Pi server).
11. Hotplug: unplug a shared/attached device and plug it into another port
    (Linux, Windows/VBoxUSB, macOS/libusb); the client must re-attach by
    itself. Check that a device without a serial is tracked by port and that
    no port stays reserved by `usbip-host` afterwards.
12. Serial numbers on Windows (hub string descriptor) and macOS (libusb;
    devices macOS will not open have no serial and are tracked by port).
    Check whether a device captured by VBoxUSB still shows up in the list.
13. Access control across machines: restricted policy, revoke while in use
    (the client's virtual device must disappear), history and CSV export.
