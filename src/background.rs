//! The core process (SPEC.md §Běh na pozadí s ikonou): icon, notifications,
//! update check and the app's background work, without any window. `Core`
//! holds the rules and is tested without a display; `system` runs them.

use crate::domain_requests::{Decision, View};
#[cfg(feature = "mcp")]
use crate::health::Problem;
use crate::i18n::{tr, tr_args};
use crate::ipc::{Confirm, ConnId, Message};
use crate::update::UpdateStatus;

/// Things the core reacts to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A repair of the diagnostics ended (`repair/R3`).
    Repaired,
    /// Icon, menu, notification or the first start without `--background`.
    OpenRequested,
    /// The window process started before the slow start of the core
    /// (`ui/R17`); it connects once the core listens.
    WindowSpawned,
    /// "Ukončit" in the icon menu.
    /// Without a question, e.g. the icon cannot be shown.
    QuitRequested,
    /// Ukončit in the icon menu.
    QuitFromMenu,
    Message(ConnId, Message),
    Closed(ConnId),
    /// The window process ended (also before it managed to connect).
    WindowExited,
    UpdateChanged(UpdateStatus),
    /// The app's quit check for a `ShutdownConfirm` from this connection:
    /// a description of its running work, or `None`.
    QuitChecked(ConnId, Option<String>),
    /// The open requests of agents for a domain changed.
    DomainRequests(Vec<View>),
    ProjectRequests(Vec<crate::project_requests::View>),
    /// Requests for add-ons and their state changed.
    Addons(crate::addons::Info),
    /// Projects whose agent asks to turn on the backup (`github/R10`).
    BackupRequests(Vec<std::path::PathBuf>),
    /// New versions of templates waiting for the user (`templates/R11`).
    #[cfg(feature = "mcp")]
    TemplateRequests(Vec<crate::template_updates::UpdateRequest>),
    /// Progress of Stáhnout projekty (`github/R6`).
    #[cfg(feature = "mcp")]
    Downloads(Vec<crate::downloads::Progress>),
    /// Zastavit práci or Pokračovat in the icon menu.
    StopWorkToggled,
    /// The saved state when the core starts.
    WorkStopped(bool),
    Published(Vec<crate::ports::PublishedAddress>),
    /// Projects whose folder disappeared, after every comparison.
    Missing(Vec<crate::missing::Missing>),
    /// Linux started (`None`) or the system refused a part of it.
    LinuxBlocked(Option<crate::antivirus::Blocked>),
    /// Progress of the diagnostics.
    Diagnostics(crate::diagnostics::Report),
    /// Whether the welcome screen still waits (`ui/R11`).
    Onboarding(bool),
    /// Vypnout Linux in the icon menu.
    StopLinuxRequested,
    /// Work on projects changed (`ui/R13`).
    #[cfg(feature = "mcp")]
    Activity(crate::activity::Snapshot),
    #[cfg(feature = "mcp")]
    RemoteTested(crate::remote_service::TestResult),
    /// A change of a secret failed (U-82).
    SecretFailed(crate::project_secrets::SecretFailed),
    /// A project was closed, or could not be (`projects/R19`).
    #[cfg(feature = "mcp")]
    ProjectClosed(Result<crate::closing::Closed, (std::path::PathBuf, String)>),
    /// The result of a choice about profiles.
    #[cfg(feature = "mcp")]
    ProfileDone(Result<Option<String>, String>),
    /// The core read a pasted link for the preview (`templates/R10`).
    #[cfg(feature = "mcp")]
    TemplatePreview(Result<crate::template_updates::LinkPreview, String>),
    /// Parts of the app that failed (`logging/R5`).
    #[cfg(feature = "mcp")]
    Problems(Vec<Problem>),
}

/// System notification shown by the core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    StillRunning,
    NewVersion(String),
    WindowFailed,
    /// An agent asks for a domain; the name of the project folder.
    DomainRequest(String),
    /// An agent asks for a project: client and project name.
    /// Agent, project and whether the project is to be created.
    /// Client, project, create, template.
    ProjectRequest(String, String, bool, Option<String>),
    /// A part of the app did not run, most likely an antivirus.
    LinuxBlocked(String),
    /// An agent asks to back up a project with its own git.
    BackupRequest(String),
    /// A new version of a template for a project: project, template.
    TemplateRequest(String, String),
    /// An agent needs an add-on: client, project, add-on.
    AddonRequest(String, String, String),
    #[cfg(feature = "mcp")]
    Problem(Problem),
}

impl Notice {
    pub fn text(&self) -> String {
        match self {
            Notice::StillRunning if cfg!(target_os = "linux") => tr("notice-still-running-linux"),
            Notice::StillRunning if cfg!(target_os = "macos") => tr("notice-still-running-macos"),
            Notice::StillRunning => tr("notice-still-running"),
            Notice::NewVersion(version) => {
                tr_args("update-available", &[("version", version.as_str().into())])
            }
            Notice::WindowFailed => tr("notice-window-failed"),
            Notice::DomainRequest(project) => tr_args(
                "notice-domain-request",
                &[("project", project.as_str().into())],
            ),
            Notice::ProjectRequest(client, project, create, template) => {
                // The same sentence as in the window (U-41).
                let request =
                    crate::project_requests::title(client, project, *create, template.as_deref());
                tr_args("notice-project-request", &[("request", request.into())])
            }
            Notice::LinuxBlocked(component) => tr_args(
                "antivirus-blocked",
                &[("component", component.as_str().into())],
            ),
            #[cfg(feature = "mcp")]
            Notice::Problem(problem) => problem.text(),
            Notice::BackupRequest(project) => tr_args(
                "notice-backup-request",
                &[("project", project.as_str().into())],
            ),
            Notice::TemplateRequest(project, template) => tr_args(
                "notice-template-request",
                &[
                    ("project", project.as_str().into()),
                    ("template", template.as_str().into()),
                ],
            ),
            Notice::AddonRequest(client, project, addon) => tr_args(
                "notice-addon-request",
                &[(
                    "request",
                    crate::addons::request_title(client, project, addon).into(),
                )],
            ),
        }
    }
}

/// What the runtime must do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    SpawnWindow,
    Send(ConnId, Message),
    Notify(Notice),
    ReloadSettings,
    InstallUpdate,
    RepairApp,
    /// Save and pass on the user's decision about a domain.
    DecideDomain(Decision),
    ChangeNetwork(std::path::PathBuf, crate::store::NetworkChange),
    Unpublish(std::path::PathBuf, u16),
    DecideProject(crate::project_requests::Decision),
    DecideAddon(crate::addons::Decision),
    InstallAddon(String),
    RepairSystem,
    RepairAddon(String),
    UninstallAddon(String),
    /// Project id and the agent's name in the window.
    RevokeGrants(String, String),
    ChangeSecret(std::path::PathBuf, crate::project_secrets::SecretChange),
    /// `true` from the window.
    RunDiagnostics(bool),
    InitGit(std::path::PathBuf),
    Backup(std::path::PathBuf, bool, Option<String>),
    DenyBackup(std::path::PathBuf),
    Download(Vec<String>),
    SettingsBackupNow,
    DiagnosticsPageOpened,
    StopDiagnostics,
    #[cfg(feature = "mcp")]
    GitView(std::path::PathBuf, Option<crate::git_changes::Op>),
    AddWithheld(std::path::PathBuf, String, String),
    StopLinux,
    AcceptLicense,
    SaveSlowLinuxNoted,
    #[cfg(feature = "mcp")]
    ChangeRemote(std::path::PathBuf, crate::remote_service::RemoteChange),
    #[cfg(feature = "mcp")]
    Template(crate::templates_ui::TemplateAction),
    #[cfg(feature = "mcp")]
    ProjectOp(std::path::PathBuf, bool, bool),
    #[cfg(feature = "mcp")]
    Profile(crate::browser_profiles::ProfileAction),
    #[cfg(feature = "mcp")]
    MeasureHome(std::path::PathBuf),
    #[cfg(feature = "mcp")]
    CloseProject(std::path::PathBuf),
    StopWork,
    ResumeWork,
    /// End commands and servers of a project whose folder disappeared.
    EndProject(std::path::PathBuf),
    ResolveMissing(crate::missing::Resolve),
    /// Ask the app's quit check, then report `Event::QuitChecked`.
    CheckQuit(ConnId),
    /// The core quits for an update: tell the connectors (SPEC.md §Místní MCP server).
    MarkUpdating,
    /// Wait for the window process to end (kill it when it hangs) and exit.
    ShutDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Window {
    #[default]
    Closed,
    Starting,
    Open(ConnId),
}

/// Rules of the core: at most one window, the app quits only from the menu
/// or for an update.
#[derive(Debug, Default)]
pub struct Core {
    window: Window,
    quitting: bool,
    update: UpdateStatus,
    announced: Option<String>,
    /// A `--quit --confirm` waiting for the user: its connection and the
    /// question.
    confirming: Option<(ConnId, String)>,
    requests: Vec<View>,
    project_requests: Vec<crate::project_requests::View>,
    addons: crate::addons::Info,
    backup_requests: Vec<std::path::PathBuf>,
    #[cfg(feature = "mcp")]
    template_requests: Vec<crate::template_updates::UpdateRequest>,
    #[cfg(feature = "mcp")]
    downloads: Vec<crate::downloads::Progress>,
    /// The user stopped all work (`ui/R14`).
    stopped: bool,
    published: Vec<crate::ports::PublishedAddress>,
    blocked: Option<crate::antivirus::Blocked>,
    missing: Vec<crate::missing::Missing>,
    #[cfg(feature = "mcp")]
    problems: Vec<Problem>,
    diagnostics: crate::diagnostics::Report,
    /// `--test` connections that follow the diagnostics.
    diagnostics_watchers: Vec<ConnId>,
    /// From the request to the last report.
    diagnostics_active: bool,
    /// The user closed the check; what it started is being ended (U-40).
    diagnostics_stopping: bool,
    /// A new check waits for that.
    diagnostics_again: bool,
    /// The welcome screen waits for the user's choice (`ui/R11`).
    onboarding: bool,
    /// Waits for the window to ask the user.
    confirm: Option<Confirm>,
    #[cfg(feature = "mcp")]
    activity: crate::activity::Snapshot,
}

