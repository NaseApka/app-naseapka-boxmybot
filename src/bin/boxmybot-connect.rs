//! Connector between an AI agent and the running app (SPEC.md §Místní MCP
//! server). The agent starts it as a local MCP server over stdio.

use std::io::BufReader;
use std::process::ExitCode;

use boxmybot::{cli, connect, events, i18n, paths};

fn main() -> ExitCode {
    // An app with its own log connects it here too: `events::connect(...)`
    // (SPEC.md §Hlášení událostí). The standard output belongs to the agent.

    // The connector does not read the app's settings.
    i18n::apply(None);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [arg] if arg == "--version" || arg == "-V" => {
            println!("{}", cli::version_line());
            Ok(())
        }
        [] => paths::dir(paths::Kind::Cache)
            .map_err(|e| e.to_string())
            .and_then(|dir| {
                connect::run(
                    &dir,
                    BufReader::new(std::io::stdin()),
                    std::io::stdout(),
                    connect::Mode::detect(),
                )
            }),
        [arg, ..] => {
            eprintln!(
                "{}",
                i18n::tr_args("cli-unknown-argument", &[("argument", arg.as_str().into())])
            );
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            events::error("connector", "run-failed")
                .detail(message)
                .send_printed();
            ExitCode::FAILURE
        }
    }
}
