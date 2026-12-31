//! A program in an AppContainer without capabilities and in a job that ends it
//! together with the app (spec features/sandbox/linux.md §Emulátor). The
//! program gets only the handles and variables passed here.

use std::ffi::{OsStr, OsString, c_void};
use std::io::{PipeReader, PipeWriter};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::time::Duration;

use windows::Win32::Foundation::{
    HANDLE, HANDLE_FLAG_INHERIT, HLOCAL, LocalFree, SetHandleInformation, WAIT_OBJECT_0,
    WAIT_TIMEOUT,
};
use windows::Win32::Security::Authorization::ConvertStringSidToSidW;
use windows::Win32::Security::{
    GetTokenInformation, PSID, SECURITY_CAPABILITIES, SID_AND_ATTRIBUTES, TOKEN_QUERY,
    TokenIsAppContainer,
};
use windows::Win32::System::JobObjects::{
    CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
};
use windows::Win32::System::Threading::{
    CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DETACHED_PROCESS,
    DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess,
    InitializeProcThreadAttributeList, LPPROC_THREAD_ATTRIBUTE_LIST, OpenProcessToken,
    PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_JOB_LIST,
    PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, PROCESS_INFORMATION, ResumeThread,
    STARTF_USESTDHANDLES, STARTUPINFOEXW, UpdateProcThreadAttribute, WaitForSingleObject,
};
use windows::core::{HSTRING, PCWSTR, PWSTR};

type Result<T> = std::result::Result<T, String>;

/// SID of the capability `hypervisorPlatform` (DeriveCapabilitySidsFromName).
const HYPERVISOR_PLATFORM: &str = "S-1-15-3-1024-1350733694-1533467442-3402045280-1710179238-1008639688-2282869650-3611451526-669908847";
/// `SE_GROUP_ENABLED`.
const SE_GROUP_ENABLED_ATTRIBUTE: u32 = 4;

/// Says which step failed; the error of Windows includes its code.
fn step<T>(name: &str, result: windows::core::Result<T>) -> Result<T> {
    result.map_err(|e| format!("{name}: {e}"))
}

pub struct Program<'a> {
    /// Identifier of the AppContainer as text (`S-1-15-2-...`).
    pub container: &'a str,
    pub exe: &'a Path,
    /// The whole command line including the program.
    pub command: &'a str,
    pub folder: &'a Path,
    pub variables: &'a [(OsString, OsString)],
    /// Access to Windows Hypervisor Platform, only for the emulator with
    /// WHPX (spec features/sandbox/linux.md §Rychlá virtualizace ve Windows).
    pub hypervisor: bool,
}

/// A running program. Dropping it ends the program: it closes the job.
pub struct Isolated {
    process: OwnedHandle,
    pid: u32,
    job: OwnedHandle,
    /// Kept open, the program may wait for input.
    _input: PipeWriter,
}

