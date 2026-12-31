//! Detail of a project in the window (spec ui.md §Detail projektu): allowed
//! addresses, sets, blocked connections and published servers. The window
//! reads the files; every change goes to the core, the only writer.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::window_watch::Reading;

use eframe::egui;

use crate::backend::Backend;
use crate::domains::{self, DomainError, Permission, PermissionError, Protocol, Reason};
use crate::i18n::{tr, tr_args};
use crate::project_access::{self, GrantRow};
use crate::project_secrets::{Hidden, ProjectSecrets, SecretChange};
use crate::store::{NetworkChange, ProjectConfig, ProjectState, ProjectsFile, State};

/// The files change by the core and by hand; read them this often.
const REFRESH: Duration = Duration::from_secs(1);
/// How long after a click of the user the detail reads by itself.
const SETTLE: Duration = Duration::from_secs(20);

pub struct ProjectDetail {
    pub folder: PathBuf,
    /// Zpět na projekty gets the focus when the detail opens (U-13).
    focus_back: bool,
    /// A text field had the focus in the last frame.
    text_focused: bool,
    /// „Podrobnosti“ of the addresses are expanded; not saved (spec ui/R12).
    pub details: bool,
    /// The text for the instructions was copied.
    instructions_copied: bool,
    projects: PathBuf,
    state: PathBuf,
    read: Option<Read>,
    domain: String,
    protocol: Protocol,
    port: String,
    error: Option<String>,
    /// `None` without a credential store.
    secrets: Option<ProjectSecrets>,
    secret_name: String,
    secret_value: String,
    secret_error: Option<String>,
    /// Sent to the core, not yet read back: name and whether it is set.
    secret_pending: Option<(String, bool)>,
    /// Smazat waits for a confirmation (U-9).
    secret_deleting: Option<String>,
    secret_focus_value: bool,
    /// Server being added or edited.
    remote_form: Option<RemoteForm>,
    /// The section of remote servers is open; not saved (`ui/R12`).
    remote_open: bool,
    /// Servers waiting for a result of Vyzkoušet připojení.
    remote_testing: std::collections::BTreeSet<String>,
    /// The confirmation open: delete (`true`) or reset.
    confirming: Option<bool>,
    /// The reset comes from Opravit at the error of the project (`repair/R3`).
    repairing: bool,
    /// Smazat i profil prohlížeče in the confirmation (`projects/R8`).
    delete_profile: bool,
    /// The profile chosen to attach (`browser/R10`).
    profile_choice: Option<String>,
    backup_dialog: Option<BackupDialog>,
    withheld_view: Option<WithheldView>,
    /// Ticked items of the restored offer.
    restore_ticked: std::collections::BTreeSet<String>,
    /// When the status of git was last asked for.
    git_asked: Option<Instant>,
    /// An operation waiting for confirmation: Zahodit or Vrátit k….
    git_confirm: Option<crate::git_changes::Op>,
    /// Vrátit k… shows the states.
    git_targets_open: bool,
    /// When the user last asked the core for something.
    asked: Option<Instant>,
    /// Oddíl Šablona (`templates/R13`).
    template_card: crate::templates_ui::DetailCard,
}

/// The form of one remote server (`remote/R2`).
struct RemoteForm {
    server: crate::remote::RemoteServer,
    port: String,
    secret: String,
    host_keys: String,
    /// Public part of a key made now, for the user to copy.
    public_key: Option<String>,
    error: Option<String>,
    /// Czech errors under the fields, all at once (U-17).
    field_errors: std::collections::BTreeMap<Field, String>,
    /// Name gets the focus and the buttons are scrolled to when it opens.
    just_opened: bool,
}

/// Fields of the server form that can be wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Field {
    Name,
    Host,
    Port,
    User,
    Dir,
    HostKeys,
}

impl RemoteForm {
    fn new(server: Option<crate::remote::RemoteServer>) -> Self {
        let server = server.unwrap_or(crate::remote::RemoteServer {
            server_id: String::new(),
            name: String::new(),
            protocol: crate::remote::Protocol::Sftp,
            host: String::new(),
            port: None,
            username: String::new(),
            auth: crate::remote::Auth::Password,
            remote_dir: "/".into(),
            permission: crate::remote::Access::ReadWrite,
            host_keys: Vec::new(),
        });
        Self {
            port: server.port.map(|p| p.to_string()).unwrap_or_default(),
            host_keys: server.host_keys.join("\n"),
            server,
            secret: String::new(),
            public_key: None,
            error: None,
            field_errors: Default::default(),
            just_opened: true,
        }
    }

    /// Every wrong field with a Czech reason, as [`RemoteServer::check`]
    /// and the port and fingerprints require.
    fn check_fields(&self) -> std::collections::BTreeMap<Field, String> {
        let s = &self.server;
        let mut errors = std::collections::BTreeMap::new();
        if s.name.trim().is_empty() || s.name.len() > 60 {
            errors.insert(Field::Name, tr("remote-error-name"));
        }
        if s.host.trim().is_empty() || s.host.contains(['/', ' ', '@']) {
            errors.insert(Field::Host, tr("remote-error-host"));
        }
        if !self.port.trim().is_empty() && self.port.trim().parse::<u16>().is_err() {
            errors.insert(Field::Port, tr("detail-port-invalid"));
        }
        if s.username.trim().is_empty() {
            errors.insert(Field::User, tr("remote-error-user"));
        }
        if !s.remote_dir.starts_with('/') || s.remote_dir.split('/').any(|p| p == "..") {
            errors.insert(Field::Dir, tr("remote-error-dir"));
        }
        if crate::remote_client::parse_host_keys(&self.host_keys).is_err() {
            errors.insert(Field::HostKeys, tr("remote-error-host-keys"));
        }
        errors
    }

    /// The server with what the user typed, checked.
    fn finished(&self) -> Result<crate::remote::RemoteServer, String> {
        let mut server = self.server.clone();
        server.port = match self.port.trim() {
            "" => None,
            p => Some(p.parse().map_err(|_| tr("detail-port-invalid"))?),
        };
        server.host_keys = crate::remote_client::parse_host_keys(&self.host_keys)?;
        server.check()?;
        Ok(server)
    }
}

struct Read {
    at: Reading,
    /// Profiles of the browser (`browser/R10`).
    profiles: Vec<crate::browser_profiles::BrowserProfile>,
    config: ProjectConfig,
    /// Why `projects.yaml` is invalid; then the last valid content applies.
    file_error: Option<String>,
    state: Option<ProjectState>,
    /// Agents allowed to this project, one row each.
    grants: Vec<GrantRow>,
    /// The folder has `.git` (spec projects/R18).
    has_git: bool,
    /// Bytes of the home in Linux and when it was found out (`sandbox/R13`).
    home_size: Option<(u64, u64)>,
    /// Names of secrets, or why they cannot be read.
    secret_names: Result<Vec<String>, String>,
    remote_servers: Vec<crate::remote_service::Listed>,
    github_connected: bool,
    /// Exceptions and servers from a restored backup waiting for the user
    /// (`backup/R5`).
    restore_offer: Option<ProjectConfig>,
    /// Files changed after the last push (`github/R5`).
    maybe_unpushed: bool,
}

impl Read {
    /// Changes not backed up yet on a project with a backup: `true` when git
    /// says so, `false` when only times of files do (`github/R5`). While
    /// Linux runs git tells, else the times of files.
    fn unpushed(&self, now: u64) -> Option<bool> {
        let state = self.state.as_ref()?;
        let backup = state.backup.as_ref().filter(|b| b.enabled)?;
        unpushed(state.git_view.as_ref(), backup, self.maybe_unpushed, now)
    }
}

/// See [`Read::unpushed`]. A view of git older than the last push no longer
/// tells: a push from Linux happened after it (U-125), so the times of
/// files decide until git is read again.
fn unpushed(
    view: Option<&crate::git_changes::View>,
    backup: &crate::store::Backup,
    maybe_unpushed: bool,
    now: u64,
) -> Option<bool> {
    let from_git = view
        .filter(|v| now.saturating_sub(v.at) <= 60)
        .filter(|v| backup.last_pushed_at.is_none_or(|pushed| v.at >= pushed))
        .and_then(|v| v.overview.as_ref())
        .map(|o| o.status.unsaved_files > 0 || o.status.unpushed_states.unwrap_or(0) > 0);
    match from_git {
        Some(unpushed) => unpushed.then_some(true),
        None => (maybe_unpushed || backup.last_pushed_at.is_none()).then_some(false),
    }
}

/// `2026-12-03` as `3. 12. 2026`; anything else as it is.
pub fn czech_date(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    match parts.as_slice() {
        [y, m, d] => match (d.parse::<u32>(), m.parse::<u32>()) {
            (Ok(d), Ok(m)) => format!("{d}. {m}. {y}"),
            _ => iso.to_owned(),
        },
        _ => iso.to_owned(),
    }
}

/// A value read in a thread; `None` until it is there.
type Loading<T> = std::sync::Arc<std::sync::Mutex<Option<T>>>;

/// A protected file from GitHub shown before adding (`github/R11`).
struct WithheldView {
    path: String,
    sha: String,
    /// `None` while read; the content or why it cannot be shown.
    content: Loading<Result<Vec<u8>, String>>,
}

fn open_withheld(folder: &Path, path: &str, sha: &str) -> WithheldView {
    let content = std::sync::Arc::new(std::sync::Mutex::new(None));
    let (out, folder, wanted) = (content.clone(), folder.to_owned(), sha.to_owned());
    std::thread::spawn(move || {
        let read = (|| {
            let state = State::load(&crate::store::state_path()?)?;
            let repository = state
                .project(&folder)
                .and_then(|p| p.backup.clone())
                .ok_or_else(|| tr("backup-missing"))?
                .repository;
            let token = crate::vault::open()
                .and_then(|v| v.get(crate::github::TOKEN_ITEM))
                .ok()
                .flatten()
                .and_then(|t| String::from_utf8(t).ok())
                .ok_or_else(|| tr("github-token-missing"))?;
            crate::withheld::blob(
                &crate::github::Ureq::default(),
                &token,
                &repository,
                &wanted,
            )
        })();
        *out.lock().unwrap_or_else(|e| e.into_inner()) = Some(read);
    });
    WithheldView {
        path: path.to_owned(),
        sha: sha.to_owned(),
        content,
    }
}

