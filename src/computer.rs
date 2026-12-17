//! What the app needs to know about the computer it runs on.

const MB: u64 = 1024 * 1024;

/// Memory of the computer in MB, `None` when it cannot be found out. Systems
/// report a bit less than is installed, hence whole GB upwards.
pub fn memory_mb() -> Option<u64> {
    bytes().filter(|b| *b > 0).map(whole_gb)
}

fn whole_gb(bytes: u64) -> u64 {
    bytes.div_ceil(1024 * MB) * 1024
}

#[cfg(target_os = "linux")]
fn bytes() -> Option<u64> {
    from_meminfo(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

#[cfg(any(target_os = "linux", test))]
fn from_meminfo(text: &str) -> Option<u64> {
    let line = text.lines().find_map(|l| l.strip_prefix("MemTotal:"))?;
    let kb: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kb * 1024)
}

#[cfg(target_os = "macos")]
fn bytes() -> Option<u64> {
    let out = std::process::Command::new("/usr/sbin/sysctl")
        .args(["-n", "hw.memsize"])
        .output()
        .ok()?;
    String::from_utf8(out.stdout).ok()?.trim().parse().ok()
}

#[cfg(all(windows, feature = "vm"))]
fn bytes() -> Option<u64> {
    crate::win32::memory_bytes()
}

#[cfg(not(any(target_os = "linux", target_os = "macos", all(windows, feature = "vm"))))]
fn bytes() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reported_memory_is_rounded_up_to_whole_gb() {
        let text = "MemTotal:        8047412 kB\nMemFree:          200000 kB\n";
        assert_eq!(from_meminfo(text).map(whole_gb), Some(8192));
        assert_eq!(whole_gb(16 * 1024 * MB), 16384);
        assert_eq!(from_meminfo("nonsense"), None);
    }

    #[cfg(any(target_os = "linux", target_os = "macos", feature = "vm"))]
    #[test]
    fn this_computer_has_memory() {
        assert!(memory_mb().is_some_and(|mb| mb >= 1024));
    }
}
