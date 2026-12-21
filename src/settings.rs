//! User settings stored in the config directory (SPEC.md §Uživatelská data
//! a nastavení). Missing file means defaults; a broken file is an error.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::i18n::{tr, tr_args};
use crate::paths::{self, Kind};

const FILE: &str = "settings.yaml";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// Background check for new versions (SPEC.md §Automatická aktualizace).
    pub update_check: bool,
    /// The one-time notice "still running in the tray" was shown.
    pub tray_hint_shown: bool,
    /// The only folder whose subfolders are projects; `None` before setup.
    pub root_dir: Option<PathBuf>,
    /// Memory of Linux; applies from its next start (`platform/R8`).
    pub vm_memory_mb: VmMemory,
    pub theme: Theme,
    /// Language code; `None` follows the system (SPEC.md §Překlady).
    pub language: Option<String>,
    /// How much the window shows (`ui/R12`); changes no data.
    pub ui_mode: UiMode,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UiMode {
    #[default]
    Beginner,
    Advanced,
}

impl UiMode {
    pub const ALL: [UiMode; 2] = [UiMode::Beginner, UiMode::Advanced];

    pub fn label(self) -> String {
        match self {
            UiMode::Beginner => tr("ui-mode-beginner"),
            UiMode::Advanced => tr("ui-mode-advanced"),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::System, Theme::Light, Theme::Dark];

    pub fn label(self) -> String {
        match self {
            Theme::System => tr("theme-system"),
            Theme::Light => tr("theme-light"),
            Theme::Dark => tr("theme-dark"),
        }
    }
}

/// One of the offered memory sizes in MB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct VmMemory(u32);

impl VmMemory {
    pub const ALL: [Self; 4] = [Self(512), Self(1024), Self(2048), Self(4096)];

    pub fn mb(self) -> u32 {
        self.0
    }

    /// Sizes offered on a computer with `total_mb`: at most half of it. The
    /// smallest is always there; all of them when the memory is not known.
    pub fn offered(total_mb: Option<u64>) -> impl Iterator<Item = Self> {
        Self::ALL.into_iter().filter(move |m| {
            *m == Self::default() || total_mb.is_none_or(|total| u64::from(m.0) * 2 <= total)
        })
    }

    /// This size, or the largest offered one when the computer has less
    /// memory, e.g. with settings restored from another computer.
    pub fn within(self, total_mb: Option<u64>) -> Self {
        Self::offered(total_mb)
            .filter(|m| m.0 <= self.0)
            .last()
            .unwrap_or_default()
    }
}

impl Default for VmMemory {
    fn default() -> Self {
        Self::ALL[0]
    }
}

impl TryFrom<u32> for VmMemory {
    type Error = String;
    fn try_from(mb: u32) -> Result<Self, String> {
        Self::ALL
            .into_iter()
            .find(|m| m.0 == mb)
            .ok_or_else(|| format!("vm_memory_mb must be 512, 1024, 2048 or 4096, not {mb}"))
    }
}

impl From<VmMemory> for u32 {
    fn from(value: VmMemory) -> Self {
        value.0
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            update_check: true,
            tray_hint_shown: false,
            root_dir: None,
            vm_memory_mb: VmMemory::default(),
            theme: Theme::default(),
            language: None,
            ui_mode: UiMode::default(),
        }
    }
}

pub fn file_path() -> Result<PathBuf, String> {
    paths::dir(Kind::Config)
        .map(|dir| dir.join(FILE))
        .map_err(|e| e.to_string())
}

/// Loads settings from the user's config directory.
pub fn load() -> Result<Settings, String> {
    load_from(&file_path()?)
}

/// Saves settings, creating the config directory on first write.
pub fn save(settings: &Settings) -> Result<(), String> {
    paths::ensure(Kind::Config).map_err(|e| e.to_string())?;
    save_to(&file_path()?, settings)
}