/// Zapnout zálohu of a project with its own git, waiting for the user
/// (`github/R10`).
struct BackupDialog {
    /// Own private repositories of the project; `None` while read.
    choices: Loading<Vec<String>>,
    /// `None`: a new private repository.
    selected: Option<String>,
}

/// Whether a file of the project changed after `since` (seconds since
/// 1970); `.git` and folders of dependencies are skipped, at most 20 000
/// entries are looked at.
pub fn changed_since(folder: &Path, since: u64) -> bool {
    let since = std::time::UNIX_EPOCH + Duration::from_secs(since);
    let mut stack = vec![folder.to_owned()];
    let mut seen = 0;
    while let Some(dir) = stack.pop() {
        let Ok(items) = std::fs::read_dir(&dir) else {
            continue;
        };
        for item in items.flatten() {
            seen += 1;
            if seen > 20_000 {
                return false;
            }
            let name = item.file_name();
            if matches!(
                name.to_str(),
                Some(".git" | "node_modules" | ".venv" | "venv" | "__pycache__")
            ) {
                continue;
            }
            let Ok(meta) = item.metadata() else { continue };
            if meta.modified().is_ok_and(|m| m > since) {
                return true;
            }
            if meta.is_dir() {
                stack.push(item.path());
            }
        }
    }
    false
}

/// What the user did; the caller carries it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Back,
    Change(NetworkChange),
    Unpublish(u16),
    OpenUrl(String),
    OpenFile(PathBuf),
    /// Odebrat: project id and the agent's name in the window.
    RevokeGrants(String, String),
    Secret(SecretChange),
    /// Zapnout git (`projects/R18`, `github/R12`).
    InitGit,
    Remote(crate::remote_service::RemoteChange),
    /// Confirmed Obnovit prostředí (`delete: false`) or Smazat projekt.
    ProjectOp {
        delete: bool,
        delete_profile: bool,
    },
    /// Uzavřít projekt (`projects/R19`).
    CloseProject,
    /// Zapnout zálohu (`existing`: the chosen repository) or Vypnout zálohu.
    Backup {
        on: bool,
        existing: Option<String>,
    },
    /// Přidat a protected file from GitHub after the user saw it.
    AddWithheld {
        path: String,
        sha: String,
    },
    /// Confirmed exceptions and servers from the backup (`backup/R5`).
    ConfirmRestored(ProjectConfig),
    /// An operation of Změny a verze (`github/R15`, `github/R16`).
    Git(crate::git_changes::Op),
    /// Oddíl Šablona (`templates/R13`).
    Template(crate::templates_ui::RequestChoice),
}

/// One agent in an allowed project with Odebrat; true when the user removed
/// it.
pub fn grant_row(ui: &mut egui::Ui, grant: &GrantRow, project: &str, now: u64) -> bool {
    ui.horizontal_wrapped(|ui| {
        ui.label(tr_args(
            "grant-line",
            &[
                ("project", project.into()),
                ("client", grant.agent.as_str().into()),
                ("count", grant.count.into()),
                ("granted", project_access::ago(grant.granted_at, now).into()),
                ("used", project_access::ago(grant.last_used_at, now).into()),
                (
                    "days",
                    (grant.expires_at().saturating_sub(now).div_ceil(86_400)).into(),
                ),
            ],
        ));
        ui.button(tr("grant-revoke")).clicked()
    })
    .inner
}

/// Reads which own private repositories the project is connected to; a
/// new private one is always offered (`github/R10`).
fn open_backup_dialog(folder: &Path) -> BackupDialog {
    let choices = std::sync::Arc::new(std::sync::Mutex::new(None));
    let (out, folder) = (choices.clone(), folder.to_owned());
    std::thread::spawn(move || {
        let found = (|| {
            let state = State::load(&crate::store::state_path().ok()?).ok()?;
            let account = state.github_account?;
            let token = crate::vault::open()
                .ok()?
                .get(crate::github::TOKEN_ITEM)
                .ok()??;
            let token = String::from_utf8(token).ok()?;
            let facts = crate::project_fs::ProjectFs::open(&folder)
                .ok()?
                .git_facts()
                .ok()?;
            Some(crate::backup::own_private(
                &crate::github::Ureq::default(),
                &token,
                account.id,
                &facts.remotes,
            ))
        })();
        *out.lock().unwrap_or_else(|e| e.into_inner()) = Some(found.unwrap_or_default());
    });
    BackupDialog {
        choices,
        selected: None,
    }
}

/// Text for the user about a wrong address in the form.
pub fn permission_error(error: &PermissionError) -> String {
    match error {
        PermissionError::Domain(DomainError::Address { suggestion }) => tr_args(
            "detail-domain-address",
            &[("domain", suggestion.as_str().into())],
        ),
        PermissionError::Domain(DomainError::IpAddress) => tr("detail-domain-ip"),
        PermissionError::Domain(DomainError::Invalid) => tr("detail-domain-invalid"),
        PermissionError::WildcardProtocol => tr("detail-wildcard-protocol"),
        PermissionError::Port => tr("detail-port-invalid"),
    }
}

fn reason_text(reason: Reason) -> String {
    match reason {
        Reason::NotAllowed => tr("reason-not-allowed"),
        Reason::ProtocolNotAllowed => tr("reason-protocol-not-allowed"),
        Reason::LocalNetwork => tr("reason-local-network"),
        Reason::ThisComputer => tr("reason-this-computer"),
        Reason::AddressWithoutName => tr("reason-address-without-name"),
    }
}

impl ProjectDetail {
    pub fn new(folder: PathBuf, projects: PathBuf, state: PathBuf) -> Self {
        Self {
            folder,
            focus_back: true,
            text_focused: false,
            details: false,
            remote_open: false,
            instructions_copied: false,
            projects,
            state,
            read: None,
            domain: String::new(),
            protocol: Protocol::Https,
            port: "443".to_owned(),
            error: None,
            secrets: ProjectSecrets::open(),
            secret_name: String::new(),
            secret_value: String::new(),
            secret_error: None,
            secret_pending: None,
            secret_deleting: None,
            secret_focus_value: false,
            remote_form: None,
            remote_testing: Default::default(),
            confirming: None,
            repairing: false,
            delete_profile: false,
            profile_choice: None,
            backup_dialog: None,
            withheld_view: None,
            restore_ticked: Default::default(),
            git_asked: None,
            git_confirm: None,
            git_targets_open: false,
            asked: None,
            template_card: Default::default(),
        }
    }

    fn refresh(&mut self) -> &Read {
        if self.read.as_ref().is_none_or(|r| r.at.is_old(REFRESH)) {
            let file = ProjectsFile::open(self.projects.clone());
            let state = State::load(&self.state).ok();
            let project = state
                .as_ref()
                .and_then(|s| s.project(&self.folder).cloned());
            let now = project_access::now();
            let grants = match (&state, &project) {
                (Some(s), Some(p)) => project_access::grant_rows(&s.project_grants, now)
                    .into_iter()
                    .filter(|g| g.project_id == p.project_id)
                    .collect(),
                _ => Vec::new(),
            };
            let home_size = project
                .as_ref()
                .and_then(|p| Some((p.home_size?, p.home_size_measured_at?)));
            let secret_names = match (&self.secrets, &project) {
                (None, _) => Err(crate::project_secrets::unavailable()),
                (Some(_), None) => Ok(Vec::new()),
                (Some(s), Some(p)) => s
                    .names(&p.project_id)
                    .map_err(|e| tr_args("secrets-read-failed", &[("reason", e.into())])),
            };
            let remote_servers = crate::remote_service::Remote {
                projects: self.projects.clone(),
                state: self.state.clone(),
                secrets: self.secrets.clone(),
                progress: Default::default(),
            }
            .list(&self.folder);
            let loaded = State::load(&self.state).unwrap_or_default();
            let github_connected = loaded.github_account.is_some();
            let maybe_unpushed = project
                .as_ref()
                .and_then(|p| p.backup.as_ref())
                .filter(|b| b.enabled)
                .and_then(|b| b.last_pushed_at)
                .is_some_and(|at| changed_since(&self.folder, at));
            let restore_offer = self
                .folder
                .file_name()
                .and_then(|n| loaded.restore_offers.get(&*n.to_string_lossy()).cloned());
            self.read = Some(Read {
                profiles: loaded.browser_profiles.clone(),
                restore_offer,
                github_connected,
                maybe_unpushed,
                at: Reading::now(),
                secret_names,
                remote_servers,
                config: file.get(&self.folder),
                file_error: file.error().map(str::to_owned),
                state: project,
                grants,
                has_git: self.folder.join(".git").exists(),
                home_size,
            });
        }
        self.read.as_ref().expect("read above")
    }

    /// Opens at the section of remote servers, e.g. from a request.
    pub fn open_remote(&mut self) {
        self.remote_open = true;
    }