impl Core {
    pub fn handle(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::OpenRequested => self.open(),
            Event::QuitRequested => self.quit(),
            Event::Message(conn, message) => self.message(conn, message),
            Event::Closed(conn) => {
                self.diagnostics_watchers.retain(|c| *c != conn);
                if self.confirming.as_ref().is_some_and(|(c, _)| *c == conn) {
                    self.confirming = None;
                }
                if self.window == Window::Open(conn) {
                    self.window = Window::Closed;
                    let mut effects = self.stop_diagnostics();
                    effects.extend(self.cancel_quit());
                    return effects;
                }
                vec![]
            }
            Event::WindowExited => {
                let failed = self.window == Window::Starting && !self.quitting;
                if self.window == Window::Starting {
                    self.window = Window::Closed;
                }
                // Without a window nobody can confirm: the app keeps running.
                let mut effects = if self.window == Window::Closed {
                    self.cancel_quit()
                } else {
                    vec![]
                };
                if failed {
                    effects.push(Effect::Notify(Notice::WindowFailed));
                }
                effects
            }
            Event::UpdateChanged(status) => self.update_changed(status),
            Event::QuitChecked(conn, running) => self.quit_checked(conn, running),
            Event::DomainRequests(requests) => self.requests_changed(requests),
            Event::ProjectRequests(requests) => self.project_requests_changed(requests),
            Event::Addons(info) => self.addons_changed(info),
            #[cfg(feature = "mcp")]
            Event::Downloads(list) => {
                self.downloads = list;
                match self.window {
                    Window::Open(conn) => {
                        vec![Effect::Send(
                            conn,
                            Message::Downloads(self.downloads.clone()),
                        )]
                    }
                    _ => vec![],
                }
            }
            #[cfg(feature = "mcp")]
            Event::TemplateRequests(requests) => {
                let mut effects: Vec<Effect> = requests
                    .iter()
                    .filter(|r| {
                        !self
                            .template_requests
                            .iter()
                            .any(|o| o.folder == r.folder && o.newest == r.newest)
                    })
                    .map(|r| {
                        Effect::Notify(Notice::TemplateRequest(
                            r.project.clone(),
                            r.template.clone(),
                        ))
                    })
                    .collect();
                self.template_requests = requests;
                if let Window::Open(conn) = self.window {
                    effects.push(Effect::Send(
                        conn,
                        Message::TemplateRequests(self.template_requests.clone()),
                    ));
                }
                effects
            }
            Event::BackupRequests(requests) => {
                let mut effects: Vec<Effect> = requests
                    .iter()
                    .filter(|f| !self.backup_requests.contains(f))
                    .map(|f| {
                        let name = f.file_name().unwrap_or_default().to_string_lossy();
                        Effect::Notify(Notice::BackupRequest(name.into_owned()))
                    })
                    .collect();
                self.backup_requests = requests;
                if let Window::Open(conn) = self.window {
                    effects.push(Effect::Send(
                        conn,
                        Message::BackupRequests(self.backup_requests.clone()),
                    ));
                }
                effects
            }
            Event::StopWorkToggled => self.set_stopped(!self.stopped),
            Event::WorkStopped(stopped) => {
                self.stopped = stopped;
                self.tell_stopped()
            }
            Event::Missing(list) => {
                let mut effects: Vec<Effect> = list
                    .iter()
                    .filter(|m| !self.missing.iter().any(|old| old.folder == m.folder))
                    .map(|m| Effect::EndProject(m.folder.clone()))
                    .collect();
                let warn = !effects.is_empty();
                let changed = list != self.missing;
                self.missing = list;
                if changed && let Window::Open(conn) = self.window {
                    effects.push(Effect::Send(conn, Message::Missing(self.missing.clone())));
                }
                // The warning opens also when the window is closed.
                if warn && !matches!(self.window, Window::Open(_)) {
                    effects.extend(self.open());
                }
                effects
            }
            Event::SecretFailed(failed) => match self.window {
                Window::Open(conn) => vec![Effect::Send(conn, Message::SecretFailed(failed))],
                _ => vec![],
            },
            #[cfg(feature = "mcp")]
            Event::ProjectClosed(closed) => match self.window {
                Window::Open(conn) => vec![Effect::Send(conn, Message::ProjectClosed(closed))],
                _ => vec![],
            },
            #[cfg(feature = "mcp")]
            Event::TemplatePreview(got) => match self.window {
                Window::Open(conn) => vec![Effect::Send(conn, Message::TemplatePreview(got))],
                _ => vec![],
            },
            #[cfg(feature = "mcp")]
            Event::ProfileDone(done) => match self.window {
                Window::Open(conn) => vec![Effect::Send(conn, Message::ProfileDone(done))],
                _ => vec![],
            },
            #[cfg(feature = "mcp")]
            Event::RemoteTested(result) => match self.window {
                Window::Open(conn) => vec![Effect::Send(conn, Message::RemoteTested(result))],
                _ => vec![],
            },
            #[cfg(feature = "mcp")]
            Event::Activity(snapshot) => {
                self.activity = snapshot;
                match self.window {
                    Window::Open(conn) => {
                        vec![Effect::Send(conn, Message::Activity(self.activity.clone()))]
                    }
                    _ => vec![],
                }
            }
            Event::StopLinuxRequested if self.stop_needs_confirm() => {
                self.confirm(Confirm::StopLinux)
            }
            Event::StopLinuxRequested => vec![Effect::StopLinux],
            Event::QuitFromMenu if self.commands_run() => self.confirm(Confirm::Quit),
            Event::QuitFromMenu => self.quit(),
            Event::Onboarding(waiting) => {
                self.onboarding = waiting;
                vec![]
            }
            Event::WindowSpawned => {
                if self.window == Window::Closed {
                    self.window = Window::Starting;
                }
                vec![]
            }
            // A repair ended: the diagnostics runs again (`repair/R3`).
            Event::Repaired if self.stopped || self.onboarding => vec![],
            Event::Repaired if self.diagnostics_stopping => {
                self.diagnostics_again = true;
                vec![]
            }
            Event::Repaired if self.diagnostics_active => vec![],
            Event::Repaired => {
                self.diagnostics_active = true;
                self.diagnostics = crate::diagnostics::Report::default();
                vec![Effect::RunDiagnostics(true)]
            }
            Event::Diagnostics(report) if self.diagnostics_stopping => {
                if report.finished.is_none() {
                    return vec![];
                }
                self.diagnostics_stopping = false;
                if std::mem::take(&mut self.diagnostics_again) {
                    self.diagnostics_active = true;
                    vec![Effect::RunDiagnostics(self.diagnostics_watchers.is_empty())]
                } else {
                    vec![]
                }
            }
            Event::Diagnostics(report) => {
                self.diagnostics = report;
                let mut to = self.diagnostics_watchers.clone();
                if let Window::Open(conn) = self.window {
                    to.push(conn);
                }
                if self.diagnostics.finished.is_some() {
                    self.diagnostics_active = false;
                    self.diagnostics_watchers.clear();
                }
                to.into_iter()
                    .map(|conn| Effect::Send(conn, Message::Diagnostics(self.diagnostics.clone())))
                    .collect()
            }
            Event::LinuxBlocked(blocked) => {
                let new = blocked.is_some() && blocked != self.blocked;
                self.blocked = blocked;
                let mut effects = Vec::new();
                if let (true, Some(b)) = (new, &self.blocked) {
                    effects.push(Effect::Notify(Notice::LinuxBlocked(b.component.clone())));
                }
                if let Window::Open(conn) = self.window {
                    effects.push(Effect::Send(
                        conn,
                        Message::LinuxBlocked(self.blocked.clone()),
                    ));
                }
                effects
            }
            #[cfg(feature = "mcp")]
            Event::Problems(problems) => {
                let new = problems.iter().filter(|p| !self.problems.contains(p));
                let mut effects: Vec<Effect> =
                    new.map(|p| Effect::Notify(Notice::Problem(*p))).collect();
                self.problems = problems;
                if let Window::Open(conn) = self.window {
                    effects.push(Effect::Send(conn, Message::Problems(self.problems.clone())));
                }
                effects
            }
            Event::Published(published) => {
                self.published = published;
                match self.window {
                    Window::Open(conn) => {
                        vec![Effect::Send(
                            conn,
                            Message::Published(self.published.clone()),
                        )]
                    }
                    _ => vec![],
                }
            }
        }
    }

    /// Requests of agents wait for the user: notify once per new request,
    /// the window shows them all.
    fn requests_changed(&mut self, requests: Vec<View>) -> Vec<Effect> {
        let mut effects = vec![];
        for new in requests.iter().filter(|r| !self.requests.contains(r)) {
            let project = new.folder.file_name().unwrap_or_default();
            let project = project.to_string_lossy().into_owned();
            effects.push(Effect::Notify(Notice::DomainRequest(project)));
        }
        self.requests = requests;
        if let Window::Open(conn) = self.window {
            effects.push(Effect::Send(
                conn,
                Message::DomainRequests(self.requests.clone()),
            ));
        }
        effects
    }

    fn addons_changed(&mut self, info: crate::addons::Info) -> Vec<Effect> {
        let mut effects = vec![];
        for new in info.requests.iter().filter(|r| {
            r.state == crate::addons::RequestState::Pending
                && !self.addons.requests.iter().any(|o| o.id == r.id)
        }) {
            effects.push(Effect::Notify(Notice::AddonRequest(
                new.client.clone(),
                new.project.clone(),
                new.addon.clone(),
            )));
        }
        self.addons = info;
        if let Window::Open(conn) = self.window {
            effects.push(Effect::Send(conn, Message::Addons(self.addons.clone())));
        }
        effects
    }

    fn project_requests_changed(
        &mut self,
        requests: Vec<crate::project_requests::View>,
    ) -> Vec<Effect> {
        let mut effects = vec![];
        for new in requests
            .iter()
            .filter(|r| !self.project_requests.iter().any(|o| o.id == r.id))
        {
            let project = new.folder.file_name().unwrap_or_default();
            let project = project.to_string_lossy().into_owned();
            effects.push(Effect::Notify(Notice::ProjectRequest(
                new.client.clone(),
                project,
                new.create,
                new.template_label.clone(),
            )));
        }
        self.project_requests = requests;
        if let Window::Open(conn) = self.window {
            effects.push(Effect::Send(
                conn,
                Message::ProjectRequests(self.project_requests.clone()),
            ));
        }
        effects
    }

    fn set_stopped(&mut self, stopped: bool) -> Vec<Effect> {
        self.stopped = stopped;
        let mut effects = vec![if stopped {
            Effect::StopWork
        } else {
            Effect::ResumeWork
        }];
        effects.extend(self.tell_stopped());
        effects
    }

    fn tell_stopped(&self) -> Vec<Effect> {
        match self.window {
            Window::Open(conn) => vec![Effect::Send(conn, Message::WorkStopped(self.stopped))],
            _ => vec![],
        }
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped
    }

    /// Whether a request waits for the user (the icon draws attention).
    pub fn needs_attention(&self) -> bool {
        !self.requests.is_empty()
            || !self.project_requests.is_empty()
            || !self.backup_requests.is_empty()
            || self.template_requests_open()
            || self.onboarding
    }

    #[cfg(feature = "mcp")]
    fn template_requests_open(&self) -> bool {
        !self.template_requests.is_empty()
    }

    #[cfg(not(feature = "mcp"))]
    fn template_requests_open(&self) -> bool {
        false
    }

    pub fn window_closed(&self) -> bool {
        self.window == Window::Closed
    }

    /// The window process was started but has not connected yet.
    pub fn window_starting(&self) -> bool {
        self.window == Window::Starting
    }

    fn open(&mut self) -> Vec<Effect> {
        if self.quitting {
            return vec![];
        }
        match self.window {
            Window::Closed => {
                self.window = Window::Starting;
                vec![Effect::SpawnWindow]
            }
            Window::Starting => vec![],
            Window::Open(conn) => vec![Effect::Send(conn, Message::Focus)],
        }
    }

    /// A part of the app failed and the user has not closed it.
    pub fn has_problem(&self) -> bool {
        #[cfg(feature = "mcp")]
        return !self.problems.is_empty();
        #[cfg(not(feature = "mcp"))]
        false
    }

    /// The window no longer shows the check: ends it with everything it
    /// started (U-40), unless `--test` follows it.
    fn stop_diagnostics(&mut self) -> Vec<Effect> {
        self.diagnostics_again = false;
        if !self.diagnostics_active || !self.diagnostics_watchers.is_empty() {
            return vec![];
        }
        self.diagnostics = crate::diagnostics::Report::default();
        self.diagnostics_active = false;
        self.diagnostics_stopping = true;
        let mut effects = vec![Effect::StopDiagnostics];
        if let Window::Open(conn) = self.window {
            effects.push(Effect::Send(
                conn,
                Message::Diagnostics(self.diagnostics.clone()),
            ));
        }
        effects
    }

    /// Background commands of agents run and would end.
    fn commands_run(&self) -> bool {
        #[cfg(feature = "mcp")]
        return self.activity.commands_run();
        #[cfg(not(feature = "mcp"))]
        false
    }

    /// Vypnout Linux asks also during an installation of an add-on.
    fn stop_needs_confirm(&self) -> bool {
        self.commands_run() || crate::addons::installing(&self.addons.views).is_some()
    }

    /// Asks in the window, opened for it when needed.
    fn confirm(&mut self, confirm: Confirm) -> Vec<Effect> {
        let mut effects = self.open();
        if let Window::Open(conn) = self.window {
            effects.push(Effect::Send(conn, Message::Confirm(confirm)));
        } else {
            self.confirm = Some(confirm);
        }
        effects
    }

    /// What the icon and its menu show (`ui/R6`, `ui/R13`).
    pub fn menu_info(&self) -> crate::tray::MenuInfo {
        crate::tray::MenuInfo {
            stopped: self.stopped,
            #[cfg(feature = "mcp")]
            connected: self.activity.connected_agents,
            #[cfg(feature = "mcp")]
            linux: self.activity.linux != crate::activity::LinuxState::Stopped,
            #[cfg(not(feature = "mcp"))]
            connected: 0,
            #[cfg(not(feature = "mcp"))]
            linux: false,
        }
    }

    fn quit(&mut self) -> Vec<Effect> {
        if self.quitting {
            return vec![];
        }
        self.quitting = true;
        let mut effects = vec![];
        if let Some((conn, _)) = self.confirming.take() {
            effects.push(Effect::Send(conn, Message::Quit));
        }
        if let Window::Open(conn) = self.window {
            effects.push(Effect::Send(conn, Message::Quit));
        }
        effects.push(Effect::ShutDown);
        effects
    }

    /// Quit asked by an installer or uninstaller (`--quit --confirm`): agents
    /// get `app_updating` also after the core ends (runtime.md §Ukončení
    /// bod 1, U-169).
    fn installer_quit(&mut self) -> Vec<Effect> {
        if self.quitting {
            return vec![];
        }
        let mut effects = vec![Effect::MarkUpdating];
        effects.extend(self.quit());
        effects
    }

    fn message(&mut self, conn: ConnId, message: Message) -> Vec<Effect> {
        let from_window = self.window == Window::Open(conn);
        match message {
            // Not confirmed while quitting: the new process waits for the
            // lock and becomes the next core.
            Message::Open if self.quitting => vec![],
            Message::Open => {
                let mut effects = vec![Effect::Send(conn, Message::Accepted)];
                effects.extend(self.open());
                effects
            }
            Message::Shutdown => self.quit(),
            Message::ShutdownConfirm if self.quitting => vec![],
            Message::ShutdownConfirm => {
                let mut effects = self.cancel_quit();
                effects.push(Effect::CheckQuit(conn));
                effects
            }
            Message::QuitAnswer { confirmed } if from_window && self.confirming.is_some() => {
                if confirmed {
                    self.installer_quit()
                } else {
                    self.cancel_quit()
                }
            }
            Message::WindowReady if self.quitting => vec![Effect::Send(conn, Message::Quit)],
            Message::WindowReady => {
                if matches!(self.window, Window::Open(_)) {
                    return vec![Effect::Send(conn, Message::Rejected)];
                }
                self.window = Window::Open(conn);
                let mut effects = vec![
                    Effect::Send(conn, Message::Accepted),
                    Effect::Send(conn, Message::Update(self.update.clone())),
                    Effect::Send(conn, Message::DomainRequests(self.requests.clone())),
                    Effect::Send(
                        conn,
                        Message::ProjectRequests(self.project_requests.clone()),
                    ),
                    Effect::Send(conn, Message::BackupRequests(self.backup_requests.clone())),
                    #[cfg(feature = "mcp")]
                    Effect::Send(
                        conn,
                        Message::TemplateRequests(self.template_requests.clone()),
                    ),
                    Effect::Send(conn, Message::Addons(self.addons.clone())),
                    Effect::Send(conn, Message::WorkStopped(self.stopped)),
                    Effect::Send(conn, Message::Published(self.published.clone())),
                    Effect::Send(conn, Message::LinuxBlocked(self.blocked.clone())),
                    Effect::Send(conn, Message::Missing(self.missing.clone())),
                    Effect::Send(conn, Message::Diagnostics(self.diagnostics.clone())),
                    #[cfg(feature = "mcp")]
                    Effect::Send(conn, Message::Problems(self.problems.clone())),
                    #[cfg(feature = "mcp")]
                    Effect::Send(conn, Message::Activity(self.activity.clone())),
                    #[cfg(feature = "mcp")]
                    Effect::Send(conn, Message::Downloads(self.downloads.clone())),
                ];
                if let Some(confirm) = self.confirm.take() {
                    effects.push(Effect::Send(conn, Message::Confirm(confirm)));
                }
                if let Some((_, text)) = &self.confirming {
                    effects.push(Effect::Send(
                        conn,
                        Message::ConfirmQuit { text: text.clone() },
                    ));
                }
                effects
            }
            Message::SettingsChanged if from_window => vec![Effect::ReloadSettings],
            Message::InstallUpdate if from_window => vec![Effect::InstallUpdate],
            Message::RepairApp if from_window => vec![Effect::RepairApp],
            Message::CloseHint if from_window => vec![Effect::Notify(Notice::StillRunning)],
            // Only the window decides, never a connector or another program.
            Message::DecideDomain(decision) if from_window => vec![Effect::DecideDomain(decision)],
            Message::ChangeNetwork { folder, change } if from_window => {
                vec![Effect::ChangeNetwork(folder, change)]
            }
            Message::Unpublish { folder, linux_port } if from_window => {
                vec![Effect::Unpublish(folder, linux_port)]
            }
            Message::DecideProject(decision) if from_window => {
                vec![Effect::DecideProject(decision)]
            }
            Message::DecideAddon(decision) if from_window => vec![Effect::DecideAddon(decision)],
            Message::InstallAddon(id) if from_window => vec![Effect::InstallAddon(id)],
            // Inactive while work is stopped, like the diagnostics (`ui/R14`).
            Message::RepairSystem if from_window && !self.stopped => vec![Effect::RepairSystem],
            Message::RepairAddon(id) if from_window && !self.stopped => {
                vec![Effect::RepairAddon(id)]
            }
            Message::UninstallAddon(id) if from_window => vec![Effect::UninstallAddon(id)],
            Message::StopWork if from_window => self.set_stopped(true),
            Message::ResumeWork if from_window => self.set_stopped(false),
            Message::RevokeGrants { project_id, agent } if from_window => {
                vec![Effect::RevokeGrants(project_id, agent)]
            }
            Message::InitGit { folder } if from_window => vec![Effect::InitGit(folder)],
            Message::Backup {
                folder,
                on,
                existing,
            } if from_window => vec![Effect::Backup(folder, on, existing)],
            Message::DenyBackup { folder } if from_window => vec![Effect::DenyBackup(folder)],
            Message::Download(repositories) if from_window => vec![Effect::Download(repositories)],
            Message::SettingsBackupNow if from_window => vec![Effect::SettingsBackupNow],
            Message::DiagnosticsPageOpened if from_window => vec![Effect::DiagnosticsPageOpened],
            #[cfg(feature = "mcp")]
            Message::GitView { folder, op } if from_window => vec![Effect::GitView(folder, op)],
            Message::AddWithheld { folder, path, sha } if from_window => {
                vec![Effect::AddWithheld(folder, path, sha)]
            }
            Message::StopLinux if from_window => vec![Effect::StopLinux],
            Message::SlowLinuxNoted if from_window => vec![Effect::SaveSlowLinuxNoted],
            Message::AcceptLicense if from_window => {
                vec![Effect::AcceptLicense]
            }
            #[cfg(feature = "mcp")]
            Message::Template(action) if from_window => vec![Effect::Template(action)],
            #[cfg(feature = "mcp")]
            Message::ProjectOp {
                folder,
                delete,
                delete_profile,
            } if from_window => {
                vec![Effect::ProjectOp(folder, delete, delete_profile)]
            }
            #[cfg(feature = "mcp")]
            Message::Profile(action) if from_window => vec![Effect::Profile(action)],
            #[cfg(feature = "mcp")]
            Message::MeasureHome { folder } if from_window => vec![Effect::MeasureHome(folder)],
            #[cfg(feature = "mcp")]
            Message::CloseProject { folder } if from_window => vec![Effect::CloseProject(folder)],
            #[cfg(feature = "mcp")]
            Message::ChangeRemote { folder, change } if from_window => {
                vec![Effect::ChangeRemote(folder, change)]
            }
            #[cfg(feature = "mcp")]
            Message::DismissProblem(problem) if from_window => {
                crate::health::dismiss(problem);
                vec![]
            }
            Message::StopDiagnostics if from_window => self.stop_diagnostics(),
            // Also `--test` of the same user, which then follows the report.
            Message::RunDiagnostics => {
                if !from_window && !self.diagnostics_watchers.contains(&conn) {
                    self.diagnostics_watchers.push(conn);
                }
                if self.onboarding {
                    // Before Pokračovat on the welcome screen nothing starts
                    // Linux or makes a folder (`ui/R11`, U-160).
                    self.diagnostics_watchers.retain(|c| *c != conn);
                    let report = crate::diagnostics::Report {
                        finished: Some(false),
                        ..Default::default()
                    };
                    vec![Effect::Send(conn, Message::Diagnostics(report))]
                } else if self.stopped {
                    // Linux does not start until Pokračovat (diagnostics.md
                    // §Zastavená práce); `--test` is told so.
                    let report = crate::diagnostics::Report {
                        finished: Some(false),
                        work_stopped: true,
                        ..Default::default()
                    };
                    self.diagnostics_watchers.retain(|c| *c != conn);
                    vec![Effect::Send(conn, Message::Diagnostics(report))]
                } else if self.diagnostics_stopping {
                    self.diagnostics_again = true;
                    vec![]
                } else if self.diagnostics_active {
                    vec![]
                } else {
                    self.diagnostics_active = true;
                    self.diagnostics = crate::diagnostics::Report::default();
                    vec![Effect::RunDiagnostics(from_window)]
                }
            }
            Message::ChangeSecret { folder, change } if from_window => {
                vec![Effect::ChangeSecret(folder, change)]
            }
            Message::ResolveMissing(choice) if from_window => vec![Effect::ResolveMissing(choice)],
            other => {
                crate::events::warning("core", "unexpected-message")
                    .detail(format!("{other:?}"))
                    .send();
                vec![]
            }
        }
    }

    /// The user is not asked any more: the `--quit` gets its answer.
    fn cancel_quit(&mut self) -> Vec<Effect> {
        match self.confirming.take() {
            Some((conn, _)) => vec![Effect::Send(conn, Message::QuitCancelled)],
            None => vec![],
        }
    }

    fn quit_checked(&mut self, conn: ConnId, running: Option<String>) -> Vec<Effect> {
        let Some(text) = running else {
            return self.installer_quit();
        };
        if self.quitting {
            return vec![];
        }
        self.confirming = Some((conn, text.clone()));
        let mut effects = vec![Effect::Send(conn, Message::QuitAsked)];
        match self.window {
            Window::Open(window) => {
                effects.push(Effect::Send(window, Message::ConfirmQuit { text }));
                effects.push(Effect::Send(window, Message::Focus));
            }
            // The question goes to the window once it connects.
            Window::Starting => {}
            Window::Closed => effects.extend(self.open()),
        }
        effects
    }

    fn update_changed(&mut self, status: UpdateStatus) -> Vec<Effect> {
        self.update = status.clone();
        let mut effects = vec![];
        if let Some(available) = &status.available {
            let version = available.version.to_string();
            if self.announced.as_ref() != Some(&version) {
                self.announced = Some(version.clone());
                effects.push(Effect::Notify(Notice::NewVersion(version)));
            }
        }
        if let Window::Open(conn) = self.window {
            effects.push(Effect::Send(conn, Message::Update(status.clone())));
        }
        if status.installer_started && !self.quitting {
            effects.push(Effect::MarkUpdating);
            effects.extend(self.quit());
        }
        effects
    }
}

