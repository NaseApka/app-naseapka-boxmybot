//! New versions of templates for projects made from them (spec
//! features/templates/templates.md §Kontrola a nabídka verze, §Zapracování,
//! `templates/R11`–`templates/R14`): the check, the request in the main
//! window, the confirmation that saves the state and the step-by-step
//! migration the agent reports through MCP.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::store::{State, TemplateLink, TemplateNote};
use crate::template_source::{self as source, Fetch, SourceError};
use crate::templates::{ProjectTemplate, SignatureCheck, Source, SourceState, Templates, Version};

/// What the core works with; tests give their own.
#[derive(Clone)]
pub struct Ctx {
    pub templates_dir: PathBuf,
    pub state: PathBuf,
    pub vault: Option<Arc<dyn crate::vault::Vault>>,
    pub fetch: Arc<dyn Fetch>,
}

impl Ctx {
    /// The data of the app, the credential store and HTTPS.
    pub fn real() -> Result<Self, String> {
        Ok(Self {
            templates_dir: crate::access::templates_dir()?,
            state: crate::store::state_path()?,
            vault: crate::vault::open().ok(),
            fetch: Arc::new(source::Https::default()),
        })
    }

    pub fn templates(&self) -> Templates {
        Templates {
            dir: self.templates_dir.clone(),
        }
    }

    /// The link of a template; never leaves the core (`templates/R10`).
    pub fn link(&self, template_id: &str) -> Option<String> {
        let bytes = self
            .vault
            .as_ref()?
            .get(&crate::templates::link_item(template_id))
            .ok()??;
        String::from_utf8(bytes).ok()
    }

    pub fn set_link(&self, template_id: &str, link: &str) -> Result<(), String> {
        self.vault
            .as_ref()
            .ok_or_else(crate::project_secrets::unavailable)?
            .set(&crate::templates::link_item(template_id), link.as_bytes())
    }
}

/// The state of the template of a project, as `check_template_update` says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    UpToDate,
    AwaitingUser,
    MigrationPending,
    InvalidLink,
    Unavailable,
    NoTemplate,
    TemplateRemoved,
}

impl Status {
    /// `check_template_update` for a failed check (`templates/R14`): a
    /// link of another template and a missing link are `invalid_link`,
    /// a faulty version is `unavailable`.
    pub fn of_error(e: &SourceError) -> Self {
        match e {
            SourceError::InvalidLink | SourceError::OtherTemplate { .. } | SourceError::NoLink => {
                Self::InvalidLink
            }
            SourceError::Unavailable | SourceError::BadVersion { .. } => Self::Unavailable,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::UpToDate => "up_to_date",
            Self::AwaitingUser => "awaiting_user",
            Self::MigrationPending => "migration_pending",
            Self::InvalidLink => "invalid_link",
            Self::Unavailable => "unavailable",
            Self::NoTemplate => "no_template",
            Self::TemplateRemoved => "template_removed",
        }
    }

    /// What the agent does next.
    pub fn hint(self) -> &'static str {
        match self {
            Self::UpToDate => "the project has the newest version of its template",
            Self::AwaitingUser => {
                "a new version waits for the user's confirmation in the BoxMyBot window; you get its content only after that"
            }
            Self::MigrationPending => {
                "the user confirmed a new version; call get_template_update and migrate the project version by version"
            }
            Self::InvalidLink => {
                "the link of the template no longer holds; the project stays as it is; only the user can paste a new link"
            }
            Self::Unavailable => {
                "the source of the template does not answer now; the app tries again at the next check"
            }
            Self::NoTemplate => "the project was not made from a template",
            Self::TemplateRemoved => {
                "the user removed the template from the list; no more versions come"
            }
        }
    }
}

/// Changes of one version against the previous one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionChanges {
    pub version: String,
    pub migration: Option<String>,
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
    /// The result of checking its signature (`templates/R15`).
    pub signature: Option<SignatureCheck>,
    /// Not yet accepted: from a link, after a version that needs the user.
    pub unaccepted: bool,
}

impl VersionChanges {
    /// The red warning of a version that waits for Přesto přijmout.
    pub fn warning(&self) -> Option<String> {
        self.signature
            .filter(|c| self.unaccepted && c.needs_user())
            .and_then(SignatureCheck::warning)
    }
}

/// `TemplateUpdateRequest`: a new version waiting for the user, only in the
/// memory of the core (entities.md).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateRequest {
    pub folder: PathBuf,
    pub project: String,
    pub template_id: String,
    pub template: String,
    /// The host of the link; `None` for a template from a file.
    pub host: Option<String>,
    pub applied: String,
    pub newest: String,
    /// Versions to migrate, lowest first.
    pub missing: Vec<String>,
    pub changes: Vec<VersionChanges>,
    /// Protected files of the missing versions (`projects/R16`).
    pub protected: Vec<String>,
    /// Why the confirmation failed, for the user.
    pub error: Option<String>,
    /// The project has no git; the window offers to turn it on.
    pub no_git: bool,
}

impl UpdateRequest {
    /// Some version has no signature of the author: the window offers
    /// Přesto přijmout instead of Potvrdit (`templates/R15`).
    pub fn needs_anyway(&self) -> bool {
        self.changes.iter().any(|c| c.warning().is_some())
    }
}

type Listener = Box<dyn Fn(Vec<UpdateRequest>) + Send + Sync>;

