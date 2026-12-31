//! Add-ons in the running core (spec features/app/addons.md): requests of
//! agents, installation and removal from the settings, the record in
//! state.yaml and installing them again after a new system part.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::addons::{
    self, Addon, Answer, Info, InstalledAddon, Interruption, Reason, RequestState, Shown, Status,
};
use crate::linux::{Call, Linux, NotReady};
use crate::store::{self, State};

/// What a call that needs an add-on does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Need {
    /// Installed: the call goes on.
    Ready,
    /// Not an error: the agent calls again (`addon_preparing`).
    Preparing(String),
    /// An error for the agent.
    Refused(String),
}

type Listener = Box<dyn Fn(Info) + Send + Sync>;

struct Inner {
    linux: Linux,
    state: PathBuf,
    requests: addons::Requests,
    /// Add-ons being installed or removed now.
    busy: Mutex<BTreeMap<String, Shown>>,
    /// One installation or removal at a time.
    one: tokio::sync::Mutex<()>,
    /// The add-on of the work holding `one`, for „čeká na dokončení
    /// instalace <název>“ (`addons/R3`).
    current: Mutex<Option<&'static str>>,
    listener: Mutex<Option<Listener>>,
    /// The runtime of the core, for work started from the window.
    runtime: tokio::runtime::Handle,
    /// Shown installing before the core decides to install them again at
    /// a start of Linux (`sandbox/R16`, U-156); the installation takes the
    /// mark over.
    prepared: Mutex<std::collections::BTreeSet<String>>,
    /// Whether the clean-up after a start of Linux runs now, and how many
    /// clean-ups have ended: an installation waits for it, so that it never
    /// works beside it (U-159).
    settle: tokio::sync::watch::Sender<(bool, u64)>,
}

/// Ends the settling when dropped, also on an early return.
struct Settled<'a>(&'a AddonService);

impl Drop for Settled<'_> {
    fn drop(&mut self) {
        self.0.settled();
    }
}

/// Add-ons any installation installs now, for the diagnostics and the
/// built-in browser (spec features/app/addons.md §Diagnostika, §Pád
/// prohlížeče během instalace).
static INSTALLING: Mutex<std::collections::BTreeSet<String>> =
    Mutex::new(std::collections::BTreeSet::new());

/// Whether an installation of `id` runs now.
pub fn installing(id: &str) -> bool {
    lock(&INSTALLING).contains(id)
}

#[derive(Clone)]
pub struct AddonService(Arc<Inner>);

impl AddonService {
    /// Work of the service runs on `runtime`, the one of the core.
    pub fn new(linux: Linux, state: PathBuf, runtime: tokio::runtime::Handle) -> Self {
        let service = Self(Arc::new(Inner {
            linux,
            state,
            requests: addons::Requests::default(),
            busy: Mutex::default(),
            one: tokio::sync::Mutex::new(()),
            current: Mutex::default(),
            listener: Mutex::default(),
            runtime,
            prepared: Mutex::default(),
            settle: tokio::sync::watch::Sender::new((false, 0)),
        }));
        // The app ended during an installation last time.
        if let Ok(id) = std::fs::read_to_string(service.marker())
            && let Some(addon) = addons::find(id.trim())
        {
            lock(&service.0.busy).insert(
                addon.id.to_owned(),
                Shown::Interrupted(Interruption::AppEnded),
            );
            let _ = std::fs::remove_file(service.marker());
        }
        let told = service.clone();
        service.0.requests.set_listener(move |_| told.tell());
        service
    }

    /// Present while an installation runs; left by an end of the app.
    fn marker(&self) -> PathBuf {
        self.0.state.with_extension("addon-installing")
    }

    pub fn set_listener(&self, listener: impl Fn(Info) + Send + Sync + 'static) {
        *lock(&self.0.listener) = Some(Box::new(listener));
        self.tell();
    }

    fn tell(&self) {
        *lock(&INSTALLING) = self.installing_now();
        let info = self.info();
        if let Some(listener) = &*lock(&self.0.listener) {
            listener(info);
        }
    }

