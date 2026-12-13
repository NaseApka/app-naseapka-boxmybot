//! What the window needs from outside itself: updates, settings changes and
//! closing rules. A plain app does it in its own process (`Local`); with the
//! icon the core process does it (`CoreLink`, SPEC.md §Běh na pozadí
//! s ikonou).

use eframe::egui;

use crate::settings::Settings;
use crate::update::{UpdateStatus, Updater};

/// Whether the window may keep running.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Running {
    Yes,
    /// The app is quitting: close the window.
    Quit,
    /// The core is gone: show the error and let the user close the window.
    Lost(String),
}

pub trait Backend {
    fn update_status(&self) -> UpdateStatus;
    fn install_update(&self);
    /// Settings were saved.
    fn settings_changed(&self, settings: &Settings);
    /// The user closes the window; `true` when `settings` changed.
    fn closing(&self, settings: &mut Settings) -> bool;
    fn running(&self) -> Running;
    /// Quit the whole app from the window (Linux, where the desktop may not
    /// show the icon). Without the core the user just closes the window.
    fn quit_app(&self) {}
    /// Requests of agents for a domain; only the core has them.
    fn domain_requests(&self) -> Vec<crate::domain_requests::View> {
        Vec::new()
    }
    fn decide_domain(&self, _decision: crate::domain_requests::Decision) {}
    /// Servers of projects published on this computer.
    fn published(&self) -> Vec<crate::ports::PublishedAddress> {
        Vec::new()
    }
    /// A change of allowed addresses, carried out by the core.
    fn change_network(&self, _folder: std::path::PathBuf, _change: crate::store::NetworkChange) {}
    fn unpublish(&self, _folder: std::path::PathBuf, _linux_port: u16) {}
    /// Requests of agents for a project; only the core has them.
    fn project_requests(&self) -> Vec<crate::project_requests::View> {
        Vec::new()
    }
    fn decide_project(&self, _decision: crate::project_requests::Decision) {}
    fn revoke_grant(&self, _grant_id: String) {}
    /// Zastavit práci; without the core nothing runs that could be stopped.
    fn work_stopped(&self) -> bool {
        false
    }
    fn stop_work(&self) {}
    fn resume_work(&self) {}
    /// Projects whose folder disappeared (`projects/R17`).
    fn missing(&self) -> Vec<crate::missing::Missing> {
        Vec::new()
    }
    fn resolve_missing(&self, _choice: crate::missing::Resolve) {}
    /// A part of the app the system refused to run (spec platform/R10).
    fn linux_blocked(&self) -> Option<crate::antivirus::Blocked> {
        None
    }
}

/// Everything in the window process.
pub struct Local(Updater);

impl Local {
    pub fn start(ctx: &egui::Context, settings: &Settings) -> Self {
        let ctx = ctx.clone();
        Self(Updater::start(settings.update_check, move |_| {
            ctx.request_repaint();
        }))
    }
}

impl Backend for Local {
    fn update_status(&self) -> UpdateStatus {
        self.0.status()
    }

    fn install_update(&self) {
        self.0.install();
    }

    fn settings_changed(&self, settings: &Settings) {
        self.0.set_enabled(settings.update_check);
    }

    fn closing(&self, _settings: &mut Settings) -> bool {
        false
    }

    fn running(&self) -> Running {
        if self.0.status().installer_started {
            Running::Quit
        } else {
            Running::Yes
        }
    }
}

#[cfg(feature = "tray")]
pub use link::{Connection, CoreLink, connect};

#[cfg(feature = "tray")]
mod link {
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    use eframe::egui::{self, ViewportCommand};

    use super::{Backend, Running};
    use crate::i18n::{tr, tr_args};
    use crate::ipc::{self, Message, Receiver, Sender};
    use crate::settings::Settings;
    use crate::update::UpdateStatus;

    /// The window accepted by the core, before it is shown.
    pub struct Connection {
        sender: Sender,
        receiver: Receiver,
    }

    /// Introduces this window to the core. `None`: the app is quitting.
    pub fn connect(dir: &Path) -> Result<Option<Connection>, String> {
        let describe =
            |e: std::io::Error| tr_args("core-not-responding", &[("reason", e.to_string().into())]);
        let (sender, mut receiver) = ipc::connect(dir).map_err(describe)?;
        sender.send(&Message::WindowReady).map_err(describe)?;
        match receiver.receive().map_err(describe)? {
            Some(Message::Accepted) => Ok(Some(Connection { sender, receiver })),
            Some(Message::Quit) => Ok(None),
            Some(Message::Rejected) => Err(tr("window-already-open")),
            other => Err(tr_args(
                "core-not-responding",
                &[("reason", format!("{other:?}").into())],
            )),
        }
    }

    struct Shared {
        update: UpdateStatus,
        running: Running,
        requests: Vec<crate::domain_requests::View>,
        project_requests: Vec<crate::project_requests::View>,
        published: Vec<crate::ports::PublishedAddress>,
        work_stopped: bool,
        linux_blocked: Option<crate::antivirus::Blocked>,
        missing: Vec<crate::missing::Missing>,
    }