#[cfg(core_process)]
pub mod system {
    //! Runtime of the core. `Runtime` applies the effects of `Core`; the
    //! loop that pumps its signals is per system: on Windows and macOS a winit event
    //! loop without windows (the icon needs its messages), on Linux a plain
    //! channel (the icon talks D-Bus on its own thread).

    use std::collections::HashMap;
    use std::process::{Child, Command};
    use std::sync::Arc;
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    use super::{Core, Effect, Event};
    use crate::i18n::{self, tr_args};
    use crate::ipc::{self, ConnEvent, ConnId, Primary, Sender};
    use crate::logbook::Component;
    use crate::settings::Settings;
    use crate::tray::{self, MenuCommand, TrayState};
    use crate::update::Updater;

    const POLL: Duration = Duration::from_millis(250);
    /// Time for the window to close and the app's work to stop. Then the
    /// window is killed and the core exits anyway.
    const QUIT_TIMEOUT: Duration = Duration::from_secs(5);
    /// Right after sign-in the taskbar or the session bus may not exist yet.
    const ICON_RETRY: Duration = Duration::from_secs(2);
    const ICON_ATTEMPTS: u32 = 30;
    /// On Windows and macOS the icon is the only way to quit; on Linux the
    /// window has its own "Ukončit" and the app opens from the app list.
    const ICON_REQUIRED: bool = !cfg!(target_os = "linux");

    #[derive(Debug)]
    pub(super) enum Signal {
        Core(Event),
        Opened(ConnId, Sender),
        State(TrayState),
        Notify(String),
        #[cfg(feature = "mcp")]
        Connector(ipc::Connector),
    }

    type SendSignal = Arc<dyn Fn(Signal) + Send + Sync>;

    /// Access to the core for the app's background threads.
    #[derive(Clone)]
    pub struct CoreHandle {
        send: SendSignal,
        #[cfg(feature = "mcp")]
        mcp: Arc<std::sync::OnceLock<Arc<crate::mcp::Host>>>,
        quit_check: Arc<std::sync::Mutex<Option<QuitCheck>>>,
        #[cfg(feature = "mcp")]
        domains: Arc<std::sync::OnceLock<Domains>>,
        #[cfg(feature = "mcp")]
        access: Arc<std::sync::OnceLock<crate::access::Access>>,
        #[cfg(feature = "mcp")]
        addons: Arc<std::sync::OnceLock<crate::addon_service::AddonService>>,
        /// Compares the folders now.
        #[cfg(feature = "mcp")]
        compare_missing: Arc<std::sync::OnceLock<std::sync::mpsc::Sender<()>>>,
        /// Writes the settings backup now (Zkusit znovu, `backup/R6`).
        #[cfg(feature = "mcp")]
        settings_backup:
            Arc<std::sync::OnceLock<std::sync::mpsc::Sender<crate::settings_backup::Poke>>>,
        /// Runs the diagnostics; told every change of the report.
        #[cfg(feature = "mcp")]
        diagnostics: Arc<std::sync::OnceLock<DiagnosticsRunner>>,
    }

    #[cfg(feature = "mcp")]
    /// The report goes to the closure; `true` when the window asked (it
    /// waits for the click on the test page), `false` for `--test`.
    pub type DiagnosticsRunner =
        Arc<dyn Fn(Box<dyn Fn(crate::diagnostics::Report) + Send + Sync>, bool) + Send + Sync>;

