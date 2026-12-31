//! Automatic update (SPEC.md §Automatická aktualizace). The decision logic
//! (signature, release description, package choice, checksum) is plain and
//! tested without network; HTTP and starting the installer exist only with
//! the `auto-update` feature.

use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::i18n::{tr, tr_args};

/// How often the running app asks for a new release.
pub const CHECK_INTERVAL: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

/// Where releases are published: `release.json`, `release.json.sig` and
/// `<version>/<package>` lie under it. From `[package.metadata.release]`
/// `update_url` in Cargo.toml (scripts/build.rs).
pub const UPDATE_URL: &str = env!("UPDATE_URL");

/// Public release keys of NašeApka, primary and backup (PEM, SPKI).
pub const PUBLIC_KEYS: [&str; 2] = [
    include_str!("../installer/release-keys/primary.pem"),
    include_str!("../installer/release-keys/backup.pem"),
];

/// Package this build installs or offers: (system, kind) for the platform the
/// app runs on, processor from `std::env::consts::ARCH`.
pub const PACKAGE_OS_KIND: (&str, &str) = if cfg!(windows) {
    ("windows", "installer")
} else if cfg!(target_os = "macos") {
    ("macos", "dmg")
} else {
    ("linux", "archive")
};

/// `release.json` (SPEC.md §Automatická aktualizace, Popis vydání).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseInfo {
    pub app: String,
    pub version: String,
    pub date: String,
    pub packages: Vec<Package>,
    /// Other files of the release (e.g. sources); the app does not use them.
    #[serde(default)]
    pub files: Vec<ReleaseFile>,
    /// Files each package puts on the computer (spec platform/R15).
    #[serde(default)]
    pub installed_files: Vec<InstalledFile>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledFile {
    /// Name of the package that installs it.
    pub package: String,
    /// Relative to the folder of the installation.
    pub path: String,
    pub sha256: String,
}

