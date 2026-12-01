// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 USB Nexus contributors

//! Updates from the GitHub releases of the project.
//!
//! The service looks for a newer release (once a day unless turned off) and,
//! when asked, downloads the package that fits this computer, checks its
//! minisign signature against the key built in here, and starts the
//! installer outside the service, so the installer survives the service
//! being stopped and restarted by the upgrade.
//!
//! The release workflow signs every package with a trusted comment
//! `file:<asset name>`, so a signature cannot be reused for another file
//! (another version, or another package).

use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};

pub const REPOSITORY: &str = "inversa-bilisim/usb-nexus";
/// minisign public key of the release workflow (its secret key is the
/// `MINISIGN_SECRET_KEY` secret of the repository).
pub const PUBLIC_KEY: &str = "RWTOjEqf7cUZaKGCMYy4zaAn1wID5Pe+I9x13QUdtBRtcpJMoLNfLqw0";
/// This version.
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
/// How often the service looks for a new release.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 3600);
/// Largest package accepted.
const MAX_DOWNLOAD: u64 = 300 * 1024 * 1024;

fn yes() -> bool {
    true
}

/// Saved in the service configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateSettings {
    /// Look for new releases once a day.
    #[serde(default = "yes")]
    pub auto_check: bool,
    /// Also offer test versions (GitHub pre-releases).
    #[serde(default)]
    pub prereleases: bool,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        UpdateSettings { auto_check: true, prereleases: false }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

/// A release newer than this version.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Release {
    /// Without the leading `v`.
    pub version: String,
    pub prerelease: bool,
    /// The release page ("what's new").
    pub notes_url: String,
    pub assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    html_url: String,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// `1.2.3` or `1.2.3-beta.1` (a leading `v` is ignored).
fn parse_version(v: &str) -> Option<([u64; 3], Option<&str>)> {
    let v = v.trim().trim_start_matches('v');
    let (core, pre) = match v.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (v, None),
    };
    let mut parts = core.split('.').map(|p| p.parse::<u64>().ok());
    let n = [parts.next()??, parts.next()??, parts.next()??];
    if parts.next().is_some() {
        return None;
    }
    Some((n, pre))
}

/// Orders versions; a pre-release comes before its release.
pub fn compare_versions(a: &str, b: &str) -> Option<Ordering> {
    let (an, ap) = parse_version(a)?;
    let (bn, bp) = parse_version(b)?;
    Some(an.cmp(&bn).then_with(|| match (ap, bp) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(x), Some(y)) => x.cmp(y),
    }))
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout(Duration::from_secs(900))
        .user_agent(concat!("usbnexus/", env!("CARGO_PKG_VERSION")))
        .build()
}

/// The newest release that is newer than this version, if any (blocking).
pub fn check(prereleases: bool) -> Result<Option<Release>> {
    let url = format!("https://api.github.com/repos/{REPOSITORY}/releases?per_page=30");
    let list: Vec<GhRelease> = agent()
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .context("asking GitHub for releases")?
        .into_json()
        .context("reading the list of releases")?;
    Ok(newest(list, prereleases, CURRENT))
}

fn newest(list: Vec<GhRelease>, prereleases: bool, current: &str) -> Option<Release> {
    list.into_iter()
        .filter(|r| !r.draft && (prereleases || !r.prerelease))
        .filter(|r| compare_versions(&r.tag_name, current) == Some(Ordering::Greater))
        .max_by(|a, b| compare_versions(&a.tag_name, &b.tag_name).unwrap_or(Ordering::Equal))
        .map(|r| Release {
            version: r.tag_name.trim_start_matches('v').to_string(),
            prerelease: r.prerelease,
            notes_url: r.html_url,
            assets: r
                .assets
                .into_iter()
                .map(|a| Asset { name: a.name, url: a.browser_download_url, size: a.size })
                .collect(),
        })
}

/// How this computer's installation can be updated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Installer {
    /// The Windows setup program.
    WindowsSetup,
    /// The Debian/Ubuntu package.
    Deb,
    /// The RPM package (Fedora, RHEL, openSUSE).
    Rpm,
    /// Installed by hand, or no package for this system: only a notice.
    None,
}

/// Finds out how USB Nexus was installed here.
pub fn installer() -> Installer {
    if std::env::consts::ARCH != "x86_64" {
        return Installer::None;
    }
    if cfg!(windows) {
        return Installer::WindowsSetup;
    }
    if cfg!(target_os = "linux") {
        let ok = |cmd: &str, args: &[&str]| {
            std::process::Command::new(cmd)
                .args(args)
                .output()
                .is_ok_and(|o| o.status.success() && !String::from_utf8_lossy(&o.stdout).contains("not-installed"))
        };
        if ok("dpkg-query", &["-W", "-f=${db:Status-Status}", "usb-nexus"]) {
            return Installer::Deb;
        }
        if ok("rpm", &["-qf", "/usr/bin/usbnexus"]) {
            return Installer::Rpm;
        }
    }
    Installer::None
}