    /// Draws the detail; returns what the user asked for.
    pub fn show(&mut self, ui: &mut egui::Ui, backend: &dyn Backend) -> Vec<Action> {
        // Not everything the core does after a click is in the files that are
        // watched, e.g. secrets in the keychain.
        if self.asked.is_some_and(|at| at.elapsed() < SETTLE) {
            ui.ctx().request_repaint_after(REFRESH);
        }
        let mut actions = Vec::new();
        // Read before the button, which would move the focus on an arrow.
        // Esc or Alt+← returns to the list unless a text field or a dialog
        // takes the key.
        // Read before the button, which would move the focus on an arrow.
        // Esc or Alt+← returns to the list unless a dialog is open; Esc not
        // while a text field had the focus (egui drops it on Esc first).
        let ctx = ui.ctx().clone();
        let text_focused = std::mem::replace(
            &mut self.text_focused,
            ctx.memory(|m| m.focused())
                .is_some_and(|id| egui::text_edit::TextEditState::load(&ctx, id).is_some()),
        );
        let key_back = ctx.memory(|m| m.allows_interaction(ui.layer_id()))
            && ui.input_mut(|i| {
                (!text_focused && i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
                    || i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowLeft)
            });
        let back = ui.button(tr("detail-back"));
        if std::mem::take(&mut self.focus_back) {
            back.request_focus();
        }
        if back.clicked() || key_back {
            actions.push(Action::Back);
        }
        let name = self
            .folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        let name = name.into_owned();
        ui.heading(&name);
        let snapshot = backend.activity();
        let lines = crate::activity::lines(
            &snapshot,
            &self.folder,
            project_access::now(),
            backend.work_stopped(),
        );
        ui.weak(lines.join(" · "));
        if snapshot.broken_projects.contains(&self.folder) {
            ui.colored_label(ui.visuals().error_fg_color, tr("project-broken"));
            if ui
                .add_enabled(
                    !backend.work_stopped(),
                    egui::Button::new(tr("diag-repair")),
                )
                .clicked()
            {
                self.repairing = true;
                self.confirming = Some(false);
            }
        }
        self.refresh();
        let read = self.read.take().expect("refreshed");
        if let Some(e) = &read.file_error {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr_args("detail-file-invalid", &[("reason", e.as_str().into())]),
            );
        }
        if !read.has_git {
            ui.colored_label(ui.visuals().warn_fg_color, tr("detail-no-git"));
            if ui.button(tr("detail-init-git")).clicked() {
                actions.push(Action::InitGit);
            }
            ui.separator();
        }
        // The last measured value, or none yet (`sandbox/R13`).
        match read.home_size {
            Some((size, at)) => {
                ui.label(tr_args(
                    "detail-home-size",
                    &[
                        ("size", crate::linux_sizes::text(size).into()),
                        (
                            "when",
                            project_access::ago(at, project_access::now()).into(),
                        ),
                    ],
                ));
            }
            None => {
                ui.label(tr("detail-home-size-none"));
            }
        }
        // Each part is a card (spec ui.md §Dialogy a vzhled).
        let card = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                add(ui);
            });
            ui.add_space(6.0);
        };
        // Both modes; nothing follows from copying it (`mcp/R23`).
        card(ui, &mut |ui| {
            ui.heading(tr("instructions-title"));
            let text = crate::agent_setup::instructions_text(&name);
            ui.horizontal_wrapped(|ui| {
                ui.label(&text);
                if ui.button(tr("agent-setup-copy")).clicked() {
                    ui.ctx().copy_text(text.clone());
                    self.instructions_copied = true;
                }
                if self.instructions_copied {
                    ui.label(format!("✔ {}", tr("agent-setup-copied")));
                }
            });
        });
        if let Some(offer) = &read.restore_offer {
            card(ui, &mut |ui| self.restore_card(ui, offer, &mut actions));
        }
        if let Some(link) = read.state.as_ref().and_then(|p| p.template.as_ref()) {
            let requests = backend.template_requests();
            card(ui, &mut |ui| {
                let mut choices = Vec::new();
                self.template_card
                    .show(ui, &self.folder, link, &requests, &mut choices);
                actions.extend(choices.into_iter().map(Action::Template));
            });
        }
        card(ui, &mut |ui| self.published(ui, backend, &mut actions));
        card(ui, &mut |ui| {
            let advanced = self.details;
            self.exceptions(ui, &read, advanced, &mut actions);
            ui.separator();
            sets(ui, &read.config, &mut actions);
            ui.separator();
            ui.toggle_value(&mut self.details, tr("details"));
            if advanced {
                blocked(ui, &read, &mut actions);
            }
            ui.separator();
            egui::CollapsingHeader::new(tr("detail-default-list")).show(ui, |ui| {
                for host in domains::DEFAULT_DOMAINS {
                    ui.label(host);
                }
            });
            if ui.button(tr("detail-open-file")).clicked() {
                actions.push(Action::OpenFile(self.projects.clone()));
            }
        });
        card(ui, &mut |ui| {
            self.remote_card(ui, &read, backend, &mut actions)
        });
        // Not before git is there: the answer would be an error, shown until
        // the next question.
        if read.has_git
            && self
                .git_asked
                .is_none_or(|at| at.elapsed() > Duration::from_secs(15))
        {
            self.git_asked = Some(Instant::now());
            backend.git_view(self.folder.clone(), None);
        }
        card(ui, &mut |ui| {
            self.changes_card(ui, &read, &name, &mut actions)
        });
        let secret_failures = backend.secret_failures();
        card(ui, &mut |ui| {
            self.secrets_card(ui, &read, &secret_failures, &mut actions);
        });
        card(ui, &mut |ui| {
            self.backup_card(ui, &read, &name, &mut actions)
        });
        card(ui, &mut |ui| {
            ui.heading(tr("detail-grants"));
            if read.grants.is_empty() {
                ui.label(tr("detail-grants-empty"));
            }
            let now = project_access::now();
            for grant in &read.grants {
                if grant_row(ui, grant, &name, now) {
                    actions.push(Action::RevokeGrants(
                        grant.project_id.clone(),
                        grant.agent.clone(),
                    ));
                }
            }
        });
        #[cfg(feature = "mcp")]
        card(ui, &mut |ui| {
            crate::profiles_ui::detail_card(
                ui,
                backend,
                &self.folder,
                read.state.as_ref().map(|p| p.project_id.as_str()),
                &read.profiles,
                &mut self.profile_choice,
            );
        });
        // `projects/R19`: the result stays in the detail.
        let closing = backend.project_closing(&self.folder);
        ui.horizontal(|ui| {
            let running = matches!(closing, Some(None));
            if ui
                .add_enabled(!running, egui::Button::new(tr("close-project")))
                .clicked()
            {
                actions.push(Action::CloseProject);
            }
            if running {
                ui.spinner();
                ui.label(tr("close-project-running"));
            }
        });
        match &closing {
            Some(Some(Ok(text))) => {
                ui.label(text);
            }
            Some(Some(Err(e))) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    tr_args("close-project-failed", &[("reason", e.as_str().into())]),
                );
            }
            _ => {}
        }
        ui.horizontal(|ui| {
            if ui
                .add(crate::style::danger_button(ui, &tr("delete-project")))
                .clicked()
            {
                self.confirming = Some(true);
            }
            if ui
                .add(crate::style::danger_button(ui, &tr("reset-env")))
                .clicked()
            {
                self.repairing = false;
                self.confirming = Some(false);
            }
        });
        if let Some(delete) = self.confirming {
            let (title, text, confirm) = if delete {
                (
                    tr_args("delete-project-title", &[("name", name.as_str().into())]),
                    tr("delete-project-text"),
                    tr("delete-project-confirm"),
                )
            } else if self.repairing {
                (
                    tr_args("repair-project-title", &[("name", name.as_str().into())]),
                    tr("repair-project-text"),
                    tr("diag-repair"),
                )
            } else {
                (
                    tr_args("reset-env-title", &[("name", name.as_str().into())]),
                    tr("reset-env-text"),
                    tr("reset-env-confirm"),
                )
            };
            // `projects/R8`: deleting warns about changes not on GitHub.
            let unpushed = read.unpushed(project_access::now()).filter(|_| delete);
            let warning = unpushed.map(|sure| {
                if sure {
                    tr("delete-project-unpushed")
                } else {
                    tr("delete-project-maybe-unpushed")
                }
            });
            let buttons = [crate::app::Action {
                text: confirm,
                danger: true,
            }];
            let attached = read.state.as_ref().and_then(|p| {
                crate::browser_profiles::of_project(&read.profiles, &p.project_id).cloned()
            });
            let delete_profile = &mut self.delete_profile;
            let choice =
                crate::app::confirm_dialog(ui.ctx(), "project-op", &title, &buttons, |ui| {
                    ui.label(text);
                    if let Some(warning) = warning {
                        ui.colored_label(ui.visuals().warn_fg_color, warning);
                    }
                    if delete && let Some(p) = &attached {
                        ui.label(tr_args(
                            "delete-project-profile-stays",
                            &[("name", p.name.as_str().into())],
                        ));
                        ui.checkbox(
                            delete_profile,
                            tr_args(
                                "delete-project-profile",
                                &[("name", p.name.as_str().into())],
                            ),
                        );
                    }
                });
            if choice == Some(crate::app::Choice::Action(0)) {
                actions.push(Action::ProjectOp {
                    delete,
                    delete_profile: delete && attached.is_some() && self.delete_profile,
                });
            }
            if choice.is_some() {
                self.confirming = None;
                self.delete_profile = false;
            }
        }
        self.read = Some(read);
        if actions.iter().any(|a| {
            matches!(
                a,
                Action::Change(_)
                    | Action::RevokeGrants(..)
                    | Action::Secret(_)
                    | Action::InitGit
                    | Action::Backup { .. }
                    | Action::AddWithheld { .. }
                    | Action::ConfirmRestored(_)
                    | Action::Git(_)
                    | Action::Remote(_)
            )
        }) {
            // Read again while the core carries it out.
            self.asked = Some(Instant::now());
            ui.ctx().request_repaint_after(REFRESH);
        }
        actions
    }

    /// Změny a verze (`github/R15`, `github/R16`, vis/projects/detail/03).
    fn changes_card(
        &mut self,
        ui: &mut egui::Ui,
        read: &Read,
        name: &str,
        actions: &mut Vec<Action>,
    ) {
        use crate::git_changes::Op;
        ui.heading(tr("changes-title"));
        if !read.has_git {
            ui.label(tr("changes-no-git"));
            if ui.button(tr("changes-init-git")).clicked() {
                actions.push(Action::InitGit);
            }
            return;
        }
        let view = read.state.as_ref().and_then(|p| p.git_view.as_ref());
        let Some(view) = view else {
            ui.label(tr("changes-unknown"));
            return;
        };
        let now = project_access::now();
        if now.saturating_sub(view.at) > 60 {
            ui.weak(tr_args(
                "changes-stale",
                &[("when", project_access::ago(view.at, now).into())],
            ));
        }
        if let Some(e) = &view.error {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr_args("changes-error", &[("reason", e.as_str().into())]),
            );
        }
        let Some(o) = &view.overview else {
            return;
        };
        if let Some(unusual) = &o.status.unusual {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                tr_args("changes-unusual", &[("reason", unusual.as_str().into())]),
            );
        }
        ui.strong(tr("changes-current"));
        match &o.status.current_change {
            Some(c) => {
                ui.label(tr_args(
                    "changes-current-line",
                    &[
                        ("name", c.name.as_str().into()),
                        ("date", czech_date(&c.date).into()),
                        ("states", c.saved_states.into()),
                    ],
                ));
                if !view.conflict.is_empty() {
                    ui.colored_label(ui.visuals().error_fg_color, tr("changes-conflict"));
                    for f in &view.conflict {
                        ui.monospace(f);
                    }
                }
                ui.horizontal_wrapped(|ui| {
                    if view.conflict.is_empty() {
                        if ui.button(tr("changes-accept")).clicked() {
                            actions.push(Action::Git(Op::Accept));
                        }
                    } else if ui.button(tr("backup-copy-message")).clicked() {
                        ui.ctx().copy_text(tr_args(
                            "changes-conflict-message",
                            &[("name", name.into()), ("change", c.name.as_str().into())],
                        ));
                    }
                    if ui.button(tr("changes-postpone")).clicked() {
                        actions.push(Action::Git(Op::Postpone));
                    }
                    if ui
                        .add(crate::style::danger_button(ui, &tr("changes-discard")))
                        .clicked()
                    {
                        self.git_confirm = Some(Op::Discard(c.branch.clone()));
                    }
                });
            }
            None => {
                ui.label(tr("changes-none"));
            }
        }
        if !o.status.postponed_changes.is_empty() {
            ui.strong(tr("changes-postponed"));
            for c in &o.status.postponed_changes {
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr_args(
                        "changes-postponed-line",
                        &[
                            ("name", c.name.as_str().into()),
                            ("date", czech_date(&c.date).into()),
                        ],
                    ));
                    if ui.button(tr("changes-resume")).clicked() {
                        actions.push(Action::Git(Op::Resume(c.branch.clone())));
                    }
                    if ui
                        .add(crate::style::danger_button(ui, &tr("changes-discard")))
                        .clicked()
                    {
                        self.git_confirm = Some(Op::Discard(c.branch.clone()));
                    }
                });
            }
        }
        ui.strong(tr("changes-versions"));
        if o.versions.is_empty() {
            ui.label(tr("changes-no-versions"));
        }
        for (tag, date) in &o.versions {
            ui.label(tr_args(
                "changes-version-line",
                &[
                    ("number", tag.trim_start_matches('v').into()),
                    ("date", czech_date(date).into()),
                ],
            ));
        }
        if o.status.accepted_since_version {
            ui.colored_label(ui.visuals().warn_fg_color, tr("changes-unversioned"));
            if ui.button(tr("changes-create-version")).clicked() {
                actions.push(Action::Git(Op::CreateVersion));
            }
        }
        ui.strong(tr("changes-files"));
        if ui.button(tr("changes-restore")).clicked() {
            self.git_targets_open = !self.git_targets_open;
        }
        ui.weak(tr("changes-restore-hint"));
        if self.git_targets_open {
            use crate::git_changes::TargetKind;
            for t in &o.targets {
                let kind = match t.kind {
                    TargetKind::SavedState => tr("changes-kind-saved"),
                    TargetKind::Accepted => tr("changes-kind-accepted"),
                    TargetKind::Version => tr("changes-kind-version"),
                };
                let label = format!("{kind} · {} · {}", czech_date(&t.date), t.title);
                if ui.button(label).clicked() {
                    self.git_confirm = Some(Op::Restore(t.reference.clone()));
                }
            }
        }
        if let Some(op) = self.git_confirm.clone() {
            let (title, text) = match &op {
                Op::Discard(_) => (tr("changes-discard-title"), tr("changes-discard-text")),
                _ => (tr("changes-restore-title"), tr("changes-restore-text")),
            };
            let buttons = [crate::app::Action {
                text: tr("changes-confirm"),
                danger: matches!(op, Op::Discard(_)),
            }];
            let choice =
                crate::app::confirm_dialog(ui.ctx(), "git-confirm", &title, &buttons, |ui| {
                    ui.label(text);
                });
            match choice {
                Some(crate::app::Choice::Action(0)) => {
                    actions.push(Action::Git(op));
                    self.git_confirm = None;
                    self.git_targets_open = false;
                }
                Some(_) => self.git_confirm = None,
                None => {}
            }
        }
    }

    /// Povolení ze zálohy: nothing applies until confirmed, all at once or
    /// the ticked ones (`backup/R5` point 3, vis/backup/obnova/03 state 4).
    fn restore_card(
        &mut self,
        ui: &mut egui::Ui,
        offer: &ProjectConfig,
        actions: &mut Vec<Action>,
    ) {
        ui.heading(tr("restore-offer-title"));
        ui.label(tr("restore-offer-text"));
        let ticked = &mut self.restore_ticked;
        let mut tick = |ui: &mut egui::Ui, key: String, label: String| {
            let mut on = ticked.contains(&key);
            if ui.checkbox(&mut on, label).changed() {
                if on {
                    ticked.insert(key);
                } else {
                    ticked.remove(&key);
                }
            }
        };
        if !offer.allowed_domains.is_empty() || !offer.allowed_sets.is_empty() {
            ui.strong(tr("restore-offer-domains"));
            for d in &offer.allowed_domains {
                tick(ui, format!("d:{d}"), d.to_string());
            }
            for set in &offer.allowed_sets {
                let label = tr_args("restore-offer-set", &[("set", set.id().into())]);
                tick(ui, format!("s:{}", set.id()), label);
            }
        }
        if !offer.remote_servers.is_empty() {
            ui.strong(tr("restore-offer-servers"));
            for server in &offer.remote_servers {
                let label = format!("{} ({})", server.name, server.host);
                tick(ui, format!("r:{}", server.server_id), label);
            }
        }
        let ticked = &mut self.restore_ticked;
        let picked = ProjectConfig {
            allowed_domains: offer
                .allowed_domains
                .iter()
                .filter(|d| ticked.contains(&format!("d:{d}")))
                .cloned()
                .collect(),
            allowed_sets: offer
                .allowed_sets
                .iter()
                .filter(|s| ticked.contains(&format!("s:{}", s.id())))
                .cloned()
                .collect(),
            remote_servers: offer
                .remote_servers
                .iter()
                .filter(|s| ticked.contains(&format!("r:{}", s.server_id)))
                .cloned()
                .collect(),
        };
        let any = !(picked.allowed_domains.is_empty()
            && picked.allowed_sets.is_empty()
            && picked.remote_servers.is_empty());
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("restore-offer-all")).clicked() {
                actions.push(Action::ConfirmRestored(offer.clone()));
                ticked.clear();
            }
            if ui
                .add_enabled(any, egui::Button::new(tr("restore-offer-picked")))
                .clicked()
            {
                actions.push(Action::ConfirmRestored(picked));
                ticked.clear();
            }
        });
    }

    /// Opens the confirmation of Zapnout zálohu, for a request of an agent.
    pub fn ask_backup(&mut self) {
        self.backup_dialog = Some(open_backup_dialog(&self.folder));
    }

    /// Záloha na GitHub (`github/R3`, `github/R5`, `github/R9`, `github/R10`).
    fn backup_card(
        &mut self,
        ui: &mut egui::Ui,
        read: &Read,
        name: &str,
        actions: &mut Vec<Action>,
    ) {
        ui.heading(tr("backup-title"));
        let backup = read.state.as_ref().and_then(|p| p.backup.as_ref());
        let now = project_access::now();
        let unpushed = read.unpushed(now);
        match backup {
            Some(b) if b.enabled => {
                ui.horizontal_wrapped(|ui| {
                    match b.last_pushed_at {
                        Some(at) => ui.label(tr_args(
                            "backup-last",
                            &[("when", project_access::ago(at, now).into())],
                        )),
                        None => ui.label(tr("backup-never")),
                    };
                    if ui.button(tr("backup-turn-off")).clicked() {
                        actions.push(Action::Backup {
                            on: false,
                            existing: None,
                        });
                    }
                });
                ui.weak(tr_args(
                    "backup-repository",
                    &[("repository", b.repository.as_str().into())],
                ));
                if !read.github_connected {
                    ui.colored_label(ui.visuals().warn_fg_color, tr("backup-not-connected"));
                } else if let Some(sure) = unpushed {
                    ui.label(if sure {
                        tr("backup-unpushed-sure")
                    } else {
                        tr("backup-unpushed")
                    });
                    if ui.button(tr("backup-copy-message")).clicked() {
                        ui.ctx()
                            .copy_text(tr_args("backup-agent-message", &[("name", name.into())]));
                    }
                }
            }
            other => {
                if let Some(b) = other {
                    ui.label(tr_args(
                        "backup-off",
                        &[("repository", b.repository.as_str().into())],
                    ));
                }
                if !read.github_connected {
                    ui.label(tr("backup-connect-first"));
                }
                let button = ui.add_enabled(
                    read.github_connected,
                    egui::Button::new(tr("backup-turn-on")),
                );
                if button.clicked() {
                    if read.has_git || other.is_some() {
                        self.backup_dialog = Some(open_backup_dialog(&self.folder));
                    } else {
                        actions.push(Action::Backup {
                            on: true,
                            existing: None,
                        });
                    }
                }
            }
        }
        let withheld = read.state.as_ref().map(|p| &p.withheld_files);
        if let Some(files) = withheld.filter(|f| !f.is_empty()) {
            ui.separator();
            ui.label(tr("withheld-intro"));
            for (path, sha) in files {
                ui.horizontal_wrapped(|ui| {
                    ui.monospace(path);
                    if ui.button(tr("withheld-show")).clicked() {
                        self.withheld_view = Some(open_withheld(&self.folder, path, sha));
                    }
                });
            }
        }
        if let Some(view) = &self.withheld_view {
            let content = view
                .content
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            let buttons = [crate::app::Action {
                text: tr("withheld-add"),
                danger: true,
            }];
            let title = tr_args("withheld-title", &[("path", view.path.as_str().into())]);
            let choice = crate::app::confirm_dialog(ui.ctx(), "withheld", &title, &buttons, |ui| {
                ui.label(tr("withheld-warning"));
                match &content {
                    None => {
                        crate::app::busy(ui);
                    }
                    Some(Err(e)) => {
                        ui.colored_label(
                            ui.visuals().error_fg_color,
                            tr_args("withheld-read-failed", &[("reason", e.as_str().into())]),
                        );
                    }
                    Some(Ok(bytes)) => match std::str::from_utf8(bytes) {
                        Ok(text) => {
                            crate::app::scroll_area(ui.ctx())
                                .max_height(320.0)
                                .show(ui, |ui| {
                                    let mut shown = text;
                                    ui.add(
                                        egui::TextEdit::multiline(&mut shown)
                                            .code_editor()
                                            .desired_width(f32::INFINITY),
                                    );
                                });
                        }
                        Err(_) => {
                            ui.label(tr_args(
                                "withheld-binary",
                                &[("size", (bytes.len() as u64).into())],
                            ));
                        }
                    },
                }
            });
            match choice {
                Some(crate::app::Choice::Action(0)) if matches!(content, Some(Ok(_))) => {
                    actions.push(Action::AddWithheld {
                        path: view.path.clone(),
                        sha: view.sha.clone(),
                    });
                    self.withheld_view = None;
                }
                Some(crate::app::Choice::Action(_)) => {}
                Some(_) => self.withheld_view = None,
                None => {}
            }
        }
        if let Some(dialog) = &mut self.backup_dialog {
            let choices = dialog
                .choices
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            let buttons = [crate::app::Action {
                text: tr("backup-turn-on"),
                danger: false,
            }];
            let title = tr_args("backup-confirm-title", &[("name", name.into())]);
            let choice =
                crate::app::confirm_dialog(ui.ctx(), "backup-own-git", &title, &buttons, |ui| {
                    ui.label(tr("backup-confirm-text"));
                    match &choices {
                        None => {
                            ui.horizontal(|ui| {
                                crate::app::busy(ui);
                                ui.label(tr("backup-reading"));
                            });
                        }
                        Some(list) if !list.is_empty() => {
                            ui.label(tr("backup-where"));
                            ui.radio_value(&mut dialog.selected, None, tr("backup-new-repository"));
                            for full_name in list {
                                ui.radio_value(
                                    &mut dialog.selected,
                                    Some(full_name.clone()),
                                    full_name.as_str(),
                                );
                            }
                        }
                        Some(_) => {
                            ui.label(tr("backup-new-only"));
                        }
                    }
                });
            match choice {
                Some(crate::app::Choice::Action(0)) => {
                    actions.push(Action::Backup {
                        on: true,
                        existing: dialog.selected.clone(),
                    });
                    self.backup_dialog = None;
                }
                Some(_) => self.backup_dialog = None,
                None => {}
            }
        }
    }

    /// Servers with their state, Vyzkoušet připojení and a form
    /// (spec features/remote/files.md).
    fn remote_card(
        &mut self,
        ui: &mut egui::Ui,
        read: &Read,
        backend: &dyn Backend,
        actions: &mut Vec<Action>,
    ) {
        use crate::remote_service::RemoteChange;
        // A row with the count; the section opens by a click (`ui/R12`).
        // A request of the agent is seen in the row at once.
        ui.horizontal_wrapped(|ui| {
            let row = tr_args("remote-row", &[("count", read.remote_servers.len().into())]);
            ui.toggle_value(&mut self.remote_open, egui::RichText::new(row).heading());
            if read.remote_servers.iter().any(|l| !l.confirmed) {
                ui.colored_label(ui.visuals().warn_fg_color, tr("remote-row-waiting"));
            }
        });
        if !self.remote_open && self.remote_form.is_none() {
            return;
        }
        if read.remote_servers.is_empty() {
            ui.label(tr("remote-empty"));
        }
        let tests = backend.remote_tests();
        for listed in &read.remote_servers {
            let s = &listed.server;
            ui.horizontal_wrapped(|ui| {
                ui.strong(&s.name);
                ui.label(
                    format!(
                        "{:?} {}@{}:{}{}",
                        s.protocol,
                        s.username,
                        s.host,
                        s.port(),
                        s.remote_dir
                    )
                    .to_lowercase(),
                );
                if listed.confirmed {
                    ui.label(tr("remote-confirmed"));
                } else {
                    ui.colored_label(ui.visuals().warn_fg_color, tr("remote-waiting"));
                }
                if !listed.has_secret {
                    ui.colored_label(ui.visuals().warn_fg_color, tr("remote-no-secret"));
                }
            });
            ui.horizontal(|ui| {
                if ui
                    .add(crate::style::danger_button(ui, &tr("remote-delete")))
                    .clicked()
                {
                    actions.push(Action::Remote(RemoteChange::Delete {
                        server_id: s.server_id.clone(),
                    }));
                }
                ui.add_space(crate::style::DANGER_GAP);
                if ui.button(tr("remote-edit")).clicked() {
                    self.remote_form = Some(RemoteForm::new(Some(s.clone())));
                }
                if ui.button(tr("remote-test")).clicked() {
                    self.remote_testing.insert(s.server_id.clone());
                    actions.push(Action::Remote(RemoteChange::Test {
                        server_id: s.server_id.clone(),
                    }));
                }
            });
            match tests.iter().find(|t| t.server_id == s.server_id) {
                Some(result) => {
                    self.remote_testing.remove(&s.server_id);
                    match (&result.error, &result.advice) {
                        (None, _) => {
                            ui.label(tr("remote-test-ok"));
                        }
                        (Some(error), advice) => {
                            if let Some(advice) = advice {
                                ui.colored_label(ui.visuals().error_fg_color, advice);
                            }
                            ui.weak(error);
                            if let Some(fingerprint) = &result.fingerprint
                                && ui
                                    .button(tr_args(
                                        "remote-trust",
                                        &[("fingerprint", fingerprint.as_str().into())],
                                    ))
                                    .clicked()
                            {
                                actions.push(Action::Remote(RemoteChange::TrustHostKey {
                                    server_id: s.server_id.clone(),
                                    fingerprint: fingerprint.clone(),
                                }));
                            }
                        }
                    }
                }
                None if self.remote_testing.contains(&s.server_id) => {
                    ui.horizontal(|ui| {
                        crate::app::busy(ui);
                        ui.label(tr("remote-testing"));
                    });
                }
                None => {}
            }
            ui.separator();
        }
        if self.remote_form.is_none() && ui.button(tr("remote-add")).clicked() {
            self.remote_form = Some(RemoteForm::new(None));
        }
        let Some(form) = &mut self.remote_form else {
            return;
        };
        let mut close = false;
        let just_opened = std::mem::take(&mut form.just_opened);
        // The error goes into the cell of its field: rows of the grid
        // never change with errors (U-17).
        let field_error =
            |ui: &mut egui::Ui, errors: &std::collections::BTreeMap<Field, String>, f| {
                if let Some(e) = errors.get(&f) {
                    let text = egui::RichText::new(e).color(ui.visuals().error_fg_color);
                    ui.add(egui::Label::new(text).wrap());
                }
            };
        egui::Grid::new("remote-form")
            .num_columns(2)
            .show(ui, |ui| {
                use crate::remote::{Access, Auth, Protocol};
                let errors = form.field_errors.clone();
                ui.label(tr("remote-name"));
                ui.vertical(|ui| {
                    let name = ui.text_edit_singleline(&mut form.server.name);
                    if just_opened {
                        name.request_focus();
                    }
                    field_error(ui, &errors, Field::Name);
                });
                ui.end_row();
                ui.label(tr("remote-protocol"));
                ui.horizontal(|ui| {
                    ui.radio_value(&mut form.server.protocol, Protocol::Sftp, "SFTP");
                    ui.radio_value(&mut form.server.protocol, Protocol::Ftps, "FTPS");
                });
                ui.end_row();
                ui.label(tr("remote-host"));
                ui.vertical(|ui| {
                    ui.text_edit_singleline(&mut form.server.host);
                    field_error(ui, &errors, Field::Host);
                });
                ui.end_row();
                ui.label(tr("remote-port"));
                ui.vertical(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut form.port)
                            .hint_text(form.server.port().to_string())
                            .desired_width(80.0),
                    );
                    field_error(ui, &errors, Field::Port);
                });
                ui.end_row();
                ui.label(tr("remote-user"));
                ui.vertical(|ui| {
                    ui.text_edit_singleline(&mut form.server.username);
                    field_error(ui, &errors, Field::User);
                });
                ui.end_row();
                if form.server.protocol == Protocol::Sftp {
                    ui.label(tr("remote-auth"));
                    ui.horizontal(|ui| {
                        ui.radio_value(
                            &mut form.server.auth,
                            Auth::Password,
                            tr("remote-auth-password"),
                        );
                        ui.radio_value(&mut form.server.auth, Auth::Key, tr("remote-auth-key"));
                    });
                    ui.end_row();
                } else {
                    form.server.auth = Auth::Password;
                }
                if form.server.auth == Auth::Password {
                    ui.label(tr("remote-password"));
                    ui.add(egui::TextEdit::singleline(&mut form.secret).password(true));
                    ui.end_row();
                } else {
                    // Vytvořit klíč and its public part right under Klíč.
                    ui.label("");
                    ui.vertical(|ui| {
                        if ui.button(tr("remote-new-key")).clicked() {
                            match crate::remote_client::new_key() {
                                Ok((private, public)) => {
                                    form.secret = private;
                                    form.public_key = Some(public);
                                }
                                Err(e) => form.error = Some(e),
                            }
                        }
                        if let Some(public) = &form.public_key {
                            ui.label(tr("remote-public-key"));
                            ui.add(
                                egui::Label::new(egui::RichText::new(public).monospace()).wrap(),
                            );
                            if ui.button(tr("remote-copy")).clicked() {
                                ui.ctx().copy_text(public.clone());
                            }
                        }
                    });
                    ui.end_row();
                }
                ui.label(tr("remote-dir"));
                ui.vertical(|ui| {
                    ui.text_edit_singleline(&mut form.server.remote_dir);
                    ui.weak(tr("remote-dir-hint"));
                    field_error(ui, &errors, Field::Dir);
                });
                ui.end_row();
                ui.label(tr("remote-permission"));
                ui.vertical(|ui| {
                    ui.radio_value(
                        &mut form.server.permission,
                        Access::Read,
                        tr("remote-perm-read"),
                    );
                    ui.radio_value(
                        &mut form.server.permission,
                        Access::ReadWrite,
                        tr("remote-perm-write"),
                    );
                });
                ui.end_row();
            });
        if form.server.permission >= crate::remote::Access::ReadWrite {
            ui.colored_label(ui.visuals().warn_fg_color, tr("remote-write-warning"));
        }
        if !form.server.server_id.is_empty() && form.server.auth == crate::remote::Auth::Password {
            ui.weak(tr("remote-password-keep"));
        }
        if form.server.protocol == crate::remote::Protocol::Sftp {
            // The window shows the fingerprint at the first connection;
            // typing it in is the advanced way (spec remote/R4).
            ui.weak(tr("remote-host-keys-later"));
            egui::CollapsingHeader::new(tr("remote-host-keys"))
                .default_open(!form.host_keys.trim().is_empty())
                .show(ui, |ui| {
                    ui.add(egui::TextEdit::multiline(&mut form.host_keys).desired_rows(2));
                    if let Some(e) = form.field_errors.get(&Field::HostKeys) {
                        ui.colored_label(ui.visuals().error_fg_color, e);
                    }
                });
        }
        if let Some(e) = &form.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        let buttons = ui.horizontal(|ui| {
            if ui.button(tr("remote-save")).clicked() {
                form.field_errors = form.check_fields();
                if form.field_errors.is_empty() {
                    match form.finished() {
                        Ok(server) => {
                            let secret =
                                (!form.secret.is_empty()).then(|| Hidden(form.secret.clone()));
                            actions.push(Action::Remote(RemoteChange::Save { server, secret }));
                            close = true;
                        }
                        Err(e) => form.error = Some(e),
                    }
                }
            }
            if ui.button(tr("remote-cancel")).clicked() {
                close = true;
            }
            // A saved server can be tried from its form too (`remote/R6`);
            // the result shows in the list above.
            if !form.server.server_id.is_empty() && ui.button(tr("remote-test")).clicked() {
                self.remote_testing.insert(form.server.server_id.clone());
                actions.push(Action::Remote(RemoteChange::Test {
                    server_id: form.server.server_id.clone(),
                }));
            }
        });
        if just_opened {
            buttons.response.scroll_to_me(Some(egui::Align::BOTTOM));
        }
        if close {
            self.remote_form = None;
        }
    }

    /// Names with Nahradit and Smazat, and a form; values are never shown
    /// (`projects/R9`, `projects/R11`).
    fn secrets_card(
        &mut self,
        ui: &mut egui::Ui,
        read: &Read,
        failures: &[crate::project_secrets::SecretFailed],
        actions: &mut Vec<Action>,
    ) {
        ui.heading(tr("detail-secrets"));
        ui.colored_label(ui.visuals().warn_fg_color, tr("detail-secrets-warning"));
        let names = match &read.secret_names {
            Ok(names) => names,
            Err(e) => {
                ui.colored_label(ui.visuals().error_fg_color, e);
                return;
            }
        };
        ui.label(tr("detail-secrets-hint"));
        // The core could not save or delete it: no endless Ukládám…, the
        // reason and the code at the form (U-82).
        if let Some((name, _)) = &self.secret_pending
            && let Some(failed) = failures
                .iter()
                .find(|f| f.folder == self.folder && &f.name == name)
        {
            self.secret_error = Some(tr_args(
                "secret-save-failed",
                &[
                    ("name", failed.name.as_str().into()),
                    ("reason", failed.error.as_str().into()),
                    ("code", "app/change_secret".into()),
                ],
            ));
            self.secret_pending = None;
        }
        let saving = matches!(&self.secret_pending, Some((name, true)) if !names.contains(name));
        if names.is_empty() && !saving {
            ui.label(tr("detail-secrets-empty"));
        }
        // What was just sent to the core shows at once (U-10).
        if let Some((name, set)) = &self.secret_pending
            && names.contains(name) == *set
        {
            self.secret_pending = None;
        }
        for name in names {
            ui.horizontal(|ui| {
                ui.monospace(name);
                if self
                    .secret_pending
                    .as_ref()
                    .is_some_and(|(n, set)| n == name && !set)
                {
                    ui.weak(tr("secret-deleting"));
                    return;
                }
                if ui
                    .add(crate::style::danger_button(ui, &tr("secret-delete")))
                    .clicked()
                {
                    self.secret_deleting = Some(name.clone());
                }
                ui.add_space(crate::style::DANGER_GAP);
                if ui.button(tr("secret-replace")).clicked() {
                    self.secret_name.clone_from(name);
                    self.secret_value.clear();
                    self.secret_error = None;
                    self.secret_focus_value = true;
                }
            });
        }
        if let Some((name, true)) = &self.secret_pending
            && !names.contains(name)
        {
            ui.horizontal(|ui| {
                ui.monospace(name);
                crate::app::busy(ui);
                ui.weak(tr("secret-saving"));
            });
        }
        if let Some(name) = self.secret_deleting.clone() {
            let buttons = [crate::app::Action {
                text: tr("secret-delete"),
                danger: true,
            }];
            let choice = crate::app::confirm_dialog(
                ui.ctx(),
                "secret-delete",
                &tr("secret-delete-title"),
                &buttons,
                |ui| {
                    ui.label(tr_args(
                        "secret-delete-text",
                        &[("name", name.as_str().into())],
                    ));
                },
            );
            if choice == Some(crate::app::Choice::Action(0)) {
                actions.push(Action::Secret(SecretChange::Delete { name: name.clone() }));
                self.secret_pending = Some((name.clone(), false));
                if self.secret_name == name {
                    self.secret_name.clear();
                    self.secret_value.clear();
                }
                self.secret_error = None;
            }
            if choice.is_some() {
                self.secret_deleting = None;
            }
        }
        ui.separator();
        let mut submit = false;
        let mut changed = false;
        egui::Grid::new("secret-form")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label(tr("secret-name"));
                changed |= ui
                    .add(egui::TextEdit::singleline(&mut self.secret_name).desired_width(240.0))
                    .changed();
                ui.end_row();
                ui.label(tr("secret-value"));
                let value = ui.add(
                    egui::TextEdit::singleline(&mut self.secret_value)
                        .password(true)
                        .desired_width(240.0),
                );
                if std::mem::take(&mut self.secret_focus_value) {
                    value.request_focus();
                }
                changed |= value.changed();
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                submit = enter && (value.lost_focus() || value.has_focus());
                ui.end_row();
            });
        // An old error goes with the change of a field (U-11); a wrong name
        // is told while typing.
        if changed {
            self.secret_error = None;
            let name = self.secret_name.trim();
            if !name.is_empty()
                && let Err(e) = crate::secrets::check_name(name)
            {
                self.secret_error = Some(e.to_string());
            }
        }
        if let Some(e) = &self.secret_error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        if ui.button(tr("secret-save")).clicked() || submit {
            match self.secret_change() {
                Ok(change) => {
                    if let SecretChange::Set { name, .. } = &change {
                        self.secret_pending = Some((name.clone(), true));
                    }
                    actions.push(Action::Secret(change));
                    self.secret_name.clear();
                    self.secret_value.clear();
                    self.secret_error = None;
                }
                Err(e) => self.secret_error = Some(e.to_string()),
            }
        }
    }

    /// The form as a change; a wrong value leaves the stored one.
    fn secret_change(&self) -> Result<SecretChange, crate::secrets::SecretError> {
        let name = self.secret_name.trim();
        crate::secrets::check_name(name)?;
        crate::secrets::check_value(&self.secret_value)?;
        Ok(SecretChange::Set {
            name: name.to_owned(),
            value: Hidden(self.secret_value.clone()),
        })
    }

    fn published(&self, ui: &mut egui::Ui, backend: &dyn Backend, actions: &mut Vec<Action>) {
        ui.strong(tr("detail-published"));
        let addresses: Vec<_> = backend
            .published()
            .into_iter()
            .filter(|a| a.folder == self.folder)
            .collect();
        if addresses.is_empty() {
            ui.label(tr("detail-published-none"));
            return;
        }
        ui.label(tr("detail-open-risk"));
        for address in addresses {
            let url = format!("http://localhost:{}/", address.port);
            ui.horizontal(|ui| {
                // A link at first sight (`ui/R12`).
                if ui.link(&url).clicked() {
                    actions.push(Action::OpenUrl(url.clone()));
                }
                if ui.button(tr("detail-open")).clicked() {
                    actions.push(Action::OpenUrl(url.clone()));
                }
                if ui.button(tr("detail-unpublish")).clicked() {
                    actions.push(Action::Unpublish(address.linux_port));
                }
            });
            if let Some(occupied) = address.occupied {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    tr_args(
                        "detail-port-occupied",
                        &[("port", occupied.to_string().into())],
                    ),
                );
            }
        }
    }

    fn exceptions(
        &mut self,
        ui: &mut egui::Ui,
        read: &Read,
        advanced: bool,
        actions: &mut Vec<Action>,
    ) {
        ui.strong(tr("detail-exceptions"));
        if read.config.allowed_domains.is_empty() {
            ui.label(tr("detail-exceptions-none"));
        }
        let agent = read
            .state
            .as_ref()
            .map(|s| s.agent_originated_domains.clone())
            .unwrap_or_default();
        egui::Grid::new("exceptions").striped(true).show(ui, |ui| {
            for permission in &read.config.allowed_domains {
                ui.label(permission.pattern().display());
                if advanced {
                    ui.label(permission.protocol().as_str());
                    ui.label(permission.port().to_string());
                }
                if agent.contains(permission) {
                    ui.label(tr("detail-from-agent"));
                } else {
                    ui.label("");
                }
                if ui.button(tr("detail-remove")).clicked() {
                    actions.push(Action::Change(NetworkChange::Remove(permission.clone())));
                }
                ui.end_row();
            }
        });
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut self.domain)
                .hint_text(tr("detail-domain-hint"))
                .desired_width(200.0);
            ui.add(field);
            if advanced {
                let before = self.protocol;
                egui::ComboBox::from_id_salt("protocol")
                    .selected_text(self.protocol.as_str())
                    .show_ui(ui, |ui| {
                        for p in Protocol::ALL {
                            ui.selectable_value(&mut self.protocol, p, p.as_str());
                        }
                    });
                if self.protocol != before {
                    // The protocol fills in its usual port; the user may change it.
                    self.port = self
                        .protocol
                        .default_port()
                        .map_or_else(String::new, |p| p.to_string());
                }
                ui.add(egui::TextEdit::singleline(&mut self.port).desired_width(60.0));
            }
            if ui.button(tr("detail-add")).clicked() {
                match self.permission(advanced) {
                    Ok(permission) => {
                        actions.push(Action::Change(NetworkChange::Allow(permission)));
                        self.domain.clear();
                        self.error = None;
                    }
                    Err(e) => self.error = Some(e),
                }
            }
        });
        if let Some(e) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, e);
        }
        ui.label(tr("request-risk-data"));
        match self.protocol {
            Protocol::Ssh if advanced => {
                ui.label(tr("request-risk-ssh"));
            }
            Protocol::Tcp if advanced => {
                ui.label(tr("request-risk-tcp"));
            }
            _ => {}
        }
    }

    /// The address from the form; the beginner's one is always https on 443.
    fn permission(&self, advanced: bool) -> Result<Permission, String> {
        let (protocol, port) = if advanced {
            let port = match self.port.trim() {
                "" => None,
                text => Some(text.parse::<u16>().map_err(|_| tr("detail-port-invalid"))?),
            };
            (self.protocol, port)
        } else {
            (Protocol::Https, None)
        };
        Permission::new(&self.domain, protocol, port).map_err(|e| permission_error(&e))
    }
}