    /// Window side of the connection.
    pub struct CoreLink {
        sender: Sender,
        shared: Arc<Mutex<Shared>>,
    }

    impl CoreLink {
        pub fn start(ctx: &egui::Context, connection: Connection) -> Self {
            let Connection {
                sender,
                mut receiver,
            } = connection;
            let shared = Arc::new(Mutex::new(Shared {
                update: UpdateStatus::default(),
                running: Running::Yes,
                requests: Vec::new(),
                project_requests: Vec::new(),
                published: Vec::new(),
                work_stopped: false,
                linux_blocked: None,
                missing: Vec::new(),
            }));
            let (s, ctx) = (shared.clone(), ctx.clone());
            std::thread::spawn(move || {
                loop {
                    let received = receiver.receive();
                    let mut shared = s.lock().unwrap();
                    let mut finished = false;
                    match received {
                        Ok(Some(Message::Update(status))) => shared.update = status,
                        Ok(Some(Message::DomainRequests(requests))) => shared.requests = requests,
                        Ok(Some(Message::Published(list))) => shared.published = list,
                        Ok(Some(Message::WorkStopped(stopped))) => shared.work_stopped = stopped,
                        Ok(Some(Message::LinuxBlocked(blocked))) => shared.linux_blocked = blocked,
                        Ok(Some(Message::Missing(list))) => shared.missing = list,
                        Ok(Some(Message::ProjectRequests(list))) => {
                            shared.project_requests = list;
                        }
                        Ok(Some(Message::Focus)) => {
                            drop(shared);
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                            ctx.send_viewport_cmd(ViewportCommand::Focus);
                        }
                        Ok(Some(Message::Quit)) => {
                            shared.running = Running::Quit;
                            finished = true;
                        }
                        Ok(Some(other)) => eprintln!("window: unexpected message {other:?}"),
                        Ok(None) => {
                            shared.running = Running::Lost(tr("core-lost"));
                            finished = true;
                        }
                        Err(e) => {
                            shared.running = Running::Lost(tr_args(
                                "core-connection-failed",
                                &[("reason", e.to_string().into())],
                            ));
                            finished = true;
                        }
                    }
                    ctx.request_repaint();
                    if finished {
                        break;
                    }
                }
            });
            Self { sender, shared }
        }

        fn send(&self, message: &Message) {
            if let Err(e) = self.sender.send(message) {
                // The reader thread reports the lost core to the user.
                eprintln!("cannot send to the core: {e}");
            }
        }
    }

    impl Backend for CoreLink {
        fn update_status(&self) -> UpdateStatus {
            self.shared.lock().unwrap().update.clone()
        }

        fn install_update(&self) {
            self.send(&Message::InstallUpdate);
        }

        fn settings_changed(&self, _settings: &Settings) {
            self.send(&Message::SettingsChanged);
        }

        fn closing(&self, settings: &mut Settings) -> bool {
            if settings.tray_hint_shown || self.running() != Running::Yes {
                return false;
            }
            self.send(&Message::CloseHint);
            settings.tray_hint_shown = true;
            true
        }

        fn running(&self) -> Running {
            self.shared.lock().unwrap().running.clone()
        }

        fn quit_app(&self) {
            self.send(&Message::Shutdown);
        }

        fn domain_requests(&self) -> Vec<crate::domain_requests::View> {
            self.shared.lock().unwrap().requests.clone()
        }

        fn decide_domain(&self, decision: crate::domain_requests::Decision) {
            self.send(&Message::DecideDomain(decision));
        }

        fn published(&self) -> Vec<crate::ports::PublishedAddress> {
            self.shared.lock().unwrap().published.clone()
        }

        fn change_network(&self, folder: std::path::PathBuf, change: crate::store::NetworkChange) {
            self.send(&Message::ChangeNetwork { folder, change });
        }

        fn unpublish(&self, folder: std::path::PathBuf, linux_port: u16) {
            self.send(&Message::Unpublish { folder, linux_port });
        }

        fn project_requests(&self) -> Vec<crate::project_requests::View> {
            self.shared.lock().unwrap().project_requests.clone()
        }

        fn decide_project(&self, decision: crate::project_requests::Decision) {
            self.send(&Message::DecideProject(decision));
        }

        fn revoke_grant(&self, grant_id: String) {
            self.send(&Message::RevokeGrant { grant_id });
        }

        fn work_stopped(&self) -> bool {
            self.shared.lock().unwrap().work_stopped
        }

        fn linux_blocked(&self) -> Option<crate::antivirus::Blocked> {
            self.shared.lock().unwrap().linux_blocked.clone()
        }

        fn missing(&self) -> Vec<crate::missing::Missing> {
            self.shared.lock().unwrap().missing.clone()
        }

        fn resolve_missing(&self, choice: crate::missing::Resolve) {
            self.send(&Message::ResolveMissing(choice));
        }

        fn stop_work(&self) {
            // Shown at once; the core confirms it.
            self.shared.lock().unwrap().work_stopped = true;
            self.send(&Message::StopWork);
        }

        fn resume_work(&self) {
            self.shared.lock().unwrap().work_stopped = false;
            self.send(&Message::ResumeWork);
        }
    }
}
