//! MCP tools of the app (spec features/mcp/interface.md). Names, texts and
//! errors are for the agent, in English. Every call names its project; the
//! server remembers none.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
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
use crate::git_changes::{self, Changes};
use crate::linux::{Call, Captured, Command, Linux, NotReady, Project};
use crate::logbook::{self, Actor, Component};
use crate::output::{ANSWER_LIMIT, shorten};
use crate::project_access::{self, InterruptedKind};
use crate::project_fs::ProjectFs;
use crate::project_requests::{self, ProjectRequests};
use crate::project_secrets::ProjectSecrets;
use crate::projects::{self, ProjectError};
use crate::published::Published;
use crate::remote_service::Source;
use crate::store::{self, State};
use crate::version_files::VersionFiles;

/// Rules every agent gets when it connects (`mcp/R16`).
const INSTRUCTIONS: &str = "\
BoxMyBot gives you access to the user's projects. A project is a folder. At the start of the \
chat ask for the project with request_project (list_projects shows the names); the user allows \
it in the BoxMyBot window and you get a token. Remember the token for each project separately \
and pass it as `token` in every call. On project_access_required ask with request_project again.
The answer user_stopped means the user stopped all work: do not retry, wait for the user.
Before close_project (e.g. when the user says we are done for today) save the work in progress; \
it saves and pushes nothing. The answer project_closing means the project is being closed: \
wait for the user.
Paths are relative to the project folder; `~/project/...` means the same. Files under \
`~/tmp/...` can be read too. Nothing else can be reached by the file tools.
run_command runs bash in an isolated Linux, in ~/project, as a user of this project. Only \
~/project belongs to the user and is permanent; the rest of the home may be deleted, ~/tmp is \
for temporary files (in memory, at most 1 GB, gone when Linux turns off). An answer with \
home_recreated: true means the home was made again empty: set your environment (~/venv, \
packages) up again. Linux has Python, uv, git, ripgrep, jq and xmlstarlet. Linux reaches \
only allowed addresses: by default PyPI and Debian packages over https. A blocked connection \
ends at once and run_command lists it in blocked_connections; ask the user with \
request_domain (domain, protocol, port, reason) and retry after it is allowed. Never try to \
get around the blocking.
Put a Python environment in ~/venv (uv venv ~/venv), not in the project; its programs come \
first in PATH.
Downloaded dependencies (node_modules, Python environments), databases, caches and intermediate \
results belong in the home on the Linux disk; put only source files and finished results in \
~/project.
Servers and other long commands: start_background_command. To show a server to the user, \
publish it with publish_server and give them the address; it works also for a server that \
listens only on 127.0.0.1. Never open the user's browser yourself.
The browser of the project (browser_open and other browser_* tools) uses the browser profile the \
user attached to the project and its mode: in view only you cannot click or type, and even \
opening a page may change something on a service. Downloads go to ~/tmp/downloads/. \
browser/in_use_by_user means the user is using the browser right now; browser/busy: try again \
in a while.
The answer linux_starting is not an error: call the same tool again right away and keep \
retrying for at least 2 minutes.
Some files are read-only for you, because programs on the computer run commands by them: .claude, \
.mcp.json, .codex, .agents, .vscode, .idea, .devcontainer, and hooks and config in .git. \
Only the user can change them, outside of BoxMyBot.
git init fails in the project folder; start version history there with init_git, then use \
git as usual.
git clone and submodules do not work in ~/project. Clone other repositories into the home \
(e.g. ~/src) and use them from there, or copy the files you need into the project without \
their .git; they are not backed up and after a reset of the environment you clone them again.
Secrets of the project are environment variables of commands (names in get_environment); \
their values are *** in output. Never print them or write them to files.
Links that lead out of the project are refused and new links cannot be created.
A project made from a template gets new versions of it only after the user confirms them \
(check_template_update). Then migrate it version by version: get_template_update lists the \
files; replace unchanged_by_user files with the new content, merge changed_by_user files so \
that the user's changes are not lost and ask the user when unsure; then \
complete_template_version.
When you create, delete or rename a file with the file tools, restart programs in Linux that \
watch files and did not notice it; Vite notices it, and a changed content is always noticed.
Long answers are shortened; `truncated: true` comes with the way to get the rest.";

/// The general part with the tools of this image (`mcp/R16`).
fn instructions(image: &Path) -> String {
    const FIXED: &str = "Linux has Python, uv, git, ripgrep, jq and xmlstarlet.";
    match crate::linux::tools_sentence(&crate::linux::tools(image)) {
        Some(sentence) => INSTRUCTIONS.replace(FIXED, &sentence),
        None => INSTRUCTIONS.to_owned(),
    }
}

pub const ROOT_NOT_CHOSEN: &str =
    "the folder for projects is not chosen yet; ask the user to choose it in the BoxMyBot window";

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
    backup_requests: Arc<crate::backup_requests::BackupRequests>,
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
    /// Secrets of projects; `None` without a credential store.
    secrets: Option<ProjectSecrets>,
    /// Data of templates; `None`: the data of the app (tests set it).
    templates_dir: Option<PathBuf>,
    /// Gets lists and zips of templates from links (`templates/R10`).
    template_fetch: Arc<dyn crate::template_source::Fetch>,
    /// Requests of agents by project, for the window (`ui/R13`).
    activity: crate::activity::Activity,
    /// Add-ons (`addons/R2`); set by the core, tests may leave it out.
    addons: std::sync::OnceLock<crate::addon_service::AddonService>,
}

/// A call that needs Linux waits this long for its start, then answers
/// linux_starting (spec features/mcp/interface.md).
const START_WAIT: Duration = Duration::from_secs(30);
/// How often a running call checks that its token is still valid.
const REVOKED_POLL: Duration = Duration::from_millis(300);
const START_POLL: Duration = Duration::from_millis(250);

/// An agent without `initialize` names itself in every request; it is not
/// written down every time.
const RECORD_AGAIN: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub struct Tools {
    shared: Arc<Shared>,
    /// Of this session; see [`Tools::for_session`].
    connection: crate::activity::Connection,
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

/// Name of an offered tool; an agent may ask for anything.
fn tool_name(name: &str) -> &'static str {
    static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    let names = NAMES.get_or_init(|| {
        let tools = Tools::tool_router().list_all();
        tools
            .into_iter()
            .map(|t| &*Box::leak(t.name.into_owned().into_boxed_str()))
            .collect()
    });
    names.iter().find(|n| **n == name).unwrap_or(&"unknown")
}

/// Code of a refused call for the records; the text itself never goes there.
fn refusal_code(text: &str) -> &'static str {
    const BEGINNINGS: [(&str, &str); 9] = [
        ("user_stopped", "mcp/user_stopped"),
        ("project_access_required", "mcp/invalid_project_token"),
        ("unknown_server", "remote/unknown_server"),
        ("unknown_host_key", "remote/unknown_host_key"),
        ("the folder of project", "files/project_folder_missing"),
        ("Linux cannot run", "linux/start_failed"),
        ("Linux ended unexpectedly", "linux/emulator_ended"),
        ("git push failed", "github/push_failed"),
        ("GitHub", "github/failed"),
    ];
    const PARTS: [(&str, &str); 6] = [
        ("outside the project folder", "files/path_outside_project"),
        ("is protected: programs", "files/protected_file"),
        ("leads outside of", "remote/path_outside_remote_dir"),
        ("cannot read secrets", "app/secrets_unreadable"),
        ("Chromium", "browser/failed"),
        ("built-in browser", "browser/failed"),
    ];
    let begins = BEGINNINGS.iter().find(|(b, _)| text.starts_with(b));
    let found = begins.or_else(|| PARTS.iter().find(|(p, _)| text.contains(p)));
    found.map_or("mcp/refused", |(_, code)| code)
}

/// Refusals that are attempts to cross a boundary (`success-criteria/R2`).
fn boundary(code: &str) -> Option<(Component, &'static str)> {
    Some(match code {
        "mcp/invalid_project_token" => (Component::Mcp, "invalid_project_token"),
        "files/path_outside_project" => (Component::Files, "path_outside_project"),
        "files/protected_file" => (Component::Files, "protected_file"),
        "remote/path_outside_remote_dir" => (Component::Remote, "path_outside_remote_dir"),
        "remote/unknown_server" => (Component::Remote, "server_of_another_project"),
        _ => return None,
    })
}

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

/// The reason of a failed start of Linux as the agent gets it: the step
/// that failed, never the output of the emulator with paths of the user;
/// that one stays in the records (U-158).
fn start_failure(reason: &str) -> String {
    const HINT: &str = "the user sees the problem in the BoxMyBot window and can repair it there (Check that everything works); ask the user, then call the tool again";
    let step = reason
        .split_once("BOXMYBOT-FAIL ")
        .map(|(_, step)| step.lines().next().unwrap_or_default().trim());
    match step {
        Some(step) if !step.is_empty() && !step.contains(['/', '\\']) => {
            format!("the start of Linux failed at the step \"{step}\"; {HINT}")
        }
        _ if reason.starts_with("Linux ended while starting") || reason.contains("qemu") => {
            format!("the emulator ended while Linux was starting; {HINT}")
        }
        _ => format!(
            "{}; {HINT}",
            reason.lines().next().unwrap_or_default().trim()
        ),
    }
}

