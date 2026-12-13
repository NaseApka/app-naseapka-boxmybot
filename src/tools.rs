//! MCP tools of the app (spec features/mcp/interface.md). Names, texts and
//! errors are for the agent, in English. Every call names its project; the
//! server remembers none.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use base64::Engine;
use rmcp::handler::server::tool::ToolCallContext;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, DiscoverResult,
    Implementation, ServerCapabilities, ServerConfig,
};
use rmcp::service::{NotificationContext, RequestContext};
use rmcp::{ErrorData, RoleServer, ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;
use serde_json::json;

use crate::agents::{self, AgentClient};
use crate::domain_requests::{self, DomainRequests};
use crate::domains::{Permission, Protocol};
use crate::file_tools::{self, FileContent, Lines, Listing, Truncation};
use crate::linux::{Call, Captured, Command, Linux, NotReady, Project};
use crate::output::{ANSWER_LIMIT, shorten};
use crate::project_access;
use crate::project_fs::ProjectFs;
use crate::project_requests::{self, ProjectRequests};
use crate::projects::{self, ProjectError};
use crate::published::Published;
use crate::store::{self, State};

/// Rules every agent gets when it connects (`mcp/R16`).
const INSTRUCTIONS: &str = "\
MCP Buddy gives you access to the user's projects. A project is a folder. At the start of the \
chat ask for the project with request_project (list_projects shows the names); the user allows \
it in the MCP Buddy window and you get a token. Remember the token for each project separately \
and pass it as `token` in every call. On project_access_required ask with request_project again.
The answer user_stopped means the user stopped all work: do not retry, wait for the user.
Paths are relative to the project folder; `~/project/...` means the same. Files under \
`~/tmp/...` can be read too. Nothing else can be reached by the file tools.
run_command runs bash in an isolated Linux, in ~/project, as a user of this project. Only \
~/project belongs to the user and is permanent; the rest of the home may be deleted, ~/tmp is \
for temporary files (in memory, at most 1 GB, gone when Linux turns off). An answer with \
home_recreated: true means the home was made again empty: set your environment (~/venv, \
packages) up again. Linux has Python, uv, git, ripgrep, jq and xmlstarlet. Linux reaches \
only allowed addresses: by default PyPI and Alpine packages over https. A blocked connection \
ends at once and run_command lists it in blocked_connections; ask the user with \
request_domain (domain, protocol, port, reason) and retry after it is allowed. Never try to \
get around the blocking.
Put a Python environment in ~/venv (uv venv ~/venv), not in the project; its programs come \
first in PATH.
Writing many small files to ~/project is slow (tens of ms per file): keep packages and build \
results in the home.
Servers and other long commands: start_background_command. To show a server to the user, \
publish it with publish_server and give them the address; it works also for a server that \
listens only on 127.0.0.1. Never open the user's browser yourself.
The answer linux_starting is not an error: call the same tool again right away and keep \
retrying for at least 2 minutes.
Some files are read-only for you, because programs on the computer run commands by them: .claude, \
.mcp.json, .codex, .agents, .vscode, .idea, .devcontainer, and hooks and config in .git. \
Only the user can change them, outside of MCP Buddy.
git init fails in the project folder; start version history there with init_git, then use \
git as usual.
Links that lead out of the project are refused and new links cannot be created.
Long answers are shortened; `truncated: true` comes with the way to get the rest.";

pub const ROOT_NOT_CHOSEN: &str =
    "the folder for projects is not chosen yet; ask the user to choose it in the MCP Buddy window";

/// Current root directory; it may change while the app runs.
pub type Root = Arc<dyn Fn() -> Result<PathBuf, String> + Send + Sync>;

/// Characters of a command's output in one answer; the rest is for what is
/// said about it.
const OUTPUT_LIMIT: usize = ANSWER_LIMIT - 1_000;
const DEFAULT_TIMEOUT: u64 = 120;
/// Agents give up on a call a little later (`mcp/R14`).
const MAX_TIMEOUT: u64 = 200;
/// Largest file read from the home in Linux.
const HOME_FILE_LIMIT: usize = 20_000_000;

/// Asking about a command is no reason to start Linux.
const LINUX_OFF: &str = "no background command runs: Linux is turned off and has forgotten them";

struct Shared {
    /// `projects.yaml`: the one the gate reads, next to the state without it.
    projects: PathBuf,
    linux: Linux,
    published: Published,
    requests: Arc<DomainRequests>,
    project_requests: Arc<ProjectRequests>,
    /// How long `request_project` waits for the user.
    request_wait: Duration,
    root: Root,
    state: PathBuf,
    /// Folders in use. Calls for one project share its value and with it the
    /// order of changes; an unused folder is closed, so that the user can
    /// rename it.
    open: Mutex<HashMap<PathBuf, Weak<ProjectFs>>>,
    /// Agents without `initialize` and when they were last written down.
    recorded: Mutex<HashMap<String, Instant>>,
    /// How long a call waits for Linux to start (`sandbox/R10`).
    start_wait: Duration,
}

/// A call that needs Linux waits this long for its start, then answers
/// linux_starting (spec features/mcp/interface.md).
const START_WAIT: Duration = Duration::from_secs(30);
const START_POLL: Duration = Duration::from_millis(250);

/// An agent without `initialize` names itself in every request; it is not
/// written down every time.
const RECORD_AGAIN: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub struct Tools {
    shared: Arc<Shared>,
}

type Answer = Result<CallToolResult, ErrorData>;

/// What the agent can correct is a result with the reason, not a protocol
/// error.
fn refused(reason: impl std::fmt::Display) -> Answer {
    Ok(CallToolResult::error(vec![ContentBlock::text(
        reason.to_string(),
    )]))
}

/// Told with `home_recreated` (`projects/R17`, `mcp/R16`).
const HOME_RECREATED_HINT: &str = "the home of this project in Linux was made again empty: installed packages, virtual environments and files outside ~/project are gone; set the environment up again";

fn text(text: impl Into<String>) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(text)])
}

/// Result of blocking work, run outside of the threads serving messages.
async fn blocking(
    work: impl FnOnce() -> Result<CallToolResult, String> + Send + 'static,
) -> Answer {
    match tokio::task::spawn_blocking(work).await {
        Ok(Ok(result)) => Ok(result),
        Ok(Err(reason)) => refused(reason),
        // The panic hook has already logged the reason.
        Err(e) => Err(ErrorData::internal_error(e.to_string(), None)),
    }
}

fn note(truncation: &Truncation) -> serde_json::Value {
    json!({
        "truncated": true,
        "total_chars": truncation.total_chars,
        "how_to_continue": truncation.how_to_continue,
    })
}

fn listing(listing: Listing) -> CallToolResult {
    let mut content = vec![ContentBlock::text(listing.text)];
    let mut about = json!({ "total": listing.total });
    if let Some(truncation) = &listing.truncation {
        about = note(truncation);
        about["total"] = listing.total.into();
    }
    content.push(ContentBlock::text(about.to_string()));
    CallToolResult::success(content)
}

