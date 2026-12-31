//! Windows Hypervisor Platform (spec features/sandbox/linux.md §Rychlá
//! virtualizace ve Windows): whether it is turned on and usable, and whether
//! virtualization is turned on in the firmware. The DLL is loaded only for
//! the question, so the app runs on a Windows without it.

use windows::Win32::Foundation::FreeLibrary;
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::Win32::System::Threading::{IsProcessorFeaturePresent, PROCESSOR_FEATURE_ID};
use windows::core::{s, w};

/// `WHvCapabilityCodeHypervisorPresent`.
const HYPERVISOR_PRESENT: u32 = 0;
/// `PF_VIRT_FIRMWARE_ENABLED`.
const VIRT_FIRMWARE_ENABLED: u32 = 21;

type GetCapability = unsafe extern "system" fn(u32, *mut core::ffi::c_void, u32, *mut u32) -> i32;

/// The feature is turned on and a hypervisor answers. The feature first: a
/// hypervisor of VBS or Hyper-V answers also with the feature off, and WHPX
/// then does not work in the AppContainer (spec linux.md §Rychlá
/// virtualizace ve Windows).
pub fn available() -> bool {
    feature_enabled() && hypervisor_present()
}

/// `HypervisorPlatform` is installed: `Win32_OptionalFeature` with
/// `InstallState = 1`. Read by PowerShell, which needs no rights of an
/// administrator for it.
pub fn feature_enabled() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let output = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-CimInstance -ClassName Win32_OptionalFeature -Filter \"Name='HypervisorPlatform'\").InstallState",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    output.is_ok_and(|o| install_state_on(&String::from_utf8_lossy(&o.stdout)))
}

/// The answer of [`feature_enabled`]: `1` is installed.
pub fn install_state_on(text: &str) -> bool {
    text.trim() == "1"
}

fn hypervisor_present() -> bool {
    // SAFETY: a library of the system folder only; the procedure has the
    // documented signature of WHvGetCapability, the buffer is a BOOL of
    // this frame, and the library is freed after the call.
    unsafe {
        let Ok(library) =
            LoadLibraryExW(w!("WinHvPlatform.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
        else {
            return false;
        };
        let present = match GetProcAddress(library, s!("WHvGetCapability")) {
            Some(procedure) => {
                let call: GetCapability = std::mem::transmute(procedure);
                let mut value: i32 = 0;
                let mut written: u32 = 0;
                let result = call(
                    HYPERVISOR_PRESENT,
                    (&raw mut value).cast(),
                    size_of::<i32>() as u32,
                    &raw mut written,
                );
                result >= 0 && value != 0
            }
            None => false,
        };
        let _ = FreeLibrary(library);
        present
    }
}

/// Virtualization is turned on in the BIOS/UEFI of the computer.
pub fn firmware_enabled() -> bool {
    // SAFETY: no pointers.
    unsafe { IsProcessorFeaturePresent(PROCESSOR_FEATURE_ID(VIRT_FIRMWARE_ENABLED)) }.as_bool()
}

/// A hypervisor runs already (Hyper-V, VBS, memory integrity): CPUID leaf 1,
/// ECX bit 31. Windows then reports virtualization off in the firmware
/// although it is on (spec linux.md §Rychlá virtualizace ve Windows).
#[cfg(target_arch = "x86_64")]
pub fn hypervisor_running() -> bool {
    // SAFETY: CPUID leaf 1 exists on every x86_64 processor.
    let info = core::arch::x86_64::__cpuid(1);
    info.ecx & (1 << 31) != 0
}

/// Not x86_64: no CPUID; the advice about the firmware follows Windows.
#[cfg(not(target_arch = "x86_64"))]
pub fn hypervisor_running() -> bool {
    false
}
