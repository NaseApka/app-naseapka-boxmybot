//! What the core does with the access of agents to projects
//! (features/mcp/project-access.md): carries out the user's decisions,
//! removes grants and ends projects left without one.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::linux::Linux;
use crate::logbook::Actor;
use crate::project_access::{Interrupted, WorkStopped};
use crate::project_requests::{Decision, ProjectRequests};
use crate::published::Published;
use crate::store;

/// Linux is turned off forcibly after this (`ui/R14`).
const STOP_LIMIT: Duration = Duration::from_secs(4);

/// How often expired grants are looked for besides every call.
pub const EXPIRY_CHECK: Duration = Duration::from_secs(3600);

#[derive(Clone)]
pub struct Access {
    pub requests: Arc<ProjectRequests>,
    pub backup_requests: Arc<crate::backup_requests::BackupRequests>,
    pub domain_requests: Arc<crate::domain_requests::DomainRequests>,
    pub published: Published,
    pub linux: Linux,
    pub runtime: tokio::runtime::Handle,
    pub state: PathBuf,
    pub activity: crate::activity::Activity,
}

/// The size of a home is measured again when there is none, or work in
/// the home came after it (`sandbox/R13`).
pub fn home_out_of_date(measured_at: Option<u64>, used_at: Option<u64>) -> bool {
    match (measured_at, used_at) {
        (None, _) => true,
        (Some(measured), Some(used)) => used >= measured,
        (Some(_), None) => false,
    }
}

impl Access {
    /// The user's decision about a request: creates the folder of a new
    /// project, saves the grant, then answers the agent.
    pub fn decide(&self, decision: &Decision) -> Result<(), String> {
        let request = self
            .requests
            .find(decision.id)
            .ok_or("the request is no longer open")?;
        if !decision.allow {
            self.requests.decide(decision.id, None);
            return Ok(());
        }
        let folder = &request.folder;
        // A template removed meanwhile: no empty folder (U-69).
        if let Some(id) = &request.template {
            let templates = crate::templates::Templates {
                dir: templates_dir()?,
            };
            if templates.find(id).is_err() {
                self.requests.decide(decision.id, None);
                let name = request.template_label.as_deref().unwrap_or(id);
                return Err(crate::i18n::tr_args(
                    "template-gone",
                    &[("template", name.to_owned().into())],
                ));
            }
        }
        if request.create {
            let root = folder.parent().ok_or("the project has no root folder")?;
            let name = folder.file_name().unwrap_or_default().to_string_lossy();
            crate::projects::create(root, &name).map_err(|e| e.to_string())?;
            if let Some(id) = &request.template {
                // The agent gets its token only after the first state is
                // saved, so `git log` shows it right away (U-117).
                let (state, requests) = (self.state.clone(), self.requests.clone());
                let (folder, client, id_of) = (folder.clone(), request.client.clone(), decision.id);
                return self.from_template(&folder.clone(), id, move || {
                    let now = crate::agents::now();
                    match store::change_state(&state, |s| s.grant(&folder, &client, now)) {
                        Ok(token) => {
                            requests.decide(id_of, Some(token));
                        }
                        Err(e) => {
                            crate::logbook::failure(
                                crate::logbook::Component::Templates,
                                "grant_failed",
                                "app/state_write",
                            )
                            .detail(&e)
                            .log();
                            requests.decide(id_of, None);
                        }
                    }
                });
            }
        }
        let now = crate::agents::now();
        let token = store::change_state(&self.state, |s| s.grant(folder, &request.client, now))?;
        self.requests.decide(decision.id, Some(token));
        Ok(())
    }

