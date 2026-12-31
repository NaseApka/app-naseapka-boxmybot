//! Templates in the window (spec features/templates/templates.md, ui.md
//! §Hlavní okno): the list with adding from a file or a link, new versions,
//! removing and a new project from a template. Only the window adds a
//! template; the core writes.

use std::path::PathBuf;

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::i18n::{tr, tr_args};
use crate::project_secrets::Hidden;
use crate::templates::{Incoming, Preview, ProjectTemplate, Source, Templates};

/// What the user decided; the core carries it out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TemplateAction {
    /// A zip: a new template or a new version of one (`templates/R2`, R5).
    Add {
        zip: PathBuf,
        protected: Vec<String>,
        /// Přesto přijmout after the warning about the signature
        /// (`templates/R15`).
        #[serde(default)]
        anyway: bool,
    },
    /// Nahrát novou verzi of a given template (`templates/R5`).
    NewVersion {
        id: String,
        zip: PathBuf,
        protected: Vec<String>,
        #[serde(default)]
        anyway: bool,
    },
    /// A pasted link, handed to the core, which reads it for the preview
    /// and keeps it (`templates/R10`); the window keeps nothing of it.
    PreviewLink {
        link: Hidden,
    },
    /// Přidat for the preview of a link: the core adds what it downloaded.
    AddLink {
        protected: Vec<String>,
    },
    /// Zrušit for the preview of a link: the core forgets it.
    DropLinkPreview,
    /// Vložit nový odkaz (`templates/R14`).
    ReplaceLink {
        id: String,
        link: Hidden,
    },
    Remove {
        id: String,
    },
    NewProject {
        name: String,
        id: String,
    },
    /// Zkontrolovat novou verzi (`templates/R11`).
    Check {
        folder: PathBuf,
    },
    /// Potvrdit a request for a new version, with the protected files;
    /// `anyway` is Přesto přijmout of versions without the author's
    /// signature (`templates/R15`).
    Confirm {
        folder: PathBuf,
        protected: bool,
        #[serde(default)]
        anyway: bool,
    },
    /// Odmítnout a request for a new version.
    Deny {
        folder: PathBuf,
    },
}

/// How long the list is redrawn after Přidat, while the core adds the zip.
const ADDED_REFRESH: std::time::Duration = std::time::Duration::from_secs(15);

/// Where the chosen template comes from.
enum Origin {
    File {
        zip: PathBuf,
        /// Nahrát novou verzi of this template.
        for_id: Option<String>,
    },
    /// From a link: only its host; the link stays in the core.
    Link { host: String },
}

/// A zip the user chose, before adding.
struct Adding {
    origin: Origin,
    preview: Result<Preview, String>,
    incoming: Incoming,
    protected: Vec<(String, bool)>,
}

#[derive(Default)]
pub struct TemplatesPanel {
    adding: Option<Adding>,
    new_name: String,
    new_template: Option<String>,
    picker: crate::picker::Picker,
    version_picker: crate::picker::Picker,
    /// The template Nahrát novou verzi was clicked for.
    version_for: Option<String>,
    link: String,
    /// The core reads a pasted link for the preview.
    fetching: bool,
    /// Vložit nový odkaz: the template and the text.
    new_link: Option<(String, String)>,
    /// Requests for new versions: the ticked protected files, by project.
    ticked: std::collections::BTreeMap<PathBuf, bool>,
    /// When Přidat was clicked; the core adds the template in the background,
    /// so the list is redrawn until it shows it (U-70).
    added_at: Option<std::time::Instant>,
}

/// What the list says about the source of a template (`templates/R14`): a
/// missing link first, then the result of the last check.
fn list_problem(t: &ProjectTemplate, no_link: bool) -> Option<String> {
    if t.source != Source::Url {
        return None;
    }
    if no_link {
        return Some(tr("templates-link-missing"));
    }
    t.source_problem()
}

/// A size for people: B, kB, MB.
pub fn size_text(bytes: u64) -> String {
    match bytes {
        b if b < 1024 => format!("{b} B"),
        b if b < 1024 * 1024 => format!("{:.1} kB", b as f64 / 1024.0),
        b => format!("{:.1} MB", b as f64 / (1024.0 * 1024.0)),
    }
}

/// A date of adding, in the local time zone.
pub fn date_text(unix: u64) -> String {
    i64::try_from(unix)
        .ok()
        .and_then(|s| jiff::Timestamp::from_second(s).ok())
        .map(|t| {
            t.to_zoned_datetime(jiff::tz::TimeZone::system())
                .strftime("%-d. %-m. %Y")
                .to_string()
        })
        .unwrap_or_default()
}