fn sets(ui: &mut egui::Ui, config: &ProjectConfig, actions: &mut Vec<Action>) {
    ui.strong(tr("detail-sets"));
    for set in &domains::SETS {
        let added = config.allowed_sets.iter().find(|s| s.id() == set.id);
        ui.horizontal(|ui| {
            ui.label(set.name);
            match added {
                Some(_) => {
                    if ui.button(tr("detail-remove")).clicked() {
                        actions.push(Action::Change(NetworkChange::RemoveSet(set.id.to_owned())));
                    }
                }
                None => {
                    let text = tr_args("request-allow-set", &[("set", set.name.into())]);
                    if ui.button(text).clicked() {
                        actions.push(Action::Change(NetworkChange::AddSet(set.id.to_owned())));
                    }
                }
            }
        });
        let hosts = added.map_or(set.current().hosts, |s| s.hosts());
        ui.weak(hosts.join(", "));
        if set.anyone_uploads {
            ui.weak(tr("request-risk-uploads"));
        }
        if let Some(newer) = added.and_then(|s| s.newer()) {
            let old = added.map(|s| s.hosts()).unwrap_or_default();
            let gained: Vec<_> = newer
                .hosts
                .iter()
                .filter(|h| !old.contains(h))
                .copied()
                .collect();
            let lost: Vec<_> = old
                .iter()
                .filter(|h| !newer.hosts.contains(h))
                .copied()
                .collect();
            ui.label(tr_args(
                "detail-set-newer",
                &[
                    ("added", gained.join(", ").into()),
                    ("removed", lost.join(", ").into()),
                ],
            ));
            if ui.button(tr("detail-set-accept")).clicked() {
                actions.push(Action::Change(NetworkChange::AddSet(set.id.to_owned())));
            }
        }
    }
}