/// The packages of `release` that `installer` installs.
pub fn pick(release: &Release, installer: Installer) -> Vec<Asset> {
    let wanted = |a: &Asset| match installer {
        Installer::WindowsSetup => a.name.ends_with("_x64-setup.exe"),
        Installer::Deb => a.name.ends_with("_amd64.deb"),
        // One package since 1.1 (1.0 and older had a second one for the app).
        Installer::Rpm => a.name.ends_with(".x86_64.rpm") && a.name.starts_with("usbnexus-"),
        Installer::None => false,
    };
    release.assets.iter().filter(|a| wanted(a)).cloned().collect()
}

fn fetch(url: &str, limit: u64) -> Result<Vec<u8>> {
    use std::io::Read;
    let resp = agent().get(url).call().with_context(|| format!("downloading {url}"))?;
    let mut data = Vec::new();
    resp.into_reader().take(limit + 1).read_to_end(&mut data)?;
    if data.len() as u64 > limit {
        bail!("{url} is too large");
    }
    Ok(data)
}

/// Checks `data` against a minisign signature made for the file `name`.
pub fn verify(data: &[u8], signature: &str, name: &str) -> Result<()> {
    let key = minisign_verify::PublicKey::from_base64(PUBLIC_KEY).map_err(|e| anyhow!("public key: {e}"))?;
    let sig = minisign_verify::Signature::decode(signature).map_err(|e| anyhow!("signature of {name}: {e}"))?;
    key.verify(data, &sig, false).map_err(|e| anyhow!("{name} is not signed by the USB Nexus release key: {e}"))?;
    if sig.trusted_comment() != format!("file:{name}") {
        bail!("the signature of {name} was made for another file");
    }
    Ok(())
}

/// Downloads `assets` of `release` into `dir`, each checked against its
/// `.minisig` signature (blocking). Returns the saved files.
pub fn download(release: &Release, assets: &[Asset], dir: &Path) -> Result<Vec<PathBuf>> {
    if assets.is_empty() {
        bail!("no package of {} fits this computer", release.version);
    }
    if dir.exists() {
        std::fs::remove_dir_all(dir).with_context(|| format!("clearing {}", dir.display()))?;
    }
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let mut files = vec![];
    for asset in assets {
        if asset.name.contains(['/', '\\']) || asset.name.starts_with('.') {
            bail!("unexpected file name {}", asset.name);
        }
        let sig_name = format!("{}.minisig", asset.name);
        let sig = release
            .assets
            .iter()
            .find(|a| a.name == sig_name)
            .ok_or_else(|| anyhow!("{} has no signature", asset.name))?;
        let signature = String::from_utf8(fetch(&sig.url, 64 * 1024)?).context("reading the signature")?;
        let data = fetch(&asset.url, MAX_DOWNLOAD)?;
        verify(&data, &signature, &asset.name)?;
        let path = dir.join(&asset.name);
        std::fs::write(&path, &data).with_context(|| format!("saving {}", path.display()))?;
        files.push(path);
    }
    Ok(files)
}

/// Starts installing the downloaded `files`, detached from the service
/// (which the installer stops and restarts).
pub fn install(installer: Installer, files: &[PathBuf]) -> Result<()> {
    match installer {
        Installer::WindowsSetup => install_windows(files),
        Installer::Deb | Installer::Rpm => install_linux(installer, files),
        Installer::None => bail!("this installation cannot be updated automatically"),
    }
}

#[cfg(windows)]
fn install_windows(files: &[PathBuf]) -> Result<()> {
    use std::os::windows::process::CommandExt;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
    let setup = files.first().ok_or_else(|| anyhow!("no setup program"))?;
    // Silent: keeps the remembered roles and the web settings. The installer
    // stops this service and starts the new one; should it stop half-way,
    // the service is started again once it has ended (`sc start` does
    // nothing when it already runs). `cmd /s` drops the outer quotes.
    let line = format!("/d /s /c \"start \"\" /wait \"{}\" /S & sc.exe start usbnexus\"", setup.display());
    let spawn = |flags| std::process::Command::new("cmd.exe").raw_arg(&line).creation_flags(flags).spawn();
    spawn(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_BREAKAWAY_FROM_JOB)
        .or_else(|_| spawn(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP))
        .with_context(|| format!("starting {}", setup.display()))?;
    Ok(())
}

#[cfg(not(windows))]
fn install_windows(_files: &[PathBuf]) -> Result<()> {
    bail!("not on Windows")
}