/// Soubor, or the host of the link (`templates/R10`).
pub fn origin_text(template: &ProjectTemplate) -> String {
    match template.source {
        Source::File => tr("templates-origin-file"),
        Source::Url => tr_args(
            "templates-origin-link",
            &[("host", template.host.clone().unwrap_or_default().into())],
        ),
    }
}

fn protected_of(preview: &Result<Preview, String>) -> Vec<(String, bool)> {
    preview
        .as_ref()
        .map(|p| p.protected.iter().map(|f| (f.clone(), false)).collect())
        .unwrap_or_default()
}

impl TemplatesPanel {
    /// A zip chosen or dropped on the window.
    pub fn open_zip(&mut self, templates: &Templates, zip: PathBuf) {
        self.open_file(templates, zip, None);
    }

    fn open_file(&mut self, templates: &Templates, zip: PathBuf, for_id: Option<String>) {
        let mut preview = crate::templates::inspect(&zip);
        if let (Some(id), Ok(p)) = (&for_id, &preview)
            && &p.template_id != id
        {
            preview = Err(tr("template-other"));
        }
        let incoming = match &preview {
            Ok(p) => templates.incoming(p),
            Err(_) => Incoming::New,
        };
        self.adding = Some(Adding {
            protected: protected_of(&preview),
            origin: Origin::File { zip, for_id },
            preview,
            incoming,
        });
    }

    /// The core read the pasted link (`templates/R10`).
    pub fn link_previewed(
        &mut self,
        templates: &Templates,
        got: Result<crate::template_updates::LinkPreview, String>,
    ) {
        self.fetching = false;
        match got {
            Ok(p) => self.open_link(templates, p.host, Ok(p.preview)),
            Err(e) => self.open_link(templates, String::new(), Err(e)),
        }
    }

    fn open_link(&mut self, templates: &Templates, host: String, preview: Result<Preview, String>) {
        let incoming = match &preview {
            Ok(p) => match templates.get(&p.template_id) {
                Some(old) => Incoming::Refused(tr_args(
                    "template-already-added",
                    &[("name", old.name.as_str().into())],
                )),
                None => Incoming::New,
            },
            Err(_) => Incoming::New,
        };
        self.adding = Some(Adding {
            protected: protected_of(&preview),
            origin: Origin::Link { host },
            preview,
            incoming,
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
        let vault = crate::vault::open().ok();
        for t in &list {
            self.template_row(ui, t, vault.as_deref(), actions);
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
        if let Some(zip) = self
            .version_picker
            .take()
            .filter(|_| self.version_for.is_some())
        {
            let id = self.version_for.take();
            self.open_file(templates, zip, id);
        }
        ui.weak(tr("templates-drop-hint"));
        self.link_part(ui, actions);
        if !list.is_empty() {
            self.new_project(ui, &list, actions);
        }
        self.adding_dialog(ui.ctx(), actions);
    }

    fn template_row(
        &mut self,
        ui: &mut egui::Ui,
        t: &ProjectTemplate,
        vault: Option<&dyn crate::vault::Vault>,
        actions: &mut Vec<TemplateAction>,
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.strong(&t.name);
            ui.label(tr_args(
                "templates-version",
                &[("version", t.version.as_str().into())],
            ));
            ui.weak(tr_args(
                "templates-about",
                &[
                    ("origin", origin_text(t).into()),
                    ("size", size_text(t.size).into()),
                    ("date", date_text(t.added_at).into()),
                ],
            ));
            if t.source == Source::File && ui.button(tr("templates-new-version")).clicked() {
                self.version_for = Some(t.template_id.clone());
                let dialog = rfd::FileDialog::new()
                    .set_title(tr("templates-new-version"))
                    .add_filter("zip", &["zip"]);
                self.version_picker.start(ui.ctx(), dialog);
            }
            if ui.button(tr("templates-remove")).clicked() {
                actions.push(TemplateAction::Remove {
                    id: t.template_id.clone(),
                });
            }
        });
        if t.source != Source::Url {
            return;
        }
        let no_link = vault
            .and_then(|v| v.get(&crate::templates::link_item(&t.template_id)).ok())
            .flatten()
            .is_none();
        let Some(problem) = list_problem(t, no_link) else {
            return;
        };
        ui.colored_label(ui.visuals().warn_fg_color, problem);
        if !no_link && !t.wants_link() {
            return;
        }
        let editing = self
            .new_link
            .as_ref()
            .is_some_and(|(id, _)| id == &t.template_id);
        if !editing {
            if ui.button(tr("templates-paste-link")).clicked() {
                self.new_link = Some((t.template_id.clone(), String::new()));
            }
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let Some((id, text)) = &mut self.new_link else {
                return;
            };
            ui.add(egui::TextEdit::singleline(text).password(true));
            if ui.button(tr("templates-save-link")).clicked() {
                actions.push(TemplateAction::ReplaceLink {
                    id: id.clone(),
                    link: Hidden(text.trim().to_owned()),
                });
                self.new_link = None;
            }
        });
    }