fn blocked(ui: &mut egui::Ui, read: &Read, actions: &mut Vec<Action>) {
    ui.strong(tr("detail-blocked"));
    let Some(state) = read
        .state
        .as_ref()
        .filter(|s| !s.blocked_connections.is_empty())
    else {
        ui.label(tr("detail-blocked-none"));
        return;
    };
    egui::Grid::new("blocked").striped(true).show(ui, |ui| {
        for b in state.blocked_connections.iter().rev() {
            let allowable = b
                .protocol
                .filter(|_| b.reason.can_request())
                .and_then(|p| Permission::new(&b.domain, p, Some(b.port)).ok());
            match allowable {
                Some(permission) => {
                    let mut tick = false;
                    if ui.checkbox(&mut tick, tr("detail-blocked-allow")).changed() && tick {
                        actions.push(Action::Change(NetworkChange::AllowBlocked(permission)));
                    }
                }
                None => {
                    ui.label("");
                }
            }
            ui.label(&b.domain);
            ui.label(b.protocol.map_or("?", Protocol::as_str));
            ui.label(b.port.to_string());
            ui.label(reason_text(b.reason));
            ui.end_row();
        }
    });
}

#[cfg(test)]
mod tests {

    #[test]
    fn dates_are_czech() {
        assert_eq!(czech_date("2026-12-03"), "3. 12. 2026");
        assert_eq!(czech_date("x"), "x");
    }
    use super::*;