impl Isolated {
    /// Returns the program and everything it prints.
    pub fn start(program: &Program) -> Result<(Self, PipeReader)> {
        let pipe = || std::io::pipe().map_err(|e| format!("pipe: {e}"));
        let (child_input, input) = pipe()?;
        let (output, child_output) = pipe()?;
        let handles = [raw(&child_input), raw(&child_output)];
        for handle in handles {
            // SAFETY: both handles are open for the whole function.
            let result =
                unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT) };
            step("SetHandleInformation", result)?;
        }
        let job = job()?;
        let jobs = [raw(&job)];
        let container = Sid::parse(program.container)?;
        // The capability `hypervisorPlatform` is the only grant WHPX needs
        // to open its device; without it WHvCreatePartition answers
        // E_ACCESSDENIED. No other capability is ever added.
        let hypervisor = if program.hypervisor {
            Some(Sid::parse(HYPERVISOR_PLATFORM)?)
        } else {
            None
        };
        let mut capabilities: Vec<SID_AND_ATTRIBUTES> = hypervisor
            .iter()
            .map(|sid| SID_AND_ATTRIBUTES {
                Sid: sid.0,
                Attributes: SE_GROUP_ENABLED_ATTRIBUTE,
            })
            .collect();
        // Windows refuses an empty list that is not null.
        let security = SECURITY_CAPABILITIES {
            AppContainerSid: container.0,
            Capabilities: if capabilities.is_empty() {
                std::ptr::null_mut()
            } else {
                capabilities.as_mut_ptr()
            },
            CapabilityCount: capabilities.len() as u32,
            Reserved: 0,
        };
        let security = [security];
        let mut attributes = Attributes::new(3)?;
        attributes.set(PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, &security)?;
        attributes.set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &handles)?;
        attributes.set(PROC_THREAD_ATTRIBUTE_JOB_LIST, &jobs)?;

        let mut startup = STARTUPINFOEXW::default();
        startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = handles[0];
        startup.StartupInfo.hStdOutput = handles[1];
        startup.StartupInfo.hStdError = handles[1];
        startup.lpAttributeList = attributes.list();

        let exe = wide(program.exe.as_os_str());
        let folder = wide(program.folder.as_os_str());
        let mut command = wide(OsStr::new(program.command));
        let variables = block(program.variables);
        let mut process = PROCESS_INFORMATION::default();
        // SAFETY: the strings end with zero, the variables with two; `command`
        // is writable. They and everything in the attributes outlive the call.
        let result = unsafe {
            CreateProcessW(
                PCWSTR(exe.as_ptr()),
                Some(PWSTR(command.as_mut_ptr())),
                None,
                None,
                true,
                EXTENDED_STARTUPINFO_PRESENT
                    | CREATE_UNICODE_ENVIRONMENT
                    | CREATE_SUSPENDED
                    | DETACHED_PROCESS,
                Some(variables.as_ptr().cast()),
                PCWSTR(folder.as_ptr()),
                &raw const startup.StartupInfo,
                &mut process,
            )
        };
        step("CreateProcessW", result)?;
        // SAFETY: the successful call gave us both handles.
        let (handle, thread) = unsafe {
            (
                OwnedHandle::from_raw_handle(process.hProcess.0),
                OwnedHandle::from_raw_handle(process.hThread.0),
            )
        };
        // From here on an error closes the job and so ends the program, which
        // has not run yet.
        let isolated = Self {
            process: handle,
            pid: process.dwProcessId,
            job,
            _input: input,
        };
        if !isolated.in_container()? {
            return Err("the program is not in the AppContainer".to_owned());
        }
        // SAFETY: the handle of the thread is open.
        if unsafe { ResumeThread(raw(&thread)) } == u32::MAX {
            let error = windows::core::Error::from_thread();
            return Err(format!("ResumeThread: {error}"));
        }
        Ok((isolated, output))
    }

    /// Ends the program and waits until Windows closes its files; without
    /// waiting they could not be deleted or opened again.
    pub fn end(self) -> Result<()> {
        // SAFETY: the job is open for the whole call.
        step("TerminateJobObject", unsafe {
            TerminateJobObject(raw(&self.job), 1)
        })?;
        match self.wait(Duration::from_secs(5))? {
            Some(_) => Ok(()),
            None => Err("the program has not ended within 5 s".to_owned()),
        }
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }

    fn in_container(&self) -> Result<bool> {
        let mut token = HANDLE::default();
        // SAFETY: the process is open, `token` receives a new handle.
        let opened = unsafe { OpenProcessToken(raw(&self.process), TOKEN_QUERY, &mut token) };
        step("OpenProcessToken", opened)?;
        // SAFETY: the successful call gave us the handle.
        let token = unsafe { OwnedHandle::from_raw_handle(token.0) };
        let mut value = 0_u32;
        let mut size = 0;
        // SAFETY: the value is a DWORD and its size is passed.
        let result = unsafe {
            GetTokenInformation(
                raw(&token),
                TokenIsAppContainer,
                Some((&raw mut value).cast()),
                size_of::<u32>() as u32,
                &mut size,
            )
        };
        step("GetTokenInformation", result)?;
        Ok(value != 0)
    }

    /// Exit code of the program, `None` when it still runs after `limit`.
    pub fn wait(&self, limit: Duration) -> Result<Option<u32>> {
        let limit = u32::try_from(limit.as_millis()).unwrap_or(u32::MAX - 1);
        // SAFETY: the process is open for the whole call.
        let state = unsafe { WaitForSingleObject(raw(&self.process), limit) };
        if state == WAIT_TIMEOUT {
            return Ok(None);
        }
        if state != WAIT_OBJECT_0 {
            let error = windows::core::Error::from_thread();
            return Err(format!("WaitForSingleObject: {error}"));
        }
        let mut code = 0;
        // SAFETY: as above.
        let result = unsafe { GetExitCodeProcess(raw(&self.process), &mut code) };
        step("GetExitCodeProcess", result)?;
        Ok(Some(code))
    }
}