    /// Z odkazu: the link goes to the core, which reads it for the preview
    /// (`templates/R10`).
    fn link_part(&mut self, ui: &mut egui::Ui, actions: &mut Vec<TemplateAction>) {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("templates-link-label"));
            ui.add(
                egui::TextEdit::singleline(&mut self.link)
                    .password(true)
                    .hint_text("https://"),
            );
            let busy = self.fetching;
            let text = if busy {
                tr("templates-link-reading")
            } else {
                tr("templates-link-add")
            };
            if ui
                .add_enabled(
                    !busy && !self.link.trim().is_empty(),
                    egui::Button::new(text),
                )
                .clicked()
                && let Some(action) = self.hand_link()
            {
                actions.push(action);
            }
        });
    }

    /// The pasted link for the core; the window forgets it at once.
    fn hand_link(&mut self) -> Option<TemplateAction> {
        let link = std::mem::take(&mut self.link).trim().to_owned();
        if link.is_empty() || self.fetching {
            return None;
        }
        self.fetching = true;
        Some(TemplateAction::PreviewLink { link: Hidden(link) })
    }

    fn new_project(
        &mut self,
        ui: &mut egui::Ui,
        list: &[ProjectTemplate],
        actions: &mut Vec<TemplateAction>,
    ) {
        ui.separator();
        ui.strong(tr("templates-new-project"));
        let label = |t: &ProjectTemplate| format!("{} {}", t.name, t.version);
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("templates-new-name"));
            ui.text_edit_singleline(&mut self.new_name);
            let chosen = self
                .new_template
                .as_ref()
                .and_then(|id| list.iter().find(|t| &t.template_id == id))
                .map_or_else(|| tr("templates-choose"), label);
            egui::ComboBox::from_id_salt("new-template")
                .selected_text(chosen)
                .show_ui(ui, |ui| {
                    for t in list {
                        ui.selectable_value(
                            &mut self.new_template,
                            Some(t.template_id.clone()),
                            label(t),
                        );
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
        let refused = match (&adding.preview, &adding.incoming) {
            (Err(reason), _) | (Ok(_), Incoming::Refused(reason)) => Some(reason.clone()),
            _ => None,
        };
        let new_version = matches!(adding.incoming, Incoming::NewVersion(_))
            || matches!(
                adding.origin,
                Origin::File {
                    for_id: Some(_),
                    ..
                }
            );
        // A new version is checked against the remembered key
        // (`templates/R15`); the first version is not.
        let signature = match (&adding.preview, &adding.incoming) {
            (Ok(p), Incoming::NewVersion(old)) if refused.is_none() => {
                Some(crate::templates::check_signature(p, &old.public_key))
            }
            _ => None,
        };
        let anyway = signature.is_some_and(crate::templates::SignatureCheck::needs_user);
        let buttons: Vec<crate::app::Action> = if refused.is_none() {
            vec![crate::app::Action {
                text: if anyway {
                    tr("template-signature-accept-anyway")
                } else if new_version {
                    tr("templates-new-version-confirm")
                } else {
                    tr("templates-add-confirm")
                },
                danger: anyway,
            }]
        } else {
            Vec::new()
        };
        let origin = match &adding.origin {
            Origin::File { .. } => tr("templates-origin-file"),
            Origin::Link { host } => {
                tr_args("templates-origin-link", &[("host", host.as_str().into())])
            }
        };
        // Nahrát novou verzi has its own title and refusal (U-129).
        let title = if new_version {
            tr("templates-new-version")
        } else {
            tr("templates-add")
        };
        let choice = crate::app::confirm_dialog(ctx, "template-add", &title, &buttons, |ui| {
            if let Some(reason) = &refused {
                // Only the reason and Zrušit: nothing to look at or tick.
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    if new_version {
                        tr_args(
                            "template-new-version-refused",
                            &[("reason", reason.as_str().into())],
                        )
                    } else {
                        tr_args("templates-refused", &[("reason", reason.as_str().into())])
                    },
                );
                return;
            }
            if let Ok(p) = &adding.preview {
                let old = match &adding.incoming {
                    Incoming::NewVersion(old) => Some(&**old),
                    _ => None,
                };
                if let Some(check) = signature {
                    signature_result(ui, &p.version.to_string(), check, true);
                }
                preview(ui, p, &origin, old, &mut adding.protected);
            }
        });
        let add = choice == Some(crate::app::Choice::Action(0));
        if add {
            self.added_at = Some(std::time::Instant::now());
            let protected: Vec<String> = adding
                .protected
                .iter()
                .filter(|(_, t)| *t)
                .map(|(f, _)| f.clone())
                .collect();
            actions.push(match &adding.origin {
                Origin::File {
                    zip,
                    for_id: Some(id),
                } => TemplateAction::NewVersion {
                    id: id.clone(),
                    zip: zip.clone(),
                    protected,
                    anyway,
                },
                Origin::File { zip, for_id: None } => TemplateAction::Add {
                    zip: zip.clone(),
                    protected,
                    anyway,
                },
                Origin::Link { .. } => TemplateAction::AddLink { protected },
            });
        }
        if choice == Some(crate::app::Choice::Cancel)
            && matches!(adding.origin, Origin::Link { .. })
        {
            actions.push(TemplateAction::DropLinkPreview);
        }
        if add || choice == Some(crate::app::Choice::Cancel) {
            self.adding = None;
        }
    }
}

