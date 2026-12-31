//! Guide for connecting agents (spec features/mcp/connection.md §Návod
//! v okně): the extension for Claude, the copy of the connector for Codex and
//! the text of its settings. The app only reads the settings of Codex, the
//! user changes them (`mcp/R2`); what an agent may do outside the app it
//! neither sets nor recommends (`mcp/R20`).

use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::agents::AgentClient;

/// Name of the server in both agents.
pub const SERVER_NAME: &str = "boxmybot";
pub const EXTENSION_FILE: &str = "boxmybot.mcpb";
/// The connector waits for the core to start; the default of Codex is 10 s.
const STARTUP_TIMEOUT_SECS: i64 = 30;
const TOOL_TIMEOUT_SECS: i64 = 240;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Agent {
    Claude,
    Codex,
}

impl Agent {
    pub const ALL: [Self; 2] = [Self::Claude, Self::Codex];

    /// As in the list of agents (`AgentClient::display_name`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Codex => "ChatGPT/Codex",
        }
    }
}

/// The file with the settings of Codex, inside the home directory.
pub fn codex_file(home: &Path) -> PathBuf {
    home.join(".codex").join("config.toml")
}

/// What the settings of Codex hold of the app, read only (`mcp/R2`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodexState {
    /// No file, or no table of the app in it: the block to add at the end.
    Missing,
    /// The table has the right connector and time limits.
    Configured,
    /// The table of the app as it is, and its keys that differ.
    Differs { table: String, keys: Vec<String> },
    /// Not valid TOML; the line of the error, from 1.
    Invalid { line: usize },
    /// The file cannot be read at all.
    Unreadable(String),
}

/// The block of the app and the state of the file; the block goes only to
/// the clipboard, never to the disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodexSetup {
    pub block: String,
    pub state: CodexState,
}

/// Reads the settings of Codex and compares them with the block of the app.
pub fn codex_setup(home: &Path, connector: &Path) -> CodexSetup {
    let block = codex_block(connector);
    let state = match std::fs::read_to_string(codex_file(home)) {
        Ok(text) => codex_state(text.trim_start_matches('\u{feff}'), connector),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => CodexState::Missing,
        Err(e) => CodexState::Unreadable(e.to_string()),
    };
    CodexSetup { block, state }
}

/// Only the table `[mcp_servers.<name>]`: what an agent may do on its own
/// is not in it (`mcp/R20`).
pub fn codex_block(connector: &Path) -> String {
    let mut table = toml_edit::Table::new();
    table.insert(
        "command",
        toml_edit::value(connector.to_string_lossy().into_owned()),
    );
    table.insert(
        "startup_timeout_sec",
        toml_edit::value(STARTUP_TIMEOUT_SECS),
    );
    table.insert("tool_timeout_sec", toml_edit::value(TOOL_TIMEOUT_SECS));
    let mut servers = toml_edit::Table::new();
    servers.set_implicit(true);
    servers.insert(SERVER_NAME, toml_edit::Item::Table(table));
    let mut doc = toml_edit::DocumentMut::new();
    doc.insert("mcp_servers", toml_edit::Item::Table(servers));
    doc.to_string()
}

fn codex_state(text: &str, connector: &Path) -> CodexState {
    let doc: toml_edit::DocumentMut = match text.parse() {
        Ok(doc) => doc,
        Err(e) => {
            let at = e.span().map_or(0, |s| s.start).min(text.len());
            let line = text.as_bytes()[..at]
                .iter()
                .filter(|b| **b == b'\n')
                .count()
                + 1;
            return CodexState::Invalid { line };
        }
    };
    let Some(table) = doc
        .get("mcp_servers")
        .and_then(|s| s.get(SERVER_NAME))
        .and_then(|t| t.as_table_like())
    else {
        return CodexState::Missing;
    };
    let wanted = connector.to_string_lossy();
    let mut keys = Vec::new();
    if table.get("command").and_then(|v| v.as_str()) != Some(&*wanted) {
        keys.push("command".to_owned());
    }
    for (key, value) in [
        ("startup_timeout_sec", STARTUP_TIMEOUT_SECS),
        ("tool_timeout_sec", TOOL_TIMEOUT_SECS),
    ] {
        if table.get(key).and_then(|v| v.as_integer()) != Some(value) {
            keys.push(key.to_owned());
        }
    }
    if keys.is_empty() {
        return CodexState::Configured;
    }
    // The table alone, as the user has it.
    let mut shown = toml_edit::Table::new();
    for (key, item) in table.iter() {
        shown.insert(key, item.clone());
    }
    let mut servers = toml_edit::Table::new();
    servers.set_implicit(true);
    servers.insert(SERVER_NAME, toml_edit::Item::Table(shown));
    let mut alone = toml_edit::DocumentMut::new();
    alone.insert("mcp_servers", toml_edit::Item::Table(servers));
    CodexState::Differs {
        table: alone.to_string(),
        keys,
    }
}

