//! Linux in a virtual machine of Virtualization.framework (spec macos.md
//! §Virtuální počítač). The only place that calls it; everything else sees
//! sockets of the serial ports, as on Linux.
#![allow(unsafe_code)]

use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchRetained};
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2_foundation::{NSArray, NSError, NSFileHandle, NSString, NSURL};
use objc2_virtualization::{
    VZConsoleDeviceConfiguration, VZDiskImageStorageDeviceAttachment, VZEntropyDeviceConfiguration,
    VZFileHandleSerialPortAttachment, VZGenericPlatformConfiguration, VZLinuxBootLoader,
    VZSerialPortAttachment, VZStorageDeviceConfiguration, VZVirtioBlockDeviceConfiguration,
    VZVirtioConsoleDeviceConfiguration, VZVirtioConsolePortConfiguration,
    VZVirtioEntropyDeviceConfiguration, VZVirtualMachine, VZVirtualMachineConfiguration,
    VZVirtualMachineState,
};

/// How long starting and stopping may take.
const LIMIT: Duration = Duration::from_secs(30);

/// What the virtual machine is made of.
pub struct Setup {
    pub kernel: PathBuf,
    pub initramfs: PathBuf,
    pub command_line: String,
    pub image: PathBuf,
    /// Read-write raw disks: data and swap.
    pub disks: Vec<PathBuf>,
    pub memory_mb: u32,
    pub processors: usize,
    /// Where the console of Linux writes (port 0).
    pub console: OwnedFd,
    /// Ports 1 and further, both directions on one socket each.
    pub ports: Vec<OwnedFd>,
}

/// Objects of the framework are used only on the queue of the machine.
struct OnQueue<T>(T);
// SAFETY: the wrapped object is only touched inside blocks run on the serial
// queue the machine was created with, never from two threads at once.
unsafe impl<T> Send for OnQueue<T> {}

pub struct Vm {
    vm: OnQueue<Retained<VZVirtualMachine>>,
    queue: DispatchRetained<DispatchQueue>,
}

/// Whether this Mac can run virtual machines at all.
pub fn supported() -> bool {
    // SAFETY: a class method without arguments.
    unsafe { VZVirtualMachine::isSupported() }
}

fn error_text(e: &NSError) -> String {
    e.localizedDescription().to_string()
}

fn url(path: &Path) -> Retained<NSURL> {
    NSURL::fileURLWithPath(&NSString::from_str(&path.display().to_string()))
}

/// A file handle owning a copy of the descriptor.
fn handle(fd: &OwnedFd) -> Result<Retained<NSFileHandle>, String> {
    let copy = fd.try_clone().map_err(|e| e.to_string())?;
    let raw = std::os::fd::IntoRawFd::into_raw_fd(copy);
    Ok(NSFileHandle::initWithFileDescriptor_closeOnDealloc(
        NSFileHandle::alloc(),
        raw,
        true,
    ))
}

fn disk(path: &Path, read_only: bool) -> Result<Retained<VZStorageDeviceConfiguration>, String> {
    // SAFETY: plain initializers with valid arguments.
    unsafe {
        let attachment = VZDiskImageStorageDeviceAttachment::initWithURL_readOnly_error(
            VZDiskImageStorageDeviceAttachment::alloc(),
            &url(path),
            read_only,
        )
        .map_err(|e| format!("{}: {}", path.display(), error_text(&e)))?;
        let device = VZVirtioBlockDeviceConfiguration::initWithAttachment(
            VZVirtioBlockDeviceConfiguration::alloc(),
            &attachment,
        );
        Ok(Retained::into_super(device))
    }
}

fn serial(
    read: Option<&OwnedFd>,
    write: &OwnedFd,
) -> Result<Retained<VZSerialPortAttachment>, String> {
    let reading = read.map(handle).transpose()?;
    let writing = handle(write)?;
    // SAFETY: the handles stay alive as long as the attachment holds them.
    let attachment = unsafe {
        VZFileHandleSerialPortAttachment::initWithFileHandleForReading_fileHandleForWriting(
            VZFileHandleSerialPortAttachment::alloc(),
            reading.as_deref(),
            Some(&writing),
        )
    };
    Ok(Retained::into_super(attachment))
}