/// What the user decided about a request for a new version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestChoice {
    Template(TemplateAction),
    /// Zapnout git for the project (`github/R12`).
    InitGit(PathBuf),
}

impl TemplatesPanel {
    /// Requests for new versions of templates among the waiting requests
    /// of the main window (`templates/R11`, ui.md §Hlavní okno).
    pub fn requests(
        &mut self,
        ui: &mut egui::Ui,
        requests: &[crate::template_updates::UpdateRequest],
        choices: &mut Vec<RequestChoice>,
    ) {
        self.ticked
            .retain(|f, _| requests.iter().any(|r| &r.folder == f));
        for r in requests {
            let ticked = self.ticked.entry(r.folder.clone()).or_default();
            egui::Frame::group(ui.style()).show(ui, |ui| {
                request_item(ui, r, ticked, choices);
            });
        }
    }
}

/// One request: project, template, origin, versions, changes, protected
/// files with the box, Potvrdit and Odmítnout.
pub fn request_item(
    ui: &mut egui::Ui,
    r: &crate::template_updates::UpdateRequest,
    ticked: &mut bool,
    choices: &mut Vec<RequestChoice>,
) {
    let origin = match &r.host {
        None => tr("templates-origin-file"),
        Some(host) => tr_args("templates-origin-link", &[("host", host.as_str().into())]),
    };
    ui.heading(tr_args(
        "template-request-title",
        &[
            ("project", r.project.as_str().into()),
            ("template", r.template.as_str().into()),
        ],
    ));
    ui.label(tr_args(
        "template-request-versions",
        &[
            ("applied", r.applied.as_str().into()),
            ("newest", r.newest.as_str().into()),
            ("missing", r.missing.join(", ").into()),
            ("origin", origin.into()),
        ],
    ));
    egui::CollapsingHeader::new(tr("template-request-changes"))
        .id_salt(("template-request", &r.folder))
        .show(ui, |ui| {
            for c in &r.changes {
                ui.strong(tr_args(
                    "template-request-version",
                    &[("version", c.version.as_str().into())],
                ));
                if let Some(check) = c.signature {
                    signature_result(ui, &c.version, check, false);
                }
                match &c.migration {
                    Some(text) => {
                        ui.label(text);
                    }
                    None => {
                        ui.weak(tr("template-request-no-instructions"));
                    }
                }
                for (key, files) in [
                    ("template-request-added", &c.added),
                    ("template-request-changed", &c.changed),
                    ("template-request-removed", &c.removed),
                ] {
                    if files.is_empty() {
                        continue;
                    }
                    let list = files.join(", ");
                    ui.label(match key {
                        "template-request-added" => {
                            tr_args("template-request-added", &[("files", list.into())])
                        }
                        "template-request-changed" => {
                            tr_args("template-request-changed", &[("files", list.into())])
                        }
                        _ => tr_args("template-request-removed", &[("files", list.into())]),
                    });
                }
            }
        });
    if !r.protected.is_empty() {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            tr_args(
                "template-request-protected",
                &[("files", r.protected.join(", ").into())],
            ),
        );
        ui.checkbox(ticked, tr("template-request-protected-confirm"));
    }
    // The warnings stay visible with the changes folded (`templates/R15`).
    for c in &r.changes {
        if let Some(warning) = c.warning() {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr_args(
                    "template-signature-version-warning",
                    &[
                        ("version", c.version.as_str().into()),
                        ("warning", warning.into()),
                    ],
                ),
            );
        }
    }
    if let Some(e) = &r.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    let anyway = r.needs_anyway();
    ui.horizontal_wrapped(|ui| {
        let clicked = if anyway {
            ui.add(crate::style::danger_button(
                ui,
                &tr("template-signature-accept-anyway"),
            ))
            .clicked()
        } else {
            ui.button(tr("template-request-confirm")).clicked()
        };
        if clicked {
            choices.push(RequestChoice::Template(TemplateAction::Confirm {
                folder: r.folder.clone(),
                protected: *ticked,
                anyway,
            }));
        }
        if ui.button(tr("request-deny")).clicked() {
            choices.push(RequestChoice::Template(TemplateAction::Deny {
                folder: r.folder.clone(),
            }));
        }
        if r.no_git && ui.button(tr("detail-init-git")).clicked() {
            choices.push(RequestChoice::InitGit(r.folder.clone()));
        }
    });
}

