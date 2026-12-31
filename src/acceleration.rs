//! The offer to make Linux faster in Windows (spec features/sandbox/linux.md
//! §Rychlá virtualizace ve Windows, `sandbox/R14`, `sandbox/R15`): what the
//! window says and offers, and turning Windows Hypervisor Platform on with
//! the rights of an administrator. The app never restarts the computer.

use std::sync::{Arc, Mutex};

/// What the window offers about the speed of Linux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Offer {
    /// Not Windows, or the feature is on.
    Nothing,
    /// The feature is off: Zrychlit.
    Enable,
    /// The user refused the question of UAC: the offer stays with a note,
    /// until the next try or the window closes (linux.md §Nabídka zapnutí).
    Refused,
    /// Virtualization is off in the firmware: the user turns it on there.
    FirmwareOff,
    /// Windows asks for the rights of an administrator now.
    Enabling,
    /// Turned on; used after the user restarts Windows.
    RestartNeeded,
    /// Turning it on failed: the reason, the app stays in TCG.
    Failed(String),
}

/// The result of `dism.exe` started with the rights of an administrator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enabled {
    /// 0 or 3010 (a restart is needed).
    Done,
    /// The user refused the question of UAC.
    Refused,
    /// Another exit code of dism.
    Failed(i32),
}

/// Exit code of dism or of the start through UAC.
pub fn enabled_of(code: i32) -> Enabled {
    match code {
        0 | 3010 => Enabled::Done,
        // ERROR_CANCELLED: the question of UAC was refused.
        1223 => Enabled::Refused,
        other => Enabled::Failed(other),
    }
}

/// The offer now: `firmware` says whether Windows reports virtualization on
/// in the firmware, `hypervisor` whether a hypervisor runs already,
/// `available` whether the feature answers. A running hypervisor (Hyper-V,
/// VBS) makes Windows report the firmware off although it is on, so the
/// advice about BIOS/UEFI is only for a computer without one (spec
/// linux.md §Rychlá virtualizace ve Windows).
pub fn offer(windows: bool, available: bool, firmware: bool, hypervisor: bool) -> Offer {
    if !windows || available {
        Offer::Nothing
    } else if !firmware && !hypervisor {
        Offer::FirmwareOff
    } else {
        Offer::Enable
    }
}

/// The offer of this computer.
pub fn current() -> Offer {
    #[cfg(windows)]
    {
        offer(
            true,
            crate::win32::whpx::available(),
            crate::win32::whpx::firmware_enabled(),
            crate::win32::whpx::hypervisor_running(),
        )
    }
    #[cfg(not(windows))]
    offer(false, false, false, false)
}

/// The text of the mode of Linux (`sandbox/R15`): `acceleration` is
/// `whpx`, `kvm`, `apple` or `tcg`.
/// `running` is false while Linux is off: it then tells how it will run
/// (U-149).
pub fn mode_text(acceleration: &str, running: bool) -> String {
    use crate::i18n::tr;
    match (acceleration == "tcg", running) {
        (true, true) => tr("acceleration-slow"),
        (false, true) => tr("acceleration-fast"),
        (true, false) => tr("acceleration-slow-off"),
        (false, false) => tr("acceleration-fast-off"),
    }
}

/// The reason when the feature is on in Windows and Linux still runs in
/// TCG: the start with WHPX failed (spec linux.md §Rychlá virtualizace ve
/// Windows). No offer is shown then.
pub fn unusable_text(acceleration: &str, offer: &Offer, windows: bool) -> Option<String> {
    (windows && acceleration == "tcg" && *offer == Offer::Nothing)
        .then(|| crate::i18n::tr("acceleration-unusable"))
}

/// The text of an offer, if it has one.
pub fn offer_text(offer: &Offer) -> Option<String> {
    use crate::i18n::{tr, tr_args};
    Some(match offer {
        Offer::Nothing => return None,
        Offer::Enable => tr("acceleration-offer"),
        Offer::Refused => tr("acceleration-refused"),
        Offer::FirmwareOff => tr("acceleration-firmware-off"),
        Offer::Enabling => tr("acceleration-enabling"),
        Offer::RestartNeeded => tr("acceleration-restart"),
        Offer::Failed(reason) => {
            tr_args("acceleration-failed", &[("reason", reason.clone().into())])
        }
    })
}

/// The offer of the window, changed by Zrychlit in another thread.
#[derive(Clone)]
pub struct Shared(Arc<Mutex<Offer>>);

impl Default for Shared {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(current())))
    }
}

