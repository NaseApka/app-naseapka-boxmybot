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
    /// Install this version again (SPEC.md §Automatická aktualizace,
    /// Přeinstalace stejné verze).
    fn repair_app(&self);
    /// Settings were saved.
    fn settings_changed(&self, settings: &Settings);
    /// The user closes the window; `true` when `settings` changed.
    fn closing(&self, settings: &mut Settings) -> bool;
    fn running(&self) -> Running;
    /// Quit the whole app from the window (Linux, where the desktop may not
    /// show the icon). Without the core the user just closes the window.
    fn quit_app(&self) {}
    /// The core asks whether to stop the app's running work before an
    /// install or uninstall (SPEC.md §Instalátor pro Windows).
    fn quit_question(&self) -> Option<String> {
        None
    }
    /// The user's answer to `quit_question`.
    fn answer_quit(&self, _confirmed: bool) {}
    /// Requests of agents for a domain; only the core has them.
    fn domain_requests(&self) -> Vec<crate::domain_requests::View> {
        Vec::new()
    }
    fn decide_domain(&self, _decision: crate::domain_requests::Decision) {}
    /// Projects whose agent asks for a backup (`github/R10`).
    fn backup_requests(&self) -> Vec<std::path::PathBuf> {
        Vec::new()
    }
    fn deny_backup(&self, _folder: std::path::PathBuf) {}
    /// New versions of templates waiting for the user (`templates/R11`).
    #[cfg(feature = "mcp")]
    fn template_requests(&self) -> Vec<crate::template_updates::UpdateRequest> {
        Vec::new()
    }
    /// Změny a verze: read the status or carry out `op` (`github/R15`).
    #[cfg(feature = "mcp")]
    fn git_view(&self, _folder: std::path::PathBuf, _op: Option<crate::git_changes::Op>) {}
    /// Záloha nastavení: write now (`backup/R6`).
    fn settings_backup_now(&self) {}
    /// The test page of the diagnostics was opened (`ui/R10`).
    fn diagnostics_page_opened(&self) {}
    /// Stáhnout projekty (`github/R6`) and its progress.
    fn download(&self, _repositories: Vec<String>) {}
    #[cfg(feature = "mcp")]
    fn downloads(&self) -> Vec<crate::downloads::Progress> {
        Vec::new()
    }
    /// Přidat a withheld file the user saw (`github/R11`).
    fn add_withheld(&self, _folder: std::path::PathBuf, _path: String, _sha: String) {}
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
    /// Requests for add-ons and their state (`addons/R2`, `addons/R3`).
    fn addons(&self) -> crate::addons::Info {
        crate::addons::Info::default()
    }
    fn decide_addon(&self, _decision: crate::addons::Decision) {}
    fn install_addon(&self, _id: String) {}
    /// Opravit at a failed step of the diagnostics (`repair/R3`).
    fn repair_system(&self) {}
    fn repair_addon(&self, _id: String) {}
    fn uninstall_addon(&self, _id: String) {}
    /// Odebrat: all grants of the project for the agent.
    fn revoke_grants(&self, _project_id: String, _agent: String) {}
    /// Progress of Zkontrolovat, že vše funguje (`ui/R5`).
    fn diagnostics(&self) -> crate::diagnostics::Report {
        crate::diagnostics::Report::default()
    }
    fn run_diagnostics(&self) {}
    /// Ends the running check with everything it started.
    fn stop_diagnostics(&self) {}
    /// Parts of the app that failed (`logging/R5`).
    #[cfg(feature = "mcp")]
    fn problems(&self) -> Vec<crate::health::Problem> {
        Vec::new()
    }
    #[cfg(feature = "mcp")]
    fn dismiss_problem(&self, _problem: crate::health::Problem) {}
    fn init_git(&self, _folder: std::path::PathBuf) {}
    /// Zapnout or Vypnout zálohu (`github/R3`, `github/R9`).
    fn backup(&self, _folder: std::path::PathBuf, _on: bool, _existing: Option<String>) {}
    /// Choice of the welcome screen (`ui/R11`).
    /// Pokračovat on the welcome screen (`ui/R11`).
    fn accept_license(&self) {}
    fn slow_linux_noted(&self) {}
    fn stop_linux(&self) {}
    /// A question asked from the icon; taken once.
    fn take_confirm(&self) -> Option<crate::ipc::Confirm> {
        None
    }
    /// Work on projects (`ui/R13`).
    #[cfg(feature = "mcp")]
    fn activity(&self) -> crate::activity::Snapshot {
        Default::default()
    }
    /// Whether the welcome screen is passed; without the core nothing waits.
    fn setup_finished(&self) -> bool {
        true
    }
    #[cfg(feature = "mcp")]
    fn change_remote(
        &self,
        _folder: std::path::PathBuf,
        _change: crate::remote_service::RemoteChange,
    ) {
    }
    #[cfg(feature = "mcp")]
    fn template(&self, _action: crate::templates_ui::TemplateAction) {}
    /// The preview of a pasted link from the core, taken once.
    #[cfg(feature = "mcp")]
    fn take_template_preview(
        &self,
    ) -> Option<Result<crate::template_updates::LinkPreview, String>> {
        None
    }
    #[cfg(feature = "mcp")]
    fn project_op(&self, _folder: std::path::PathBuf, _delete: bool, _delete_profile: bool) {}
    /// A choice about profiles of the browser.
    #[cfg(feature = "mcp")]
    fn profile(&self, _action: crate::browser_profiles::ProfileAction) {}
    /// The last result of [`Backend::profile`], taken once: `Ok(Some(url))`
    /// opens the window of the browser.
    #[cfg(feature = "mcp")]
    fn take_profile_done(&self) -> Option<Result<Option<String>, String>> {
        None
    }
    /// A choice about profiles waits for its result.
    #[cfg(feature = "mcp")]
    fn profile_pending(&self) -> bool {
        false
    }
    /// The detail opened (`sandbox/R13`).
    #[cfg(feature = "mcp")]
    fn measure_home(&self, _folder: std::path::PathBuf) {}
    /// Uzavřít projekt (`projects/R19`).
    #[cfg(feature = "mcp")]
    fn close_project(&self, _folder: std::path::PathBuf) {}
    /// The closing of the project: `None` none since the window opened,
    /// `Some(None)` running, otherwise its result.
    #[cfg(feature = "mcp")]
    fn project_closing(&self, _folder: &std::path::Path) -> Option<Option<Result<String, String>>> {
        None
    }
    /// Results of Vyzkoušet připojení by server.
    #[cfg(feature = "mcp")]
    fn remote_tests(&self) -> Vec<crate::remote_service::TestResult> {
        Vec::new()
    }
    /// Changes of secrets the core could not make (U-82).
    fn secret_failures(&self) -> Vec<crate::project_secrets::SecretFailed> {
        Vec::new()
    }
    fn change_secret(
        &self,
        _folder: std::path::PathBuf,
        _change: crate::project_secrets::SecretChange,
    ) {
    }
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

    fn repair_app(&self) {
        self.0.repair();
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
pub use link::{Connection, CoreLink, connect, connect_if_listening};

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
        match connect_if_listening(dir) {
            Some(connected) => connected,
            None => Err(tr_args(
                "core-not-responding",
                &[("reason", "not listening".into())],
            )),
        }
    }

    /// Like [`connect`], but `None` while the core does not listen yet: it
    /// is starting (`ui/R17`).
    pub fn connect_if_listening(dir: &Path) -> Option<Result<Option<Connection>, String>> {
        let (sender, receiver) = ipc::connect(dir).ok()?;
        Some(handshake(sender, receiver))
    }

    fn handshake(
        sender: ipc::Sender,
        mut receiver: ipc::Receiver,
    ) -> Result<Option<Connection>, String> {
        let describe =
            |e: std::io::Error| tr_args("core-not-responding", &[("reason", e.to_string().into())]);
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
        addons: crate::addons::Info,
        backup_requests: Vec<std::path::PathBuf>,
        #[cfg(feature = "mcp")]
        template_requests: Vec<crate::template_updates::UpdateRequest>,
        #[cfg(feature = "mcp")]
        template_preview: Option<Result<crate::template_updates::LinkPreview, String>>,
        #[cfg(feature = "mcp")]
        downloads: Vec<crate::downloads::Progress>,
        published: Vec<crate::ports::PublishedAddress>,
        work_stopped: bool,
        linux_blocked: Option<crate::antivirus::Blocked>,
        missing: Vec<crate::missing::Missing>,
        diagnostics: crate::diagnostics::Report,
        #[cfg(feature = "mcp")]
        problems: Vec<crate::health::Problem>,
        #[cfg(feature = "mcp")]
        remote_tests: Vec<crate::remote_service::TestResult>,
        secret_failures: Vec<crate::project_secrets::SecretFailed>,
        #[cfg(feature = "mcp")]
        closings: std::collections::HashMap<std::path::PathBuf, Option<Result<String, String>>>,
        #[cfg(feature = "mcp")]
        profile_done: Option<Result<Option<String>, String>>,
        #[cfg(feature = "mcp")]
        profile_pending: bool,
        #[cfg(feature = "mcp")]
        activity: crate::activity::Snapshot,
        confirm: Option<crate::ipc::Confirm>,
        quit_question: Option<String>,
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
                addons: crate::addons::Info::default(),
                backup_requests: Vec::new(),
                #[cfg(feature = "mcp")]
                template_requests: Vec::new(),
                #[cfg(feature = "mcp")]
                template_preview: None,
                #[cfg(feature = "mcp")]
                downloads: Vec::new(),
                published: Vec::new(),
                work_stopped: false,
                linux_blocked: None,
                missing: Vec::new(),
                diagnostics: crate::diagnostics::Report::default(),
                #[cfg(feature = "mcp")]
                problems: Vec::new(),
                #[cfg(feature = "mcp")]
                remote_tests: Vec::new(),
                secret_failures: Vec::new(),
                #[cfg(feature = "mcp")]
                closings: Default::default(),
                #[cfg(feature = "mcp")]
                profile_done: None,
                #[cfg(feature = "mcp")]
                profile_pending: false,
                #[cfg(feature = "mcp")]
                activity: Default::default(),
                confirm: None,
                quit_question: None,
            }));
            let (s, ctx) = (shared.clone(), ctx.clone());
            std::thread::spawn(move || {
                loop {
                    let received = receiver.receive();
                    let mut shared = s.lock().unwrap();
                    let mut finished = false;
                    match received {
                        Ok(Some(Message::Update(status))) => shared.update = status,
                        Ok(Some(Message::ConfirmQuit { text })) => {
                            shared.quit_question = Some(text)
                        }
                        Ok(Some(Message::DomainRequests(requests))) => shared.requests = requests,
                        Ok(Some(Message::Published(list))) => shared.published = list,
                        Ok(Some(Message::BackupRequests(list))) => shared.backup_requests = list,
                        #[cfg(feature = "mcp")]
                        Ok(Some(Message::TemplateRequests(list))) => {
                            shared.template_requests = list
                        }
                        #[cfg(feature = "mcp")]
                        Ok(Some(Message::TemplatePreview(got))) => {
                            shared.template_preview = Some(got)
                        }
                        #[cfg(feature = "mcp")]
                        Ok(Some(Message::Downloads(list))) => shared.downloads = list,
                        Ok(Some(Message::WorkStopped(stopped))) => shared.work_stopped = stopped,
                        Ok(Some(Message::LinuxBlocked(blocked))) => shared.linux_blocked = blocked,
                        Ok(Some(Message::Missing(list))) => shared.missing = list,
                        Ok(Some(Message::Diagnostics(report))) => shared.diagnostics = report,
                        Ok(Some(Message::SecretFailed(failed))) => {
                            shared.secret_failures.push(failed);
                        }
                        #[cfg(feature = "mcp")]
                        Ok(Some(Message::ProfileDone(done))) => {
                            shared.profile_pending = false;
                            shared.profile_done = Some(done);
                        }
                        #[cfg(feature = "mcp")]
                        Ok(Some(Message::ProjectClosed(closed))) => {
                            let (folder, shown) = match closed {
                                Ok(c) => (c.folder.clone(), Ok(c.text())),
                                Err((folder, e)) => (folder, Err(e)),
                            };
                            shared.closings.insert(folder, Some(shown));
                        }
                        #[cfg(feature = "mcp")]
                        Ok(Some(Message::Problems(problems))) => shared.problems = problems,
                        Ok(Some(Message::Confirm(confirm))) => shared.confirm = Some(confirm),
                        #[cfg(feature = "mcp")]
                        Ok(Some(Message::Activity(snapshot))) => shared.activity = snapshot,
                        #[cfg(feature = "mcp")]
                        Ok(Some(Message::RemoteTested(result))) => {
                            shared
                                .remote_tests
                                .retain(|r| r.server_id != result.server_id);
                            shared.remote_tests.push(result);
                        }
                        Ok(Some(Message::ProjectRequests(list))) => {
                            shared.project_requests = list;
                        }
                        Ok(Some(Message::Addons(info))) => shared.addons = info,
                        Ok(Some(Message::Focus)) => {
                            drop(shared);
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                            ctx.send_viewport_cmd(ViewportCommand::Focus);
                        }
                        Ok(Some(Message::Quit)) => {
                            shared.running = Running::Quit;
                            finished = true;
                        }
                        Ok(Some(other)) => crate::events::warning("window", "unexpected-message")
                            .detail(format!("{other:?}"))
                            .send(),
                        Ok(None) => {
                            shared.running = Running::Lost(tr("core-lost"));
                            finished = true;
                        }
                        Err(e) => {
                            crate::events::error("window", "core-connection-failed")
                                .io(&e)
                                .send();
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
                crate::events::warning("window", "send-to-core-failed")
                    .io(&e)
                    .send();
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

        fn repair_app(&self) {
            self.send(&Message::RepairApp);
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

        fn quit_question(&self) -> Option<String> {
            self.shared.lock().unwrap().quit_question.clone()
        }

        fn answer_quit(&self, confirmed: bool) {
            self.shared.lock().unwrap().quit_question = None;
            self.send(&Message::QuitAnswer { confirmed });
        }

        fn domain_requests(&self) -> Vec<crate::domain_requests::View> {
            self.shared.lock().unwrap().requests.clone()
        }

        fn decide_domain(&self, decision: crate::domain_requests::Decision) {
            self.send(&Message::DecideDomain(decision));
        }

        fn backup_requests(&self) -> Vec<std::path::PathBuf> {
            self.shared.lock().unwrap().backup_requests.clone()
        }

        #[cfg(feature = "mcp")]
        fn template_requests(&self) -> Vec<crate::template_updates::UpdateRequest> {
            self.shared.lock().unwrap().template_requests.clone()
        }

        fn deny_backup(&self, folder: std::path::PathBuf) {
            self.send(&Message::DenyBackup { folder });
        }

        fn settings_backup_now(&self) {
            self.send(&Message::SettingsBackupNow);
        }

        fn diagnostics_page_opened(&self) {
            self.send(&Message::DiagnosticsPageOpened);
        }

        #[cfg(feature = "mcp")]
        fn git_view(&self, folder: std::path::PathBuf, op: Option<crate::git_changes::Op>) {
            self.send(&Message::GitView { folder, op });
        }

        fn download(&self, repositories: Vec<String>) {
            self.send(&Message::Download(repositories));
        }

        #[cfg(feature = "mcp")]
        fn downloads(&self) -> Vec<crate::downloads::Progress> {
            self.shared.lock().unwrap().downloads.clone()
        }

        fn add_withheld(&self, folder: std::path::PathBuf, path: String, sha: String) {
            self.send(&Message::AddWithheld { folder, path, sha });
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

        fn addons(&self) -> crate::addons::Info {
            self.shared.lock().unwrap().addons.clone()
        }

        fn decide_addon(&self, decision: crate::addons::Decision) {
            self.send(&Message::DecideAddon(decision));
        }

        fn install_addon(&self, id: String) {
            self.send(&Message::InstallAddon(id));
        }

        fn repair_system(&self) {
            self.send(&Message::RepairSystem);
        }

        fn repair_addon(&self, id: String) {
            self.send(&Message::RepairAddon(id));
        }

        fn uninstall_addon(&self, id: String) {
            self.send(&Message::UninstallAddon(id));
        }

        fn revoke_grants(&self, project_id: String, agent: String) {
            self.send(&Message::RevokeGrants { project_id, agent });
        }

        fn change_secret(
            &self,
            folder: std::path::PathBuf,
            change: crate::project_secrets::SecretChange,
        ) {
            self.shared
                .lock()
                .unwrap()
                .secret_failures
                .retain(|f| f.folder != folder || f.name != change.name());
            self.send(&Message::ChangeSecret { folder, change });
        }

        fn secret_failures(&self) -> Vec<crate::project_secrets::SecretFailed> {
            self.shared.lock().unwrap().secret_failures.clone()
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

        fn diagnostics(&self) -> crate::diagnostics::Report {
            self.shared.lock().unwrap().diagnostics.clone()
        }

        fn run_diagnostics(&self) {
            self.send(&Message::RunDiagnostics);
        }

        fn stop_diagnostics(&self) {
            self.send(&Message::StopDiagnostics);
        }

        #[cfg(feature = "mcp")]
        fn problems(&self) -> Vec<crate::health::Problem> {
            self.shared.lock().unwrap().problems.clone()
        }

        #[cfg(feature = "mcp")]
        fn dismiss_problem(&self, problem: crate::health::Problem) {
            let mut shared = self.shared.lock().unwrap();
            shared.problems.retain(|p| *p != problem);
            drop(shared);
            self.send(&Message::DismissProblem(problem));
        }

        fn init_git(&self, folder: std::path::PathBuf) {
            self.send(&Message::InitGit { folder });
        }

        fn backup(&self, folder: std::path::PathBuf, on: bool, existing: Option<String>) {
            self.send(&Message::Backup {
                folder,
                on,
                existing,
            });
        }

        fn slow_linux_noted(&self) {
            self.send(&Message::SlowLinuxNoted);
        }

        fn accept_license(&self) {
            self.send(&Message::AcceptLicense);
        }

        fn stop_linux(&self) {
            self.send(&Message::StopLinux);
        }

        fn take_confirm(&self) -> Option<crate::ipc::Confirm> {
            self.shared.lock().unwrap().confirm.take()
        }

        fn setup_finished(&self) -> bool {
            crate::store::setup_finished()
        }

        #[cfg(feature = "mcp")]
        fn activity(&self) -> crate::activity::Snapshot {
            self.shared.lock().unwrap().activity.clone()
        }

        #[cfg(feature = "mcp")]
        fn change_remote(
            &self,
            folder: std::path::PathBuf,
            change: crate::remote_service::RemoteChange,
        ) {
            if let crate::remote_service::RemoteChange::Test { server_id } = &change {
                self.shared
                    .lock()
                    .unwrap()
                    .remote_tests
                    .retain(|r| &r.server_id != server_id);
            }
            self.send(&Message::ChangeRemote { folder, change });
        }

        #[cfg(feature = "mcp")]
        fn project_op(&self, folder: std::path::PathBuf, delete: bool, delete_profile: bool) {
            self.send(&Message::ProjectOp {
                folder,
                delete,
                delete_profile,
            });
        }

        #[cfg(feature = "mcp")]
        fn profile(&self, action: crate::browser_profiles::ProfileAction) {
            self.shared.lock().unwrap().profile_pending = true;
            self.send(&Message::Profile(action));
        }

        #[cfg(feature = "mcp")]
        fn take_profile_done(&self) -> Option<Result<Option<String>, String>> {
            self.shared.lock().unwrap().profile_done.take()
        }

        #[cfg(feature = "mcp")]
        fn profile_pending(&self) -> bool {
            self.shared.lock().unwrap().profile_pending
        }

        #[cfg(feature = "mcp")]
        fn measure_home(&self, folder: std::path::PathBuf) {
            self.send(&Message::MeasureHome { folder });
        }

        #[cfg(feature = "mcp")]
        fn close_project(&self, folder: std::path::PathBuf) {
            self.shared
                .lock()
                .unwrap()
                .closings
                .insert(folder.clone(), None);
            self.send(&Message::CloseProject { folder });
        }

        #[cfg(feature = "mcp")]
        fn project_closing(
            &self,
            folder: &std::path::Path,
        ) -> Option<Option<Result<String, String>>> {
            self.shared.lock().unwrap().closings.get(folder).cloned()
        }

        #[cfg(feature = "mcp")]
        fn template(&self, action: crate::templates_ui::TemplateAction) {
            self.send(&Message::Template(action));
        }

        #[cfg(feature = "mcp")]
        fn take_template_preview(
            &self,
        ) -> Option<Result<crate::template_updates::LinkPreview, String>> {
            self.shared.lock().unwrap().template_preview.take()
        }

        #[cfg(feature = "mcp")]
        fn remote_tests(&self) -> Vec<crate::remote_service::TestResult> {
            self.shared.lock().unwrap().remote_tests.clone()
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