pub fn load_from(path: &Path) -> Result<Settings, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_yaml_ng::from_str(&text).map_err(|e| {
            tr_args(
                "settings-invalid",
                &[
                    ("path", path.display().to_string().into()),
                    ("reason", e.to_string().into()),
                ],
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(e) => Err(tr_args(
            "settings-read-failed",
            &[
                ("path", path.display().to_string().into()),
                ("reason", e.to_string().into()),
            ],
        )),
    }
}

pub fn save_to(path: &Path, settings: &Settings) -> Result<(), String> {
    let text = serde_yaml_ng::to_string(settings).map_err(|e| e.to_string())?;
    crate::store::write_atomic(path, text.as_bytes()).map_err(|e| {
        tr_args(
            "settings-write-failed",
            &[
                ("path", path.display().to_string().into()),
                ("reason", e.to_string().into()),
            ],
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("settings-{name}-{}.yaml", std::process::id()))
    }

    #[test]
    fn missing_file_gives_defaults() {
        assert_eq!(load_from(&temp("missing")).unwrap(), Settings::default());
    }

    #[test]
    fn round_trip() {
        let path = temp("round");
        let s = Settings {
            update_check: false,
            tray_hint_shown: true,
            root_dir: Some(PathBuf::from("projekty")),
            vm_memory_mb: VmMemory(2048),
            theme: Theme::Dark,
            language: Some("cs".into()),
            ui_mode: UiMode::Advanced,
        };
        save_to(&path, &s).unwrap();
        assert_eq!(load_from(&path).unwrap(), s);
        std::fs::remove_file(path).unwrap();
    }

    /// Spec ui.md criterion 17: the chosen language switches the window and
    /// the tray menu at once, lasts a new start, and „by the system“ returns
    /// the system language.
    #[test]
    fn chosen_language_applies_at_once_and_lasts() {
        use crate::i18n::{apply, tr};
        use crate::tray::MenuCommand;
        let path = temp("language");
        let chosen = Settings {
            language: Some("de".into()),
            ..Settings::default()
        };
        save_to(&path, &chosen).unwrap();
        apply(chosen.language.as_deref());
        let german = (tr("settings-language"), MenuCommand::Open.label());
        assert_eq!(german.1, "Öffnen");
        // The About window reads the entries in the current language.
        let entry = &crate::changelog::entries()[0];
        let news = || entry.title.get(crate::i18n::current()).to_owned();
        let german_news = news();
        assert_eq!(german_news, entry.title.get("de"));
        assert_ne!(german_news, entry.title.get("cs"));
        // A new start reads the same choice.
        let loaded = load_from(&path).unwrap();
        assert_eq!(loaded.language.as_deref(), Some("de"));
        apply(Some("cs"));
        assert_eq!(MenuCommand::Open.label(), "Otevřít");
        assert_eq!(news(), entry.title.get("cs"));
        apply(loaded.language.as_deref());
        assert_eq!((tr("settings-language"), MenuCommand::Open.label()), german);
        // „By the system“ follows the system; here it is whatever the
        // machine has, so compare with an explicit choice of it.
        apply(None);
        let system = sys_locale::get_locale().unwrap_or_default();
        let code = system
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_owned();
        let by_system = tr("settings-language");
        apply(Some(&code));
        assert_eq!(tr("settings-language"), by_system);
        apply(Some("cs"));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn older_file_keeps_values_and_gets_defaults() {
        let path = temp("older");
        std::fs::write(&path, "update_check: false\n").unwrap();
        let s = load_from(&path).unwrap();
        assert!(!s.update_check && s.root_dir.is_none());
        assert_eq!(s.vm_memory_mb.mb(), 512);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn memory_is_limited_to_offered_sizes_and_half_of_the_computer() {
        let path = temp("memory");
        std::fs::write(&path, "vm_memory_mb: 700\n").unwrap();
        assert!(load_from(&path).is_err());
        std::fs::remove_file(path).unwrap();
        let offered: Vec<u32> = VmMemory::offered(Some(7_900)).map(VmMemory::mb).collect();
        assert_eq!(offered, [512, 1024, 2048]);
        assert_eq!(VmMemory::offered(None).count(), 4);
        assert_eq!(VmMemory::offered(Some(256)).count(), 1);
        assert_eq!(VmMemory(4096).within(Some(7_900)), VmMemory(2048));
        assert_eq!(VmMemory(1024).within(Some(7_900)), VmMemory(1024));
    }

    #[test]
    fn unknown_key_is_error() {
        let path = temp("bad");
        std::fs::write(&path, "nonsense: 1\n").unwrap();
        assert!(load_from(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }
}
