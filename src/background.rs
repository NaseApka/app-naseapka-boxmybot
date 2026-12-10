//! The core process (SPEC.md §Běh na pozadí s ikonou): icon, notifications,
//! update check and the app's background work, without any window. `Core`
//! holds the rules and is tested without a display; `system` runs them on
//! Windows.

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
}

/// System notification shown by the core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    StillRunning,
    NewVersion(String),
    WindowFailed,
}

impl Notice {
    pub fn text(&self) -> String {
        match self {
            Notice::StillRunning => tr("notice-still-running"),
            Notice::NewVersion(version) => {
                tr_args("update-available", &[("version", version.as_str().into())])
            }
            Notice::WindowFailed => tr("notice-window-failed"),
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
        }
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
                ]
            }
            Message::SettingsChanged if from_window => vec![Effect::ReloadSettings],
            Message::InstallUpdate if from_window => vec![Effect::InstallUpdate],
            Message::CloseHint if from_window => vec![Effect::Notify(Notice::StillRunning)],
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

#[cfg(all(windows, feature = "tray"))]
pub mod system {
    //! Windows runtime: a winit event loop without windows pumps messages
    //! for the icon; every other thread talks to it through `CoreHandle`.

    use std::collections::HashMap;
    use std::process::{Child, Command};
    use std::sync::{Arc, Mutex};
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    use winit::application::ApplicationHandler;
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
    use winit::window::WindowId;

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
    /// Right after sign-in the taskbar may not exist yet.
    const ICON_RETRY: Duration = Duration::from_secs(2);
    const ICON_ATTEMPTS: u32 = 30;

    #[derive(Debug)]
    enum Signal {
        Core(Event),
        Opened(ConnId, Sender),
        State(TrayState),
        Notify(String),
        #[cfg(feature = "mcp")]
        Connector(ipc::Connector),
    }

    /// Access to the core for the app's background threads.
    #[derive(Clone)]
    pub struct CoreHandle {
        proxy: Arc<Mutex<EventLoopProxy<Signal>>>,
        #[cfg(feature = "mcp")]
        mcp: Arc<std::sync::OnceLock<Arc<crate::mcp::Host>>>,
    }

    impl CoreHandle {
        fn send(&self, signal: Signal) {
            // Fails only when the loop has ended and the process is exiting.
            let _ = self.proxy.lock().unwrap().send_event(signal);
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
    }

    /// Stops the app's background work; may block, runs on its own thread.
    pub type StopWork = Box<dyn FnOnce() + Send>;

    struct Runtime {
        core: Core,
        handle: CoreHandle,
        updater: Updater,
        conns: HashMap<ConnId, Sender>,
        child: Option<Child>,
        state: TrayState,
        icon_ready: bool,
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
        let event_loop = EventLoop::<Signal>::with_user_event()
            .build()
            .map_err(|e| e.to_string())?;
        let handle = CoreHandle {
            proxy: Arc::new(Mutex::new(event_loop.create_proxy())),
            #[cfg(feature = "mcp")]
            mcp: Arc::default(),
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

        let mut runtime = Runtime {
            core: Core::default(),
            handle,
            updater,
            conns: HashMap::new(),
            child: None,
            state: TrayState::default(),
            icon_ready: false,
            icon_attempts: 0,
            next_icon_attempt: Instant::now(),
            quit_deadline: None,
            stop_work: Some(stop_work),
            stopping: None,
            error: None,
            _primary: primary,
        };
        event_loop
            .run_app(&mut runtime)
            .map_err(|e| e.to_string())?;
        match runtime.error.take() {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }

    impl Runtime {
        fn core_event(&mut self, event: Event) {
            if let Event::Closed(conn) = &event {
                self.conns.remove(conn);
            }
            for effect in self.core.handle(event) {
                self.apply(effect);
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
                    MenuCommand::Quit => Event::QuitRequested,
                }));
            });
            match started {
                Ok(()) => self.icon_ready = true,
                Err(e) => {
                    self.icon_attempts += 1;
                    self.next_icon_attempt = Instant::now() + ICON_RETRY;
                    if self.icon_attempts >= ICON_ATTEMPTS {
                        // Without the icon the user could not quit the app.
                        self.error = Some(tr_args("core-icon-failed", &[("reason", e.into())]));
                        self.core_event(Event::QuitRequested);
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
    }

    impl ApplicationHandler<Signal> for Runtime {
        fn resumed(&mut self, _event_loop: &ActiveEventLoop) {}

        fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}

        fn user_event(&mut self, _event_loop: &ActiveEventLoop, signal: Signal) {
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

        fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
            let now = Instant::now();
            if !self.icon_ready && self.quit_deadline.is_none() && now >= self.next_icon_attempt {
                self.start_icon();
            }
            if let Some(deadline) = self.quit_deadline {
                let window_closed = self.reap_window();
                if self.work_stopped() && window_closed {
                    event_loop.exit();
                    return;
                }
                if now >= deadline {
                    if let Some(mut child) = self.child.take() {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                    if !self.work_stopped() {
                        eprintln!("the background work did not stop in time");
                    }
                    event_loop.exit();
                    return;
                }
            } else if self.core.window_starting() && self.reap_window() {
                self.core_event(Event::WindowExited);
            }
            let poll = self.quit_deadline.is_some() || self.core.window_starting();
            event_loop.set_control_flow(if poll {
                ControlFlow::WaitUntil(now + POLL)
            } else if !self.icon_ready {
                ControlFlow::WaitUntil(self.next_icon_attempt)
            } else {
                ControlFlow::Wait
            });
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
                page_url: "u".into(),
                installer: None,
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
