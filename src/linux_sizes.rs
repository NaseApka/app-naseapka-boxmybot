//! Sizes in Linux for people (spec sandbox/R13): the disks of Linux on the
//! computer, read from the files, and homes of projects as measured.

use std::path::PathBuf;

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

/// Where the disks of Linux are.
pub fn linux_data() -> Option<PathBuf> {
    crate::paths::dir(crate::paths::Kind::LocalData)
        .ok()
        .map(|dir| dir.join("linux"))
}

/// Bytes the disks of Linux take on the computer, without Linux; none
/// before the first start.
pub fn disk() -> Option<u64> {
    #[cfg(feature = "vm")]
    {
        let data = linux_data()?;
        let bytes = crate::vm_process::disks_usage(&data);
        (bytes > 0).then_some(bytes)
    }
    #[cfg(not(feature = "vm"))]
    None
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