/// The result of checking the signature of a version; a version that waits
/// for the user gets the red warning (`templates/R15`).
fn signature_result(
    ui: &mut egui::Ui,
    version: &str,
    check: crate::templates::SignatureCheck,
    waiting: bool,
) {
    ui.label(tr_args(
        "template-signature-result",
        &[("version", version.into()), ("result", check.text().into())],
    ));
    if waiting && let Some(warning) = check.warning() {
        ui.colored_label(ui.visuals().error_fg_color, warning);
    }
}

/// The name, version, origin, what it updates and the tree of the zip
/// (`templates/R2`).
fn preview(
    ui: &mut egui::Ui,
    p: &Preview,
    origin: &str,
    old: Option<&ProjectTemplate>,
    protected: &mut [(String, bool)],
) {
    ui.heading(&p.name);
    ui.label(tr_args(
        "templates-preview-about",
        &[
            ("version", p.version.to_string().into()),
            ("origin", origin.into()),
        ],
    ));
    if let Some(old) = old {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            tr_args(
                "templates-updates",
                &[
                    ("name", old.name.as_str().into()),
                    ("version", old.version.as_str().into()),
                ],
            ),
        );
    }
    ui.label(tr_args(
        "templates-content",
        &[
            ("files", p.files.into()),
            ("size", size_text(p.bytes).into()),
        ],
    ));
    crate::app::scroll_area(ui.ctx())
        .id_salt("template-tree")
        .max_height(200.0)
        .show(ui, |ui| {
            for item in &p.tree {
                if item.is_dir {
                    ui.label(format!("{}/", item.path));
                } else {
                    ui.label(format!("{}  {}", item.path, size_text(item.size)));
                }
            }
            if p.more > 0 {
                ui.weak(tr_args("templates-more", &[("count", p.more.into())]));
            }
        });
    if !protected.is_empty() {
        ui.colored_label(ui.visuals().warn_fg_color, tr("templates-protected"));
        for (file, take) in protected {
            ui.checkbox(take, file.as_str());
        }
    }
}

/// "zapracováno x z n" of a migration in progress (§Zapracování): n the
/// versions confirmed at its start, x those of them already applied.
fn migration_progress(link: &crate::store::TemplateLink) -> (usize, usize) {
    let pending = link.pending_versions.len();
    let total = link.confirmed_count.max(pending);
    (total - pending, total)
}