    /// Add-ons this service installs now (installing or waiting for it).
    fn installing_now(&self) -> std::collections::BTreeSet<String> {
        lock(&self.0.busy)
            .iter()
            .filter(|(_, shown)| matches!(shown, Shown::Installing | Shown::Waiting(_)))
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub fn info(&self) -> Info {
        let installed = self.installed();
        Info {
            requests: self.0.requests.open(),
            views: addons::views(&installed, &lock(&self.0.busy)),
        }
    }

    /// Waits for the turn of `id` (one work at a time, §Instalace): the
    /// window shows it waiting for the add-on being worked on, then `doing`.
    async fn turn(&self, id: &'static str, doing: Shown) -> Turn<'_> {
        let guard = match self.0.one.try_lock() {
            Ok(guard) => guard,
            Err(_) => {
                let other = (*lock(&self.0.current)).and_then(addons::catalog_index);
                if let Some(other) = other {
                    lock(&self.0.busy).insert(id.to_owned(), Shown::Waiting(other));
                    self.tell();
                }
                self.0.one.lock().await
            }
        };
        *lock(&self.0.current) = Some(id);
        lock(&self.0.busy).insert(id.to_owned(), doing);
        self.tell();
        Turn {
            _guard: guard,
            current: &self.0.current,
        }
    }

    /// A start of work on `id` while it already runs: the running work stays
    /// shown and the start is recorded (`addons/R3`).
    fn refused_start(&self, id: &'static str, actor: &'static str) {
        crate::logbook::warning(
            crate::logbook::Component::Addons,
            "addon_start_refused",
            "addons/already_running",
        )
        .tag("addon_id", id)
        .tag("actor", actor)
        .log();
    }

    pub fn installed(&self) -> Vec<InstalledAddon> {
        State::load(&self.0.state)
            .map(|s| s.installed_addons)
            .unwrap_or_default()
    }

    /// A call of `client` in the project needs `id` (`addons/R2`).
    pub async fn need(&self, id: &str, project_id: &str, client: &str, project: &str) -> Need {
        let Some(addon) = addons::find(id) else {
            return Need::Refused(format!("unknown add-on {id}"));
        };
        let state = State::load(&self.0.state).unwrap_or_default();
        let busy = lock(&self.0.busy).get(id).copied();
        let record = state.installed_addons.iter().find(|a| a.id == id);
        match (record.map(|r| r.status), busy) {
            (Some(Status::Installed), None) => return Need::Ready,
            // Installed again after a new system part: wait like for a
            // request, without one (`sandbox/R16`).
            (Some(_), Some(Shown::Installing)) => {
                return self.wait_installing(id).await;
            }
            (Some(Status::Failed(reason)), _) => {
                return Need::Refused(addons::failed_text(id, reason));
            }
            _ => {}
        }
        if state.denied_addons.contains(id) {
            return Need::Refused(addons::denied_text(id));
        }
        let service = self.clone();
        let (id_owned, project_id, client, project) = (
            id.to_owned(),
            project_id.to_owned(),
            client.to_owned(),
            project.to_owned(),
        );
        let answer = tokio::task::spawn_blocking(move || {
            service
                .0
                .requests
                .ask(&id_owned, &project_id, &client, &project, addons::WAIT)
        })
        .await
        .unwrap_or(Answer::Preparing);
        let _ = addon;
        match answer {
            Answer::Ready => Need::Ready,
            Answer::Preparing => Need::Preparing(addons::preparing_text(id)),
            Answer::Denied => Need::Refused(addons::denied_text(id)),
            Answer::Failed(reason) => Need::Refused(addons::failed_text(id, reason)),
        }
    }

    async fn wait_installing(&self, id: &str) -> Need {
        let deadline = tokio::time::Instant::now() + addons::WAIT;
        while tokio::time::Instant::now() < deadline {
            if !working(&lock(&self.0.busy), id) {
                return match self
                    .installed()
                    .iter()
                    .find(|a| a.id == id)
                    .map(|a| a.status)
                {
                    Some(Status::Installed) => Need::Ready,
                    Some(Status::Failed(reason)) => Need::Refused(addons::failed_text(id, reason)),
                    None => Need::Refused(addons::denied_text(id)),
                };
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        Need::Preparing(addons::preparing_text(id))
    }

    /// The user decided about a request in the window.
    pub fn decide(&self, decision: addons::Decision) {
        let Some(id) = self.0.requests.addon_of(decision.id) else {
            return;
        };
        if let Some(addon) = addons::find(&id) {
            crate::logbook::event(crate::logbook::Component::Addons, "addon_request")
                .tag("addon_id", addon.id)
                .tag("actor", "user")
                .tag(
                    "decision",
                    if decision.install { "install" } else { "deny" },
                )
                .log();
        }
        if decision.install {
            self.install(&id);
        } else {
            let saved = store::change_state(&self.0.state, |s| {
                s.denied_addons.insert(id.clone());
                Ok(())
            });
            if let Err(e) = saved {
                note("addon_denial_not_saved", "app/state_write", &e);
            }
            self.0.requests.remove(&id);
        }
    }

    /// Installs `id`, from a request or from the settings. Installing from
    /// the settings removes an earlier denial (`addons/R3`).
    pub fn install(&self, id: &str) {
        let Some(addon) = addons::find(id) else {
            return;
        };
        let saved = store::change_state(&self.0.state, |s| {
            s.denied_addons.remove(id);
            Ok(())
        });
        if let Err(e) = saved {
            note("addon_denial_not_saved", "app/state_write", &e);
        }
        let service = self.clone();
        self.0
            .runtime
            .spawn(async move { service.run_install(addon, "user").await });
    }

    /// `actor`: `user` for Nainstalovat, `app` for the installation again
    /// after a new system part (logging.md, U-143).
    async fn run_install(&self, addon: &'static Addon, actor: &'static str) {
        let id = addon.id;
        {
            let mut busy = lock(&self.0.busy);
            let prepared = actor == "app" && lock(&self.0.prepared).remove(id);
            if working(&busy, id) && !prepared {
                drop(busy);
                self.refused_start(id, actor);
                return;
            }
            // Shown at once; the turn may show it waiting.
            busy.insert(id.to_owned(), Shown::Installing);
        }
        self.0.requests.set_state(id, RequestState::Installing);
        self.tell();
        let started = std::time::Instant::now();
        let _ = std::fs::write(self.marker(), id);
        let mut attempts = 0;
        let mut after_restart = None;
        let result = loop {
            attempts += 1;
            let attempt_began = std::time::Instant::now();
            let outcome = {
                let _turn = self.turn(id, Shown::Installing).await;
                // Linux started for this installation: its clean-up after the
                // start (e.g. of an installation interrupted by a crash) has
                // to end first, even when it has not begun yet (U-162).
                let cleaned = self.0.settle.borrow().1;
                let starts = self.0.linux.current().is_none();
                match self.call().await {
                    Ok(call) => {
                        if actor != "app" || after_restart.is_some() {
                            let after = settle_after(after_restart, starts, cleaned);
                            self.wait_settled(after).await;
                        }
                        let record =
                            begin_record(&self.0.state, OperationKind::AddonInstall, addon.id);
                        let fast = self.writes_without_flush(&call).await;
                        let asked = store::State::load(&self.0.state)
                            .map(|s| s.installed_packages)
                            .unwrap_or_default();
                        let outcome = install_on(&call, addon, &asked).await;
                        if fast {
                            self.writes_with_flush(&call).await;
                        }
                        drop(record);
                        outcome
                    }
                    Err(e) => {
                        note("addon_not_installed", "addons/linux_unavailable", &e);
                        Outcome::Done(Err(Reason::RepositoryError))
                    }
                }
            };
            let Outcome::Interrupted = outcome else {
                let Outcome::Done(result) = outcome else {
                    unreachable!()
                };
                break Some(result);
            };
            // Linux ended meanwhile (U-113): not a failure, the add-on stays
            // not installed (`features/app/addons.md`).
            let (cause, resume) = take_ending(attempt_began);
            crate::logbook::event(crate::logbook::Component::Addons, "addon_install")
                .tag("addon_id", id)
                .tag("actor", actor)
                .tag("interruption", cause.code())
                .took(started.elapsed())
                .result(Err::<(), _>("interrupted"))
                .log();
            // A restart for a change the user confirmed: the installation
            // goes on after the start of Linux.
            if resume && attempts < 3 {
                after_restart = Some(self.0.settle.borrow().1);
                tokio::time::sleep(Duration::from_secs(2)).await;
                continue;
            }
            break None;
        };
        let _ = std::fs::remove_file(self.marker());
        let Some(result) = result else {
            let cause = last_cause();
            // Not installed and no failure: the window tells why and the
            // request waits for the user again; waiting calls get
            // `addon_preparing` and do not start Linux.
            lock(&self.0.busy).insert(id.to_owned(), Shown::Interrupted(cause));
            self.0
                .requests
                .set_state(id, RequestState::Interrupted(cause));
            self.tell();
            return;
        };
        crate::logbook::event(crate::logbook::Component::Addons, "addon_install")
            .tag("addon_id", id)
            .tag("actor", actor)
            .took(started.elapsed())
            .result(result.as_ref().map(|_| ()).map_err(|r| r.code()))
            .log();
        let record = match &result {
            Ok((packages, size)) => Some(InstalledAddon {
                id: id.to_owned(),
                installed_at: jiff::Timestamp::now().to_string(),
                packages: packages.clone(),
                size_bytes: *size,
                status: Status::Installed,
            }),
            Err(_) => {
                // An add-on already recorded (a new system part) stays,
                // failed; a new one stays not installed.
                None
            }
        };
        let saved = store::change_state(&self.0.state, |s| {
            let known = s.installed_addons.iter().position(|a| a.id == id);
            match (&record, known, &result) {
                (Some(record), Some(i), _) => s.installed_addons[i] = record.clone(),
                (Some(record), None, _) => s.installed_addons.push(record.clone()),
                (None, Some(i), Err(reason)) => {
                    s.installed_addons[i].status = Status::Failed(*reason);
                }
                _ => {}
            }
            Ok(())
        });
        if let Err(e) = saved {
            note("addon_not_saved", "app/state_write", &e);
        }
        {
            // A new add-on that failed is not recorded; the window still
            // shows the reason and Try again until the next attempt (U-98).
            let failed = result.as_ref().err().copied();
            settle(&mut lock(&self.0.busy), id, failed);
        }
        match result {
            Ok(_) => self.0.requests.set_state(id, RequestState::Done),
            Err(reason) => self.0.requests.set_state(id, RequestState::Failed(reason)),
        }
        self.tell();
    }

    /// Opravit at a failed step of the diagnostics: the add-on is removed
    /// and installed again, then `done` (spec features/app/repair.md
    /// §Tlačítko Opravit, `repair/R3`).
    pub fn repair(&self, id: &str, done: Box<dyn FnOnce() + Send>) {
        let Some(addon) = addons::find(id) else {
            return done();
        };
        let service = self.clone();
        self.0.runtime.spawn(async move {
            if service.installed().iter().any(|a| a.id == addon.id) {
                service.run_uninstall(addon).await;
            }
            service.run_install(addon, "user").await;
            crate::repair::done(
                crate::repair::OperationKind::AddonInstall,
                "addon_installed_again",
            );
            done();
        });
    }

    /// Opravit for Linux, files and commands: the system part is made again
    /// at the next start of Linux, which `done` (a new diagnostics) causes
    /// (`repair/R2`, `repair/R3`).
    pub fn repair_system(&self, done: Box<dyn FnOnce() + Send>) {
        let service = self.clone();
        self.0.runtime.spawn(async move {
            let _one = service.0.one.lock().await;
            if let Err(e) = crate::repair::remake_system(&service.0.state) {
                note("repair_not_saved", "app/state_write", &e);
            }
            service.0.linux.stop(Duration::from_secs(30)).await;
            done();
        });
    }

    /// Removes `id` (`addons/R3`); a failure keeps it installed with the
    /// reason and Zkusit znovu (§Selhání odinstalace).
    pub fn uninstall(&self, id: &str) {
        let Some(addon) = addons::find(id) else {
            return;
        };
        let service = self.clone();
        self.0
            .runtime
            .spawn(async move { service.run_uninstall(addon).await });
    }

    async fn run_uninstall(&self, addon: &'static Addon) {
        {
            let mut busy = lock(&self.0.busy);
            if working(&busy, addon.id) {
                drop(busy);
                self.refused_start(addon.id, "user");
                return;
            }
            busy.insert(addon.id.to_owned(), Shown::Uninstalling);
        }
        self.tell();
        let started = std::time::Instant::now();
        let removed = {
            let _turn = self.turn(addon.id, Shown::Uninstalling).await;
            // Only what the installation added (purge_list); read in the
            // turn, after an installation before it has saved its record.
            let purged = store::State::load(&self.0.state)
                .map(|s| purge_list(&s, addon))
                .unwrap_or_else(|_| addon.packages.iter().map(|p| (*p).to_owned()).collect());
            let packages: Vec<&str> = purged.iter().map(String::as_str).collect();
            match self.call().await {
                Ok(call) => {
                    let began = std::time::Instant::now();
                    let record =
                        begin_record(&self.0.state, OperationKind::AddonUninstall, addon.id);
                    let result = call.uninstall_addon(&packages).await;
                    drop(record);
                    match result {
                        Ok(()) => Ok(()),
                        Err(e) if ended_soon(&call).await => Err((
                            addons::UninstallFailure::Interrupted(take_ending(began).0),
                            e,
                        )),
                        Err(e) => Err((addons::UninstallFailure::of_apt(&e), e)),
                    }
                }
                Err(e) => Err((addons::UninstallFailure::Other, e)),
            }
        };
        crate::logbook::event(crate::logbook::Component::Addons, "addon_uninstall")
            .tag("addon_id", addon.id)
            .tag("actor", "user")
            .took(started.elapsed())
            .result(removed.as_ref().map(|_| ()).map_err(|(f, _)| f.code()))
            .log();
        match removed {
            Ok(()) => {
                let saved = store::change_state(&self.0.state, |s| {
                    s.installed_addons.retain(|a| a.id != addon.id);
                    Ok(())
                });
                if let Err(e) = saved {
                    note("addon_not_saved", "app/state_write", &e);
                }
                lock(&self.0.busy).remove(addon.id);
            }
            Err((failure, e)) => {
                note("addon_not_removed", "addons/uninstall_failed", &e);
                // Stays in installed_addons, shown installed with the reason.
                lock(&self.0.busy).insert(addon.id.to_owned(), Shown::UninstallFailed(failure));
            }
        }
        self.tell();
    }

    /// After a start of Linux: add-ons of the record whose packages are not
    /// in the system part (a new one, or a failed installation) are
    /// installed without asking; unknown ids are forgotten (entities.md
    /// §InstalledAddon). An add-on in `interrupted` is installed again even
    /// when its packages look present (U-143).
    /// Recorded add-ons in `ids` are shown installing from now on, before
    /// the clean-up of Linux decides whether they are installed again
    /// (U-156: never „installed“ meanwhile).
    pub fn prepare(&self, ids: &[String]) {
        // A new Linux runs: what was told about the end of the previous
        // one is no longer news (U-159).
        lock(&ENDING).take();
        self.0.settle.send_modify(|s| s.0 = true);
        let installed = self.installed();
        {
            let mut busy = lock(&self.0.busy);
            let mut prepared = lock(&self.0.prepared);
            for id in ids {
                if installed.iter().any(|a| &a.id == id) && !working(&busy, id) {
                    busy.insert(id.clone(), Shown::Installing);
                    prepared.insert(id.clone());
                }
            }
        }
        self.tell();
    }

    /// Prepared add-ons the core did not install again are shown by their
    /// record again.
    fn release_prepared(&self) {
        let left = std::mem::take(&mut *lock(&self.0.prepared));
        if left.is_empty() {
            return;
        }
        {
            let mut busy = lock(&self.0.busy);
            for id in &left {
                if busy.get(id) == Some(&Shown::Installing) {
                    busy.remove(id);
                }
            }
        }
        self.tell();
    }

    pub async fn after_start(&self, interrupted: &[String]) {
        self.reinstall(interrupted).await;
        self.release_prepared();
    }

    /// The clean-up after the start has ended; waiting installations go on.
    fn settled(&self) {
        self.0.settle.send_modify(|s| {
            if s.0 {
                *s = (false, s.1 + 1);
            }
        });
    }

    /// Waits until no clean-up runs and, for an installation going on after
    /// a restart, until the clean-up after that restart has ended.
    async fn wait_settled(&self, after: Option<u64>) {
        let mut seen = self.0.settle.subscribe();
        let ready = |s: &(bool, u64)| !s.0 && after.is_none_or(|n| s.1 > n);
        let waited = tokio::time::timeout(Duration::from_secs(600), seen.wait_for(ready)).await;
        if waited.is_err() {
            note(
                "addon_settle_timeout",
                "addons/settle_timeout",
                "clean-up after start",
            );
        }
    }

    async fn reinstall(&self, interrupted: &[String]) {
        let settled = Settled(self);
        self.reinstall_settling(interrupted, settled).await;
    }

    async fn reinstall_settling(&self, interrupted: &[String], settled: Settled<'_>) {
        let installed = self.installed();
        let unknown: Vec<String> = installed
            .iter()
            .filter(|a| addons::find(&a.id).is_none())
            .map(|a| a.id.clone())
            .collect();
        if !unknown.is_empty() {
            let _ = store::change_state(&self.0.state, |s| {
                s.installed_addons.retain(|a| !unknown.contains(&a.id));
                Ok(())
            });
        }
        let Some(call) = self.0.linux.current() else {
            return;
        };
        // A first installation that was interrupted leaves packages dpkg
        // takes for installed, but written without flushing, so their files
        // may be lost: they go, the add-on is in its former state and the
        // next installation starts clean (U-155, addons.md §Instalace).
        for id in interrupted {
            if installed.iter().any(|a| &a.id == id) {
                continue;
            }
            let Some(addon) = addons::find(id) else {
                continue;
            };
            if let Err(e) = call.uninstall_addon(addon.packages).await {
                crate::logbook::warning(
                    crate::logbook::Component::Addons,
                    "addon_not_cleaned",
                    "addons/uninstall_failed",
                )
                .detail(&e)
                .log();
            }
        }
        drop(settled);
        for record in installed {
            let Some(addon) = addons::find(&record.id) else {
                continue;
            };
            if !due_again(&record, interrupted)
                && matches!(call.addon_present(addon).await, Ok(true))
            {
                continue;
            }
            self.run_install(addon, "app").await;
        }
    }

    /// Stop work (`ui/R14`): requests are denied.
    pub fn stop_work(&self) {
        self.0.requests.clear();
    }

    /// Diagnostics (`addons/R4`): `None` for a skipped add-on.
    pub async fn check(&self, id: &str) -> Option<Result<(), String>> {
        let addon = addons::find(id)?;
        let record = self.installed().into_iter().find(|a| a.id == id)?;
        if let Status::Failed(reason) = record.status {
            return Some(Err(reason.code().to_owned()));
        }
        Some(match self.call().await {
            Ok(call) => call.check_addon(addon).await,
            Err(e) => Err(e),
        })
    }

    /// The system part written without flushing for the installation;
    /// `false` when it stays as it is (spec features/app/addons.md
    /// §Instalace: then nothing is told).
    async fn writes_without_flush(&self, call: &Call) -> bool {
        let now = jiff::Timestamp::now().as_second().max(0) as u64;
        if let Err(e) = store::change_state(&self.0.state, |s| {
            s.system_disk_unsafe_since = Some(now);
            Ok(())
        }) {
            note("system_disk_flush_kept", "app/state_write", &e);
            return false;
        }
        match call.set_system_no_flush(true).await {
            Ok(()) => true,
            Err(e) => {
                note("system_disk_flush_kept", "addons/no_flush_refused", &e);
                self.forget_unsafe();
                false
            }
        }
    }

    /// Back to flushing after the installation. An interrupted Linux keeps
    /// the record for the check at the next start (spec
    /// features/app/repair.md §Poškozená systémová část); one that cannot
    /// switch back is turned off properly.
    async fn writes_with_flush(&self, call: &Call) {
        if !call.is_current() {
            return;
        }
        match call.flush_system().await {
            Ok(()) => self.forget_unsafe(),
            Err(e) => {
                note("linux_stopped_for_flush", "addons/flush_not_restored", &e);
                self.0.linux.stop(Duration::from_secs(30)).await;
            }
        }
    }

    fn forget_unsafe(&self) {
        if let Err(e) = store::change_state(&self.0.state, |s| {
            s.system_disk_unsafe_since = None;
            Ok(())
        }) {
            note("system_disk_record_kept", "app/state_write", &e);
        }
    }

    /// Linux for the work of the service; started when needed and waited
    /// for (`sandbox/R11`).
    async fn call(&self) -> Result<Call, String> {
        loop {
            match self.0.linux.ready() {
                Ok(call) => return Ok(call),
                Err(NotReady::Failed(reason)) => return Err(reason),
                Err(NotReady::Starting) => tokio::time::sleep(Duration::from_millis(300)).await,
            }
        }
    }
}

/// The record is installed again after a start of Linux whatever its
/// packages: it failed, or its installation was interrupted (U-143).
fn due_again(record: &InstalledAddon, interrupted: &[String]) -> bool {
    record.status != Status::Installed || interrupted.contains(&record.id)
}

/// The turn of one work; frees it for the next one.
struct Turn<'a> {
    _guard: tokio::sync::MutexGuard<'a, ()>,
    current: &'a Mutex<Option<&'static str>>,
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        *lock(self.current) = None;
    }
}

use crate::repair::OperationKind;

/// The record of the running operation (`repair/R1`); without it the
/// operation still runs, only an interruption is not cleaned up.
fn begin_record(
    state: &std::path::Path,
    kind: OperationKind,
    target: &str,
) -> Option<crate::repair::Running> {
    crate::repair::begin(state, kind, target)
        .map_err(|e| {
            crate::logbook::warning(
                crate::logbook::Component::Addons,
                "pending_operation_not_saved",
                "app/state_write",
            )
            .detail(&e)
            .log();
        })
        .ok()
}

enum Outcome {
    Done(Result<(Vec<addons::Package>, u64), Reason>),
    /// Linux ended during the installation.
    Interrupted,
}

/// Installs `addon` in this Linux; ends as soon as Linux ends, even when
/// Linux does not answer any more (U-114).
async fn install_on(
    call: &Call,
    addon: &'static Addon,
    asked: &std::collections::BTreeSet<String>,
) -> Outcome {
    let ended = async {
        while call.is_current() {
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    };
    tokio::select! {
        result = call.install_addon(addon, asked) => {
            if result.is_err() && ended_soon(call).await {
                Outcome::Interrupted
            } else {
                Outcome::Done(result)
            }
        }
        () = ended => Outcome::Interrupted,
    }
}

/// A failed apt-get of a crashed Linux fails before the app notices the
/// end of the emulator; such a failure is an interruption.
async fn ended_soon(call: &Call) -> bool {
    for _ in 0..10 {
        if !call.is_current() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    !call.is_current()
}

/// Which clean-up an installation waits for: the one after a restart it
/// goes on after, else the one after the start of Linux it caused (U-162),
/// else only one running now.
fn settle_after(after_restart: Option<u64>, starts: bool, cleaned: u64) -> Option<u64> {
    after_restart.or(starts.then_some(cleaned))
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn note(event: &'static str, code: &'static str, e: &str) {
    crate::logbook::warning(crate::logbook::Component::Addons, event, code)
        .detail(e)
        .log();
}

/// Why Linux ends now, told before it is ended: the cause and whether an
/// installation goes on after the next start.
static ENDING: Mutex<Option<(Interruption, bool, std::time::Instant)>> = Mutex::new(None);

/// Tests that use ENDING run one at a time.
#[cfg(test)]
static ENDING_TESTS: Mutex<()> = Mutex::new(());
static LAST_CAUSE: Mutex<Interruption> = Mutex::new(Interruption::TurnedOff);

/// Linux is about to end for `cause`; `resume` for a restart the user
/// confirmed for a change related to the installation.
pub fn linux_ending(cause: Interruption, resume: bool) {
    *lock(&ENDING) = Some((cause, resume, std::time::Instant::now()));
}

/// The told cause, once; an untold end is a crash.
fn take_ending(since: std::time::Instant) -> (Interruption, bool) {
    // Told before the interrupted work began, it was about another end
    // (U-159).
    let told = lock(&ENDING)
        .take()
        .filter(|(_, _, at)| *at >= since)
        .map(|(cause, resume, _)| (cause, resume))
        .unwrap_or((Interruption::Crashed, false));
    *lock(&LAST_CAUSE) = told.0;
    told
}

fn last_cause() -> Interruption {
    *lock(&LAST_CAUSE)
}

/// Failures of the last installation shown in the window, for the
/// diagnostics of a new add-on that has no record (U-115).
static SHOWN_FAILURES: Mutex<BTreeMap<String, Reason>> = Mutex::new(BTreeMap::new());

/// Why the last installation of `id` failed, while the window shows it.
pub fn shown_failure(id: &str) -> Option<Reason> {
    lock(&SHOWN_FAILURES).get(id).copied()
}

/// Installing or uninstalling now; a shown failure is no work.
fn working(busy: &BTreeMap<String, Shown>, id: &str) -> bool {
    matches!(
        busy.get(id),
        Some(Shown::Installing | Shown::Uninstalling | Shown::Waiting(_))
    )
}

/// After an installation: a failure stays shown with its reason and Try
/// again until the next attempt (U-98), success leaves it to the record.
fn settle(busy: &mut BTreeMap<String, Shown>, id: &str, failed: Option<Reason>) {
    {
        let mut shown = lock(&SHOWN_FAILURES);
        match failed {
            Some(reason) => shown.insert(id.to_owned(), reason),
            None => shown.remove(id),
        };
    }
    match failed {
        Some(reason) => busy.insert(id.to_owned(), Shown::Failed(reason)),
        None => busy.remove(id),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_installation_stays_shown_and_can_be_retried() {
        let mut busy = BTreeMap::new();
        busy.insert("browser".to_owned(), Shown::Installing);
        assert!(working(&busy, "browser"));
        settle(&mut busy, "browser", Some(Reason::NoInternet));
        let views = addons::views(&[], &busy);
        let browser = views.iter().find(|v| v.id == "browser").unwrap();
        assert_eq!(browser.shown, Shown::Failed(Reason::NoInternet));
        // The diagnostics tell the failure, not "not installed" (U-115).
        assert_eq!(shown_failure("browser"), Some(Reason::NoInternet));
        assert!(!working(&busy, "browser"), "Try again starts it again");
        settle(&mut busy, "browser", None);
        assert!(busy.is_empty());
        assert_eq!(shown_failure("browser"), None);
    }

    /// An installation interrupted by the end of Linux is no failure: the
    /// request waits for the user again and calls go on preparing (U-113).
    #[test]
    fn an_interrupted_installation_is_no_failure() {
        let requests = addons::Requests::default();
        let first = requests.ask("browser", "p", "claude-ai", "web", Duration::ZERO);
        assert_eq!(first, Answer::Preparing);
        requests.set_state("browser", RequestState::Installing);
        requests.set_state(
            "browser",
            RequestState::Interrupted(Interruption::TurnedOff),
        );
        let again = requests.ask(
            "browser",
            "p",
            "claude-ai",
            "web",
            Duration::from_millis(50),
        );
        assert_eq!(again, Answer::Preparing);
        assert!(requests.waiting("browser"));
        assert!(
            requests
                .open()
                .iter()
                .all(|r| r.state == RequestState::Interrupted(Interruption::TurnedOff))
        );
    }

    /// The cause told before Linux ends is used once; an untold end counts
    /// as a crash; only a confirmed restart goes on.
    #[test]
    fn the_cause_of_an_interruption_is_the_told_one() {
        let _one = ENDING_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        let began = std::time::Instant::now();
        linux_ending(Interruption::Restarted, true);
        assert_eq!(take_ending(began), (Interruption::Restarted, true));
        assert_eq!(last_cause(), Interruption::Restarted);
        assert_eq!(take_ending(began), (Interruption::Crashed, false));
        // U-159: told before the interrupted work began, it is not its end.
        linux_ending(Interruption::Restarted, true);
        let later = std::time::Instant::now();
        assert_eq!(take_ending(later), (Interruption::Crashed, false));
    }

    /// Vypnout Linux? tells a running installation and the window shows
    /// the interruption with Nainstalovat znovu.
    #[test]
    fn a_running_installation_is_told_before_linux_ends() {
        let mut busy = BTreeMap::new();
        assert_eq!(addons::stop_line(&addons::views(&[], &busy)), None);
        busy.insert("browser".to_owned(), Shown::Installing);
        let line = addons::stop_line(&addons::views(&[], &busy)).unwrap();
        assert!(line.contains(&addons::name("browser")), "{line}");
        busy.insert(
            "browser".to_owned(),
            Shown::Interrupted(Interruption::StoppedWork),
        );
        let views = addons::views(&[], &busy);
        assert_eq!(addons::installing(&views), None);
        assert!(!working(&busy, "browser"), "Nainstalovat znovu starts it");
    }
}

/// What the uninstallation of `addon` purges (features/app/addons.md
/// §Doplňky v Nastavení): its packages and all its installation added,
/// except those the agent asked for and those another installed add-on has.
pub fn purge_list(state: &store::State, addon: &addons::Addon) -> Vec<String> {
    // Only what the installation added: a package of the add-on that was in
    // the image before (fonts-dejavu-core) stays. Without a record the
    // add-on's own packages are the best guess.
    let mut list: std::collections::BTreeSet<String> =
        match state.installed_addons.iter().find(|a| a.id == addon.id) {
            Some(record) => record.packages.iter().map(|p| p.name.clone()).collect(),
            None => addon.packages.iter().map(|p| (*p).to_owned()).collect(),
        };
    for other in state.installed_addons.iter().filter(|a| a.id != addon.id) {
        for p in &other.packages {
            list.remove(&p.name);
        }
        if let Some(known) = addons::find(&other.id) {
            for p in known.packages {
                list.remove(*p);
            }
        }
    }
    list.retain(|p| !state.installed_packages.contains(p));
    list.into_iter().collect()
}

#[cfg(test)]
mod purge_tests {
    use super::*;

    #[test]
    fn purge_takes_what_the_installation_added_but_not_the_agents_packages() {
        let addon = addons::find("browser").expect("the browser add-on");
        let mut state = store::State::default();
        let package = |name: &str| addons::Package {
            name: name.into(),
            version: "1".into(),
        };
        state.installed_addons.push(addons::InstalledAddon {
            id: addon.id.to_owned(),
            installed_at: "2026-12-30T00:00:00Z".into(),
            packages: vec![package("libllvm19"), package("nodejs")],
            size_bytes: 0,
            status: addons::Status::Installed,
        });
        state.installed_packages.insert("nodejs".into());
        let list = purge_list(&state, addon);
        assert!(list.contains(&"libllvm19".to_owned()), "{list:?}");
        assert!(!list.contains(&"nodejs".to_owned()), "{list:?}");
        assert!(!list.contains(&"fonts-dejavu-core".to_owned()), "{list:?}");
    }
}

#[cfg(test)]
mod queue_tests {
    use super::*;

    /// U-159: a told end nobody took is dropped when the next Linux runs,
    /// so a later kill of the emulator is a crash, not a restart. (ENDING
    /// is shared, hence beside its other use in one test.)
    #[test]
    fn a_told_end_nobody_took_is_dropped_at_the_next_start() {
        let _one = ENDING_TESTS.lock().unwrap_or_else(|e| e.into_inner());
        linux_ending(Interruption::Restarted, true);
        let dir = tempfile::tempdir().unwrap();
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let began = std::time::Instant::now();
        linux_ending(Interruption::Restarted, true);
        service(dir.path(), &runtime).prepare(&[]);
        assert_eq!(take_ending(began), (Interruption::Crashed, false));
    }

    /// U-159: an installation waits while the clean-up after a start of
    /// Linux runs; one going on after a restart waits for the clean-up
    /// after that restart.
    #[test]
    fn an_installation_waits_for_the_clean_up_after_the_start() {
        let dir = tempfile::tempdir().unwrap();
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let service = service(dir.path(), &runtime);
        service.0.settle.send_modify(|s| s.0 = true);
        let waiting = {
            let s = service.clone();
            runtime.spawn(async move { s.wait_settled(None).await })
        };
        std::thread::sleep(Duration::from_millis(200));
        assert!(!waiting.is_finished(), "went on during the clean-up");
        drop(Settled(&service));
        runtime.block_on(waiting).unwrap();
        // After a restart: the clean-up counted before does not count.
        let before = service.0.settle.borrow().1;
        let waiting = {
            let s = service.clone();
            runtime.spawn(async move { s.wait_settled(Some(before)).await })
        };
        std::thread::sleep(Duration::from_millis(200));
        assert!(!waiting.is_finished(), "did not wait for the new start");
        service.0.settle.send_modify(|s| s.0 = true);
        drop(Settled(&service));
        runtime.block_on(waiting).unwrap();
    }

    /// U-162: Install again while Linux is off waits for the clean-up after
    /// the start it causes, even before that clean-up begins.
    #[test]
    fn an_installation_that_starts_linux_waits_for_its_clean_up() {
        assert_eq!(settle_after(None, true, 3), Some(3));
        assert_eq!(settle_after(None, false, 3), None);
        assert_eq!(settle_after(Some(5), true, 3), Some(5));
        let dir = tempfile::tempdir().unwrap();
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let service = service(dir.path(), &runtime);
        let cleaned = service.0.settle.borrow().1;
        let waiting = {
            let s = service.clone();
            runtime.spawn(async move { s.wait_settled(settle_after(None, true, cleaned)).await })
        };
        std::thread::sleep(Duration::from_millis(200));
        assert!(!waiting.is_finished(), "went on before the clean-up began");
        service.prepare(&[]);
        std::thread::sleep(Duration::from_millis(200));
        assert!(!waiting.is_finished(), "went on during the clean-up");
        drop(Settled(&service));
        runtime.block_on(waiting).unwrap();
    }

    fn service(dir: &std::path::Path, runtime: &tokio::runtime::Runtime) -> AddonService {
        AddonService::new(
            Linux::without_image(dir),
            dir.join("state.yaml"),
            runtime.handle().clone(),
        )
    }

    fn installed_browser(state: &std::path::Path) {
        store::change_state(state, |s| {
            s.installed_addons.push(InstalledAddon {
                id: "browser".into(),
                installed_at: "2026-12-30T00:00:00Z".into(),
                packages: vec![addons::Package {
                    name: "chromium".into(),
                    version: "1".into(),
                }],
                size_bytes: 5,
                status: Status::Installed,
            });
            Ok(())
        })
        .unwrap();
    }

    fn shown_browser(service: &AddonService) -> Shown {
        service
            .info()
            .views
            .into_iter()
            .find(|v| v.id == "browser")
            .unwrap()
            .shown
    }

    async fn until(service: &AddonService, want: impl Fn(Shown) -> bool) -> Shown {
        for _ in 0..600 {
            let shown = shown_browser(service);
            if want(shown) {
                return shown;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("{:?}", shown_browser(service));
    }

    /// addons.md §Akceptační kritéria 11: a failed purge keeps the add-on
    /// installed, shows the reason with Zkusit znovu and records it.
    #[test]
    fn a_failed_uninstallation_keeps_the_addon_installed() {
        let dir = tempfile::tempdir().unwrap();
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let service = service(dir.path(), &runtime);
        installed_browser(&dir.path().join("state.yaml"));
        assert_eq!(shown_browser(&service), Shown::Installed);
        service.uninstall("browser");
        let shown = runtime.block_on(until(&service, |s| matches!(s, Shown::UninstallFailed(_))));
        assert_eq!(
            shown,
            Shown::UninstallFailed(addons::UninstallFailure::Other)
        );
        let state = State::load(&dir.path().join("state.yaml")).unwrap();
        assert!(state.installed_addons.iter().any(|a| a.id == "browser"));
        let view = service
            .info()
            .views
            .into_iter()
            .find(|v| v.id == "browser")
            .unwrap();
        assert_eq!(view.size_bytes, Some(5), "shown installed with its size");
        assert!(crate::logbook::caught::any(&["addon_uninstall", "other"]));
        // Zkusit znovu starts it again.
        assert!(!working(&lock(&service.0.busy), "browser"));
    }

    #[test]
    fn the_reason_of_a_failed_purge_comes_from_system_apt() {
        use addons::UninstallFailure;
        assert_eq!(
            UninstallFailure::of_apt("E: x\nBOXMYBOT-APT disk_full\n"),
            UninstallFailure::DiskFull
        );
        assert_eq!(
            UninstallFailure::of_apt("BOXMYBOT-APT repository_error"),
            UninstallFailure::Other
        );
        assert_eq!(
            UninstallFailure::Interrupted(Interruption::TurnedOff).text(),
            Interruption::TurnedOff.text()
        );
    }

    /// addons.md §Akceptační kritéria 12: while an installation runs (also
    /// the one again after a start of Linux) another start makes no second
    /// one, the window keeps showing it and the refused start is recorded;
    /// work queued behind another add-on shows it waiting.
    /// addons.md AK 12 and AK 13 (U-156): a recorded add-on the core may
    /// install again after an interrupted removal is shown installing at
    /// once, never installed; the diagnostics and the browser see the
    /// installation; the core's installation takes the mark over, a start
    /// from the window is refused, and with nothing to install again the
    /// record shows again.
    #[test]
    fn an_add_on_prepared_for_installing_again_is_shown_installing() {
        let dir = tempfile::tempdir().unwrap();
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let service = service(dir.path(), &runtime);
        installed_browser(&dir.path().join("state.yaml"));
        service.prepare(&["browser".to_owned()]);
        assert_eq!(shown_browser(&service), Shown::Installing);
        assert!(service.installing_now().contains("browser"));
        service.install("browser");
        runtime.block_on(async {
            for _ in 0..100 {
                if crate::logbook::caught::any(&["addon_start_refused", "actor=\"user\""]) {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("the refused start is not recorded");
        });
        assert_eq!(shown_browser(&service), Shown::Installing);
        // The core installs it again: not refused, it runs (and here fails
        // for lack of Linux).
        let addon = addons::find("browser").unwrap();
        runtime.block_on(service.run_install(addon, "app"));
        assert!(!crate::logbook::caught::any(&[
            "addon_start_refused",
            "actor=\"app\""
        ]));
        assert!(!service.installing_now().contains("browser"));
        // Prepared and not installed again: the record is shown.
        service.prepare(&["browser".to_owned()]);
        service.release_prepared();
        assert!(!service.installing_now().contains("browser"));
        assert!(!working(&lock(&service.0.busy), "browser"));
    }

    #[test]
    fn a_second_start_joins_the_running_one() {
        let dir = tempfile::tempdir().unwrap();
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let service = service(dir.path(), &runtime);
        installed_browser(&dir.path().join("state.yaml"));
        // Another add-on holds the turn.
        let held = runtime.block_on(service.0.one.lock());
        *lock(&service.0.current) = Some("browser");
        let s = service.clone();
        let addon = addons::find("browser").unwrap();
        runtime.spawn(async move { s.run_install(addon, "app").await });
        let shown = runtime.block_on(until(&service, |s| matches!(s, Shown::Waiting(_))));
        assert_eq!(
            shown,
            Shown::Waiting(addons::catalog_index("browser").unwrap())
        );
        assert!(working(&lock(&service.0.busy), "browser"));
        // Nainstalovat from the window meanwhile.
        service.install("browser");
        runtime.block_on(async {
            for _ in 0..100 {
                if crate::logbook::caught::any(&["addon_start_refused", "actor=\"user\""]) {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("the refused start is not recorded");
        });
        assert_eq!(shown_browser(&service), shown);
        *lock(&service.0.current) = None;
        drop(held);
        // Its turn: it runs, here it fails for lack of Linux, and ends shown.
        let end = runtime.block_on(until(&service, |s| {
            !matches!(s, Shown::Waiting(_) | Shown::Installing)
        }));
        assert!(matches!(end, Shown::Failed(_)), "{end:?}");
    }

    /// U-143: an interrupted installation again after a new system part is
    /// repeated at the next start even when the packages look present.
    #[test]
    fn an_interrupted_installation_is_due_again() {
        let record = InstalledAddon {
            id: "browser".into(),
            installed_at: String::new(),
            packages: vec![],
            size_bytes: 0,
            status: Status::Installed,
        };
        assert!(!super::due_again(&record, &[]));
        assert!(super::due_again(&record, &["browser".into()]));
        let failed = InstalledAddon {
            status: Status::Failed(crate::addons::Reason::NoInternet),
            ..record
        };
        assert!(super::due_again(&failed, &[]));
    }
}