fn raw(handle: &impl AsRawHandle) -> HANDLE {
    HANDLE(handle.as_raw_handle())
}

fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}

/// `name=value` ended by zero, one after another, and one more zero.
fn block(variables: &[(OsString, OsString)]) -> Vec<u16> {
    let mut block = Vec::new();
    for (name, value) in variables {
        block.extend(name.encode_wide());
        block.push(u16::from(b'='));
        block.extend(wide(value));
    }
    if block.is_empty() {
        block.push(0);
    }
    block.push(0);
    block
}

pub(crate) fn job() -> Result<OwnedHandle> {
    // SAFETY: no name and default security.
    let job = step("CreateJobObjectW", unsafe {
        CreateJobObjectW(None, PCWSTR::null())
    })?;
    // SAFETY: the successful call gave us the handle.
    let job = unsafe { OwnedHandle::from_raw_handle(job.0) };
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: the structure belongs to the class and its size is passed.
    let result = unsafe {
        SetInformationJobObject(
            raw(&job),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of_val(&limits) as u32,
        )
    };
    step("SetInformationJobObject", result)?;
    Ok(job)
}

struct Sid(PSID);

impl Sid {
    fn parse(text: &str) -> Result<Self> {
        let mut sid = PSID::default();
        // SAFETY: the string outlives the call, the result is freed in `drop`.
        let result = unsafe { ConvertStringSidToSidW(&HSTRING::from(text), &mut sid) };
        step("ConvertStringSidToSidW", result)?;
        Ok(Self(sid))
    }
}

impl Drop for Sid {
    fn drop(&mut self) {
        // SAFETY: ConvertStringSidToSidW documents LocalFree.
        unsafe { LocalFree(Some(HLOCAL(self.0.0))) };
    }
}

/// Extra parameters of CreateProcessW. Values are borrowed for as long as the
/// list lives, because Windows keeps pointers to them.
struct Attributes<'a> {
    /// `usize` keeps the buffer aligned.
    buffer: Vec<usize>,
    values: std::marker::PhantomData<&'a ()>,
}

impl<'a> Attributes<'a> {
    fn new(count: u32) -> Result<Self> {
        let mut size = 0;
        // SAFETY: only asks for the size; the error is expected.
        let _ = unsafe { InitializeProcThreadAttributeList(None, count, None, &mut size) };
        let mut buffer = vec![0_usize; size.div_ceil(size_of::<usize>())];
        let list = LPPROC_THREAD_ATTRIBUTE_LIST(buffer.as_mut_ptr().cast());
        // SAFETY: the buffer has the requested size.
        let result =
            unsafe { InitializeProcThreadAttributeList(Some(list), count, None, &mut size) };
        step("InitializeProcThreadAttributeList", result)?;
        Ok(Self {
            buffer,
            values: std::marker::PhantomData,
        })
    }

    fn list(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        LPPROC_THREAD_ATTRIBUTE_LIST(self.buffer.as_mut_ptr().cast())
    }

    fn set<T>(&mut self, attribute: u32, value: &'a [T]) -> Result<()> {
        let list = self.list();
        // SAFETY: the list is initialized and `'a` keeps the value alive.
        let result = unsafe {
            UpdateProcThreadAttribute(
                list,
                0,
                attribute as usize,
                Some(value.as_ptr().cast::<c_void>()),
                size_of_val(value),
                None,
                None,
            )
        };
        step("UpdateProcThreadAttribute", result)
    }
}

impl Drop for Attributes<'_> {
    fn drop(&mut self) {
        // SAFETY: initialized in `new`.
        unsafe { DeleteProcThreadAttributeList(self.list()) };
    }
}