    /// Fills a new folder from a template, starts git and saves the first
    /// state in Linux (`templates/R1`); settings wait for the user.
    /// The user turned the backup on (`github/R3`, `github/R10`) or off
    /// (`github/R9`) in the window; `existing` is the chosen repository.
    /// `done` is told the result.
    pub fn backup(
        &self,
        folder: &Path,
        on: bool,
        existing: Option<String>,
        done: impl FnOnce(Result<(), String>) + Send + 'static,
    ) {
        let (linux, state, folder) = (self.linux.clone(), self.state.clone(), folder.to_owned());
        let requests = self.backup_requests.clone();
        self.runtime.spawn(async move {
            let result = if on {
                let result = enable_backup(&linux, &state, &folder, existing).await;
                // A waiting agent learns the result (`github/R10`).
                if result.is_ok() {
                    requests.decide(&folder, true);
                }
                result
            } else {
                let turned = {
                    let (state, folder) = (state.clone(), folder.clone());
                    tokio::task::spawn_blocking(move || crate::backup::turn_off(&state, &folder))
                        .await
                        .map_err(|e| e.to_string())
                        .and_then(|r| r)
                };
                match turned {
                    Ok(()) => linux.refresh_git(&folder).await,
                    Err(e) => Err(e),
                }
            };
            if result.is_ok() {
                crate::decisions::project_backup(&state, &folder, on, Actor::User);
            }
            done(result);
        });
    }