impl ReleaseInfo {
    /// SHA-256 of a file installed by the package of this platform.
    pub fn installed_sha(&self, (os, kind): (&str, &str), arch: &str, path: &str) -> Option<&str> {
        let package = self
            .packages
            .iter()
            .find(|p| p.os == os && p.kind == kind && p.arch == arch)?;
        self.installed_files
            .iter()
            .find(|f| f.package == package.name && f.path == path)
            .map(|f| f.sha256.as_str())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseFile {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub os: String,
    pub arch: String,
    pub kind: String,
    pub name: String,
    /// Relative to `UPDATE_URL`, e.g. `1.2.0/app-1.2.0-x86_64-windows-setup.exe`.
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

/// A newer release ready to be offered to the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Available {
    pub version: Version,
    /// Package for this platform; `None` when the release has none (then the
    /// app only tells about the new version).
    pub package: Option<Download>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Download {
    pub name: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

/// What the window shows about updates.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateStatus {
    pub available: Option<Available>,
    pub installing: bool,
    /// Why the last installation failed.
    pub error: Option<String>,
    /// The installer (Windows) or the new version (Linux, macOS) runs and waits for
    /// the app to quit.
    pub installer_started: bool,
}

/// The app installs an offered version itself: on Windows by the installer,
/// on Linux and macOS when installed in the agreed place (SPEC.md §Instalace
/// na Linuxu a macOS). Elsewhere it offers the download.
pub fn installs_itself() -> bool {
    #[cfg(unix)]
    return crate::installation::program_dir().is_some();
    #[cfg(not(unix))]
    return true;
}

/// URL of a file under `base` (`UPDATE_URL`).
pub fn file_url(base: &str, path: &str) -> String {
    format!("{}/{path}", base.trim_end_matches('/'))
}

/// Offer for a release whose signature is already verified: checks the app
/// id, returns `None` when not newer than `current`, picks the package for
/// `os`/`arch`/`kind`.
pub fn evaluate(
    info: &ReleaseInfo,
    app: &str,
    current: &str,
    base: &str,
    (os, kind): (&str, &str),
    arch: &str,
) -> Result<Option<Available>, String> {
    if info.app != app {
        return Err(tr_args(
            "update-wrong-app",
            &[("app", info.app.clone().into())],
        ));
    }
    let version = Version::parse(&info.version).map_err(|e| e.to_string())?;
    let current = Version::parse(current).map_err(|e| e.to_string())?;
    if version <= current {
        return Ok(None);
    }
    offer(info, version, base, (os, kind), arch).map(Some)
}

/// What "Repair the app" can do with the latest release (SPEC.md
/// §Automatická aktualizace, Přeinstalace stejné verze).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepairOffer {
    /// The latest release is this version: install its package again.
    Same(Download),
    /// A newer version is out: only the update is offered.
    Newer(Available),
}

/// Like [`evaluate`], for the repair: the same version gives its package,
/// a newer one the update. An older release, or none for this computer, is an
/// error.
pub fn evaluate_repair(
    info: &ReleaseInfo,
    app: &str,
    current: &str,
    base: &str,
    (os, kind): (&str, &str),
    arch: &str,
) -> Result<RepairOffer, String> {
    if let Some(newer) = evaluate(info, app, current, base, (os, kind), arch)? {
        return Ok(RepairOffer::Newer(newer));
    }
    let version = Version::parse(&info.version).map_err(|e| e.to_string())?;
    let unavailable = || tr("update-repair-unavailable");
    if version != Version::parse(current).map_err(|e| e.to_string())? {
        return Err(unavailable());
    }
    offer(info, version, base, (os, kind), arch)?
        .package
        .map(RepairOffer::Same)
        .ok_or_else(unavailable)
}

/// Checks all packages and picks the one for `os`/`arch`/`kind`.
fn offer(
    info: &ReleaseInfo,
    version: Version,
    base: &str,
    (os, kind): (&str, &str),
    arch: &str,
) -> Result<Available, String> {
    let mut package = None;
    for p in &info.packages {
        if !valid_path(&p.path, &info.version) || !is_sha256(&p.sha256) {
            return Err(tr_args(
                "update-bad-package",
                &[("name", p.name.clone().into())],
            ));
        }
        if p.os == os && p.kind == kind && p.arch == arch {
            package = Some(Download {
                name: p.name.clone(),
                url: file_url(base, &p.path),
                size: p.size,
                sha256: p.sha256.to_ascii_lowercase(),
            });
        }
    }
    Ok(Available { version, package })
}

/// `<version>/<file name>`, or just `<file name>` on GitHub Releases
/// (SPEC.md §Cesty vydání): nothing outside the release directory.
fn valid_path(path: &str, version: &str) -> bool {
    let name = path
        .strip_prefix(version)
        .and_then(|rest| rest.strip_prefix('/'))
        .unwrap_or(path);
    !name.is_empty()
        && name != "."
        && name != ".."
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

fn is_sha256(hex: &str) -> bool {
    hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit())
}

/// Checks the downloaded package against the release description.
pub fn verify_download(data: &[u8], expected: &Download) -> Result<(), String> {
    if data.len() as u64 != expected.size {
        return Err(tr_args(
            "update-size-mismatch",
            &[
                ("expected", expected.size.to_string().into()),
                ("actual", data.len().to_string().into()),
            ],
        ));
    }
    let actual = format!("{:x}", Sha256::digest(data));
    if actual != expected.sha256 {
        return Err(tr_args(
            "update-checksum-mismatch",
            &[
                ("expected", expected.sha256.clone().into()),
                ("actual", actual.into()),
            ],
        ));
    }
    Ok(())
}

/// Standard base64 (PEM body) to bytes.
fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut acc, mut bits) = (0u32, 0u32);
    let mut padding = 0;
    for c in text.bytes().filter(|c| !c.is_ascii_whitespace()) {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => {
                padding += 1;
                continue;
            }
            _ => return None,
        };
        if padding > 0 {
            return None;
        }
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    (padding <= 2).then_some(out)
}

/// One DER element at the start of `der`: (tag, contents, rest).
fn der_element(der: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&tag, rest) = der.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (len, rest) = if first < 0x80 {
        (usize::from(first), rest)
    } else {
        let n = usize::from(first & 0x7f);
        if n == 0 || n > 2 || rest.len() < n {
            return None;
        }
        let len = rest[..n]
            .iter()
            .fold(0usize, |a, &b| (a << 8) | usize::from(b));
        (len, &rest[n..])
    };
    (rest.len() >= len).then(|| (tag, &rest[..len], &rest[len..]))
}

