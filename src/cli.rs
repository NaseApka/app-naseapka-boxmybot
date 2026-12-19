//! Command-line handling done before any window is opened.

use std::path::PathBuf;

use crate::i18n::{tr, tr_args};

/// What `main` should do for the given arguments (without the program name).
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    /// Print the version line and exit.
    Version,
    /// Open the window (with the icon: start the core and open the window).
    Run,
    /// Start only the core process, without a window.
    Background,
    /// Internal: the core starts the window process with this.
    Window,
    /// Ask the running core to quit and wait for it (installer, uninstaller).
    /// Exits with [`QUIT_STOPPED`] when a core was running.
    Quit,
    /// Remove what the app created outside its directories (uninstaller).
    UninstallCleanup {
        delete_data: bool,
        /// File for the reason of a failure, read by the uninstaller.
        report: Option<PathBuf>,
    },
    /// Put the app into the app list (Linux install script).
    Register,
    /// The update replaced the program: tidy up and start like `Run`.
    AfterUpdate,
    /// Uninstall from the window on Linux and macOS: stop the app, clean up,
    /// remove the program and, when chosen, the data.
    Uninstall { delete_data: bool },
    /// Diagnostics in the console (spec features/app/diagnostics.md).
    Test,
    /// Unknown argument: print the message and exit with an error.
    Error(String),
}

/// First start after an installation for a separate account (`ui/R11`).
pub const SEPARATE_ACCOUNT: &str = "--separate-account";

/// `--background` and `--window` exist only with the core process
/// (SPEC.md §Běh na pozadí s ikonou).
/// Exit code of `--quit` when it stopped a running core (SPEC.md §Instalátor
/// pro Windows).
pub const QUIT_STOPPED: u8 = 10;

const HAS_BACKGROUND: bool = cfg!(core_process);

pub fn no_background() -> String {
    tr("cli-no-background")
}

pub fn parse<I, S>(args: I) -> Action
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut action = Action::Run;
    let (mut delete, mut report_to) = (false, None);
    for arg in args {
        match arg.as_ref() {
            "--version" | "-V" => action = Action::Version,
            "--background" | "--window" if !HAS_BACKGROUND => {
                return Action::Error(no_background());
            }
            "--background" => action = Action::Background,
            "--window" => action = Action::Window,
            "--quit" => action = Action::Quit,
            "--test" if HAS_BACKGROUND => action = Action::Test,
            "--register" if cfg!(target_os = "linux") => action = Action::Register,
            "--after-update" => action = Action::AfterUpdate,
            "--uninstall" if cfg!(unix) => action = Action::Uninstall { delete_data: false },
            "--uninstall-cleanup" => {
                action = Action::UninstallCleanup {
                    delete_data: false,
                    report: None,
                }
            }
            "--delete-data" => delete = true,
            arg if arg.starts_with("--report=") => {
                report_to = Some(PathBuf::from(&arg["--report=".len()..]));
            }
            other => {
                return Action::Error(tr_args(
                    "cli-unknown-argument",
                    &[("argument", other.into())],
                ));
            }
        }
    }
    match &mut action {
        Action::UninstallCleanup {
            delete_data,
            report,
        } => (*delete_data, *report) = (delete, report_to),
        Action::Uninstall { delete_data } if report_to.is_none() => *delete_data = delete,
        _ if delete || report_to.is_some() => {
            return Action::Error(tr("cli-cleanup-only"));
        }
        _ => {}
    }
    action
}

/// The line printed by `--version`.
pub fn version_line() -> String {
    format!("{} {}", crate::APP_NAME, crate::VERSION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_args_runs() {
        assert_eq!(parse(Vec::<String>::new()), Action::Run);
    }

    #[test]
    fn test_flag_runs_diagnostics() {
        let expected = if HAS_BACKGROUND {
            Action::Test
        } else {
            Action::Error(String::new())
        };
        match (parse(["--test"]), expected) {
            (Action::Error(_), Action::Error(_)) => {}
            (got, expected) => assert_eq!(got, expected),
        }
    }

    #[test]
    fn version_flag() {
        assert_eq!(parse(["--version"]), Action::Version);
        assert_eq!(parse(["-V"]), Action::Version);
    }

    #[test]
    fn background_arguments_need_the_core() {
        for (arg, action) in [
            ("--background", Action::Background),
            ("--window", Action::Window),
        ] {
            if HAS_BACKGROUND {
                assert_eq!(parse([arg]), action);
            } else {
                assert_eq!(parse([arg]), Action::Error(no_background()));
            }
        }
    }

    #[test]
    fn uninstall_cleanup_with_options() {
        assert_eq!(parse(["--quit"]), Action::Quit);
        assert_eq!(
            parse(["--uninstall-cleanup"]),
            Action::UninstallCleanup {
                delete_data: false,
                report: None
            }
        );
        assert_eq!(
            parse([
                "--uninstall-cleanup",
                "--delete-data",
                "--report=C:\\a b\\r.txt"
            ]),
            Action::UninstallCleanup {
                delete_data: true,
                report: Some("C:\\a b\\r.txt".into())
            }
        );
        // Never delete anything on a mistyped command.
        assert!(matches!(parse(["--delete-data"]), Action::Error(_)));
        assert!(matches!(
            parse(["--after-update", "--delete-data"]),
            Action::Error(_)
        ));
    }

    #[test]
    fn uninstall_from_the_window_only_outside_windows() {
        let parsed = parse(["--uninstall", "--delete-data"]);
        if cfg!(unix) {
            assert_eq!(parsed, Action::Uninstall { delete_data: true });
            assert!(matches!(
                parse(["--uninstall", "--report=x"]),
                Action::Error(_)
            ));
        } else {
            assert!(matches!(parsed, Action::Error(_)));
        }
        assert_eq!(parse(["--after-update"]), Action::AfterUpdate);
        let register = parse(["--register"]);
        assert_eq!(register == Action::Register, cfg!(target_os = "linux"));
    }

    #[test]
    fn unknown_arg_is_error() {
        assert!(matches!(parse(["--nope"]), Action::Error(_)));
    }
}