/// Text for the instructions of a project in Claude or ChatGPT (spec
/// features/mcp/connection.md §Text do pokynů projektu, `mcp/R23`).
pub fn instructions_text(project: &str) -> String {
    crate::i18n::tr_args("instructions-text", &[("project", project.into())])
}

fn connector_name() -> String {
    format!(
        "{}-connect{}",
        crate::APP_NAME,
        std::env::consts::EXE_SUFFIX
    )
}

/// The connector delivered with the app. Agents never run this one: it ends
/// with the core (`connect::Mode`).
pub fn installed_connector() -> Result<PathBuf, String> {
    std::env::current_exe()
        .map(|exe| exe.with_file_name(connector_name()))
        .map_err(|e| e.to_string())
}

/// Directory with the copy for Codex; its path never changes.
fn copy_dir(local_data: &Path) -> PathBuf {
    local_data.join("connector")
}

/// The connector Codex runs.
pub fn connector_copy(local_data: &Path) -> PathBuf {
    copy_dir(local_data).join(connector_name())
}

/// Makes the copy the same as the delivered connector. An agent may be
/// running the old one: a running program cannot be overwritten in Windows,
/// but it can be renamed.
pub fn update_copy(installed: &Path, local_data: &Path) -> Result<(), String> {
    let dir = copy_dir(local_data);
    let target = connector_copy(local_data);
    let fail = |e: std::io::Error| format!("{}: {e}", target.display());
    std::fs::create_dir_all(&dir).map_err(fail)?;
    // Renamed ones from before; one still running stays for the next start.
    for entry in std::fs::read_dir(&dir).map_err(fail)?.flatten() {
        if entry.path() != target {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    let new = std::fs::read(installed).map_err(|e| format!("{}: {e}", installed.display()))?;
    if std::fs::read(&target).is_ok_and(|old| old == new) {
        return Ok(());
    }
    let stamp = format!("{}-{}", std::process::id(), crate::agents::now());
    let fresh = dir.join(format!("new-{stamp}"));
    // `copy` keeps the right to run the file.
    std::fs::copy(installed, &fresh).map_err(fail)?;
    if target.exists() {
        std::fs::rename(&target, dir.join(format!("old-{stamp}"))).map_err(fail)?;
    }
    std::fs::rename(&fresh, &target).map_err(fail)
}

/// Uninstall: ends the programs started from the copy and deletes it (spec
/// features/app/distribution.md §Odinstalace).
pub fn remove_copy(local_data: &Path) -> Result<(), String> {
    let dir = copy_dir(local_data);
    if !dir.exists() {
        return Ok(());
    }
    end_programs_in(&dir);
    // Windows frees the file a moment after the program ends.
    let mut last = Ok(());
    for _ in 0..20 {
        last = std::fs::remove_dir_all(&dir);
        match &last {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            _ => return Ok(()),
        }
    }
    last.map_err(|e| format!("{}: {e}", dir.display()))
}

/// A failure shows when the directory is deleted.
fn end_programs_in(dir: &Path) {
    #[cfg(windows)]
    let mut command = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut command = std::process::Command::new("powershell");
        command
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith($env:BOXMYBOT_CONNECTOR_DIR, 'OrdinalIgnoreCase') } | Stop-Process -Force",
            ])
            .env("BOXMYBOT_CONNECTOR_DIR", format!("{}\\", dir.display()))
            .creation_flags(CREATE_NO_WINDOW);
        command
    };
    #[cfg(not(windows))]
    let mut command = {
        let mut command = std::process::Command::new("pkill");
        let pattern = format!("^{}/", regex::escape(&dir.display().to_string()));
        command.args(["-f", "--", &pattern]);
        command
    };
    if let Err(e) = command.output() {
        crate::logbook::warning(
            crate::logbook::Component::App,
            "connector_copies_not_ended",
            "app/connector_end",
        )
        .detail(&e)
        .log();
    }
}

