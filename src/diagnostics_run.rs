//! The real steps of the diagnostics in the core (spec
//! features/app/diagnostics.md): a temporary project outside the root, which
//! agents never see, removed after the test or at the next start.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::diagnostics::{Failure, NOT_CLICKED, NOT_CONNECTED, Pending, Probe, Step};
use crate::linux::{Call, Command, Linux, NotReady, Project};
use crate::project_fs::ProjectFs;
use crate::published::Published;
use crate::store::{self, ProjectsFile, State};

/// The test project is this folder in the local data of the app.
pub const FOLDER: &str = "diagnostics-project";
/// Port of the test server in Linux.
const PORT: u16 = 8765;
/// How long the test web server may take to listen.
const SERVER_START_LIMIT: Duration = Duration::from_secs(60);
const LINUX_WAIT: Duration = Duration::from_secs(120);

pub struct Real {
    pub linux: Linux,
    pub published: Published,
    pub state: PathBuf,
    pub projects: PathBuf,
    pub folder: PathBuf,
    /// The address of the test page, for the window or the console.
    pub on_url: Box<dyn Fn(String) + Send + Sync>,
    pub browser_wait: Duration,
    nonce: String,
    server: Mutex<Option<String>>,
    stop: Arc<tokio::sync::Notify>,
}

/// Ends the last check that started.
static STOP: Mutex<Option<Arc<tokio::sync::Notify>>> = Mutex::new(None);

/// The user closed the check: it removes what it has started (U-40).
pub fn stop() {
    if let Some(stop) = &*STOP.lock().unwrap_or_else(|e| e.into_inner()) {
        stop.notify_one();
    }
}

/// When the user clicked Otevřít zkušební stránku in the window.
static PAGE_OPENED: Mutex<Option<Instant>> = Mutex::new(None);

/// The window opened the test page in the user's browser.
pub fn page_opened() {
    *PAGE_OPENED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
}

fn take_page_opened() -> Option<Instant> {
    PAGE_OPENED.lock().unwrap_or_else(|e| e.into_inner()).take()
}

/// The server works and only the built-in browser does not: local addresses
/// are not the cause (U-36).
fn browser_failure(detail: String) -> Failure {
    // Linux ended it for lack of memory: the advice says so (U-109).
    let advice = if detail.contains("browser/out_of_memory") {
        crate::i18n::tr("diag-advice-browser-memory")
    } else {
        crate::i18n::tr("diag-advice-built-in-browser")
    };
    Failure {
        advice,
        detail,
        addon: Some("browser".into()),
    }
}

fn fail(step: Step, detail: impl std::fmt::Display) -> Failure {
    Failure::new(step, detail.to_string())
}

impl Real {
    pub fn new(
        linux: Linux,
        published: Published,
        state: PathBuf,
        projects: PathBuf,
        data: &Path,
        on_url: Box<dyn Fn(String) + Send + Sync>,
        browser_wait: Duration,
    ) -> Result<Self, String> {
        let folder = data.join(FOLDER);
        let nonce = crate::secrets::random_hex().map_err(|e| e.to_string())?[..16].to_owned();
        let stop = Arc::<tokio::sync::Notify>::default();
        *STOP.lock().unwrap_or_else(|e| e.into_inner()) = Some(stop.clone());
        Ok(Self {
            linux,
            published,
            state,
            projects,
            folder,
            on_url,
            browser_wait,
            nonce,
            server: Mutex::new(None),
            stop,
        })
    }

    fn call(&self) -> Result<Call, Failure> {
        self.linux
            .ready()
            .map_err(|e| fail(Step::Linux, format!("{e:?}")))
    }

    fn project(&self) -> Result<Project, Failure> {
        std::fs::create_dir_all(&self.folder).map_err(|e| fail(Step::Files, e))?;
        let user = store::change_state(&self.state, |s| s.linux_user(&self.folder))
            .map_err(|e| fail(Step::Files, e))?;
        let fs = ProjectFs::open(&self.folder).map_err(|e| fail(Step::Files, e))?;
        Ok(Project {
            folder: self.folder.clone(),
            user,
            fs: Arc::new(fs),
        })
    }