    /// Requests of agents and the files a decision is saved to.
    #[cfg(feature = "mcp")]
    struct Domains {
        requests: Arc<crate::domain_requests::DomainRequests>,
        published: crate::published::Published,
        projects: std::path::PathBuf,
        state: std::path::PathBuf,
    }

    /// Describes the app's running work for the user, or `None` when nothing
    /// runs (SPEC.md §Instalátor pro Windows). Must not block.
    pub type QuitCheck = Box<dyn Fn() -> Option<String> + Send>;

    impl CoreHandle {
        fn send(&self, signal: Signal) {
            (self.send)(signal);
        }

        /// Changes the icon and its tooltip.
        pub fn set_state(&self, state: TrayState) {
            self.send(Signal::State(state));
        }

        /// System notification; clicking it opens the window.
        pub fn notify(&self, text: &str) {
            self.send(Signal::Notify(text.to_owned()));
        }

        /// Tells the user what failed and notes the code of it, not the text
        /// (`logging/R1`, `logging/R2`).
        pub fn notify_error(&self, component: Component, code: &'static str, text: &str) {
            crate::logbook::warning(component, "error_shown", code)
                .detail(text)
                .log();
            self.notify(text);
        }

        /// Before a manual install or uninstall (`--quit --confirm`) the core
        /// asks this check and lets the user confirm the running work.
        pub fn set_quit_check(&self, check: QuitCheck) {
            *self.quit_check.lock().unwrap() = Some(check);
        }

        /// Hands connectors over to the MCP server. Call it before `work`
        /// returns; the app stops the server in its `StopWork`.
        #[cfg(feature = "mcp")]
        pub fn serve_mcp(&self, host: Arc<crate::mcp::Host>) {
            assert!(self.mcp.set(host).is_ok(), "the MCP server is already set");
        }

        /// Shows requests of agents for a project in the window and carries
        /// out the user's decisions and removals.
        /// Tells the window when Linux could not start because the system
        /// refused a part of the app (spec platform/R10).
        #[cfg(feature = "mcp")]
        pub fn serve_linux_blocked(&self, linux: &crate::linux::Linux, vm: std::path::PathBuf) {
            let handle = self.clone();
            linux.set_start_listener(move |result| {
                let Err(error) = result else {
                    handle.send(Signal::Core(Event::LinuxBlocked(None)));
                    return;
                };
                let Some(mut blocked) = crate::antivirus::diagnose(&vm, error) else {
                    return;
                };
                let handle = handle.clone();
                // The antivirus and the hash take seconds; not under the lock of Linux.
                std::thread::spawn(move || {
                    blocked.antivirus = crate::antivirus::reported_antivirus();
                    #[cfg(feature = "auto-update")]
                    {
                        let path = blocked.component.clone();
                        blocked.sha256 = crate::update::net::installed_sha(&path)
                            .inspect_err(|e| {
                                crate::events::warning("update", "installed-file-not-checked")
                                    .failure(e)
                                    .send();
                            })
                            .ok()
                            .flatten();
                    }
                    handle.send(Signal::Core(Event::LinuxBlocked(Some(blocked))));
                });
            });
        }

        /// Tells the window about work on projects within 2 s (`ui/R13`).
        #[cfg(feature = "mcp")]
        pub fn serve_activity(&self, snapshot: Box<dyn Fn() -> crate::activity::Snapshot + Send>) {
            let handle = self.clone();
            std::thread::spawn(move || {
                let mut last = None;
                let mut problems = Default::default();
                let paths = (crate::store::state_path(), crate::store::projects_path());
                let mut outside = match paths {
                    (Ok(state), Ok(projects)) => {
                        Some(crate::decisions::Outside::new(&state, &projects))
                    }
                    _ => None,
                };
                // Decisions made in the window or by hand (`logging/R4`).
                let files: Vec<_> = [crate::store::state_path(), crate::store::projects_path()]
                    .into_iter()
                    .flatten()
                    .collect();
                let _watch = crate::file_watch::FileWatch::new(&files, crate::pulse::changed);
                let mut seen = 0;
                loop {
                    if let Some(outside) = &mut outside {
                        outside.look();
                    }
                    let found = crate::health::problems();
                    if found != problems {
                        let list = found.iter().copied().collect();
                        handle.send(Signal::Core(Event::Problems(list)));
                        problems = found;
                    }
                    let now = snapshot();
                    if last.as_ref() != Some(&now) {
                        handle.send(Signal::Core(Event::Activity(now.clone())));
                        last = Some(now);
                    }
                    // More changes at once go in one message.
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    crate::pulse::wait(&mut seen, std::time::Duration::from_secs(30));
                }
            });
        }

        /// Tells the core whether the welcome screen waits (`ui/R11`).
        pub fn set_onboarding(&self, waiting: bool) {
            self.send(Signal::Core(Event::Onboarding(waiting)));
        }

        /// Carries out Zkontrolovat, že vše funguje (`ui/R5`).
        #[cfg(feature = "mcp")]
        pub fn serve_diagnostics(&self, runner: DiagnosticsRunner) {
            let _ = self.diagnostics.set(runner);
        }

        /// Writes the settings backup after changes (`backup/R6`).
        #[cfg(feature = "mcp")]
        pub fn serve_settings_backup(&self, state: std::path::PathBuf) {
            let _ = self
                .settings_backup
                .set(crate::settings_backup::serve(state));
        }

        /// Compares folders of the root with the data of projects at once
        /// and then every minute (`projects/R17`).
        #[cfg(feature = "mcp")]
        pub fn serve_missing(
            &self,
            root: impl Fn() -> Option<std::path::PathBuf> + Send + 'static,
            projects: std::path::PathBuf,
            state: std::path::PathBuf,
        ) {
            let (poke, wait) = std::sync::mpsc::channel();
            let _ = self.compare_missing.set(poke);
            let handle = self.clone();
            std::thread::spawn(move || {
                let mut watch = crate::missing::Watch::default();
                loop {
                    if let Some(root) = root() {
                        let state_now = crate::store::State::load(&state);
                        let files = crate::store::ProjectsFile::open(projects.clone());
                        match state_now.and_then(|s| watch.compare(&s, &files, &root)) {
                            Ok(list) => handle.send(Signal::Core(Event::Missing(list))),
                            // An unavailable root makes nothing missing.
                            Err(e) => {
                                #[cfg(feature = "mcp")]
                                crate::logbook::warning(
                                    crate::logbook::Component::Files,
                                    "missing_projects_not_checked",
                                    "files/compare_projects",
                                )
                                .detail(&e)
                                .log();
                                #[cfg(not(feature = "mcp"))]
                                let _ = e;
                            }
                        }
                    }
                    match wait.recv_timeout(std::time::Duration::from_secs(60)) {
                        Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                    }
                }
            });
        }

        /// Shows requests and the state of add-ons in the window and carries
        /// out the user's decisions (`addons/R2`, `addons/R3`).
        #[cfg(feature = "mcp")]
        pub fn serve_addons(&self, addons: crate::addon_service::AddonService) {
            let handle = self.clone();
            addons.set_listener(move |info| handle.send(Signal::Core(Event::Addons(info))));
            let _ = self.addons.set(addons);
        }

        #[cfg(feature = "mcp")]
        pub fn serve_project_access(&self, access: crate::access::Access) {
            let handle = self.clone();
            access.requests.set_listener(move |open| {
                handle.send(Signal::Core(Event::ProjectRequests(open)));
            });
            let backup = self.clone();
            access.backup_requests.set_listener(move |open| {
                backup.send(Signal::Core(Event::BackupRequests(open)));
            });
            let templates = self.clone();
            crate::template_updates::TemplateUpdates::global().set_listener(move |open| {
                templates.send(Signal::Core(Event::TemplateRequests(open)));
            });
            // Zips no project needs go at the start (§Uložené verze); new
            // versions from a file are offered again, the requests live only
            // in memory (`templates/R11`, U-128).
            std::thread::spawn(|| {
                if let Ok(ctx) = crate::template_updates::Ctx::real() {
                    crate::template_updates::clean_at_start(&ctx);
                    crate::template_updates::check_all(&ctx);
                }
            });
            access.clone().watch_expiry();
            self.send(Signal::Core(Event::WorkStopped(access.is_stopped())));
            assert!(
                self.access.set(access).is_ok(),
                "project access is already set"
            );
        }

        /// Shows requests of agents for a domain in the window and saves the
        /// user's decisions to `projects` and `state`.
        #[cfg(feature = "mcp")]
        pub fn serve_domain_requests(
            &self,
            requests: Arc<crate::domain_requests::DomainRequests>,
            published: crate::published::Published,
            projects: std::path::PathBuf,
            state: std::path::PathBuf,
        ) {
            let handle = self.clone();
            requests.set_listener(move |open| {
                handle.send(Signal::Core(Event::DomainRequests(open)));
            });
            let handle = self.clone();
            published.set_listener(move |list| {
                handle.send(Signal::Core(Event::Published(list)));
            });
            let domains = Domains {
                requests,
                published,
                projects,
                state,
            };
            assert!(
                self.domains.set(domains).is_ok(),
                "domain requests are already set"
            );
        }
    }

    /// Stops the app's background work; may block, runs on its own thread.
    pub type StopWork = Box<dyn FnOnce() + Send>;

    /// What the loop does after handling the signals it had.
    enum Next {
        Exit,
        Wait(Option<Instant>),
    }

    struct Runtime {
        core: Core,
        handle: CoreHandle,
        updater: Updater,
        conns: HashMap<ConnId, Sender>,
        child: Option<Child>,
        state: TrayState,
        icon_ready: bool,
        icon_given_up: bool,
        icon_attempts: u32,
        next_icon_attempt: Instant,
        quit_deadline: Option<Instant>,
        stop_work: Option<StopWork>,
        stopping: Option<JoinHandle<()>>,
        error: Option<String>,
        _primary: Primary,
    }

    /// Runs the core until the user quits. `work` starts the app's own
    /// background work, must not block and returns how to stop it.
    pub fn run(
        primary: Primary,
        settings: &Settings,
        open_window: bool,
        early_window: Option<Child>,
        work: impl FnOnce(CoreHandle) -> StopWork,
    ) -> Result<(), String> {
        event_loop::run(|send| {
            let handle = CoreHandle {
                send,
                #[cfg(feature = "mcp")]
                mcp: Arc::default(),
                quit_check: Arc::default(),
                #[cfg(feature = "mcp")]
                domains: Arc::default(),
                #[cfg(feature = "mcp")]
                access: Arc::default(),
                #[cfg(feature = "mcp")]
                addons: Arc::default(),
                #[cfg(feature = "mcp")]
                compare_missing: Arc::default(),
                #[cfg(feature = "mcp")]
                settings_backup: Arc::default(),
                #[cfg(feature = "mcp")]
                diagnostics: Arc::default(),
            };
            let h = handle.clone();
            ipc::serve(&primary, move |conn, event| {
                h.send(match event {
                    ConnEvent::Opened(sender) => Signal::Opened(conn, sender),
                    ConnEvent::Message(message) => Signal::Core(Event::Message(conn, message)),
                    #[cfg(feature = "mcp")]
                    ConnEvent::Connector(connector) => Signal::Connector(connector),
                    ConnEvent::Closed => Signal::Core(Event::Closed(conn)),
                });
            })
            .map_err(|e| tr_args("core-pipe-failed", &[("reason", e.to_string().into())]))?;

            let h = handle.clone();
            let updater = Updater::start(settings.update_check, move |status| {
                h.send(Signal::Core(Event::UpdateChanged(status)));
            });
            if early_window.is_some() {
                handle.send(Signal::Core(Event::WindowSpawned));
            } else if open_window {
                handle.send(Signal::Core(Event::OpenRequested));
            }
            // The new core is here: connectors stop answering "updating".
            #[cfg(feature = "mcp")]
            if let Err(e) = crate::paths::dir(crate::paths::Kind::Cache)
                .map_err(|e| e.to_string())
                .and_then(|dir| crate::mcp::updating::clear(&dir).map_err(|e| e.to_string()))
            {
                crate::events::warning("core", "updating-clear-failed")
                    .detail(&e)
                    .send();
            }
            let stop_work = work(handle.clone());
            Ok(Runtime {
                core: Core::default(),
                handle,
                updater,
                conns: HashMap::new(),
                child: early_window,
                state: TrayState::default(),
                icon_ready: false,
                icon_given_up: false,
                icon_attempts: 0,
                next_icon_attempt: Instant::now(),
                quit_deadline: None,
                stop_work: Some(stop_work),
                stopping: None,
                error: None,
                _primary: primary,
            })
        })
    }

    impl Runtime {
        fn signal(&mut self, signal: Signal) {
            match signal {
                Signal::Core(event) => self.core_event(event),
                Signal::Opened(conn, sender) => {
                    self.conns.insert(conn, sender);
                }
                Signal::State(state) => {
                    self.state = state;
                    if self.icon_ready
                        && let Err(e) = tray::system::set_state(state)
                    {
                        crate::events::error("core", "icon-change-failed")
                            .detail(e)
                            .send();
                    }
                }
                Signal::Notify(text) => self.notify(&text),
                #[cfg(feature = "mcp")]
                Signal::Connector(connector) => match self.handle.mcp.get() {
                    Some(host) => host.attach(connector),
                    None => crate::events::error("core", "mcp-not-started").send(),
                },
            }
        }