    /// The user confirmed a protected file from GitHub: the core writes it
    /// as shown and lets git in Linux take it back (`github/R11`).
    pub fn add_withheld(
        &self,
        folder: &Path,
        path: String,
        sha: String,
        done: impl FnOnce(Result<(), String>) + Send + 'static,
    ) {
        let (linux, state, folder) = (self.linux.clone(), self.state.clone(), folder.to_owned());
        self.runtime.spawn(async move {
            let written = {
                let (state, folder) = (state.clone(), folder.clone());
                tokio::task::spawn_blocking(move || {
                    let token = crate::vault::open()
                        .and_then(|v| v.get(crate::github::TOKEN_ITEM))
                        .ok()
                        .flatten()
                        .and_then(|t| String::from_utf8(t).ok())
                        .ok_or(crate::backup::NOT_CONNECTED)?;
                    let repository = store::State::load(&state)?
                        .project(&folder)
                        .and_then(|p| p.backup.clone())
                        .ok_or("the project has no backup")?
                        .repository;
                    let http = crate::github::Ureq::default();
                    let content = crate::withheld::blob(&http, &token, &repository, &sha)?;
                    crate::withheld::add(&folder, &state, &path, &sha, &content)?;
                    store::change_state(&state, |s| s.linux_user(&folder))
                })
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r)
            };
            let result = match written {
                Ok(user) => match linux.current() {
                    // Without Linux git picks it up on its next start.
                    None => Ok(()),
                    Some(call) => {
                        let project = crate::project_fs::ProjectFs::open(&folder)
                            .map(|fs| crate::linux::Project {
                                folder: folder.clone(),
                                user,
                                fs: Arc::new(fs),
                            })
                            .map_err(|e| e.to_string());
                        match project {
                            Ok(project) => {
                                let git = crate::tools::LinuxGit {
                                    call: &call,
                                    project: &project,
                                };
                                crate::git_changes::Git::git(
                                    &git,
                                    vec!["sparse-checkout".into(), "reapply".into()],
                                )
                                .await
                                .map(drop)
                            }
                            Err(e) => Err(e),
                        }
                    }
                },
                Err(e) => Err(e),
            };
            done(result);
        });
    }

    /// Stáhnout projekty (`github/R6`): one repository after another;
    /// `report` is told the progress of all of them.
    pub fn download(
        &self,
        repositories: Vec<String>,
        report: impl Fn(Vec<crate::downloads::Progress>) + Send + Sync + 'static,
    ) {
        use crate::downloads::{Progress, Step};
        let (linux, state) = (self.linux.clone(), self.state.clone());
        // Restore makes the records first: their folders are not missing
        // while they wait or download (U-134).
        let marks: Vec<_> = crate::settings::load()
            .ok()
            .and_then(|s| s.root_dir)
            .map(|root| {
                repositories
                    .iter()
                    .map(|r| crate::downloads::mark(root.join(crate::downloads::folder_name(r))))
                    .collect()
            })
            .unwrap_or_default();
        self.runtime.spawn(async move {
            let mut marks = marks;
            let mut list: Vec<Progress> = repositories
                .iter()
                .map(|r| Progress {
                    repository: r.clone(),
                    step: Step::Waiting,
                })
                .collect();
            report(list.clone());
            for i in 0..list.len() {
                list[i].step = Step::Running;
                report(list.clone());
                let repository = list[i].repository.clone();
                list[i].step = download_one(&linux, &state, &repository).await;
                if !marks.is_empty() {
                    marks.remove(0);
                }
                report(list.clone());
            }
        });
    }

    /// Změny a verze in the detail: reads the status (only while Linux
    /// runs, it is not started for showing) or carries out `op` (starts
    /// Linux) and remembers the result for the window (`github/R15`).
    pub fn git_view(&self, folder: &Path, op: Option<crate::git_changes::Op>) {
        let (linux, state, folder) = (self.linux.clone(), self.state.clone(), folder.to_owned());
        self.runtime.spawn(async move {
            let call = match (&op, linux.current()) {
                (None, None) => return,
                (None, Some(call)) => call,
                (Some(_), _) => match ready_linux(&linux).await {
                    Ok(call) => call,
                    Err(e) => return save_view(&state, &folder, None, Some(e), Vec::new()),
                },
            };
            let user = {
                let (st, f) = (state.clone(), folder.clone());
                match tokio::task::spawn_blocking(move || {
                    store::change_state(&st, |s| s.linux_user(&f))
                })
                .await
                {
                    Ok(Ok(user)) => user,
                    _ => return,
                }
            };
            let Ok(fs) = crate::project_fs::ProjectFs::open(&folder) else {
                return;
            };
            let project = crate::linux::Project {
                folder: folder.clone(),
                user,
                fs: Arc::new(fs),
            };
            let git = crate::tools::LinuxGit {
                call: &call,
                project: &project,
            };
            let (today, hhmm) = git.now().await;
            let changes = crate::git_changes::Changes::new(&git, today, hhmm);
            let (mut error, mut conflict) = (None, Vec::new());
            if let Some(op) = &op {
                match changes.apply(op).await {
                    Ok(answer) => {
                        conflict = answer["conflict_files"]
                            .as_array()
                            .map(|a| {
                                a.iter()
                                    .filter_map(|f| f.as_str().map(str::to_owned))
                                    .collect()
                            })
                            .unwrap_or_default();
                    }
                    Err(e) => error = Some(e),
                }
            }
            let overview = changes.overview().await;
            // Linux was turned off or started again during the call (U-133):
            // a mere reading is no error, the open detail asks again; an
            // operation of the user gets an understandable reason.
            if !call.is_current() {
                if op.is_none() {
                    return;
                }
                if error.is_some() || overview.is_err() {
                    error = Some(crate::i18n::tr("changes-linux-restarted"));
                }
            }
            match overview {
                Ok(overview) => save_view(&state, &folder, Some(overview), error, conflict),
                Err(e) => save_view(&state, &folder, None, Some(error.unwrap_or(e)), conflict),
            }
        });
    }

    /// The user refused the agent's request for a backup (`github/R10`).
    pub fn deny_backup(&self, folder: &Path) {
        self.backup_requests.decide(folder, false);
    }

    pub fn from_template(
        &self,
        folder: &Path,
        id: &str,
        after: impl FnOnce() + Send + 'static,
    ) -> Result<(), String> {
        let templates = crate::templates::Templates {
            dir: templates_dir()?,
        };
        let (user, message) = fill_from_template(&templates, &self.state, folder, id)?;
        let (linux, folder) = (self.linux.clone(), folder.to_owned());
        self.runtime.spawn(async move {
            first_state(linux, folder, user, message).await;
            after();
        });
        Ok(())
    }
}