    fn view_at(at: u64, unpushed_states: u32) -> crate::git_changes::View {
        crate::git_changes::View {
            overview: Some(crate::git_changes::Overview {
                status: crate::git_changes::Status {
                    main_branch: "main".into(),
                    current_change: None,
                    postponed_changes: Vec::new(),
                    unsaved_files: 0,
                    unpushed_states: Some(unpushed_states),
                    last_version: None,
                    accepted_since_version: false,
                    unusual: None,
                    next_steps: Vec::new(),
                },
                versions: Vec::new(),
                targets: Vec::new(),
            }),
            at,
            error: None,
            conflict: Vec::new(),
        }
    }

    fn backup_pushed(at: Option<u64>) -> crate::store::Backup {
        crate::store::Backup {
            enabled: true,
            repository: "owner/name".into(),
            remote: "origin".into(),
            last_pushed_at: at,
        }
    }

    #[test]
    fn a_push_after_the_view_of_git_ends_the_sure_warning() {
        // U-125: git said 1 state unpushed at 100, Linux pushed at 110.
        let view = view_at(100, 1);
        assert_eq!(
            unpushed(Some(&view), &backup_pushed(Some(110)), false, 120),
            None
        );
        // Files changed after the push still warn, not sure.
        assert_eq!(
            unpushed(Some(&view), &backup_pushed(Some(110)), true, 120),
            Some(false)
        );
        // A view after the push tells again.
        let later = view_at(115, 1);
        assert_eq!(
            unpushed(Some(&later), &backup_pushed(Some(110)), false, 120),
            Some(true)
        );
        assert_eq!(
            unpushed(Some(&view_at(115, 0)), &backup_pushed(Some(110)), true, 120),
            None
        );
    }
    use crate::backend::Running;
    use crate::ports::PublishedAddress;
    use crate::settings::Settings;
    use crate::update::UpdateStatus;

