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
    Quit,
    /// Remove what the app created outside its directories (uninstaller).
    UninstallCleanup {
        delete_data: bool,
        /// File for the reason of a failure, read by the uninstaller.
        report: Option<PathBuf>,
    },
    /// Unknown argument: print the message and exit with an error.
    Error(String),
}

/// `--background` and `--window` exist only with the icon on Windows
/// (SPEC.md §Běh na pozadí s ikonou).
const HAS_BACKGROUND: bool = cfg!(all(windows, feature = "tray"));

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
    }

    #[test]
    fn unknown_arg_is_error() {
        assert!(matches!(parse(["--nope"]), Action::Error(_)));
    }
}
