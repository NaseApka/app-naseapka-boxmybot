//! The core process (SPEC.md §Běh na pozadí s ikonou): icon, notifications,
//! update check and the app's background work, without any window. `Core`
//! holds the rules and is tested without a display; `system` runs them on
//! Windows and Linux.

use crate::domain_requests::{Decision, View};
use crate::i18n::{tr, tr_args};
use crate::ipc::{ConnId, Message};
use crate::update::UpdateStatus;

/// Things the core reacts to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Icon, menu, notification or the first start without `--background`.
    OpenRequested,
    /// "Ukončit" in the icon menu.
    QuitRequested,
    Message(ConnId, Message),
    Closed(ConnId),
    /// The window process ended (also before it managed to connect).
    WindowExited,
    UpdateChanged(UpdateStatus),
    /// The open requests of agents for a domain changed.
    DomainRequests(Vec<View>),
    ProjectRequests(Vec<crate::project_requests::View>),
    /// Zastavit práci or Pokračovat in the icon menu.
    StopWorkToggled,
    /// The saved state when the core starts.
    WorkStopped(bool),
    Published(Vec<crate::ports::PublishedAddress>),
    /// Projects whose folder disappeared, after every comparison.
    Missing(Vec<crate::missing::Missing>),
    /// Linux started (`None`) or the system refused a part of it.
    LinuxBlocked(Option<crate::antivirus::Blocked>),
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
    ProjectRequest(String, String),
    /// A part of the app did not run, most likely an antivirus.
    LinuxBlocked(String),
}

