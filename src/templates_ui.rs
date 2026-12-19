//! Templates in the window (spec features/templates/templates.md, ui.md
//! §Hlavní okno): the list with adding and removing, a new project from a
//! template and the settings of a template waiting for confirmation. Only
//! the window adds a template and agrees with its license; the core writes.

use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::i18n::{tr, tr_args};
use crate::templates::{Preview, ProjectTemplate, Settings, Templates};

/// What the user decided; the core carries it out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TemplateAction {
    Add {
        zip: PathBuf,
        agreed: bool,
        protected: Vec<String>,
    },
    Remove {
        id: String,
    },
    NewProject {
        name: String,
        id: String,
    },
    /// Applies the chosen items of the settings (`templates/R6`).
    ApplySettings {
        folder: PathBuf,
        chosen: Settings,
    },
    /// The user does not want the settings.
    DropSettings {
        folder: PathBuf,
    },
}

/// How long the list is redrawn after Přidat, while the core adds the zip.
const ADDED_REFRESH: std::time::Duration = std::time::Duration::from_secs(15);

/// A zip the user chose, before adding.
struct Adding {
    zip: PathBuf,
    preview: Result<Preview, String>,
    needs_agreement: bool,
    agreed: bool,
    /// Přidat clicked without the agreement (U-68).
    tried: bool,
    protected: Vec<(String, bool)>,
}

#[derive(Default)]
pub struct TemplatesPanel {
    adding: Option<Adding>,
    new_name: String,
    new_template: Option<String>,
    shown_prompt: Option<(String, String)>,
    picker: crate::picker::Picker,
    /// When Přidat was clicked; the core adds the template in the background,
    /// so the list is redrawn until it shows the new version (U-70).
    added_at: Option<std::time::Instant>,
}

impl TemplatesPanel {
    /// A zip chosen or dropped on the window.
    pub fn open_zip(&mut self, templates: &Templates, zip: PathBuf) {
        // A lower or equal version is said before Přidat, without it (U-66).
        let preview = crate::templates::inspect(&zip).and_then(|p| {
            let added = templates.list().unwrap_or_default();
            match added.iter().find(|t| t.id == p.manifest.id) {
                Some(old) if old.version >= p.manifest.version => Err(crate::templates::not_newer(
                    &p.manifest.version,
                    &old.version,
                )),
                _ => Ok(p),
            }
        });
        let needs_agreement = preview.as_ref().is_ok_and(|p| templates.needs_agreement(p));
        let protected = preview
            .as_ref()
            .map(|p| p.protected.iter().map(|f| (f.clone(), false)).collect())
            .unwrap_or_default();
        self.adding = Some(Adding {
            zip,
            preview,
            needs_agreement,
            agreed: false,
            tried: false,
            protected,
        });
    }

