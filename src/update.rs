//! Automatic update (SPEC.md §Automatická aktualizace). The decision logic
//! (version comparison, asset selection, checksum) is plain and tested
//! without network; HTTP and starting the installer exist only with the
//! `auto-update` feature.

use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::i18n::{tr, tr_args};

/// Suffix of the Windows installer asset (SPEC.md §Instalátor pro Windows);
/// the app updates to the build for the same processor.
pub const INSTALLER_SUFFIX: &str = if cfg!(target_arch = "aarch64") {
    "-aarch64-windows-setup.exe"
} else {
    "-x86_64-windows-setup.exe"
};

/// How often the running app asks for a new release.
pub const CHECK_INTERVAL: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

/// Subset of the GitHub "latest release" response we use.
#[derive(Debug, Clone, Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub html_url: String,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
}

/// A newer release ready to be offered to the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Available {
    pub version: Version,
    pub page_url: String,
    /// Installer and its checksum file; `None` when the release has no
    /// Windows installer (then the app only links to the release page).
    pub installer: Option<InstallerAssets>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallerAssets {
    pub name: String,
    pub url: String,
    pub sha256_url: String,
}

/// What the window shows about updates.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateStatus {
    pub available: Option<Available>,
    pub installing: bool,
    /// Why the last installation failed.
    pub error: Option<String>,
    /// The installer runs and waits for the app to quit.
    pub installer_started: bool,
}

/// `owner/repo` from the `repository` URL in Cargo.toml.
pub fn github_repo(repository: &str) -> Option<String> {
    let rest = repository
        .trim()
        .trim_end_matches('/')
        .strip_prefix("https://github.com/")?;
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    let mut parts = rest.split('/');
    let (owner, repo) = (parts.next()?, parts.next()?);
    if owner.is_empty() || repo.is_empty() || parts.next().is_some() {
        return None;
    }
    Some(format!("{owner}/{repo}"))
}

pub fn latest_release_url(repo: &str) -> String {
    format!("https://api.github.com/repos/{repo}/releases/latest")
}

/// Version from a tag `v1.2.3` (or `1.2.3`).
pub fn tag_version(tag: &str) -> Option<Version> {
    Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()
}

/// Offer for `release` when it is newer than `current`; `None` otherwise or
/// when the tag is not a version.
pub fn evaluate(current: &str, release: &Release) -> Option<Available> {
    let current = Version::parse(current).ok()?;
    let version = tag_version(&release.tag_name)?;
    if version <= current {
        return None;
    }
    Some(Available {
        version,
        page_url: release.html_url.clone(),
        installer: installer_assets(release),
    })
}

fn installer_assets(release: &Release) -> Option<InstallerAssets> {
    let installer = release
        .assets
        .iter()
        .find(|a| a.name.ends_with(INSTALLER_SUFFIX))?;
    let sha_name = format!("{}.sha256", installer.name);
    let sha = release.assets.iter().find(|a| a.name == sha_name)?;
    Some(InstallerAssets {
        name: installer.name.clone(),
        url: installer.browser_download_url.clone(),
        sha256_url: sha.browser_download_url.clone(),
    })
}