impl Access {
    /// Potvrdit, or Přesto přijmout with `anyway` (`templates/R15`), of a
    /// request for a new version of a template (`templates/R12`): checks and downloads without Linux, then saves the
    /// state in Linux. `done` is told the result.
    pub fn confirm_template(
        &self,
        folder: &Path,
        protected: bool,
        anyway: bool,
        done: impl FnOnce(Result<(), String>) + Send + 'static,
    ) {
        let (linux, state, folder) = (self.linux.clone(), self.state.clone(), folder.to_owned());
        self.runtime.spawn(async move {
            let result = async {
                let ctx = crate::template_updates::Ctx::real()?;
                let updates = crate::template_updates::TemplateUpdates::global();
                let request = {
                    let (ctx, folder) = (ctx.clone(), folder.clone());
                    tokio::task::spawn_blocking(move || updates.prepare(&ctx, &folder, anyway))
                        .await
                        .map_err(|e| e.to_string())??
                };
                let user = store::change_state(&state, |s| s.linux_user(&folder))?;
                let fs = crate::project_fs::ProjectFs::open(&folder).map_err(|e| e.to_string())?;
                let project = crate::linux::Project {
                    folder: folder.clone(),
                    user,
                    fs: Arc::new(fs),
                };
                let call = wait_for_linux(&linux).await?;
                let git = crate::tools::LinuxGit {
                    call: &call,
                    project: &project,
                };
                let today = git.now().await;
                updates
                    .finish(&ctx, &request, protected, &git, today)
                    .await?;
                linux.refresh_git(&folder).await
            }
            .await;
            done(result);
        });
    }
}

/// Fills a new folder from the last version of a template, starts git and
/// remembers the template and its version (`templates/R1`); returns the
/// Linux user and the description of the first state.
pub fn fill_from_template(
    templates: &crate::templates::Templates,
    state: &Path,
    folder: &Path,
    id: &str,
) -> Result<(String, String), String> {
    let fs = crate::project_fs::ProjectFs::open(folder).map_err(|e| e.to_string())?;
    let template = templates.unpack(id, &fs)?;
    fs.init_git().map_err(|e| e.to_string())?;
    let user = store::change_state(state, |s| {
        let user = s.linux_user(folder)?;
        // The project remembers its template and version (`templates/R1`).
        s.project_mut(folder)?.template = Some(store::TemplateLink {
            template_id: template.template_id.clone(),
            applied_version: template.version.clone(),
            template_name: template.name.clone(),
            ..Default::default()
        });
        Ok(user)
    })?;
    let message = crate::i18n::tr_args(
        "template-first-state",
        &[
            ("name", template.name.as_str().into()),
            ("version", template.version.as_str().into()),
        ],
    );
    Ok((user, message))
}

/// Saves the first state of a project from a template in Linux.
async fn first_state(linux: Linux, folder: std::path::PathBuf, user: String, message: String) {
    {
        let project = match crate::project_fs::ProjectFs::open(&folder) {
            Ok(fs) => crate::linux::Project {
                folder,
                user,
                fs: std::sync::Arc::new(fs),
            },
            Err(e) => {
                return crate::logbook::failure(
                    crate::logbook::Component::Templates,
                    "first_state_failed",
                    "templates/open_project",
                )
                .detail(&e)
                .log();
            }
        };
        let started = std::time::Instant::now();
        let call = loop {
            match linux.ready() {
                Ok(call) => break call,
                Err(crate::linux::NotReady::Starting) if started.elapsed().as_secs() < 180 => {
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                }
                Err(e) => {
                    return crate::logbook::failure(
                        crate::logbook::Component::Templates,
                        "first_state_failed",
                        "templates/linux_not_ready",
                    )
                    .detail(format!("{e:?}"))
                    .log();
                }
            }
        };
        let command = crate::linux::Command {
            text: format!(
                "git add -A && git commit -q -m {}",
                crate::linux::quoted(&message)
            ),
            secrets: Vec::new(),
        };
        let limit = std::time::Duration::from_secs(120);
        match call
            .run(&project, &command, limit, std::future::pending())
            .await
        {
            Ok(done) if done.exit_code == Some(0) => {}
            Ok(done) => crate::logbook::failure(
                crate::logbook::Component::Templates,
                "first_state_failed",
                "templates/first_commit",
            )
            .exit_code(done.exit_code)
            .detail(String::from_utf8_lossy(&done.stderr.bytes))
            .log(),
            Err(e) => crate::logbook::failure(
                crate::logbook::Component::Templates,
                "first_state_failed",
                "templates/first_commit_not_run",
            )
            .detail(&e)
            .log(),
        }
    }
}