/// Writes the extension for Claude Desktop with the connector inside.
pub fn write_extension(target: &Path, connector: &Path) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("{}: {e}", target.display());
    let program = std::fs::read(connector).map_err(|e| format!("{}: {e}", connector.display()))?;
    let options = zip::write::SimpleFileOptions::default();
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let manifest =
        serde_json::to_vec_pretty(&manifest()).expect("the manifest has only plain values");
    let entries: [(String, &[u8], u32); 3] = [
        ("manifest.json".to_owned(), &manifest, 0o644),
        (
            "icon.png".to_owned(),
            include_bytes!("../assets/media/app.png"),
            0o644,
        ),
        (format!("server/{}", connector_name()), &program, 0o755),
    ];
    for (name, content, mode) in entries {
        zip.start_file(name, options.unix_permissions(mode))
            .map_err(|e| e.to_string())?;
        zip.write_all(content).map_err(fail)?;
    }
    let bytes = zip.finish().map_err(|e| e.to_string())?.into_inner();
    std::fs::write(target, bytes).map_err(fail)
}

fn manifest() -> Value {
    let program = format!("server/{}", connector_name());
    let platform = match std::env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        other => other,
    };
    json!({
        "manifest_version": "0.3",
        "name": SERVER_NAME,
        "display_name": crate::DISPLAY_NAME,
        "version": crate::VERSION,
        "description": crate::i18n::tr("agent-setup-extension"),
        "author": { "name": crate::i18n::tr("agent-setup-author"), "url": "https://naseapka.cz" },
        "icon": "icon.png",
        "server": {
            "type": "binary",
            "entry_point": program,
            "mcp_config": {
                "command": format!("${{__dirname}}/{program}"),
                "args": [],
                "env": {}
            }
        },
        "tools_generated": true,
        "compatibility": { "platforms": [platform] }
    })
}

/// What the guide says about the connection (`mcp/R4`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Connection {
    Waiting,
    /// Nobody for two minutes.
    Late,
    Connected(AgentClient),
    /// A client the app does not know connected while waiting.
    Other(AgentClient),
}

const LATE_SECS: u64 = 120;