    struct Fake(PathBuf);

    impl Backend for Fake {
        fn update_status(&self) -> UpdateStatus {
            UpdateStatus::default()
        }
        fn install_update(&self) {}
        fn repair_app(&self) {}
        fn settings_changed(&self, _: &Settings) {}
        fn closing(&self, _: &mut Settings) -> bool {
            false
        }
        fn running(&self) -> Running {
            Running::Yes
        }
        fn published(&self) -> Vec<PublishedAddress> {
            vec![PublishedAddress {
                folder: self.0.clone(),
                linux_port: 8000,
                port: 6021,
                occupied: Some(6020),
            }]
        }
    }

    fn collect(shape: &egui::Shape, texts: &mut String) {
        match shape {
            egui::Shape::Text(text) => {
                texts.push_str(text.galley.text());
                texts.push('\n');
            }
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, texts)),
            _ => {}
        }
    }

    fn draw(detail: &mut ProjectDetail, details: bool) -> String {
        let backend = Fake(detail.folder.clone());
        draw_with(detail, details, &backend)
    }

    fn draw_with(detail: &mut ProjectDetail, details: bool, backend: &dyn Backend) -> String {
        detail.details = details;
        let ctx = egui::Context::default();
        let mut texts = String::new();
        for _ in 0..2 {
            texts.clear();
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| detail.show(ui, backend));
            });
            for clipped in output.shapes {
                collect(&clipped.shape, &mut texts);
            }
        }
        texts
    }

    fn detail() -> (tempfile::TempDir, ProjectDetail) {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("web");
        let projects = dir.path().join("projects.yaml");
        let state = dir.path().join("state.yaml");
        let ssh = Permission::new("git.example.com", Protocol::Ssh, None).unwrap();
        crate::store::apply_network_change(&projects, &state, &folder, &NetworkChange::Allow(ssh))
            .unwrap();
        crate::store::change_state(&state, |s| {
            s.record_blocked(
                &folder,
                "evil.org",
                443,
                Some(Protocol::Https),
                Reason::NotAllowed,
                1,
            )?;
            s.record_blocked(
                &folder,
                "nas.cz",
                443,
                Some(Protocol::Https),
                Reason::LocalNetwork,
                2,
            )
        })
        .unwrap();
        let detail = ProjectDetail::new(folder, projects, state);
        (dir, detail)
    }

    #[test]
    fn back_has_focus_and_escape_or_alt_left_return_to_the_list() {
        for (key, modifiers) in [
            (egui::Key::Escape, egui::Modifiers::NONE),
            (egui::Key::ArrowLeft, egui::Modifiers::ALT),
        ] {
            let (_dir, mut detail) = detail();
            let ctx = egui::Context::default();
            let backend = Fake(detail.folder.clone());
            let mut actions = Vec::new();
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    actions = detail.show(ui, &backend);
                });
            });
            assert!(ctx.memory(|m| m.focused().is_some()), "focus on Zpět");
            assert!(!actions.iter().any(|a| matches!(a, Action::Back)));
            let input = egui::RawInput {
                events: vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                }],
                modifiers,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    actions = detail.show(ui, &backend);
                });
            });
            assert!(actions.iter().any(|a| matches!(a, Action::Back)), "{key:?}");
        }
    }

    #[test]
    fn delete_confirmation_has_no_close_and_escape_deletes_nothing_e14() {
        let (_dir, mut detail) = detail();
        detail.confirming = Some(true);
        let ctx = egui::Context::default();
        let backend = Fake(detail.folder.clone());
        let mut actions = Vec::new();
        let mut texts = String::new();
        for _ in 0..2 {
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    actions = detail.show(ui, &backend);
                });
            });
            texts.clear();
            for clipped in output.shapes {
                collect(&clipped.shape, &mut texts);
            }
        }
        assert!(texts.contains(&tr("delete-project-confirm")), "{texts}");
        assert!(texts.contains(&tr("cancel")), "{texts}");
        assert!(!texts.contains(&tr("close")), "{texts}");
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                actions = detail.show(ui, &backend);
            });
        });
        assert!(detail.confirming.is_none());
        assert!(
            !actions
                .iter()
                .any(|a| matches!(a, Action::ProjectOp { .. }))
        );
    }

    #[test]
    fn deleting_warns_about_changes_not_on_github() {
        let backed_up = |enabled, last_pushed_at| {
            let (dir, mut detail) = detail();
            let folder = detail.folder.clone();
            std::fs::create_dir_all(&folder).unwrap();
            crate::store::change_state(&dir.path().join("state.yaml"), |s| {
                s.project_mut(&folder)?.backup = Some(crate::store::Backup {
                    enabled,
                    repository: "me/web".into(),
                    remote: "origin".into(),
                    last_pushed_at,
                });
                Ok(())
            })
            .unwrap();
            detail.confirming = Some(true);
            draw(&mut detail, false)
        };
        let warning = tr("delete-project-maybe-unpushed");
        assert!(backed_up(true, None).contains(&warning));
        let later = project_access::now() + 1000;
        assert!(!backed_up(true, Some(later)).contains(&warning));
        assert!(!backed_up(false, None).contains(&warning));
    }

    #[test]
    fn first_glance_names_details_add_protocols_and_blocked() {
        let (_dir, mut detail) = detail();
        let texts = draw(&mut detail, false);
        for key in ["git.example.com", "http://localhost:6021/", "GitHub", "npm"] {
            assert!(texts.contains(key), "{key} in {texts}");
        }
        assert!(texts.contains(&tr_args("detail-port-occupied", &[("port", "6020".into())])));
        assert!(
            !texts.contains("evil.org") && !texts.contains("ssh"),
            "{texts}"
        );
        let texts = draw(&mut detail, true);
        for key in [
            "ssh",
            "22",
            "evil.org",
            "nas.cz",
            &reason_text(Reason::LocalNetwork),
        ] {
            assert!(texts.contains(key), "{key} in {texts}");
        }
    }

    #[test]
    fn form_turns_input_into_a_permission_or_says_why_not() {
        let (_dir, mut detail) = detail();
        detail.domain = "https://Docs.Example.com/a".into();
        assert_eq!(
            detail.permission(false),
            Err(tr_args(
                "detail-domain-address",
                &[("domain", "docs.example.com".into())]
            ))
        );
        detail.domain = "*.example.com".into();
        assert_eq!(
            detail.permission(false).unwrap().protocol(),
            Protocol::Https
        );
        detail.protocol = Protocol::Ssh;
        detail.port = "22".into();
        assert_eq!(detail.permission(true), Err(tr("detail-wildcard-protocol")));
        detail.domain = "db.cz".into();
        detail.protocol = Protocol::Tcp;
        detail.port = String::new();
        assert_eq!(detail.permission(true), Err(tr("detail-port-invalid")));
        detail.port = "5432".into();
        assert_eq!(detail.permission(true).unwrap().port(), 5432);
    }

    #[test]
    fn secrets_show_names_and_the_warning_never_values() {
        // projects/R9, projects/R11, ui.md §Detail projektu.
        let (_dir, mut detail) = detail();
        let vault = std::sync::Arc::new(crate::vault::Memory::default());
        let secrets = ProjectSecrets::new(vault);
        let id = State::load(&detail.state)
            .unwrap()
            .project(&detail.folder)
            .unwrap()
            .project_id
            .clone();
        secrets.set(&id, "API_KEY", "value-never-shown").unwrap();
        detail.secrets = Some(secrets);
        let texts = draw(&mut detail, false);
        assert!(texts.contains("API_KEY"), "{texts}");
        assert!(
            texts.contains(&tr("detail-secrets-warning")[..40]),
            "{texts}"
        );
        assert!(!texts.contains("value-never-shown"));
    }

    #[test]
    fn without_a_store_the_warning_and_the_reason_are_shown() {
        let (_dir, mut detail) = detail();
        detail.secrets = None;
        let texts = draw(&mut detail, false);
        assert!(
            texts.contains(&tr("detail-secrets-warning")[..40]),
            "{texts}"
        );
        assert!(
            texts.contains(&crate::project_secrets::unavailable()[..40]),
            "{texts}"
        );
    }

    /// The core could not save the secret (U-82).
    struct FailedSecret(Fake, String);

    impl Backend for FailedSecret {
        fn update_status(&self) -> UpdateStatus {
            self.0.update_status()
        }
        fn install_update(&self) {}
        fn repair_app(&self) {}
        fn settings_changed(&self, _: &Settings) {}
        fn closing(&self, _: &mut Settings) -> bool {
            false
        }
        fn running(&self) -> Running {
            Running::Yes
        }
        fn published(&self) -> Vec<PublishedAddress> {
            Vec::new()
        }
        fn secret_failures(&self) -> Vec<crate::project_secrets::SecretFailed> {
            vec![crate::project_secrets::SecretFailed {
                folder: self.0.0.clone(),
                name: "MY_TOKEN".into(),
                error: self.1.clone(),
            }]
        }
    }

    #[test]
    fn failed_saving_of_a_secret_stops_waiting_and_tells_why_with_the_code() {
        let (_dir, mut detail) = detail();
        let vault = std::sync::Arc::new(crate::vault::Memory::default());
        detail.secrets = Some(ProjectSecrets::new(vault));
        detail.secret_pending = Some(("MY_TOKEN".into(), true));
        // While the core saves, no "no secrets yet" under Ukládám….
        let waiting = draw(&mut detail, false);
        assert!(waiting.contains(&tr("secret-saving")), "{waiting}");
        assert!(!waiting.contains(&tr("detail-secrets-empty")), "{waiting}");
        let reason = "The keyring is locked.";
        let backend = FailedSecret(Fake(detail.folder.clone()), reason.into());
        let texts = draw_with(&mut detail, false, &backend);
        assert!(!texts.contains(&tr("secret-saving")), "{texts}");
        assert!(detail.secret_pending.is_none());
        let shown = texts.replace('\n', " ");
        assert!(shown.contains(reason), "{texts}");
        assert!(shown.contains("app/change_secret"), "{texts}");
        assert!(shown.contains("MY_TOKEN"), "{texts}");
    }

    #[test]
    fn secret_form_checks_before_sending() {
        let (_dir, mut detail) = detail();
        detail.secret_name = " TOKEN ".into();
        detail.secret_value = "abc".into();
        assert_eq!(
            detail.secret_change(),
            Err(crate::secrets::SecretError::TooShort)
        );
        detail.secret_value = "ž".repeat(1281);
        assert_eq!(
            detail.secret_change(),
            Err(crate::secrets::SecretError::TooLong)
        );
        detail.secret_value = "abcd".into();
        assert_eq!(
            detail.secret_change(),
            Ok(SecretChange::Set {
                name: "TOKEN".into(),
                value: Hidden("abcd".into())
            })
        );
        detail.secret_name = "HOME".into();
        assert_eq!(
            detail.secret_change(),
            Err(crate::secrets::SecretError::ReservedName)
        );
    }

    #[test]
    fn remote_form_with_errors_keeps_every_row() {
        let (_dir, mut detail) = detail();
        let mut form = RemoteForm::new(None);
        form.field_errors = form.check_fields();
        detail.remote_form = Some(form);
        let texts = draw(&mut detail, false);
        for key in [
            tr("remote-error-name"),
            tr("remote-error-user"),
            tr("remote-auth"),
            tr("remote-auth-password"),
            tr("remote-auth-key"),
            tr("remote-save"),
        ] {
            assert!(texts.contains(&key), "{key} in {texts}");
        }
    }

    #[test]
    fn remote_form_reports_every_wrong_field_in_czech_at_once() {
        let mut form = RemoteForm::new(None);
        form.server.remote_dir = "www".into();
        form.port = "x".into();
        form.host_keys = "garbage".into();
        let errors = form.check_fields();
        assert_eq!(
            errors.keys().copied().collect::<Vec<_>>(),
            [
                Field::Name,
                Field::Host,
                Field::Port,
                Field::User,
                Field::Dir,
                Field::HostKeys
            ]
        );
        assert_eq!(errors[&Field::Name], tr("remote-error-name"));
        form.server.name = "web".into();
        form.server.host = "example.com".into();
        form.server.username = "u".into();
        form.server.remote_dir = "/www".into();
        form.port = String::new();
        form.host_keys = String::new();
        assert!(form.check_fields().is_empty());
        // What passes here passes the check the agent's tools use too.
        assert!(form.finished().is_ok());
    }

    #[test]
    fn remote_form_checks_and_card_shows_waiting_server() {
        let (_dir, mut detail) = detail();
        let mut form = RemoteForm::new(None);
        form.server.name = "web".into();
        form.server.host = "example.com".into();
        form.server.username = "u".into();
        form.server.remote_dir = "www".into();
        assert!(form.finished().is_err());
        form.server.remote_dir = "/www".into();
        form.port = "x".into();
        assert!(form.finished().is_err());
        form.port = "2222".into();
        let server = form.finished().unwrap();
        assert_eq!(server.port(), 2222);
        let remote = crate::remote_service::Remote {
            projects: detail.projects.clone(),
            state: detail.state.clone(),
            secrets: None,
            progress: Default::default(),
        };
        remote.propose(&detail.folder, server).unwrap();
        // A row with the count; the request is seen without opening it.
        let texts = draw(&mut detail, false);
        let row = tr_args("remote-row", &[("count", 1.into())]);
        assert!(texts.contains(&row), "{texts}");
        assert!(texts.contains(&tr("remote-row-waiting")), "{texts}");
        assert!(!texts.contains(&tr("remote-waiting")), "{texts}");
        detail.remote_open = true;
        let texts = draw(&mut detail, false);
        assert!(texts.contains(&tr("remote-waiting")), "{texts}");
        assert!(texts.contains("web"), "{texts}");
    }
}