impl Access {
    /// Measures the home of a project when the value is missing or older
    /// than the last work in it, only in a running Linux (`sandbox/R13`).
    pub async fn measure_home(&self, folder: &Path) -> Result<(), String> {
        let state = store::State::load(&self.state)?;
        let Some(project) = state.project(folder) else {
            return Ok(());
        };
        let Some(user) = project.linux_user.clone() else {
            return Ok(());
        };
        if !home_out_of_date(
            project.home_size_measured_at,
            self.linux.home_used_at(&user),
        ) {
            return Ok(());
        }
        let Some(size) = self.linux.measure_home(&user).await? else {
            return Ok(());
        };
        let now = crate::project_access::now();
        store::change_state(&self.state, |s| {
            let p = s.project_mut(folder)?;
            p.home_size = Some(size);
            p.home_size_measured_at = Some(now);
            Ok(())
        })
    }

    /// Obnovit prostředí (`projects/R7`): ends the commands, unmounts the
    /// folder and removes the home; the next work makes it empty again.
    pub async fn reset_environment(&self, folder: &Path) -> Result<(), String> {
        let user = store::State::load(&self.state)?
            .project(folder)
            .and_then(|p| p.linux_user.clone())
            .ok_or("the project has no environment in Linux yet")?;
        let call = wait_for_linux(&self.linux).await?;
        self.published.unpublish_project(folder);
        call.end_project(folder).await?;
        call.remove_user(&user).await
    }

