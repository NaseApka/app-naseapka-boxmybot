//! Logic of the connector (SPEC.md §Místní MCP server): passes MCP messages
//! between the agent's stdio and the core's pipe and survives a restart of
//! the core. It understands only what the reconnection needs.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};

use crate::i18n::{tr, tr_args};
use crate::ipc::{self, Message, Receiver, Sender};
use crate::mcp::PROTOCOL;

const RETRY: Duration = Duration::from_millis(500);

/// JSON-RPC code for errors of the implementation.
const ERROR_CODE: i32 = -32000;

/// Requests that open a session. They wait for the core instead of failing:
/// agents give up on a server that refuses them.
const OPENING: [&str; 2] = ["initialize", "server/discover"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// A copy outside the installation waits for the next core.
    Reconnect,
    /// In the installation directory it would block the update.
    ExitWithCore,
}

impl Mode {
    /// The installation directory holds the app next to the connector.
    pub fn detect() -> Self {
        let app = format!("{}{}", crate::APP_NAME, std::env::consts::EXE_SUFFIX);
        match std::env::current_exe() {
            Ok(exe) if !exe.with_file_name(app).exists() => Self::Reconnect,
            _ => Self::ExitWithCore,
        }
    }
}

enum Event {
    Agent(String),
    AgentClosed,
    Connected(Sender, Receiver),
    /// The core cannot be used, trying again would not help.
    Refused(String),
    Core(String),
    CoreClosed,
}

/// Session opened by `initialize`, repeated after the core restarts.
#[derive(Debug, Clone)]
struct Session {
    initialize: String,
    id: Value,
    version: Value,
}

enum LinkError {
    Unavailable(String),
    Refused(String),
}

/// Runs until the agent closes the input.
pub fn run(
    dir: &Path,
    input: impl BufRead + Send + 'static,
    output: impl Write,
    mode: Mode,
) -> Result<(), String> {
    let (events, incoming) = mpsc::channel();
    let agent = events.clone();
    std::thread::spawn(move || {
        for line in input.lines() {
            match line {
                Ok(line) if line.trim().is_empty() => {}
                Ok(line) => {
                    if agent.send(Event::Agent(line)).is_err() {
                        return;
                    }
                }
                Err(e) => {
                    crate::events::error("connector", "read-agent-failed")
                        .io(&e)
                        .send();
                    break;
                }
            }
        }
        let _ = agent.send(Event::AgentClosed);
    });
    let mut relay = Relay {
        dir: dir.to_path_buf(),
        mode,
        events,
        output,
        core: None,
        session: None,
        waiting: Vec::new(),
        pending: BTreeMap::new(),
        asked: BTreeSet::new(),
    };
    relay.connect(false);
    for event in incoming {
        if let Some(result) = relay.handle(event).map_err(|e| e.to_string())? {
            return result;
        }
    }
    Ok(())
}

struct Relay<W> {
    dir: PathBuf,
    mode: Mode,
    events: mpsc::Sender<Event>,
    output: W,
    core: Option<Sender>,
    session: Option<Session>,
    /// Opening requests to send once the core is connected.
    waiting: Vec<String>,
    /// Requests of the agent without an answer: id -> the message.
    pending: BTreeMap<String, String>,
    /// Requests of the core without an answer. A late answer must not reach
    /// the next core, which numbers its requests from the start again.
    asked: BTreeSet<String>,
}

fn method(message: &Value) -> Option<&str> {
    message.get("method")?.as_str()
}

fn is_opening(message: &Value) -> bool {
    method(message).is_some_and(|m| OPENING.contains(&m))
}

impl<W: Write> Relay<W> {
    /// `Some`: the connector ends with this result.
    fn handle(&mut self, event: Event) -> io::Result<Option<Result<(), String>>> {
        match event {
            Event::Agent(line) => self.agent_message(line)?,
            Event::AgentClosed => return Ok(Some(Ok(()))),
            Event::Connected(sender, receiver) => self.connected(sender, receiver)?,
            Event::Core(line) => self.core_message(&line)?,
            Event::CoreClosed => {
                self.core = None;
                self.asked.clear();
                let lost = crate::mcp::updating::message(&self.dir).unwrap_or_else(|| {
                    tr_args(
                        "connector-interrupted",
                        &[("app", crate::DISPLAY_NAME.into())],
                    )
                });
                for (_, line) in std::mem::take(&mut self.pending) {
                    let message: Value = serde_json::from_str(&line)?;
                    if is_opening(&message) && self.mode == Mode::Reconnect {
                        self.waiting.push(line);
                    } else {
                        self.fail(&message["id"], &lost)?;
                    }
                }
                if self.mode == Mode::ExitWithCore {
                    return Ok(Some(Err(tr("core-lost"))));
                }
                self.connect(true);
            }
            Event::Refused(reason) => {
                for line in std::mem::take(&mut self.waiting) {
                    let message: Value = serde_json::from_str(&line)?;
                    if let Some(id) = message.get("id") {
                        self.fail(id, &reason)?;
                    }
                }
                return Ok(Some(Err(reason)));
            }
        }
        Ok(None)
    }