/// PKCS#1 RSAPublicKey from a PEM `PUBLIC KEY` (SubjectPublicKeyInfo).
pub fn rsa_public_key(pem: &str) -> Option<Vec<u8>> {
    let body = pem
        .trim()
        .strip_prefix("-----BEGIN PUBLIC KEY-----")?
        .strip_suffix("-----END PUBLIC KEY-----")?;
    let der = base64_decode(body)?;
    let (0x30, spki, []) = der_element(&der)? else {
        return None;
    };
    let (0x30, _algorithm, rest) = der_element(spki)? else {
        return None;
    };
    let (0x03, bits, []) = der_element(rest)? else {
        return None;
    };
    let (&0, key) = bits.split_first()? else {
        return None;
    };
    Some(key.to_vec())
}

/// Checks `signature` (RSA PKCS#1 v1.5, SHA-256) of `data` with any of the
/// PEM keys; a key that is not a valid public key is skipped.
#[cfg(feature = "auto-update")]
pub fn verify_signature(data: &[u8], signature: &[u8], keys: &[&str]) -> Result<(), String> {
    use ring::signature::{RSA_PKCS1_2048_8192_SHA256, UnparsedPublicKey};
    let valid = keys
        .iter()
        .filter_map(|pem| rsa_public_key(pem))
        .any(|key| {
            UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, key)
                .verify(data, signature)
                .is_ok()
        });
    if valid {
        Ok(())
    } else {
        Err(crate::i18n::tr("update-bad-signature"))
    }
}

#[cfg(not(feature = "auto-update"))]
pub use disabled::Updater;
#[cfg(feature = "auto-update")]
pub use runner::Updater;

#[cfg(not(feature = "auto-update"))]
mod disabled {
    use super::UpdateStatus;

    /// The app has no automatic update: never offers anything.
    pub struct Updater;

    impl Updater {
        pub fn start(_enabled: bool, _on_change: impl Fn(UpdateStatus) + Send + 'static) -> Self {
            Self
        }

        pub fn set_enabled(&self, _enabled: bool) {}

        pub fn install(&self) {}

        pub fn repair(&self) {}

        pub fn status(&self) -> UpdateStatus {
            UpdateStatus::default()
        }
    }
}

#[cfg(feature = "auto-update")]
mod runner {
    //! Background check thread and installer run. Failures of the check are
    //! only logged.

    use std::sync::{Arc, Mutex};

    use crate::i18n::tr_args;

    use super::{CHECK_INTERVAL, RepairOffer, UpdateStatus, net};

    struct State {
        enabled: bool,
        /// The repair found a newer version: offered even with the check off.
        forced: bool,
        status: UpdateStatus,
        on_change: Box<dyn Fn(UpdateStatus) + Send>,
    }

    impl State {
        /// A found version is hidden while the check is turned off.
        fn visible(&self) -> UpdateStatus {
            let mut status = self.status.clone();
            if !self.enabled && !self.forced {
                status.available = None;
            }
            status
        }
    }

    #[derive(Clone)]
    pub struct Updater(Arc<Mutex<State>>);

    impl Updater {
        /// `on_change` runs on any thread and must not call the updater.
        pub fn start(enabled: bool, on_change: impl Fn(UpdateStatus) + Send + 'static) -> Self {
            let updater = Self(Arc::new(Mutex::new(State {
                enabled,
                forced: false,
                status: UpdateStatus::default(),
                on_change: Box::new(on_change),
            })));
            let u = updater.clone();
            std::thread::spawn(move || {
                loop {
                    let enabled = u.0.lock().unwrap().enabled;
                    if enabled {
                        match net::check() {
                            Ok(None) => {}
                            Ok(found) => {
                                crate::events::info("update", "version-found").send();
                                u.change(|state| state.status.available = found);
                            }
                            Err(e) => {
                                crate::events::error("update", "check-failed")
                                    .failure(&e)
                                    .send();
                            }
                        }
                    }
                    std::thread::sleep(CHECK_INTERVAL);
                }
            });
            updater
        }

        fn change(&self, edit: impl FnOnce(&mut State)) {
            let mut state = self.0.lock().unwrap();
            let before = state.visible();
            edit(&mut state);
            let after = state.visible();
            if after != before {
                (state.on_change)(after);
            }
        }

        pub fn set_enabled(&self, enabled: bool) {
            self.change(|state| {
                state.enabled = enabled;
                state.forced = false;
            });
        }

        pub fn status(&self) -> UpdateStatus {
            self.0.lock().unwrap().visible()
        }

