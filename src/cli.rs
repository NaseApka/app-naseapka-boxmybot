//! Command-line handling done before any window is opened.

/// What `main` should do for the given arguments (without the program name).
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    /// Print the version line and exit.
    Version,
    /// Open the window.
    Run,
    /// Unknown argument: print the message and exit with an error.
    Error(String),
}

pub fn parse<I, S>(args: I) -> Action
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut action = Action::Run;
    for arg in args {
        match arg.as_ref() {
            "--version" | "-V" => action = Action::Version,
            other => return Action::Error(format!("neznámý argument: {other}")),
        }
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
    fn unknown_arg_is_error() {
        assert!(matches!(parse(["--nope"]), Action::Error(_)));
    }
}