/// Lines of `old` and `new` marked `' '`, `'-'` or `'+'` (longest common
/// subsequence; template files are small).
pub fn line_diff(old: &str, new: &str) -> Vec<(char, String)> {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    if a.len().saturating_mul(b.len()) > 4_000_000 {
        let mut out: Vec<(char, String)> = a.iter().map(|l| ('-', (*l).to_owned())).collect();
        out.extend(b.iter().map(|l| ('+', (*l).to_owned())));
        return out;
    }
    let mut lcs = vec![vec![0u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lcs[i][j] = if a[i] == b[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            out.push((' ', a[i].to_owned()));
            i += 1;
            j += 1;
        } else if j < b.len() && (i == a.len() || lcs[i][j + 1] >= lcs[i + 1][j]) {
            out.push(('+', b[j].to_owned()));
            j += 1;
        } else {
            out.push(('-', a[i].to_owned()));
            i += 1;
        }
    }
    out
}

/// State of the Šablona card of a project detail.
#[derive(Default)]
pub struct DetailCard {
    ticked: bool,
    /// Porovnat: the path and the version shown against the present file.
    comparing: Option<(String, String)>,
}

/// The present file and the file of the version, as text.
fn compare_texts(
    templates: &Templates,
    folder: &std::path::Path,
    template_id: &str,
    path: &str,
    version: &str,
) -> (String, String) {
    let present = std::fs::read(path.split('/').fold(folder.to_owned(), |f, c| f.join(c)))
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let new = crate::templates::Version::parse(version)
        .and_then(|v| templates.version_zip(template_id, &v))
        .and_then(|z| crate::templates::contents(&z).ok())
        .and_then(|mut c| c.remove(path))
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    (present, new)
}

impl DetailCard {
    /// Oddíl Šablona (ui.md §Detail projektu, `templates/R13`, `templates/R14`):
    /// name, applied version, Zkontrolovat novou verzi and one state.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        folder: &std::path::Path,
        link: &crate::store::TemplateLink,
        requests: &[crate::template_updates::UpdateRequest],
        actions: &mut Vec<RequestChoice>,
    ) {
        let Ok(dir) = crate::access::templates_dir() else {
            return;
        };
        self.show_in(ui, &Templates { dir }, folder, link, requests, actions);
    }

    fn show_in(
        &mut self,
        ui: &mut egui::Ui,
        templates: &Templates,
        folder: &std::path::Path,
        link: &crate::store::TemplateLink,
        requests: &[crate::template_updates::UpdateRequest],
        actions: &mut Vec<RequestChoice>,
    ) {
        let template = templates.get(&link.template_id);
        ui.heading(tr("template-detail-title"));
        let name = template
            .as_ref()
            .map(|t| t.name.clone())
            .or_else(|| (!link.template_name.is_empty()).then(|| link.template_name.clone()))
            .unwrap_or_else(|| link.template_id.clone());
        ui.label(tr_args(
            "template-detail-applied",
            &[
                ("name", name.into()),
                ("version", link.applied_version.as_str().into()),
            ],
        ));
        let Some(template) = template else {
            ui.colored_label(ui.visuals().warn_fg_color, tr("template-status-removed"));
            return;
        };
        if template.source == Source::Url && ui.button(tr("template-detail-check")).clicked() {
            actions.push(RequestChoice::Template(TemplateAction::Check {
                folder: folder.to_owned(),
            }));
        }
        let request = requests.iter().find(|r| r.folder == folder);
        if !link.pending_versions.is_empty() {
            let (done, total) = migration_progress(link);
            ui.label(tr_args(
                "template-detail-migrating",
                &[
                    ("done", done.into()),
                    ("total", total.into()),
                    ("versions", link.pending_versions.join(", ").into()),
                ],
            ));
        } else if let Some(r) = request {
            ui.colored_label(ui.visuals().warn_fg_color, tr("template-detail-waiting"));
            request_item(ui, r, &mut self.ticked, actions);
        } else if crate::template_updates::file_version_waits(&template, link) {
            // From the data, not from a request in memory (U-128): after a
            // restart or Odmítnout the accepted version still waits;
            // Zobrazit změny asks the core for the request with Potvrdit.
            ui.colored_label(ui.visuals().warn_fg_color, tr("template-detail-waiting"));
            if ui.button(tr("template-request-changes")).clicked() {
                actions.push(RequestChoice::Template(TemplateAction::Check {
                    folder: folder.to_owned(),
                }));
            }
        } else if let Some(problem) = template.source_problem() {
            ui.colored_label(ui.visuals().warn_fg_color, problem);
        } else {
            ui.label(tr("template-detail-up-to-date"));
        }
        for note in &link.notes {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    tr_args(
                        "template-detail-kept",
                        &[
                            ("path", note.path.as_str().into()),
                            ("version", note.version.as_str().into()),
                        ],
                    ),
                );
                if ui.button(tr("template-detail-compare")).clicked() {
                    self.comparing = Some((note.path.clone(), note.version.clone()));
                }
            });
        }
        if let Some((path, version)) = self.comparing.clone() {
            let (present, new) =
                compare_texts(templates, folder, &link.template_id, &path, &version);
            let open = crate::app::dialog(ui.ctx(), "template-compare", &path, |ui| {
                ui.label(tr_args(
                    "template-compare-about",
                    &[("version", version.as_str().into())],
                ));
                crate::app::scroll_area(ui.ctx())
                    .id_salt("template-compare-lines")
                    .max_height(400.0)
                    .show(ui, |ui| {
                        for (mark, line) in line_diff(&present, &new) {
                            let text = egui::RichText::new(format!("{mark} {line}")).monospace();
                            match mark {
                                '+' => ui.colored_label(egui::Color32::from_rgb(0, 140, 60), text),
                                '-' => ui.colored_label(ui.visuals().error_fg_color, text),
                                _ => ui.label(text),
                            };
                        }
                    });
            });
            if !open {
                self.comparing = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_progress_counts_applied_of_confirmed() {
        let link = crate::store::TemplateLink {
            template_id: "t".into(),
            applied_version: "2".into(),
            template_name: String::new(),
            pending_versions: vec!["3".into(), "4".into()],
            confirmed_count: 3,
            protected_confirmed: false,
            saved_state: None,
            notes: Vec::new(),
        };
        assert_eq!(migration_progress(&link), (1, 3));
        let text = crate::i18n::tr_args(
            "template-detail-migrating",
            &[
                ("done", 1.into()),
                ("total", 3.into()),
                ("versions", "3, 4".into()),
            ],
        );
        assert!(text.contains('1') && text.contains("3, 4"), "{text}");
    }
    use crate::templates::testing;

    fn texts_of(panel: &mut TemplatesPanel) -> String {
        let ctx = egui::Context::default();
        let mut texts = String::new();
        for _ in 0..2 {
            texts.clear();
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut actions = Vec::new();
                    panel.adding_dialog(ui.ctx(), &mut actions);
                });
            });
            for shape in output.shapes {
                if let egui::epaint::Shape::Text(t) = shape.shape {
                    texts.push_str(t.galley.text());
                    texts.push('\n');
                }
            }
        }
        texts
    }

    #[test]
    fn dialog_shows_name_version_origin_tree_and_what_it_updates() {
        // Criterion 3 and 5: the window says what it adds before adding.
        crate::i18n::apply(Some("cs"));
        let dir = tempfile::tempdir().unwrap();
        let templates = Templates {
            dir: dir.path().join("data"),
        };
        let v1 = testing::template_zip(dir.path(), testing::ID, "1.0", &[("index.html", "<h1>")]);
        let mut panel = TemplatesPanel::default();
        panel.open_zip(&templates, v1.clone());
        let texts = texts_of(&mut panel);
        assert!(texts.contains("Web"), "{texts}");
        assert!(texts.contains("Verze 1.0 ze souboru"), "{texts}");
        assert!(texts.contains("index.html"), "{texts}");
        templates
            .accept_file(&v1, vec![], false, 1_767_225_600)
            .unwrap();
        let v2 = testing::template_zip(dir.path(), testing::ID, "1.1", &[("index.html", "<h2>")]);
        panel.open_zip(&templates, v2);
        let texts = texts_of(&mut panel);
        assert!(
            texts.contains("Nová verze šablony Web, dosud 1.0"),
            "{texts}"
        );
        panel.open_zip(&templates, v1);
        let texts = texts_of(&mut panel);
        assert!(texts.contains("Verze 1.0 není novější než 1.0"), "{texts}");
        // From a link only the host is shown (criterion 6).
        let preview = crate::templates::inspect(&testing::template_zip(
            dir.path(),
            "00000000-0000-4000-8000-000000000001",
            "2",
            &[("a", "b")],
        ));
        panel.open_link(&templates, "kurz.example.cz".into(), preview);
        let texts = texts_of(&mut panel);
        assert!(texts.contains("z odkazu kurz.example.cz"), "{texts}");
        assert!(!texts.contains("TAJNE"), "{texts}");
    }

    #[test]
    fn a_pasted_link_goes_to_the_core_and_the_window_keeps_nothing_of_it() {
        // templates/R10: the window hands the link over and downloads nothing.
        crate::i18n::apply(Some("cs"));
        let dir = tempfile::tempdir().unwrap();
        let templates = Templates {
            dir: dir.path().join("data"),
        };
        let link = "https://kurz.example.cz/web?token=TAJNE";
        let mut panel = TemplatesPanel {
            link: format!("  {link} "),
            ..TemplatesPanel::default()
        };
        let action = panel.hand_link();
        assert_eq!(
            action,
            Some(TemplateAction::PreviewLink {
                link: Hidden(link.into())
            })
        );
        assert!(panel.link.is_empty() && panel.fetching);
        // While the core reads, nothing more is handed over.
        assert_eq!(panel.hand_link(), None);
        let preview = crate::templates::inspect(&testing::template_zip(
            dir.path(),
            "00000000-0000-4000-8000-000000000001",
            "2",
            &[("a", "b")],
        ))
        .unwrap();
        panel.link_previewed(
            &templates,
            Ok(crate::template_updates::LinkPreview {
                host: "kurz.example.cz".into(),
                preview,
            }),
        );
        assert!(!panel.fetching);
        let texts = texts_of(&mut panel);
        assert!(texts.contains("z odkazu kurz.example.cz"), "{texts}");
        // Přidat carries no link: the core adds what it downloaded.
        let add = serde_json::to_string(&TemplateAction::AddLink { protected: vec![] }).unwrap();
        assert!(!add.contains("TAJNE") && !add.contains("https"), "{add}");
        // The window has no code that reads a link.
        let code = include_str!("templates_ui.rs");
        let code = &code[..code.find("#[cfg(test)]").unwrap()];
        for reading in [
            "fetch_newest",
            "template_source::list",
            "template_source::download",
            "thread::spawn",
            "Https",
        ] {
            assert!(!code.contains(reading), "{reading}");
        }
    }

    /// U-129: Nahrát novou verzi has its own title and refusal, and a
    /// refused version shows only the reason and Zrušit.
    #[test]
    fn a_refused_new_version_says_so_without_the_preview() {
        crate::i18n::apply(Some("cs"));
        let dir = tempfile::tempdir().unwrap();
        let templates = Templates {
            dir: dir.path().join("data"),
        };
        let v1 = testing::template_zip(dir.path(), testing::ID, "1.0", &[("index.html", "<h1>")]);
        templates.accept_file(&v1, vec![], false, 1).unwrap();
        let other = testing::template_zip(
            dir.path(),
            "00000000-0000-4000-8000-000000000001",
            "2.0",
            &[("AGENTS.md", "x")],
        );
        for (zip, reason) in [(other, tr("template-other")), (v1.clone(), String::new())] {
            let mut panel = TemplatesPanel::default();
            panel.open_file(&templates, zip, Some(testing::ID.into()));
            let texts = texts_of(&mut panel);
            assert!(texts.contains(&tr("templates-new-version")), "{texts}");
            assert!(!texts.contains(&tr("templates-add")), "{texts}");
            assert!(texts.contains("Novou verzi nejde nahrát: "), "{texts}");
            assert!(texts.contains(&reason), "{texts}");
            assert!(!texts.contains("nejde přidat"), "{texts}");
            for absent in ["AGENTS.md", "index.html"] {
                assert!(!texts.contains(absent), "{absent}: {texts}");
            }
            assert!(texts.contains(&tr("cancel")), "{texts}");
        }
    }

    /// U-128: an accepted version above the applied one waits for the user
    /// in the detail also without a request in memory (after a restart).
    #[test]
    fn the_detail_says_a_file_version_waits_without_a_request() {
        crate::i18n::apply(Some("cs"));
        let dir = tempfile::tempdir().unwrap();
        let templates = Templates {
            dir: dir.path().join("data"),
        };
        for v in ["1.0", "1.2"] {
            let zip = testing::template_zip(dir.path(), testing::ID, v, &[("a", v)]);
            templates.accept_file(&zip, vec![], false, 1).unwrap();
        }
        let folder = dir.path().join("web");
        let draw = |link: &crate::store::TemplateLink, click: bool| {
            let ctx = egui::Context::default();
            let mut card = DetailCard::default();
            let (mut texts, mut actions, mut at) = (String::new(), Vec::new(), None);
            for frame in 0..4 {
                let mut input = egui::RawInput::default();
                if let (true, Some(at)) = (click, at) {
                    input.events = match frame {
                        2 => vec![
                            egui::Event::PointerMoved(at),
                            egui::Event::PointerButton {
                                pos: at,
                                button: egui::PointerButton::Primary,
                                pressed: true,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                        3 => vec![egui::Event::PointerButton {
                            pos: at,
                            button: egui::PointerButton::Primary,
                            pressed: false,
                            modifiers: egui::Modifiers::NONE,
                        }],
                        _ => vec![],
                    };
                }
                texts.clear();
                let output = ctx.run(input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        card.show_in(ui, &templates, &folder, link, &[], &mut actions);
                    });
                });
                for shape in output.shapes {
                    if let egui::epaint::Shape::Text(t) = shape.shape {
                        if t.galley.text() == tr("template-request-changes") {
                            at = Some(t.visual_bounding_rect().center());
                        }
                        texts.push_str(t.galley.text());
                        texts.push('\n');
                    }
                }
            }
            (texts, actions)
        };
        let mut link = crate::store::TemplateLink {
            template_id: testing::ID.into(),
            applied_version: "1.0".into(),
            ..Default::default()
        };
        let (texts, actions) = draw(&link, true);
        assert!(texts.contains(&tr("template-detail-waiting")), "{texts}");
        assert!(
            !texts.contains(&tr("template-detail-up-to-date")),
            "{texts}"
        );
        assert_eq!(
            actions,
            [RequestChoice::Template(TemplateAction::Check {
                folder: folder.clone()
            })]
        );
        link.applied_version = "1.2".into();
        let (texts, _) = draw(&link, false);
        assert!(texts.contains(&tr("template-detail-up-to-date")), "{texts}");
        // U-131: after the removal the detail names the template, not its id.
        link.template_name = "Web firmy".into();
        templates.remove(testing::ID, None).unwrap();
        let (texts, _) = draw(&link, false);
        assert!(texts.contains("Web firmy"), "{texts}");
        assert!(!texts.contains(testing::ID), "{texts}");
        assert!(texts.contains(&tr("template-status-removed")), "{texts}");
    }
}