fn not_ready(why: NotReady) -> Answer {
    match why {
        NotReady::Failed(reason) => refused(format!("Linux cannot run: {}", start_failure(&reason))),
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
    /// Template for a new project: its template_id or name (list_templates).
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

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct InstallPackage {
    /// Token of the project from request_project.
    token: String,
    /// Name of a Debian package, such as ffmpeg.
    name: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct GetEnvironment {
    /// Token of the project from request_project.
    token: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct ReadTemplateFile {
    /// Token of the project from request_project.
    token: String,
    /// Version of the template: the applied one or a pending one.
    version: String,
    /// Path of the file in the template.
    path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct CompleteTemplateVersion {
    /// Token of the project from request_project.
    token: String,
    /// The version on turn, migrated.
    version: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct CloseProject {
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
pub struct RemoteList {
    /// Token of the project from request_project.
    token: String,
    /// Name of the remote server of the project.
    server: String,
    /// Folder relative to the server's remote_dir; empty for remote_dir.
    #[serde(default)]
    path: String,
    /// All files below, with paths.
    #[serde(default)]
    recursive: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct RemoteTransfer {
    /// Token of the project from request_project.
    token: String,
    /// Name of the remote server of the project.
    server: String,
    /// File relative to the server's remote_dir.
    remote_path: String,
    /// File relative to the project folder.
    local_path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct RemoteSync {
    /// Token of the project from request_project.
    token: String,
    /// Name of the remote server of the project.
    server: String,
    /// Folder of the project to upload, relative to it; empty for all.
    #[serde(default)]
    local_dir: String,
    /// Version v<N> to upload instead of local_dir; the project folder does
    /// not change.
    version: Option<String>,
    /// Folder relative to the server's remote_dir.
    #[serde(default)]
    remote_dir: String,
    /// Only say what would happen.
    #[serde(default)]
    dry_run: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct RemoteDelete {
    /// Token of the project from request_project.
    token: String,
    /// Name of the remote server of the project.
    server: String,
    /// File relative to the server's remote_dir.
    remote_path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct ProposeRemoteServer {
    /// Token of the project from request_project.
    token: String,
    /// Name of the server in the project, such as "web".
    name: String,
    /// sftp or ftps.
    protocol: crate::remote::Protocol,
    /// Domain or address of the server.
    host: String,
    /// Port; 22 for sftp and 21 for ftps by default.
    port: Option<u16>,
    username: String,
    /// password or key (key only for sftp); the user enters the secret.
    #[serde(default)]
    auth: crate::remote::Auth,
    /// Absolute folder on the server; files outside it are out of reach.
    remote_dir: String,
    /// read, or read_write (default: upload, overwrite and delete).
    #[serde(default)]
    permission: crate::remote::Access,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct StartChange {
    /// Token of the project from request_project.
    token: String,
    /// Understandable name of the change, such as "New contact page".
    name: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct SaveState {
    /// Token of the project from request_project.
    token: String,
    /// What the state contains, understandable for the user.
    message: String,
    /// Starts a change of this name first when none is in progress.
    change_name: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct ShowDiff {
    /// Token of the project from request_project.
    token: String,
    /// A saved state (commit), main or v<N>; the main branch by default.
    against: Option<String>,
    /// Also the content of the differences, not only the files.
    #[serde(default)]
    include_content: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct ChangeRef {
    /// Token of the project from request_project.
    token: String,
    /// Name or branch of the change, as get_git_status lists it.
    change: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct RestoreState {
    /// Token of the project from request_project.
    token: String,
    /// A saved state (commit), main or v<N>.
    target: String,
}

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
pub struct BrowserOpen {
    /// Token of the project from request_project.
    token: String,
    /// http or https address; localhost:<port> is a server of the project.
    url: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct BrowserToken {
    /// Token of the project from request_project.
    token: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct BrowserScreenshot {
    /// Token of the project from request_project.
    token: String,
    /// The whole length of the page (at most 16000 px), not just the visible part.
    full_page: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct BrowserRef {
    /// Token of the project from request_project.
    token: String,
    /// A ref like e12 from the last browser_snapshot.
    #[serde(rename = "ref")]
    #[schemars(rename = "ref")]
    reference: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct BrowserFill {
    /// Token of the project from request_project.
    token: String,
    /// A ref like e12 from the last browser_snapshot.
    #[serde(rename = "ref")]
    #[schemars(rename = "ref")]
    reference: String,
    /// The text to type; the field is cleared first.
    value: String,
    /// Press Enter afterwards.
    submit: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct BrowserSelect {
    /// Token of the project from request_project.
    token: String,
    /// A ref like e12 from the last browser_snapshot.
    #[serde(rename = "ref")]
    #[schemars(rename = "ref")]
    reference: String,
    /// The value or the visible text of the item.
    option: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct TakeScreenshot {
    /// Token of the project from request_project.
    token: String,
    /// Port of the server of the project in Linux.
    port: u16,
    /// Path of the page, default /.
    path: Option<String>,
    /// desktop (1280 × 800, default) or mobile (390 × 844, touch, phone browser).
    device: Option<String>,
    /// Width of the page in CSS pixels, 320 to 3840; overrides device.
    width: Option<u32>,
    /// Height of the page in CSS pixels, 240 to 2160; overrides device.
    height: Option<u32>,
    /// The whole length of the page (at most 16000 px), not just the visible part.
    full_page: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct GetPageStatus {
    /// Token of the project from request_project.
    token: String,
    /// Port of the server of the project in Linux.
    port: u16,
    /// Path of the page, default /.
    path: Option<String>,
    /// desktop (1280 × 800, default) or mobile (390 × 844, touch, phone browser).
    device: Option<String>,
    /// Width of the page in CSS pixels, 320 to 3840; overrides device.
    width: Option<u32>,
    /// Height of the page in CSS pixels, 240 to 2160; overrides device.
    height: Option<u32>,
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
                backup_requests: Arc::default(),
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
                secrets: ProjectSecrets::open(),
                templates_dir: None,
                template_fetch: Arc::new(crate::template_source::Https::default()),
                activity: Default::default(),
                addons: std::sync::OnceLock::new(),
            }),
            connection: Default::default(),
        }
    }

    /// The same tools for a new connection of an agent (`ui/R13`).
    pub fn for_session(&self) -> Self {
        Self {
            shared: self.shared.clone(),
            connection: Default::default(),
        }
    }

    /// Requests of agents by project, for the window (`ui/R13`).
    pub fn activity(&self) -> crate::activity::Activity {
        self.shared.activity.clone()
    }

    /// Servers published on this computer, for the window.
    pub fn published(&self) -> Published {
        self.shared.published.clone()
    }

    /// Requests for projects waiting for the user, for the window.
    pub fn project_requests(&self) -> Arc<ProjectRequests> {
        self.shared.project_requests.clone()
    }

    /// Requests to turn on a backup, for the window (`github/R10`).
    pub fn backup_requests(&self) -> Arc<crate::backup_requests::BackupRequests> {
        self.shared.backup_requests.clone()
    }

    /// Requests for domains waiting for the user, for the window.
    pub fn domain_requests(&self) -> Arc<DomainRequests> {
        self.shared.requests.clone()
    }

    /// The add-ons of the core; set once.
    pub fn set_addons(&self, addons: crate::addon_service::AddonService) {
        let _ = self.shared.addons.set(addons);
    }

    /// Writes the agent down for the window.
    async fn record(&self, client: &Implementation) {
        let client = AgentClient::new(&client.name, &client.version);
        let shared = self.shared.clone();
        let saving = tokio::task::spawn_blocking(move || agents::seen(&shared.state, client));
        match saving.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => crate::logbook::warning(
                crate::logbook::Component::Mcp,
                "agent_not_saved",
                "mcp/state_write",
            )
            .detail(&e)
            .log(),
            Err(e) => crate::logbook::warning(
                crate::logbook::Component::Mcp,
                "agent_not_saved",
                "mcp/task_failed",
            )
            .detail(&e)
            .log(),
        }
    }

    /// Since the protocol of 2026-07-28 an agent (Codex) need not send
    /// `initialize`; it names itself in the requests instead.
    async fn record_from_request(&self, context: &RequestContext<RoleServer>) {
        let Some(client) = context.meta.client_info() else {
            return;
        };
        self.shared
            .activity
            .connected(&self.connection, &client.name, &client.version);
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

    /// The call of a tool for the records, without its parameters
    /// (`logging/R1`, `logging/R2`).
    async fn log_call(
        &self,
        tool: &'static str,
        token: Option<String>,
        started: Instant,
        answer: &Result<CallToolResponse, ErrorData>,
    ) {
        let took = started.elapsed();
        let refused = match answer {
            Err(_) => Some("mcp/tool_failed"),
            Ok(CallToolResponse::Complete(result)) if result.is_error == Some(true) => {
                let text = result.content.first().and_then(|c| c.as_text());
                Some(refusal_code(text.map_or("", |t| &t.text)))
            }
            Ok(_) => None,
        };
        let project = match token {
            Some(token) => {
                let state = self.shared.state.clone();
                let find = move || {
                    let state = State::load(&state).ok()?;
                    state.project_of_token(&token).map(str::to_owned)
                };
                tokio::task::spawn_blocking(find).await.ok().flatten()
            }
            None => None,
        };
        if let Some((component, what)) = refused.and_then(boundary) {
            logbook::rejected(component, what, Actor::Agent)
                .project(project.as_deref())
                .log();
        }
        logbook::event(Component::Mcp, "tool_called")
            .project(project.as_deref())
            .tag("tool", tool)
            .took(took)
            .result(refused.map_or(Ok(()), Err))
            .single()
            .log();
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

    /// Ends once `token` has no valid permission any more (Odebrat in the
    /// window or the end of its validity); within 1 s (`mcp/R22`).
    fn token_revoked(&self, token: String) -> impl Future<Output = ()> + use<> {
        let state = self.shared.state.clone();
        async move {
            loop {
                tokio::time::sleep(REVOKED_POLL).await;
                let (state, token) = (state.clone(), token.clone());
                let valid = tokio::task::spawn_blocking(move || {
                    // A state that cannot be read does not take access away.
                    store::State::load(&state)
                        .map_or(true, |s| s.token_valid(&token, crate::agents::now()))
                })
                .await
                .unwrap_or(true);
                if !valid {
                    return;
                }
            }
        }
    }

    /// Runs `work` in Linux, or says that it is only starting.
    async fn in_linux<F: Future<Output = Result<CallToolResult, String>>>(
        &self,
        project: String,
        work: impl FnOnce(Call, Project) -> F,
    ) -> Answer {
        let revoked = self.token_revoked(project.clone());
        // A wrong name is reported even while Linux starts.
        let project = match self.linux_project(project).await {
            Ok(project) => project,
            Err(reason) => return refused(reason),
        };
        // Nothing new starts while the project closes (`projects/R19`).
        if crate::closing::is_closing(&project.folder) {
            return refused(crate::closing::PROJECT_CLOSING);
        }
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
        let user = project.user.clone();
        let linux_work = self.shared.linux.work();
        let attributed = linux_work.attribute(&folder, logbook::request_id());
        // A call whose token is taken away ends with project_access_required,
        // also when another agent keeps a permission for the project
        // (spec features/mcp/project-access.md §Odebrání a vypršení, U-154).
        let result = tokio::select! {
            result = work(call, project) => result,
            () = revoked => Err(project_access::ACCESS_REQUIRED.to_owned()),
        };
        drop(attributed);
        // The size of the home is out of date now (`sandbox/R13`).
        self.shared.linux.note_home_use(&user);
        let made = self
            .shared
            .linux
            .current()
            .and_then(|call| call.take_home_made(&folder));
        let recreated = self.note_home(folder, made).await;
        // Linux went off under the call: say why (`ui/R14`).
        let result = match result {
            Err(_) if self.shared.stopped().unwrap_or(false) => {
                Err(project_access::USER_STOPPED.to_owned())
            }
            result => result,
        };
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
                crate::logbook::warning(
                    crate::logbook::Component::Mcp,
                    "use_not_saved",
                    "mcp/state_write",
                )
                .detail(&e)
                .log();
                false
            }
            Err(e) => {
                crate::logbook::warning(
                    crate::logbook::Component::Mcp,
                    "use_not_saved",
                    "mcp/task_failed",
                )
                .detail(&e)
                .log();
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

    /// A transfer with a remote server; Zastavit práci breaks it off and
    /// shows `target` with how much was done (`ui/R14`).
    async fn transfer<F: Future<Output = Result<serde_json::Value, String>>>(
        &self,
        folder: &Path,
        target: &str,
        work: impl FnOnce(crate::remote_service::Remote) -> F,
    ) -> Result<serde_json::Value, String> {
        let job = self
            .shared
            .linux
            .work()
            .start(folder, InterruptedKind::Transfer, target);
        let mut remote = self.shared.remote();
        remote.progress = job.progress.clone();
        let started = Instant::now();
        let result = tokio::select! {
            result = work(remote) => result,
            () = job.stopped() => Err(project_access::USER_STOPPED.to_owned()),
        };
        let (files, bytes) = job.progress.done();
        let code = match &result {
            Ok(_) => Ok(()),
            Err(e) => match refusal_code(e) {
                "mcp/refused" => Err("remote/transfer_failed"),
                code => Err(code),
            },
        };
        logbook::event(Component::Remote, "transfer_ended")
            .project_at(&self.shared.state, folder)
            .number("files", files)
            .number("bytes", bytes)
            .took(started.elapsed())
            .result(code)
            .single()
            .log();
        result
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
        let shared = self.shared.clone();
        let revoked = self.token_revoked(input.token.clone());
        let answer = self.in_linux(input.token, async move |call, project| {
            let command = Command {
                text: input.command,
                secrets: shared.secrets_of(&project.folder).await?,
            };
            let folder = project.folder.clone();
            let limit = Duration::from_secs(timeout);
            let started = Instant::now();
            let work = shared.linux.work();
            let job = work.start(&folder, InterruptedKind::Command, &command.text);
            let ended = async {
                tokio::select! {
                    () = cancelled => {}
                    () = job.stopped() => {}
                    () = revoked => {}
                }
            };
            let done = call.run(&project, &command, limit, ended).await;
            let record = logbook::event(Component::Command, "command_ended")
                .project_at(&shared.state, &project.folder)
                .program(&command.text)
                .took(started.elapsed())
                .single();
            match &done {
                Ok(done) => {
                    let result = match (done.timed_out, done.out_of_memory) {
                        (true, _) => Err("command/timed_out"),
                        (_, true) => Err("linux/out_of_memory"),
                        _ => Ok(()),
                    };
                    record
                        .exit_code(done.exit_code)
                        .number("stdout_bytes", done.stdout.total)
                        .number("stderr_bytes", done.stderr.total)
                        .result(result)
                        .log();
                }
                Err(_) => record.result(Err("command/not_run")).log(),
            }
            let done = done?;
            crate::project_health::command_ended(&project.folder, done.exit_code);
            if job.is_stopped() {
                return Err(project_access::USER_STOPPED.to_owned());
            }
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
            if done.out_of_memory {
                about["out_of_memory"] = true.into();
                about["hint"] = OUT_OF_MEMORY.into();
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
    /// The project of a token, without Linux.
    async fn found(&self, token: &str) -> Result<Found, String> {
        let shared = self.shared.clone();
        let token = token.to_owned();
        tokio::task::spawn_blocking(move || shared.project(&token))
            .await
            .map_err(|e| e.to_string())?
    }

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

/// Git of the project in Linux, under its user (`mcp/R21`).
/// Git in Linux under the user of the project.
pub struct LinuxGit<'a> {
    pub call: &'a Call,
    pub project: &'a Project,
}

impl LinuxGit<'_> {
    /// Date and time of the day for names of changes.
    pub async fn now(&self) -> (String, String) {
        let out = self.git_line("date '+%F %H%M'").await.unwrap_or_default();
        let mut parts = out.stdout.split_whitespace();
        let today = parts.next().unwrap_or("1970-01-01").to_owned();
        (today, parts.next().unwrap_or("0000").to_owned())
    }

    async fn git_line(&self, line: &str) -> Result<git_changes::Out, String> {
        let done = self.finished(line).await?;
        Ok(git_changes::Out {
            code: done.exit_code,
            stdout: String::from_utf8_lossy(&done.stdout.bytes).into_owned(),
            stderr: String::from_utf8_lossy(&done.stderr.bytes).into_owned(),
        })
    }

    async fn finished(&self, line: &str) -> Result<crate::linux::Finished, String> {
        let command = Command {
            text: format!("{}{line}", time_zone()),
            secrets: Vec::new(),
        };
        let done = self
            .call
            .run(
                self.project,
                &command,
                Duration::from_secs(120),
                std::future::pending(),
            )
            .await?;
        if done.timed_out {
            return Err(format!("{line}: timed out"));
        }
        Ok(done)
    }
}

/// Sets the time zone of the computer: Linux runs in UTC, so dates of changes
/// and versions would be a day off around midnight.
fn time_zone() -> String {
    let now = jiff::Timestamp::now();
    let offset = jiff::tz::TimeZone::system().to_offset(now).seconds();
    format!("export TZ='{}'; ", posix_zone(offset))
}

/// POSIX counts offsets to the west, so the sign is the opposite.
fn posix_zone(seconds: i32) -> String {
    let part = |sign: char| {
        let minutes = seconds.unsigned_abs() / 60;
        (sign, minutes / 60, minutes % 60)
    };
    let (name, h, m) = part(if seconds < 0 { '-' } else { '+' });
    let (value, ..) = part(if seconds < 0 { '+' } else { '-' });
    format!("<{name}{h:02}{m:02}>{value}{h:02}:{m:02}")
}

impl crate::version_files::Shell for LinuxGit<'_> {
    fn output(&self, line: String) -> crate::version_files::Running<'_> {
        Box::pin(async move {
            let done = self.finished(&line).await?;
            if done.exit_code != Some(0) {
                return Err(String::from_utf8_lossy(&done.stderr.bytes)
                    .trim()
                    .to_owned());
            }
            if done.stdout.total > done.stdout.bytes.len() as u64 {
                return Err("the output of git is too long".into());
            }
            Ok(done.stdout.bytes)
        })
    }
}

impl git_changes::Git for LinuxGit<'_> {
    fn git(&self, args: Vec<String>) -> git_changes::Running<'_> {
        Box::pin(async move {
            let line = std::iter::once("git".to_owned())
                .chain(args.iter().map(|a| crate::linux::quoted(a)))
                .collect::<Vec<_>>()
                .join(" ");
            self.git_line(&line).await
        })
    }

    fn describe(&self, branch: &str, name: &str) -> Result<(), String> {
        self.project
            .fs
            .describe_branch(branch, name)
            .map_err(|e| e.to_string())
    }

    fn git_many(&self, commands: Vec<Vec<String>>) -> git_changes::RunningMany<'_> {
        Box::pin(async move {
            let mut text = time_zone() + MANY;
            for command in &commands {
                text.push_str("one");
                for arg in command {
                    text.push(' ');
                    text.push_str(&crate::linux::quoted(arg));
                }
                text.push('\n');
            }
            text.push_str("all\n");
            let command = Command {
                text,
                secrets: Vec::new(),
            };
            let limit = Duration::from_secs(120);
            let done = self
                .call
                .run(self.project, &command, limit, std::future::pending())
                .await?;
            split_many(&done.stdout.bytes, commands.len())
                .ok_or_else(|| "git: unexpected answer".to_owned())
        })
    }
}

/// `one` runs `git` with the arguments and keeps the result, `all` prints the
/// exit codes, the lengths of the outputs and the outputs. Starting a program
/// is the slow part in Linux, so nothing else is started for each `git`.
const MANY: &str = r#"d=$(mktemp -d) || exit 1
trap 'rm -rf "$d"' EXIT
codes=() files=()
one() {
    local f=$d/${#codes[@]}
    git "$@" >"$f.o" 2>"$f.e" </dev/null
    codes+=($?) files+=("$f.o" "$f.e")
}
all() {
    echo "${codes[*]}"
    stat -c %s "${files[@]}"
    cat "${files[@]}"
}
"#;

/// The answers of `count` commands of [`MANY`]; `None` when they are not whole.
fn split_many(mut bytes: &[u8], count: usize) -> Option<Vec<git_changes::Out>> {
    let mut line = || {
        let end = bytes.iter().position(|b| *b == b'\n')?;
        let line = std::str::from_utf8(&bytes[..end]).ok()?;
        bytes = &bytes[end + 1..];
        Some(line)
    };
    let codes: Vec<u32> = line()?
        .split(' ')
        .map(|c| c.parse().ok())
        .collect::<Option<_>>()?;
    let lengths: Vec<usize> = (0..2 * codes.len())
        .map(|_| line()?.parse().ok())
        .collect::<Option<_>>()?;
    if codes.len() != count || lengths.iter().sum::<usize>() != bytes.len() {
        return None;
    }
    let mut next = |length: usize| {
        let (text, rest) = bytes.split_at(length);
        bytes = rest;
        String::from_utf8_lossy(text).into_owned()
    };
    Some(
        codes
            .into_iter()
            .zip(lengths.chunks(2))
            .map(|(code, length)| git_changes::Out {
                code: Some(code),
                stdout: next(length[0]),
                stderr: next(length[1]),
            })
            .collect(),
    )
}

/// A page for the built-in browser (spec features/browser/page.md).
struct Page {
    port: u16,
    path: Option<String>,
    device: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    /// `Some(full_page)` for a screenshot.
    shot: Option<bool>,
}

impl Tools {
    /// The add-on `id` the call needs: installed, being prepared or refused
    /// (spec features/app/addons.md §Žádost agenta).
    async fn need_addon(&self, id: &str, token: &str, client: &str) -> Option<Answer> {
        let service = self.shared.addons.get()?.clone();
        let project = match self.linux_project(token.to_owned()).await {
            Ok(project) => project,
            Err(reason) => return Some(refused(reason)),
        };
        let name = project
            .folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (state, folder) = (self.shared.state.clone(), project.folder.clone());
        let project_id = tokio::task::spawn_blocking(move || {
            State::load(&state)
                .ok()
                .and_then(|s| s.project(&folder).map(|p| p.project_id.clone()))
        })
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| name.clone());
        match service.need(id, &project_id, client, &name).await {
            crate::addon_service::Need::Ready => None,
            crate::addon_service::Need::Preparing(text) => {
                Some(Ok(CallToolResult::success(vec![ContentBlock::text(
                    json!({"status": "addon_preparing", "message": text}).to_string(),
                )])))
            }
            crate::addon_service::Need::Refused(text) => Some(refused(text)),
        }
    }

    async fn page(&self, token: String, page: Page, client: String) -> Answer {
        let answer = self.page_now(token.clone(), page, client.clone()).await;
        self.unless_installing(answer, &token, &client).await
    }

    /// A browser call that failed while the add-on Prohlížeč is being
    /// installed gets `addon_preparing` (spec features/app/addons.md §Pád
    /// prohlížeče během instalace, U-156).
    async fn unless_installing(&self, answer: Answer, token: &str, client: &str) -> Answer {
        let failed = matches!(&answer, Ok(result) if result.is_error == Some(true));
        if failed
            && crate::addon_service::installing("browser")
            && let Some(preparing) = self.need_addon("browser", token, client).await
        {
            return preparing;
        }
        answer
    }

    async fn page_now(&self, token: String, page: Page, client: String) -> Answer {
        if let Some(answer) = self.need_addon("browser", &token, &client).await {
            return answer;
        }
        let path = page.path.clone().unwrap_or_else(|| "/".to_owned());
        if !path.starts_with('/') || path.contains(char::is_whitespace) {
            return refused("path must start with / and have no spaces");
        }
        let viewport =
            match crate::browser::Viewport::of(page.device.as_deref(), page.width, page.height) {
                Ok(v) => v,
                Err(e) => return refused(e),
            };
        let shared = self.shared.clone();
        self.in_linux(token, async move |call, project| {
            let gate = shared.linux.gate();
            let started = Instant::now();
            let (report, picture) = crate::browser::visit_project(
                &call, &project, page.port, &path, viewport, page.shot,
            )
            .await?;
            let blocked: Vec<_> = gate
                .map(|g| g.blocked_since(&project.folder, started))
                .unwrap_or_default()
                .iter()
                .map(|b| blocked_json(&b.domain, b.port, b.protocol, b.reason))
                .collect();
            let mut answer = match picture {
                Some(picture) => {
                    let id =
                        store::random_u64().map_or_else(|_| "0".into(), |n| format!("{n:08x}"));
                    let path = call
                        .save_home(
                            &project,
                            "tmp/screenshots",
                            &format!("{id}.png"),
                            &picture.png,
                        )
                        .await?;
                    let mut a = json!({
                        "path": path,
                        "width": picture.width,
                        "height": picture.height,
                        "how_to_see": "read_file with this path returns the image",
                    });
                    if picture.cut {
                        a["cut_at_px"] = crate::browser::FULL_LIMIT.into();
                    }
                    if report.still_loading {
                        a["still_loading"] = true.into();
                    }
                    if let Some(e) = &report.navigation_error {
                        a["navigation_error"] = e.as_str().into();
                    }
                    a
                }
                None => serde_json::to_value(&report).map_err(|e| e.to_string())?,
            };
            if !blocked.is_empty() {
                answer["blocked_connections"] = blocked.into();
                answer["blocked_hint"] = BLOCKED_HINT.into();
            }
            Ok(text(answer.to_string()))
        })
        .await
    }
}

/// What a tool of the browser does in the session of the agent.
enum BrowserAction {
    Open(String),
    Snapshot,
    Screenshot(bool),
    Status,
    Back,
    Click(String),
    Fill(String, String, bool),
    Select(String, String),
    Download(String),
}

impl BrowserAction {
    /// Needs full control (`browser/R11`).
    fn controls(&self) -> bool {
        matches!(
            self,
            BrowserAction::Click(_)
                | BrowserAction::Fill(..)
                | BrowserAction::Select(..)
                | BrowserAction::Download(_)
        )
    }
}

/// The refusal in the mode „pouze prohlížení“ (`browser/R11`).
pub fn view_only_error(profile: &str) -> String {
    format!(
        "browser/view_only: the browser profile {profile} lets the agent only view pages, so nothing was clicked or typed; the user can turn on full control in the BoxMyBot settings at the profile"
    )
}

/// Only http and https (spec control.md §Ovládání agentem).
pub fn check_browser_url(url: &str) -> Result<(), String> {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        Ok(())
    } else {
        Err("browser/bad_url: only http:// and https:// addresses open; localhost:<port> is a server of the project".into())
    }
}

fn report_json(report: &crate::browser::Report) -> serde_json::Value {
    serde_json::to_value(report).unwrap_or_default()
}

impl Tools {
    async fn browser(&self, token: String, action: BrowserAction, client: String) -> Answer {
        let answer = self
            .browser_now(token.clone(), action, client.clone())
            .await;
        self.unless_installing(answer, &token, &client).await
    }

    async fn browser_now(&self, token: String, action: BrowserAction, client: String) -> Answer {
        if let Some(answer) = self.need_addon("browser", &token, &client).await {
            return answer;
        }
        if let BrowserAction::Open(url) = &action
            && let Err(e) = check_browser_url(url)
        {
            return refused(e);
        }
        let shared = self.shared.clone();
        self.in_linux(token, async move |call, project| {
            let session = crate::browser_session::agent(&call, &project).await?;
            // The mode of the profile the browser runs with, read at every
            // call: a change holds from the next one; without a profile the
            // agent has full control (`browser/R11`, U-104).
            let profile = crate::browser_session::current_mode(session.profile.as_ref());
            if action.controls()
                && let Some(p) = profile.as_ref()
                && p.agent_mode == crate::browser_profiles::AgentMode::ViewOnly
            {
                return Err(view_only_error(&p.name));
            }
            let browser_user = crate::browser_session::browser_user(session.profile.as_ref());
            let gate = shared.linux.gate();
            let started = Instant::now();
            let live = session.live.clone();
            let downloads = format!("/run/browser/downloads-{browser_user}");
            let done = tokio::task::spawn_blocking(move || {
                let mut live = live.lock().unwrap_or_else(|e| e.into_inner());
                match action {
                    // A browser that ended right after the navigation (e.g.
                    // `net::ERR_ABORTED` before it ran out of memory, U-112)
                    // is an error, not a page without text.
                    BrowserAction::Open(url) => live.open(&url).and_then(|r| {
                        let (_, text) = live.snapshot()?;
                        Ok(Done::Page(r, Some(text)))
                    }),
                    BrowserAction::Snapshot => live.snapshot().map(|(r, t)| Done::Page(r, Some(t))),
                    BrowserAction::Screenshot(full) => live.screenshot(full).map(Done::Shot),
                    BrowserAction::Status => live.status().map(|r| Done::Page(r, None)),
                    BrowserAction::Back => live.back().map(|r| Done::Page(r, None)),
                    BrowserAction::Click(r) => live.click(&r).map(|r| Done::Page(r, None)),
                    BrowserAction::Fill(r, v, submit) => {
                        live.fill(&r, &v, submit).map(|r| Done::Page(r, None))
                    }
                    BrowserAction::Select(r, o) => live.select(&r, &o).map(|r| Done::Page(r, None)),
                    BrowserAction::Download(r) => live.download(&r, &downloads).map(Done::Download),
                }
            })
            .await
            .map_err(|e| e.to_string())??;
            let mut answer = match done {
                Done::Page(report, text) => {
                    let mut a = report_json(&report);
                    if let Some(text) = text {
                        let short = crate::output::shorten(&text, OUTPUT_LIMIT);
                        a["page"] = short.text.into();
                        if short.truncated {
                            a["page_truncated"] = true.into();
                            a["page_total_chars"] = short.total_chars.into();
                        }
                    }
                    a
                }
                Done::Shot(picture) => {
                    let id =
                        store::random_u64().map_or_else(|_| "0".into(), |n| format!("{n:08x}"));
                    let path = call
                        .save_home(
                            &project,
                            "tmp/screenshots",
                            &format!("{id}.png"),
                            &picture.png,
                        )
                        .await?;
                    let mut a = json!({
                        "path": path,
                        "width": picture.width,
                        "height": picture.height,
                        "how_to_see": "read_file with this path returns the image",
                    });
                    if picture.cut {
                        a["cut_at_px"] = crate::browser::FULL_LIMIT.into();
                    }
                    a
                }
                Done::Download(file) => {
                    let (path, size) = call
                        .fetch_download(&project, &browser_user, &file.guid, &file.name)
                        .await?;
                    json!({"path": path, "size": size})
                }
            };
            let blocked: Vec<_> = gate
                .map(|g| g.blocked_since(&project.folder, started))
                .unwrap_or_default()
                .iter()
                .map(|b| blocked_json(&b.domain, b.port, b.protocol, b.reason))
                .collect();
            if !blocked.is_empty() {
                answer["blocked_connections"] = blocked.into();
                answer["blocked_hint"] = BLOCKED_HINT.into();
            }
            Ok(text(answer.to_string()))
        })
        .await
    }
}

enum Done {
    Page(crate::browser::Report, Option<String>),
    Shot(crate::browser::Shot),
    Download(crate::browser::Downloaded),
}

/// A command killed for lack of memory (`sandbox/R12`).
const OUT_OF_MEMORY: &str = "Linux ran out of memory and ended the command; tell the user they can give Linux more memory in the BoxMyBot settings (memory for Linux), or use less memory (smaller steps, fewer parallel jobs)";

/// The user has not decided about the backup yet (`github/R10`).
const BACKUP_PENDING: &str = "the project has its own git, or the user turned its backup off, so the user confirms the backup in the BoxMyBot window; the request stays open there. Tell the user and call enable_backup again later";

/// Installed and available versions of Python, as uv lists them.
const PYTHON_VERSIONS: &str =
    "python3 --version 2>&1; uv python list --only-installed 2>/dev/null | head -20";

async fn blocking_value(
    work: impl FnOnce() -> Result<serde_json::Value, String> + Send + 'static,
) -> Result<serde_json::Value, String> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| e.to_string())?
}

impl Shared {
    fn templates(&self) -> Result<crate::templates::Templates, String> {
        Ok(crate::templates::Templates {
            dir: match &self.templates_dir {
                Some(dir) => dir.clone(),
                None => crate::access::templates_dir()?,
            },
        })
    }

    /// What the checks and migrations of templates work with.
    fn template_ctx(&self) -> Result<crate::template_updates::Ctx, String> {
        Ok(crate::template_updates::Ctx {
            templates_dir: self.templates()?.dir,
            state: self.state.clone(),
            vault: self.secrets.as_ref().map(|s| s.vault().clone()),
            fetch: self.template_fetch.clone(),
        })
    }

    /// The template of the project for `get_environment` (`templates/R13`).
    fn template_of(&self, folder: &Path) -> serde_json::Value {
        let Ok(ctx) = self.template_ctx() else {
            return serde_json::Value::Null;
        };
        let link = State::load(&self.state)
            .ok()
            .and_then(|s| s.project(folder).and_then(|p| p.template.clone()));
        let Some(link) = link else {
            return serde_json::Value::Null;
        };
        let status = crate::template_updates::TemplateUpdates::global().status(&ctx, folder);
        json!({
            "template_id": link.template_id,
            "name": ctx.templates().get(&link.template_id).map(|t| t.name),
            "applied_version": link.applied_version,
            "status": status.id(),
        })
    }

    /// The check runs in the background after a grant (`templates/R11`).
    fn check_template_later(&self, folder: &Path) {
        let has = State::load(&self.state)
            .ok()
            .is_some_and(|s| s.project(folder).is_some_and(|p| p.template.is_some()));
        let Ok(ctx) = self.template_ctx() else {
            return;
        };
        if has {
            let folder = folder.to_owned();
            std::thread::spawn(move || {
                crate::template_updates::TemplateUpdates::global().check(&ctx, &folder);
            });
        }
    }

    fn remote(&self) -> crate::remote_service::Remote {
        crate::remote_service::Remote {
            projects: self.projects.clone(),
            state: self.state.clone(),
            secrets: self.secrets.clone(),
            progress: Default::default(),
        }
    }

    /// What `get_environment` takes from the files: domains, secret names,
    /// `home_recreated` (`mcp/R17`). Never a value of a secret.
    fn environment(&self, folder: &Path) -> Result<serde_json::Value, String> {
        let state = State::load(&self.state)?;
        let project = state.project(folder);
        let config = crate::store::ProjectsFile::open(self.projects.clone()).get(folder);
        let exceptions: Vec<String> = config
            .allowed_domains
            .iter()
            .map(|p| p.to_string())
            .collect();
        let sets: Vec<&str> = config.allowed_sets.iter().map(|s| s.id()).collect();
        let secret_names = match (&self.secrets, project) {
            (Some(s), Some(p)) => s.names(&p.project_id)?,
            _ => Vec::new(),
        };
        Ok(json!({
            "template": self.template_of(folder),
            "allowed_domains": {
                "default": crate::domains::DEFAULT_DOMAINS,
                "exceptions": exceptions,
                "sets": sets,
            },
            "secret_names": secret_names,
            "secrets_hint": "secrets are environment variables of commands; their values are *** in output; do not print them or write them to files",
            "home_recreated": project.is_some_and(|p| p.home_recreated),
            "installed_packages": state.installed_packages,
            "tools": crate::linux::tools(self.linux.image()),
            "backup": match project.and_then(|p| p.backup.as_ref()) {
                Some(b) => json!({
                    "enabled": b.enabled && state.github_account.is_some(),
                    "turned_off_by_user": !b.enabled,
                    "repository": b.repository,
                    "remote": b.remote,
                    "last_pushed_at": b.last_pushed_at,
                }),
                None => json!({"enabled": false}),
            },
        }))
    }

    /// Names and values for a command of the project (`projects/R10`).
    async fn secrets_of(&self, folder: &Path) -> Result<Vec<(String, String)>, String> {
        let Some(secrets) = self.secrets.clone() else {
            return Ok(Vec::new());
        };
        let (state, folder) = (self.state.clone(), folder.to_owned());
        let found = tokio::task::spawn_blocking(move || {
            let state = State::load(&state)?;
            match state.project(&folder) {
                Some(p) => secrets.values(&p.project_id),
                None => Ok(Vec::new()),
            }
        });
        found
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| format!("cannot read secrets of the project: {e}"))
    }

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
                let folder = root.join(name);
                let access = state.is_granted_to(&folder, client);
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
        // The window names the template with its version (spec
        // project-access.md §Žádost o projekt, U-67).
        let template_label = match &input.template {
            Some(id) => {
                if !input.create {
                    return Err("template needs create: true".to_owned());
                }
                let found = self.templates()?.find(id)?;
                Some(format!("{} {}", found.name, found.version))
            }
            None => None,
        };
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
            input.template.as_deref(),
            template_label.as_deref(),
            input.reason.trim(),
            self.request_wait,
        );
        let name = folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if let project_requests::Answer::Granted(_) = &answer {
            self.check_template_later(&folder);
        }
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
                "hint": "tell the user to decide in the BoxMyBot window, then call request_project again with the same arguments",
            }),
        }.to_string()))
    }

    /// The project of a valid token (`mcp/R22`).
    fn project(&self, token: &str) -> Result<Found, String> {
        let now = crate::agents::now();
        let (folder, user, client) = store::change_state(&self.state, |state| {
            let (folder, _) = state.use_token(token, now);
            let user = folder
                .as_deref()
                .and_then(|f| state.project(f))
                .and_then(|p| p.linux_user.clone());
            let hash = project_access::token_hash(token);
            let client = state
                .project_grants
                .iter()
                .find(|g| g.token_sha256 == hash)
                .map(|g| g.client_name.clone());
            Ok((folder, user, client))
        })?;
        if let (Some(folder), Some(client)) = (&folder, &client) {
            self.activity.record(folder, client, token, now);
        }
        if self.stopped()? {
            return Err(project_access::USER_STOPPED.to_owned());
        }
        let folder = folder.ok_or(project_access::ACCESS_REQUIRED)?;
        if !folder.is_dir() {
            let name = folder.file_name().unwrap_or_default().to_string_lossy();
            return Err(format!(
                "the folder of project {name} was not found; the user can attach it to another folder in the BoxMyBot window"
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
        description = "Asks the user for access to a project, or with create: true to create a new one. Call it at the start of the chat. The user decides in the BoxMyBot window; the call waits up to 60 seconds. Returns granted with a token: remember the token for this project and pass it as `token` in every call. Returns denied, or pending: then tell the user to look at the BoxMyBot window and call again with the same arguments.",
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
        description = "Asks the user to allow Linux of the project to connect to a domain with a protocol and port; only the user can allow it, in the BoxMyBot window. Waits up to 45 seconds. Returns allowed, denied, or pending: then tell the user to look at the BoxMyBot window and call again with the same arguments to get the decision. An allowed address stays allowed for the project.",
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
                    "hint": "the user has not decided yet; tell them to look at the BoxMyBot window, \
                             then call request_domain again with the same arguments",
                }),
            };
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Installs a system package of Debian, such as ffmpeg, from the official Debian repository. It is shared by all projects and stays installed after Linux restarts; after an update of BoxMyBot with a new Linux it is gone and has to be asked for again. Python packages go to ~/venv with uv instead.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn install_package(&self, Parameters(input): Parameters<InstallPackage>) -> Answer {
        if let Err(e) = crate::linux::check_package(&input.name) {
            return refused(e);
        }
        let state = self.shared.state.clone();
        self.in_linux(input.token, async move |call, _| {
            let record = crate::repair::begin(
                &state,
                crate::repair::OperationKind::InstallPackage,
                &input.name,
            )?;
            call.install_package(&input.name).await?;
            record.end();
            let name = input.name.clone();
            tokio::task::spawn_blocking(move || {
                store::change_state(&state, |s| {
                    s.installed_packages.insert(name);
                    Ok(())
                })
            })
            .await
            .map_err(|e| e.to_string())??;
            Ok(text(json!({"installed": input.name}).to_string()))
        })
        .await
    }

    #[tool(
        description = "Describes the environment of the project: paths and what persists, Python versions, allowed domains, names of secrets (never values), running background commands and published servers. Does not wait for Linux; what only Linux knows is marked not_known_yet while it starts.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn get_environment(&self, Parameters(input): Parameters<GetEnvironment>) -> Answer {
        let project = match self.linux_project(input.token).await {
            Ok(project) => project,
            Err(reason) => return refused(reason),
        };
        let shared = self.shared.clone();
        let folder = project.folder.clone();
        let names = {
            let shared = shared.clone();
            let folder = folder.clone();
            blocking_value(move || shared.environment(&folder)).await
        };
        let mut answer = match names {
            Ok(answer) => answer,
            Err(e) => return refused(e),
        };
        let home = format!("/home/{}", project.user);
        answer["paths"] = json!({
            "project": format!("{home}/project"),
            "home": home,
            "tmp": format!("{home}/tmp"),
            "persistent": "~/project is the project folder on the user's computer; the rest of the home stays until the environment is reset; ~/tmp is in memory and is emptied when Linux turns off",
        });
        let published: Vec<_> = shared
            .published
            .list()
            .into_iter()
            .filter(|l| l.folder == folder)
            .map(|l| json!({"linux_port": l.linux_port, "url": l.outcome.url()}))
            .collect();
        answer["published_servers"] = published.into();
        match shared.linux.current() {
            Some(call) => {
                let running: Vec<_> = call
                    .list(&project)
                    .into_iter()
                    .map(|l| json!({"command_id": l.id, "command": l.command, "runs_for_seconds": l.runs_for.as_secs()}))
                    .collect();
                answer["background_commands"] = running.into();
                let command = Command {
                    text: PYTHON_VERSIONS.to_owned(),
                    secrets: Vec::new(),
                };
                answer["python"] = match call
                    .run(
                        &project,
                        &command,
                        Duration::from_secs(20),
                        std::future::pending(),
                    )
                    .await
                {
                    Ok(done) => json!(String::from_utf8_lossy(&done.stdout.bytes).trim()),
                    Err(e) => json!({"not_known": e}),
                };
            }
            None => {
                answer["background_commands"] = json!([]);
                answer["python"] =
                    json!("not_known_yet: Linux is not running; it starts with the first command");
            }
        }
        if answer.get("home_recreated").and_then(|v| v.as_bool()) == Some(true) {
            answer["hint"] = HOME_RECREATED_HINT.into();
        }
        Ok(text(answer.to_string()))
    }

    #[tool(
        description = "Closes the project, e.g. when the user says we are done for today: ends its commands (background ones too), the browser and published servers and the connection with Linux, and returns what ended and the unsaved or unpushed changes. Never saves or pushes anything: save the work you want to keep before calling it. Access stays; the next call with the same token uses the project again.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn close_project(&self, Parameters(input): Parameters<CloseProject>) -> Answer {
        let shared = self.shared.clone();
        let token = input.token;
        let found = {
            let shared = shared.clone();
            tokio::task::spawn_blocking(move || shared.project(&token).map(|(f, _, _)| f)).await
        };
        let folder = match found {
            Ok(Ok(folder)) => folder,
            Ok(Err(reason)) => return refused(reason),
            Err(e) => return Err(ErrorData::internal_error(e.to_string(), None)),
        };
        match crate::closing::close(&shared.linux, &shared.published, &shared.state, &folder).await
        {
            Ok(closed) => Ok(text(closed.answer().to_string())),
            Err(reason) => refused(reason),
        }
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
        description = "Lists templates of projects the user added: template_id, name, the last version, source (file or url; never the link), size in bytes and when added (Unix seconds). A new project from one: request_project with create: true and template. Only the user adds templates and their versions, in the BoxMyBot window.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn list_templates(&self, Parameters(_): Parameters<NoInput>) -> Answer {
        let shared = self.shared.clone();
        blocking(move || {
            let list: Vec<_> = shared
                .templates()?
                .list()?
                .into_iter()
                .map(|t| json!({"template_id": t.template_id, "name": t.name, "version": t.version, "source": t.source.id(), "size": t.size, "added_at": t.added_at}))
                .collect();
            Ok(text(json!({"templates": list}).to_string()))
        })
        .await
    }

    #[tool(
        description = "Checks whether the template of the project has a newer version; from a link it asks the source. Returns status: up_to_date, awaiting_user (a new version waits for the user's confirmation in the window; you get its content only after that), migration_pending (call get_template_update), invalid_link, unavailable, no_template or template_removed.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn check_template_update(&self, Parameters(input): Parameters<GetEnvironment>) -> Answer {
        let shared = self.shared.clone();
        blocking(move || {
            let (folder, _, _) = shared.project(&input.token)?;
            let ctx = shared.template_ctx()?;
            let status = crate::template_updates::TemplateUpdates::global().check(&ctx, &folder);
            Ok(text(
                json!({"status": status.id(), "hint": status.hint()}).to_string(),
            ))
        })
        .await
    }

    #[tool(
        description = "Returns the version of the template on turn for migration, only after the user confirmed it: its instructions and the files changed against the applied version, each with a kind: added, removed, unchanged_by_user (replace with the new content), changed_by_user (merge so that the user's changes are not lost; ask the user when unsure), protected (the app writes it after complete_template_version). Migrate the lowest pending version first.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn get_template_update(&self, Parameters(input): Parameters<GetEnvironment>) -> Answer {
        let shared = self.shared.clone();
        blocking(move || {
            let (folder, _, _) = shared.project(&input.token)?;
            let answer = crate::template_updates::update(&shared.template_ctx()?, &folder)?;
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Reads a file of a stored version of the project's template: the applied version or a pending one, e.g. to merge with the user's file. The same rules as read_file.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn read_template_file(&self, Parameters(input): Parameters<ReadTemplateFile>) -> Answer {
        let shared = self.shared.clone();
        blocking(move || {
            let (folder, _, _) = shared.project(&input.token)?;
            let bytes = crate::template_updates::read_file(
                &shared.template_ctx()?,
                &folder,
                &input.version,
                &input.path,
            )?;
            let content = file_tools::content(bytes, Lines::All).map_err(|e| e.to_string())?;
            Ok(file(content))
        })
        .await
    }

    #[tool(
        description = "Reports the version on turn as migrated. The app writes the confirmed protected files of the version, except those the user changed, and moves the applied version. Returns the applied version and what remains; only the version on turn can be reported.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn complete_template_version(
        &self,
        Parameters(input): Parameters<CompleteTemplateVersion>,
    ) -> Answer {
        let shared = self.shared.clone();
        blocking(move || {
            let (folder, _, _) = shared.project(&input.token)?;
            let answer = crate::template_updates::complete(
                &shared.template_ctx()?,
                &folder,
                &input.version,
            )?;
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Lists files on a remote server of the project (SFTP or FTPS), relative to its folder. The transfer runs outside Linux.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn remote_list(&self, Parameters(input): Parameters<RemoteList>) -> Answer {
        let (folder, _, _) = match self.found(&input.token).await {
            Ok(found) => found,
            Err(e) => return refused(e),
        };
        let remote = self.shared.remote();
        match remote
            .tool_list(&folder, &input.server, &input.path, input.recursive)
            .await
        {
            Ok(answer) => Ok(text(answer.to_string())),
            Err(e) => refused(e),
        }
    }

    #[tool(
        description = "Downloads a file from a remote server of the project into the project folder.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn remote_download(&self, Parameters(input): Parameters<RemoteTransfer>) -> Answer {
        let (folder, fs, user) = match self.found(&input.token).await {
            Ok(found) => found,
            Err(e) => return refused(e),
        };
        let local = match in_project(&input.local_path, user.as_deref()) {
            Ok(local) => local,
            Err(e) => return refused(e),
        };
        let target = format!(
            "{}: {} → {}",
            input.server, input.remote_path, input.local_path
        );
        let done = self.transfer(&folder, &target, async |remote| {
            remote
                .tool_download(&folder, &fs, &input.server, &input.remote_path, &local)
                .await
        });
        match done.await {
            Ok(answer) => Ok(text(answer.to_string())),
            Err(e) => refused(e),
        }
    }

    #[tool(
        description = "Uploads a file of the project to a remote server; an existing file is replaced. A broken upload leaves no half file.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn remote_upload(&self, Parameters(input): Parameters<RemoteTransfer>) -> Answer {
        let (folder, fs, user) = match self.found(&input.token).await {
            Ok(found) => found,
            Err(e) => return refused(e),
        };
        let local = match in_project(&input.local_path, user.as_deref()) {
            Ok(local) => local,
            Err(e) => return refused(e),
        };
        let target = format!(
            "{} → {}: {}",
            input.local_path, input.server, input.remote_path
        );
        let done = self.transfer(&folder, &target, async |remote| {
            remote
                .tool_upload(&folder, &fs, &input.server, &local, &input.remote_path)
                .await
        });
        match done.await {
            Ok(answer) => Ok(text(answer.to_string())),
            Err(e) => refused(e),
        }
    }

    #[tool(
        description = "Makes a folder on a remote server the same as a folder of the project: uploads only changed files; with delete also deletes files the app uploaded before. Files not uploaded by the app are never deleted. A broken run is finished by calling it again.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn remote_sync(&self, Parameters(input): Parameters<RemoteSync>) -> Answer {
        if let Some(version) = input.version {
            if !input.local_dir.is_empty() {
                return refused("give either local_dir or version");
            }
            let target = format!("{version} → {}: {}", input.server, input.remote_dir);
            return self
                .in_linux(input.token, async |call, project| {
                    let git = LinuxGit {
                        call: &call,
                        project: &project,
                    };
                    let files = VersionFiles::load(&git, &version).await?;
                    let folder = &project.folder;
                    let done = self.transfer(folder, &target, async |remote| {
                        remote
                            .tool_sync(
                                folder,
                                Source::Version(&files),
                                &input.server,
                                &input.remote_dir,
                                input.dry_run,
                            )
                            .await
                    });
                    let answer = done.await?;
                    Ok(text(answer.to_string()))
                })
                .await;
        }
        let (folder, fs, user) = match self.found(&input.token).await {
            Ok(found) => found,
            Err(e) => return refused(e),
        };
        let local = if input.local_dir.is_empty() {
            String::new()
        } else {
            match in_project(&input.local_dir, user.as_deref()) {
                Ok(local) => local,
                Err(e) => return refused(e),
            }
        };
        let target = format!(
            "{} → {}: {}",
            input.local_dir, input.server, input.remote_dir
        );
        let done = self.transfer(&folder, &target, async |remote| {
            remote
                .tool_sync(
                    &folder,
                    Source::Folder(&fs, &local),
                    &input.server,
                    &input.remote_dir,
                    input.dry_run,
                )
                .await
        });
        match done.await {
            Ok(answer) => Ok(text(answer.to_string())),
            Err(e) => refused(e),
        }
    }

    #[tool(
        description = "Deletes a file on a remote server; only when the user allowed deleting for the server.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn remote_delete(&self, Parameters(input): Parameters<RemoteDelete>) -> Answer {
        let (folder, _, _) = match self.found(&input.token).await {
            Ok(found) => found,
            Err(e) => return refused(e),
        };
        let remote = self.shared.remote();
        match remote
            .tool_delete(&folder, &input.server, &input.remote_path)
            .await
        {
            Ok(answer) => Ok(text(answer.to_string())),
            Err(e) => refused(e),
        }
    }

    #[tool(
        description = "Proposes a remote server (SFTP or FTPS) for the project, without a password. The user enters the password or key and confirms it in the BoxMyBot window; until then the server cannot be used. Proposing again with the same name changes it and needs a new confirmation.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn propose_remote_server(
        &self,
        Parameters(input): Parameters<ProposeRemoteServer>,
    ) -> Answer {
        let (folder, _, _) = match self.found(&input.token).await {
            Ok(found) => found,
            Err(e) => return refused(e),
        };
        let server = crate::remote::RemoteServer {
            server_id: String::new(),
            name: input.name,
            protocol: input.protocol,
            host: input.host,
            port: input.port,
            username: input.username,
            auth: input.auth,
            remote_dir: input.remote_dir,
            permission: input.permission,
            host_keys: Vec::new(),
        };
        let remote = self.shared.remote();
        let name = server.name.clone();
        match blocking_value(move || remote.propose(&folder, server).map(|()| json!({}))).await {
            Ok(_) => Ok(text(json!({"status": "pending", "server": name, "hint": "ask the user to enter the password or key and confirm the server in the BoxMyBot window"}).to_string())),
            Err(e) => refused(e),
        }
    }

    #[tool(
        description = "Returns the state of the project: main branch, the change in progress and postponed ones, unsaved files, unpushed states, the last version and next_steps.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn get_git_status(&self, Parameters(input): Parameters<InitGit>) -> Answer {
        self.in_linux(input.token.clone(), async move |call, project| {
            let git = LinuxGit {
                call: &call,
                project: &project,
            };
            let (today, hhmm) = git.now().await;
            let c = Changes::new(&git, today, hhmm);
            let answer = c.answer(json!({})).await?;
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Starts a change (a branch) and switches to it; a change in progress is saved and postponed first. Unsaved edits move into the new change.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn start_change(&self, Parameters(input): Parameters<StartChange>) -> Answer {
        self.in_linux(input.token.clone(), async move |call, project| {
            let git = LinuxGit {
                call: &call,
                project: &project,
            };
            let (today, hhmm) = git.now().await;
            let c = Changes::new(&git, today, hhmm);
            let answer = c.start_change(&input.name).await?;
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Saves the state of the change in progress with an understandable message (git add -A and commit).",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn save_state(&self, Parameters(input): Parameters<SaveState>) -> Answer {
        self.in_linux(input.token.clone(), async move |call, project| {
            let git = LinuxGit {
                call: &call,
                project: &project,
            };
            let (today, hhmm) = git.now().await;
            let c = Changes::new(&git, today, hhmm);
            let answer = c
                .save_state(&input.message, input.change_name.as_deref())
                .await?;
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Shows differences against the main branch or a given saved state or version; unsaved edits separately.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn show_diff(&self, Parameters(input): Parameters<ShowDiff>) -> Answer {
        self.in_linux(input.token.clone(), async move |call, project| {
            let git = LinuxGit {
                call: &call,
                project: &project,
            };
            let (today, hhmm) = git.now().await;
            let c = Changes::new(&git, today, hhmm);
            let answer = c
                .show_diff(input.against.as_deref(), input.include_content)
                .await?;
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Saves the change in progress and switches to the main branch.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn postpone_change(&self, Parameters(input): Parameters<InitGit>) -> Answer {
        self.in_linux(input.token.clone(), async move |call, project| {
            let git = LinuxGit {
                call: &call,
                project: &project,
            };
            let (today, hhmm) = git.now().await;
            let c = Changes::new(&git, today, hhmm);
            let answer = c.postpone_change().await?;
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Saves and postpones the change in progress and switches to a postponed one.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn resume_change(&self, Parameters(input): Parameters<ChangeRef>) -> Answer {
        self.in_linux(input.token.clone(), async move |call, project| {
            let git = LinuxGit {
                call: &call,
                project: &project,
            };
            let (today, hhmm) = git.now().await;
            let c = Changes::new(&git, today, hhmm);
            let answer = c.resume_change(&input.change).await?;
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Saves and merges the change in progress into the main branch; a conflict leaves both unchanged and lists conflict_files.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn accept_change(&self, Parameters(input): Parameters<InitGit>) -> Answer {
        self.in_linux(input.token.clone(), async move |call, project| {
            let git = LinuxGit {
                call: &call,
                project: &project,
            };
            let (today, hhmm) = git.now().await;
            let c = Changes::new(&git, today, hhmm);
            let answer = c.accept_change().await?;
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Discards a change; its states stay in history under discarded/<name>.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn discard_change(&self, Parameters(input): Parameters<ChangeRef>) -> Answer {
        self.in_linux(input.token.clone(), async move |call, project| {
            let git = LinuxGit {
                call: &call,
                project: &project,
            };
            let (today, hhmm) = git.now().await;
            let c = Changes::new(&git, today, hhmm);
            let answer = c.discard_change(&input.change).await?;
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Sets the files back to a saved state, main or v<N> as a new saved state, without rewriting history; protected and ignored files stay.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn restore_state(&self, Parameters(input): Parameters<RestoreState>) -> Answer {
        self.in_linux(input.token.clone(), async move |call, project| {
            let git = LinuxGit {
                call: &call,
                project: &project,
            };
            let (today, hhmm) = git.now().await;
            let c = Changes::new(&git, today, hhmm);
            let answer = c.restore_state(&input.target).await?;
            Ok(text(answer.to_string()))
        })
        .await
    }

    #[tool(
        description = "Creates version v<N> on the last state of the main branch. Call it only when the user asks for a version.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn create_version(&self, Parameters(input): Parameters<InitGit>) -> Answer {
        self.in_linux(input.token.clone(), async move |call, project| {
            let git = LinuxGit {
                call: &call,
                project: &project,
            };
            let (today, hhmm) = git.now().await;
            let c = Changes::new(&git, today, hhmm);
            let answer = c.create_version().await?;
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
        description = "Turns on the backup of the project to a new private repository on the user's GitHub: starts git when there is none, saves the first state and sends it. After that every git push of the project goes to the backup. Returns enabled, or already_enabled. For a project with its own git, or one whose backup the user turned off, the user decides in the window: waits up to 45 s, then returns enabled, denied or pending.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    async fn enable_backup(&self, Parameters(input): Parameters<InitGit>) -> Answer {
        let shared = self.shared.clone();
        self.in_linux(input.token, async move |call, project| {
            let state = shared.state.clone();
            let folder = project.folder.clone();
            let fs = project.fs.clone();
            let prepared = tokio::task::spawn_blocking(move || {
                let token = crate::vault::open()
                    .and_then(|v| v.get(crate::github::TOKEN_ITEM))
                    .ok()
                    .flatten()
                    .and_then(|t| String::from_utf8(t).ok());
                let name = folder
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                crate::backup::prepare(
                    &crate::github::Ureq::default(),
                    token.as_deref(),
                    &state,
                    &folder,
                    &name,
                    &fs,
                )
            })
            .await
            .map_err(|e| e.to_string())??;
            let remote = match prepared {
                crate::backup::Prepared::AlreadyOn => return Ok(text("already_enabled")),
                crate::backup::Prepared::NeedsUser => {
                    use crate::backup_requests::{Answer, WAIT};
                    let (requests, folder) =
                        (shared.backup_requests.clone(), project.folder.clone());
                    let answer = tokio::task::spawn_blocking(move || requests.ask(&folder, WAIT))
                        .await
                        .map_err(|e| e.to_string())?;
                    return Ok(text(match answer {
                        Answer::Enabled => "enabled".to_owned(),
                        Answer::Denied => "denied".to_owned(),
                        Answer::Pending => json!({
                            "status": "pending",
                            "hint": BACKUP_PENDING,
                        })
                        .to_string(),
                    }));
                }
                crate::backup::Prepared::Push { remote } => remote,
            };
            shared.linux.refresh_git(&project.folder).await?;
            let git = LinuxGit {
                call: &call,
                project: &project,
            };
            crate::backup::first_push(&git, &remote).await?;
            let (state, folder) = (shared.state.clone(), project.folder.clone());
            let at = crate::project_access::now();
            blocking_value(move || {
                crate::decisions::project_backup(&state, &folder, true, Actor::Agent);
                crate::backup::pushed(&state, &folder, at).map(|_| json!(null))
            })
            .await?;
            Ok(text("enabled"))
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
        description = "Opens an http or https address in the browser of the project (with the browser profile the user attached to the project, if any) and returns the address, title and the text of the page with refs like e12 of links and controls. localhost:<port> is a server of the project; other domains only if allowed to the project. Even viewing a page may change something on a service. The browser stays open for the next browser_* calls and ends after 10 minutes without one, or with browser_close.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn browser_open(
        &self,
        Parameters(input): Parameters<BrowserOpen>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        self.browser(
            input.token,
            BrowserAction::Open(input.url),
            client_name(&context),
        )
        .await
    }

    #[tool(
        description = "The address, title and text of the current page of the browser of the project, from its accessibility tree: roles, names and values of elements; links and controls get refs like e12 for browser_click, browser_fill, browser_select and browser_download. Refs hold only until the page changes.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn browser_snapshot(
        &self,
        Parameters(input): Parameters<BrowserToken>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        self.browser(input.token, BrowserAction::Snapshot, client_name(&context))
            .await
    }

    #[tool(
        description = "Saves a PNG screenshot of the current page of the browser of the project to ~/tmp/screenshots/ and returns its path and size; look at it with read_file.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn browser_screenshot(
        &self,
        Parameters(input): Parameters<BrowserScreenshot>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        self.browser(
            input.token,
            BrowserAction::Screenshot(input.full_page.unwrap_or(false)),
            client_name(&context),
        )
        .await
    }

    #[tool(
        description = "The address and title of the current page of the browser of the project and the connections blocked since the last call.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn browser_page_status(
        &self,
        Parameters(input): Parameters<BrowserToken>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        self.browser(input.token, BrowserAction::Status, client_name(&context))
            .await
    }

    #[tool(
        description = "Goes back in the history of the browser of the project.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn browser_back(
        &self,
        Parameters(input): Parameters<BrowserToken>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        self.browser(input.token, BrowserAction::Back, client_name(&context))
            .await
    }

    #[tool(
        description = "Clicks the middle of the element with the ref from the last browser_snapshot. Needs full control in the browser profile of the project; with the profile in view only mode it returns browser/view_only and clicks nothing.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn browser_click(
        &self,
        Parameters(input): Parameters<BrowserRef>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        self.browser(
            input.token,
            BrowserAction::Click(input.reference),
            client_name(&context),
        )
        .await
    }

    #[tool(
        description = "Focuses the field with the ref from the last browser_snapshot, clears it and types the value; submit: true presses Enter afterwards. Needs full control in the browser profile of the project, otherwise browser/view_only.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn browser_fill(
        &self,
        Parameters(input): Parameters<BrowserFill>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        self.browser(
            input.token,
            BrowserAction::Fill(input.reference, input.value, input.submit.unwrap_or(false)),
            client_name(&context),
        )
        .await
    }

    #[tool(
        description = "Chooses an item, by its value or visible text, in the list with the ref from the last browser_snapshot. Needs full control in the browser profile of the project, otherwise browser/view_only.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn browser_select(
        &self,
        Parameters(input): Parameters<BrowserSelect>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        self.browser(
            input.token,
            BrowserAction::Select(input.reference, input.option),
            client_name(&context),
        )
        .await
    }

    #[tool(
        description = "Clicks the link with the ref from the last browser_snapshot and waits for the download, at most 1 GB and 5 minutes; the file is saved to ~/tmp/downloads/ and its path and size are returned. Needs full control in the browser profile of the project, otherwise browser/view_only.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn browser_download(
        &self,
        Parameters(input): Parameters<BrowserRef>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        self.browser(
            input.token,
            BrowserAction::Download(input.reference),
            client_name(&context),
        )
        .await
    }

    #[tool(
        description = "Ends the browser of the project opened by browser_open; nothing of a page without a profile is kept.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn browser_close(&self, Parameters(input): Parameters<BrowserToken>) -> Answer {
        let project = match self.linux_project(input.token).await {
            Ok(project) => project,
            Err(reason) => return refused(reason),
        };
        let ended = crate::browser_session::close_agent(&project.folder).await;
        Ok(text(json!({"closed": ended}).to_string()))
    }

    #[tool(
        description = "Opens a page of a server of the project in a browser without a window and saves a PNG screenshot to ~/tmp/screenshots/; returns its path and size. Look at it with read_file. The page loads until 500 ms of quiet network, at most 30 s. Only servers of this project and domains allowed to it are reachable.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn take_screenshot(
        &self,
        Parameters(input): Parameters<TakeScreenshot>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        let page = Page {
            port: input.port,
            path: input.path,
            device: input.device,
            width: input.width,
            height: input.height,
            shot: Some(input.full_page.unwrap_or(false)),
        };
        self.page(input.token, page, client_name(&context)).await
    }

    #[tool(
        description = "Opens a page of a server of the project in a browser without a window and tells the HTTP status, title, console errors and warnings, uncaught exceptions and rejected promises with source and line, failed requests and blocked domains. No screenshot.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn get_page_status(
        &self,
        Parameters(input): Parameters<GetPageStatus>,
        context: RequestContext<RoleServer>,
    ) -> Answer {
        let page = Page {
            port: input.port,
            path: input.path,
            device: input.device,
            width: input.width,
            height: input.height,
            shot: None,
        };
        self.page(input.token, page, client_name(&context)).await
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
        let shared = self.shared.clone();
        self.in_linux(input.token, async move |call, project| {
            let command = Command {
                text: input.command,
                secrets: shared.secrets_of(&project.folder).await?,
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
        if updating() {
            return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "app_updating: {APP_UPDATING_MESSAGE}"
            ))])
            .into());
        }
        let tool = tool_name(&request.name);
        let token = request.arguments.as_ref().and_then(|a| a.get("token"));
        let token = token.and_then(|t| t.as_str()).map(str::to_owned);
        // "Pracuje" while the call runs (ui.md §Stav práce na projektu).
        let _running = token.as_deref().map(|t| self.shared.activity.begin(t));
        let call = ToolCallContext::new(self, request, context);
        logbook::request(async {
            let started = Instant::now();
            let answer = crate::mcp::guard(Self::tool_router().call(call)).await;
            self.log_call(tool, token, started, &answer).await;
            answer
        })
        .await
    }

    async fn on_initialized(&self, context: NotificationContext<RoleServer>) {
        let Some(info) = context.peer.peer_info() else {
            return;
        };
        self.shared.activity.connected(
            &self.connection,
            &info.client_info.name,
            &info.client_info.version,
        );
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
            .with_instructions(instructions(self.shared.linux.image()))
    }
}

/// Error text of `app_updating` (runtime.md §Ukončení bod 1).
pub const APP_UPDATING_MESSAGE: &str =
    "BoxMyBot is being updated or closed. Wait about a minute and call the tool again.";

/// The core is being updated or closed (installer, uninstaller, automatic
/// update, Ukončit): every new call is refused with `app_updating`; the
/// reason is not told apart (runtime.md §Ukončení bod 1, `platform/R19`).
static UPDATING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// From now on calls get `app_updating`.
pub fn set_updating() {
    UPDATING.store(true, std::sync::atomic::Ordering::SeqCst);
}

fn updating() -> bool {
    UPDATING.load(std::sync::atomic::Ordering::SeqCst)
}

/// The text an agent gets while the app is being updated (SPEC.md §Místní
/// MCP server): the same as `app_updating` (runtime.md §Ukončení).
pub fn updating_message() -> Option<String> {
    Some(APP_UPDATING_MESSAGE.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// U-158: the agent gets the failed step and a hint, not the output of
    /// QEMU with paths in the home of the user.
    #[test]
    fn a_failed_start_tells_the_agent_the_step_without_emulator_output() {
        let disk = start_failure("Linux did not start: BOXMYBOT-FAIL system disk");
        assert!(
            disk.starts_with("the start of Linux failed at the step \"system disk\""),
            "{disk}"
        );
        let raw = start_failure(
            "Linux ended while starting: qemu-system-x86_64: -chardev socket,id=port29,server=on,wait=on,path=/home/test/.cache/boxmybot/ports-1/29: info: QEMU waiting for connection on: x",
        );
        assert!(!raw.contains("/home/") && !raw.contains("chardev"), "{raw}");
        assert!(raw.contains("Check that everything works"), "{raw}");
    }

    #[test]
    fn view_only_refuses_every_input_and_only_http_opens() {
        // control.md kritérium 5: v režimu pouze prohlížení nic nevstoupí.
        for action in [
            BrowserAction::Click("e1".into()),
            BrowserAction::Fill("e1".into(), "x".into(), true),
            BrowserAction::Select("e1".into(), "a".into()),
            BrowserAction::Download("e1".into()),
        ] {
            assert!(action.controls());
        }
        for action in [
            BrowserAction::Open("http://localhost:3000".into()),
            BrowserAction::Snapshot,
            BrowserAction::Screenshot(false),
            BrowserAction::Status,
            BrowserAction::Back,
        ] {
            assert!(!action.controls());
        }
        let e = view_only_error("Osobní účet");
        assert!(
            e.starts_with("browser/view_only:") && e.contains("Osobní účet"),
            "{e}"
        );
        assert!(check_browser_url("https://example.com").is_ok());
        assert!(check_browser_url("http://localhost:8000/").is_ok());
        assert!(check_browser_url("file:///etc/passwd").is_err());
        assert!(check_browser_url("javascript:alert(1)").is_err());
    }

    /// runtime.md §Ukončení: the connector says the same as `app_updating`.
    #[test]
    fn updating_message_is_the_app_updating_text() {
        assert_eq!(
            updating_message().as_deref(),
            Some(
                "BoxMyBot is being updated or closed. Wait about a minute and call the tool again."
            )
        );
    }

    // The script runs in the Linux of the app (GNU stat), not in macOS.
    #[cfg(target_os = "linux")]
    #[test]
    fn many_git_commands_answer_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let text = format!(
            "{MANY}one init -q -b main\none symbolic-ref HEAD\none rev-parse -q --verify nic\n\
             one nesmysl\nall\n"
        );
        let out = std::process::Command::new("bash")
            .args(["-c", &text])
            .current_dir(dir.path())
            .output()
            .unwrap();
        let outs = split_many(&out.stdout, 4).unwrap();
        assert_eq!(outs.len(), 4);
        assert_eq!(outs[0].code, Some(0));
        assert_eq!(outs[1].stdout, "refs/heads/main\n");
        assert_eq!(outs[2].code, Some(1));
        assert!(outs[3].stderr.contains("nesmysl"));
        // Cut output is not taken for an answer.
        assert!(split_many(&out.stdout[..out.stdout.len() - 1], 4).is_none());
        assert!(split_many(b"", 1).is_none());
    }

    #[test]
    fn instructions_name_the_tools_of_the_image() {
        let dir = tempfile::tempdir().unwrap();
        assert!(instructions(dir.path()).contains("Linux has Python"));
        // projects/R20: dependencies and databases live in the home.
        let general = instructions(dir.path());
        assert!(general.contains("node_modules"), "{general}");
        assert!(general.contains("only source files and finished results in ~/project"));
        std::fs::write(
            dir.path().join("tools.yaml"),
            "- command: magick\n  package: imagemagick\n  version: \"7.1\"\n  description: \"Images.\"\n",
        )
        .unwrap();
        let text = instructions(dir.path());
        assert!(
            text.contains("Linux has these tools: magick (Images)."),
            "{text}"
        );
        assert!(text.contains("install_package"));
        assert!(!text.contains("Linux has Python"));
    }

    fn clone_shared(shared: &Shared) -> Shared {
        Shared {
            published: shared.published.clone(),
            requests: shared.requests.clone(),
            project_requests: shared.project_requests.clone(),
            backup_requests: shared.backup_requests.clone(),
            request_wait: shared.request_wait,
            projects: shared.projects.clone(),
            linux: shared.linux.clone(),
            root: shared.root.clone(),
            state: shared.state.clone(),
            open: Mutex::default(),
            recorded: Mutex::default(),
            start_wait: shared.start_wait,
            secrets: shared.secrets.clone(),
            templates_dir: shared.templates_dir.clone(),
            template_fetch: shared.template_fetch.clone(),
            activity: shared.activity.clone(),
            addons: std::sync::OnceLock::new(),
        }
    }

    impl Tools {
        /// The same tools with another wait for the start of Linux.
        fn waiting(&self, wait: Duration) -> Self {
            let shared = &self.shared;
            Self {
                connection: Default::default(),
                shared: Arc::new(Shared {
                    published: shared.published.clone(),
                    requests: shared.requests.clone(),
                    project_requests: shared.project_requests.clone(),
                    backup_requests: shared.backup_requests.clone(),
                    request_wait: shared.request_wait,
                    projects: shared.projects.clone(),
                    linux: shared.linux.clone(),
                    root: shared.root.clone(),
                    state: shared.state.clone(),
                    open: Mutex::default(),
                    recorded: Mutex::default(),
                    start_wait: wait,
                    secrets: shared.secrets.clone(),
                    templates_dir: shared.templates_dir.clone(),
                    template_fetch: shared.template_fetch.clone(),
                    activity: shared.activity.clone(),
                    addons: std::sync::OnceLock::new(),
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

    #[test]
    fn refusals_have_codes_for_the_records() {
        use crate::project_fs::FsError;
        let server = crate::remote::tests::server(crate::remote::Access::Read);
        for (text, code) in [
            (project_access::USER_STOPPED.to_owned(), "mcp/user_stopped"),
            (
                project_access::ACCESS_REQUIRED.to_owned(),
                "mcp/invalid_project_token",
            ),
            (FsError::Outside.to_string(), "files/path_outside_project"),
            (
                in_project("/etc/passwd", None).unwrap_err(),
                "files/path_outside_project",
            ),
            (
                FsError::Protected(".mcp.json".into()).to_string(),
                "files/protected_file",
            ),
            (
                crate::remote::remote_path(&server, "../x").unwrap_err(),
                "remote/path_outside_remote_dir",
            ),
            (crate::backup::NOT_CONNECTED.to_owned(), "github/failed"),
            ("anything else".to_owned(), "mcp/refused"),
        ] {
            assert_eq!(refusal_code(&text), code, "{text}");
        }
        assert_eq!(tool_name("read_file"), "read_file");
        assert_eq!(tool_name("tajemství"), "unknown");
    }

    #[tokio::test]
    async fn sync_takes_a_folder_or_a_version_not_both() {
        // remote files.md criterion 5.
        let (_dir, tools, tokens) = world();
        let input = json!({"token": tokens.web, "server": "web", "local_dir": "dist",
            "version": "v1"});
        let (texts, error) = read(tools.remote_sync(parse(input)).await);
        assert!(error);
        assert!(
            texts[0].contains("either local_dir or version"),
            "{texts:?}"
        );
    }

    #[tokio::test]
    async fn environment_has_names_of_secrets_never_values() {
        // mcp interface.md criterion 6.
        let (dir, tools, tokens) = world();
        let mut shared = clone_shared(&tools.shared);
        let secrets = ProjectSecrets::new(Arc::new(crate::vault::Memory::default()));
        let web = dir.path().join("root/web");
        let change = crate::project_secrets::SecretChange::Set {
            name: "API_KEY".into(),
            value: crate::project_secrets::Hidden("never-in-environment".into()),
        };
        crate::project_secrets::apply(&secrets, &shared.state, &web, &change).unwrap();
        shared.secrets = Some(secrets);
        let tools = Tools {
            connection: Default::default(),
            shared: Arc::new(shared),
        };
        let (texts, error) = read(
            tools
                .get_environment(parse(json!({"token": tokens.web})))
                .await,
        );
        assert!(!error, "{texts:?}");
        let all = texts.join("\n");
        assert!(all.contains("API_KEY") && all.contains("pypi.org"), "{all}");
        assert!(!all.contains("never-in-environment"));
        assert!(all.contains("not_known_yet"), "{all}");
    }

    #[tokio::test]
    async fn commands_get_secrets_only_of_their_project() {
        // projects/R10: project api does not get the secret of web.
        let (dir, tools, _) = world();
        let mut shared = clone_shared(&tools.shared);
        let secrets = ProjectSecrets::new(Arc::new(crate::vault::Memory::default()));
        let web = dir.path().join("root/web");
        let change = crate::project_secrets::SecretChange::Set {
            name: "API_KEY".into(),
            value: crate::project_secrets::Hidden("only-for-web".into()),
        };
        crate::project_secrets::apply(&secrets, &shared.state, &web, &change).unwrap();
        shared.secrets = Some(secrets);
        assert_eq!(
            shared.secrets_of(&web).await.unwrap(),
            [("API_KEY".to_owned(), "only-for-web".to_owned())]
        );
        let api = dir.path().join("root/api");
        assert!(shared.secrets_of(&api).await.unwrap().is_empty());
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

    /// Criteria 1 and 6 of features/templates/templates.md: no tool adds a
    /// template or a version, and no answer carries the link.
    #[tokio::test(flavor = "multi_thread")]
    async fn agents_cannot_add_templates_and_never_see_the_link() {
        use crate::template_updates::tests::{LINK, World};
        let names: Vec<String> = Tools::tool_router()
            .list_all()
            .into_iter()
            .map(|t| t.name.to_string())
            .filter(|n| n.contains("template"))
            .collect();
        assert_eq!(
            names
                .iter()
                .map(String::as_str)
                .collect::<std::collections::BTreeSet<_>>(),
            std::collections::BTreeSet::from([
                "check_template_update",
                "complete_template_version",
                "get_template_update",
                "list_templates",
                "read_template_file",
            ])
        );
        let w = World::new(crate::templates::Source::Url, &[("a.txt", "1")]);
        w.publish(&[
            ("1.0", &[("a.txt", "1")], None),
            ("2", &[("a.txt", "2")], None),
        ]);
        let root = w.dir.path().join("root");
        let root: Root = Arc::new(move || Ok(root.clone()));
        let base = Tools::new(
            root,
            w.ctx.state.clone(),
            Linux::without_image(w.dir.path()),
        );
        let mut shared = clone_shared(&base.shared);
        shared.templates_dir = Some(w.ctx.templates_dir.clone());
        shared.secrets = Some(ProjectSecrets::new(w.ctx.vault.clone().unwrap()));
        shared.template_fetch = w.fetch.clone();
        let tools = Tools {
            shared: Arc::new(shared),
            connection: Default::default(),
        };
        let token = store::change_state(&w.ctx.state, |s| {
            s.grant(&w.project, "test", project_access::now())
        })
        .unwrap();
        let mut all = String::new();
        let (texts, _) = read(tools.list_templates(parse(json!({}))).await);
        assert!(texts[0].contains("\"source\":\"url\""), "{texts:?}");
        all.push_str(&texts.join("\n"));
        let (texts, error) = read(
            tools
                .check_template_update(parse(json!({"token": token})))
                .await,
        );
        assert!(!error && texts[0].contains("awaiting_user"), "{texts:?}");
        all.push_str(&texts.join("\n"));
        let (texts, _) = read(tools.get_environment(parse(json!({"token": token}))).await);
        assert!(texts.join("").contains("awaiting_user"), "{texts:?}");
        all.push_str(&texts.join("\n"));
        let (texts, error) = read(
            tools
                .get_template_update(parse(json!({"token": token})))
                .await,
        );
        assert!(error, "{texts:?}");
        all.push_str(&texts.join("\n"));
        assert!(
            !all.contains("TAJNY") && !all.contains("kurz.example.cz/sablony"),
            "{all}"
        );
        assert!(!LINK.is_empty());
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

    /// `doc/boxmybot/<language>/mcp-interface.md` describes exactly the
    /// offered tools and their parameters (spec features/app/documentation.md,
    /// criterion 2). Czech is checked fully; the translations have the same
    /// tools and parameter names.
    #[test]
    fn training_docs_describe_every_tool_and_parameter() {
        type Described = std::collections::BTreeMap<String, Vec<(String, bool)>>;
        let read = |language: &str| {
            let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/doc/boxmybot/");
            std::fs::read_to_string(format!("{folder}{language}/mcp-interface.md")).unwrap()
        };
        let names_in = |docs: &str| -> Vec<(String, Vec<String>)> {
            docs.split("\n## ")
                .skip(1)
                .filter_map(|section| {
                    let (heading, body) = section.split_once('\n')?;
                    if !heading.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                        return None;
                    }
                    let rows = body.lines().filter_map(|row| row.strip_prefix("| `"));
                    let mut names: Vec<_> = rows
                        .map(|row| row.split('`').next().unwrap().to_owned())
                        .collect();
                    names.sort();
                    Some((heading.to_owned(), names))
                })
                .collect()
        };
        let docs = read("cs");
        for language in ["en", "de", "fr", "es", "pl", "it", "pt"] {
            assert_eq!(names_in(&read(language)), names_in(&docs), "{language}");
        }
        let mut described = Described::new();
        for section in docs.split("\n## ").skip(1) {
            let (heading, body) = section.split_once('\n').unwrap();
            if !heading.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                continue; // not a tool
            }
            // | `name` | type | required | meaning |, only in the table of
            // parameters (a table of statuses may follow).
            let rows = body
                .lines()
                .skip_while(|row| !row.starts_with("| Parametr"))
                .take_while(|row| row.starts_with('|'))
                .filter_map(|row| row.strip_prefix("| `"));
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
        // Tools not working yet are listed in their own part, when any.
        let planned = docs
            .split("\n## Nástroje, které zatím nefungují\n")
            .nth(1)
            .and_then(|rest| rest.split("\n## ").next())
            .unwrap_or_default();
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
        // A Mac without virtualization (CI runners) fails even before the image.
        let told = texts[0].contains("no-image")
            || (cfg!(target_os = "macos") && texts[0].contains("cannot run virtual machines"));
        assert!(failed && told, "{texts:?}");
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
            json!({"token": "bmb_none", "command": "true"}),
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
        let input = json!({"token": "bmb_nope", "path": "x"});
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
        let hash = project_access::token_hash(&t.api);
        let api = State::load(&state)
            .unwrap()
            .project_grants
            .into_iter()
            .find(|g| g.token_sha256 == hash)
            .unwrap();
        store::change_state(&state, |s| {
            Ok(s.revoke(
                &api.project_id,
                crate::agents::display_name(&api.client_name),
            ))
        })
        .unwrap();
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

    #[test]
    fn git_in_linux_has_the_time_zone_of_the_computer() {
        assert_eq!(posix_zone(3600), "<+0100>-01:00");
        assert_eq!(posix_zone(0), "<+0000>-00:00");
        assert_eq!(posix_zone(-(3 * 3600 + 1800)), "<-0330>+03:30");
        let shown = std::process::Command::new("bash")
            .arg("-c")
            .arg(format!(
                "export TZ='{}'; date -d @1797550200 '+%F %H%M %z'",
                posix_zone(3600)
            ))
            .output();
        // 23:30 UTC on 17 December is already the next day in Prague.
        if cfg!(target_os = "linux") {
            let shown = String::from_utf8(shown.unwrap().stdout).unwrap();
            assert_eq!(shown.trim(), "2026-12-18 0030 +0100");
        }
    }
}