    async fn run(&self, text: &str, limit: u64) -> Result<(String, Option<u32>), Failure> {
        let call = self.call()?;
        let project = self.project()?;
        let command = Command {
            text: text.to_owned(),
            secrets: Vec::new(),
        };
        let done = call
            .run(
                &project,
                &command,
                Duration::from_secs(limit),
                std::future::pending(),
            )
            .await
            .map_err(|e| fail(Step::Command, e))?;
        Ok((
            String::from_utf8_lossy(&done.stdout.bytes).into_owned(),
            done.exit_code,
        ))
    }

    async fn linux(&self) -> Result<(), Failure> {
        let started = Instant::now();
        loop {
            match self.linux.ready() {
                Ok(_) => return Ok(()),
                Err(NotReady::Starting) if started.elapsed() < LINUX_WAIT => {
                    tokio::time::sleep(Duration::from_millis(300)).await;
                }
                Err(e) => return Err(fail(Step::Linux, format!("{e:?}"))),
            }
        }
    }

    async fn files(&self) -> Result<(), Failure> {
        let project = self.project()?;
        let from_pc = format!("pc-{}", self.nonce);
        std::fs::write(self.folder.join("from-pc.txt"), &from_pc)
            .map_err(|e| fail(Step::Files, e))?;
        let (out, code) = self
            .run(
                &format!(
                    "cat from-pc.txt && printf linux-{} > from-linux.txt",
                    self.nonce
                ),
                30,
            )
            .await?;
        if code != Some(0) || out != from_pc {
            return Err(fail(
                Step::Files,
                format!("read in Linux: {code:?} {out:?}"),
            ));
        }
        let back = std::fs::read_to_string(self.folder.join("from-linux.txt"))
            .map_err(|e| fail(Step::Files, e))?;
        if back != format!("linux-{}", self.nonce) {
            return Err(fail(
                Step::Files,
                "written in Linux, different on the computer",
            ));
        }
        if project.fs.write("../outside.txt", b"x").is_ok() {
            return Err(fail(Step::Files, "a write outside the project succeeded"));
        }
        Ok(())
    }

    async fn command(&self) -> Result<(), Failure> {
        let (out, code) = self.run("echo diagnostics; exit 3", 30).await?;
        if out == "diagnostics\n" && code == Some(3) {
            Ok(())
        } else {
            Err(fail(Step::Command, format!("{code:?} {out:?}")))
        }
    }