fn install_linux(installer: Installer, files: &[PathBuf]) -> Result<()> {
    let exists = |p: &str| Path::new(p).exists();
    let tool: Vec<&str> = match installer {
        Installer::Deb => vec!["/usr/bin/apt-get", "install", "-y", "--allow-downgrades"],
        _ if exists("/usr/bin/dnf") => vec!["/usr/bin/dnf", "install", "-y"],
        _ if exists("/usr/bin/zypper") => {
            vec!["/usr/bin/zypper", "--non-interactive", "install", "--allow-unsigned-rpm"]
        }
        _ => vec!["/usr/bin/rpm", "-Uvh", "--replacepkgs"],
    };
    let unit = format!(
        "usbnexus-update-{}",
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
    );
    // A transient unit of its own: stopping the service (which the package
    // scripts do) does not stop the installation.
    let status = std::process::Command::new("systemd-run")
        .args(["--unit", &unit, "--collect", "--no-block", "--setenv=DEBIAN_FRONTEND=noninteractive"])
        .args(&tool)
        .args(files)
        .status()
        .context("starting systemd-run")?;
    if !status.success() {
        bail!("systemd-run failed ({status})");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gh(tag: &str, prerelease: bool, draft: bool) -> GhRelease {
        GhRelease {
            tag_name: tag.into(),
            draft,
            prerelease,
            html_url: format!("https://github.com/{REPOSITORY}/releases/tag/{tag}"),
            assets: vec![GhAsset {
                name: format!("USB.Nexus_{}_amd64.deb", &tag[1..]),
                browser_download_url: "u".into(),
                size: 1,
            }],
        }
    }

    #[test]
    fn versions() {
        assert_eq!(compare_versions("1.0.0", "0.1.2"), Some(Ordering::Greater));
        assert_eq!(compare_versions("v1.0.0", "1.0.0"), Some(Ordering::Equal));
        assert_eq!(compare_versions("1.0.0-rc.1", "1.0.0"), Some(Ordering::Less));
        assert_eq!(compare_versions("1.10.0", "1.9.9"), Some(Ordering::Greater));
        assert_eq!(compare_versions("1.0", "1.0.0"), None);
    }

    #[test]
    fn newest_release() {
        let list = || vec![gh("v1.1.0-beta.1", true, false), gh("v1.0.1", false, false), gh("v2.0.0", false, true)];
        let r = newest(list(), false, "1.0.0").unwrap();
        assert_eq!(r.version, "1.0.1", "drafts and test versions left out");
        assert_eq!(newest(list(), true, "1.0.0").unwrap().version, "1.1.0-beta.1");
        assert!(newest(list(), false, "1.0.1").is_none(), "nothing newer");
    }

    #[test]
    fn packages_for_each_installer() {
        let names = [
            "USB.Nexus_1.0.0_amd64.deb",
            "USB.Nexus_1.0.0_x64-setup.exe",
            "usbnexus-1.0.0-1.x86_64.rpm",
            "USB.Nexus-1.0.0-1.x86_64.rpm",
        ];
        let release = Release {
            version: "1.0.0".into(),
            prerelease: false,
            notes_url: String::new(),
            assets: names.iter().map(|n| Asset { name: n.to_string(), url: String::new(), size: 0 }).collect(),
        };
        let one = |i| pick(&release, i).into_iter().map(|a| a.name).collect::<Vec<_>>();
        assert_eq!(one(Installer::Deb), [names[0]]);
        assert_eq!(one(Installer::WindowsSetup), [names[1]]);
        assert_eq!(one(Installer::Rpm), [names[2]]);
        assert!(one(Installer::None).is_empty());
    }

    /// Made with the release key: `minisign -S -m test-vector.bin -t file:test-vector.bin`.
    const TEST_SIGNATURE: &str = "untrusted comment: signature from minisign secret key
RUTOjEqf7cUZaKn82lV6EQzykGnjFD6kkAB5t+DoazQ0twvJfZJZA2s4/pvQRZ2uA9iYiqhPGP4oY/Y4shFIOjoU2z+9fVbC1AM=
trusted comment: file:test-vector.bin
SdIYnepNhbZhzrFV+TehE/kUq2HpnozeaABQYNyJzHMQkRnEYYTxDmjMk6aRiTn5S/zyAJVCoNyifFIaUT0vCQ==
";

    #[test]
    fn signatures_are_checked() {
        let data = b"usbnexus update test vector";
        verify(data, TEST_SIGNATURE, "test-vector.bin").unwrap();
        assert!(verify(b"tampered", TEST_SIGNATURE, "test-vector.bin").is_err(), "other content");
        assert!(verify(data, TEST_SIGNATURE, "USB.Nexus_9.9.9_amd64.deb").is_err(), "made for another file");
        assert!(verify(data, "not a signature", "test-vector.bin").is_err());
    }
}