/// The requests of all projects; one at most for a project.
#[derive(Default)]
pub struct TemplateUpdates {
    requests: Mutex<BTreeMap<PathBuf, UpdateRequest>>,
    listener: Mutex<Option<Listener>>,
    checking: Mutex<BTreeSet<PathBuf>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn name_of(folder: &Path) -> String {
    folder
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn version(text: &str) -> Result<Version, String> {
    Version::parse(text).ok_or_else(|| format!("\"{text}\" is not a version of a template"))
}

impl TemplateUpdates {
    /// The one of the core.
    pub fn global() -> &'static Self {
        static ONE: OnceLock<TemplateUpdates> = OnceLock::new();
        ONE.get_or_init(Self::default)
    }

    /// Told every change of the requests (window, icon).
    pub fn set_listener(&self, listener: impl Fn(Vec<UpdateRequest>) + Send + Sync + 'static) {
        *lock(&self.listener) = Some(Box::new(listener));
        self.tell();
    }

    fn tell(&self) {
        if let Some(listener) = &*lock(&self.listener) {
            listener(self.open());
        }
    }

    pub fn open(&self) -> Vec<UpdateRequest> {
        lock(&self.requests).values().cloned().collect()
    }

    pub fn request(&self, folder: &Path) -> Option<UpdateRequest> {
        lock(&self.requests).get(folder).cloned()
    }

    fn put(&self, request: UpdateRequest) {
        let changed = {
            let mut requests = lock(&self.requests);
            let old = requests.insert(request.folder.clone(), request.clone());
            old.as_ref() != Some(&request)
        };
        if changed {
            self.tell();
        }
    }

    fn drop_request(&self, folder: &Path) {
        if lock(&self.requests).remove(folder).is_some() {
            self.tell();
        }
    }

    /// The project's data went to another folder (Připojit k): its request
    /// follows with the new name (U-138).
    pub fn moved(&self, from: &Path, to: &Path) {
        let mut requests = lock(&self.requests);
        let Some(mut request) = requests.remove(from) else {
            return;
        };
        request.folder = to.to_owned();
        request.project = name_of(to);
        requests.insert(to.to_owned(), request);
        drop(requests);
        self.tell();
    }

    /// Odmítnout: nothing changes; the next check asks again.
    pub fn deny(&self, folder: &Path) {
        self.drop_request(folder);
    }

    /// The template was removed: its requests go (`templates/R8`).
    pub fn template_removed(&self, template_id: &str) {
        let before = lock(&self.requests).len();
        lock(&self.requests).retain(|_, r| r.template_id != template_id);
        if lock(&self.requests).len() != before {
            self.tell();
        }
    }

    /// The state without asking the source (`get_environment`).
    pub fn status(&self, ctx: &Ctx, folder: &Path) -> Status {
        let Ok(state) = State::load(&ctx.state) else {
            return Status::Unavailable;
        };
        let Some(link) = state.project(folder).and_then(|p| p.template.clone()) else {
            return Status::NoTemplate;
        };
        let Some(template) = ctx.templates().get(&link.template_id) else {
            return Status::TemplateRemoved;
        };
        if !link.pending_versions.is_empty() {
            return Status::MigrationPending;
        }
        if self.request(folder).is_some() {
            return Status::AwaitingUser;
        }
        if template.source != Source::Url {
            // From the data, not from a request in memory (U-128): an
            // accepted version above the applied one waits for the user.
            return if file_version_waits(&template, &link) {
                Status::AwaitingUser
            } else {
                Status::UpToDate
            };
        }
        if ctx.link(&template.template_id).is_none() {
            return Status::InvalidLink;
        }
        match template.source_state {
            SourceState::InvalidLink | SourceState::OtherTemplate | SourceState::NoLink => {
                Status::InvalidLink
            }
            SourceState::Unavailable | SourceState::BadVersion => Status::Unavailable,
            SourceState::Ok => Status::UpToDate,
        }
    }

    /// Looks for a newer version (`templates/R11`): from the link it reads
    /// the list and downloads the missing versions; from a file it compares
    /// the accepted versions. A newer one makes the request.
    pub fn check(&self, ctx: &Ctx, folder: &Path) -> Status {
        if !lock(&self.checking).insert(folder.to_owned()) {
            return self.status(ctx, folder);
        }
        let status = self.check_now(ctx, folder);
        lock(&self.checking).remove(folder);
        // The window repaints on a message: a check that changed only the
        // state of the source (a link answering 404) must reach an open
        // detail too, not only a changed request (U-132).
        self.tell();
        status
    }

    fn check_now(&self, ctx: &Ctx, folder: &Path) -> Status {
        let Ok(state) = State::load(&ctx.state) else {
            return Status::Unavailable;
        };
        let Some(link) = state.project(folder).and_then(|p| p.template.clone()) else {
            self.drop_request(folder);
            return Status::NoTemplate;
        };
        let templates = ctx.templates();
        let Some(template) = templates.get(&link.template_id) else {
            self.drop_request(folder);
            return Status::TemplateRemoved;
        };
        if !link.pending_versions.is_empty() {
            self.drop_request(folder);
            return Status::MigrationPending;
        }
        let Ok(applied) = version(&link.applied_version) else {
            return Status::Unavailable;
        };
        let (template, unaccepted) = if template.source == Source::Url {
            match refresh(ctx, &template, &applied) {
                Ok(t) => t,
                Err(e) => {
                    note_source(&e);
                    self.drop_request(folder);
                    return Status::of_error(&e);
                }
            }
        } else {
            (template, Vec::new())
        };
        let missing: Vec<Version> = templates
            .stored_versions(&template.template_id)
            .into_iter()
            .filter(|v| v > &applied)
            .filter(|v| template.latest().is_some_and(|l| v <= &l) || unaccepted.contains(v))
            .collect();
        if missing.is_empty() {
            self.drop_request(folder);
            return Status::UpToDate;
        }
        let request = build_request(&templates, folder, &template, &applied, &missing);
        let error = self.request(folder).and_then(|r| r.error);
        self.put(UpdateRequest { error, ..request });
        Status::AwaitingUser
    }

    /// Potvrdit (`templates/R12`): the missing zips are there, the present
    /// state is saved to return to, then the migration waits for the agent.
    /// A failure keeps the request with the reason.
    pub async fn confirm(
        &self,
        ctx: &Ctx,
        folder: &Path,
        protected_confirmed: bool,
        anyway: bool,
        git: &dyn crate::git_changes::Git,
        today: (String, String),
    ) -> Result<(), String> {
        let request = self.prepare(ctx, folder, anyway)?;
        self.finish(ctx, &request, protected_confirmed, git, today)
            .await
    }

    /// Potvrdit failed after the first part (Linux, the state): the request
    /// keeps the reason, so the user sees why nothing happened (U-127).
    pub fn fail(&self, folder: &Path, reason: &str) {
        if let Some(mut r) = self.request(folder) {
            r.error = Some(reason.to_owned());
            self.put(r);
        }
    }

    fn failed(&self, request: &UpdateRequest, reason: String, no_git: bool) -> String {
        let mut r = request.clone();
        r.error = Some(reason.clone());
        r.no_git = no_git;
        self.put(r);
        reason
    }

    /// The first part of Potvrdit, without Linux: git is there and the zips
    /// of all missing versions are downloaded.
    /// Versions without the author's signature are accepted only with
    /// `anyway`, Přesto přijmout (`templates/R15`).
    pub fn prepare(&self, ctx: &Ctx, folder: &Path, anyway: bool) -> Result<UpdateRequest, String> {
        let request = self
            .request(folder)
            .ok_or("the request is no longer open")?;
        if request.needs_anyway() && !anyway {
            return Err(self.failed(
                &request,
                crate::i18n::tr("template-signature-needs-user"),
                false,
            ));
        }
        if !folder.join(".git").exists() {
            return Err(self.failed(&request, crate::i18n::tr("template-no-git"), true));
        }
        let Some(template) = ctx.templates().get(&request.template_id) else {
            self.drop_request(folder);
            return Err(crate::i18n::tr("template-status-removed"));
        };
        if let Err(e) = ensure_zips(ctx, &template, &request.missing) {
            note_source(&e);
            return Err(self.failed(&request, e.text(), false));
        }
        if request.changes.iter().any(|c| c.unaccepted) {
            // Checked again over the zips on this computer: what the user
            // accepted is what is migrated.
            let templates = ctx.templates();
            let applied = version(&request.applied)?;
            let missing: Vec<Version> = request
                .missing
                .iter()
                .filter_map(|v| Version::parse(v))
                .collect();
            let chain = verify_chain(&templates, &template, &applied, &missing);
            if chain
                .checks
                .iter()
                .any(|(_, c, unaccepted)| *unaccepted && c.needs_user())
                && !anyway
            {
                return Err(self.failed(
                    &request,
                    crate::i18n::tr("template-signature-needs-user"),
                    false,
                ));
            }
            if let Some((v, preview, size)) = chain.newest {
                templates.update(&template.template_id, |t| {
                    t.version = v.to_string();
                    t.name = preview.name.clone();
                    t.size = size;
                    t.public_key = chain.key.clone();
                })?;
            }
        }
        Ok(request)
    }

    /// The second part: the state is saved, the migration starts.
    pub async fn finish(
        &self,
        ctx: &Ctx,
        request: &UpdateRequest,
        protected_confirmed: bool,
        git: &dyn crate::git_changes::Git,
        today: (String, String),
    ) -> Result<(), String> {
        let folder = &request.folder;
        let message = crate::i18n::tr_args(
            "template-saved-state",
            &[
                ("name", request.template.as_str().into()),
                ("version", request.newest.as_str().into()),
            ],
        );
        let changes = crate::git_changes::Changes::new(git, today.0, today.1);
        let saved = match changes.save_before(&message).await {
            Ok(commit) => commit,
            Err(e) => {
                crate::logbook::failure(
                    crate::logbook::Component::Templates,
                    "state_not_saved",
                    "templates/save_state",
                )
                .detail(&e)
                .log();
                let reason = crate::i18n::tr_args("template-save-failed", &[("reason", e.into())]);
                return Err(self.failed(request, reason, false));
            }
        };
        let missing = request.missing.clone();
        crate::store::change_state(&ctx.state, |s| {
            let link = s
                .project_mut(folder)?
                .template
                .as_mut()
                .ok_or("the project has no template")?;
            link.confirmed_count = missing.len();
            link.pending_versions = missing;
            link.protected_confirmed = protected_confirmed;
            link.saved_state = Some(saved);
            Ok(())
        })?;
        self.drop_request(folder);
        Ok(())
    }
}

fn note_source(e: &SourceError) {
    crate::logbook::warning(
        crate::logbook::Component::Templates,
        "source_failed",
        "templates/source",
    )
    .detail(e.code())
    .log();
}

/// Reads the list of the link and downloads the versions above `applied`
/// that are missing; the entry of the template gets the newest version and
/// the result of the check.
///
/// Each version above the accepted one is checked in order against the key
/// remembered after the previous one (`templates/R15`): versions signed by
/// the author are accepted; from the first that needs the user on, they are
/// returned unaccepted and offered in the request.
fn refresh(
    ctx: &Ctx,
    template: &ProjectTemplate,
    applied: &Version,
) -> Result<(ProjectTemplate, Vec<Version>), SourceError> {
    let templates = ctx.templates();
    let id = template.template_id.clone();
    let now = crate::project_access::now();
    let mark = |e: Option<&SourceError>| {
        let _ = templates.update(&id, |t| {
            t.source_state = match e {
                None => SourceState::Ok,
                Some(SourceError::InvalidLink) => SourceState::InvalidLink,
                Some(SourceError::OtherTemplate { .. }) => SourceState::OtherTemplate,
                Some(SourceError::NoLink) => SourceState::NoLink,
                Some(SourceError::BadVersion { .. }) => SourceState::BadVersion,
                Some(SourceError::Unavailable) => SourceState::Unavailable,
            };
            (t.bad_version, t.bad_reason) = match e {
                Some(SourceError::BadVersion { version, reason }) => {
                    (Some(version.clone()), Some(reason.clone()))
                }
                _ => (None, None),
            };
            t.checked_at = Some(now);
        });
    };
    let result = (|| {
        // Without a stored link nothing is tried (`templates/R14`).
        let link = ctx.link(&id).ok_or(SourceError::NoLink)?;
        let list = source::list(ctx.fetch.as_ref(), &link)?;
        if list.id != id {
            return Err(SourceError::OtherTemplate {
                name: template.name.clone(),
            });
        }
        let mut above: Vec<(Version, crate::templates::Preview, u64)> = Vec::new();
        for entry in &list.versions {
            let stored = templates.version_zip(&id, &entry.version);
            let wanted = &entry.version >= applied;
            if !wanted {
                continue;
            }
            let path = match stored {
                Some(path) => path,
                None => {
                    let work = templates.versions_dir(&id);
                    let (bytes, _) = source::download(ctx.fetch.as_ref(), entry, &id, &work)?;
                    templates
                        .store_version(&id, &entry.version, &bytes)
                        .map_err(|_| SourceError::Unavailable)?
                }
            };
            if template.latest().is_none_or(|l| entry.version > l) {
                let preview =
                    crate::templates::inspect(&path).map_err(|reason| SourceError::BadVersion {
                        version: entry.version.to_string(),
                        reason,
                    })?;
                let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                above.push((entry.version.clone(), preview, size));
            }
        }
        Ok(above)
    })();
    match result {
        Ok(above) => {
            mark(None);
            let mut key = template.public_key.clone();
            let mut accepted = None;
            let mut unaccepted = Vec::new();
            for (v, preview, size) in above {
                let check = crate::templates::check_signature(&preview, &key);
                if !unaccepted.is_empty() || check.needs_user() {
                    unaccepted.push(v);
                } else {
                    key = check.next_key(&key, &preview.public_key);
                    accepted = Some((v, preview, size));
                }
            }
            if let Some((v, preview, size)) = accepted {
                let _ = templates.update(&id, |t| {
                    t.version = v.to_string();
                    t.name = preview.name.clone();
                    t.size = size;
                    t.public_key = key.clone();
                });
            }
            Ok((
                templates.get(&id).unwrap_or_else(|| template.clone()),
                unaccepted,
            ))
        }
        Err(e) => {
            mark(Some(&e));
            Err(e)
        }
    }
}

/// Downloads zips of versions missing on this computer, one by one, out of
/// the project folder (`projects/R15`).
fn ensure_zips(
    ctx: &Ctx,
    template: &ProjectTemplate,
    versions: &[String],
) -> Result<(), SourceError> {
    let templates = ctx.templates();
    let id = &template.template_id;
    let wanted: Vec<Version> = versions.iter().filter_map(|v| Version::parse(v)).collect();
    if wanted
        .iter()
        .all(|v| templates.version_zip(id, v).is_some())
    {
        return Ok(());
    }
    if template.source != Source::Url {
        return Err(SourceError::Unavailable);
    }
    let link = ctx.link(id).ok_or(SourceError::NoLink)?;
    let list = source::list(ctx.fetch.as_ref(), &link)?;
    if list.id != *id {
        return Err(SourceError::OtherTemplate {
            name: template.name.clone(),
        });
    }
    for v in wanted {
        if templates.version_zip(id, &v).is_some() {
            continue;
        }
        let entry = list.entry(&v).ok_or(SourceError::Unavailable)?;
        let (bytes, _) =
            source::download(ctx.fetch.as_ref(), entry, id, &templates.versions_dir(id))?;
        templates
            .store_version(id, &v, &bytes)
            .map_err(|_| SourceError::Unavailable)?;
    }
    Ok(())
}

fn files_of(templates: &Templates, id: &str, v: &Version) -> Option<BTreeMap<String, Vec<u8>>> {
    templates
        .version_zip(id, v)
        .and_then(|p| crate::templates::contents(&p).ok())
}

fn is_protected(path: &str) -> bool {
    let parts: Vec<String> = path.split('/').map(str::to_owned).collect();
    crate::protected::by_name(&parts)
}

fn build_request(
    templates: &Templates,
    folder: &Path,
    template: &ProjectTemplate,
    applied: &Version,
    missing: &[Version],
) -> UpdateRequest {
    let id = &template.template_id;
    let mut previous = files_of(templates, id, applied);
    let mut changes = Vec::new();
    let mut protected = BTreeSet::new();
    let chain = verify_chain(templates, template, applied, missing);
    for v in missing {
        let files = files_of(templates, id, v).unwrap_or_default();
        let migration = templates
            .version_zip(id, v)
            .and_then(|p| crate::templates::inspect(&p).ok())
            .and_then(|p| p.migration);
        let before = previous.clone().unwrap_or_default();
        let checked = chain.checks.iter().find(|(cv, _, _)| cv == v);
        let mut c = VersionChanges {
            version: v.to_string(),
            migration,
            signature: checked.map(|(_, c, _)| *c),
            unaccepted: checked.is_some_and(|(_, _, u)| *u),
            ..Default::default()
        };
        for (path, bytes) in &files {
            match before.get(path) {
                None => c.added.push(path.clone()),
                Some(old) if old != bytes => c.changed.push(path.clone()),
                Some(_) => continue,
            }
            if is_protected(path) {
                protected.insert(path.clone());
            }
        }
        c.removed = before
            .keys()
            .filter(|p| !files.contains_key(*p))
            .cloned()
            .collect();
        changes.push(c);
        previous = Some(files);
    }
    UpdateRequest {
        folder: folder.to_owned(),
        project: name_of(folder),
        template_id: id.clone(),
        template: template.name.clone(),
        host: (template.source == Source::Url).then(|| template.host.clone().unwrap_or_default()),
        applied: applied.to_string(),
        newest: missing.last().map(ToString::to_string).unwrap_or_default(),
        missing: missing.iter().map(ToString::to_string).collect(),
        changes,
        protected: protected.into_iter().collect(),
        error: None,
        no_git: false,
    }
}

/// Signatures of the missing versions, in order (`templates/R15`).
struct Chain {
    /// Version, result, and whether it is above the accepted version.
    checks: Vec<(Version, SignatureCheck, bool)>,
    /// The key remembered once all are accepted.
    key: String,
    /// The newest version above the accepted one, with its zip's size.
    newest: Option<(Version, crate::templates::Preview, u64)>,
}

/// Checks each missing version against the key remembered after the
/// previous one. Versions already accepted are checked from the key of the
/// applied version's zip, for the window only; versions above the accepted
/// one from the remembered key of the template.
fn verify_chain(
    templates: &Templates,
    template: &ProjectTemplate,
    applied: &Version,
    missing: &[Version],
) -> Chain {
    let id = &template.template_id;
    let inspect = |v: &Version| {
        templates
            .version_zip(id, v)
            .and_then(|p| crate::templates::inspect(&p).ok().map(|x| (x, p)))
    };
    let latest = template.latest();
    let mut key = inspect(applied)
        .map(|(p, _)| p.public_key)
        .unwrap_or_else(|| template.public_key.clone());
    let mut chain = Chain {
        checks: Vec::new(),
        key: template.public_key.clone(),
        newest: None,
    };
    let mut above = false;
    for v in missing {
        let unaccepted = latest.as_ref().is_none_or(|l| v > l);
        if unaccepted && !above {
            above = true;
            key = template.public_key.clone();
        }
        let Some((preview, path)) = inspect(v) else {
            chain
                .checks
                .push((v.clone(), SignatureCheck::Unsigned, unaccepted));
            continue;
        };
        let check = crate::templates::check_signature(&preview, &key);
        key = check.next_key(&key, &preview.public_key);
        chain.checks.push((v.clone(), check, unaccepted));
        if unaccepted {
            chain.key = key.clone();
            let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            chain.newest = Some((v.clone(), preview, size));
        }
    }
    chain
}

/// Kind of a file of the version on turn (`get_template_update`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Added,
    Removed,
    UnchangedByUser,
    ChangedByUser,
    Protected,
}