    /// Smazat projekt (`projects/R8`): the folder goes to the recycle bin
    /// first; when it cannot, nothing is deleted.
    pub async fn delete_project(
        &self,
        folder: &Path,
        projects: &Path,
        delete_profile: bool,
    ) -> Result<(), String> {
        self.published.unpublish_project(folder);
        // The profile stays in the settings, detached, unless the user
        // ticked Smazat i profil prohlížeče (`projects/R8`).
        if let Some(profile) = crate::browser_session::profile_of(folder) {
            crate::browser_profile_ops::detach(&self.state, &profile.profile_id).await?;
            if delete_profile {
                crate::browser_profile_ops::delete(&self.linux, &self.state, &profile.profile_id)
                    .await?;
            }
        }
        if let Some(call) = self.linux.current() {
            call.end_project(folder).await?;
        }
        let target = folder.to_owned();
        // Windows frees the folder a moment after the project ended.
        let delete = move || {
            let mut last = trash::delete(&target);
            for _ in 0..20 {
                if last.is_ok() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
                last = trash::delete(&target);
            }
            last
        };
        tokio::task::spawn_blocking(delete)
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| {
                crate::i18n::tr_args(
                    "delete-project-trash-failed",
                    &[("reason", e.to_string().into())],
                )
            })?;
        let mut file = store::ProjectsFile::open(projects.to_owned());
        let servers = file.get(folder).remote_servers;
        let mut state = store::State::load(&self.state)?;
        let user = state.project(folder).and_then(|p| p.linux_user.clone());
        if let Some(id) = store::delete_data(&mut file, &mut state, &self.state, folder)?
            && let Some(secrets) = crate::project_secrets::ProjectSecrets::open()
        {
            crate::remote_service::delete_all(&secrets, &servers, &id);
            secrets.delete_all(&id)?;
        }
        // Without Linux the home waits in pending_home_removals.
        if let (Some(user), Some(call)) = (user, self.linux.current())
            && call.remove_user(&user).await.is_ok()
        {
            store::change_state(&self.state, |s| {
                s.pending_home_removals.remove(&user);
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Removes all grants of the project for the agent (its name in the
    /// window) at once; a project
    /// without any grant is ended.
    pub fn revoke(&self, project_id: &str, agent: &str) -> Result<(), String> {
        let (folder, unused) = store::change_state(&self.state, |s| {
            let folder = s.revoke(project_id, agent);
            let unused = folder.as_deref().is_some_and(|f| !s.is_granted(f));
            Ok((folder, unused))
        })?;
        if let Some(folder) = folder {
            self.activity.revoked(&folder, agent);
            if unused {
                self.end(&folder);
            }
        }
        Ok(())
    }

    /// Drops expired grants and ends their projects.
    pub fn expire(&self) -> Result<(), String> {
        let now = crate::agents::now();
        let ended = store::change_state(&self.state, |s| Ok(s.expire(now)))?;
        for folder in ended {
            self.end(&folder);
        }
        Ok(())
    }

    /// Ends the published servers and everything of the project in Linux.
    pub fn end(&self, folder: &Path) {
        self.published.unpublish_project(folder);
        let (linux, folder) = (self.linux.clone(), folder.to_owned());
        self.runtime.spawn(async move {
            if let Some(call) = linux.current()
                && let Err(e) = call.end_project(&folder).await
            {
                crate::logbook::warning(
                    crate::logbook::Component::Linux,
                    "project_not_ended",
                    "linux/end_project",
                )
                .detail(&e)
                .log();
            }
        });
    }

    /// Zastavit práci: remembers it first, so that no call gets through,
    /// then ends everything and turns Linux off (`ui/R14`).
    pub fn stop_work(&self) -> Result<(), String> {
        let call = self.linux.current();
        let background = call
            .as_ref()
            .map(|c| c.running_commands())
            .unwrap_or_default();
        let mut interrupted = self.linux.work().running();
        interrupted.extend(
            background
                .iter()
                .map(|(folder, command, ran)| Interrupted::command(folder, command, *ran)),
        );
        drop(call);
        let at = crate::agents::now();
        store::change_state(&self.state, |s| {
            s.work_stopped = Some(WorkStopped { at, interrupted });
            Ok(())
        })?;
        self.linux.work().stop_all();
        self.requests.deny_all();
        self.backup_requests.deny_all();
        self.domain_requests.deny_all();
        self.published.unpublish_all();
        let linux = self.linux.clone();
        self.runtime.spawn(async move {
            crate::browser_session::end_all().await;
            linux.stop(STOP_LIMIT).await
        });
        Ok(())
    }

    /// Pokračovat: calls work again; nothing starts by itself.
    pub fn resume_work(&self) -> Result<(), String> {
        store::change_state(&self.state, |s| {
            s.work_stopped = None;
            Ok(())
        })
    }

    pub fn is_stopped(&self) -> bool {
        store::State::load(&self.state).is_ok_and(|s| s.work_stopped.is_some())
    }

    /// Checks expiry every hour for the life of the process.
    pub fn watch_expiry(self) {
        std::thread::spawn(move || {
            loop {
                if let Err(e) = self.expire() {
                    crate::logbook::warning(
                        crate::logbook::Component::App,
                        "access_expiry_not_checked",
                        "app/access_expiry",
                    )
                    .detail(&e)
                    .log();
                }
                std::thread::sleep(EXPIRY_CHECK);
            }
        });
    }
}

/// Added templates live in the local data of the app.
pub fn templates_dir() -> Result<PathBuf, String> {
    crate::paths::dir(crate::paths::Kind::LocalData).map_err(|e| e.to_string())
}

async fn wait_for_linux(linux: &Linux) -> Result<crate::linux::Call, String> {
    let started = std::time::Instant::now();
    loop {
        match linux.ready() {
            Ok(call) => return Ok(call),
            Err(crate::linux::NotReady::Starting) if started.elapsed().as_secs() < 180 => {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            }
            Err(e) => return Err(format!("Linux: {e:?}")),
        }
    }
}

/// Waits for Linux up to three minutes.
async fn ready_linux(linux: &Linux) -> Result<crate::linux::Call, String> {
    let started = std::time::Instant::now();
    loop {
        match linux.ready() {
            Ok(call) => return Ok(call),
            Err(crate::linux::NotReady::Starting) if started.elapsed().as_secs() < 180 => {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            }
            Err(e) => return Err(format!("Linux is not available: {e:?}")),
        }
    }
}

/// Turning on by the user: checks, the repository, the record and the
/// first push in Linux.
async fn enable_backup(
    linux: &Linux,
    state: &Path,
    folder: &Path,
    existing: Option<String>,
) -> Result<(), String> {
    let fs =
        std::sync::Arc::new(crate::project_fs::ProjectFs::open(folder).map_err(|e| e.to_string())?);
    let user = {
        let (state, folder) = (state.to_owned(), folder.to_owned());
        tokio::task::spawn_blocking(move || store::change_state(&state, |s| s.linux_user(&folder)))
            .await
            .map_err(|e| e.to_string())??
    };
    let project = crate::linux::Project {
        folder: folder.to_owned(),
        user,
        fs: fs.clone(),
    };
    let own_git = fs.has_git().map_err(|e| e.to_string())?;
    let call = ready_linux(linux).await?;
    let git = crate::tools::LinuxGit {
        call: &call,
        project: &project,
    };
    if own_git {
        if let Some(why) = crate::backup::refusal(&fs.git_facts().map_err(|e| e.to_string())?) {
            return Err(why.to_owned());
        }
        crate::backup::check_history(&git).await?;
    }
    let chosen = existing.is_some();
    let prepared = {
        let (state, folder, fs) = (state.to_owned(), folder.to_owned(), fs.clone());
        tokio::task::spawn_blocking(move || {
            let token = crate::vault::open()
                .and_then(|v| v.get(crate::github::TOKEN_ITEM))
                .ok()
                .flatten()
                .and_then(|t| String::from_utf8(t).ok())
                .ok_or(crate::backup::NOT_CONNECTED)?;
            let http = crate::github::Ureq::default();
            let name = folder
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let current = store::State::load(&state)?;
            let off = current
                .project(&folder)
                .and_then(|p| p.backup.as_ref())
                .is_some_and(|b| !b.enabled);
            if own_git || off {
                crate::backup::prepare_own(
                    &http,
                    &token,
                    &state,
                    &folder,
                    &name,
                    &fs,
                    existing.as_deref(),
                )
            } else {
                match crate::backup::prepare(&http, Some(&token), &state, &folder, &name, &fs)? {
                    crate::backup::Prepared::Push { remote } => Ok(remote),
                    crate::backup::Prepared::AlreadyOn => Err(String::new()),
                    crate::backup::Prepared::NeedsUser => crate::backup::prepare_own(
                        &http,
                        &token,
                        &state,
                        &folder,
                        &name,
                        &fs,
                        existing.as_deref(),
                    ),
                }
            }
        })
        .await
        .map_err(|e| e.to_string())?
    };
    let remote = match prepared {
        Ok(remote) => remote,
        Err(e) if e.is_empty() => return Ok(()),
        Err(e) => return Err(e),
    };
    linux.refresh_git(folder).await?;
    if let Err(e) = crate::backup::push_all(&git, &remote).await {
        if chosen {
            // A chosen repository that diverges is not backed up to.
            let _ = crate::backup::forget(state, folder);
            let _ = linux.refresh_git(folder).await;
        }
        return Err(e);
    }
    crate::backup::pushed(state, folder, crate::project_access::now())
}

/// One repository of Stáhnout projekty (`github/R6`).
async fn download_one(linux: &Linux, state: &Path, repository: &str) -> crate::downloads::Step {
    use crate::downloads::{self, Step};
    let root = match crate::settings::load().and_then(|s| s.root_dir.ok_or("no root folder".into()))
    {
        Ok(root) => root,
        Err(e) => return Step::Failed(e),
    };
    let target = root.join(downloads::folder_name(repository));
    if target.exists() {
        return Step::Exists;
    }
    let base = match crate::paths::dir(crate::paths::Kind::LocalData) {
        Ok(base) => base,
        Err(e) => return Step::Failed(e.to_string()),
    };
    let temporary = match downloads::temporary(&base, repository) {
        Ok(t) => t,
        Err(e) => return Step::Failed(e),
    };
    let result = async {
        let (st, tmp, repo) = (state.to_owned(), temporary.clone(), repository.to_owned());
        let (user, default_branch) = tokio::task::spawn_blocking(move || {
            let token = crate::vault::open()
                .and_then(|v| v.get(crate::github::TOKEN_ITEM))
                .ok()
                .flatten()
                .and_then(|t| String::from_utf8(t).ok())
                .ok_or(crate::backup::NOT_CONNECTED)?;
            let found = crate::github::repo(&crate::github::Ureq::default(), &token, &repo)
                .map_err(|e| e.to_string())?;
            downloads::prepare(&st, &tmp, &found.full_name)?;
            let user = store::change_state(&st, |s| s.linux_user(&tmp))?;
            Ok::<_, String>((user, found.default_branch))
        })
        .await
        .map_err(|e| e.to_string())??;
        let call = ready_linux(linux).await?;
        let project = crate::linux::Project {
            folder: temporary.clone(),
            user,
            fs: Arc::new(
                crate::project_fs::ProjectFs::open(&temporary).map_err(|e| e.to_string())?,
            ),
        };
        let git = crate::tools::LinuxGit {
            call: &call,
            project: &project,
        };
        let out = crate::git_changes::Git::git(&git, downloads::fetch()).await?;
        if out.code != Some(0) {
            return Err(out.stderr.trim().to_owned());
        }
        let has_main = crate::git_changes::Git::git(&git, downloads::has_main())
            .await?
            .code
            == Some(0);
        if let Some(branch) = downloads::branch(has_main, &default_branch) {
            let out = crate::git_changes::Git::git(&git, downloads::checkout(branch)).await?;
            if out.code != Some(0) {
                return Err(out.stderr.trim().to_owned());
            }
        }
        call.end_project(&temporary).await?;
        let (st, tmp, tgt) = (state.to_owned(), temporary.clone(), target.clone());
        tokio::task::spawn_blocking(move || downloads::finish(&st, &tmp, &tgt))
            .await
            .map_err(|e| e.to_string())?
    }
    .await;
    match result {
        Ok(()) => Step::Done,
        Err(e) => {
            if let Some(call) = linux.current() {
                let _ = call.end_project(&temporary).await;
            }
            let (st, tmp) = (state.to_owned(), temporary.clone());
            let _ = tokio::task::spawn_blocking(move || downloads::forget(&st, &tmp)).await;
            if target.exists() {
                Step::Exists
            } else {
                Step::Failed(e)
            }
        }
    }
}

fn save_view(
    state: &Path,
    folder: &Path,
    overview: Option<crate::git_changes::Overview>,
    error: Option<String>,
    conflict: Vec<String>,
) {
    let saved = store::change_state(state, |s| {
        let p = s.project_mut(folder)?;
        // Without a new one the last known overview stays, with its time.
        let (overview, at) = match (overview, p.git_view.take()) {
            (Some(o), _) => (Some(o), crate::project_access::now()),
            (None, Some(old)) => (old.overview, old.at),
            (None, None) => (None, crate::project_access::now()),
        };
        p.git_view = Some(crate::git_changes::View {
            overview,
            at,
            error,
            conflict,
        });
        Ok(())
    });
    if let Err(e) = saved {
        crate::logbook::warning(
            crate::logbook::Component::Files,
            "git_view_not_saved",
            "files/state_write",
        )
        .detail(&e)
        .log();
    }
}

#[cfg(test)]
mod tests {
    use super::home_out_of_date;

    #[test]
    fn home_is_measured_only_when_out_of_date() {
        // sandbox/R13: missing, or work in the home since the measurement.
        assert!(home_out_of_date(None, None));
        assert!(home_out_of_date(Some(10), Some(12)));
        assert!(!home_out_of_date(Some(10), Some(9)));
        assert!(!home_out_of_date(Some(10), None));
    }
}