    fn agent_message(&mut self, line: String) -> io::Result<()> {
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            crate::events::warning("connector", "invalid-agent-message").send();
            let error = json!({"code": -32700, "message": "Parse error"});
            return self.write(&json!({"jsonrpc": "2.0", "id": null, "error": error}).to_string());
        };
        let id = message.get("id");
        // While the opening request waits for the core, whatever the agent
        // sends after it waits too and reaches the core in the same order.
        if self.core.is_none() && !self.waiting.is_empty() {
            match method(&message) {
                Some("ping") | None => {}
                Some("notifications/cancelled") if id.is_none() => {
                    let cancelled = &message["params"]["requestId"];
                    self.waiting.retain(|waiting| {
                        serde_json::from_str::<Value>(waiting)
                            .map_or(true, |waiting| waiting["id"] != *cancelled)
                    });
                    return Ok(());
                }
                Some(_) => {
                    self.waiting.push(line);
                    return Ok(());
                }
            }
        }
        match (method(&message), id) {
            (Some(_), Some(id)) => {
                if self.core.is_some() {
                    self.pending.insert(id.to_string(), line.clone());
                } else if is_opening(&message) {
                    self.waiting.push(line);
                    return Ok(());
                } else if method(&message) == Some("ping") {
                    return self
                        .write(&json!({"jsonrpc": "2.0", "id": id, "result": {}}).to_string());
                } else {
                    let reason = crate::mcp::updating::message(&self.dir).unwrap_or_else(|| {
                        tr_args(
                            "connector-not-running",
                            &[("app", crate::DISPLAY_NAME.into())],
                        )
                    });
                    return self.fail(id, &reason);
                }
            }
            (Some("notifications/cancelled"), None) => {
                // A cancelled request gets no answer.
                self.pending
                    .remove(&message["params"]["requestId"].to_string());
            }
            (Some(_), None) => {}
            (None, Some(id)) => {
                if !self.asked.remove(&id.to_string()) {
                    return Ok(());
                }
            }
            (None, None) => {}
        }
        self.to_core(&line);
        Ok(())
    }

    fn to_core(&self, line: &str) {
        // A failure means a lost core; the reader thread reports it.
        if let Some(core) = &self.core
            && let Err(e) = core.send_line(line)
        {
            crate::events::warning("connector", "send-to-app-failed")
                .io(&e)
                .send();
        }
    }

    fn core_message(&mut self, line: &str) -> io::Result<()> {
        let message: Value = serde_json::from_str(line)?;
        if let Some(id) = message.get("id") {
            let key = id.to_string();
            if method(&message).is_some() {
                self.asked.insert(key);
            } else if let Some(request) = self.pending.remove(&key) {
                let opening: Value = serde_json::from_str(&request)?;
                if method(&opening) == Some("initialize")
                    && let Some(result) = message.get("result")
                {
                    self.session = Some(Session {
                        initialize: request,
                        id: id.clone(),
                        version: result["protocolVersion"].clone(),
                    });
                }
            }
        }
        self.write(line)
    }

    fn connected(&mut self, sender: Sender, mut receiver: Receiver) -> io::Result<()> {
        let events = self.events.clone();
        std::thread::spawn(move || {
            loop {
                match receiver.receive_line() {
                    // The core ended the session but still holds the pipe.
                    Ok(Some(line)) if is_quit(&line) => break,
                    Ok(Some(line)) => {
                        if events.send(Event::Core(line)).is_err() {
                            return;
                        }
                    }
                    Ok(None) => break,
                    Err(e) => {
                        crate::events::error("connector", "read-app-failed")
                            .io(&e)
                            .send();
                        break;
                    }
                }
            }
            drop(receiver);
            let _ = events.send(Event::CoreClosed);
        });
        self.core = Some(sender);
        if self.session.is_some() {
            let changed = json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed"});
            self.write(&changed.to_string())?;
        }
        for line in std::mem::take(&mut self.waiting) {
            self.agent_message(line)?;
        }
        Ok(())
    }

    /// Looks for the core on a background thread.
    fn connect(&self, lost: bool) {
        let (dir, mode) = (self.dir.clone(), self.mode);
        let (events, session) = (self.events.clone(), self.session.clone());
        std::thread::spawn(move || {
            if lost {
                std::thread::sleep(RETRY);
            }
            loop {
                let event = match link(&dir, session.as_ref()) {
                    Ok((sender, receiver)) => Event::Connected(sender, receiver),
                    Err(LinkError::Refused(reason)) => Event::Refused(reason),
                    Err(LinkError::Unavailable(reason)) if mode == Mode::ExitWithCore => {
                        Event::Refused(reason)
                    }
                    Err(LinkError::Unavailable(_)) => {
                        std::thread::sleep(RETRY);
                        continue;
                    }
                };
                let _ = events.send(event);
                return;
            }
        });
    }

    fn fail(&mut self, id: &Value, reason: &str) -> io::Result<()> {
        let error = json!({"code": ERROR_CODE, "message": reason});
        self.write(&json!({"jsonrpc": "2.0", "id": id, "error": error}).to_string())
    }

    fn write(&mut self, line: &str) -> io::Result<()> {
        self.output.write_all(line.trim_end().as_bytes())?;
        self.output.write_all(b"\n")?;
        self.output.flush()
    }
}

