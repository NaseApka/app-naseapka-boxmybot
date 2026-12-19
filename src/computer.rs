//! What the app needs to know about the computer it runs on.

const MB: u64 = 1024 * 1024;

/// Memory of the computer in MB, `None` when it cannot be found out. Systems
/// report a bit less than is installed, hence whole GB upwards.
pub fn memory_mb() -> Option<u64> {
    bytes().filter(|b| *b > 0).map(whole_gb)
}

/// When the computer was started, in Unix seconds.
#[cfg(feature = "vm")]
pub fn started_at() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/stat").ok()?;
        let line = text.lines().find_map(|l| l.strip_prefix("btime "))?;
        line.trim().parse().ok()
    }
    #[cfg(target_os = "macos")]
    {
        // `{ sec = 1797500000, usec = 0 } Thu Dec 17 …`
        let out = std::process::Command::new("/usr/sbin/sysctl")
            .args(["-n", "kern.boottime"])
            .output()
            .ok()?;
        let text = String::from_utf8(out.stdout).ok()?;
        let (_, rest) = text.split_once("sec = ")?;
        rest.split(',').next()?.trim().parse().ok()
    }
    #[cfg(windows)]
    {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?;
        Some((now.checked_sub(crate::win32::uptime())?).as_secs())
    }
}

/// Name and version of the system for a text for an AI (`ui/R11`). On Windows
/// and macOS a program says it: never call it while drawing the window.
pub fn system_name() -> String {
    let name = system_release().filter(|name| !name.is_empty());
    name.unwrap_or_else(|| std::env::consts::OS.to_owned())
}

/// `PRETTY_NAME` of `os-release`, e.g. "Ubuntu 26.04 LTS".
#[cfg(any(target_os = "linux", test))]
fn pretty_name(text: &str) -> Option<String> {
    let value = text.lines().find_map(|l| l.strip_prefix("PRETTY_NAME="))?;
    Some(value.trim().trim_matches(['"', '\'']).to_owned())
}

#[cfg(target_os = "linux")]
fn system_release() -> Option<String> {
    pretty_name(&std::fs::read_to_string("/etc/os-release").ok()?)
}

#[cfg(target_os = "macos")]
fn system_release() -> Option<String> {
    let out = std::process::Command::new("/usr/bin/sw_vers")
        .arg("-productVersion")
        .output()
        .ok()?;
    let version = String::from_utf8(out.stdout).ok()?;
    Some(format!("macOS {}", version.trim()))
}

#[cfg(windows)]
fn system_release() -> Option<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new("cmd")
        .args(["/C", "ver"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn system_release() -> Option<String> {
    None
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

    #[test]
    fn linux_is_named_with_its_version() {
        let text = "NAME=\"Ubuntu\"\nPRETTY_NAME=\"Ubuntu 26.04 LTS\"\nID=ubuntu\n";
        assert_eq!(pretty_name(text).as_deref(), Some("Ubuntu 26.04 LTS"));
        assert_eq!(pretty_name("ID=x"), None);
        assert!(!system_name().is_empty());
    }

    #[cfg(any(target_os = "linux", target_os = "macos", feature = "vm"))]
    #[test]
    fn this_computer_has_memory() {
        assert!(memory_mb().is_some_and(|mb| mb >= 1024));
    }
}