    async fn web_server(&self) -> Result<(), Failure> {
        // Not waited for (spec features/app/addons.md §Diagnostika, U-156).
        if crate::addon_service::installing("browser") {
            return Err(fail(
                Step::WebServer,
                crate::diagnostics::BROWSER_INSTALLING,
            ));
        }
        let page = format!(
            "<!doctype html><meta charset=utf-8><title>BoxMyBot</title><p>{}<script>fetch('/hello-{}')</script>",
            crate::i18n::tr("diag-test-page"),
            self.nonce
        );
        std::fs::write(self.folder.join("index.html"), page)
            .map_err(|e| fail(Step::WebServer, e))?;
        let call = self.call()?;
        let project = self.project()?;
        let command = Command {
            text: format!("python3 -u -m http.server {PORT} --bind 127.0.0.1"),
            secrets: Vec::new(),
        };
        let id = call
            .start(&project, command)
            .await
            .map_err(|e| fail(Step::WebServer, e))?;
        {
            *self.server.lock().unwrap() = Some(id.clone());
        }
        let started = Instant::now();
        let mut checks = 0u32;
        loop {
            let listening = call.listening(&project, PORT).await;
            checks += 1;
            if matches!(listening, Ok(true)) {
                break;
            }
            // Python takes over 20 s to start in Linux without hardware
            // virtualisation (U-76); a server that ended fails at once.
            let ended = call.read(&project, &id, 0, 0).is_ok_and(|r| !r.running);
            if ended || started.elapsed() > SERVER_START_LIMIT {
                // What the server said and why the port was not seen (U-76).
                let said = call
                    .read(&project, &id, 0, 2000)
                    .map(|r| {
                        format!(
                            "running {}, exit {:?}, output {:?}",
                            r.running, r.exit_code, r.part.text
                        )
                    })
                    .unwrap_or_else(|e| e);
                return Err(fail(
                    Step::WebServer,
                    format!(
                        "the server did not start after {checks} checks; last check {listening:?}; {said}"
                    ),
                ));
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        let outcome = self
            .published
            .publish(&call, &project, PORT)
            .await
            .map_err(|e| fail(Step::WebServer, e))?;
        let url = outcome.url();
        let fetched = fetch(&url).await;
        match fetched {
            Ok(body) if body.contains(&self.nonce) => {}
            Ok(_) => return Err(fail(Step::WebServer, "another page answered")),
            Err(e) => return Err(fail(Step::WebServer, e)),
        }
        // The built-in browser takes a screenshot of it (diagnostics.md),
        // only with the add-on; a failed add-on is an error with advice.
        let browser = State::load(&self.state)
            .ok()
            .and_then(|s| s.installed_addons.into_iter().find(|a| a.id == "browser"));
        let failed =
            crate::addon_service::shown_failure("browser").map(crate::addons::Status::Failed);
        match browser.map(|a| a.status).or(failed) {
            None => {
                (self.on_url)(url);
                return Err(fail(
                    Step::WebServer,
                    crate::diagnostics::BROWSER_NOT_INSTALLED,
                ));
            }
            Some(crate::addons::Status::Failed(reason)) => {
                return Err(Failure {
                    advice: crate::i18n::tr("diag-advice-addon-failed"),
                    detail: format!(
                        "the browser add-on failed ({}); install it again in the settings",
                        reason.code()
                    ),
                    addon: Some("browser".into()),
                });
            }
            Some(crate::addons::Status::Installed) => {}
        }
        let viewport =
            crate::browser::Viewport::of(None, None, None).map_err(|e| fail(Step::WebServer, e))?;
        let (report, shot) =
            crate::browser::visit_project(&call, &project, PORT, "/", viewport, Some(false))
                .await
                .map_err(|e| browser_failure(format!("built-in browser: {e}")))?;
        match (&report.navigation_error, shot) {
            (None, Some(shot)) if !shot.png.is_empty() => {}
            (error, _) => {
                return Err(browser_failure(format!(
                    "built-in browser took no screenshot: {error:?}"
                )));
            }
        }
        (self.on_url)(url);
        Ok(())
    }

    async fn user_browser(&self) -> Result<(), Failure> {
        if crate::addon_service::installing("browser") {
            return Err(fail(
                Step::UserBrowser,
                crate::diagnostics::BROWSER_INSTALLING,
            ));
        }
        let call = self.call()?;
        let project = self.project()?;
        let id = { self.server.lock().unwrap().clone() }.unwrap_or_default();
        let wanted = format!("/hello-{}", self.nonce);
        // The built-in browser of the previous step loaded the page too
        // (U-23): only requests logged after the start of this step and a
        // click in the window count.
        let mut offset = call
            .read(&project, &id, 0, 1_000_000)
            .map(|r| r.part.next_offset)
            .unwrap_or(0);
        let mut seen = String::new();
        let started = Instant::now();
        let mut limit = started + self.browser_wait;
        let mut clicked = false;
        let _ = take_page_opened(); // a click from an earlier run
        while Instant::now() < limit {
            // From a click in the window the page has 30 s (`ui/R10`).
            if let Some(at) = take_page_opened() {
                limit = at + Duration::from_secs(30);
                clicked = true;
            }
            if let Ok(report) = call.read(&project, &id, offset, 1_000_000) {
                offset = report.part.next_offset;
                seen.push_str(&report.part.text);
            }
            if user_browser_answered(clicked, &seen, &wanted) {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
        Err(Failure::new(Step::UserBrowser, NOT_CLICKED))
    }

    async fn internet(&self) -> Result<(), Failure> {
        reachable("https://pypi.org/simple/pip/")
            .await
            .map_err(|e| fail(Step::Internet, e))
    }

    async fn allowed(&self) -> Result<(), Failure> {
        let (out, _) = self
            .run(
                "curl -sS -o /dev/null -w '%{http_code}' --max-time 20 https://pypi.org/simple/pip/",
                40,
            )
            .await?;
        if out.trim() == "200" {
            Ok(())
        } else {
            Err(fail(Step::AllowedDomain, format!("HTTP {out:?}")))
        }
    }

    async fn denied(&self) -> Result<(), Failure> {
        let (out, code) = self
            .run(
                "curl -sS -o /dev/null -w '%{http_code}' --max-time 20 https://example.com/",
                40,
            )
            .await?;
        if code == Some(0) && out.trim().starts_with(['2', '3']) {
            Err(fail(Step::DeniedDomain, format!("HTTP {out}")))
        } else {
            Ok(())
        }
    }

    fn agent(&self) -> Result<(), Failure> {
        let state = State::load(&self.state).map_err(|e| fail(Step::Agent, e))?;
        if state.agent_clients.is_empty() {
            // Not an error of a healthy computer (criterion 1): skipped.
            Err(fail(Step::Agent, NOT_CONNECTED))
        } else {
            Ok(())
        }
    }

    /// Removes the test project, its home, server and blocked connections
    /// (criterion 3).
    pub async fn clean_up(&self) {
        let server = self.server.lock().unwrap().take();
        if let Some(id) = server
            && let Some(call) = self.linux.current()
            && let Ok(project) = self.project()
        {
            let _ = call.stop(&project, &id).await;
        }
        self.published.unpublish_project(&self.folder);
        // While the project runs in Linux, its home cannot be removed and
        // the core holds its folder open.
        if let Some(call) = self.linux.current()
            && let Err(e) = call.end_project(&self.folder).await
        {
            crate::logbook::warning(
                crate::logbook::Component::Diagnostics,
                "test_not_cleaned",
                "diagnostics/end_project",
            )
            .detail(&e)
            .log();
        }
        let user = State::load(&self.state)
            .ok()
            .and_then(|s| s.project(&self.folder)?.linux_user.clone());
        // Waits for the folder: not on a thread of the tasks that let it go.
        let (projects, state, folder) = (
            self.projects.clone(),
            self.state.clone(),
            self.folder.clone(),
        );
        let files = move || clean_up_files(&projects, &state, &folder);
        if let Err(e) = tokio::task::spawn_blocking(files).await {
            crate::logbook::warning(
                crate::logbook::Component::Diagnostics,
                "test_not_cleaned",
                "diagnostics/files_task",
            )
            .detail(&e)
            .log();
        }
        // Without Linux the home waits in pending_home_removals.
        if let (Some(user), Some(call)) = (user, self.linux.current()) {
            let removed = match call.remove_user(&user).await {
                Ok(()) => store::change_state(&self.state, |s| {
                    s.pending_home_removals.remove(&user);
                    Ok(())
                }),
                Err(e) => Err(e),
            };
            if let Err(e) = removed {
                crate::logbook::warning(
                    crate::logbook::Component::Diagnostics,
                    "test_not_cleaned",
                    "diagnostics/home_removal",
                )
                .detail(&e)
                .log();
            }
        }
    }
}

/// Also at the start of the core, after a test that did not finish.
pub fn clean_up_files(projects: &Path, state: &Path, folder: &Path) {
    let mut file = ProjectsFile::open(projects.to_owned());
    if let Ok(mut loaded) = State::load(state)
        && let Err(e) = store::delete_data(&mut file, &mut loaded, state, folder)
    {
        crate::logbook::warning(
            crate::logbook::Component::Diagnostics,
            "test_not_cleaned",
            "diagnostics/data_removal",
        )
        .detail(&e)
        .log();
    }
    // Windows frees the folder a moment after its last user.
    for attempt in 0..20 {
        match std::fs::remove_dir_all(folder) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                if attempt == 19 {
                    crate::logbook::warning(
                        crate::logbook::Component::Diagnostics,
                        "test_not_cleaned",
                        "diagnostics/folder_removal",
                    )
                    .os_error(&e)
                    .detail(&e)
                    .log();
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            _ => break,
        }
    }
}

#[cfg(feature = "auto-update")]
async fn fetch(url: &str) -> Result<String, String> {
    let url = url.to_owned();
    tokio::task::spawn_blocking(move || {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(15)))
            .build()
            .new_agent();
        agent
            .get(&url)
            .call()
            .map_err(|e| e.to_string())?
            .body_mut()
            .read_to_string()
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Whether an HTTPS server answers; the body is not read.
#[cfg(feature = "auto-update")]
async fn reachable(url: &str) -> Result<(), String> {
    let url = url.to_owned();
    tokio::task::spawn_blocking(move || {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(15)))
            .build()
            .new_agent();
        agent.get(&url).call().map(drop).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(not(feature = "auto-update"))]
async fn reachable(_url: &str) -> Result<(), String> {
    Err("built without an HTTP client".to_owned())
}

#[cfg(not(feature = "auto-update"))]
async fn fetch(_url: &str) -> Result<String, String> {
    Err("built without an HTTP client".to_owned())
}

impl Probe for Real {
    fn step(&self, step: Step) -> Pending<'_> {
        Box::pin(async move {
            match step {
                Step::Linux => self.linux().await,
                Step::Files => self.files().await,
                Step::Command => self.command().await,
                Step::WebServer => self.web_server().await,
                Step::UserBrowser => self.user_browser().await,
                Step::Internet => self.internet().await,
                Step::AllowedDomain => self.allowed().await,
                Step::DeniedDomain => self.denied().await,
                Step::Agent => self.agent(),
            }
        })
    }
}

/// Runs the whole diagnostics and tells `report` each change; cleans up at
/// the end. Returns whether all passed.
pub async fn run_all(
    real: Real,
    report: impl Fn(crate::diagnostics::Report) + Send + Sync + 'static,
) -> bool {
    use crate::diagnostics::{Report, ai_text, run};
    let shared = Arc::new(Mutex::new(Report::default()));
    let report = Arc::new(report);
    let (s, r) = (shared.clone(), report.clone());
    let mut real = real;
    let on_url = std::mem::replace(&mut real.on_url, Box::new(|_| {}));
    real.on_url = Box::new(move |url| {
        on_url(url.clone());
        let mut current = s.lock().unwrap();
        current.url = Some(url);
        r(current.clone());
    });
    let (s, r) = (shared.clone(), report.clone());
    let steps = run(&real, move |step, outcome| {
        let mut current = s.lock().unwrap();
        current.set(step, outcome);
        r(current.clone());
    });
    let ok = tokio::select! {
        ok = steps => ok,
        () = real.stop.notified() => false,
    };
    real.clean_up().await;
    let mut done = shared.lock().unwrap().clone();
    done.finished = Some(ok);
    done.url = None;
    if !ok {
        done.ai_text = Some(ai_text(&done.results, &environment()));
    }
    report(done);
    ok
}

/// Versions, memory and antivirus for the text for AI.
pub fn environment() -> crate::diagnostics::Environment {
    let profile = directories::BaseDirs::new().map(|d| d.home_dir().to_string_lossy().into_owned());
    crate::diagnostics::Environment {
        app_version: env!("CARGO_PKG_VERSION").to_owned(),
        system: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        memory_mb: crate::settings::load().map_or(0, |s| {
            u64::from(s.vm_memory_mb.within(crate::computer::memory_mb()).mb())
        }),
        cpus: std::thread::available_parallelism().map_or(0, |n| n.get()),
        antivirus: known_antivirus(crate::antivirus::reported_antivirus()),
        user: std::env::var("USERNAME")
            .or_else(|_| std::env::var("USER"))
            .ok(),
        profile,
    }
}

/// An empty report means the system does not tell (Linux), so the text for AI
/// says "unknown" instead of an empty name (U-163).
fn known_antivirus(reported: String) -> Option<String> {
    (!reported.trim().is_empty()).then_some(reported)
}

/// The step of the user's browser passes only after a click in the window
/// and a request for the one-time address logged since the step began (U-23).
fn user_browser_answered(clicked: bool, logged_since_start: &str, wanted: &str) -> bool {
    clicked && logged_since_start.contains(wanted)
}

#[cfg(test)]
mod tests {
    #[test]
    fn empty_antivirus_report_is_unknown() {
        assert_eq!(super::known_antivirus(String::new()), None);
        assert_eq!(super::known_antivirus("  ".into()), None);
        assert_eq!(
            super::known_antivirus("Defender".into()),
            Some("Defender".into())
        );
    }

    #[test]
    fn a_browser_out_of_memory_is_told_in_the_advice() {
        let f = super::browser_failure("built-in browser: browser/out_of_memory: x".into());
        assert_eq!(f.advice, crate::i18n::tr("diag-advice-browser-memory"));
        let f = super::browser_failure("built-in browser: browser/exited_early: x".into());
        assert_eq!(f.advice, crate::i18n::tr("diag-advice-built-in-browser"));
    }

    #[test]
    fn user_browser_needs_click_and_new_request() {
        let wanted = "/hello-abc";
        // The built-in browser's request before the step does not count.
        assert!(!super::user_browser_answered(
            false,
            "GET /hello-abc",
            wanted
        ));
        assert!(!super::user_browser_answered(true, "", wanted));
        assert!(super::user_browser_answered(
            true,
            "GET /hello-abc 200",
            wanted
        ));
    }
}
