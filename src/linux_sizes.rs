//! Sizes of homes in Linux and of its data disk (spec sandbox/R13): the
//! core finds them out, the window shows them.

use std::path::{Path, PathBuf};

/// Sizes of homes and of the data disk, kept in `sizes.json` beside the
/// disk for the window; the last values stay after Linux turns off.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sizes {
    /// When it was found out (seconds since 1970).
    pub at: u64,
    /// Bytes of the home of each Linux user.
    pub homes: std::collections::BTreeMap<String, u64>,
    /// Bytes `data.qcow2` takes on the computer.
    pub disk: u64,
}

impl Sizes {
    pub fn path(data: &Path) -> PathBuf {
        data.join("sizes.json")
    }

    /// The last saved sizes; none before the first measurement.
    pub fn load(data: &Path) -> Option<Self> {
        let text = std::fs::read(Self::path(data)).ok()?;
        serde_json::from_slice(&text).ok()
    }
}

/// Size for people: `1,4 GB`, `350 MB`.
pub fn text(bytes: u64) -> String {
    const MB: u64 = 1 << 20;
    const GB: u64 = 1 << 30;
    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64).replace('.', ",")
    } else {
        format!("{} MB", bytes.div_ceil(MB))
    }
}

/// Where the core keeps the sizes.
pub fn linux_data() -> Option<PathBuf> {
    crate::paths::dir(crate::paths::Kind::LocalData)
        .ok()
        .map(|dir| dir.join("linux"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn sizes_read_well() {
        assert_eq!(super::text(1_536 << 20), "1,5 GB");
        assert_eq!(super::text(300 << 20), "300 MB");
        assert_eq!(super::text(1), "1 MB");
    }
}
