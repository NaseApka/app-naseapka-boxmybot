//! MCP tools of the app (spec features/mcp/interface.md). Names, texts and
//! errors are for the agent, in English. Every call names its project; the
//! server remembers none.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, Weak};

use base64::Engine;
use rmcp::handler::server::tool::ToolCallContext;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ServerCapabilities, ServerConfig,
};
use rmcp::service::{NotificationContext, RequestContext};
use rmcp::{ErrorData, RoleServer, ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;
use serde_json::json;

use crate::agents::{self, AgentClient};
use crate::file_tools::{self, FileContent, Lines, Listing, Truncation};
use crate::project_fs::ProjectFs;
use crate::projects;
use crate::store::State;

/// Rules every agent gets when it connects (`mcp/R16`).
const INSTRUCTIONS: &str = "\
MCP Buddy gives you access to the user's projects. A project is a folder; start with \
list_projects and pass its name as `project` in every call.
Paths are relative to the project folder; `~/project/...` means the same. Nothing outside \
the project folder can be reached.
Some files are read-only for you, because programs in Windows run commands by them: .claude, \
.mcp.json, .codex, .agents, .vscode, .idea, .devcontainer, and hooks and config in .git. \
Only the user can change them, directly in Windows.
git init fails in the project folder; start version history there with init_git, then use \
git as usual.
Links that lead out of the project are refused and new links cannot be created.
Long answers are shortened; `truncated: true` comes with the way to get the rest.";

pub const ROOT_NOT_CHOSEN: &str =
    "the folder for projects is not chosen yet; ask the user to choose it in the MCP Buddy window";

/// Current root directory; it may change while the app runs.
pub type Root = Arc<dyn Fn() -> Result<PathBuf, String> + Send + Sync>;

struct Shared {
    root: Root,
    state: PathBuf,
    /// Folders in use. Calls for one project share its value and with it the
    /// order of changes; an unused folder is closed, so that the user can
    /// rename it.
    open: Mutex<HashMap<PathBuf, Weak<ProjectFs>>>,
}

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
pub struct CreateProject {
    /// Name of the new project folder.
    name: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct InitGit {
    /// Project name from list_projects.
    project: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct ReadFile {
    /// Project name from list_projects.
    project: String,
    /// File, relative to the project folder.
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
    /// Project name from list_projects.
    project: String,
    /// File, relative to the project folder.
    path: String,
    /// The whole new content.
    content: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct EditFile {
    /// Project name from list_projects.
    project: String,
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
    /// Project name from list_projects.
    project: String,
    /// Folder, relative to the project folder; the project folder itself when missing.
    #[serde(default)]
    path: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
#[serde(deny_unknown_fields)]
pub struct SearchText {
    /// Project name from list_projects.
    project: String,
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
    /// Project name from list_projects.
    project: String,
    /// Pattern of the path, such as **/*.html.
    pattern: String,
    /// Search only in this folder, relative to the project folder.
    #[serde(default)]
    path: String,
}

impl Tools {
    pub fn new(root: Root, state: PathBuf) -> Self {
        Self {
            shared: Arc::new(Shared {
                root,
                state,
                open: Mutex::default(),
            }),
        }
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
            let (fs, user) = shared.project(&project)?;
            let path = in_project(&path, user.as_deref())?;
            work(&fs, &path).map_err(|e| e.to_string())
        })
        .await
    }
}

impl Shared {
    fn project(&self, name: &str) -> Result<(Arc<ProjectFs>, Option<String>), String> {
        let root = (self.root)()?;
        let state = State::load(&self.state).unwrap_or_else(|e| {
            // Only the Linux name of the project comes from here.
            eprintln!("mcp: {e}");
            State::default()
        });
        let (_, folder) = state.find_project(&root, name).map_err(|e| e.to_string())?;
        let user = state.project(&folder).and_then(|p| p.linux_user.clone());
        let mut open = self.open.lock().expect("projects lock");
        open.retain(|_, fs| fs.strong_count() > 0);
        if let Some(fs) = open.get(&folder).and_then(Weak::upgrade) {
            return Ok((fs, user));
        }
        let fs = ProjectFs::open(&folder)
            .map_err(|e| format!("the project folder cannot be opened: {e}"))?;
        let fs = Arc::new(fs);
        open.insert(folder, Arc::downgrade(&fs));
        Ok((fs, user))
    }
}

#[tool_router]
impl Tools {
    #[tool(
        description = "Lists the names of all projects, one per line.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_projects(&self, Parameters(NoInput {}): Parameters<NoInput>) -> Answer {
        let shared = self.shared.clone();
        blocking(move || {
            let names = projects::list(&(shared.root)()?).map_err(|e| e.to_string())?;
            let names = match names.as_slice() {
                [] => "There is no project yet; create one with create_project.".to_owned(),
                names => names.join("\n"),
            };
            Ok(text(names))
        })
        .await
    }

    #[tool(
        description = "Creates a new empty project folder. Fails when the project already exists.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn create_project(&self, Parameters(input): Parameters<CreateProject>) -> Answer {
        let shared = self.shared.clone();
        blocking(move || {
            projects::create(&(shared.root)()?, &input.name).map_err(|e| e.to_string())?;
            let done = format!("Created project \"{}\".", input.name);
            Ok(text(done))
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
        self.in_project(input.project, String::new(), |fs, _| {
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
        self.in_project(input.project, input.path, move |fs, path| {
            let content = match file_tools::read_file(fs, path, lines)? {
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
            Ok(CallToolResult::success(content))
        })
        .await
    }

    #[tool(
        description = "Creates a file or replaces its whole content, with missing folders. Change a part of an existing file with edit_file. Files that programs in Windows run commands by are read-only.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn write_file(&self, Parameters(input): Parameters<WriteFile>) -> Answer {
        self.in_project(input.project, input.path, move |fs, path| {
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
        self.in_project(input.project, input.path, move |fs, path| {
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
        self.in_project(input.project, input.path, |fs, path| {
            Ok(listing(file_tools::list_directory(fs, path)?))
        })
        .await
    }

    #[tool(
        description = "Finds text in the files of a project. Returns file:line:text. Skips binary files and .git.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn search_text(&self, Parameters(input): Parameters<SearchText>) -> Answer {
        self.in_project(input.project, input.path, move |fs, path| {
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
        self.in_project(input.project, input.path, move |fs, path| {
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
        let call = ToolCallContext::new(self, request, context);
        crate::mcp::guard(Self::tool_router().call(call)).await
    }

    async fn on_initialized(&self, context: NotificationContext<RoleServer>) {
        let Some(info) = context.peer.peer_info() else {
            return;
        };
        let client = AgentClient::new(&info.client_info.name, &info.client_info.version);
        let shared = self.shared.clone();
        let saving = tokio::task::spawn_blocking(move || agents::seen(&shared.state, client));
        match saving.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => eprintln!("mcp: cannot save the agent: {e}"),
            Err(e) => eprintln!("mcp: {e}"),
        }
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

    fn world() -> (tempfile::TempDir, Tools) {
        let dir = tempfile::tempdir().unwrap();
        for project in ["root/web", "root/api"] {
            std::fs::create_dir_all(dir.path().join(project)).unwrap();
        }
        let state = dir.path().join("state.yaml");
        let root = dir.path().join("root");
        let root: Root = Arc::new(move || Ok(root.clone()));
        let tools = Tools::new(root, state);
        (dir, tools)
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

    #[tokio::test]
    async fn file_is_written_edited_found_and_read() {
        let (dir, tools) = world();
        let input = json!({"project": "web", "path": "~/project/a/b.txt", "content": "one\ntwo\n"});
        assert!(!read(tools.write_file(parse(input)).await).1);
        let input =
            json!({"project": "WEB", "path": "a/b.txt", "old_text": "two", "new_text": "2"});
        assert!(!read(tools.edit_file(parse(input)).await).1);
        let file = dir.path().join("root/web/a/b.txt");
        assert_eq!(std::fs::read_to_string(file).unwrap(), "one\n2\n");

        let input = json!({"project": "web", "path": "a/b.txt", "start_line": 2});
        let (texts, _) = read(tools.read_file(parse(input)).await);
        assert_eq!(texts[0], "2\n");
        assert!(texts[1].contains("\"total_lines\":2"));
        let input = json!({"project": "web", "pattern": "one"});
        let (texts, _) = read(tools.search_text(parse(input)).await);
        assert_eq!(texts[0], "a/b.txt:1:one\n");
        let input = json!({"project": "web", "pattern": "**/*.txt"});
        assert_eq!(read(tools.find_files(parse(input)).await).0[0], "a/b.txt\n");
        let input = json!({"project": "web"});
        let (texts, _) = read(tools.list_directory(parse(input)).await);
        assert!(texts[0].starts_with("dir") && texts[0].ends_with("a\n"));
        // The other project has none of it.
        let input = json!({"project": "api", "path": "a/b.txt"});
        assert!(read(tools.read_file(parse(input)).await).1);
    }

    #[tokio::test]
    async fn paths_outside_the_project_and_unknown_projects_fail() {
        let (dir, tools) = world();
        std::fs::write(dir.path().join("root/api/secret"), "secret").unwrap();
        for path in [
            "../api/secret",
            "/etc/passwd",
            "C:\\Windows\\win.ini",
            "~/tmp/x",
            "~/projects/x",
            "~/project/../../api/secret",
        ] {
            let input = json!({"project": "web", "path": path});
            let (texts, error) = read(tools.read_file(parse(input)).await);
            assert!(error && !texts[0].contains("secret\n"), "{path}");
            let input = json!({"project": "web", "path": path, "content": "x"});
            assert!(read(tools.write_file(parse(input)).await).1, "{path}");
        }
        let input = json!({"project": "nope", "path": "x"});
        let (texts, error) = read(tools.read_file(parse(input)).await);
        assert!(error && texts[0].contains("list_projects"));
        let input = json!({"project": "web", "path": ".mcp.json", "content": "{}"});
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

    #[tokio::test]
    async fn projects_are_listed_and_created_once() {
        let (_dir, tools) = world();
        let input = || parse(json!({"name": "new"}));
        assert!(!read(tools.create_project(input()).await).1);
        let (texts, error) = read(tools.create_project(input()).await);
        assert!(error && texts[0].contains("already exists"));
        let (texts, _) = read(tools.list_projects(parse(json!({}))).await);
        assert_eq!(texts[0], "api\nnew\nweb");
    }

    /// Two parallel edits of one file must both survive.
    #[tokio::test(flavor = "multi_thread")]
    async fn changes_of_one_file_are_done_one_after_another() {
        let (dir, tools) = world();
        let file = dir.path().join("root/web/f");
        let lines: Vec<String> = (0..30).map(|i| format!("<{i}>")).collect();
        std::fs::write(&file, lines.concat()).unwrap();
        let mut edits = Vec::new();
        for i in 0..30 {
            let tools = tools.clone();
            let input = json!({"project": "web", "path": "f",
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
        let (dir, tools) = world();
        let input = || parse(json!({"project": "web"}));
        assert_eq!(read(tools.init_git(input()).await).0[0], "created");
        assert_eq!(read(tools.init_git(input()).await).0[0], "already_exists");
        assert!(!dir.path().join("root/api/.git").exists());
    }
}