impl Kind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Removed => "removed",
            Self::UnchangedByUser => "unchanged_by_user",
            Self::ChangedByUser => "changed_by_user",
            Self::Protected => "protected",
        }
    }
}

fn read_project(folder: &Path, path: &str) -> Option<Vec<u8>> {
    let target = path.split('/').fold(folder.to_owned(), |f, c| f.join(c));
    std::fs::read(target).ok()
}

/// The files of `version` against `previous` and the project folder; files
/// the same in both versions are left out (§Zapracování).
pub fn compare(
    previous: Option<&BTreeMap<String, Vec<u8>>>,
    next: &BTreeMap<String, Vec<u8>>,
    folder: &Path,
) -> Vec<(String, Kind)> {
    let empty = BTreeMap::new();
    let before = previous.unwrap_or(&empty);
    let mut out = Vec::new();
    for (path, bytes) in next {
        let old = before.get(path);
        if old == Some(bytes) {
            continue;
        }
        let kind = if is_protected(path) {
            Kind::Protected
        } else {
            let present = read_project(folder, path);
            match (old, present) {
                // Without the previous version the user's file is kept.
                (None, Some(p)) if previous.is_none() && &p == bytes => continue,
                (None, Some(_)) if previous.is_none() => Kind::ChangedByUser,
                (None, _) => Kind::Added,
                (Some(old), Some(p)) if &p == old => Kind::UnchangedByUser,
                (Some(_), _) => Kind::ChangedByUser,
            }
        };
        out.push((path.clone(), kind));
    }
    for path in before.keys().filter(|p| !next.contains_key(*p)) {
        out.push((path.clone(), Kind::Removed));
    }
    out.sort();
    out
}

fn link_of(state: &State, folder: &Path) -> Result<TemplateLink, String> {
    state
        .project(folder)
        .and_then(|p| p.template.clone())
        .ok_or_else(|| {
            "the project was not made from a template; check_template_update says no_template"
                .to_owned()
        })
}

const NOTHING: &str = "nothing to migrate: the user has not confirmed a new version of the template; call check_template_update";

/// `get_template_update`: the version on turn, only after the user confirmed.
pub fn update(ctx: &Ctx, folder: &Path) -> Result<Value, String> {
    let state = State::load(&ctx.state)?;
    let link = link_of(&state, folder)?;
    let next = link.pending_versions.first().ok_or(NOTHING)?;
    let templates = ctx.templates();
    let name = templates
        .get(&link.template_id)
        .map(|t| t.name)
        .unwrap_or_default();
    let next_v = version(next)?;
    let zip = templates
        .version_zip(&link.template_id, &next_v)
        .ok_or_else(|| format!("the zip of version {next} is missing on this computer; ask the user to confirm the version again in the BoxMyBot window"))?;
    let preview = crate::templates::inspect(&zip)?;
    let files = crate::templates::contents(&zip)?;
    let previous = files_of(
        &templates,
        &link.template_id,
        &version(&link.applied_version)?,
    );
    let list: Vec<Value> = compare(previous.as_ref(), &files, folder)
        .into_iter()
        .map(|(path, kind)| json!({"path": path, "kind": kind.id()}))
        .collect();
    Ok(json!({
        "template_id": link.template_id,
        "template": name,
        "applied_version": link.applied_version,
        "version": next,
        "pending_versions": link.pending_versions,
        "instructions": preview.migration.unwrap_or_default(),
        "files": list,
        "rules": MIGRATION_RULE,
        "next_step": format!("read the template's files with read_template_file (version {next}, or {} for the previous one), write the project's files with write_file or edit_file, then call complete_template_version with version {next}", link.applied_version),
    }))
}