impl Notice {
    pub fn text(&self) -> String {
        match self {
            Notice::StillRunning if cfg!(target_os = "linux") => tr("notice-still-running-linux"),
            Notice::StillRunning => tr("notice-still-running"),
            Notice::NewVersion(version) => {
                tr_args("update-available", &[("version", version.as_str().into())])
            }
            Notice::WindowFailed => tr("notice-window-failed"),
            Notice::DomainRequest(project) => tr_args(
                "notice-domain-request",
                &[("project", project.as_str().into())],
            ),
            Notice::ProjectRequest(client, project) => tr_args(
                "notice-project-request",
                &[
                    ("client", client.as_str().into()),
                    ("project", project.as_str().into()),
                ],
            ),
            Notice::LinuxBlocked(component) => tr_args(
                "antivirus-blocked",
                &[("component", component.as_str().into())],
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
    /// Save and pass on the user's decision about a domain.
    DecideDomain(Decision),
    ChangeNetwork(std::path::PathBuf, crate::store::NetworkChange),
    Unpublish(std::path::PathBuf, u16),
    DecideProject(crate::project_requests::Decision),
    RevokeGrant(String),
    StopWork,
    ResumeWork,
    /// End commands and servers of a project whose folder disappeared.
    EndProject(std::path::PathBuf),
    ResolveMissing(crate::missing::Resolve),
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
    requests: Vec<View>,
    project_requests: Vec<crate::project_requests::View>,
    /// The user stopped all work (`ui/R14`).
    stopped: bool,
    published: Vec<crate::ports::PublishedAddress>,
    blocked: Option<crate::antivirus::Blocked>,
    missing: Vec<crate::missing::Missing>,
}

impl Core {
    pub fn handle(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::OpenRequested => self.open(),
            Event::QuitRequested => self.quit(),
            Event::Message(conn, message) => self.message(conn, message),
            Event::Closed(conn) => {
                if self.window == Window::Open(conn) {
                    self.window = Window::Closed;
                }
                vec![]
            }
            Event::WindowExited => {
                let failed = self.window == Window::Starting && !self.quitting;
                if self.window == Window::Starting {
                    self.window = Window::Closed;
                }
                if failed {
                    vec![Effect::Notify(Notice::WindowFailed)]
                } else {
                    vec![]
                }
            }
            Event::UpdateChanged(status) => self.update_changed(status),
            Event::DomainRequests(requests) => self.requests_changed(requests),
            Event::ProjectRequests(requests) => self.project_requests_changed(requests),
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
        !self.requests.is_empty() || !self.project_requests.is_empty()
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

    fn quit(&mut self) -> Vec<Effect> {
        if self.quitting {
            return vec![];
        }
        self.quitting = true;
        let mut effects = vec![];
        if let Window::Open(conn) = self.window {
            effects.push(Effect::Send(conn, Message::Quit));
        }
        effects.push(Effect::ShutDown);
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
            Message::WindowReady if self.quitting => vec![Effect::Send(conn, Message::Quit)],
            Message::WindowReady => {
                if matches!(self.window, Window::Open(_)) {
                    return vec![Effect::Send(conn, Message::Rejected)];
                }
                self.window = Window::Open(conn);
                vec![
                    Effect::Send(conn, Message::Accepted),
                    Effect::Send(conn, Message::Update(self.update.clone())),
                    Effect::Send(conn, Message::DomainRequests(self.requests.clone())),
                    Effect::Send(
                        conn,
                        Message::ProjectRequests(self.project_requests.clone()),
                    ),
                    Effect::Send(conn, Message::WorkStopped(self.stopped)),
                    Effect::Send(conn, Message::Published(self.published.clone())),
                    Effect::Send(conn, Message::LinuxBlocked(self.blocked.clone())),
                    Effect::Send(conn, Message::Missing(self.missing.clone())),
                ]
            }
            Message::SettingsChanged if from_window => vec![Effect::ReloadSettings],
            Message::InstallUpdate if from_window => vec![Effect::InstallUpdate],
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
            Message::StopWork if from_window => self.set_stopped(true),
            Message::ResumeWork if from_window => self.set_stopped(false),
            Message::RevokeGrant { grant_id } if from_window => {
                vec![Effect::RevokeGrant(grant_id)]
            }
            Message::ResolveMissing(choice) if from_window => vec![Effect::ResolveMissing(choice)],
            other => {
                eprintln!("core: unexpected message {other:?}");
                vec![]
            }
        }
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
        if status.installer_started {
            effects.extend(self.quit());
        }
        effects
    }
}

#[cfg(core_process)]
pub mod system {
    //! Runtime of the core. `Runtime` applies the effects of `Core`; the
    //! loop that pumps its signals is per system: on Windows a winit event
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
    /// On Windows the icon is the only way to quit; on Linux the window has
    /// its own "Ukončit" and the app opens from the app list.
    const ICON_REQUIRED: bool = cfg!(windows);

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
        #[cfg(feature = "mcp")]
        domains: Arc<std::sync::OnceLock<Domains>>,
        #[cfg(feature = "mcp")]
        access: Arc<std::sync::OnceLock<crate::access::Access>>,
        /// Compares the folders now.
        #[cfg(feature = "mcp")]
        compare_missing: Arc<std::sync::OnceLock<std::sync::mpsc::Sender<()>>>,
    }

    /// Requests of agents and the files a decision is saved to.
    #[cfg(feature = "mcp")]
    struct Domains {
        requests: Arc<crate::domain_requests::DomainRequests>,
        published: crate::published::Published,
        projects: std::path::PathBuf,
        state: std::path::PathBuf,
    }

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
                            .inspect_err(|e| eprintln!("release.json: {e}"))
                            .ok()
                            .flatten();
                    }
                    handle.send(Signal::Core(Event::LinuxBlocked(Some(blocked))));
                });
            });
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
                            Err(e) => eprintln!("missing projects: {e}"),
                        }
                    }
                    match wait.recv_timeout(std::time::Duration::from_secs(60)) {
                        Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                    }
                }
            });
        }

        #[cfg(feature = "mcp")]
        pub fn serve_project_access(&self, access: crate::access::Access) {
            let handle = self.clone();
            access.requests.set_listener(move |open| {
                handle.send(Signal::Core(Event::ProjectRequests(open)));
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
        work: impl FnOnce(CoreHandle) -> StopWork,
    ) -> Result<(), String> {
        event_loop::run(|send| {
            let handle = CoreHandle {
                send,
                #[cfg(feature = "mcp")]
                mcp: Arc::default(),
                #[cfg(feature = "mcp")]
                domains: Arc::default(),
                #[cfg(feature = "mcp")]
                access: Arc::default(),
                #[cfg(feature = "mcp")]
                compare_missing: Arc::default(),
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
            if open_window {
                handle.send(Signal::Core(Event::OpenRequested));
            }
            let stop_work = work(handle.clone());
            Ok(Runtime {
                core: Core::default(),
                handle,
                updater,
                conns: HashMap::new(),
                child: None,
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
                        eprintln!("cannot change the icon: {e}");
                    }
                }
                Signal::Notify(text) => self.notify(&text),
                #[cfg(feature = "mcp")]
                Signal::Connector(connector) => match self.handle.mcp.get() {
                    Some(host) => host.attach(connector),
                    None => eprintln!("core: the app has not started the MCP server"),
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
            tray::set_work_stopped(self.core.is_stopped());
            let wanted = if self.core.needs_attention() {
                TrayState::Attention
            } else if self.core.is_stopped() {
                TrayState::Stopped
            } else if self.state == TrayState::Error {
                TrayState::Error
            } else {
                TrayState::Normal
            };
            let wanted = (wanted != self.state).then_some(wanted);
            if let Some(state) = wanted {
                self.signal(Signal::State(state));
            }
        }

        fn apply(&mut self, effect: Effect) {
            match effect {
                Effect::SpawnWindow => {
                    let spawned = std::env::current_exe()
                        .and_then(|exe| Command::new(exe).arg("--window").spawn());
                    match spawned {
                        Ok(child) => self.child = Some(child),
                        Err(e) => {
                            eprintln!("cannot start the window: {e}");
                            self.core_event(Event::WindowExited);
                        }
                    }
                }
                Effect::Send(conn, message) => {
                    if let Some(sender) = self.conns.get(&conn)
                        && let Err(e) = sender.send(&message)
                    {
                        // The reader thread reports the closed connection.
                        eprintln!("cannot send to the window: {e}");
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
                            eprintln!("cannot refresh the icon: {e}");
                        }
                    }
                    Err(e) => self.notify(&e),
                },
                Effect::InstallUpdate => self.updater.install(),
                Effect::DecideDomain(decision) => {
                    #[cfg(feature = "mcp")]
                    if let Some(d) = self.handle.domains.get()
                        && let Err(e) = d.requests.apply(&d.projects, &d.state, &decision)
                    {
                        self.notify(&e);
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = decision;
                }
                Effect::ChangeNetwork(folder, change) => {
                    #[cfg(feature = "mcp")]
                    if let Some(d) = self.handle.domains.get()
                        && let Err(e) = crate::store::apply_network_change(
                            &d.projects,
                            &d.state,
                            &folder,
                            &change,
                        )
                    {
                        self.notify(&e);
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
                Effect::DecideProject(decision) => {
                    #[cfg(feature = "mcp")]
                    if let Some(access) = self.handle.access.get()
                        && let Err(e) = access.decide(&decision)
                    {
                        self.notify(&e);
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = decision;
                }
                Effect::RevokeGrant(grant_id) => {
                    #[cfg(feature = "mcp")]
                    if let Some(access) = self.handle.access.get()
                        && let Err(e) = access.revoke(&grant_id)
                    {
                        self.notify(&e);
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = grant_id;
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
                                handle.notify(&e);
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
                    if let Some(access) = self.handle.access.get() {
                        let done = if stop {
                            access.stop_work()
                        } else {
                            access.resume_work()
                        };
                        if let Err(e) = done {
                            self.notify(&e);
                        }
                    }
                    #[cfg(not(feature = "mcp"))]
                    let _ = stop;
                }
                Effect::ShutDown => {
                    self.quit_deadline = Some(Instant::now() + QUIT_TIMEOUT);
                    self.stopping = self.stop_work.take().map(std::thread::spawn);
                }
            }
        }

        fn notify(&self, text: &str) {
            let handle = self.handle.clone();
            let open = move || handle.send(Signal::Core(Event::OpenRequested));
            if let Err(e) = tray::system::notify(crate::DISPLAY_NAME, text, open) {
                eprintln!("cannot show a notification: {e}");
            }
        }

        fn start_icon(&mut self) {
            let handle = self.handle.clone();
            let started = tray::system::start(self.state, move |command| {
                handle.send(Signal::Core(match command {
                    MenuCommand::Open => Event::OpenRequested,
                    MenuCommand::StopWork => Event::StopWorkToggled,
                    MenuCommand::Quit => Event::QuitRequested,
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
                    if ICON_REQUIRED {
                        // Without the icon the user could not quit the app.
                        self.error = Some(tr_args("core-icon-failed", &[("reason", e.into())]));
                        self.core_event(Event::QuitRequested);
                    } else {
                        eprintln!("the core runs without the icon: {e}");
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
                eprintln!("stopping the background work panicked");
            }
            true
        }

        /// The window process, if any, has ended.
        fn reap_window(&mut self) -> bool {
            let ended = match &mut self.child {
                None => return true,
                Some(child) => !matches!(child.try_wait(), Ok(None)),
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
                        eprintln!("the background work did not stop in time");
                    }
                    return Next::Exit;
                }
            } else if self.core.window_starting() && self.reap_window() {
                self.core_event(Event::WindowExited);
            }
            let poll = self.quit_deadline.is_some() || self.core.window_starting();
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

    #[cfg(windows)]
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
            let event_loop = EventLoop::<Signal>::with_user_event()
                .build()
                .map_err(|e| e.to_string())?;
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

    #[cfg(not(windows))]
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::Available;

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
            [Effect::ShutDown]
        );
    }
}