fn file(content: FileContent) -> CallToolResult {
    let content = match content {
        FileContent::Text(part) => {
            let mut about = part.truncation.as_ref().map_or_else(|| json!({}), note);
            about["first_line"] = part.first_line.into();
            about["total_lines"] = part.total_lines.into();
            vec![
                ContentBlock::text(part.text),
                ContentBlock::text(about.to_string()),
            ]
        }
        FileContent::Image { mime, bytes } => {
            let data = base64::engine::general_purpose::STANDARD.encode(bytes);
            vec![ContentBlock::image(data, mime)]
        }
        FileContent::Binary { kind, size } => {
            vec![ContentBlock::text(format!("{kind}, {size} bytes"))]
        }
    };
    CallToolResult::success(content)
}

/// `~/tmp/...` relative to the home, when the path leads there.
fn in_tmp(path: &str, linux_user: Option<&str>) -> Option<String> {
    let home = linux_user.map(|user| format!("/home/{user}"));
    let inside = path
        .strip_prefix('~')
        .or_else(|| path.strip_prefix(home.as_deref()?))?
        .strip_prefix("/tmp/")?;
    let plain = |part: &str| !matches!(part, "" | "." | "..");
    inside
        .split('/')
        .all(plain)
        .then(|| format!("tmp/{inside}"))
}

/// How many characters of both streams fit; the shorter one keeps all it can.
fn shares(stdout: usize, stderr: usize) -> (usize, usize) {
    let half = OUTPUT_LIMIT / 2;
    if stderr <= half {
        (OUTPUT_LIMIT - stderr, stderr)
    } else if stdout <= half {
        (stdout, OUTPUT_LIMIT - stdout)
    } else {
        (half, half)
    }
}

fn not_ready(why: NotReady) -> Answer {
    match why {
        NotReady::Failed(reason) => refused(format!("Linux cannot run: {reason}")),
        NotReady::Starting => Ok(text(
            json!({
                "status": "linux_starting",
                "message": "Linux is still starting, this is not an error. Call the same tool again right away and keep retrying for at least 2 minutes.",
            })
            .to_string(),
        )),
    }
}