/// The configuration of the machine: only the kernel, disks, memory,
/// processors, one console device with ports and a source of randomness.
pub fn configuration(setup: &Setup) -> Result<Retained<VZVirtualMachineConfiguration>, String> {
    // SAFETY: setters of a configuration object owned here.
    unsafe {
        let boot =
            VZLinuxBootLoader::initWithKernelURL(VZLinuxBootLoader::alloc(), &url(&setup.kernel));
        boot.setInitialRamdiskURL(Some(&url(&setup.initramfs)));
        boot.setCommandLine(&NSString::from_str(&setup.command_line));

        let config = VZVirtualMachineConfiguration::new();
        config.setBootLoader(Some(&boot));
        config.setPlatform(&VZGenericPlatformConfiguration::new());
        config.setCPUCount(setup.processors);
        config.setMemorySize(u64::from(setup.memory_mb) << 20);

        let mut disks = vec![disk(&setup.image, true)?];
        for path in &setup.disks {
            disks.push(disk(path, false)?);
        }
        config.setStorageDevices(&NSArray::from_retained_slice(&disks));

        let console = VZVirtioConsoleDeviceConfiguration::new();
        let ports = console.ports();
        ports.setMaximumPortCount(setup.ports.len() as u32 + 1);
        let port0 = VZVirtioConsolePortConfiguration::new();
        port0.setIsConsole(true);
        let attachment = serial(None, &setup.console)?;
        port0.setAttachment(Some(&attachment));
        ports.setObject_atIndexedSubscript(Some(&port0), 0);
        for (i, fd) in setup.ports.iter().enumerate() {
            let port = VZVirtioConsolePortConfiguration::new();
            let attachment = serial(Some(fd), fd)?;
            port.setAttachment(Some(&attachment));
            ports.setObject_atIndexedSubscript(Some(&port), i + 1);
        }
        let console: Retained<VZConsoleDeviceConfiguration> = Retained::into_super(console);
        config.setConsoleDevices(&NSArray::from_retained_slice(&[console]));

        let entropy: Retained<VZEntropyDeviceConfiguration> =
            Retained::into_super(VZVirtioEntropyDeviceConfiguration::new());
        config.setEntropyDevices(&NSArray::from_retained_slice(&[entropy]));
        Ok(config)
    }
}

/// Refuses a configuration with anything that leads out of Linux: network,
/// vsock, shared folders, other ports, sound, screen, input, USB (spec
/// macos.md §Virtuální počítač, `sandbox/R7`, criterion 1).
pub fn check(config: &VZVirtualMachineConfiguration) -> Result<(), String> {
    if let Some(what) = refused_device(config) {
        return Err(format!("the virtual machine must not have a {what}"));
    }
    // SAFETY: validation of a finished configuration.
    unsafe { config.validateWithError() }.map_err(|e| error_text(&e))
}

/// The first device that leads out of Linux; `None` when there is none.
fn refused_device(config: &VZVirtualMachineConfiguration) -> Option<&'static str> {
    // SAFETY: getters of a configuration object.
    let found = unsafe {
        [
            ("network", config.networkDevices().count()),
            ("vsock", config.socketDevices().count()),
            ("shared folder", config.directorySharingDevices().count()),
            ("serial port", config.serialPorts().count()),
            ("sound", config.audioDevices().count()),
            ("screen", config.graphicsDevices().count()),
            ("keyboard", config.keyboards().count()),
            ("pointer", config.pointingDevices().count()),
            ("USB", config.usbControllers().count()),
            ("memory balloon", config.memoryBalloonDevices().count()),
            (
                "console device",
                config.consoleDevices().count().saturating_sub(1),
            ),
        ]
    };
    found.iter().find(|(_, n)| *n > 0).map(|(what, _)| *what)
}

/// A call of the machine with a completion handler.
type Work = fn(&VZVirtualMachine, &block2::DynBlock<dyn Fn(*mut NSError)>);

/// Runs `work` on the queue and waits for what its completion reports.
fn run(queue: &DispatchQueue, vm: &Retained<VZVirtualMachine>, work: Work) -> Result<(), String> {
    let (tell, told) = mpsc::channel::<Result<(), String>>();
    let vm = OnQueue(vm.clone());
    queue.exec_async(move || {
        let vm = vm;
        let tell = tell.clone();
        let done = RcBlock::new(move |error: *mut NSError| {
            // SAFETY: the framework gives a valid error or null.
            let result = match unsafe { error.as_ref() } {
                Some(e) => Err(error_text(e)),
                None => Ok(()),
            };
            let _ = tell.send(result);
        });
        work(&vm.0, &done);
    });
    told.recv_timeout(LIMIT)
        .map_err(|_| "the virtual machine does not answer".to_owned())?
}