/// The rule for the agent (`mcp/R16`), in the instructions too.
pub const MIGRATION_RULE: &str = "unchanged_by_user: replace with the new content; changed_by_user: merge so that the user's changes are not lost, and ask the user when unsure; added: create; removed: delete unless the instructions or the user say otherwise; protected: the app writes it itself after complete_template_version, only if the user confirmed it";

/// `read_template_file`: a file of a stored version of the project's
/// template, the applied or a pending one.
pub fn read_file(ctx: &Ctx, folder: &Path, wanted: &str, path: &str) -> Result<Vec<u8>, String> {
    let state = State::load(&ctx.state)?;
    let link = link_of(&state, folder)?;
    let v = version(wanted)?;
    let known = std::iter::once(&link.applied_version)
        .chain(&link.pending_versions)
        .any(|k| Version::parse(k).as_ref() == Some(&v));
    if !known {
        return Err(format!(
            "version {wanted} is not the applied version {} nor a pending one",
            link.applied_version
        ));
    }
    let zip = ctx
        .templates()
        .version_zip(&link.template_id, &v)
        .ok_or_else(|| {
            format!("version {wanted} of the template is not stored on this computer")
        })?;
    let clean = path.trim().trim_start_matches("./").replace('\\', "/");
    crate::templates::contents(&zip)?
        .remove(&clean)
        .ok_or_else(|| format!("version {wanted} of the template has no file {clean}"))
}

/// `complete_template_version` (`templates/R13`): writes confirmed protected
/// files of the version (not those the user changed), moves the applied
/// version and drops it from the pending ones.
pub fn complete(ctx: &Ctx, folder: &Path, done: &str) -> Result<Value, String> {
    let state = State::load(&ctx.state)?;
    let link = link_of(&state, folder)?;
    let next = link.pending_versions.first().ok_or(NOTHING)?.clone();
    if version(done)? != version(&next)? {
        return Err(format!(
            "version {next} is on turn; migrate and complete it first"
        ));
    }
    let templates = ctx.templates();
    let next_v = version(&next)?;
    let files = files_of(&templates, &link.template_id, &next_v)
        .ok_or_else(|| format!("the zip of version {next} is missing on this computer"))?;
    let previous = files_of(
        &templates,
        &link.template_id,
        &version(&link.applied_version)?,
    );
    let (mut written, mut kept) = (Vec::new(), Vec::new());
    for (path, kind) in compare(previous.as_ref(), &files, folder) {
        if kind != Kind::Protected || !link.protected_confirmed {
            continue;
        }
        let old = previous.as_ref().and_then(|p| p.get(&path));
        let present = read_project(folder, &path);
        let untouched = match (old, &present) {
            (_, None) => true,
            (Some(old), Some(p)) => p == old,
            (None, Some(_)) => false,
        };
        if untouched {
            crate::templates::write_protected(folder, &path, &files[&path])?;
            written.push(path);
        } else {
            kept.push(path);
        }
    }
    let name = templates.get(&link.template_id).map(|t| t.name.clone());
    let remaining = crate::store::change_state(&ctx.state, |s| {
        let link = s
            .project_mut(folder)?
            .template
            .as_mut()
            .ok_or("the project has no template")?;
        link.applied_version = next.clone();
        if let Some(name) = &name {
            link.template_name.clone_from(name);
        }
        link.pending_versions.remove(0);
        link.notes.retain(|n| !kept.contains(&n.path));
        link.notes.extend(kept.iter().map(|p| TemplateNote {
            path: p.clone(),
            version: next.clone(),
        }));
        if link.pending_versions.is_empty() {
            link.protected_confirmed = false;
            link.confirmed_count = 0;
        }
        Ok(link.pending_versions.clone())
    })?;
    crate::backup_side::poke_changed();
    let mut answer = json!({
        "applied_version": next,
        "pending_versions": remaining,
        "status": if remaining.is_empty() { "up_to_date" } else { "migration_pending" },
    });
    if !written.is_empty() {
        answer["protected_written"] = written.into();
    }
    if !kept.is_empty() {
        answer["protected_kept"] = kept.into();
        answer["note"] = "the user changed these protected files; the app kept them and shows the user the new version to compare".into();
    }
    if !remaining.is_empty() {
        answer["next_step"] = "call get_template_update for the next version".into();
    }
    Ok(answer)
}

/// Versions each template must keep for the projects of this computer
/// (§Uložené verze): the applied ones and those above them.
pub fn needed(state: &State, templates: &Templates) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for link in state.projects.iter().filter_map(|p| p.template.as_ref()) {
        let entry = out.entry(link.template_id.clone()).or_default();
        entry.insert(link.applied_version.clone());
        entry.extend(link.pending_versions.iter().cloned());
        if let Some(applied) = Version::parse(&link.applied_version) {
            for v in templates.stored_versions(&link.template_id) {
                if v > applied {
                    entry.insert(v.to_string());
                }
            }
        }
    }
    out
}

/// At the start: zips no project needs go (§Uložené verze).
pub fn clean_at_start(ctx: &Ctx) {
    let templates = ctx.templates();
    let result = State::load(&ctx.state).and_then(|s| templates.clean(&needed(&s, &templates)));
    if let Err(e) = result {
        crate::logbook::warning(
            crate::logbook::Component::Templates,
            "versions_not_cleaned",
            "templates/clean",
        )
        .detail(&e)
        .log();
    }
}

/// The template was removed (`templates/R8`): requests go, migrations in
/// progress end; applied versions and the link of projects stay.
pub fn removed(ctx: &Ctx, template_id: &str) -> Result<(), String> {
    removed_in(&ctx.state, template_id)
}

/// [`removed`] with the state file.
pub fn removed_in(state: &Path, template_id: &str) -> Result<(), String> {
    TemplateUpdates::global().template_removed(template_id);
    crate::store::change_state(state, |s| {
        for p in &mut s.projects {
            if let Some(link) = p.template.as_mut().filter(|l| l.template_id == template_id) {
                link.pending_versions.clear();
                link.protected_confirmed = false;
                link.confirmed_count = 0;
            }
        }
        Ok(())
    })
}

/// Adds a template from a link (`templates/R10`): the list, the newest
/// version, then the link into the credential store.
pub fn add_link(
    ctx: &Ctx,
    link: &str,
    confirmed_protected: Vec<String>,
    now: u64,
) -> Result<ProjectTemplate, String> {
    let slot = PreviewSlot::default();
    preview_link(ctx, &slot, link)?;
    add_previewed(ctx, &slot, confirmed_protected, now)
}

/// A template from a link read by the core for the window (`templates/R10`):
/// the link, the downloaded newest version and its preview. Only
/// [`LinkPreview`] without the link goes to the window.
pub struct PendingLink {
    link: String,
    bytes: Vec<u8>,
    preview: crate::templates::Preview,
}

/// The one preview of a link the window shows.
pub type PreviewSlot = Mutex<Option<PendingLink>>;

/// The preview of the core, for [`crate::background::template_action`].
pub fn preview_slot() -> &'static PreviewSlot {
    static SLOT: PreviewSlot = Mutex::new(None);
    &SLOT
}

/// What the window gets for a pasted link: no link, only its host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkPreview {
    pub host: String,
    pub preview: crate::templates::Preview,
}

/// The core reads the list and the newest version of a link, checks them
/// and keeps them in `slot` until Přidat or Zrušit (`templates/R10`).
pub fn preview_link(ctx: &Ctx, slot: &PreviewSlot, link: &str) -> Result<LinkPreview, String> {
    let link = link.trim();
    *lock(slot) = None;
    let (bytes, preview) = fetch_newest(ctx, link)?;
    let shown = LinkPreview {
        host: source::host(link),
        preview: preview.clone(),
    };
    *lock(slot) = Some(PendingLink {
        link: link.to_owned(),
        bytes,
        preview,
    });
    Ok(shown)
}

/// Zrušit in the preview: the core forgets the link and the version.
pub fn drop_preview(slot: &PreviewSlot) {
    *lock(slot) = None;
}

/// Přidat: the version downloaded for the preview is stored, then the link;
/// nothing is downloaded again.
pub fn add_previewed(
    ctx: &Ctx,
    slot: &PreviewSlot,
    confirmed_protected: Vec<String>,
    now: u64,
) -> Result<ProjectTemplate, String> {
    let PendingLink {
        link,
        bytes,
        preview,
    } = lock(slot)
        .take()
        .ok_or_else(|| SourceError::Unavailable.text())?;
    let templates = ctx.templates();
    if let Some(old) = templates.get(&preview.template_id) {
        return Err(crate::i18n::tr_args(
            "template-already-added",
            &[("name", old.name.as_str().into())],
        ));
    }
    ctx.set_link(&preview.template_id, &link)?;
    templates.store_version(&preview.template_id, &preview.version, &bytes)?;
    let entry = ProjectTemplate {
        template_id: preview.template_id.clone(),
        name: preview.name.clone(),
        version: preview.version.to_string(),
        public_key: preview.public_key.clone(),
        source: Source::Url,
        size: bytes.len() as u64,
        added_at: now,
        protected_paths_confirmed: confirmed_protected
            .into_iter()
            .filter(|p| preview.protected.contains(p))
            .collect(),
        source_state: SourceState::Ok,
        bad_version: None,
        bad_reason: None,
        checked_at: Some(now),
        host: Some(source::host(&link)),
    };
    templates.put(entry.clone())?;
    Ok(entry)
}