/// Path inside the project folder. Names invalid in Windows, `..` and links
/// are judged by `ProjectFs`.
fn in_project(path: &str, linux_user: Option<&str>) -> Result<String, String> {
    let home = linux_user.map(|user| format!("/home/{user}"));
    let in_home = path
        .strip_prefix('~')
        .or_else(|| path.strip_prefix(home.as_deref()?))
        .filter(|rest| rest.is_empty() || rest.starts_with('/'));
    let inside = match in_home {
        Some(rest) => rest
            .strip_prefix("/project")
            .filter(|rest| rest.is_empty() || rest.starts_with('/')),
        None if path.starts_with('/') => None,
        None => Some(path),
    };
    let inside = inside.ok_or_else(|| {
        format!("\"{path}\" is outside the project folder; use a path relative to the project")
    })?;
    Ok(match inside.trim_start_matches('/') {
        "" => ".".to_owned(),
        inside => inside.to_owned(),
    })
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct NoInput {}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct RequestProject {
    /// Name of the project folder.
    name: String,
    /// true to create a new project; it fails when the name exists.
    #[serde(default)]
    create: bool,
    /// Template id for a new project (list_templates).
    template: Option<String>,
    /// Why you need the project, for the user; at most 500 characters.
    #[serde(default)]
    reason: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct RequestDomain {
    /// Token of the project from request_project.
    token: String,
    /// Domain such as example.com; *.example.com only for https and http.
    domain: String,
    /// https, http, ssh (also SFTP), ftps, or tcp for any other TCP protocol.
    protocol: String,
    /// Port; by default 443 for https, 80 http, 22 ssh, 21 ftps. Required for tcp.
    port: Option<u16>,
    /// Why the project needs it, for the user; at most 500 characters.
    reason: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct ListBlockedConnections {
    /// Token of the project from request_project.
    token: String,
}

/// How long `list_blocked_connections` looks back (`network/R8`).
const BLOCKED_WINDOW: u64 = 24 * 60 * 60;

/// A blocked connection for the agent (spec features/network/domains.md
/// §Zablokovaná spojení).
fn blocked_json(
    domain: &str,
    port: u16,
    protocol: Option<crate::domains::Protocol>,
    reason: crate::domains::Reason,
) -> serde_json::Value {
    let mut entry = json!({
        "domain": domain,
        "port": port,
        "protocol": protocol.map_or("unknown", |p| p.as_str()),
        "reason": reason,
        "explanation": reason.text(),
    });
    if !reason.can_request() {
        entry["request_domain"] = "not possible".into();
    }
    entry
}

const BLOCKED_HINT: &str = "ask the user for a connection with request_domain(project, domain, protocol, port, reason); \
    connections to the local network and to this computer cannot be requested";

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct InitGit {
    /// Token of the project from request_project.
    token: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct RunCommand {
    /// Token of the project from request_project.
    token: String,
    /// Command for bash, run in ~/project.
    command: String,
    /// Ends the command after this many seconds, 1 to 200; 120 when missing.
    timeout_seconds: Option<u64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct PublishServer {
    /// Token of the project from request_project.
    token: String,
    /// Port the server listens on in Linux, on 127.0.0.1 or any address.
    port: u16,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct StartBackgroundCommand {
    /// Token of the project from request_project.
    token: String,
    /// Command for bash, run in ~/project.
    command: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct ReadBackgroundOutput {
    /// Token of the project from request_project.
    token: String,
    /// From start_background_command.
    command_id: String,
    /// Where to read from: next_offset of the previous answer; the beginning when missing.
    #[serde(default)]
    offset: u64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct StopBackgroundCommand {
    /// Token of the project from request_project.
    token: String,
    /// From start_background_command.
    command_id: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct ReadFile {
    /// Token of the project from request_project.
    token: String,
    /// File, relative to the project folder, or ~/tmp/...
    path: String,
    /// First line to return, counted from 1.
    start_line: Option<usize>,
    /// Last line to return, included.
    end_line: Option<usize>,
    /// Return only this many last lines. Not together with start_line or end_line.
    tail_lines: Option<usize>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct WriteFile {
    /// Token of the project from request_project.
    token: String,
    /// File, relative to the project folder.
    path: String,
    /// The whole new content.
    content: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct EditFile {
    /// Token of the project from request_project.
    token: String,
    /// File, relative to the project folder.
    path: String,
    /// Exact text that occurs in the file once.
    old_text: String,
    /// Text to put in its place.
    new_text: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct ListDirectory {
    /// Token of the project from request_project.
    token: String,
    /// Folder, relative to the project folder; the project folder itself when missing.
    #[serde(default)]
    path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct SearchText {
    /// Token of the project from request_project.
    token: String,
    /// Text to find.
    pattern: String,
    /// The pattern is a regular expression.
    #[serde(default)]
    regex: bool,
    /// Search only in this file or folder, relative to the project folder.
    #[serde(default)]
    path: String,
    /// Search only in files matching this pattern, such as *.html.
    glob: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct FindFiles {
    /// Token of the project from request_project.
    token: String,
    /// Pattern of the path, such as **/*.html.
    pattern: String,
    /// Search only in this folder, relative to the project folder.
    #[serde(default)]
    path: String,
}

impl Tools {
    pub fn new(root: Root, state: PathBuf, linux: Linux) -> Self {
        Self {
            shared: Arc::new(Shared {
                published: Published::new(linux.clone(), state.clone()),
                requests: Arc::default(),
                project_requests: Arc::default(),
                request_wait: project_requests::WAIT,
                projects: linux.gate().map_or_else(
                    || state.with_file_name("projects.yaml"),
                    |g| g.projects_path().to_owned(),
                ),
                linux,
                root,
                state,
                open: Mutex::default(),
                recorded: Mutex::default(),
                start_wait: START_WAIT,
            }),
        }
    }

    /// Servers published on this computer, for the window.
    pub fn published(&self) -> Published {
        self.shared.published.clone()
    }

    /// Requests for projects waiting for the user, for the window.
    pub fn project_requests(&self) -> Arc<ProjectRequests> {
        self.shared.project_requests.clone()
    }

    /// Requests for domains waiting for the user, for the window.
    pub fn domain_requests(&self) -> Arc<DomainRequests> {
        self.shared.requests.clone()
    }

    /// Writes the agent down for the window.
    async fn record(&self, client: &Implementation) {
        let client = AgentClient::new(&client.name, &client.version);
        let shared = self.shared.clone();
        let saving = tokio::task::spawn_blocking(move || agents::seen(&shared.state, client));
        match saving.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => eprintln!("mcp: cannot save the agent: {e}"),
            Err(e) => eprintln!("mcp: {e}"),
        }
    }

    /// Since the protocol of 2026-07-28 an agent (Codex) need not send
    /// `initialize`; it names itself in the requests instead.
    async fn record_from_request(&self, context: &RequestContext<RoleServer>) {
        let Some(client) = context.meta.client_info() else {
            return;
        };
        {
            let mut recorded = self.shared.recorded.lock().expect("recorded lock");
            recorded.retain(|_, at| at.elapsed() < RECORD_AGAIN);
            if recorded.contains_key(&client.name) {
                return;
            }
            recorded.insert(client.name.clone(), Instant::now());
        }
        self.record(&client).await;
    }

    /// The project for work in Linux; gives it a Linux user on first use.
    async fn linux_project(&self, name: String) -> Result<Project, String> {
        let shared = self.shared.clone();
        let find = move || {
            let (folder, fs, user) = shared.project(&name)?;
            let user = match user {
                Some(user) => user,
                None => store::change_state(&shared.state, |state| state.linux_user(&folder))?,
            };
            Ok(Project { folder, user, fs })
        };
        let found = tokio::task::spawn_blocking(find).await;
        found.map_err(|e| e.to_string())?
    }

    /// Runs `work` in Linux, or says that it is only starting.
    async fn in_linux<F: Future<Output = Result<CallToolResult, String>>>(
        &self,
        project: String,
        work: impl FnOnce(Call, Project) -> F,
    ) -> Answer {
        // A wrong name is reported even while Linux starts.
        let project = match self.linux_project(project).await {
            Ok(project) => project,
            Err(reason) => return refused(reason),
        };
        let deadline = Instant::now() + self.shared.start_wait;
        let call = loop {
            match self.shared.linux.ready() {
                Ok(call) => break call,
                Err(NotReady::Starting) if Instant::now() < deadline => {
                    tokio::time::sleep(START_POLL).await;
                }
                Err(why) => return not_ready(why),
            }
        };
        let folder = project.folder.clone();
        let result = work(call, project).await;
        let made = self
            .shared
            .linux
            .current()
            .and_then(|call| call.take_home_made(&folder));
        let recreated = self.note_home(folder, made).await;
        let mut result = result.or_else(refused)?;
        if recreated {
            result.content.push(ContentBlock::text(
                json!({"home_recreated": true, "hint": HOME_RECREATED_HINT}).to_string(),
            ));
        }
        Ok(result)
    }

    /// Writes down that Linux made the home, and whether it was made again
    /// empty (`projects/R17`); returns whether the agent should be told.
    async fn note_home(&self, folder: PathBuf, made: Option<bool>) -> bool {
        let state = self.shared.state.clone();
        let noted = tokio::task::spawn_blocking(move || {
            if made.is_none() {
                // Nothing new: only read, the file is not written on every call.
                let state = State::load(&state)?;
                return Ok(state.project(&folder).is_some_and(|p| p.home_recreated));
            }
            let mut recreated = false;
            store::change_state(&state, |s| {
                let project = s.project_mut(&folder)?;
                if let Some(created) = made {
                    if created && project.home_made {
                        project.home_recreated = true;
                    }
                    project.home_made = true;
                }
                recreated = project.home_recreated;
                Ok(())
            })
            .map(|()| recreated)
        })
        .await;
        match noted {
            Ok(Ok(recreated)) => recreated,
            Ok(Err(e)) => {
                eprintln!("state.yaml: {e}");
                false
            }
            Err(e) => {
                eprintln!("state.yaml: {e}");
                false
            }
        }
    }

    /// The agent has its environment again after the first successful command.
    async fn home_ready(&self, folder: PathBuf) {
        let state = self.shared.state.clone();
        let _ = tokio::task::spawn_blocking(move || {
            store::change_state(&state, |s| {
                if let Some(p) = s.projects.iter_mut().find(|p| p.path == folder) {
                    p.home_recreated = false;
                }
                Ok(())
            })
        })
        .await;
    }

    async fn run(&self, input: RunCommand, cancelled: impl Future<Output = ()>) -> Answer {
        let timeout = input.timeout_seconds.unwrap_or(DEFAULT_TIMEOUT);
        if !(1..=MAX_TIMEOUT).contains(&timeout) {
            return refused(format!(
                "timeout_seconds must be 1 to {MAX_TIMEOUT}; use start_background_command for longer commands"
            ));
        }
        let gate = self.shared.linux.gate();
        let succeeded: Arc<Mutex<Option<PathBuf>>> = Arc::default();
        let tell = succeeded.clone();
        let answer = self.in_linux(input.token, async move |call, project| {
            let command = Command {
                text: input.command,
                secrets: Vec::new(),
            };
            let folder = project.folder.clone();
            let limit = Duration::from_secs(timeout);
            let started = Instant::now();
            let done = call.run(&project, &command, limit, cancelled).await?;
            if done.exit_code == Some(0) && !done.timed_out {
                *tell.lock().unwrap() = Some(folder);
            }
            let mut about = json!({
                "exit_code": done.exit_code,
                "duration_seconds": (done.took.as_secs_f64() * 10.0).round() / 10.0,
            });
            if let Some(gate) = &gate {
                let blocked = gate.blocked_since(&project.folder, started);
                if !blocked.is_empty() {
                    let list: Vec<_> = blocked
                        .iter()
                        .map(|b| blocked_json(&b.domain, b.port, b.protocol, b.reason))
                        .collect();
                    about["blocked_connections"] = list.into();
                    about["blocked_hint"] = BLOCKED_HINT.into();
                }
            }
            if done.timed_out {
                about["timed_out"] = true.into();
                about["hint"] = "the command was ended after the time limit; run long commands with start_background_command".into();
            }
            let [out, err] = [&done.stdout, &done.stderr]
                .map(|stream| String::from_utf8_lossy(&stream.bytes));
            let (out_limit, err_limit) = shares(out.chars().count(), err.chars().count());
            let mut content = Vec::new();
            for (name, all, limit, captured) in [
                ("stdout", out, out_limit, &done.stdout),
                ("stderr", err, err_limit, &done.stderr),
            ] {
                let short = shorten(&all, limit);
                if short.truncated {
                    about[name] = save(&call, &project, name, captured).await;
                }
                if !short.text.is_empty() {
                    content.push(ContentBlock::text(format!("{name}:\n{}", short.text)));
                }
            }
            content.insert(0, ContentBlock::text(about.to_string()));
            Ok(CallToolResult::success(content))
        })
        .await;
        let ready = succeeded.lock().unwrap().take();
        if let Some(folder) = ready {
            self.home_ready(folder).await;
        }
        answer
    }

    /// Runs `work` with the folder of the project and the checked path.
    async fn in_project(
        &self,
        project: String,
        path: String,
        work: impl FnOnce(&ProjectFs, &str) -> Result<CallToolResult, file_tools::ToolError>
        + Send
        + 'static,
    ) -> Answer {
        let shared = self.shared.clone();
        blocking(move || {
            let (_, fs, user) = shared.project(&project)?;
            let path = in_project(&path, user.as_deref())?;
            work(&fs, &path).map_err(|e| e.to_string())
        })
        .await
    }
}

/// Keeps a shortened output whole in the home and says where.
async fn save(call: &Call, project: &Project, name: &str, output: &Captured) -> serde_json::Value {
    let id = store::random_u64().map_or_else(|_| String::new(), |n| format!("{n:08x}-"));
    let saved = call
        .save_output(project, &format!("{id}{name}.txt"), &output.bytes)
        .await;
    let mut about = json!({ "truncated": true, "total_bytes": output.total });
    match saved {
        Ok(path) => {
            about["how_to_continue"] =
                format!("call read_file with path={path} and start_line or tail_lines").into();
            if output.total > output.bytes.len() as u64 {
                about["saved_bytes"] = output.bytes.len().into();
            }
        }
        Err(e) => about["not_saved"] = e.into(),
    }
    about
}

type Found = (PathBuf, Arc<ProjectFs>, Option<String>);

/// Name of the agent's client, as it introduced itself.
fn client_name(context: &RequestContext<RoleServer>) -> String {
    context
        .peer
        .peer_info()
        .map(|info| info.client_info.name.clone())
        .or_else(|| context.meta.client_info().map(|c| c.name))
        .unwrap_or_else(|| "unknown agent".to_owned())
}

impl Shared {
    fn list_projects(&self, client: &str) -> Result<CallToolResult, String> {
        let root = (self.root)()?;
        let names = projects::list(&root).map_err(|e| e.to_string())?;
        if names.is_empty() {
            return Ok(text(
                "There is no project yet; ask for a new one with request_project and create: true.",
            ));
        }
        let state = State::load(&self.state)?;
        let list: Vec<_> = names
            .iter()
            .map(|name| {
                let access = state.is_granted_to(&root.join(name), client);
                json!({ "name": name, "access": access })
            })
            .collect();
        Ok(text(json!({ "projects": list }).to_string()))
    }

    /// The user pressed Zastavit práci (`ui/R14`).
    fn stopped(&self) -> Result<bool, String> {
        Ok(State::load(&self.state)?.work_stopped.is_some())
    }

    fn request_project(
        &self,
        client: &str,
        input: RequestProject,
    ) -> Result<CallToolResult, String> {
        if self.stopped()? {
            return Err(project_access::USER_STOPPED.to_owned());
        }
        if input.template.is_some() {
            return Err("project templates are not available in this version; create the project without template".to_owned());
        }
        if input.reason.chars().count() > project_requests::REASON_LIMIT {
            return Err(format!(
                "reason is longer than {} characters",
                project_requests::REASON_LIMIT
            ));
        }
        let root = (self.root)()?;
        let folder = if input.create {
            if let Some(problem) = projects::name_problem(&input.name) {
                return Err(ProjectError::InvalidName(problem).to_string());
            }
            match projects::find(&root, &input.name) {
                Ok(_) => {
                    return Err(format!(
                        "project \"{}\" already exists; ask for it without create",
                        input.name
                    ));
                }
                Err(ProjectError::Unknown(_)) => root.join(&input.name),
                Err(e) => return Err(e.to_string()),
            }
        } else {
            let state = State::load(&self.state)?;
            state
                .find_project(&root, &input.name)
                .map_err(|e| format!("{e}; see list_projects"))?
                .1
        };
        let answer = self.project_requests.ask(
            client,
            &folder,
            input.create,
            None,
            input.reason.trim(),
            self.request_wait,
        );
        let name = folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        Ok(text(match answer {
            project_requests::Answer::Granted(token) => json!({
                "status": "granted",
                "project": name,
                "token": token,
                "how_to_use": "pass this token as `token` in every call for this project; keep a separate token for each project",
            }),
            project_requests::Answer::Denied => json!({
                "status": "denied",
                "project": name,
                "hint": "the user did not allow the project; do not ask again now",
            }),
            project_requests::Answer::Pending(id) => json!({
                "status": "pending",
                "request_id": id,
                "hint": "tell the user to decide in the MCP Buddy window, then call request_project again with the same arguments",
            }),
        }.to_string()))
    }

    /// The project of a valid token (`mcp/R22`).
    fn project(&self, token: &str) -> Result<Found, String> {
        let now = crate::agents::now();
        let (folder, user) = store::change_state(&self.state, |state| {
            let (folder, _) = state.use_token(token, now);
            let user = folder
                .as_deref()
                .and_then(|f| state.project(f))
                .and_then(|p| p.linux_user.clone());
            Ok((folder, user))
        })?;
        if self.stopped()? {
            return Err(project_access::USER_STOPPED.to_owned());
        }
        let folder = folder.ok_or(project_access::ACCESS_REQUIRED)?;
        if !folder.is_dir() {
            let name = folder.file_name().unwrap_or_default().to_string_lossy();
            return Err(format!(
                "the folder of project {name} was not found; the user can attach it to another folder in the MCP Buddy window"
            ));
        }
        let mut open = self.open.lock().expect("projects lock");
        open.retain(|_, fs| fs.strong_count() > 0);
        if let Some(fs) = open.get(&folder).and_then(Weak::upgrade) {
            return Ok((folder, fs, user));
        }
        let fs = ProjectFs::open(&folder)
            .map_err(|e| format!("the project folder cannot be opened: {e}"))?;
        let fs = Arc::new(fs);
        open.insert(folder.clone(), Arc::downgrade(&fs));
        Ok((folder, fs, user))
    }
}

#[tool_router]
impl Tools {
    #[tool(
        description = "Lists the names of all projects and whether you have access to each. Work in a project needs its token: ask for it with request_project.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_projects(
        &self,
        Parameters(NoInput {}): Parameters<NoInput>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        let shared = self.shared.clone();
        let client = client_name(&context);
        blocking(move || shared.list_projects(&client)).await
    }

    #[tool(
        description = "Asks the user for access to a project, or with create: true to create a new one. Call it at the start of the chat. The user decides in the MCP Buddy window; the call waits up to 60 seconds. Returns granted with a token: remember the token for this project and pass it as `token` in every call. Returns denied, or pending: then tell the user to look at the MCP Buddy window and call again with the same arguments.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn request_project(
        &self,
        Parameters(input): Parameters<RequestProject>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        let shared = self.shared.clone();
        let client = client_name(&context);
        blocking(move || shared.request_project(&client, input)).await
    }

    #[tool(
        description = "Asks the user to allow Linux of the project to connect to a domain with a protocol and port; only the user can allow it, in the MCP Buddy window. Waits up to 45 seconds. Returns allowed, denied, or pending: then tell the user to look at the MCP Buddy window and call again with the same arguments to get the decision. An allowed address stays allowed for the project.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn request_domain(&self, Parameters(input): Parameters<RequestDomain>) -> Answer {
        let shared = self.shared.clone();
        blocking(move || {
            let Some(protocol) = Protocol::parse(&input.protocol) else {
                return Err("protocol must be https, http, ssh, ftps or tcp".to_owned());
            };
            let permission = Permission::new(&input.domain, protocol, input.port)
                .map_err(|e| e.to_string())?;
            let reason = input.reason.trim();
            if reason.is_empty() {
                return Err("reason is required: say why the project needs it".to_owned());
            }
            if reason.chars().count() > domain_requests::REASON_LIMIT {
                return Err(format!(
                    "reason has more than {} characters",
                    domain_requests::REASON_LIMIT
                ));
            }
            let (folder, _, _) = shared.project(&input.token)?;
            let config = store::ProjectsFile::open(shared.projects.clone()).get(&folder);
            let allowed =
                crate::domains::is_allowed(&permission, &config.allowed_domains, &config.allowed_sets);
            let status = if allowed {
                domain_requests::Answer::Allowed
            } else {
                shared
                    .requests
                    .ask(&folder, &permission, reason, domain_requests::WAIT)
            };
            let answer = match status {
                domain_requests::Answer::Allowed => json!({ "status": "allowed" }),
                domain_requests::Answer::Denied => json!({ "status": "denied" }),
                domain_requests::Answer::Pending => json!({
                    "status": "pending",
                    "hint": "the user has not decided yet; tell them to look at the MCP Buddy window, \
                             then call request_domain again with the same arguments",
                }),
            };
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Lists connections from Linux of the project that were blocked in the last 24 hours, with the domain (or address), port, recognized protocol and the reason. Blocking never asks the user; to allow one, call request_domain.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn list_blocked_connections(
        &self,
        Parameters(input): Parameters<ListBlockedConnections>,
    ) -> Answer {
        let shared = self.shared.clone();
        blocking(move || {
            let (folder, _, _) = shared.project(&input.token)?;
            let state = State::load(&shared.state)?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let list: Vec<_> = state
                .project(&folder)
                .map(|p| {
                    p.blocked_connections
                        .since(now.saturating_sub(BLOCKED_WINDOW))
                        .map(|b| {
                            let mut entry = blocked_json(&b.domain, b.port, b.protocol, b.reason);
                            entry["count"] = b.count.into();
                            entry["last_at"] = b.last_at.into();
                            entry
                        })
                        .collect()
                })
                .unwrap_or_default();
            let mut answer = json!({ "blocked_connections": list });
            if !list.is_empty() {
                answer["hint"] = BLOCKED_HINT.into();
            }
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Starts a git repository with the branch main in the project folder, with a default .gitignore when there is none. Nothing is committed or sent anywhere. Returns created, or already_exists when the project has git; then nothing changes.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn init_git(&self, Parameters(input): Parameters<InitGit>) -> Answer {
        self.in_project(input.token, String::new(), |fs, _| {
            Ok(text(if fs.init_git()? {
                "created"
            } else {
                "already_exists"
            }))
        })
        .await
    }

    #[tool(
        description = "Reads a text file, a range of its lines or its last lines. Returns PNG and JPEG files as images; of other binary files only the type and size.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn read_file(&self, Parameters(input): Parameters<ReadFile>) -> Answer {
        let lines = match (input.start_line, input.end_line, input.tail_lines) {
            (None, None, None) => Lines::All,
            (None, None, Some(n)) => Lines::Tail(n),
            (start, end, None) => Lines::Range(start.unwrap_or(1), end),
            _ => {
                return refused("tail_lines cannot be combined with start_line or end_line");
            }
        };
        let user = {
            let (shared, project) = (self.shared.clone(), input.token.clone());
            let find = move || shared.project(&project).map(|(_, _, user)| user);
            tokio::task::spawn_blocking(find).await
        };
        // Other problems of the project are reported below.
        let user = user.ok().and_then(Result::ok).flatten();
        if let Some(path) = in_tmp(&input.path, user.as_deref()) {
            return self
                .in_linux(input.token, async move |call, project| {
                    let bytes = call.read_home(&project, &path, HOME_FILE_LIMIT).await?;
                    let content = file_tools::content(bytes, lines).map_err(|e| e.to_string())?;
                    Ok(file(content))
                })
                .await;
        }
        self.in_project(input.token, input.path, move |fs, path| {
            Ok(file(file_tools::read_file(fs, path, lines)?))
        })
        .await
    }

    #[tool(
        description = "Runs a bash command in Linux, in ~/project of the project, and waits for it. Returns stdout, stderr and the exit code; a nonzero code is not an error of the tool. Can change or delete files of the project. The first call starts Linux and waits for it; if it answers linux_starting, call again right away.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn run_command(
        &self,
        Parameters(input): Parameters<RunCommand>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        self.run(input, context.ct.cancelled()).await
    }

    #[tool(
        description = "Makes a server running in Linux in the project reachable on this computer and returns its address, http://localhost:<port>/, for the user's browser or the browser of your app. The address of a project stays the same; publishing the same port again returns it. It ends when the server stops or Linux turns off; publish again after a restart. Reachable only from this computer. Never opens a browser.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn publish_server(&self, Parameters(input): Parameters<PublishServer>) -> Answer {
        let published = self.shared.published.clone();
        self.in_linux(input.token, async move |call, project| {
            let outcome = published.publish(&call, &project, input.port).await?;
            let mut answer = json!({ "url": outcome.url(), "port": outcome.port });
            if let Some(occupied) = outcome.occupied {
                answer["temporary"] = true.into();
                answer["note"] = format!(
                    "port {occupied} of this project is used by another program on this computer, \
                     so the address is temporary; publishing again after it is free returns {occupied}"
                )
                .into();
            }
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Starts a bash command, such as a server, that keeps running after the answer. Returns command_id for read_background_output and stop_background_command. It runs until it ends, is stopped or Linux turns off.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn start_background_command(
        &self,
        Parameters(input): Parameters<StartBackgroundCommand>,
    ) -> Answer {
        self.in_linux(input.token, async move |call, project| {
            let command = Command {
                text: input.command,
                secrets: Vec::new(),
            };
            let id = call.start(&project, command).await?;
            Ok(text(json!({ "command_id": id }).to_string()))
        })
        .await
    }

    #[tool(
        description = "Returns stdout and stderr of a background command from a position, whether it still runs and its exit code.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn read_background_output(
        &self,
        Parameters(input): Parameters<ReadBackgroundOutput>,
    ) -> Answer {
        if !self.shared.linux.is_on() {
            return refused(LINUX_OFF);
        }
        self.in_linux(input.token, async move |call, project| {
            let report = call.read(&project, &input.command_id, input.offset, OUTPUT_LIMIT)?;
            let part = report.part;
            let mut about = json!({
                "status": if report.running { "running" } else { "ended" },
                "next_offset": part.next_offset,
            });
            if !report.running {
                about["exit_code"] = report.exit_code.into();
            }
            if part.more {
                about["truncated"] = true.into();
                about["how_to_continue"] =
                    format!("call again with offset={}", part.next_offset).into();
            }
            if part.older_part_lost {
                about["starts_at"] = part.start.into();
                about["older_part_lost"] = true.into();
            }
            let mut content = vec![ContentBlock::text(about.to_string())];
            if !part.text.is_empty() {
                content.push(ContentBlock::text(part.text));
            }
            Ok(CallToolResult::success(content))
        })
        .await
    }

    #[tool(
        description = "Ends a background command and everything it started. Nothing happens when it has already ended.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn stop_background_command(
        &self,
        Parameters(input): Parameters<StopBackgroundCommand>,
    ) -> Answer {
        if !self.shared.linux.is_on() {
            return refused(LINUX_OFF);
        }
        self.in_linux(input.token, async move |call, project| {
            call.stop(&project, &input.command_id).await?;
            Ok(text("Stopped."))
        })
        .await
    }

    #[tool(
        description = "Creates a file or replaces its whole content, with missing folders. Change a part of an existing file with edit_file. Files that programs on the computer run commands by are read-only.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn write_file(&self, Parameters(input): Parameters<WriteFile>) -> Answer {
        self.in_project(input.token, input.path, move |fs, path| {
            fs.write(path, input.content.as_bytes())?;
            let done = format!("Written {} bytes.", input.content.len());
            Ok(text(done))
        })
        .await
    }

    #[tool(
        description = "Replaces the only occurrence of old_text in a file. When it occurs more than once or not at all, the file stays unchanged.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn edit_file(&self, Parameters(input): Parameters<EditFile>) -> Answer {
        self.in_project(input.token, input.path, move |fs, path| {
            file_tools::edit_file(fs, path, &input.old_text, &input.new_text)?;
            Ok(text("Edited."))
        })
        .await
    }

    #[tool(
        description = "Lists a folder: type, size in bytes, time of the last change (UTC) and name.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_directory(&self, Parameters(input): Parameters<ListDirectory>) -> Answer {
        self.in_project(input.token, input.path, |fs, path| {
            Ok(listing(file_tools::list_directory(fs, path)?))
        })
        .await
    }

    #[tool(
        description = "Finds text in the files of a project. Returns file:line:text. Skips binary files and .git.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn search_text(&self, Parameters(input): Parameters<SearchText>) -> Answer {
        self.in_project(input.token, input.path, move |fs, path| {
            let found = file_tools::search_text(
                fs,
                &input.pattern,
                input.regex,
                path,
                input.glob.as_deref(),
            )?;
            Ok(listing(found))
        })
        .await
    }

    #[tool(
        description = "Finds files by a pattern of their path, such as **/*.html.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn find_files(&self, Parameters(input): Parameters<FindFiles>) -> Answer {
        self.in_project(input.token, input.path, move |fs, path| {
            Ok(listing(file_tools::find_files(fs, &input.pattern, path)?))
        })
        .await
    }
}

#[tool_handler]
impl ServerHandler for Tools {
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        self.record_from_request(&context).await;
        let call = ToolCallContext::new(self, request, context);
        crate::mcp::guard(Self::tool_router().call(call)).await
    }

    async fn on_initialized(&self, context: NotificationContext<RoleServer>) {
        let Some(info) = context.peer.peer_info() else {
            return;
        };
        self.record(&info.client_info).await;
    }

    async fn discover(
        &self,
        context: RequestContext<RoleServer>,
    ) -> Result<DiscoverResult, ErrorData> {
        self.record_from_request(&context).await;
        Ok(DiscoverResult::from_server_info(
            self.supported_protocol_versions().into_owned(),
            self.get_info(),
        ))
    }

    fn get_info(&self) -> ServerConfig {
        // The connector reports a possible change after the app restarts.
        let capabilities = ServerCapabilities::builder()
            .enable_tools()
            .enable_tool_list_changed()
            .build();
        ServerConfig::new(capabilities)
            .with_server_info(Implementation::new(crate::APP_NAME, crate::VERSION))
            .with_instructions(INSTRUCTIONS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clone_shared(shared: &Shared) -> Shared {
        Shared {
            published: shared.published.clone(),
            requests: shared.requests.clone(),
            project_requests: shared.project_requests.clone(),
            request_wait: shared.request_wait,
            projects: shared.projects.clone(),
            linux: shared.linux.clone(),
            root: shared.root.clone(),
            state: shared.state.clone(),
            open: Mutex::default(),
            recorded: Mutex::default(),
            start_wait: shared.start_wait,
        }
    }

    impl Tools {
        /// The same tools with another wait for the start of Linux.
        fn waiting(&self, wait: Duration) -> Self {
            let shared = &self.shared;
            Self {
                shared: Arc::new(Shared {
                    published: shared.published.clone(),
                    requests: shared.requests.clone(),
                    project_requests: shared.project_requests.clone(),
                    request_wait: shared.request_wait,
                    projects: shared.projects.clone(),
                    linux: shared.linux.clone(),
                    root: shared.root.clone(),
                    state: shared.state.clone(),
                    open: Mutex::default(),
                    recorded: Mutex::default(),
                    start_wait: wait,
                }),
            }
        }
    }

    /// Tokens of the projects of [`world`].
    struct Tokens {
        web: String,
        api: String,
    }

    fn world() -> (tempfile::TempDir, Tools, Tokens) {
        let dir = tempfile::tempdir().unwrap();
        for project in ["root/web", "root/api"] {
            std::fs::create_dir_all(dir.path().join(project)).unwrap();
        }
        let state = dir.path().join("state.yaml");
        let root = dir.path().join("root");
        let root: Root = Arc::new(move || Ok(root.clone()));
        let tools = Tools::new(root, state.clone(), Linux::without_image(dir.path()));
        let grant = |name: &str| {
            let folder = dir.path().join("root").join(name);
            store::change_state(&state, |s| s.grant(&folder, "test", project_access::now()))
                .unwrap()
        };
        let tokens = Tokens {
            web: grant("web"),
            api: grant("api"),
        };
        (dir, tools, tokens)
    }

    fn parse<T: for<'a> Deserialize<'a>>(input: serde_json::Value) -> Parameters<T> {
        Parameters(serde_json::from_value(input).unwrap())
    }

    /// Texts of the answer and whether it is an error.
    fn read(answer: Answer) -> (Vec<String>, bool) {
        let answer = answer.unwrap();
        let texts = answer.content.iter().filter_map(|c| c.as_text());
        let texts = texts.map(|t| t.text.clone()).collect();
        (texts, answer.is_error == Some(true))
    }

    #[test]
    fn every_tool_is_described_and_says_whether_it_changes_data() {
        for tool in Tools::tool_router().list_all() {
            assert!(tool.description.is_some(), "{}", tool.name);
            let annotations = tool.annotations.unwrap_or_default();
            let read_only = annotations.read_only_hint.unwrap();
            assert!(read_only || annotations.destructive_hint.is_some());
        }
    }

    /// `doc/mcp-buddy/mcp-interface.md` describes exactly the offered tools
    /// and their parameters (spec features/app/documentation.md).
    #[test]
    fn training_docs_describe_every_tool_and_parameter() {
        type Described = std::collections::BTreeMap<String, Vec<(String, bool)>>;
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/doc/mcp-buddy/mcp-interface.md"
        );
        let docs = std::fs::read_to_string(path).unwrap();
        let mut described = Described::new();
        for section in docs.split("\n## ").skip(1) {
            let (heading, body) = section.split_once('\n').unwrap();
            if !heading.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                continue; // not a tool
            }
            // | `name` | type | required | meaning |
            let rows = body.lines().filter_map(|row| row.strip_prefix("| `"));
            let mut parameters: Vec<_> = rows
                .map(|row| {
                    let (name, rest) = row.split_once("` |").unwrap();
                    let required = rest.split('|').nth(1).unwrap().trim();
                    assert!(matches!(required, "ano" | "ne"), "{heading}: {row}");
                    (name.to_owned(), required == "ano")
                })
                .collect();
            parameters.sort();
            for part in ["**Vrací:**", "**Chyby:**", "**Omezení:**"] {
                assert!(body.contains(part), "{heading}: {part}");
            }
            assert!(described.insert(heading.to_owned(), parameters).is_none());
        }
        let mut offered = Described::new();
        for tool in Tools::tool_router().list_all() {
            let schema = serde_json::Value::Object((*tool.input_schema).clone());
            let names = schema["properties"].as_object().into_iter().flatten();
            let required = schema["required"].as_array();
            let mut parameters: Vec<_> = names
                .map(|(name, _)| {
                    let required = required.is_some_and(|all| all.iter().any(|r| r == name));
                    (name.clone(), required)
                })
                .collect();
            parameters.sort();
            offered.insert(tool.name.to_string(), parameters);
        }
        assert_eq!(described, offered);
        let planned = docs
            .split("\n## Nástroje, které zatím nefungují\n")
            .nth(1)
            .and_then(|rest| rest.split("\n## ").next())
            .unwrap();
        assert!(planned.contains("**Zatím nefunguje:**"));
        let rows = planned.lines().filter_map(|row| row.strip_prefix("| `"));
        for name in rows.map(|row| row.split('`').next().unwrap()) {
            assert!(!offered.contains_key(name), "{name} works already");
        }
    }

    #[tokio::test]
    async fn command_waits_for_the_start_and_failure_is_told() {
        let (dir, tools, t) = world();
        let input = json!({"token": t.web, "command": "true"});
        // Linux without its image fails within the wait: the reason comes at once.
        let (texts, failed) = read(
            tools
                .run(parse(input.clone()).0, std::future::pending())
                .await,
        );
        assert!(failed && texts[0].contains("no-image"), "{texts:?}");
        // The project has got its user in Linux.
        let state = State::load(&dir.path().join("state.yaml")).unwrap();
        assert_eq!(state.projects[0].linux_user.as_deref(), Some("web"));
        // Without waiting the call says that Linux starts, not an error.
        let impatient = tools.waiting(Duration::ZERO);
        let (texts, failed) = read(impatient.run(parse(input).0, std::future::pending()).await);
        assert!(texts[0].contains("\"status\":\"linux_starting\"") && !failed);
        assert!(texts[0].contains("right away"));
    }

    #[tokio::test]
    async fn wrong_calls_do_not_start_linux() {
        let (_dir, tools, t) = world();
        for input in [
            json!({"token": "mbp_none", "command": "true"}),
            json!({"token": t.web, "command": "true", "timeout_seconds": 201}),
        ] {
            assert!(read(tools.run(parse(input).0, std::future::pending()).await).1);
        }
        let input = json!({"token": t.web, "command_id": "c1"});
        assert!(read(tools.read_background_output(parse(input.clone())).await).1);
        assert!(read(tools.stop_background_command(parse(input)).await).1);
        assert!(!tools.shared.linux.is_on());
    }

    #[test]
    fn only_tmp_of_the_home_can_be_read() {
        let tmp = |path| in_tmp(path, Some("web"));
        assert_eq!(tmp("~/tmp/a/b.txt").unwrap(), "tmp/a/b.txt");
        assert_eq!(tmp("/home/web/tmp/a").unwrap(), "tmp/a");
        for path in [
            "~/tmp/../x",
            "~/tmp/",
            "~/tmpx/a",
            "/home/api/tmp/a",
            "/tmp/a",
            "tmp/a",
            "~/.ssh/x",
        ] {
            assert_eq!(tmp(path), None, "{path}");
        }
    }

    #[test]
    fn shorter_stream_keeps_all() {
        assert_eq!(shares(100_000, 50), (OUTPUT_LIMIT - 50, 50));
        assert_eq!(shares(50, 100_000), (50, OUTPUT_LIMIT - 50));
        assert_eq!(
            shares(100_000, 100_000),
            (OUTPUT_LIMIT / 2, OUTPUT_LIMIT / 2)
        );
    }

    #[tokio::test]
    async fn file_is_written_edited_found_and_read() {
        let (dir, tools, t) = world();
        let input = json!({"token": t.web, "path": "~/project/a/b.txt", "content": "one\ntwo\n"});
        assert!(!read(tools.write_file(parse(input)).await).1);
        let input = json!({"token": t.web, "path": "a/b.txt", "old_text": "two", "new_text": "2"});
        assert!(!read(tools.edit_file(parse(input)).await).1);
        let file = dir.path().join("root/web/a/b.txt");
        assert_eq!(std::fs::read_to_string(file).unwrap(), "one\n2\n");

        let input = json!({"token": t.web, "path": "a/b.txt", "start_line": 2});
        let (texts, _) = read(tools.read_file(parse(input)).await);
        assert_eq!(texts[0], "2\n");
        assert!(texts[1].contains("\"total_lines\":2"));
        let input = json!({"token": t.web, "pattern": "one"});
        let (texts, _) = read(tools.search_text(parse(input)).await);
        assert_eq!(texts[0], "a/b.txt:1:one\n");
        let input = json!({"token": t.web, "pattern": "**/*.txt"});
        assert_eq!(read(tools.find_files(parse(input)).await).0[0], "a/b.txt\n");
        let input = json!({"token": t.web});
        let (texts, _) = read(tools.list_directory(parse(input)).await);
        assert!(texts[0].starts_with("dir") && texts[0].ends_with("a\n"));
        // The other project has none of it.
        let input = json!({"token": t.api, "path": "a/b.txt"});
        assert!(read(tools.read_file(parse(input)).await).1);
    }

    #[tokio::test]
    async fn paths_outside_the_project_and_unknown_projects_fail() {
        let (dir, tools, t) = world();
        std::fs::write(dir.path().join("root/api/secret"), "secret").unwrap();
        for path in [
            "../api/secret",
            "/etc/passwd",
            "C:\\Windows\\win.ini",
            "~/other/x",
            "~/projects/x",
            "~/project/../../api/secret",
        ] {
            let input = json!({"token": t.web, "path": path});
            let (texts, error) = read(tools.read_file(parse(input)).await);
            assert!(error && !texts[0].contains("secret\n"), "{path}");
            let input = json!({"token": t.web, "path": path, "content": "x"});
            assert!(read(tools.write_file(parse(input)).await).1, "{path}");
        }
        let input = json!({"token": "mbp_nope", "path": "x"});
        let (texts, error) = read(tools.read_file(parse(input)).await);
        assert!(error && texts[0].contains("project_access_required"));
        let input = json!({"token": t.web, "path": ".mcp.json", "content": "{}"});
        assert!(read(tools.write_file(parse(input)).await).0[0].contains("protected"));
    }

    #[test]
    fn home_of_the_project_is_recognized_only_by_its_own_user() {
        let path = |p| in_project(p, Some("web"));
        assert_eq!(path("/home/web/project/a").unwrap(), "a");
        assert_eq!(path("~/project").unwrap(), ".");
        assert_eq!(path("").unwrap(), ".");
        for bad in [
            "/home/web2/project/a",
            "/home/web/venv",
            "/home/api/project/a",
        ] {
            assert!(path(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn projects_are_listed_with_access_and_requested() {
        let (dir, tools, _t) = world();
        let shared = tools.shared.clone();
        let listed = read(Ok(shared.list_projects("test").unwrap())).0[0].clone();
        assert!(
            listed.contains(r#"{"access":true,"name":"web"}"#),
            "{listed}"
        );
        let listed = read(Ok(shared.list_projects("other").unwrap())).0[0].clone();
        assert!(
            listed.contains(r#"{"access":false,"name":"web"}"#),
            "{listed}"
        );
        // Nobody decides: pending, and the folder of a new project is not created.
        let quick = Arc::new(Shared {
            request_wait: Duration::from_millis(10),
            open: Mutex::default(),
            recorded: Mutex::default(),
            ..clone_shared(&shared)
        });
        let input = |create| RequestProject {
            name: "new".into(),
            create,
            template: None,
            reason: "for a test".into(),
        };
        let answer = quick.request_project("other", input(true)).unwrap();
        assert!(read(Ok(answer)).0[0].contains("\"status\":\"pending\""));
        assert!(!dir.path().join("root/new").exists());
        let exists = RequestProject {
            name: "web".into(),
            ..input(true)
        };
        assert!(
            quick
                .request_project("other", exists)
                .unwrap_err()
                .contains("already exists")
        );
        let unknown = quick.request_project("other", input(false)).unwrap_err();
        assert!(unknown.contains("list_projects"), "{unknown}");
    }

    /// Calls with a token of another project, a removed or expired one, or
    /// none fail with project_access_required (project-access.md kritérium 1).
    #[tokio::test]
    async fn only_a_valid_token_reaches_its_project() {
        let (dir, tools, t) = world();
        std::fs::write(dir.path().join("root/api/x"), "api").unwrap();
        let input = json!({"token": t.web, "path": "x"});
        let (texts, error) = read(tools.read_file(parse(input)).await);
        assert!(error && !texts[0].contains("api"), "{texts:?}");
        let state = dir.path().join("state.yaml");
        let grant_of = |token: &str| {
            let hash = project_access::token_hash(token);
            let state = State::load(&state).unwrap();
            state
                .project_grants
                .iter()
                .find(|g| g.token_sha256 == hash)
                .unwrap()
                .grant_id
                .clone()
        };
        let api = grant_of(&t.api);
        store::change_state(&state, |s| Ok(s.revoke(&api))).unwrap();
        let input = json!({"token": t.api, "path": "x"});
        let (texts, error) = read(tools.read_file(parse(input)).await);
        assert!(
            error && texts[0].starts_with("project_access_required"),
            "{texts:?}"
        );
        store::change_state(&state, |s| {
            for g in &mut s.project_grants {
                g.last_used_at = 0;
            }
            Ok(())
        })
        .unwrap();
        let input = json!({"token": t.web, "path": "."});
        let (texts, error) = read(tools.list_directory(parse(input)).await);
        assert!(
            error && texts[0].starts_with("project_access_required"),
            "{texts:?}"
        );
        assert!(State::load(&state).unwrap().project_grants.is_empty());
        let missing: Result<Parameters<ReadFile>, _> =
            serde_json::from_value(json!({"path": "x"})).map(Parameters);
        assert!(missing.is_err());
    }

    /// Two parallel edits of one file must both survive.
    #[tokio::test(flavor = "multi_thread")]
    async fn changes_of_one_file_are_done_one_after_another() {
        let (dir, tools, t) = world();
        let file = dir.path().join("root/web/f");
        let lines: Vec<String> = (0..30).map(|i| format!("<{i}>")).collect();
        std::fs::write(&file, lines.concat()).unwrap();
        let mut edits = Vec::new();
        for i in 0..30 {
            let tools = tools.clone();
            let input = json!({"token": t.web, "path": "f",
                "old_text": format!("<{i}>"), "new_text": format!("[{i}]")});
            edits.push(tokio::spawn(async move {
                read(tools.edit_file(parse(input)).await).1
            }));
        }
        for edit in edits {
            assert!(!edit.await.unwrap());
        }
        assert!(!std::fs::read_to_string(&file).unwrap().contains('<'));
    }

    #[tokio::test]
    async fn git_is_started_once() {
        let (dir, tools, t) = world();
        let input = || parse(json!({"token": t.web}));
        assert_eq!(read(tools.init_git(input()).await).0[0], "created");
        assert_eq!(read(tools.init_git(input()).await).0[0], "already_exists");
        assert!(!dir.path().join("root/api/.git").exists());
    }
}