    /// The part of the main window: list, Nový projekt ze šablony, adding.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        templates: &Templates,
        actions: &mut Vec<TemplateAction>,
    ) {
        ui.heading(tr("templates-title"));
        if let Some(at) = self.added_at {
            if at.elapsed() < ADDED_REFRESH {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(250));
            } else {
                self.added_at = None;
            }
        }
        let list = templates.list().unwrap_or_default();
        if list.is_empty() {
            ui.label(tr("templates-empty"));
        }
        for t in &list {
            ui.horizontal_wrapped(|ui| {
                ui.strong(&t.name);
                ui.label(format!("{} · {}", t.version, t.author));
                if ui.button(tr("templates-prompt")).clicked() {
                    let prompt = templates.prompt(&t.id).unwrap_or_else(|e| e);
                    self.shown_prompt = Some((t.name.clone(), prompt));
                }
                if ui.button(tr("templates-remove")).clicked() {
                    actions.push(TemplateAction::Remove { id: t.id.clone() });
                }
            });
            ui.weak(&t.description);
        }
        let dialog = || {
            rfd::FileDialog::new()
                .set_title(tr("templates-add"))
                .add_filter("zip", &["zip"])
        };
        let pick = rfd::FileDialog::pick_file;
        if let Some(zip) = self.picker.button(ui, &tr("templates-add"), dialog, pick) {
            self.open_zip(templates, zip);
        }
        ui.weak(tr("templates-drop-hint"));
        if !list.is_empty() {
            self.new_project(ui, &list, actions);
        }
        self.adding_dialog(ui.ctx(), actions);
        if let Some((name, prompt)) = &self.shown_prompt {
            let open = crate::app::dialog(ui.ctx(), "template-prompt", name, |ui| {
                ui.label(prompt);
            });
            if !open {
                self.shown_prompt = None;
            }
        }
    }

    fn new_project(
        &mut self,
        ui: &mut egui::Ui,
        list: &[ProjectTemplate],
        actions: &mut Vec<TemplateAction>,
    ) {
        ui.separator();
        ui.strong(tr("templates-new-project"));
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("templates-new-name"));
            ui.text_edit_singleline(&mut self.new_name);
            let chosen = self
                .new_template
                .as_ref()
                .and_then(|id| list.iter().find(|t| &t.id == id))
                .map_or_else(|| tr("templates-choose"), |t| t.name.clone());
            egui::ComboBox::from_id_salt("new-template")
                .selected_text(chosen)
                .show_ui(ui, |ui| {
                    for t in list {
                        ui.selectable_value(&mut self.new_template, Some(t.id.clone()), &t.name);
                    }
                });
            let problem = crate::projects::name_problem(self.new_name.trim());
            let ready = self.new_template.is_some()
                && !self.new_name.trim().is_empty()
                && problem.is_none();
            if ui
                .add_enabled(ready, egui::Button::new(tr("templates-create")))
                .clicked()
                && let Some(id) = self.new_template.clone()
            {
                actions.push(TemplateAction::NewProject {
                    name: self.new_name.trim().to_owned(),
                    id,
                });
                self.new_name.clear();
            }
            if let Some(problem) = problem.filter(|_| !self.new_name.trim().is_empty()) {
                ui.colored_label(ui.visuals().error_fg_color, problem.to_string());
            }
        });
    }

    fn adding_dialog(&mut self, ctx: &egui::Context, actions: &mut Vec<TemplateAction>) {
        let Some(adding) = &mut self.adding else {
            return;
        };
        let ready = adding.preview.is_ok() && (!adding.needs_agreement || adding.agreed);
        let buttons: Vec<crate::app::Action> = if adding.preview.is_ok() {
            vec![crate::app::Action {
                text: tr("templates-add-confirm"),
                danger: false,
            }]
        } else {
            Vec::new()
        };
        let choice =
            crate::app::confirm_dialog(ctx, "template-add", &tr("templates-add"), &buttons, |ui| {
                match &adding.preview {
                    Err(reason) => {
                        ui.colored_label(
                            ui.visuals().error_fg_color,
                            tr_args("templates-refused", &[("reason", reason.as_str().into())]),
                        );
                    }
                    Ok(p) => {
                        let m = &p.manifest;
                        ui.heading(&m.name);
                        ui.label(&m.description);
                        ui.label(tr_args(
                            "templates-about",
                            &[
                                ("author", m.author.as_str().into()),
                                ("version", m.version.to_string().into()),
                            ],
                        ));
                        if let Some(prompt) = &p.prompt_text {
                            egui::CollapsingHeader::new(tr("templates-prompt")).show(ui, |ui| {
                                ui.label(prompt);
                            });
                        }
                        if !p.manifest.settings.is_empty() {
                            ui.label(tr("templates-has-settings"));
                        }
                        if !adding.protected.is_empty() {
                            ui.colored_label(ui.visuals().warn_fg_color, tr("templates-protected"));
                            for (file, take) in &mut adding.protected {
                                ui.checkbox(take, file.as_str());
                            }
                        }
                        if let Some(license) = &p.license_text {
                            ui.strong(tr("templates-license"));
                            crate::app::scroll_area(ui.ctx())
                                .max_height(160.0)
                                .show(ui, |ui| {
                                    ui.label(license);
                                });
                            if adding.needs_agreement {
                                ui.checkbox(&mut adding.agreed, tr("templates-agree"));
                                if adding.tried && !adding.agreed {
                                    ui.colored_label(
                                        ui.visuals().error_fg_color,
                                        tr("template-agree-first"),
                                    );
                                }
                            }
                        }
                    }
                }
            });
        // Without the agreement with the licence the button does nothing.
        let clicked = choice == Some(crate::app::Choice::Action(0));
        if clicked && !ready {
            adding.tried = true;
        }
        let add = ready && clicked;
        if add {
            self.added_at = Some(std::time::Instant::now());
            actions.push(TemplateAction::Add {
                zip: adding.zip.clone(),
                agreed: adding.agreed,
                protected: adding
                    .protected
                    .iter()
                    .filter(|(_, t)| *t)
                    .map(|(f, _)| f.clone())
                    .collect(),
            });
        }
        if add || choice == Some(crate::app::Choice::Cancel) {
            self.adding = None;
        }
    }
}

/// Settings of a template waiting in the detail of a project, item by item
/// with Použít nastavení (`templates/R6`).
#[derive(Default)]
pub struct PendingSettings {
    unticked: std::collections::BTreeSet<String>,
}

