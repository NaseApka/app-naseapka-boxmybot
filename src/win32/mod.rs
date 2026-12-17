//! Calls of Windows without a safe replacement in a library (SPEC.md §Volání
//! systému s `unsafe`).
#![allow(unsafe_code)]

pub mod isolated;

/// Writes of `--test` go to the console it was started from; the release
/// binary has none of its own (spec features/app/diagnostics.md).
///
/// Attaching can replace the standard handles, so a redirected output or error
/// (file, pipe) is put back.
#[cfg(feature = "vm")]
pub fn attach_parent_console() {
    use windows::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE,
        SetStdHandle,
    };
    // SAFETY: no pointers; the handles belong to this process for its whole
    // life. Failing to attach (no parent console) is fine.
    unsafe {
        let redirected = [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE].map(|which| {
            let handle = GetStdHandle(which).ok().filter(|h| !h.is_invalid());
            (which, handle)
        });
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        for (which, handle) in redirected {
            if let Some(handle) = handle {
                let _ = SetStdHandle(which, handle);
            }
        }
    }
}

/// Memory of the computer Windows can use.
#[cfg(feature = "vm")]
pub fn memory_bytes() -> Option<u64> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: the structure is writable for the call and knows its size.
    unsafe { GlobalMemoryStatusEx(&mut status) }.ok()?;
    Some(status.ullTotalPhys)
}

/// Time since the computer was started.
#[cfg(feature = "vm")]
pub fn uptime() -> std::time::Duration {
    // SAFETY: no arguments and no conditions.
    std::time::Duration::from_millis(unsafe {
        windows::Win32::System::SystemInformation::GetTickCount64()
    })
}

static ABORT_LOG: std::sync::OnceLock<fn(&str)> = std::sync::OnceLock::new();

pub fn log_aborts(write: fn(&str)) {
    use std::ffi::c_void;
    unsafe extern "C" {
        fn signal(sig: i32, handler: usize) -> usize;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn RtlCaptureStackBackTrace(
            skip: u32,
            count: u32,
            frames: *mut *mut c_void,
            hash: *mut u32,
        ) -> u16;
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }
    const SIGABRT: i32 = 22;
    extern "C" fn on_abort(_: i32) {
        let mut frames = [std::ptr::null_mut::<c_void>(); 48];
        // SAFETY: the buffer holds `frames.len()` pointers; a null name means this program.
        let (count, base) = unsafe {
            let count = RtlCaptureStackBackTrace(
                0,
                frames.len() as u32,
                frames.as_mut_ptr(),
                std::ptr::null_mut(),
            );
            (count as usize, GetModuleHandleW(std::ptr::null()) as usize)
        };
        let offsets: Vec<String> = frames[..count]
            .iter()
            .map(|&f| match (f as usize).checked_sub(base) {
                Some(offset) if offset < 0x1000_0000 => format!("{offset:#x}"),
                _ => format!("ext:{:#x}", f as usize),
            })
            .collect();
        if let Some(write) = ABORT_LOG.get() {
            write(&format!(
                "abort() in native code; offsets: {}",
                offsets.join(" ")
            ));
        }
    }
    let _ = ABORT_LOG.set(write);
    // SAFETY: installs a C handler for SIGABRT; the C runtime ends the process after it.
    unsafe {
        signal(SIGABRT, on_abort as extern "C" fn(i32) as usize);
    }
}

/// Lets a child process inherit `handle` and returns its value for the
/// command line: the pipe of DevTools of the built-in browser (spec
/// features/browser/page.md §Izolace, `--remote-debugging-io-pipes`).
#[cfg(feature = "mcp")]
pub fn inheritable(handle: &impl std::os::windows::io::AsRawHandle) -> std::io::Result<usize> {
    use windows::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, SetHandleInformation};
    let raw = handle.as_raw_handle();
    // SAFETY: the handle is open and owned by the caller for the call.
    unsafe { SetHandleInformation(HANDLE(raw), HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT) }
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(raw as usize)
}

/// Puts a started program into a job that ends it with all its helpers
/// when the returned handle is dropped (`browser/R5`).
#[cfg(feature = "mcp")]
pub fn end_with(child: &std::process::Child) -> std::io::Result<std::os::windows::io::OwnedHandle> {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::JobObjects::AssignProcessToJobObject;
    let job = isolated::job().map_err(|e| std::io::Error::other(e.to_string()))?;
    // SAFETY: both handles are open for the call.
    unsafe { AssignProcessToJobObject(HANDLE(job.as_raw_handle()), HANDLE(child.as_raw_handle())) }
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(job)
}