        /// Installs the offered version on a background thread.
        pub fn install(&self) {
            let status = self.status();
            let Some(package) = status.available.and_then(|a| a.package) else {
                return;
            };
            if status.installing {
                return;
            }
            self.change(|state| {
                state.status.installing = true;
                state.status.error = None;
            });
            let u = self.clone();
            std::thread::spawn(move || {
                let result = net::install(&package);
                match &result {
                    Ok(()) => crate::events::info("update", "version-replaced").send(),
                    Err(e) => crate::events::error("update", "install-failed")
                        .failure(e)
                        .send(),
                }
                u.change(|state| match result {
                    Ok(()) => state.status.installer_started = true,
                    Err(e) => {
                        state.status.installing = false;
                        state.status.error =
                            Some(tr_args("update-failed", &[("reason", e.message.into())]));
                    }
                });
            });
        }

        /// Installs this version again from the latest release, or offers the
        /// update when a newer one is out (SPEC.md §Automatická aktualizace,
        /// Přeinstalace stejné verze).
        pub fn repair(&self) {
            if self.status().installing {
                return;
            }
            self.change(|state| {
                state.status.installing = true;
                state.status.error = None;
            });
            let u = self.clone();
            std::thread::spawn(move || {
                let result = net::repair_offer().and_then(|offer| match offer {
                    RepairOffer::Same(package) => net::install(&package).map(|()| None),
                    RepairOffer::Newer(newer) => Ok(Some(newer)),
                });
                if let Err(e) = &result {
                    crate::events::error("update", "repair-failed")
                        .failure(e)
                        .send();
                }
                u.change(|state| match result {
                    Ok(None) => state.status.installer_started = true,
                    Ok(Some(newer)) => {
                        state.status.installing = false;
                        state.status.error = Some(tr_args(
                            "repair-needs-update",
                            &[("version", newer.version.to_string().into())],
                        ));
                        state.status.available = Some(newer);
                        state.forced = true;
                    }
                    Err(e) => {
                        state.status.installing = false;
                        state.status.error =
                            Some(tr_args("repair-failed", &[("reason", e.message.into())]));
                    }
                });
            });
        }
    }
}

#[cfg(feature = "auto-update")]
pub mod net {
    //! Network side: read the signed release description, download and start
    //! the installer.

    use super::*;
    use crate::events::Failure;
    #[cfg(not(windows))]
    use crate::i18n::tr;

    const MAX_DESCRIPTION: u64 = 1024 * 1024;
    const MAX_DOWNLOAD: u64 = 500 * 1024 * 1024;