impl Vm {
    pub fn start(setup: &Setup) -> Result<Self, String> {
        if !supported() {
            return Err("this Mac cannot run virtual machines".into());
        }
        let config = configuration(setup)?;
        check(&config)?;
        let queue = DispatchQueue::new("com.naseapka.boxmybot.linux", None);
        // SAFETY: the machine is created for and then used only on `queue`.
        let vm = unsafe {
            VZVirtualMachine::initWithConfiguration_queue(
                VZVirtualMachine::alloc(),
                &config,
                &queue,
            )
        };
        // SAFETY: called on the queue of the machine by `run`.
        run(&queue, &vm, |vm, done| unsafe {
            vm.startWithCompletionHandler(done)
        })?;
        Ok(Self {
            vm: OnQueue(vm),
            queue,
        })
    }

    fn state(&self) -> VZVirtualMachineState {
        let (tell, told) = mpsc::channel();
        let vm = OnQueue(self.vm.0.clone());
        self.queue.exec_sync(move || {
            let vm = &vm;
            // SAFETY: on the queue of the machine.
            let _ = tell.send(unsafe { vm.0.state() });
        });
        told.recv().unwrap_or(VZVirtualMachineState::Error)
    }

    pub fn ended(&self) -> bool {
        matches!(
            self.state(),
            VZVirtualMachineState::Stopped | VZVirtualMachineState::Error
        )
    }

    /// Ends Linux at once, like killing the emulator.
    pub fn kill(&self) {
        if self.ended() {
            return;
        }
        // SAFETY: called on the queue of the machine by `run`.
        let _ = run(&self.queue, &self.vm.0, |vm, done| unsafe {
            vm.stopWithCompletionHandler(done)
        });
    }
}

impl Drop for Vm {
    fn drop(&mut self) {
        self.kill();
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixStream;

    use objc2_virtualization::{
        VZDirectorySharingDeviceConfiguration, VZNetworkDeviceConfiguration,
        VZSocketDeviceConfiguration, VZVirtioFileSystemDeviceConfiguration,
        VZVirtioNetworkDeviceConfiguration, VZVirtioSocketDeviceConfiguration,
    };

    use super::*;

    fn setup(dir: &Path) -> Setup {
        let file = |name: &str| {
            let path = dir.join(name);
            std::fs::write(&path, [0u8; 4096]).unwrap();
            path
        };
        let fd = || OwnedFd::from(UnixStream::pair().unwrap().0);
        Setup {
            kernel: file("kernel"),
            initramfs: file("initramfs"),
            command_line: "console=hvc0".into(),
            image: file("linux.img"),
            disks: vec![file("data.img")],
            memory_mb: 512,
            processors: 1,
            console: fd(),
            ports: (0..31).map(|_| fd()).collect(),
        }
    }

    /// Criterion 1 of spec macos.md: a way out of Linux stops the start. The
    /// test is not signed for virtualization, so the framework's own
    /// validation is left to tests/linux.rs.
    #[test]
    fn network_vsock_and_shared_folder_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let config = configuration(&setup(dir.path())).unwrap();
        assert_eq!(refused_device(&config), None);
        // SAFETY: setters of configuration objects owned by the test.
        unsafe {
            let network: Retained<VZNetworkDeviceConfiguration> =
                Retained::into_super(VZVirtioNetworkDeviceConfiguration::new());
            config.setNetworkDevices(&NSArray::from_retained_slice(&[network]));
            assert_eq!(refused_device(&config), Some("network"));
            config.setNetworkDevices(&NSArray::new());

            let vsock: Retained<VZSocketDeviceConfiguration> =
                Retained::into_super(VZVirtioSocketDeviceConfiguration::new());
            config.setSocketDevices(&NSArray::from_retained_slice(&[vsock]));
            assert_eq!(refused_device(&config), Some("vsock"));
            config.setSocketDevices(&NSArray::new());

            let share = VZVirtioFileSystemDeviceConfiguration::initWithTag(
                VZVirtioFileSystemDeviceConfiguration::alloc(),
                &NSString::from_str("share"),
            );
            let share: Retained<VZDirectorySharingDeviceConfiguration> =
                Retained::into_super(share);
            config.setDirectorySharingDevices(&NSArray::from_retained_slice(&[share]));
            assert_eq!(refused_device(&config), Some("shared folder"));
        }
    }
}