        fn core_event(&mut self, event: Event) {
            if let Event::Closed(conn) = &event {
                self.conns.remove(conn);
            }
            for effect in self.core.handle(event) {
                self.apply(effect);
            }
            // Attention goes before stopped and that before error (ui/R6).
            let menu_changed = tray::set_menu_info(self.core.menu_info());
            let wanted = if self.core.needs_attention() {
                TrayState::Attention
            } else if self.core.is_stopped() {
                TrayState::Stopped
            } else if self.core.has_problem() {
                TrayState::Error
            } else {
                TrayState::Normal
            };
            let wanted = (wanted != self.state).then_some(wanted);
            if let Some(state) = wanted {
                self.signal(Signal::State(state));
            }
            if menu_changed
                && self.icon_ready
                && let Err(e) = tray::system::refresh(self.state)
            {
                crate::events::error("core", "icon-refresh-failed")
                    .detail(e)
                    .send();
            }
        }

        fn apply(&mut self, effect: Effect) {
            match effect {
                Effect::SpawnWindow => {
                    let spawned = std::env::current_exe()
                        .and_then(|exe| Command::new(exe).arg("--window").spawn());
                    match spawned {
                        Ok(child) => {
                            self.child = Some(child);
                        }
                        Err(e) => {
                            crate::events::error("core", "window-start-failed")
                                .io(&e)
                                .send();
                            self.core_event(Event::WindowExited);
                        }
                    }
                }
                Effect::Send(conn, message) => {
                    if let Some(sender) = self.conns.get(&conn)
                        && let Err(e) = sender.send(&message)
                    {
                        // The reader thread reports the closed connection.
                        crate::events::warning("core", "send-to-window-failed")
                            .io(&e)
                            .send();
                    }
                }
                Effect::Notify(notice) => self.notify(&notice.text()),
                Effect::ReloadSettings => match crate::settings::load() {
                    Ok(settings) => {
                        self.updater.set_enabled(settings.update_check);
                        i18n::apply(settings.language.as_deref());
                        if self.icon_ready
                            && let Err(e) = tray::system::refresh(self.state)
                        {
                            crate::events::error("core", "icon-refresh-failed")
                                .detail(e)
                                .send();
                        }
                    }
                    Err(e) => {
                        crate::events::error("core", "settings-reload-failed")
                            .detail(&e)
                            .send();
                        self.notify(&e);
                    }
                },
                Effect::InstallUpdate => self.updater.install(),
                Effect::RepairApp => self.updater.repair(),
                Effect::CheckQuit(conn) => {
                    let running = self
                        .handle
                        .quit_check
                        .lock()
                        .unwrap()
                        .as_ref()
                        .and_then(|check| check());
                    self.core_event(Event::QuitChecked(conn, running));
                }
                Effect::MarkUpdating => {
                    // New calls are refused and waiting requests denied
                    // before the files change (runtime.md §Ukončení bod 1).
                    #[cfg(feature = "mcp")]
                    {
                        crate::tools::set_updating();
                        if let Some(addons) = self.handle.addons.get() {
                            crate::addon_service::linux_ending(
                                crate::addons::Interruption::AppEnded,
                                false,
                            );
                            addons.stop_work();
                        }
                    }
                    #[cfg(feature = "mcp")]
                    if let Err(e) = crate::paths::dir(crate::paths::Kind::Cache)
                        .map_err(|e| e.to_string())
                        .and_then(|dir| crate::mcp::updating::mark(&dir).map_err(|e| e.to_string()))
                    {
                        crate::events::warning("core", "updating-mark-failed")
                            .detail(&e)
                            .send();
                    }
                }
                Effect::DecideDomain(decision) => {
                    #[cfg(feature = "mcp")]
                    if let Some(d) = self.handle.domains.get() {
                        match d.requests.apply(&d.projects, &d.state, &decision) {
                            Ok(()) => crate::decisions::requested_domain(&d.state, &decision),
                            Err(e) => {
                                self.notify_error(Component::Network, "network/decide_domain", &e)
                            }
                        }
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = decision;
                }
                Effect::ChangeNetwork(folder, change) => {
                    #[cfg(feature = "mcp")]
                    if let Some(d) = self.handle.domains.get() {
                        let applied = crate::store::apply_network_change(
                            &d.projects,
                            &d.state,
                            &folder,
                            &change,
                        );
                        match applied {
                            Ok(()) => crate::decisions::network(&d.state, &folder, &change),
                            Err(e) => {
                                self.notify_error(Component::Network, "network/change_network", &e)
                            }
                        }
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = (folder, change);
                }
                Effect::Unpublish(folder, linux_port) => {
                    #[cfg(feature = "mcp")]
                    if let Some(d) = self.handle.domains.get() {
                        d.published.unpublish(&folder, linux_port);
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = (folder, linux_port);
                }
                Effect::DecideAddon(decision) => {
                    #[cfg(feature = "mcp")]
                    if let Some(addons) = self.handle.addons.get() {
                        addons.decide(decision);
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = decision;
                }
                Effect::InstallAddon(id) => {
                    #[cfg(feature = "mcp")]
                    if let Some(addons) = self.handle.addons.get() {
                        addons.install(&id);
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = id;
                }
                Effect::RepairSystem =>
                {
                    #[cfg(feature = "mcp")]
                    if let Some(addons) = self.handle.addons.get() {
                        let handle = self.handle.clone();
                        addons.repair_system(Box::new(move || {
                            handle.send(Signal::Core(Event::Repaired));
                        }));
                    }
                }
                Effect::RepairAddon(id) => {
                    #[cfg(feature = "mcp")]
                    if let Some(addons) = self.handle.addons.get() {
                        let handle = self.handle.clone();
                        addons.repair(
                            &id,
                            Box::new(move || handle.send(Signal::Core(Event::Repaired))),
                        );
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = id;
                }
                Effect::UninstallAddon(id) => {
                    #[cfg(feature = "mcp")]
                    if let Some(addons) = self.handle.addons.get() {
                        addons.uninstall(&id);
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = id;
                }
                Effect::DecideProject(decision) => {
                    #[cfg(feature = "mcp")]
                    if let Some(access) = self.handle.access.get()
                        && let Err(e) = access.decide(&decision)
                    {
                        self.notify_error(Component::App, "app/decide_project", &e);
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = decision;
                }
                Effect::RevokeGrants(project_id, agent) => {
                    #[cfg(feature = "mcp")]
                    if let Some(access) = self.handle.access.get()
                        && let Err(e) = access.revoke(&project_id, &agent)
                    {
                        self.notify_error(Component::App, "app/revoke_access", &e);
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = (project_id, agent);
                }
                Effect::ChangeSecret(folder, change) => {
                    #[cfg(feature = "mcp")]
                    if let Some(d) = self.handle.domains.get() {
                        let state = d.state.clone();
                        let handle = self.handle.clone();
                        // The credential store may take a while.
                        std::thread::spawn(move || {
                            let result = crate::project_secrets::ProjectSecrets::open()
                                .ok_or_else(|| {
                                    ("keyring_unavailable", crate::project_secrets::unavailable())
                                })
                                .and_then(|s| {
                                    crate::project_secrets::apply(&s, &state, &folder, &change)
                                        .map_err(|e| (e.cause(), e.to_string()))
                                });
                            if let Err((cause, e)) = result {
                                // One record, with the cause (U-82).
                                crate::logbook::warning(
                                    Component::App,
                                    "error_shown",
                                    "app/change_secret",
                                )
                                .cause(cause)
                                .log();
                                // Also at the secret in the window (U-82).
                                handle.send(Signal::Core(Event::SecretFailed(
                                    crate::project_secrets::SecretFailed {
                                        name: change.name().to_owned(),
                                        folder,
                                        error: e.clone(),
                                    },
                                )));
                                handle.notify(&e);
                            }
                        });
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = (folder, change);
                }
                #[cfg(feature = "mcp")]
                #[cfg(feature = "mcp")]
                Effect::Profile(action) => {
                    if let Some(access) = self.handle.access.get() {
                        let access = access.clone();
                        let handle = self.handle.clone();
                        access.clone().runtime.spawn(async move {
                            let done = crate::browser_profile_ops::apply(
                                &access.linux,
                                &access.state,
                                action,
                            )
                            .await;
                            handle.send(Signal::Core(Event::ProfileDone(done)));
                        });
                    }
                }
                Effect::ProjectOp(folder, delete, delete_profile) => {
                    if let (Some(access), Some(d)) =
                        (self.handle.access.get(), self.handle.domains.get())
                    {
                        let (access, projects) = (access.clone(), d.projects.clone());
                        let handle = self.handle.clone();
                        access.clone().runtime.spawn(async move {
                            let result = if delete {
                                access
                                    .delete_project(&folder, &projects, delete_profile)
                                    .await
                            } else {
                                access.reset_environment(&folder).await
                            };
                            match result {
                                Ok(()) => handle.notify(&if delete {
                                    i18n::tr("delete-project-done")
                                } else {
                                    i18n::tr("reset-env-done")
                                }),
                                Err(e) => handle.notify_error(
                                    Component::Linux,
                                    "linux/project_operation",
                                    &e,
                                ),
                            }
                        });
                    }
                }
                #[cfg(feature = "mcp")]
                Effect::CloseProject(folder) => {
                    if let Some(access) = self.handle.access.get() {
                        let access = access.clone();
                        let handle = self.handle.clone();
                        access.clone().runtime.spawn(async move {
                            let closed = crate::closing::close(
                                &access.linux,
                                &access.published,
                                &access.state,
                                &folder,
                            )
                            .await
                            .map_err(|e| (folder, e));
                            handle.send(Signal::Core(Event::ProjectClosed(closed)));
                        });
                    }
                }
                #[cfg(feature = "mcp")]
                Effect::MeasureHome(folder) => {
                    if let Some(access) = self.handle.access.get() {
                        let access = access.clone();
                        access.clone().runtime.spawn(async move {
                            if let Err(e) = access.measure_home(&folder).await {
                                crate::logbook::warning(
                                    Component::Linux,
                                    "home_not_measured",
                                    "linux/measure_home",
                                )
                                .detail(&e)
                                .log();
                            }
                        });
                    }
                }
                #[cfg(feature = "mcp")]
                Effect::Template(action) => {
                    if let Some(access) = self.handle.access.get() {
                        let access = access.clone();
                        let handle = self.handle.clone();
                        std::thread::spawn(move || {
                            // The core reads the link; the window gets the
                            // preview without it (`templates/R10`).
                            if let crate::templates_ui::TemplateAction::PreviewLink { link } =
                                &action
                            {
                                let got = crate::template_updates::Ctx::real().and_then(|c| {
                                    crate::template_updates::preview_link(
                                        &c,
                                        crate::template_updates::preview_slot(),
                                        &link.0,
                                    )
                                });
                                handle.send(Signal::Core(Event::TemplatePreview(got)));
                                return;
                            }
                            if let Err(e) = crate::background::template_action(&access, action) {
                                handle.notify_error(Component::Templates, "templates/action", &e);
                            }
                        });
                    }
                }
                #[cfg(feature = "mcp")]
                Effect::ChangeRemote(folder, change) => {
                    if let (Some(access), Some(d)) =
                        (self.handle.access.get(), self.handle.domains.get())
                    {
                        let remote = crate::remote_service::Remote {
                            projects: d.projects.clone(),
                            state: d.state.clone(),
                            secrets: crate::project_secrets::ProjectSecrets::open(),
                            progress: Default::default(),
                        };
                        let handle = self.handle.clone();
                        access.runtime.spawn(async move {
                            match remote.apply(&folder, change).await {
                                Ok(Some(result)) => {
                                    handle.send(Signal::Core(Event::RemoteTested(result)));
                                }
                                Ok(None) => {}
                                Err(e) => {
                                    handle.notify_error(Component::Remote, "remote/change", &e)
                                }
                            }
                        });
                    }
                }
                Effect::StopLinux =>
                {
                    #[cfg(feature = "mcp")]
                    if let Some(access) = self.handle.access.get() {
                        let linux = access.linux.clone();
                        crate::addon_service::linux_ending(
                            crate::addons::Interruption::TurnedOff,
                            false,
                        );
                        access.runtime.spawn(async move {
                            linux.stop(std::time::Duration::from_secs(20)).await;
                        });
                    }
                }
                Effect::SaveSlowLinuxNoted => {
                    let saved = crate::store::state_path().and_then(|path| {
                        crate::store::change_state(&path, |s| {
                            s.slow_linux_noted = true;
                            Ok(())
                        })
                    });
                    if let Err(e) = saved {
                        self.notify_error(Component::App, "app/state_write", &e);
                    }
                }
                Effect::AcceptLicense => {
                    let saved = crate::store::state_path().and_then(|path| {
                        crate::store::change_state(&path, |s| {
                            s.app_license_accepted_at = Some(jiff::Timestamp::now().to_string());
                            Ok(())
                        })
                    });
                    match saved {
                        Ok(()) => self.core_event(Event::Onboarding(false)),
                        Err(e) => self.notify_error(Component::App, "app/state_write", &e),
                    }
                }
                Effect::InitGit(folder) => {
                    let handle = self.handle.clone();
                    std::thread::spawn(move || {
                        let done = crate::project_fs::ProjectFs::open(&folder)
                            .map_err(|e| e.to_string())
                            .and_then(|fs| fs.init_git().map_err(|e| e.to_string()));
                        if let Err(e) = done {
                            handle.notify_error(Component::Files, "files/init_git", &e);
                        }
                    });
                }
                Effect::Backup(folder, on, existing) => {
                    #[cfg(feature = "mcp")]
                    if let Some(access) = self.handle.access.get() {
                        let handle = self.handle.clone();
                        access.backup(&folder, on, existing, move |result| {
                            if let Err(e) = result {
                                crate::logbook::failure(
                                    crate::logbook::Component::Github,
                                    "backup_not_changed",
                                    "github/backup_switch",
                                )
                                .detail(&e)
                                .log();
                                handle.notify(&crate::i18n::tr_args(
                                    "backup-failed",
                                    &[("reason", e.into())],
                                ));
                            }
                        });
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = (folder, on, existing);
                }
                Effect::AddWithheld(folder, path, sha) => {
                    #[cfg(feature = "mcp")]
                    if let Some(access) = self.handle.access.get() {
                        let handle = self.handle.clone();
                        access.add_withheld(&folder, path, sha, move |result| {
                            if let Err(e) = result {
                                crate::logbook::failure(
                                    crate::logbook::Component::Github,
                                    "withheld_file_not_added",
                                    "github/add_withheld",
                                )
                                .detail(&e)
                                .log();
                                handle.notify(&crate::i18n::tr_args(
                                    "withheld-failed",
                                    &[("reason", e.into())],
                                ));
                            }
                        });
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = (folder, path, sha);
                }
                #[cfg(feature = "mcp")]
                Effect::GitView(folder, op) => {
                    if let Some(access) = self.handle.access.get() {
                        access.git_view(&folder, op);
                    }
                }
                Effect::DiagnosticsPageOpened => {
                    #[cfg(feature = "mcp")]
                    crate::diagnostics_run::page_opened();
                }
                Effect::StopDiagnostics => {
                    #[cfg(feature = "mcp")]
                    crate::diagnostics_run::stop();
                }
                Effect::SettingsBackupNow =>
                {
                    #[cfg(feature = "mcp")]
                    if let Some(poke) = self.handle.settings_backup.get() {
                        let _ = poke.send(crate::settings_backup::Poke::Now);
                    }
                }
                Effect::Download(repositories) => {
                    #[cfg(feature = "mcp")]
                    if let Some(access) = self.handle.access.get() {
                        let handle = self.handle.clone();
                        access.download(repositories, move |list| {
                            handle.send(Signal::Core(Event::Downloads(list)));
                        });
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = repositories;
                }
                Effect::DenyBackup(folder) => {
                    #[cfg(feature = "mcp")]
                    if let Some(access) = self.handle.access.get() {
                        access.deny_backup(&folder);
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = folder;
                }
                Effect::RunDiagnostics(from_window) => {
                    #[cfg(feature = "mcp")]
                    if let Some(runner) = self.handle.diagnostics.get() {
                        let handle = self.handle.clone();
                        runner(
                            Box::new(move |report| {
                                handle.send(Signal::Core(Event::Diagnostics(report)));
                            }),
                            from_window,
                        );
                    }
                }
                Effect::EndProject(folder) => {
                    #[cfg(feature = "mcp")]
                    if let Some(access) = self.handle.access.get() {
                        access.end(&folder);
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = folder;
                }
                Effect::ResolveMissing(choice) => {
                    #[cfg(feature = "mcp")]
                    if let Some(domains) = self.handle.domains.get() {
                        let (projects, state) = (domains.projects.clone(), domains.state.clone());
                        let handle = self.handle.clone();
                        std::thread::spawn(move || {
                            if let Err(e) = crate::missing::resolve(&projects, &state, &choice) {
                                handle.notify_error(Component::Files, "files/resolve_missing", &e);
                            }
                            if let Some(poke) = handle.compare_missing.get() {
                                let _ = poke.send(());
                            }
                        });
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = choice;
                }
                Effect::StopWork | Effect::ResumeWork => {
                    let stop = effect == Effect::StopWork;
                    #[cfg(feature = "mcp")]
                    if stop && let Some(addons) = self.handle.addons.get() {
                        crate::addon_service::linux_ending(
                            crate::addons::Interruption::StoppedWork,
                            false,
                        );
                        addons.stop_work();
                    }
                    #[cfg(feature = "mcp")]
                    if let Some(access) = self.handle.access.get() {
                        let done = if stop {
                            access.stop_work()
                        } else {
                            access.resume_work()
                        };
                        if let Err(e) = done {
                            self.notify_error(Component::App, "app/stop_work", &e);
                        }
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = stop;
                }
                Effect::ShutDown => {
                    // Before anything ends (runtime.md §Ukončení bod 1).
                    #[cfg(feature = "mcp")]
                    {
                        crate::tools::set_updating();
                        if let Some(addons) = self.handle.addons.get() {
                            crate::addon_service::linux_ending(
                                crate::addons::Interruption::AppEnded,
                                false,
                            );
                            addons.stop_work();
                        }
                    }
                    self.quit_deadline = Some(Instant::now() + QUIT_TIMEOUT);
                    self.stopping = self.stop_work.take().map(std::thread::spawn);
                }
            }
        }

        fn notify_error(&self, component: Component, code: &'static str, text: &str) {
            self.handle.notify_error(component, code, text);
        }

        fn notify(&self, text: &str) {
            let handle = self.handle.clone();
            let open = move || handle.send(Signal::Core(Event::OpenRequested));
            if let Err(e) = tray::system::notify(crate::DISPLAY_NAME, text, open) {
                crate::events::error("core", "notification-failed")
                    .detail(e)
                    .send();
            }
        }

        fn start_icon(&mut self) {
            let handle = self.handle.clone();
            let started = tray::system::start(self.state, move |command| {
                handle.send(Signal::Core(match command {
                    MenuCommand::Open => Event::OpenRequested,
                    MenuCommand::StopWork => Event::StopWorkToggled,
                    MenuCommand::StopLinux => Event::StopLinuxRequested,
                    MenuCommand::Quit => Event::QuitFromMenu,
                }));
            });
            match started {
                Ok(()) => self.icon_ready = true,
                Err(e) => {
                    self.icon_attempts += 1;
                    self.next_icon_attempt = Instant::now() + ICON_RETRY;
                    if self.icon_attempts < ICON_ATTEMPTS {
                        return;
                    }
                    crate::events::error("core", "icon-start-failed")
                        .detail(&e)
                        .send();
                    if ICON_REQUIRED {
                        // Without the icon the user could not quit the app.
                        self.error = Some(tr_args("core-icon-failed", &[("reason", e.into())]));
                        self.core_event(Event::QuitRequested);
                    } else {
                        self.icon_given_up = true;
                    }
                }
            }
        }

        /// The app's work has stopped; a panic in it must not stay hidden.
        fn work_stopped(&mut self) -> bool {
            if self.stopping.as_ref().is_some_and(|t| !t.is_finished()) {
                return false;
            }
            if let Some(thread) = self.stopping.take()
                && thread.join().is_err()
            {
                crate::events::error("core", "stop-work-panicked").send();
            }
            true
        }

        /// The window process, if any, has ended.
        fn reap_window(&mut self) -> bool {
            let ended = match &mut self.child {
                None => return true,
                Some(child) => match child.try_wait() {
                    Ok(None) => false,
                    #[cfg(feature = "mcp")]
                    Ok(Some(status))
                        if super::window_crashed(
                            status.success(),
                            self.quit_deadline.is_some(),
                        ) =>
                    {
                        crate::logbook::failure(
                            crate::logbook::Component::Window,
                            "ended_unexpectedly",
                            "window/process_ended",
                        )
                        .log();
                        crate::health::report(crate::health::Problem::WindowCrashed);
                        true
                    }
                    _ => true,
                },
            };
            if ended {
                self.child = None;
            }
            ended
        }

        /// Timed work after the signals: the icon, quitting, the window that
        /// is starting. Says when to come back.
        fn next(&mut self) -> Next {
            let now = Instant::now();
            let icon_pending = !self.icon_ready && !self.icon_given_up;
            if icon_pending && self.quit_deadline.is_none() && now >= self.next_icon_attempt {
                self.start_icon();
            }
            if let Some(deadline) = self.quit_deadline {
                let window_closed = self.reap_window();
                if self.work_stopped() && window_closed {
                    return Next::Exit;
                }
                if now >= deadline {
                    if let Some(mut child) = self.child.take() {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                    if !self.work_stopped() {
                        crate::events::error("core", "stop-work-timeout").send();
                    }
                    return Next::Exit;
                }
            } else if self.core.window_starting() {
                if self.reap_window() {
                    self.core_event(Event::WindowExited);
                }
            } else if self.core.window_closed() {
                // The end of its process says whether it crashed (U-49).
                self.reap_window();
            }
            let poll = self.quit_deadline.is_some()
                || self.core.window_starting()
                || (self.core.window_closed() && self.child.is_some());
            if poll {
                Next::Wait(Some(now + POLL))
            } else if !self.icon_ready && !self.icon_given_up {
                Next::Wait(Some(self.next_icon_attempt))
            } else {
                Next::Wait(None)
            }
        }

        fn finish(mut self) -> Result<(), String> {
            match self.error.take() {
                Some(e) => Err(e),
                None => Ok(()),
            }
        }
    }

    #[cfg(not(target_os = "linux"))]
    mod event_loop {
        use std::sync::{Arc, Mutex};

        use winit::application::ApplicationHandler;
        use winit::event::WindowEvent;
        use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
        use winit::window::WindowId;

        use super::{Next, Runtime, SendSignal, Signal};

        pub(super) fn run(
            start: impl FnOnce(SendSignal) -> Result<Runtime, String>,
        ) -> Result<(), String> {
            let mut builder = EventLoop::<Signal>::with_user_event();
            // No Dock icon, no menu bar and no stolen focus.
            #[cfg(target_os = "macos")]
            {
                use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
                builder
                    .with_activation_policy(ActivationPolicy::Accessory)
                    .with_activate_ignoring_other_apps(false)
                    .with_default_menu(false);
            }
            let event_loop = builder.build().map_err(|e| e.to_string())?;
            let proxy = Mutex::new(event_loop.create_proxy());
            // Fails only when the loop has ended and the process is exiting.
            let send: SendSignal = Arc::new(move |signal| {
                let _ = proxy.lock().unwrap().send_event(signal);
            });
            let mut runtime = start(send)?;
            event_loop
                .run_app(&mut runtime)
                .map_err(|e| e.to_string())?;
            runtime.finish()
        }

        impl ApplicationHandler<Signal> for Runtime {
            fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}

            fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}

            fn user_event(&mut self, _event_loop: &ActiveEventLoop, signal: Signal) {
                self.signal(signal);
            }

            fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
                match self.next() {
                    Next::Exit => event_loop.exit(),
                    Next::Wait(Some(at)) => event_loop.set_control_flow(ControlFlow::WaitUntil(at)),
                    Next::Wait(None) => event_loop.set_control_flow(ControlFlow::Wait),
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    mod event_loop {
        use std::sync::mpsc::{self, RecvTimeoutError};
        use std::sync::{Arc, Mutex};
        use std::time::Instant;

        use super::{Next, Runtime, SendSignal, Signal};

        pub(super) fn run(
            start: impl FnOnce(SendSignal) -> Result<Runtime, String>,
        ) -> Result<(), String> {
            let (tx, rx) = mpsc::channel::<Signal>();
            let tx = Mutex::new(tx);
            // Fails only when the loop has ended and the process is exiting.
            let send: SendSignal = Arc::new(move |signal| {
                let _ = tx.lock().unwrap().send(signal);
            });
            let mut runtime = start(send)?;
            loop {
                let received = match runtime.next() {
                    Next::Exit => break,
                    Next::Wait(None) => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
                    Next::Wait(Some(at)) => {
                        rx.recv_timeout(at.saturating_duration_since(Instant::now()))
                    }
                };
                match received {
                    Ok(signal) => {
                        runtime.signal(signal);
                        // Everything already waiting, before the timed work.
                        while let Ok(signal) = rx.try_recv() {
                            runtime.signal(signal);
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    // The runtime holds a sender, so this cannot happen.
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            runtime.finish()
        }
    }
}

/// Carries out a decision about templates in the core.
#[cfg(feature = "mcp")]
pub fn template_action(
    access: &crate::access::Access,
    action: crate::templates_ui::TemplateAction,
) -> Result<(), String> {
    use crate::template_updates::{self as updates, TemplateUpdates};
    use crate::templates_ui::TemplateAction;
    let ctx = updates::Ctx::real()?;
    let templates = ctx.templates();
    let now = crate::agents::now();
    let offer = offers_after(&action);
    let result = match action {
        TemplateAction::Add {
            zip,
            protected,
            anyway,
        } => templates
            .accept_file(&zip, protected, anyway, now)
            .map(drop),
        TemplateAction::NewVersion {
            id,
            zip,
            protected,
            anyway,
        } => templates
            .new_version(&id, &zip, protected, anyway, now)
            .map(drop),
        TemplateAction::PreviewLink { link } => {
            updates::preview_link(&ctx, updates::preview_slot(), &link.0).map(drop)
        }
        TemplateAction::AddLink { protected } => {
            updates::add_previewed(&ctx, updates::preview_slot(), protected, now).map(drop)
        }
        TemplateAction::DropLinkPreview => {
            updates::drop_preview(updates::preview_slot());
            Ok(())
        }
        TemplateAction::ReplaceLink { id, link } => updates::replace_link(&ctx, &id, &link.0),
        TemplateAction::Remove { id } => {
            templates.remove(&id, ctx.vault.as_deref())?;
            updates::removed(&ctx, &id)
        }
        TemplateAction::NewProject { name, id } => {
            let root = crate::settings::load()?
                .root_dir
                .ok_or_else(|| crate::tools::ROOT_NOT_CHOSEN.to_owned())?;
            let folder = crate::projects::create(&root, &name).map_err(|e| e.to_string())?;
            access.from_template(&folder, &id, || {})
        }
        TemplateAction::Check { .. }
        | TemplateAction::Deny { .. }
        | TemplateAction::Confirm { .. } => {
            return request_decision(
                &ctx,
                TemplateUpdates::global(),
                action,
                |folder, protected, anyway| {
                    access.confirm_template(&folder.clone(), protected, anyway, move |result| {
                        if let Err(e) = result {
                            TemplateUpdates::global().fail(&folder, &e);
                            crate::logbook::failure(
                                crate::logbook::Component::Templates,
                                "migration_not_started",
                                "templates/confirm",
                            )
                            .detail(&e)
                            .log();
                        }
                    });
                },
            );
        }
    };
    // A new version from a file is offered to the projects at once
    // (`templates/R5`, `templates/R11`).
    if result.is_ok() && offer {
        updates::check_all(&ctx);
    }
    result
}

/// Only a version accepted from a file is offered to the projects at once
/// after the action (`templates/R5`); a check after Odmítnout or Potvrdit
/// brought the request back (U-127).
#[cfg(feature = "mcp")]
pub fn offers_after(action: &crate::templates_ui::TemplateAction) -> bool {
    use crate::templates_ui::TemplateAction;
    matches!(
        action,
        TemplateAction::Add { .. } | TemplateAction::NewVersion { .. }
    )
}

/// Zkontrolovat, Odmítnout and Potvrdit of a request for a new version
/// (`templates/R11`, `templates/R12`). Nothing checks again after them:
/// a check right after Odmítnout made the request again and one beside
/// Potvrdit put it back after the migration started (U-127).
#[cfg(feature = "mcp")]
pub fn request_decision(
    ctx: &crate::template_updates::Ctx,
    updates: &crate::template_updates::TemplateUpdates,
    action: crate::templates_ui::TemplateAction,
    confirm: impl FnOnce(std::path::PathBuf, bool, bool),
) -> Result<(), String> {
    use crate::templates_ui::TemplateAction;
    match action {
        TemplateAction::Check { folder } => {
            updates.check(ctx, &folder);
            Ok(())
        }
        TemplateAction::Deny { folder } => {
            updates.deny(&folder);
            Ok(())
        }
        TemplateAction::Confirm {
            folder,
            protected,
            anyway,
        } => {
            confirm(folder, protected, anyway);
            Ok(())
        }
        other => Err(format!("not a decision about a request: {other:?}")),
    }
}

/// A window that ended by itself with an error, not because the app quits,
/// crashed (`logging.md` §Pád a nefunkční části, U-49).
#[cfg_attr(not(core_process), allow(dead_code))]
fn window_crashed(success: bool, quitting: bool) -> bool {
    !success && !quitting
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::Available;

    #[test]
    fn window_ended_with_an_error_is_a_crash_unless_the_app_quits() {
        assert!(window_crashed(false, false));
        assert!(!window_crashed(true, false));
        assert!(!window_crashed(false, true));
    }

    fn with_window(conn: ConnId) -> Core {
        let mut core = Core::default();
        assert_eq!(core.handle(Event::OpenRequested), [Effect::SpawnWindow]);
        core.handle(Event::Message(conn, Message::WindowReady));
        core
    }

    fn available(version: &str) -> UpdateStatus {
        UpdateStatus {
            available: Some(Available {
                version: version.parse().unwrap(),
                package: None,
            }),
            ..Default::default()
        }
    }

    /// A request for a new version of a template changes the icon and
    /// tells once (criterion 7 of features/templates/templates.md, `ui/R6`).
    #[cfg(feature = "mcp")]
    #[test]
    fn a_template_request_needs_attention_and_is_told_once() {
        let request = crate::template_updates::UpdateRequest {
            folder: "/r/web".into(),
            project: "web".into(),
            template_id: "t".into(),
            template: "Web".into(),
            host: None,
            applied: "1".into(),
            newest: "2".into(),
            missing: vec!["2".into()],
            changes: Vec::new(),
            protected: Vec::new(),
            error: None,
            no_git: false,
        };
        let mut core = Core::default();
        let effects = core.handle(Event::TemplateRequests(vec![request.clone()]));
        assert_eq!(
            effects,
            [Effect::Notify(Notice::TemplateRequest(
                "web".into(),
                "Web".into()
            ))]
        );
        assert!(core.needs_attention());
        assert!(
            core.handle(Event::TemplateRequests(vec![request]))
                .is_empty()
        );
        core.handle(Event::TemplateRequests(Vec::new()));
        assert!(!core.needs_attention());
    }

    /// Clicks `text` in the requests of the main window and returns what
    /// the window decided.
    #[cfg(feature = "mcp")]
    fn click_request(
        requests: &[crate::template_updates::UpdateRequest],
        text: &str,
    ) -> Vec<crate::templates_ui::RequestChoice> {
        use eframe::egui;
        let ctx = egui::Context::default();
        let mut panel = crate::templates_ui::TemplatesPanel::default();
        let mut choices = Vec::new();
        let mut at = None;
        for frame in 0..5 {
            let mut input = egui::RawInput::default();
            let press = |pressed| egui::Event::PointerButton {
                pos: at.unwrap_or_default(),
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            if let Some(pos) = at {
                input.events = match frame {
                    2 => vec![egui::Event::PointerMoved(pos), press(true)],
                    3 => vec![press(false)],
                    _ => vec![],
                };
            }
            let output = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    panel.requests(ui, requests, &mut choices);
                });
            });
            for shape in output.shapes {
                if let egui::epaint::Shape::Text(t) = shape.shape
                    && t.galley.text() == text
                {
                    at = Some(t.visual_bounding_rect().center());
                }
            }
        }
        assert!(at.is_some(), "{text} is not shown");
        choices
    }

    /// U-127: Odmítnout and Potvrdit of a request for a new version from a
    /// file go from the window through the core to the request: Odmítnout
    /// closes it without changing the project, Potvrdit saves the state and
    /// starts the migration; nothing checks again behind them.
    #[cfg(feature = "mcp")]
    #[test]
    fn template_request_decisions_go_from_the_window_to_the_core() {
        use crate::template_updates::tests::{HostGit, World};
        use crate::templates::{Source, testing};
        use crate::templates_ui::{RequestChoice, TemplateAction};
        crate::i18n::apply(Some("cs"));
        let w = World::new(Source::File, &[("a.txt", "1")]);
        let v12 = testing::template_zip(w.dir.path(), testing::ID, "1.2", &[("a.txt", "2")]);
        w.ctx
            .templates()
            .new_version(testing::ID, &v12, vec![], false, 2)
            .unwrap();
        crate::template_updates::check_all_in(&w.ctx, &w.updates);
        let through_core = |text: &str| {
            let requests = w.updates.open();
            assert_eq!(requests.len(), 1, "{requests:?}");
            let [RequestChoice::Template(action)] = &click_request(&requests, text)[..] else {
                panic!("{text} decided nothing");
            };
            // The window sends it, the core takes it from the window.
            let sent = serde_json::to_string(&Message::Template(action.clone())).unwrap();
            let mut core = with_window(1);
            let effects = core.handle(Event::Message(1, serde_json::from_str(&sent).unwrap()));
            let [Effect::Template(action)] = &effects[..] else {
                panic!("{effects:?}");
            };
            let mut confirmed = None;
            request_decision(
                &w.ctx,
                &w.updates,
                action.clone(),
                |folder, protected, anyway| {
                    confirmed = Some((folder, protected, anyway));
                },
            )
            .unwrap();
            // What template_action does after it.
            if offers_after(action) {
                crate::template_updates::check_all_in(&w.ctx, &w.updates);
            }
            (action.clone(), confirmed)
        };
        let before = std::fs::read(&w.ctx.state).unwrap();
        let (action, _) = through_core(&crate::i18n::tr("request-deny"));
        assert_eq!(
            action,
            TemplateAction::Deny {
                folder: w.project.clone()
            }
        );
        assert!(w.updates.open().is_empty());
        assert_eq!(std::fs::read(&w.ctx.state).unwrap(), before);
        assert!(offers_after(&TemplateAction::NewVersion {
            id: testing::ID.into(),
            zip: v12.clone(),
            protected: vec![],
            anyway: false,
        }));
        // The next check asks again.
        crate::template_updates::check_all_in(&w.ctx, &w.updates);
        let (_, confirmed) = through_core(&crate::i18n::tr("template-request-confirm"));
        let (folder, protected, anyway) = confirmed.expect("Potvrdit reached the confirmation");
        assert_eq!((folder.as_path(), anyway), (w.project.as_path(), false));
        let git = HostGit(w.project.clone());
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(w.updates.confirm(
                &w.ctx,
                &folder,
                protected,
                anyway,
                &git,
                ("2026-12-30".into(), "1200".into()),
            ))
            .unwrap();
        // A later check does not bring it back while the migration waits.
        crate::template_updates::check_all_in(&w.ctx, &w.updates);
        assert!(w.updates.open().is_empty());
        let link = w.link();
        assert_eq!(link.pending_versions, ["1.2"]);
        assert_eq!(link.applied_version, "1.0");
        assert!(link.saved_state.is_some());
        let log = crate::template_updates::tests::host_git(
            &w.project,
            &["log".into(), "--format=%s".into()],
        )
        .stdout;
        assert!(log.contains("Před zapracováním šablony Web 1.2"), "{log}");
    }

    #[test]
    fn opens_one_window_then_focuses_it() {
        let mut core = Core::default();
        assert_eq!(core.handle(Event::OpenRequested), [Effect::SpawnWindow]);
        assert_eq!(core.handle(Event::OpenRequested), []);
        let effects = core.handle(Event::Message(1, Message::WindowReady));
        assert_eq!(effects[0], Effect::Send(1, Message::Accepted));
        assert_eq!(
            core.handle(Event::OpenRequested),
            [Effect::Send(1, Message::Focus)]
        );
    }

    #[test]
    fn second_window_is_rejected() {
        let mut core = with_window(1);
        assert_eq!(
            core.handle(Event::Message(2, Message::WindowReady)),
            [Effect::Send(2, Message::Rejected)]
        );
    }

    /// diagnostics.md §Zastavená práce, criterion 5.
    #[test]
    fn nothing_is_checked_while_work_is_stopped() {
        let mut core = with_window(1);
        core.handle(Event::Message(1, Message::StopWork));
        let told = core.handle(Event::Message(5, Message::RunDiagnostics));
        assert!(
            !told.iter().any(|e| matches!(e, Effect::RunDiagnostics(_))),
            "{told:?}"
        );
        assert!(told.iter().any(|e| matches!(
            e,
            Effect::Send(5, Message::Diagnostics(r)) if r.work_stopped && r.finished == Some(false)
        )));
        assert!(
            core.handle(Event::Message(1, Message::RunDiagnostics))
                .iter()
                .all(|e| !matches!(e, Effect::RunDiagnostics(_)))
        );
        core.handle(Event::Message(1, Message::ResumeWork));
        assert!(
            core.handle(Event::Message(5, Message::RunDiagnostics))
                .contains(&Effect::RunDiagnostics(false))
        );
    }

    #[test]
    fn test_from_console_follows_the_report_and_runs_once() {
        use crate::diagnostics::{Outcome, Report, Step};
        let mut core = with_window(1);
        assert_eq!(
            core.handle(Event::Message(5, Message::RunDiagnostics)),
            [Effect::RunDiagnostics(false)]
        );
        let mut report = Report::default();
        report.set(Step::Linux, Outcome::Running);
        // A second request while it runs does not start another.
        let told = core.handle(Event::Diagnostics(report.clone()));
        assert_eq!(told.len(), 2, "{told:?}");
        assert_eq!(core.handle(Event::Message(1, Message::RunDiagnostics)), []);
        report.finished = Some(true);
        let sent = core.handle(Event::Diagnostics(report.clone()));
        assert!(sent.contains(&Effect::Send(5, Message::Diagnostics(report.clone()))));
        assert!(sent.contains(&Effect::Send(1, Message::Diagnostics(report))));
        // After the end only the window is told.
        assert_eq!(core.handle(Event::Diagnostics(Report::default())).len(), 1);
    }

    #[test]
    fn second_start_opens_the_window() {
        let mut core = Core::default();
        assert_eq!(
            core.handle(Event::Message(7, Message::Open)),
            [Effect::Send(7, Message::Accepted), Effect::SpawnWindow]
        );
    }

    #[test]
    fn closing_or_crashing_window_keeps_the_core_running() {
        let mut core = with_window(1);
        assert_eq!(core.handle(Event::Closed(1)), []);
        assert_eq!(core.handle(Event::OpenRequested), [Effect::SpawnWindow]);
    }

    #[test]
    fn window_that_never_connected_is_reported() {
        let mut core = Core::default();
        core.handle(Event::OpenRequested);
        assert_eq!(
            core.handle(Event::WindowExited),
            [Effect::Notify(Notice::WindowFailed)]
        );
        assert_eq!(core.handle(Event::OpenRequested), [Effect::SpawnWindow]);
    }

    #[cfg(feature = "mcp")]
    fn running_command(core: &mut Core) {
        let folder = std::path::PathBuf::from("/p");
        let background = std::slice::from_ref(&folder);
        core.handle(Event::Activity(crate::activity::snapshot(
            Default::default(),
            crate::activity::LinuxState::Running,
            background,
            background,
            2,
        )));
    }

    /// U-40: closing the check ends it; a new one waits for that.
    #[test]
    fn closed_check_ends_and_a_new_one_waits_for_it() {
        use crate::diagnostics::Report;
        let finished = || {
            Event::Diagnostics(Report {
                finished: Some(false),
                ..Report::default()
            })
        };
        let run = || Event::Message(1, Message::RunDiagnostics);
        let stop = || Event::Message(1, Message::StopDiagnostics);
        let mut core = with_window(1);
        assert_eq!(core.handle(stop()), []);
        assert_eq!(core.handle(run()), [Effect::RunDiagnostics(true)]);
        // Also before its first report.
        assert!(core.handle(stop()).contains(&Effect::StopDiagnostics));
        assert_eq!(core.handle(stop()), []);
        assert_eq!(core.handle(run()), []);
        assert_eq!(core.handle(finished()), [Effect::RunDiagnostics(true)]);
        core.handle(finished());
        assert_eq!(core.handle(stop()), []);
        // Closing the window closes the check with it.
        assert_eq!(core.handle(run()), [Effect::RunDiagnostics(true)]);
        assert_eq!(core.handle(Event::Closed(1)), [Effect::StopDiagnostics]);
        // `--test` of a console goes on without the window.
        let mut core = with_window(1);
        core.handle(Event::Message(5, Message::RunDiagnostics));
        assert_eq!(core.handle(stop()), []);
    }

    /// U-160, `ui/R11`: before Pokračovat on the welcome screen the check
    /// does not run, so it starts no Linux and makes no folder.
    #[test]
    fn the_check_does_not_run_before_the_welcome_screen_is_passed() {
        let mut core = with_window(1);
        core.handle(Event::Onboarding(true));
        let told = core.handle(Event::Message(1, Message::RunDiagnostics));
        assert!(
            !told.iter().any(|e| matches!(e, Effect::RunDiagnostics(_))),
            "{told:?}"
        );
        assert!(told.iter().any(
            |e| matches!(e, Effect::Send(1, Message::Diagnostics(r)) if r.finished == Some(false))
        ));
        assert_eq!(core.handle(Event::Repaired), []);
        core.handle(Event::Onboarding(false));
        let told = core.handle(Event::Message(1, Message::RunDiagnostics));
        assert!(told.contains(&Effect::RunDiagnostics(true)), "{told:?}");
    }

    /// U-41: the notice says the same as the window.
    #[test]
    fn notice_says_that_the_project_is_to_be_created() {
        let text = |create, template: Option<&str>| {
            Notice::ProjectRequest(
                "claude-ai".into(),
                "web".into(),
                create,
                template.map(str::to_owned),
            )
            .text()
        };
        let args = [("client", "Claude".into()), ("project", "web".into())];
        assert!(text(true, None).starts_with(&tr_args("project-request-create", &args)));
        assert!(text(false, None).starts_with(&tr_args("project-request-open", &args)));
        // U-67: the template with its version.
        assert!(
            text(true, Some("Web 1.1.0")).contains("ze šablony Web 1.1.0"),
            "{}",
            text(true, Some("Web 1.1.0"))
        );
    }

    /// U-34: the menu of the icon does not end the server of an agent
    /// without a question.
    #[cfg(feature = "mcp")]
    #[test]
    fn quit_from_the_menu_asks_while_commands_run() {
        for (event, confirm) in [
            (Event::QuitFromMenu, Confirm::Quit),
            (Event::StopLinuxRequested, Confirm::StopLinux),
        ] {
            let mut core = with_window(1);
            running_command(&mut core);
            assert_eq!(
                core.handle(event.clone()),
                [
                    Effect::Send(1, Message::Focus),
                    Effect::Send(1, Message::Confirm(confirm))
                ]
            );
            // Without a window it opens and asks once.
            let mut core = Core::default();
            running_command(&mut core);
            assert_eq!(core.handle(event), [Effect::SpawnWindow]);
            let asked = Effect::Send(1, Message::Confirm(confirm));
            let sent = core.handle(Event::Message(1, Message::WindowReady));
            assert!(sent.contains(&asked), "{sent:?}");
            core.handle(Event::Closed(1));
            let sent = core.handle(Event::Message(2, Message::WindowReady));
            assert!(
                !sent
                    .iter()
                    .any(|e| matches!(e, Effect::Send(_, Message::Confirm(_))))
            );
            // The confirmed answer ends the app.
            assert_eq!(
                core.handle(Event::Message(2, Message::Shutdown)),
                [Effect::Send(2, Message::Quit), Effect::ShutDown]
            );
        }
    }

    #[test]
    fn quit_from_the_menu_without_commands_is_immediate() {
        let mut core = Core::default();
        assert_eq!(core.handle(Event::QuitFromMenu), [Effect::ShutDown]);
    }

    #[test]
    fn quit_closes_the_window_once_and_refuses_new_work() {
        let mut core = with_window(1);
        assert_eq!(
            core.handle(Event::QuitRequested),
            [Effect::Send(1, Message::Quit), Effect::ShutDown]
        );
        assert_eq!(core.handle(Event::QuitRequested), []);
        assert_eq!(core.handle(Event::OpenRequested), []);
        assert_eq!(core.handle(Event::Message(3, Message::Open)), []);
    }

    #[test]
    fn installer_quits_the_app_like_the_user() {
        let mut core = with_window(1);
        assert_eq!(
            core.handle(Event::Message(9, Message::Shutdown)),
            [Effect::Send(1, Message::Quit), Effect::ShutDown]
        );
    }

    #[test]
    fn window_connecting_during_quit_is_told_to_quit() {
        let mut core = Core::default();
        core.handle(Event::OpenRequested);
        assert_eq!(core.handle(Event::QuitRequested), [Effect::ShutDown]);
        assert_eq!(
            core.handle(Event::Message(1, Message::WindowReady)),
            [Effect::Send(1, Message::Quit)]
        );
    }

    #[test]
    fn window_messages_are_accepted_only_from_the_window() {
        let mut core = with_window(1);
        assert_eq!(
            core.handle(Event::Message(1, Message::SettingsChanged)),
            [Effect::ReloadSettings]
        );
        assert_eq!(
            core.handle(Event::Message(1, Message::CloseHint)),
            [Effect::Notify(Notice::StillRunning)]
        );
        assert_eq!(core.handle(Event::Message(2, Message::InstallUpdate)), []);
        assert_eq!(core.handle(Event::Message(2, Message::RepairApp)), []);
        assert_eq!(
            core.handle(Event::Message(1, Message::RepairApp)),
            [Effect::RepairApp]
        );
    }

    #[test]
    fn new_version_is_announced_once_and_sent_to_the_window() {
        let mut core = with_window(1);
        let status = available("2.0.0");
        let sent = Effect::Send(1, Message::Update(status.clone()));
        assert_eq!(
            core.handle(Event::UpdateChanged(status.clone())),
            [
                Effect::Notify(Notice::NewVersion("2.0.0".into())),
                sent.clone()
            ]
        );
        assert_eq!(core.handle(Event::UpdateChanged(status)), [sent]);
    }

    #[test]
    fn started_installer_quits_the_app() {
        let mut core = Core::default();
        let status = UpdateStatus {
            installer_started: true,
            ..Default::default()
        };
        assert_eq!(
            core.handle(Event::UpdateChanged(status)),
            [Effect::MarkUpdating, Effect::ShutDown]
        );
    }

    #[test]
    fn confirmed_quit_without_running_work_quits_at_once() {
        let mut core = Core::default();
        assert_eq!(
            core.handle(Event::Message(5, Message::ShutdownConfirm)),
            [Effect::CheckQuit(5)]
        );
        // U-169: agents get app_updating even after the core ends.
        assert_eq!(
            core.handle(Event::QuitChecked(5, None)),
            [Effect::MarkUpdating, Effect::ShutDown]
        );
    }

    #[test]
    fn running_work_is_confirmed_in_the_window() {
        let mut core = with_window(1);
        core.handle(Event::Message(5, Message::ShutdownConfirm));
        let text = "Běží 2 příkazy.".to_string();
        assert_eq!(
            core.handle(Event::QuitChecked(5, Some(text.clone()))),
            [
                Effect::Send(5, Message::QuitAsked),
                Effect::Send(1, Message::ConfirmQuit { text: text.clone() }),
                Effect::Send(1, Message::Focus),
            ]
        );
        // Only the window answers.
        assert_eq!(
            core.handle(Event::Message(5, Message::QuitAnswer { confirmed: true })),
            []
        );
        assert_eq!(
            core.handle(Event::Message(1, Message::QuitAnswer { confirmed: true })),
            [
                Effect::MarkUpdating,
                Effect::Send(5, Message::Quit),
                Effect::Send(1, Message::Quit),
                Effect::ShutDown
            ]
        );
    }

    #[test]
    fn refused_or_unanswerable_quit_keeps_the_app_running() {
        let mut core = with_window(1);
        core.handle(Event::QuitChecked(5, Some("x".into())));
        assert_eq!(
            core.handle(Event::Message(1, Message::QuitAnswer { confirmed: false })),
            [Effect::Send(5, Message::QuitCancelled)]
        );
        // The window closes before answering.
        core.handle(Event::QuitChecked(5, Some("x".into())));
        assert_eq!(
            core.handle(Event::Closed(1)),
            [Effect::Send(5, Message::QuitCancelled)]
        );
        // No window: it is opened and gets the question when it connects; one
        // that fails to start cancels.
        assert_eq!(
            core.handle(Event::QuitChecked(5, Some("x".into()))),
            [Effect::Send(5, Message::QuitAsked), Effect::SpawnWindow]
        );
        let ready = core.handle(Event::Message(2, Message::WindowReady));
        assert_eq!(
            ready.last(),
            Some(&Effect::Send(2, Message::ConfirmQuit { text: "x".into() }))
        );
        core.handle(Event::Closed(2));
        core.handle(Event::QuitChecked(5, Some("x".into())));
        assert_eq!(
            core.handle(Event::WindowExited),
            [
                Effect::Send(5, Message::QuitCancelled),
                Effect::Notify(Notice::WindowFailed)
            ]
        );
    }
    /// ui/R17: a window opened before the slow start is accepted once the
    /// core listens, and no second one is started.
    #[test]
    fn a_window_spawned_early_is_accepted_without_another() {
        let mut core = Core::default();
        assert!(core.handle(Event::WindowSpawned).is_empty());
        assert!(core.window_starting());
        assert!(core.handle(Event::OpenRequested).is_empty());
        let effects = core.handle(Event::Message(1, Message::WindowReady));
        assert_eq!(effects[0], Effect::Send(1, Message::Accepted));
    }
}