/// The list and the newest zip of a link, for the preview and adding.
pub fn fetch_newest(ctx: &Ctx, link: &str) -> Result<(Vec<u8>, crate::templates::Preview), String> {
    source::check_link(link, ctx.fetch.loopback_http())?;
    let list = source::list(ctx.fetch.as_ref(), link).map_err(|e| e.text())?;
    let newest = list
        .newest()
        .ok_or_else(|| SourceError::Unavailable.text())?;
    let work = ctx.templates_dir.join("templates");
    source::download(ctx.fetch.as_ref(), newest, &list.id, &work).map_err(|e| e.text())
}

/// Vložit nový odkaz (`templates/R14`): the same `id` is checked now.
pub fn replace_link(ctx: &Ctx, template_id: &str, link: &str) -> Result<(), String> {
    let link = link.trim();
    source::check_link(link, ctx.fetch.loopback_http())?;
    let list = source::list(ctx.fetch.as_ref(), link).map_err(|e| e.text())?;
    if list.id != template_id {
        let name = ctx
            .templates()
            .get(template_id)
            .map_or_else(|| template_id.to_owned(), |t| t.name);
        return Err(SourceError::OtherTemplate { name }.text());
    }
    ctx.set_link(template_id, link)?;
    let host = source::host(link);
    ctx.templates().update(template_id, |t| {
        t.source_state = SourceState::Ok;
        t.bad_version = None;
        t.bad_reason = None;
        t.host = Some(host);
    })
}

/// The link of a project after the shared settings changed it
/// (`templates/R13`, `backup/R7`): the template and the applied version come
/// from there, the rest stays of this computer.
pub fn merged_link(
    local: Option<TemplateLink>,
    shared: Option<(String, String)>,
) -> Option<TemplateLink> {
    let (template_id, applied) = shared?;
    match local {
        Some(mut link) if link.template_id == template_id => {
            if let Some(v) = Version::parse(&applied) {
                link.pending_versions
                    .retain(|p| Version::parse(p).is_some_and(|p| p > v));
                if link.pending_versions.is_empty() {
                    link.confirmed_count = 0;
                }
            }
            link.applied_version = applied;
            Some(link)
        }
        _ => Some(TemplateLink {
            template_id,
            applied_version: applied,
            ..TemplateLink::default()
        }),
    }
}

/// A template from a file has an accepted version above the applied one
/// (`templates/R11`); the project or the detail knows it without a check.
pub fn file_version_waits(template: &ProjectTemplate, link: &TemplateLink) -> bool {
    template.source != Source::Url
        && link.pending_versions.is_empty()
        && match (template.latest(), Version::parse(&link.applied_version)) {
            (Some(latest), Some(applied)) => latest > applied,
            _ => false,
        }
}

/// After a new version from a file and at the start of the core: every
/// project of a template from a file is checked, without downloading
/// anything (`templates/R11`, U-128).
pub fn check_all(ctx: &Ctx) {
    check_all_in(ctx, TemplateUpdates::global());
}

