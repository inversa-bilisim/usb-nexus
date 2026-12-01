# Linux

**English** · [Türkçe](README.tr.md)

## Packages

**Debian/Ubuntu: one package.** `USB.Nexus_*_amd64.deb` (package name `usb-nexus`) holds the
desktop app (`usbnexus-desktop`), `/usr/bin/usbnexus`, the systemd service and the `usbnexus` group.
It needs Debian 12 or Ubuntu 22.04 or newer (glibc 2.34, WebKitGTK 4.1). It can be opened with
the desktop's software installer, or:

```sh
sudo apt install ./USB?Nexus_*_amd64.deb
```

The `./` matters: without it `apt` looks for the name in the repositories. (GitHub serves the file
as `USB.Nexus_…`, a local build names it `USB Nexus_…`; `?` matches both.) If an earlier attempt
left a half-installed package behind (apt says "Unmet dependencies"), add `-f`:
`sudo apt install -f ./USB?Nexus_*_amd64.deb`.

Up to 0.1.1 there were two packages (`usbnexus` and `usb-nexus`); the single package replaces both,
and installing it over them keeps the settings, keys and paired computers. Upgrade those with
`apt install` as above: plain `dpkg -i` refuses ("cannot proceed with removal of usbnexus"), unless
given `--auto-deconfigure`.

The package also pulls in GTK and WebKitGTK. On a headless server that should run only the service,
install the binary and the service by hand instead (see [Manual installation](#manual-installation-without-packages)).

**Fedora/RHEL/openSUSE: one package** (`usbnexus`) with the service, the command line tool and the
desktop app:

```sh
sudo dnf install ./usbnexus-*.rpm
```

Up to 1.0.0 there were two RPMs (`usbnexus` and `usb-nexus`); the single package replaces both and
keeps the settings, keys and paired computers. Like the `.deb`, it pulls in GTK and WebKitGTK.

With either format, installing enables and starts the service.

- **User access:** the desktop app can control the service only for members of the `usbnexus`
  group. When a user lacks it, the app shows an **"Allow this user"** button (asks for the
  administrator password; takes effect at once). By hand: `sudo usbnexus allow-user USER`.
- **Kernel modules:** `usbip-host` and `vhci-hcd` come with the kernel of most distributions; the
  service loads them itself. Where they are missing (Ubuntu cloud kernels:
  `linux-modules-extra-$(uname -r)`; Fedora/RHEL: `kernel-modules-extra`, which the RPM recommends)
  the app and the web interface show the package to install.
- Both roles (server and client) are active; the web interface is off until
  `sudo usbnexus web enable` (see the main README).

## Building the packages

```sh
cargo install cargo-generate-rpm --locked
cargo install tauri-cli --version "^2" --locked

cargo build --release -p usbnexus-cli                # first: the .deb takes this binary in
(cd apps/desktop/src-tauri && cargo tauri build --config ../../../packaging/linux/tauri.bundle.json)
                                                     # target/release/bundle/deb/
rm -rf target/rpm-root && dpkg-deb -x target/release/bundle/deb/*.deb target/rpm-root
cargo generate-rpm -p crates/usbnexus-cli            # target/generate-rpm/usbnexus-*.rpm
```

The `.rpm` takes the desktop app's files from the unpacked `.deb` (see
`[package.metadata.generate-rpm]` in `crates/usbnexus-cli/Cargo.toml`).

The single `.deb` is described in `tauri.bundle.json` (`deb.files`, maintainer scripts from
`debian/`). Build it on Ubuntu 22.04 like the release workflow: a package built on a newer system
asks for a newer glibc than the `libc6 (>= 2.34)` it declares.

## Manual installation (without packages)

```sh
sudo install -m 755 target/release/usbnexus /usr/bin/usbnexus
sudo install -m 644 packaging/linux/usbnexus.service /usr/lib/systemd/system/usbnexus.service
sudo install -m 644 packaging/linux/usbnexus.sysusers /usr/lib/sysusers.d/usbnexus.conf
sudo systemd-sysusers && sudo systemctl daemon-reload && sudo systemctl enable --now usbnexus
```

- Status: `systemctl status usbnexus`; log: `journalctl -u usbnexus -f`
- Settings and keys: `/var/lib/usbnexus`
- Control socket: `/run/usbnexus/daemon.sock` (`root` and the `usbnexus` group only)
- Purging the package (`purge`) deletes the settings too.
