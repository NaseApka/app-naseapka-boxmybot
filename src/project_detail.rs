//! Detail of a project in the window (spec ui.md §Detail projektu): allowed
//! addresses, sets, blocked connections and published servers. The window
//! reads the files; every change goes to the core, the only writer.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::backend::Backend;
use crate::domains::{self, DomainError, Permission, PermissionError, Protocol, Reason};
use crate::i18n::{tr, tr_args};
use crate::project_access::{self, ProjectGrant};
use crate::settings::UiMode;
use crate::store::{NetworkChange, ProjectConfig, ProjectState, ProjectsFile, State};

/// The files change by the core and by hand; read them this often.
const REFRESH: Duration = Duration::from_secs(1);

pub struct ProjectDetail {
    pub folder: PathBuf,
    projects: PathBuf,
    state: PathBuf,
    read: Option<Read>,
    domain: String,
    protocol: Protocol,
    port: String,
    error: Option<String>,
}

struct Read {
    at: Instant,
    config: ProjectConfig,
    /// Why `projects.yaml` is invalid; then the last valid content applies.
    file_error: Option<String>,
    state: Option<ProjectState>,
    /// Grants of this project, valid or not yet dropped.
    grants: Vec<ProjectGrant>,
    /// The folder has `.git` (spec projects/R18).
    has_git: bool,
    /// Bytes of the home in Linux and when it was found out (`sandbox/R13`).
    home_size: Option<(u64, u64)>,
}

/// What the user did; the caller carries it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Back,
    Change(NetworkChange),
    Unpublish(u16),
    OpenUrl(String),
    OpenFile(PathBuf),
    RevokeGrant(String),
}

/// One allowed project with Odebrat; true when the user removed it.
pub fn grant_row(ui: &mut egui::Ui, grant: &ProjectGrant, project: &str, now: u64) -> bool {
    ui.horizontal_wrapped(|ui| {
        ui.label(tr_args(
            "grant-line",
            &[
                ("project", project.into()),
                ("client", grant.client_name.as_str().into()),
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
            projects,
            state,
            read: None,
            domain: String::new(),
            protocol: Protocol::Https,
            port: "443".to_owned(),
            error: None,
        }
    }

    fn refresh(&mut self) -> &Read {
        if self.read.as_ref().is_none_or(|r| r.at.elapsed() >= REFRESH) {
            let file = ProjectsFile::open(self.projects.clone());
            let state = State::load(&self.state).ok();
            let project = state
                .as_ref()
                .and_then(|s| s.project(&self.folder).cloned());
            let now = project_access::now();
            let grants = match (&state, &project) {
                (Some(s), Some(p)) => s
                    .project_grants
                    .iter()
                    .filter(|g| g.project_id == p.project_id && g.is_valid(now))
                    .cloned()
                    .collect(),
                _ => Vec::new(),
            };
            let home_size = project
                .as_ref()
                .and_then(|p| p.linux_user.clone())
                .and_then(|user| {
                    let sizes = crate::linux_sizes::linux_data()
                        .and_then(|data| crate::linux_sizes::Sizes::load(&data))?;
                    Some((*sizes.homes.get(&user)?, sizes.at))
                });
            self.read = Some(Read {
                at: Instant::now(),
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

    /// Draws the detail; returns what the user asked for.
    pub fn show(&mut self, ui: &mut egui::Ui, backend: &dyn Backend, mode: UiMode) -> Vec<Action> {
        ui.ctx().request_repaint_after(REFRESH);
        let advanced = mode == UiMode::Advanced;
        let mut actions = Vec::new();
        if ui.button(tr("detail-back")).clicked() {
            actions.push(Action::Back);
        }
        let name = self
            .folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        let name = name.into_owned();
        ui.heading(&name);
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
            ui.separator();
        }
        if let Some((size, at)) = read.home_size {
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
        // Each part is a card (spec ui.md §Dialogy a vzhled).
        let card = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                add(ui);
            });
            ui.add_space(6.0);
        };
        card(ui, &mut |ui| self.published(ui, backend, &mut actions));
        card(ui, &mut |ui| {
            self.exceptions(ui, &read, advanced, &mut actions);
            ui.separator();
            sets(ui, &read.config, &mut actions);
            if advanced {
                ui.separator();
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
            ui.heading(tr("detail-grants"));
            if read.grants.is_empty() {
                ui.label(tr("detail-grants-empty"));
            }
            let now = project_access::now();
            for grant in &read.grants {
                if grant_row(ui, grant, &name, now) {
                    actions.push(Action::RevokeGrant(grant.grant_id.clone()));
                }
            }
        });
        self.read = Some(read);
        if actions
            .iter()
            .any(|a| matches!(a, Action::Change(_) | Action::RevokeGrant(_)))
        {
            // Read again soon: the core has just changed the files.
            if let Some(read) = &mut self.read {
                read.at = Instant::now() - REFRESH + Duration::from_millis(200);
            }
        }
        actions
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
                ui.label(&url);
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
        ui.small(hosts.join(", "));
        if set.anyone_uploads {
            ui.small(tr("request-risk-uploads"));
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
    use super::*;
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

    fn draw(detail: &mut ProjectDetail, mode: UiMode) -> String {
        let ctx = egui::Context::default();
        let backend = Fake(detail.folder.clone());
        let mut texts = String::new();
        for _ in 0..2 {
            texts.clear();
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| detail.show(ui, &backend, mode));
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
    fn beginner_sees_names_advanced_also_protocols_and_blocked() {
        let (_dir, mut detail) = detail();
        let texts = draw(&mut detail, UiMode::Beginner);
        for key in ["git.example.com", "http://localhost:6021/", "GitHub", "npm"] {
            assert!(texts.contains(key), "{key} in {texts}");
        }
        assert!(texts.contains(&tr_args("detail-port-occupied", &[("port", "6020".into())])));
        assert!(
            !texts.contains("evil.org") && !texts.contains("ssh"),
            "{texts}"
        );
        let texts = draw(&mut detail, UiMode::Advanced);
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
}