impl Offer {
    /// Zrychlit is offered: the feature is off, or the user refused UAC.
    pub fn offers_enable(&self) -> bool {
        matches!(self, Offer::Enable | Offer::Refused)
    }
}

impl Shared {
    pub fn get(&self) -> Offer {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn set(&self, offer: Offer) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = offer;
    }

    /// Zrychlit: Windows asks for the rights of an administrator, then dism
    /// turns the feature on; `repaint` is called when it has ended.
    pub fn enable(&self, repaint: impl Fn() + Send + 'static) {
        self.set(Offer::Enabling);
        let shared = self.clone();
        std::thread::spawn(move || {
            let result = run_dism();
            let offer = match result.map(enabled_of) {
                Ok(Enabled::Done) => Offer::RestartNeeded,
                Ok(Enabled::Refused) => Offer::Refused,
                Ok(Enabled::Failed(code)) => Offer::Failed(format!("dism {code}")),
                Err(e) => Offer::Failed(e),
            };
            #[cfg(feature = "vm")]
            crate::logbook::event(crate::logbook::Component::Linux, "vm_acceleration_enable")
                .result(match &offer {
                    Offer::RestartNeeded => Ok(()),
                    Offer::Refused => Err("uac_denied"),
                    _ => Err("dism"),
                })
                .log();
            shared.set(offer);
            repaint();
        });
    }
}

/// `dism.exe /online /enable-feature /featurename:HypervisorPlatform /all
/// /norestart` with the question of UAC; its exit code.
#[cfg(windows)]
fn run_dism() -> Result<i32, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = "try { $p = Start-Process -FilePath dism.exe -ArgumentList '/online','/enable-feature','/featurename:HypervisorPlatform','/all','/norestart','/quiet' -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ErrorAction Stop; exit $p.ExitCode } catch { exit 1223 }";
    let status = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| format!("powershell: {e}"))?;
    status
        .code()
        .ok_or_else(|| "dism ended without a code".to_owned())
}

#[cfg(not(windows))]
fn run_dism() -> Result<i32, String> {
    Err("only in Windows".to_owned())
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_turned_on_feature_with_slow_linux_says_why() {
        // linux.md §Rychlá virtualizace ve Windows: feature on, Linux in TCG.
        let text = unusable_text("tcg", &Offer::Nothing, true).expect("a reason");
        assert!(text.contains("Hypervisor Platform"), "{text}");
        assert_eq!(unusable_text("whpx", &Offer::Nothing, true), None);
        assert_eq!(unusable_text("tcg", &Offer::Enable, true), None);
        assert_eq!(unusable_text("tcg", &Offer::Refused, true), None);
        assert_eq!(unusable_text("tcg", &Offer::Nothing, false), None);
    }

    use super::*;

    /// linux.md criteria 9, 10: the offer, a refused UAC changes nothing.
    #[test]
    fn offers_and_results() {
        assert_eq!(offer(false, false, true, false), Offer::Nothing);
        assert_eq!(offer(true, true, true, false), Offer::Nothing);
        assert_eq!(offer(true, false, true, false), Offer::Enable);
        assert_eq!(offer(true, false, false, false), Offer::FirmwareOff);
        assert_eq!(enabled_of(0), Enabled::Done);
        // Criterion 10: a refused UAC keeps the offer and says why.
        assert!(Offer::Refused.offers_enable());
        crate::i18n::apply(Some("cs"));
        assert_eq!(
            offer_text(&Offer::Refused).as_deref(),
            Some(crate::i18n::tr("acceleration-refused").as_str())
        );
        assert_eq!(enabled_of(3010), Enabled::Done);
        assert_eq!(enabled_of(1223), Enabled::Refused);
        assert_eq!(enabled_of(87), Enabled::Failed(87));
        assert_ne!(mode_text("tcg", true), mode_text("whpx", true));
        assert_eq!(mode_text("kvm", true), mode_text("apple", true));
        // Off, it tells how Linux will run, not that it runs (U-149).
        assert_ne!(mode_text("tcg", false), mode_text("tcg", true));
        assert_ne!(mode_text("tcg", false), mode_text("kvm", false));
    }

    /// linux.md criterion 12: with a running hypervisor and the feature off
    /// the window offers Zrychlit, not the advice about BIOS/UEFI.
    #[test]
    fn a_running_hypervisor_is_no_firmware_off() {
        assert_eq!(offer(true, false, false, true), Offer::Enable);
        assert_eq!(offer(true, true, false, true), Offer::Nothing);
    }
}