impl PendingSettings {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        folder: &Path,
        settings: &Settings,
        actions: &mut Vec<TemplateAction>,
    ) {
        ui.heading(tr("templates-settings"));
        ui.label(tr("templates-settings-hint"));
        let mut tick = |ui: &mut egui::Ui, key: String, label: String| {
            let mut on = !self.unticked.contains(&key);
            if ui.checkbox(&mut on, label).changed() {
                if on {
                    self.unticked.remove(&key);
                } else {
                    self.unticked.insert(key);
                }
            }
        };
        for n in &settings.network {
            tick(
                ui,
                format!("n:{n}"),
                tr_args("templates-item-network", &[("item", n.as_str().into())]),
            );
        }
        for s in &settings.remote_servers {
            tick(
                ui,
                format!("s:{}", s.name),
                tr_args(
                    "templates-item-server",
                    &[("item", format!("{} ({})", s.name, s.host).into())],
                ),
            );
        }
        for p in &settings.packages {
            tick(
                ui,
                format!("p:{p}"),
                tr_args("templates-item-package", &[("item", p.as_str().into())]),
            );
        }
        for s in &settings.secrets {
            ui.label(tr_args(
                "templates-item-secret",
                &[("item", format!("{} – {}", s.name, s.description).into())],
            ));
        }
        if let Some(notes) = &settings.agent_notes {
            ui.weak(tr_args(
                "templates-item-notes",
                &[("item", notes.as_str().into())],
            ));
        }
        ui.horizontal(|ui| {
            if ui.button(tr("templates-apply")).clicked() {
                let mut chosen = settings.clone();
                chosen
                    .network
                    .retain(|n| !self.unticked.contains(&format!("n:{n}")));
                chosen
                    .remote_servers
                    .retain(|s| !self.unticked.contains(&format!("s:{}", s.name)));
                chosen
                    .packages
                    .retain(|p| !self.unticked.contains(&format!("p:{p}")));
                actions.push(TemplateAction::ApplySettings {
                    folder: folder.to_owned(),
                    chosen,
                });
            }
            if ui.button(tr("templates-skip")).clicked() {
                actions.push(TemplateAction::DropSettings {
                    folder: folder.to_owned(),
                });
            }
        });
    }
}

/// `https://host[:port]`, `ssh://host`, or just `host` (https), as an
/// exception of the project (`network/R5`).
pub fn parse_exception(item: &str) -> Result<crate::domains::Permission, String> {
    let (protocol, rest) = match item.split_once("://") {
        Some((scheme, rest)) => (
            crate::domains::Protocol::parse(scheme)
                .ok_or_else(|| format!("{item}: unknown protocol {scheme}"))?,
            rest,
        ),
        None => (crate::domains::Protocol::Https, item),
    };
    let rest = rest.trim_end_matches('/');
    let (host, port) = match rest.rsplit_once(':') {
        Some((host, port)) => (
            host,
            Some(port.parse().map_err(|_| format!("{item}: invalid port"))?),
        ),
        None => (rest, None),
    };
    crate::domains::Permission::new(host, protocol, port).map_err(|e| format!("{item}: {e}"))
}

/// Network items and servers of chosen settings, in the core; packages are
/// returned for Linux (`templates/R6`). Servers count as confirmed.
pub fn apply_settings(
    projects: &Path,
    state: &Path,
    folder: &Path,
    chosen: &Settings,
) -> Result<Vec<String>, String> {
    for item in &chosen.network {
        let change = if crate::domains::SetRef::current(item).is_some() {
            crate::store::NetworkChange::AddSet(item.clone())
        } else {
            let permission = parse_exception(item)?;
            crate::store::NetworkChange::Allow(permission)
        };
        crate::store::apply_network_change(projects, state, folder, &change)?;
    }
    let remote = crate::remote_service::Remote {
        projects: projects.to_owned(),
        state: state.to_owned(),
        secrets: None,
        progress: Default::default(),
    };
    for s in &chosen.remote_servers {
        let server = crate::remote::RemoteServer {
            server_id: crate::secrets::random_hex().map_err(|e| e.to_string())?[..16].to_owned(),
            name: s.name.clone(),
            protocol: s.protocol,
            host: s.host.clone(),
            port: s.port,
            username: s.username.clone(),
            auth: s.auth,
            remote_dir: s.remote_dir.clone(),
            permission: s.permission,
            host_keys: Vec::new(),
        };
        remote.save_confirmed(folder, server)?;
    }
    crate::store::change_state(state, |s| {
        if let Some(t) = &mut s.project_mut(folder)?.template {
            t.settings_pending = None;
        }
        Ok(())
    })?;
    Ok(chosen.packages.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_apply_only_after_confirmation() {
        // Criterion 4: nothing applies until the user confirms.
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("web");
        std::fs::create_dir_all(&folder).unwrap();
        let projects = dir.path().join("projects.yaml");
        let state = dir.path().join("state.yaml");
        crate::store::change_state(&state, |s| {
            s.project_mut(&folder)?.template = Some(crate::store::TemplateOrigin {
                template_id: "web".into(),
                template_version: "1.0.0".into(),
                settings_pending: Some(Settings::default()),
            });
            Ok(())
        })
        .unwrap();
        let config = crate::store::ProjectsFile::open(projects.clone()).get(&folder);
        assert!(config.allowed_domains.is_empty());
        let chosen = Settings {
            network: vec!["https://cdn.example.com".into()],
            packages: vec!["imagemagick".into()],
            ..Default::default()
        };
        let packages = apply_settings(&projects, &state, &folder, &chosen).unwrap();
        assert_eq!(packages, ["imagemagick"]);
        let config = crate::store::ProjectsFile::open(projects).get(&folder);
        assert_eq!(config.allowed_domains.len(), 1);
        let s = crate::store::State::load(&state).unwrap();
        assert!(
            s.project(&folder)
                .unwrap()
                .template
                .as_ref()
                .unwrap()
                .settings_pending
                .is_none()
        );
    }
}