/// Checks `data` against a `.sha256` file (`<hex>  <file>` or just `<hex>`).
pub fn verify_sha256(data: &[u8], sha_file: &str) -> Result<(), String> {
    let expected = sha_file
        .split_whitespace()
        .next()
        .ok_or_else(|| tr("update-checksum-empty"))?
        .to_ascii_lowercase();
    let actual = format!("{:x}", Sha256::digest(data));
    if expected == actual {
        Ok(())
    } else {
        Err(tr_args(
            "update-checksum-mismatch",
            &[("expected", expected.into()), ("actual", actual.into())],
        ))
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

    use super::{CHECK_INTERVAL, UpdateStatus, net};

    struct State {
        enabled: bool,
        status: UpdateStatus,
        on_change: Box<dyn Fn(UpdateStatus) + Send>,
    }

    impl State {
        /// A found version is hidden while the check is turned off.
        fn visible(&self) -> UpdateStatus {
            let mut status = self.status.clone();
            if !self.enabled {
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
                            Ok(found) => u.change(|state| state.status.available = found),
                            Err(e) => eprintln!("update check failed: {e}"),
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
            self.change(|state| state.enabled = enabled);
        }

        pub fn status(&self) -> UpdateStatus {
            self.0.lock().unwrap().visible()
        }

        /// Installs the offered version on a background thread.
        pub fn install(&self) {
            let status = self.status();
            let Some(installer) = status.available.and_then(|a| a.installer) else {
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
                let result = net::install(&installer);
                u.change(|state| match result {
                    Ok(()) => state.status.installer_started = true,
                    Err(e) => {
                        state.status.installing = false;
                        state.status.error =
                            Some(tr_args("update-failed", &[("reason", e.into())]));
                    }
                });
            });
        }
    }
}

#[cfg(feature = "auto-update")]
pub mod net {
    //! Network side: query GitHub, download and start the installer.

    use super::*;

    /// Repository from Cargo.toml; the build fails when it is missing.
    pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
    const _: () = assert!(
        !REPOSITORY.is_empty(),
        "auto-update needs `repository` in Cargo.toml"
    );

    const MAX_DOWNLOAD: u64 = 500 * 1024 * 1024;

    fn agent() -> ureq::Agent {
        ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(120)))
            .build()
            .into()
    }

    fn user_agent() -> String {
        format!("{}/{}", crate::APP_NAME, crate::VERSION)
    }

    /// Asks GitHub for the latest release; `Ok(None)` when nothing newer.
    pub fn check() -> Result<Option<Available>, String> {
        let repo = github_repo(REPOSITORY)
            .ok_or_else(|| format!("`repository` {REPOSITORY} is not a GitHub repo"))?;
        let release: Release = agent()
            .get(&latest_release_url(&repo))
            .header("User-Agent", &user_agent())
            .header("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| e.to_string())?
            .body_mut()
            .read_json()
            .map_err(|e| e.to_string())?;
        Ok(evaluate(crate::VERSION, &release))
    }

    fn download(url: &str) -> Result<Vec<u8>, String> {
        agent()
            .get(url)
            .header("User-Agent", &user_agent())
            .call()
            .map_err(|e| e.to_string())?
            .body_mut()
            .with_config()
            .limit(MAX_DOWNLOAD)
            .read_to_vec()
            .map_err(|e| e.to_string())
    }

    /// Downloads and verifies the installer, starts it silently. The caller
    /// then quits the app; the installer replaces it and starts it again.
    pub fn install(installer: &InstallerAssets) -> Result<(), String> {
        let data = download(&installer.url)?;
        let sha = String::from_utf8(download(&installer.sha256_url)?)
            .map_err(|_| tr("update-checksum-not-text"))?;
        verify_sha256(&data, &sha)?;
        let dir = std::env::temp_dir().join(format!("{}-update", crate::APP_NAME));
        crate::paths::ensure_at(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(&installer.name);
        std::fs::write(&path, data).map_err(|e| format!("{}: {e}", path.display()))?;
        std::process::Command::new(&path)
            .arg("/S")
            .spawn()
            .map_err(|e| {
                tr_args(
                    "update-installer-failed",
                    &[("reason", e.to_string().into())],
                )
            })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(name: &str) -> Asset {
        Asset {
            name: name.into(),
            browser_download_url: format!("https://dl/{name}"),
        }
    }

    fn release(tag: &str, assets: &[&str]) -> Release {
        Release {
            tag_name: tag.into(),
            html_url: "https://github.com/o/r/releases/tag/x".into(),
            assets: assets.iter().map(|a| asset(a)).collect(),
        }
    }

    #[test]
    fn parses_github_repo() {
        assert_eq!(
            github_repo("https://github.com/NaseApka/app/").as_deref(),
            Some("NaseApka/app")
        );
        assert_eq!(
            github_repo("https://github.com/o/r.git").as_deref(),
            Some("o/r")
        );
        assert_eq!(github_repo("https://gitlab.com/o/r"), None);
        assert_eq!(github_repo("https://github.com/o"), None);
        assert_eq!(github_repo(""), None);
    }

    #[test]
    fn newer_version_is_offered_with_installer() {
        let setup = &format!("app-1.3.0{INSTALLER_SUFFIX}");
        let sha = format!("{setup}.sha256");
        let found = evaluate("1.2.9", &release("v1.3.0", &["app.zip", setup, &sha])).unwrap();
        assert_eq!(found.version, Version::new(1, 3, 0));
        let inst = found.installer.unwrap();
        assert_eq!(&inst.name, setup);
        assert_eq!(inst.sha256_url, format!("https://dl/{sha}"));
    }

    #[test]
    fn same_or_older_or_invalid_is_ignored() {
        assert!(evaluate("1.3.0", &release("v1.3.0", &[])).is_none());
        assert!(evaluate("1.3.0", &release("v1.2.0", &[])).is_none());
        assert!(evaluate("1.3.0", &release("nightly", &[])).is_none());
        // semver, not string order
        assert!(evaluate("1.9.0", &release("v1.10.0", &[])).is_some());
    }

    #[test]
    fn installer_without_checksum_is_not_offered() {
        let found = evaluate(
            "1.0.0",
            &release("v2.0.0", &[&format!("a{INSTALLER_SUFFIX}")]),
        )
        .unwrap();
        assert_eq!(found.installer, None);
    }

    #[test]
    fn checksum_matches_and_mismatches() {
        let sum = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(verify_sha256(b"abc", &format!("{sum}  file.exe\n")).is_ok());
        assert!(verify_sha256(b"abc", &sum.to_uppercase()).is_ok());
        assert!(verify_sha256(b"abd", sum).is_err());
        assert!(verify_sha256(b"abc", "").is_err());
    }

    #[test]
    fn parses_github_response() {
        let json = r#"{"tag_name":"v0.2.0","html_url":"u","assets":[{"name":"n","browser_download_url":"d","size":1}],"other":1}"#;
        let r: Release = serde_yaml_ng::from_str(json).unwrap();
        assert_eq!(r.assets[0].name, "n");
    }
}