fn is_quit(line: &str) -> bool {
    matches!(serde_json::from_str(line), Ok(Message::Quit))
}

/// Connects to the core and opens the agent's session again, if it had one.
/// The endpoint is read every time: each core has its own pipe name.
fn link(dir: &Path, session: Option<&Session>) -> Result<(Sender, Receiver), LinkError> {
    let unavailable = |e: io::Error| {
        LinkError::Unavailable(tr_args(
            "core-not-responding",
            &[("reason", e.to_string().into())],
        ))
    };
    let closed = || unavailable(io::ErrorKind::UnexpectedEof.into());
    let (sender, mut receiver) = ipc::connect(dir).map_err(unavailable)?;
    let hello = Message::ConnectorHello {
        version: crate::VERSION.to_owned(),
        protocol: PROTOCOL,
    };
    sender.send(&hello).map_err(unavailable)?;
    match receiver.receive().map_err(unavailable)? {
        Some(Message::ConnectorAccepted) => {}
        Some(Message::ConnectorRejected { reason }) => return Err(LinkError::Refused(reason)),
        _ => return Err(closed()),
    }
    let Some(session) = session else {
        return Ok((sender, receiver));
    };
    sender.send_line(&session.initialize).map_err(unavailable)?;
    loop {
        let line = receiver
            .receive_line()
            .map_err(unavailable)?
            .ok_or_else(closed)?;
        if is_quit(&line) {
            return Err(closed());
        }
        let message: Value = serde_json::from_str(&line).map_err(|e| unavailable(e.into()))?;
        if method(&message).is_some() || message.get("id") != Some(&session.id) {
            continue;
        }
        // The agent keeps the version agreed with the previous core.
        if message["result"]["protocolVersion"] != session.version {
            return Err(LinkError::Refused(tr("connector-session-lost")));
        }
        let initialized = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        sender
            .send_line(&initialized.to_string())
            .map_err(unavailable)?;
        return Ok((sender, receiver));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ipc::{ConnEvent, Primary};
    use crate::mcp::Host;
    use crate::tools::Tools;
    use std::io::{BufReader, PipeReader, PipeWriter};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::thread::JoinHandle;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("connect-{n}-{}", std::process::id()));
            std::fs::create_dir_all(dir.join("root/web")).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The core as the connector sees it, with the real MCP server.
    struct Core {
        host: Arc<Host>,
        _primary: Primary,
    }

    impl Core {
        fn start(dir: &Path) -> Self {
            // A process started by a parallel test may hold the released lock
            // for a moment (between fork and exec), so try again like the app.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            let primary = loop {
                if let Some(primary) = ipc::acquire(dir).unwrap() {
                    break primary;
                }
                assert!(std::time::Instant::now() < deadline, "the lock is held");
                std::thread::sleep(std::time::Duration::from_millis(20));
            };
            let root = dir.join("root");
            let tools = Tools::new(
                Arc::new(move || Ok(root.clone())),
                dir.join("state.yaml"),
                crate::linux::Linux::without_image(dir),
            );
            let host = Arc::new(Host::start(tools).unwrap().without_setup_check());
            let h = host.clone();
            ipc::serve(&primary, move |_, event| {
                if let ConnEvent::Connector(connector) = event {
                    h.attach(connector);
                }
            })
            .unwrap();
            Self {
                host,
                _primary: primary,
            }
        }

        fn stop(self) {
            self.host.stop();
        }
    }

    struct Agent {
        input: Option<PipeWriter>,
        output: BufReader<PipeReader>,
        connector: JoinHandle<Result<(), String>>,
    }

    impl Agent {
        fn start(dir: &Path, mode: Mode) -> Self {
            let (input_reader, input) = io::pipe().unwrap();
            let (output, output_writer) = io::pipe().unwrap();
            let dir = dir.to_path_buf();
            let connector = std::thread::spawn(move || {
                run(&dir, BufReader::new(input_reader), output_writer, mode)
            });
            Self {
                input: Some(input),
                output: BufReader::new(output),
                connector,
            }
        }

        fn send(&mut self, message: Value) {
            writeln!(self.input.as_mut().unwrap(), "{message}").unwrap();
        }

        fn read(&mut self) -> Value {
            let mut line = String::new();
            self.output.read_line(&mut line).unwrap();
            serde_json::from_str(&line).unwrap()
        }

        fn initialize(&mut self) {
            self.send(
                json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
                    "protocolVersion": "2025-06-18",
                    "capabilities": {},
                    "clientInfo": {"name": "test", "version": "1"},
                }}),
            );
            let answer = self.read();
            assert_eq!(answer["result"]["serverInfo"]["name"], crate::APP_NAME);
            self.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        }

        fn list(&mut self, id: u32, arguments: Value) {
            self.send(json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
                "params": {"name": "list_projects", "arguments": arguments}}));
        }

        fn close(mut self) -> Result<(), String> {
            drop(self.input.take());
            self.connector.join().unwrap()
        }
    }

    #[test]
    fn agent_calls_a_tool_and_invalid_input_is_refused() {
        let dir = TempDir::new();
        let core = Core::start(&dir.0);
        let mut agent = Agent::start(&dir.0, Mode::Reconnect);
        agent.initialize();
        agent.list(1, json!({}));
        let answer = agent.read();
        assert_eq!(answer["id"], 1);
        assert_eq!(
            answer["result"]["content"][0]["text"],
            r#"{"projects":[{"access":false,"name":"web"}]}"#
        );
        agent.list(2, json!({"extra": 1}));
        let answer = agent.read();
        assert!(answer["error"].is_object() || answer["result"]["isError"] == true);
        agent.close().unwrap();
        core.stop();
    }

    /// Codex 0.174 connects this way.
    #[test]
    fn agent_without_initialize_is_written_down_too() {
        let meta = |name: &str| {
            json!({
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientInfo": {"name": name, "version": "1"},
                "io.modelcontextprotocol/clientCapabilities": {},
            })
        };
        let names = |dir: &TempDir| -> Vec<String> {
            let state = crate::store::State::load(&dir.0.join("state.yaml")).unwrap();
            state.agent_clients.into_iter().map(|c| c.name).collect()
        };
        let dir = TempDir::new();
        let core = Core::start(&dir.0);
        let mut agent = Agent::start(&dir.0, Mode::Reconnect);
        agent.send(
            json!({"jsonrpc": "2.0", "id": 0, "method": "server/discover",
            "params": {"_meta": meta("discovering")}}),
        );
        assert!(agent.read()["result"].is_object());
        assert_eq!(names(&dir), ["discovering"]);
        agent.send(
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params":
            {"name": "list_projects", "arguments": {}, "_meta": meta("calling")}}),
        );
        assert_eq!(
            agent.read()["result"]["content"][0]["text"],
            r#"{"projects":[{"access":false,"name":"web"}]}"#
        );
        assert_eq!(names(&dir), ["calling", "discovering"]);
        agent.close().unwrap();
        core.stop();
    }

    #[test]
    fn agent_started_before_the_app_gets_its_session() {
        let dir = TempDir::new();
        let mut agent = Agent::start(&dir.0, Mode::Reconnect);
        agent.send(json!({"jsonrpc": "2.0", "id": "p", "method": "ping"}));
        assert_eq!(agent.read()["id"], "p");
        let starting = dir.0.clone();
        let core = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            Core::start(&starting)
        });
        agent.initialize();
        agent.close().unwrap();
        core.join().unwrap().stop();
    }

    #[test]
    fn requests_after_the_opening_one_wait_for_the_app() {
        let dir = TempDir::new();
        let mut agent = Agent::start(&dir.0, Mode::Reconnect);
        agent.send(
            json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "test", "version": "1"},
            }}),
        );
        agent.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        agent.send(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}));
        agent.send(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
        agent.send(
            json!({"jsonrpc": "2.0", "method": "notifications/cancelled",
            "params": {"requestId": 2}}),
        );
        std::thread::sleep(Duration::from_millis(200));
        let core = Core::start(&dir.0);
        assert_eq!(
            agent.read()["result"]["serverInfo"]["name"],
            crate::APP_NAME
        );
        let tools = agent.read();
        assert_eq!(tools["id"], 1);
        assert!(tools["result"]["tools"].is_array(), "{tools}");
        // The cancelled request never reached the app: the next answer is 3.
        agent.send(json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}));
        assert_eq!(agent.read()["id"], 3);
        agent.close().unwrap();
        core.stop();
    }

    #[test]
    fn session_survives_a_restart_of_the_app() {
        let dir = TempDir::new();
        let core = Core::start(&dir.0);
        let mut agent = Agent::start(&dir.0, Mode::Reconnect);
        agent.initialize();
        agent.list(1, json!({}));
        assert_eq!(agent.read()["id"], 1);
        core.stop();
        // Until the connector notices, the old pipe may take the call; either
        // way the agent gets an error and the call is not repeated.
        agent.list(2, json!({}));
        let answer = agent.read();
        assert_eq!(answer["id"], 2);
        assert_eq!(answer["error"]["code"], ERROR_CODE);
        let core = Core::start(&dir.0);
        assert_eq!(agent.read()["method"], "notifications/tools/list_changed");
        agent.list(3, json!({}));
        let answer = agent.read();
        assert_eq!(answer["id"], 3);
        assert_eq!(
            answer["result"]["content"][0]["text"],
            r#"{"projects":[{"access":false,"name":"web"}]}"#
        );
        agent.close().unwrap();
        core.stop();
    }

    #[test]
    fn calls_during_an_update_get_the_updating_text() {
        let dir = TempDir::new();
        let core = Core::start(&dir.0);
        let mut agent = Agent::start(&dir.0, Mode::Reconnect);
        agent.initialize();
        crate::mcp::updating::mark(&dir.0).unwrap();
        core.stop();
        // The first call may still reach the old pipe; the next one surely
        // finds no core.
        agent.list(1, json!({}));
        assert_eq!(
            agent.read()["error"]["message"],
            crate::tools::APP_UPDATING_MESSAGE
        );
        agent.list(2, json!({}));
        assert_eq!(
            agent.read()["error"]["message"],
            crate::tools::APP_UPDATING_MESSAGE
        );
        crate::mcp::updating::clear(&dir.0).unwrap();
        let core = Core::start(&dir.0);
        assert_eq!(agent.read()["method"], "notifications/tools/list_changed");
        agent.close().unwrap();
        core.stop();
    }

    #[test]
    fn connector_in_the_installation_directory_ends_with_the_app() {
        let dir = TempDir::new();
        let core = Core::start(&dir.0);
        let mut agent = Agent::start(&dir.0, Mode::ExitWithCore);
        agent.initialize();
        core.stop();
        assert_eq!(agent.connector.join().unwrap(), Err(tr("core-lost")));
    }

    #[test]
    fn connector_in_the_installation_directory_does_not_wait_for_the_app() {
        let dir = TempDir::new();
        let agent = Agent::start(&dir.0, Mode::ExitWithCore);
        assert!(agent.connector.join().unwrap().is_err());
    }

    /// Messages of released connectors: never change them, add new ones.
    #[test]
    fn released_connectors_are_accepted_and_unknown_ones_refused() {
        let dir = TempDir::new();
        let core = Core::start(&dir.0);
        let (sender, mut receiver) = ipc::connect(&dir.0).unwrap();
        sender
            .send_line(r#"{"connector-hello":{"version":"0.1.0","protocol":1}}"#)
            .unwrap();
        assert_eq!(
            receiver.receive_line().unwrap().unwrap().trim_end(),
            r#""connector-accepted""#
        );
        let (sender, mut receiver) = ipc::connect(&dir.0).unwrap();
        sender
            .send_line(r#"{"connector-hello":{"version":"9.0.0","protocol":999}}"#)
            .unwrap();
        let Some(Message::ConnectorRejected { reason }) = receiver.receive().unwrap() else {
            panic!("expected a refusal");
        };
        assert!(reason.contains("9.0.0"));
        core.stop();
    }
}