/// `since`: when the guide started to wait.
pub fn connection(agent: Agent, clients: &[AgentClient], since: u64, now: u64) -> Connection {
    if let Some(client) = clients.iter().find(|c| c.display_name() == agent.name()) {
        return Connection::Connected(client.clone());
    }
    let known = |c: &AgentClient| Agent::ALL.iter().any(|a| a.name() == c.display_name());
    if let Some(client) = clients
        .iter()
        .find(|c| c.last_seen_at >= since && !known(c))
    {
        return Connection::Other(client.clone());
    }
    if now.saturating_sub(since) >= LATE_SECS {
        Connection::Late
    } else {
        Connection::Waiting
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_block_is_only_the_table_of_the_app() {
        // Criterion 4: nothing about what the agent may do on its own.
        let connector = Path::new(r"C:\Users\Žaneta\connector\c.exe");
        let block = codex_block(connector);
        let doc: toml_edit::DocumentMut = block.parse().unwrap();
        let server = &doc["mcp_servers"][SERVER_NAME];
        assert_eq!(server["command"].as_str(), connector.to_str());
        assert_eq!(server["startup_timeout_sec"].as_integer(), Some(30));
        assert_eq!(server["tool_timeout_sec"].as_integer(), Some(240));
        assert!(block.starts_with("[mcp_servers.boxmybot]"), "{block}");
        for key in [
            "sandbox_mode",
            "default_permissions",
            "permissions",
            "features",
        ] {
            assert!(!block.contains(key), "{block}");
        }
    }

    #[test]
    fn settings_are_only_read_and_compared() {
        // Criterion 4a: the file is never written.
        let home = tempfile::tempdir().unwrap();
        let file = codex_file(home.path());
        let c = Path::new("/c");
        assert_eq!(codex_setup(home.path(), c).state, CodexState::Missing);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let cases = [
            ("model = \"gpt\"\n", CodexState::Missing),
            (
                "model = \"gpt\"\n\n[mcp_servers.boxmybot]\ncommand = \"/c\"\nstartup_timeout_sec = 30\ntool_timeout_sec = 240\nenabled = true\n",
                CodexState::Configured,
            ),
            ("a = 1\nbroken =\n", CodexState::Invalid { line: 2 }),
        ];
        for (text, state) in cases {
            std::fs::write(&file, text).unwrap();
            assert_eq!(codex_setup(home.path(), c).state, state, "{text}");
            assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
        }
        let wrong = "[mcp_servers.boxmybot]\ncommand = \"/old\"\nstartup_timeout_sec = 30\n";
        std::fs::write(&file, wrong).unwrap();
        match codex_setup(home.path(), c).state {
            CodexState::Differs { table, keys } => {
                assert_eq!(keys, ["command", "tool_timeout_sec"]);
                assert!(table.contains("/old"), "{table}");
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(std::fs::read_to_string(&file).unwrap(), wrong);
    }

    #[test]
    fn instructions_name_the_project() {
        assert_eq!(
            instructions_text("Můj web"),
            "V tomto projektu pracuj přes BoxMyBot, projekt Můj web."
        );
    }

    #[test]
    fn extension_has_the_connector_and_no_secret() {
        let dir = tempfile::tempdir().unwrap();
        let connector = dir.path().join("c");
        std::fs::write(&connector, b"program").unwrap();
        let target = dir.path().join(EXTENSION_FILE);
        write_extension(&target, &connector).unwrap();
        // Again over the old one, for a new version.
        write_extension(&target, &connector).unwrap();
        let mut zip = zip::ZipArchive::new(std::fs::File::open(&target).unwrap()).unwrap();
        let manifest: Value =
            serde_json::from_reader(zip.by_name("manifest.json").unwrap()).unwrap();
        let entry = manifest["server"]["entry_point"]
            .as_str()
            .unwrap()
            .to_owned();
        assert_eq!(manifest["server"]["type"], "binary");
        assert_eq!(
            manifest["server"]["mcp_config"],
            json!({"command": format!("${{__dirname}}/{entry}"), "args": [], "env": {}})
        );
        for field in ["manifest_version", "name", "version", "description"] {
            assert!(manifest[field].is_string(), "{field}");
        }
        let mut program = zip.by_name(&entry).unwrap();
        assert_eq!(program.unix_mode().unwrap() & 0o777, 0o755);
        let mut content = Vec::new();
        std::io::Read::read_to_end(&mut program, &mut content).unwrap();
        assert_eq!(content, b"program");
    }

    #[test]
    fn copy_follows_the_installed_connector_on_the_same_path() {
        let dir = tempfile::tempdir().unwrap();
        let installed = dir.path().join("installed");
        let data = dir.path().join("data");
        for version in ["one", "two", "two"] {
            std::fs::write(&installed, version).unwrap();
            update_copy(&installed, &data).unwrap();
            let copy = connector_copy(&data);
            assert_eq!(std::fs::read_to_string(copy).unwrap(), version);
        }
        assert_eq!(std::fs::read_dir(copy_dir(&data)).unwrap().count(), 1);
        remove_copy(&data).unwrap();
        assert!(!copy_dir(&data).exists());
        remove_copy(&data).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn running_copy_is_replaced_and_ended_by_the_uninstall() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        update_copy(Path::new("/bin/bash"), &data).unwrap();
        let mut running = std::process::Command::new(connector_copy(&data))
            .args(["-c", "while :; do sleep 1; done"])
            .spawn()
            .unwrap();
        update_copy(Path::new("/bin/true"), &data).unwrap();
        assert!(running.try_wait().unwrap().is_none());
        remove_copy(&data).unwrap();
        assert!(!running.wait().unwrap().success());
    }

    #[test]
    fn guide_waits_for_its_agent_and_names_an_unknown_one() {
        let client = |name: &str, at| AgentClient {
            last_seen_at: at,
            ..AgentClient::new(name, "1")
        };
        let of = |clients: &[AgentClient], now| connection(Agent::Claude, clients, 100, now);
        assert_eq!(of(&[], 219), Connection::Waiting);
        assert_eq!(of(&[], 220), Connection::Late);
        // The other known agent is not this one, an old stranger is not new.
        let others = [client("codex-mcp-client", 150), client("x", 99)];
        assert_eq!(of(&others, 150), Connection::Waiting);
        let stranger = client("x", 101);
        assert_eq!(
            of(std::slice::from_ref(&stranger), 300),
            Connection::Other(stranger.clone())
        );
        for name in ["claude-ai", "local-agent-mode-boxmybot"] {
            let claude = client(name, 130);
            let clients = [stranger.clone(), claude.clone()];
            assert_eq!(of(&clients, 300), Connection::Connected(claude));
        }
    }
}