pub fn check_all_in(ctx: &Ctx, updates: &TemplateUpdates) {
    let Ok(state) = State::load(&ctx.state) else {
        return;
    };
    let templates = ctx.templates();
    for p in &state.projects {
        let from_file = p
            .template
            .as_ref()
            .and_then(|l| templates.get(&l.template_id))
            .is_some_and(|t| t.source == Source::File);
        if from_file {
            updates.check(ctx, &p.path);
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::templates::testing::{AUTHOR, ID, public, template_zip, template_zip_with};
    use std::collections::HashMap;

    /// Answers of a source by address: status, content type, body.
    pub type Answers = HashMap<String, (u16, String, Vec<u8>)>;
    #[derive(Default)]
    pub struct FakeFetch(pub Mutex<Answers>);

    impl Fetch for FakeFetch {
        fn get(&self, url: &str, _: u64) -> Result<source::Fetched, SourceError> {
            match lock(&self.0).get(url).cloned() {
                Some((200, t, body)) => Ok(source::Fetched {
                    content_type: Some(t),
                    body,
                }),
                Some((401 | 403 | 404 | 410, _, _)) => Err(SourceError::InvalidLink),
                _ => Err(SourceError::Unavailable),
            }
        }
    }

    /// Git on this computer, instead of Linux.
    pub struct HostGit(pub PathBuf);

    impl crate::git_changes::Git for HostGit {
        fn git(&self, args: Vec<String>) -> crate::git_changes::Running<'_> {
            let dir = self.0.clone();
            Box::pin(async move { Ok(host_git(&dir, &args)) })
        }
    }

    pub fn host_git(dir: &Path, args: &[String]) -> crate::git_changes::Out {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_AUTHOR_NAME", "u")
            .env("GIT_AUTHOR_EMAIL", "u@boxmybot.invalid")
            .env("GIT_COMMITTER_NAME", "u")
            .env("GIT_COMMITTER_EMAIL", "u@boxmybot.invalid")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("HOME", dir)
            .output()
            .unwrap();
        crate::git_changes::Out {
            code: out.status.code().map(|c| c as u32),
            stdout: String::from_utf8_lossy(&out.stdout).into(),
            stderr: String::from_utf8_lossy(&out.stderr).into(),
        }
    }

    fn git(dir: &Path, line: &str) -> String {
        let args: Vec<String> = line.split(' ').map(str::to_owned).collect();
        host_git(dir, &args).stdout
    }

    fn block<T>(f: impl std::future::Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(f)
    }

    /// Version, files and instructions of a published version.
    pub type Published<'a> = (&'a str, &'a [(&'a str, &'a str)], Option<&'a str>);

    pub const LINK: &str = "https://kurz.example.cz/sablony/web?token=TAJNY-TOKEN";

    pub struct World {
        pub dir: tempfile::TempDir,
        pub ctx: Ctx,
        pub fetch: Arc<FakeFetch>,
        pub project: PathBuf,
        pub updates: TemplateUpdates,
    }

    impl World {
        /// A template in version 1.0 and a project made from it with git.
        pub fn new(source: Source, files: &[(&str, &str)]) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let fetch = Arc::new(FakeFetch::default());
            let ctx = Ctx {
                templates_dir: dir.path().join("data"),
                state: dir.path().join("state.yaml"),
                vault: Some(Arc::new(crate::vault::Memory::default())),
                fetch: fetch.clone(),
            };
            let zip = template_zip_with(dir.path(), ID, "1.0", files, AUTHOR, Some(AUTHOR));
            let templates = ctx.templates();
            templates.accept_file(&zip, vec![], false, 1).unwrap();
            if source == Source::Url {
                ctx.set_link(ID, LINK).unwrap();
                templates
                    .update(ID, |t| {
                        t.source = Source::Url;
                        t.host = Some(source::host(LINK));
                    })
                    .unwrap();
            }
            let project = dir.path().join("root/web");
            std::fs::create_dir_all(&project).unwrap();
            crate::access::fill_from_template(&templates, &ctx.state, &project, ID).unwrap();
            git(&project, "add -A");
            git(&project, "commit -q -m first");
            Self {
                dir,
                ctx,
                fetch,
                project,
                updates: TemplateUpdates::default(),
            }
        }

        /// Publishes versions on the fake source.
        pub fn publish(&self, versions: &[Published<'_>]) {
            let signed: Vec<_> = versions
                .iter()
                .map(|p| (*p, AUTHOR, Some(AUTHOR)))
                .collect();
            self.publish_signed(&signed);
        }

        /// Publishes versions with `public_key` of the key `own`, signed by
        /// the key `signer` or unsigned (`templates/R15`).
        pub fn publish_signed(&self, versions: &[(Published<'_>, u8, Option<u8>)]) {
            let mut entries = Vec::new();
            for ((v, files, migration), own, signer) in versions {
                let mut all: Vec<(&str, &str)> = files.to_vec();
                if let Some(m) = migration {
                    all.push((crate::templates::MIGRATION, m));
                }
                let zip = template_zip_with(self.dir.path(), ID, v, &all, *own, *signer);
                let bytes = std::fs::read(zip).unwrap();
                let url = format!("https://kurz.example.cz/sablony/{v}.zip?t=TAJNY-TOKEN");
                entries.push(json!({"version": v, "url": format!("{v}.zip?t=TAJNY-TOKEN"), "sha256": source::sha256_hex(&bytes)}));
                lock(&self.fetch.0).insert(url, (200, "application/zip".into(), bytes));
            }
            let list = json!({"boxmybot_template_source": 1, "id": ID, "versions": entries});
            lock(&self.fetch.0).insert(
                LINK.into(),
                (
                    200,
                    "application/json".into(),
                    list.to_string().into_bytes(),
                ),
            );
        }

        pub fn link(&self) -> TemplateLink {
            State::load(&self.ctx.state)
                .unwrap()
                .project(&self.project)
                .unwrap()
                .template
                .clone()
                .unwrap()
        }

        fn confirm(&self, protected: bool) -> Result<(), String> {
            self.confirm_with(protected, false)
        }

        /// `anyway`: Přesto přijmout (`templates/R15`).
        fn confirm_with(&self, protected: bool, anyway: bool) -> Result<(), String> {
            let git = HostGit(self.project.clone());
            block(self.updates.confirm(
                &self.ctx,
                &self.project,
                protected,
                anyway,
                &git,
                ("2026-12-30".into(), "1200".into()),
            ))
        }
    }

    #[test]
    fn two_projects_from_one_template_have_its_content_git_and_version() {
        // Criterion 4 (templates/R1).
        crate::i18n::apply(Some("cs"));
        let w = World::new(Source::File, &[("index.html", "<h1>"), ("css/a.css", "x")]);
        let second = w.dir.path().join("root/api");
        std::fs::create_dir_all(&second).unwrap();
        let (_, message) =
            crate::access::fill_from_template(&w.ctx.templates(), &w.ctx.state, &second, ID)
                .unwrap();
        assert_eq!(
            message,
            crate::i18n::tr_args(
                "template-first-state",
                &[("name", "Web".into()), ("version", "1.0".into())]
            )
        );
        git(&second, "add -A");
        git(
            &second,
            &format!("commit -q -m {}", message.replace(' ', "_")),
        );
        for folder in [&w.project, &second] {
            assert!(folder.join("index.html").exists() && folder.join("css/a.css").exists());
            assert!(!folder.join(crate::templates::MANIFEST).exists());
            assert!(folder.join(".git").is_dir());
            assert_eq!(git(folder, "rev-list --count HEAD").trim(), "1");
            assert_eq!(git(folder, "tag"), "");
            let state = State::load(&w.ctx.state).unwrap();
            let link = state.project(folder).unwrap().template.clone().unwrap();
            assert_eq!(
                (link.template_id.as_str(), link.applied_version.as_str()),
                (ID, "1.0")
            );
        }
    }

    #[test]
    fn a_new_version_makes_a_request_odmitnout_changes_nothing_and_it_comes_again() {
        // Criterion 7 (templates/R11).
        crate::i18n::apply(Some("cs"));
        let w = World::new(Source::Url, &[("a.txt", "1"), ("b.txt", "b")]);
        w.publish(&[
            ("1.0", &[("a.txt", "1"), ("b.txt", "b")], None),
            (
                "1.1",
                &[("a.txt", "2"), ("c.txt", "c")],
                Some("Rename b to c."),
            ),
        ]);
        let before = std::fs::read(&w.ctx.state).unwrap();
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        let r = w.updates.request(&w.project).unwrap();
        assert_eq!(r.host.as_deref(), Some("kurz.example.cz"));
        assert_eq!((r.applied.as_str(), r.newest.as_str()), ("1.0", "1.1"));
        assert_eq!(r.changes[0].migration.as_deref(), Some("Rename b to c."));
        assert_eq!(r.changes[0].added, ["c.txt"]);
        assert_eq!(r.changes[0].changed, ["a.txt"]);
        assert_eq!(r.changes[0].removed, ["b.txt"]);
        // The agent learns only that a request waits.
        assert_eq!(w.updates.status(&w.ctx, &w.project), Status::AwaitingUser);
        assert!(update(&w.ctx, &w.project).is_err());
        w.updates.deny(&w.project);
        assert!(w.updates.request(&w.project).is_none());
        assert_eq!(std::fs::read(&w.ctx.state).unwrap(), before);
        assert_eq!(
            std::fs::read_to_string(w.project.join("a.txt")).unwrap(),
            "1"
        );
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        assert!(w.updates.request(&w.project).is_some());
    }

    /// Criterion 15 from a link (`templates/R15`): versions signed by the
    /// remembered key are accepted without a warning, a new `public_key`
    /// signed by the previous key changes the key for the next versions.
    #[test]
    fn signed_versions_from_a_link_are_accepted_and_the_key_changes() {
        crate::i18n::apply(Some("cs"));
        let f: &[(&str, &str)] = &[("a.txt", "1")];
        let w = World::new(Source::Url, f);
        w.publish_signed(&[
            (("1.0", f, None), AUTHOR, Some(AUTHOR)),
            (("1.1", f, None), AUTHOR, Some(AUTHOR)),
            (("1.2", f, None), 2, Some(AUTHOR)),
            (("1.3", f, None), 2, Some(2)),
        ]);
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        let t = w.ctx.templates().get(ID).unwrap();
        assert_eq!((t.version.as_str(), t.public_key), ("1.3", public(2)));
        let r = w.updates.request(&w.project).unwrap();
        assert_eq!(r.missing, ["1.1", "1.2", "1.3"]);
        assert!(!r.needs_anyway());
        assert!(
            r.changes
                .iter()
                .all(|c| c.signature == Some(SignatureCheck::Author) && !c.unaccepted)
        );
        w.confirm(false).unwrap();
        assert_eq!(w.link().pending_versions, ["1.1", "1.2", "1.3"]);
        // A later version with the old key is no longer the author's.
        w.publish_signed(&[(("1.4", f, None), AUTHOR, Some(AUTHOR))]);
        w.updates.check(&w.ctx, &w.project);
        assert_eq!(w.ctx.templates().get(ID).unwrap().version, "1.3");
    }

    /// Criterion 16 from a link: a version without a signature or with
    /// another key waits for Přesto přijmout, with its own red warning; it
    /// comes again after Odmítnout; Potvrdit (also by the agent's side) does
    /// not accept it (`templates/R15`).
    #[test]
    fn unsigned_or_other_key_versions_from_a_link_wait_for_accept_anyway() {
        crate::i18n::apply(Some("cs"));
        let f: &[(&str, &str)] = &[("a.txt", "1")];
        let w = World::new(Source::Url, f);
        w.publish_signed(&[
            (("1.0", f, None), AUTHOR, Some(AUTHOR)),
            (("1.1", &[("a.txt", "2")], None), AUTHOR, None),
            (("1.2", &[("a.txt", "3")], None), AUTHOR, Some(AUTHOR)),
        ]);
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        // Not accepted: the template stays at 1.0 with its key.
        let t = w.ctx.templates().get(ID).unwrap();
        assert_eq!((t.version.as_str(), t.public_key), ("1.0", public(AUTHOR)));
        let r = w.updates.request(&w.project).unwrap();
        assert_eq!(r.missing, ["1.1", "1.2"]);
        assert!(r.needs_anyway());
        assert_eq!(
            r.changes[0].warning().as_deref(),
            Some(crate::i18n::tr("template-signature-unsigned-warning").as_str())
        );
        // 1.2 is checked against the key kept after an unsigned version.
        assert_eq!(r.changes[1].signature, Some(SignatureCheck::Author));
        assert!(r.changes[1].warning().is_none());
        // The agent only learns that the user decides.
        assert_eq!(w.updates.status(&w.ctx, &w.project), Status::AwaitingUser);
        assert!(update(&w.ctx, &w.project).is_err());
        assert!(w.confirm(false).is_err());
        assert!(w.link().pending_versions.is_empty());
        assert_eq!(w.ctx.templates().get(ID).unwrap().version, "1.0");
        // Odmítnout: offered again at the next check.
        w.updates.deny(&w.project);
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        assert!(w.updates.request(&w.project).unwrap().needs_anyway());
        // Přesto přijmout: accepted, the key of the author stays.
        w.confirm_with(false, true).unwrap();
        let t = w.ctx.templates().get(ID).unwrap();
        assert_eq!((t.version.as_str(), t.public_key), ("1.2", public(AUTHOR)));
        assert_eq!(w.link().pending_versions, ["1.1", "1.2"]);

        // Another key, and a file changed after signing.
        let w = World::new(Source::Url, f);
        w.publish_signed(&[
            (("1.0", f, None), AUTHOR, Some(AUTHOR)),
            (("1.1", f, None), 9, Some(9)),
            (("1.2", f, None), 9, Some(9)),
        ]);
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        let r = w.updates.request(&w.project).unwrap();
        assert_eq!(
            r.changes[0].warning().as_deref(),
            Some(crate::i18n::tr("template-signature-other-key-warning").as_str())
        );
        // After the other key, the next version is checked with it.
        assert_eq!(r.changes[1].signature, Some(SignatureCheck::Author));
        w.confirm_with(false, true).unwrap();
        assert_eq!(w.ctx.templates().get(ID).unwrap().public_key, public(9));
    }

    #[test]
    fn a_file_changed_after_signing_on_the_link_is_unsigned() {
        crate::i18n::apply(Some("cs"));
        let f: &[(&str, &str)] = &[("a.txt", "1")];
        let w = World::new(Source::Url, f);
        w.publish(&[("1.0", f, None), ("1.1", &[("a.txt", "2")], None)]);
        // The zip of 1.1 with a.txt changed, the signature kept.
        let url = "https://kurz.example.cz/sablony/1.1.zip?t=TAJNY-TOKEN";
        let signed = lock(&w.fetch.0).get(url).unwrap().2.clone();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(signed)).unwrap();
        let mut files = Vec::new();
        for i in 0..zip.len() {
            let mut e = zip.by_index(i).unwrap();
            let mut text = String::new();
            std::io::Read::read_to_string(&mut e, &mut text).unwrap();
            let name = e.name().unwrap().to_string();
            if name == "a.txt" {
                text = "changed".into();
            }
            files.push((name, text));
        }
        let borrowed: Vec<(&str, &str)> = files
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        let changed =
            crate::templates::testing::raw_zip(&w.dir.path().join("changed.zip"), &borrowed);
        let bytes = std::fs::read(changed).unwrap();
        let list = json!({"boxmybot_template_source": 1, "id": ID, "versions": [
            {"version": "1.1", "url": "1.1.zip?t=TAJNY-TOKEN", "sha256": source::sha256_hex(&bytes)}
        ]});
        lock(&w.fetch.0).insert(url.into(), (200, "application/zip".into(), bytes));
        lock(&w.fetch.0).insert(
            LINK.into(),
            (
                200,
                "application/json".into(),
                list.to_string().into_bytes(),
            ),
        );
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        let r = w.updates.request(&w.project).unwrap();
        assert_eq!(r.changes[0].signature, Some(SignatureCheck::Unsigned));
        assert!(r.needs_anyway());
        assert_eq!(w.ctx.templates().get(ID).unwrap().version, "1.0");
    }

    #[test]
    fn two_versions_are_migrated_in_order_and_the_saved_state_returns() {
        // Criterion 8 (templates/R12, templates/R13).
        crate::i18n::apply(Some("cs"));
        let w = World::new(
            Source::Url,
            &[("same.txt", "s1"), ("mine.txt", "m1"), ("keep.txt", "k")],
        );
        w.publish(&[
            (
                "1.0",
                &[("same.txt", "s1"), ("mine.txt", "m1"), ("keep.txt", "k")],
                None,
            ),
            (
                "1.1",
                &[("same.txt", "s2"), ("mine.txt", "m2"), ("keep.txt", "k")],
                Some("one"),
            ),
            (
                "1.2",
                &[
                    ("same.txt", "s3"),
                    ("mine.txt", "m2"),
                    ("keep.txt", "k"),
                    ("new.txt", "n"),
                ],
                Some("two"),
            ),
        ]);
        std::fs::write(w.project.join("mine.txt"), "user's").unwrap();
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        assert_eq!(
            w.updates.request(&w.project).unwrap().missing,
            ["1.1", "1.2"]
        );
        w.confirm(false).unwrap();
        let link = w.link();
        assert_eq!(link.pending_versions, ["1.1", "1.2"]);
        let saved = link.saved_state.clone().unwrap();
        assert_eq!(
            git(&w.project, &format!("log -1 --format=%s {saved}")).trim(),
            crate::i18n::tr_args(
                "template-saved-state",
                &[("name", "Web".into()), ("version", "1.2".into())]
            )
        );
        assert_eq!(
            w.updates.status(&w.ctx, &w.project),
            Status::MigrationPending
        );
        let first = update(&w.ctx, &w.project).unwrap();
        assert_eq!(first["version"], "1.1");
        assert_eq!(first["instructions"], "one");
        let kinds: Vec<(String, String)> = first["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                (
                    f["path"].as_str().unwrap().into(),
                    f["kind"].as_str().unwrap().into(),
                )
            })
            .collect();
        assert_eq!(
            kinds,
            [
                ("mine.txt".to_owned(), "changed_by_user".to_owned()),
                ("same.txt".to_owned(), "unchanged_by_user".to_owned())
            ]
        );
        assert_eq!(
            read_file(&w.ctx, &w.project, "1.0", "mine.txt").unwrap(),
            b"m1"
        );
        assert!(read_file(&w.ctx, &w.project, "1.2.0", "new.txt").is_ok());
        assert!(read_file(&w.ctx, &w.project, "0.9", "a").is_err());
        // Only the version on turn.
        assert!(
            complete(&w.ctx, &w.project, "1.2")
                .unwrap_err()
                .contains("1.1 is on turn")
        );
        std::fs::write(w.project.join("same.txt"), "s2").unwrap();
        let done = complete(&w.ctx, &w.project, "1.1").unwrap();
        assert_eq!(done["status"], "migration_pending");
        let second = update(&w.ctx, &w.project).unwrap();
        assert_eq!(second["version"], "1.2");
        std::fs::write(w.project.join("same.txt"), "s3").unwrap();
        std::fs::write(w.project.join("new.txt"), "n").unwrap();
        assert_eq!(
            complete(&w.ctx, &w.project, "1.2").unwrap()["status"],
            "up_to_date"
        );
        assert_eq!(w.link().applied_version, "1.2");
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::UpToDate);
        // Back to the saved state: the project as before the migration.
        let git_host = HostGit(w.project.clone());
        let changes =
            crate::git_changes::Changes::new(&git_host, "2026-12-30".into(), "1300".into());
        block(changes.restore_state(&saved)).unwrap();
        assert_eq!(
            std::fs::read_to_string(w.project.join("same.txt")).unwrap(),
            "s1"
        );
        assert_eq!(
            std::fs::read_to_string(w.project.join("mine.txt")).unwrap(),
            "user's"
        );
        assert!(!w.project.join("new.txt").exists());
    }

    #[test]
    fn protected_files_are_written_only_confirmed_and_not_over_the_users() {
        // Criterion 9 (templates/R11, templates/R12, projects/R16).
        crate::i18n::apply(Some("cs"));
        for confirmed in [false, true] {
            let w = World::new(Source::File, &[("a.txt", "1")]);
            // The user has their own tasks; a new settings file comes too.
            crate::templates::write_protected(&w.project, ".vscode/tasks.json", b"mine").unwrap();
            let v2 = template_zip(
                w.dir.path(),
                ID,
                "2",
                &[
                    ("a.txt", "1"),
                    (".vscode/tasks.json", "new"),
                    (".vscode/settings.json", "s"),
                ],
            );
            w.ctx
                .templates()
                .accept_file(&v2, vec![], false, 2)
                .unwrap();
            assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
            let r = w.updates.request(&w.project).unwrap();
            assert_eq!(r.protected, [".vscode/settings.json", ".vscode/tasks.json"]);
            w.confirm(confirmed).unwrap();
            let up = update(&w.ctx, &w.project).unwrap();
            assert!(
                up["files"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|f| f["kind"] == "protected")
            );
            let done = complete(&w.ctx, &w.project, "2").unwrap();
            assert_eq!(w.project.join(".vscode/settings.json").exists(), confirmed);
            assert_eq!(
                std::fs::read_to_string(w.project.join(".vscode/tasks.json")).unwrap(),
                "mine"
            );
            let notes = w.link().notes;
            if confirmed {
                assert_eq!(done["protected_kept"], json!([".vscode/tasks.json"]));
                assert_eq!(
                    notes,
                    [TemplateNote {
                        path: ".vscode/tasks.json".into(),
                        version: "2".into()
                    }]
                );
                let diff = crate::templates_ui::line_diff("mine", "new");
                assert_eq!(diff, [('+', "new".to_owned()), ('-', "mine".to_owned())]);
            } else {
                assert!(notes.is_empty());
            }
        }
    }

    #[test]
    fn without_git_the_migration_does_not_start() {
        // Criterion 13 (templates/R12, github/R12).
        crate::i18n::apply(Some("cs"));
        let w = World::new(Source::File, &[("a.txt", "1")]);
        std::fs::remove_dir_all(w.project.join(".git")).unwrap();
        let v2 = template_zip(w.dir.path(), ID, "2", &[("a.txt", "2")]);
        w.ctx
            .templates()
            .accept_file(&v2, vec![], false, 2)
            .unwrap();
        check_all_with(&w);
        let before = std::fs::read(&w.ctx.state).unwrap();
        let e = w.confirm(false).unwrap_err();
        assert!(e.contains("git"), "{e}");
        let r = w.updates.request(&w.project).unwrap();
        assert!(r.no_git && r.error.is_some());
        assert_eq!(std::fs::read(&w.ctx.state).unwrap(), before);
    }

    fn check_all_with(w: &World) {
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
    }

    /// U-128: the request lives only in memory; after a restart the
    /// accepted version above the applied one still waits (status from the
    /// data) and the check at the start of the core offers it again.
    #[test]
    fn a_file_version_waits_again_after_a_restart() {
        crate::i18n::apply(Some("cs"));
        let w = World::new(Source::File, &[("a.txt", "1")]);
        let v12 = template_zip(w.dir.path(), ID, "1.2", &[("a.txt", "2")]);
        w.ctx
            .templates()
            .new_version(ID, &v12, vec![], false, 2)
            .unwrap();
        check_all_in(&w.ctx, &w.updates);
        assert!(w.updates.request(&w.project).is_some());
        let restarted = TemplateUpdates::default();
        assert_eq!(restarted.status(&w.ctx, &w.project), Status::AwaitingUser);
        check_all_in(&w.ctx, &restarted);
        let r = restarted.request(&w.project).unwrap();
        assert_eq!((r.applied.as_str(), r.newest.as_str()), ("1.0", "1.2"));
        // A template from a file without a newer version is up to date.
        let other = World::new(Source::File, &[("a.txt", "1")]);
        assert_eq!(
            TemplateUpdates::default().status(&other.ctx, &other.project),
            Status::UpToDate
        );
    }

    #[test]
    fn a_request_follows_the_project_to_another_folder() {
        // U-138: Připojit k another folder renames the waiting request.
        let w = World::new(Source::Url, &[("a.txt", "1")]);
        w.publish(&[
            ("1.0", &[("a.txt", "1")], None),
            ("2", &[("a.txt", "2")], None),
        ]);
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        let to = w.project.with_file_name("proj1x");
        w.updates.moved(&w.project, &to);
        assert!(w.updates.request(&w.project).is_none());
        let r = w.updates.request(&to).unwrap();
        assert_eq!(
            (r.folder.as_path(), r.project.as_str()),
            (to.as_path(), "proj1x")
        );
    }

    #[test]
    fn a_check_without_a_new_request_still_tells_the_window() {
        // U-132: a link answering 404 changes only the source's state; the
        // open detail repaints on the message.
        let w = World::new(Source::Url, &[("a.txt", "1")]);
        let told = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counter = told.clone();
        w.updates.set_listener(move |_| {
            counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        });
        lock(&w.fetch.0).insert(LINK.into(), (404, String::new(), Vec::new()));
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::InvalidLink);
        assert!(told.load(std::sync::atomic::Ordering::SeqCst) >= 1);
    }

    #[test]
    fn invalid_link_and_unavailable_source_leave_the_project() {
        // Criterion 10 (templates/R14); also the texts never carry the link.
        crate::i18n::apply(Some("cs"));
        let w = World::new(Source::Url, &[("a.txt", "1")]);
        let before = std::fs::read(&w.ctx.state).unwrap();
        lock(&w.fetch.0).insert(LINK.into(), (403, String::new(), Vec::new()));
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::InvalidLink);
        let t = w.ctx.templates().get(ID).unwrap();
        assert_eq!(t.source_state, SourceState::InvalidLink);
        assert_eq!(
            SourceError::InvalidLink.text(),
            crate::i18n::tr("template-link-invalid")
        );
        lock(&w.fetch.0).insert(LINK.into(), (0, String::new(), Vec::new()));
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::Unavailable);
        assert_eq!(
            SourceError::Unavailable.text(),
            crate::i18n::tr("template-source-unavailable")
        );
        assert_eq!(std::fs::read(&w.ctx.state).unwrap(), before);
        // The next check tries again.
        w.publish(&[
            ("1.0", &[("a.txt", "1")], None),
            ("2", &[("a.txt", "2")], None),
        ]);
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        assert_eq!(
            w.ctx.templates().get(ID).unwrap().source_state,
            SourceState::Ok
        );
        let yaml = std::fs::read_to_string(w.ctx.templates_dir.join("templates.yaml")).unwrap();
        assert!(!yaml.contains("TAJNY") && !yaml.contains("token"), "{yaml}");
        // A version that does not match its sha256 is refused with the reason.
        let url = "https://kurz.example.cz/sablony/3.zip?t=TAJNY-TOKEN".to_owned();
        w.publish(&[
            ("1.0", &[("a.txt", "1")], None),
            ("3", &[("a.txt", "3")], None),
        ]);
        lock(&w.fetch.0).get_mut(&url).unwrap().2.push(0);
        let entry = source::list(w.fetch.as_ref(), LINK).unwrap();
        let e = source::download(w.fetch.as_ref(), entry.newest().unwrap(), ID, w.dir.path())
            .unwrap_err();
        assert!(
            e.text().contains("sha256") && !e.text().contains("TAJNY"),
            "{}",
            e.text()
        );
    }

    #[test]
    fn the_core_reads_a_link_for_the_preview_and_adds_it_without_downloading_again() {
        // templates/R10: preview in the core, no link to the window.
        crate::i18n::apply(Some("cs"));
        let w = World::new(Source::File, &[("a.txt", "1")]);
        let other = World::new(Source::File, &[("a.txt", "1")]);
        w.publish(&[("2", &[("a.txt", "2")], None)]);
        let slot = PreviewSlot::default();
        // The template is already in `w`; this data is empty.
        let ctx = Ctx {
            templates_dir: other.dir.path().join("fresh"),
            state: other.ctx.state.clone(),
            vault: Some(Arc::new(crate::vault::Memory::default())),
            fetch: w.fetch.clone(),
        };
        let shown = preview_link(&ctx, &slot, LINK).unwrap();
        assert_eq!(shown.host, "kurz.example.cz");
        assert_eq!(shown.preview.version.as_str(), "2");
        let json = serde_json::to_string(&shown).unwrap();
        assert!(!json.contains("TAJNY") && !json.contains("token"), "{json}");
        // Přidat: the source is gone, yet the downloaded version is added.
        lock(&w.fetch.0).clear();
        let added = add_previewed(&ctx, &slot, vec![], 5).unwrap();
        assert_eq!((added.version.as_str(), added.source), ("2", Source::Url));
        assert_eq!(ctx.link(ID).as_deref(), Some(LINK));
        assert!(
            ctx.templates()
                .version_zip(ID, &version("2").unwrap())
                .is_some()
        );
        assert!(lock(&slot).is_none());
        // Zrušit: the core forgets the preview.
        w.publish(&[("2", &[("a.txt", "2")], None)]);
        let ctx2 = Ctx {
            templates_dir: other.dir.path().join("fresh2"),
            ..ctx
        };
        preview_link(&ctx2, &slot, LINK).unwrap();
        drop_preview(&slot);
        assert!(add_previewed(&ctx2, &slot, vec![], 5).is_err());
        assert!(ctx2.templates().get(ID).is_none());
    }

    #[test]
    fn other_template_missing_link_and_faulty_version_have_their_own_texts() {
        // templates/R14.
        crate::i18n::apply(Some("cs"));
        let w = World::new(Source::Url, &[("a.txt", "1")]);
        let before = std::fs::read(&w.ctx.state).unwrap();
        // The link of another template.
        let list = json!({"boxmybot_template_source": 1, "id": "00000000-0000-4000-8000-000000000009", "versions": []});
        lock(&w.fetch.0).insert(
            LINK.into(),
            (
                200,
                "application/json".into(),
                list.to_string().into_bytes(),
            ),
        );
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::InvalidLink);
        let t = w.ctx.templates().get(ID).unwrap();
        assert_eq!(t.source_state, SourceState::OtherTemplate);
        assert!(t.wants_link());
        assert_eq!(
            t.source_problem().unwrap(),
            crate::i18n::tr_args("template-link-other", &[("name", "Web".into())])
        );
        assert_eq!(
            replace_link(&w.ctx, ID, LINK).unwrap_err(),
            crate::i18n::tr_args("template-link-other", &[("name", "Web".into())])
        );
        // A faulty version: the reason, the project stays, tried again.
        w.publish(&[
            ("1.0", &[("a.txt", "1")], None),
            ("2", &[("a.txt", "2")], None),
        ]);
        let url = "https://kurz.example.cz/sablony/2.zip?t=TAJNY-TOKEN".to_owned();
        lock(&w.fetch.0).get_mut(&url).unwrap().2.push(0);
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::Unavailable);
        assert_eq!(w.updates.status(&w.ctx, &w.project), Status::Unavailable);
        let t = w.ctx.templates().get(ID).unwrap();
        assert_eq!(t.source_state, SourceState::BadVersion);
        assert!(!t.wants_link());
        assert_eq!(
            t.source_problem().unwrap(),
            crate::i18n::tr_args(
                "template-version-bad",
                &[
                    ("version", "2".into()),
                    (
                        "reason",
                        crate::i18n::tr("template-sha-mismatch")
                            .trim_end_matches('.')
                            .into()
                    ),
                ],
            )
        );
        assert_eq!(std::fs::read(&w.ctx.state).unwrap(), before);
        w.publish(&[
            ("1.0", &[("a.txt", "1")], None),
            ("2", &[("a.txt", "2")], None),
        ]);
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        let t = w.ctx.templates().get(ID).unwrap();
        assert_eq!((t.source_state, t.bad_version), (SourceState::Ok, None));
        w.updates.deny(&w.project);
        // A missing link: nothing is downloaded until it is pasted.
        w.ctx
            .vault
            .as_ref()
            .unwrap()
            .delete(&crate::templates::link_item(ID))
            .unwrap();
        w.publish(&[
            ("1.0", &[("a.txt", "1")], None),
            ("3", &[("a.txt", "3")], None),
        ]);
        assert_eq!(w.updates.status(&w.ctx, &w.project), Status::InvalidLink);
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::InvalidLink);
        assert!(
            w.ctx
                .templates()
                .version_zip(ID, &version("3").unwrap())
                .is_none()
        );
        let t = w.ctx.templates().get(ID).unwrap();
        assert_eq!(t.source_state, SourceState::NoLink);
        assert!(t.wants_link());
        assert_eq!(
            t.source_problem().unwrap(),
            crate::i18n::tr("templates-link-missing")
        );
        assert_eq!(Status::of_error(&SourceError::NoLink).id(), "invalid_link");
        assert_eq!(
            Status::of_error(&SourceError::BadVersion {
                version: "2".into(),
                reason: "x".into()
            })
            .id(),
            "unavailable"
        );
    }

    #[test]
    fn a_removed_template_leaves_projects_and_sends_no_more_versions() {
        // Criterion 11 (templates/R8).
        let w = World::new(Source::Url, &[("a.txt", "1")]);
        w.publish(&[
            ("1.0", &[("a.txt", "1")], None),
            ("2", &[("a.txt", "2")], None),
        ]);
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::AwaitingUser);
        let templates = w.ctx.templates();
        templates.remove(ID, w.ctx.vault.as_deref()).unwrap();
        removed(&w.ctx, ID).unwrap();
        assert!(w.ctx.link(ID).is_none());
        assert_eq!(w.updates.check(&w.ctx, &w.project), Status::TemplateRemoved);
        assert!(w.updates.request(&w.project).is_none());
        assert_eq!(w.link().applied_version, "1.0");
        assert_eq!(
            std::fs::read_to_string(w.project.join("a.txt")).unwrap(),
            "1"
        );
    }

    #[test]
    fn needed_versions_stay_at_the_start() {
        let w = World::new(Source::File, &[("a.txt", "1")]);
        for v in ["2", "3"] {
            let zip = template_zip(w.dir.path(), ID, v, &[("a.txt", v)]);
            w.ctx
                .templates()
                .accept_file(&zip, vec![], false, 2)
                .unwrap();
        }
        clean_at_start(&w.ctx);
        // 1.0 is applied, 2 and 3 are still to migrate.
        assert_eq!(w.ctx.templates().stored_versions(ID).len(), 3);
        crate::store::change_state(&w.ctx.state, |s| {
            s.project_mut(&w.project)?
                .template
                .as_mut()
                .unwrap()
                .applied_version = "3".into();
            Ok(())
        })
        .unwrap();
        clean_at_start(&w.ctx);
        assert_eq!(w.ctx.templates().stored_versions(ID).len(), 1);
    }

    #[test]
    fn shared_link_keeps_local_fields_of_the_same_template() {
        let local = TemplateLink {
            template_id: ID.into(),
            applied_version: "1".into(),
            pending_versions: vec!["2".into(), "3".into()],
            ..Default::default()
        };
        let merged = merged_link(Some(local), Some((ID.into(), "2".into()))).unwrap();
        assert_eq!(merged.pending_versions, ["3"]);
        assert_eq!(merged.applied_version, "2");
        assert!(merged_link(None, None).is_none());
    }
}