    fn agent() -> ureq::Agent {
        ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(120)))
            // GitHub Releases redirect; never follow one to plain HTTP.
            .https_only(true)
            .build()
            .into()
    }

    /// The text has the address, the cause does not.
    fn download_failed(url: &str, e: &ureq::Error) -> Failure {
        let message = format!("{url}: {e}");
        match e {
            ureq::Error::Io(source) => Failure::io("network", source, message),
            ureq::Error::StatusCode(_) => Failure::new("http-status", message),
            _ => Failure::new("network", message),
        }
    }

    fn download(url: &str, limit: u64) -> Result<Vec<u8>, Failure> {
        agent()
            .get(url)
            .header(
                "User-Agent",
                &format!("{}/{}", crate::APP_NAME, crate::VERSION),
            )
            .call()
            .map_err(|e| download_failed(url, &e))?
            .body_mut()
            .with_config()
            .limit(limit)
            .read_to_vec()
            .map_err(|e| download_failed(url, &e))
    }

    /// Reads and verifies the release description.
    fn release() -> Result<ReleaseInfo, Failure> {
        // A release build without the address does not build (scripts/build.rs).
        if UPDATE_URL.is_empty() {
            return Err(Failure::new(
                "no-address",
                "update_url is not set in Cargo.toml",
            ));
        }
        let json = download(&file_url(UPDATE_URL, "release.json"), MAX_DESCRIPTION)?;
        let signature = download(&file_url(UPDATE_URL, "release.json.sig"), MAX_DESCRIPTION)?;
        verify_signature(&json, &signature, &PUBLIC_KEYS)
            .map_err(|e| Failure::new("bad-signature", e))?;
        serde_json::from_slice(&json).map_err(|e| Failure::new("bad-description", e.to_string()))
    }

    /// `Ok(None)` when nothing newer.
    pub fn check() -> Result<Option<Available>, Failure> {
        evaluate(
            &release()?,
            crate::APP_NAME,
            crate::VERSION,
            UPDATE_URL,
            PACKAGE_OS_KIND,
            std::env::consts::ARCH,
        )
        .map_err(|e| Failure::new("bad-description", e))
    }

    /// SHA-256 of an installed file by the signed `release.json` of this
    /// version (spec platform/R15).
    pub fn installed_sha(path: &str) -> Result<Option<String>, Failure> {
        let url = crate::antivirus::release_json_url(UPDATE_URL, crate::VERSION)
            .ok_or_else(|| Failure::new("no-address", "update_url is not a GitHub release"))?;
        let json = download(&url, MAX_DESCRIPTION)?;
        let signature = download(&format!("{url}.sig"), MAX_DESCRIPTION)?;
        verify_signature(&json, &signature, &PUBLIC_KEYS)
            .map_err(|e| Failure::new("bad-signature", e))?;
        let info: ReleaseInfo = serde_json::from_slice(&json)
            .map_err(|e| Failure::new("bad-description", e.to_string()))?;
        Ok(info
            .installed_sha(PACKAGE_OS_KIND, std::env::consts::ARCH, path)
            .map(str::to_owned))
    }

    /// What the repair can install (SPEC.md §Automatická aktualizace,
    /// Přeinstalace stejné verze).
    pub fn repair_offer() -> Result<RepairOffer, Failure> {
        evaluate_repair(
            &release()?,
            crate::APP_NAME,
            crate::VERSION,
            UPDATE_URL,
            PACKAGE_OS_KIND,
            std::env::consts::ARCH,
        )
        .map_err(|e| Failure::new("repair-unavailable", e))
    }

    /// Downloads and verifies the installer, starts it silently. The caller
    /// then quits the app; the installer replaces it and starts it again.
    #[cfg(windows)]
    pub fn install(package: &Download) -> Result<(), Failure> {
        let path = fetch(package)?;
        std::process::Command::new(&path)
            .arg("/S")
            .spawn()
            .map_err(|e| {
                let message = tr_args(
                    "update-installer-failed",
                    &[("reason", e.to_string().into())],
                );
                Failure::io("installer-start", &e, message)
            })?;
        Ok(())
    }

    /// Downloads and verifies the package, replaces the program and starts
    /// the new version, which waits until this one quits (SPEC.md §Instalace
    /// na Linuxu a macOS). When it cannot start, the previous one is back.
    #[cfg(unix)]
    pub fn install(package: &Download) -> Result<(), Failure> {
        use crate::installation;
        let dir = installation::program_dir()
            .ok_or_else(|| Failure::new("not-supported", tr("update-not-supported")))?;
        let file = fetch(package)?;
        let replace_failed = |cause, reason: String| {
            let message = tr_args("update-replace-failed", &[("reason", reason.into())]);
            Failure::new(cause, message)
        };
        let exe = installation::replace(&dir, &file).map_err(|e| replace_failed("replace", e))?;
        let _ = std::fs::remove_file(&file);
        start(&dir, &exe).map_err(|e| {
            let reason = match installation::restore(&dir) {
                Ok(()) => e,
                Err(back) => format!("{e} (back: {back})"),
            };
            replace_failed("start", reason)
        })
    }

    #[cfg(target_os = "linux")]
    fn start(_dir: &std::path::Path, exe: &std::path::Path) -> Result<(), String> {
        std::process::Command::new(exe)
            .arg("--after-update")
            .spawn()
            .map(drop)
            .map_err(|e| format!("{}: {e}", exe.display()))
    }

    /// `-n`: this version still runs and the system would only activate it.
    #[cfg(target_os = "macos")]
    fn start(dir: &std::path::Path, _exe: &std::path::Path) -> Result<(), String> {
        let status = std::process::Command::new("open")
            .arg("-n")
            .arg(dir)
            .args(["--args", "--after-update"])
            .status()
            .map_err(|e| format!("open: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("open: {status}"))
        }
    }

    /// Downloads and verifies the package into a temporary file.
    fn fetch(package: &Download) -> Result<std::path::PathBuf, Failure> {
        let data = download(&package.url, package.size.min(MAX_DOWNLOAD))?;
        crate::events::info("update", "version-downloaded").send();
        verify_download(&data, package).map_err(|e| Failure::new("bad-package", e))?;
        crate::events::info("update", "version-verified").send();
        let dir = std::env::temp_dir().join(format!("{}-update", crate::APP_NAME));
        crate::paths::ensure_at(&dir).map_err(|e| Failure::new("write", e.to_string()))?;
        let path = dir.join(&package.name);
        std::fs::write(&path, data)
            .map_err(|e| Failure::io("write", &e, format!("{}: {e}", path.display())))?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SETUP: &str = "app-1.3.0-x86_64-windows-setup.exe";
    const SUM: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn package(os: &str, arch: &str, kind: &str, name: &str) -> Package {
        Package {
            os: os.into(),
            arch: arch.into(),
            kind: kind.into(),
            name: name.into(),
            path: format!("1.3.0/{name}"),
            size: 3,
            sha256: SUM.into(),
        }
    }

    fn info(app: &str, version: &str, packages: Vec<Package>) -> ReleaseInfo {
        ReleaseInfo {
            app: app.into(),
            version: version.into(),
            date: "2026-12-11".into(),
            packages,
            files: vec![],
            installed_files: vec![],
        }
    }

    #[test]
    fn installed_file_hash_is_found_by_the_package_of_this_platform() {
        let json = br#"{"app":"app","version":"1.0.0","date":"d",
            "packages":[{"os":"windows","arch":"x86_64","kind":"installer","name":"app-setup.exe","path":"app-setup.exe","size":1,"sha256":"00"},
                        {"os":"linux","arch":"x86_64","kind":"archive","name":"app.tar.xz","path":"app.tar.xz","size":1,"sha256":"00"}],
            "files":[],
            "installed_files":[{"package":"app-setup.exe","path":"vm/kernel","sha256":"aa"},
                               {"package":"app.tar.xz","path":"vm/kernel","sha256":"bb"}]}"#;
        let info: ReleaseInfo = serde_json::from_slice(json).unwrap();
        assert_eq!(
            info.installed_sha(("windows", "installer"), "x86_64", "vm/kernel"),
            Some("aa")
        );
        assert_eq!(
            info.installed_sha(("linux", "archive"), "x86_64", "vm/kernel"),
            Some("bb")
        );
        assert_eq!(
            info.installed_sha(("linux", "archive"), "x86_64", "vm/other"),
            None
        );
    }

    fn windows(info: &ReleaseInfo, current: &str) -> Result<Option<Available>, String> {
        evaluate(
            info,
            "app",
            current,
            "https://u/app/",
            ("windows", "installer"),
            "x86_64",
        )
    }

    fn repair(info: &ReleaseInfo, current: &str) -> Result<RepairOffer, String> {
        evaluate_repair(
            info,
            "app",
            current,
            "https://u/app/",
            ("windows", "installer"),
            "x86_64",
        )
    }

    #[test]
    fn repair_installs_the_same_version_or_offers_the_update() {
        let release = info(
            "app",
            "1.3.0",
            vec![package("windows", "x86_64", "installer", SETUP)],
        );
        match repair(&release, "1.3.0").unwrap() {
            RepairOffer::Same(p) => assert_eq!(p.url, format!("https://u/app/1.3.0/{SETUP}")),
            other => panic!("{other:?}"),
        }
        match repair(&release, "1.2.0").unwrap() {
            RepairOffer::Newer(a) => assert_eq!(a.version, Version::new(1, 3, 0)),
            other => panic!("{other:?}"),
        }
        // An older release, or none for this computer, cannot repair.
        assert!(repair(&release, "1.4.0").is_err());
        let other = info(
            "app",
            "1.3.0",
            vec![package(
                "linux",
                "x86_64",
                "archive",
                "app-1.3.0-x86_64-linux.tar.xz",
            )],
        );
        assert!(repair(&other, "1.3.0").is_err());
        assert!(repair(&info("jiná", "1.3.0", vec![]), "1.3.0").is_err());
    }

    #[test]
    fn newer_version_is_offered_with_package_for_this_platform() {
        let release = info(
            "app",
            "1.3.0",
            vec![
                package(
                    "linux",
                    "x86_64",
                    "archive",
                    "app-1.3.0-x86_64-linux.tar.xz",
                ),
                package(
                    "windows",
                    "aarch64",
                    "installer",
                    "app-1.3.0-aarch64-windows-setup.exe",
                ),
                package("windows", "x86_64", "installer", SETUP),
            ],
        );
        let found = windows(&release, "1.2.9").unwrap().unwrap();
        assert_eq!(found.version, Version::new(1, 3, 0));
        let p = found.package.unwrap();
        assert_eq!(p.name, SETUP);
        assert_eq!(p.url, format!("https://u/app/1.3.0/{SETUP}"));
    }

    #[test]
    fn same_or_older_version_is_ignored() {
        assert_eq!(windows(&info("app", "1.3.0", vec![]), "1.3.0"), Ok(None));
        assert_eq!(windows(&info("app", "1.2.0", vec![]), "1.3.0"), Ok(None));
        // semver, not string order
        assert!(
            windows(&info("app", "1.10.0", vec![]), "1.9.0")
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn release_without_package_for_this_platform_only_tells() {
        let release = info(
            "app",
            "1.3.0",
            vec![package("linux", "x86_64", "archive", "a.tar.xz")],
        );
        assert_eq!(windows(&release, "1.0.0").unwrap().unwrap().package, None);
    }

    #[test]
    fn other_app_or_bad_description_is_an_error() {
        assert!(windows(&info("other", "2.0.0", vec![]), "1.0.0").is_err());
        assert!(windows(&info("app", "nightly", vec![]), "1.0.0").is_err());
        for path in [
            "1.3.0/../x",
            "x/a.exe",
            "1.3.0/",
            "1.3.0/a/b",
            "1.3.0/..",
            "..",
            "1.2.0/a.exe",
            "https://e/a",
        ] {
            let mut p = package("windows", "x86_64", "installer", SETUP);
            p.path = path.into();
            assert!(
                windows(&info("app", "1.3.0", vec![p]), "1.0.0").is_err(),
                "{path}"
            );
        }
        let mut p = package("windows", "x86_64", "installer", SETUP);
        p.sha256 = "abc".into();
        assert!(windows(&info("app", "1.3.0", vec![p]), "1.0.0").is_err());
    }

    #[test]
    fn github_release_has_files_without_directory() {
        let mut p = package("windows", "x86_64", "installer", SETUP);
        p.path = SETUP.into();
        let offer = windows(&info("app", "1.3.0", vec![p]), "1.0.0")
            .unwrap()
            .unwrap();
        assert_eq!(offer.package.unwrap().url, format!("https://u/app/{SETUP}"));
    }

    #[test]
    fn download_is_checked_for_size_and_checksum() {
        let d = Download {
            name: SETUP.into(),
            url: "u".into(),
            size: 3,
            sha256: SUM.into(),
        };
        assert!(verify_download(b"abc", &d).is_ok());
        assert!(verify_download(b"abd", &d).is_err());
        assert!(verify_download(b"abcd", &d).is_err());
    }

    #[test]
    fn parses_public_key_and_rejects_garbage() {
        let key = rsa_public_key(include_str!("../tests/fixtures/release/test-key.pem")).unwrap();
        assert_eq!(key[0], 0x30); // RSAPublicKey is a SEQUENCE
        assert!(rsa_public_key("PLACEHOLDER").is_none());
        assert!(
            rsa_public_key("-----BEGIN PUBLIC KEY-----\n!!\n-----END PUBLIC KEY-----").is_none()
        );
        assert_eq!(base64_decode("YWJj").as_deref(), Some(&b"abc"[..]));
        assert_eq!(base64_decode("YWI=").as_deref(), Some(&b"ab"[..]));
        assert_eq!(base64_decode("YW=I"), None);
    }

    #[cfg(feature = "auto-update")]
    #[test]
    fn signature_made_by_openssl_is_verified() {
        // Made by tests/test_release.py's key: scripts/release.py signs with openssl.
        let json = include_bytes!("../tests/fixtures/release/release.json");
        let sig = include_bytes!("../tests/fixtures/release/release.json.sig");
        let key = include_str!("../tests/fixtures/release/test-key.pem");
        let other = include_str!("../tests/fixtures/release/other-key.pem");
        assert!(verify_signature(json, sig, &["PLACEHOLDER", key]).is_ok());
        assert!(verify_signature(json, sig, &[other]).is_err());
        let mut changed = json.to_vec();
        changed[10] ^= 1;
        assert!(verify_signature(&changed, sig, &[key]).is_err());
        let info: ReleaseInfo = serde_json::from_slice(json).unwrap();
        assert_eq!(info.app, "app");
    }
}
