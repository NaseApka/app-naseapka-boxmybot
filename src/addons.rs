//! Add-ons (spec features/app/addons.md): sets of Debian packages the core
//! installs into the system part of Linux on request. The catalog is in the
//! code; requests of agents live only in memory and only the user decides.

use std::collections::BTreeMap;
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// One add-on of the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Addon {
    /// `[a-z][a-z0-9-]*`; texts are `addon-<id>-name` and
    /// `addon-<id>-description`.
    pub id: &'static str,
    /// Debian packages it installs.
    pub packages: &'static [&'static str],
    /// Script of the image that checks it works (`addons/R4`).
    pub check: &'static str,
}

/// Every add-on there is (`addons/R1`).
pub const CATALOG: &[Addon] = &[Addon {
    id: "browser",
    packages: &[
        "chromium",
        "fonts-dejavu-core",
        "fonts-liberation",
        "fonts-noto-core",
        // The window of the user (spec features/browser/control.md §Ruční okno).
        "xvfb",
        "x11vnc",
        "novnc",
        "websockify",
    ],
    check: "/usr/lib/boxmybot/addon-check-browser",
}];

/// Index of `id` in the catalog, for `Shown::Waiting`.
pub fn catalog_index(id: &str) -> Option<usize> {
    CATALOG.iter().position(|a| a.id == id)
}

/// The add-on at `index` of the catalog.
pub fn at(index: usize) -> Option<&'static Addon> {
    CATALOG.get(index)
}

/// The add-on `id` of the catalog.
pub fn find(id: &str) -> Option<&'static Addon> {
    CATALOG.iter().find(|a| a.id == id)
}

/// The name in the language of the window.
pub fn name(id: &str) -> String {
    match id {
        "browser" => crate::i18n::tr("addon-browser-name"),
        _ => id.to_owned(),
    }
}

/// The description in the language of the window.
pub fn description(id: &str) -> String {
    match id {
        "browser" => crate::i18n::tr("addon-browser-description"),
        _ => String::new(),
    }
}

/// The name for the agent, always English.
pub fn agent_name(id: &str) -> &'static str {
    match id {
        "browser" => "Browser",
        _ => "unknown",
    }
}

/// Why an installation failed, without technical output (`addons/R2` bod 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    NoInternet,
    RepositoryError,
    DiskFull,
    CheckFailed,
}

impl Reason {
    pub fn code(self) -> &'static str {
        match self {
            Reason::NoInternet => "no_internet",
            Reason::RepositoryError => "repository_error",
            Reason::DiskFull => "disk_full",
            Reason::CheckFailed => "check_failed",
        }
    }

    /// From the last line of `system-apt`; anything else is an error of
    /// the repository.
    pub fn of_apt(output: &str) -> Self {
        let reason = output
            .lines()
            .rev()
            .find_map(|l| l.strip_prefix("BOXMYBOT-APT "))
            .map(str::trim);
        match reason {
            Some("no_internet") => Reason::NoInternet,
            Some("disk_full") => Reason::DiskFull,
            _ => Reason::RepositoryError,
        }
    }

    /// Advice for the agent.
    pub fn advice(self) -> &'static str {
        match self {
            Reason::NoInternet => {
                "The computer is not connected to the internet. Tell the user; the installation can be retried in the BoxMyBot window once it is online."
            }
            Reason::RepositoryError => {
                "The Debian repository did not provide the packages. Tell the user; the installation can be retried in the BoxMyBot window later."
            }
            Reason::DiskFull => {
                "There is not enough free space on the disk. Tell the user to free some space and retry the installation in the BoxMyBot window."
            }
            Reason::CheckFailed => {
                "The add-on was installed but does not work, so it was removed again. Tell the user; the installation can be retried in the BoxMyBot window."
            }
        }
    }

    /// Text of the window.
    pub fn text(self) -> String {
        use crate::i18n::tr;
        match self {
            Reason::NoInternet => tr("addon-failed-no-internet"),
            Reason::RepositoryError => tr("addon-failed-repository-error"),
            Reason::DiskFull => tr("addon-failed-disk-full"),
            Reason::CheckFailed => tr("addon-failed-check-failed"),
        }
    }
}

/// What ended Linux during an installation (`features/app/addons.md`):
/// the add-on stays not installed and the window tells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Interruption {
    TurnedOff,
    Restarted,
    StoppedWork,
    AppEnded,
    Crashed,
}

impl Interruption {
    pub fn code(self) -> &'static str {
        match self {
            Interruption::TurnedOff => "turned_off",
            Interruption::Restarted => "restarted",
            Interruption::StoppedWork => "stopped_work",
            Interruption::AppEnded => "app_ended",
            Interruption::Crashed => "crashed",
        }
    }

    pub fn text(self) -> String {
        use crate::i18n::tr;
        match self {
            Interruption::TurnedOff => tr("addon-interrupted-turned-off"),
            Interruption::Restarted => tr("addon-interrupted-restarted"),
            Interruption::StoppedWork => tr("addon-interrupted-stopped-work"),
            Interruption::AppEnded => tr("addon-interrupted-app-ended"),
            Interruption::Crashed => tr("addon-interrupted-crashed"),
        }
    }
}

/// A package one installation added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Package {
    pub name: String,
    pub version: String,
}

/// State of an installed add-on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "reason", rename_all = "snake_case")]
pub enum Status {
    Installed,
    Failed(Reason),
}

/// `installed_addons` in state.yaml (entities.md §InstalledAddon).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstalledAddon {
    pub id: String,
    /// RFC 3339.
    pub installed_at: String,
    pub packages: Vec<Package>,
    pub size_bytes: u64,
    pub status: Status,
}

/// What `system-apt install` printed: the packages it added and the sum of
/// their `Installed-Size` (KiB) in bytes, without packages the agent asked
/// for (`installed_packages`, features/app/addons.md §Instalace).
pub fn added(output: &str, asked: &std::collections::BTreeSet<String>) -> (Vec<Package>, u64) {
    let mut packages = Vec::new();
    let mut size = 0u64;
    for line in output.lines() {
        let mut words = line.split_whitespace();
        if words.next() != Some("ADDED") {
            continue;
        }
        let (Some(name), Some(version)) = (words.next(), words.next()) else {
            continue;
        };
        if asked.contains(name) {
            continue;
        }
        size += words
            .next()
            .and_then(|k| k.parse::<u64>().ok())
            .unwrap_or(0)
            * 1024;
        packages.push(Package {
            name: name.to_owned(),
            version: version.to_owned(),
        });
    }
    (packages, size)
}

/// State of an add-on as the window shows it (`addons/R3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shown {
    NotInstalled,
    Installing,
    Uninstalling,
    Installed,
    Failed(Reason),
    /// Not installed: Linux ended during the installation.
    Interrupted(Interruption),
    /// Still installed: the uninstallation failed (`addons/R3`).
    UninstallFailed(UninstallFailure),
    /// Waits in the queue for the work on another add-on, its index in
    /// the catalog (`catalog_index`).
    Waiting(usize),
}

/// Why an uninstallation failed (`features/app/addons.md` §Selhání
/// odinstalace).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UninstallFailure {
    DiskFull,
    Other,
    Interrupted(Interruption),
}

impl UninstallFailure {
    pub fn code(self) -> &'static str {
        match self {
            UninstallFailure::DiskFull => "disk_full",
            UninstallFailure::Other => "other",
            UninstallFailure::Interrupted(cause) => cause.code(),
        }
    }

    /// From the error of `system-apt purge`.
    pub fn of_apt(output: &str) -> Self {
        match Reason::of_apt(output) {
            Reason::DiskFull => UninstallFailure::DiskFull,
            _ => UninstallFailure::Other,
        }
    }

    /// The short reason after „Odinstalace se nezdařila“.
    pub fn text(self) -> String {
        use crate::i18n::tr;
        match self {
            UninstallFailure::DiskFull => tr("addon-uninstall-failed-disk-full"),
            UninstallFailure::Other => tr("addon-uninstall-failed-other"),
            UninstallFailure::Interrupted(cause) => cause.text(),
        }
    }
}

/// One add-on in the settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub id: String,
    pub shown: Shown,
    /// Space it takes; known for an installed one.
    pub size_bytes: Option<u64>,
}

/// The settings list from the record and the running work.
pub fn views(installed: &[InstalledAddon], busy: &BTreeMap<String, Shown>) -> Vec<View> {
    CATALOG
        .iter()
        .map(|addon| {
            let record = installed.iter().find(|i| i.id == addon.id);
            let shown = busy.get(addon.id).copied().unwrap_or(match record {
                None => Shown::NotInstalled,
                Some(r) => match r.status {
                    Status::Installed => Shown::Installed,
                    Status::Failed(reason) => Shown::Failed(reason),
                },
            });
            View {
                id: addon.id.to_owned(),
                shown,
                size_bytes: record
                    .filter(|r| r.status == Status::Installed)
                    .map(|r| r.size_bytes),
            }
        })
        .collect()
}

/// The add-on being installed now, for the line in Vypnout Linux?
pub fn installing(views: &[View]) -> Option<&str> {
    views
        .iter()
        .find(|v| v.shown == Shown::Installing)
        .map(|v| v.id.as_str())
}

/// The line of Vypnout Linux? and of a restart during an installation.
pub fn stop_line(views: &[View]) -> Option<String> {
    installing(views)
        .map(|id| crate::i18n::tr_args("addon-stop-interrupts", &[("addon", name(id).into())]))
}

/// Everything the window shows about add-ons.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Info {
    pub requests: Vec<RequestView>,
    pub views: Vec<View>,
}

/// How long a call waits for the decision and the installation.
pub const WAIT: Duration = Duration::from_secs(30);

/// What a call that needs a missing add-on gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Installed meanwhile: the call goes on.
    Ready,
    /// Still waiting for the user or installing; not an error.
    Preparing,
    Denied,
    Failed(Reason),
}

/// The text of [`Answer::Preparing`] (`addons/R2` bod 3).
pub fn preparing_text(id: &str) -> String {
    format!(
        "The {} add-on is being prepared (waiting for the user or installing), this is not an error. Call the same tool again right away and keep retrying for at least 5 minutes.",
        agent_name(id)
    )
}

/// The error `addon_denied` (`addons/R2` bod 4).
pub fn denied_text(id: &str) -> String {
    format!(
        "addon_denied: The {} add-on is not installed and the user did not allow installing it. Do not retry; tell the user that this function needs the add-on, which can be installed in BoxMyBot settings.",
        agent_name(id)
    )
}

/// The error `addon_install_failed` (`addons/R2` bod 5).
pub fn failed_text(id: &str, reason: Reason) -> String {
    format!(
        "addon_install_failed ({}): The {} add-on could not be installed. {}",
        reason.code(),
        agent_name(id),
        reason.advice()
    )
}

/// The sentence of a request, the same in the window and the notice.
pub fn request_title(client: &str, project: &str, addon: &str) -> String {
    crate::i18n::tr_args(
        "addon-request",
        &[
            ("client", agent_display(client).into()),
            ("project", project.to_owned().into()),
            ("addon", name(addon).into()),
        ],
    )
}

#[cfg(feature = "mcp")]
fn agent_display(client: &str) -> String {
    crate::agents::display_name(client).to_owned()
}

#[cfg(not(feature = "mcp"))]
fn agent_display(client: &str) -> String {
    client.to_owned()
}

/// State of a request (entities.md §AddonRequest).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestState {
    Pending,
    Installing,
    Done,
    Failed(Reason),
    /// Waits for the user again: Nainstalovat znovu or Odmítnout.
    Interrupted(Interruption),
}

/// A request as the window shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestView {
    pub id: u64,
    pub addon: String,
    /// Display names of the agent and the project of the first call.
    pub client: String,
    pub project: String,
    pub state: RequestState,
}

/// The decision of the user in the window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decision {
    pub id: u64,
    pub install: bool,
}

struct Request {
    id: u64,
    client: String,
    project: String,
    project_ids: Vec<String>,
    state: RequestState,
}

type Listener = Box<dyn Fn(Vec<RequestView>) + Send + Sync>;

#[derive(Default)]
struct Entries {
    /// By add-on: at most one request each.
    open: BTreeMap<String, Request>,
    /// Add-ons installed while calls waited; they go on.
    ready: BTreeMap<String, u64>,
    next_id: u64,
}

/// Requests of agents for add-ons (`addons/R2`).
#[derive(Default)]
pub struct Requests {
    entries: Mutex<Entries>,
    changed: Condvar,
    listener: Mutex<Option<Listener>>,
}

impl Requests {
    fn lock(&self) -> MutexGuard<'_, Entries> {
        self.entries.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn set_listener(&self, listener: impl Fn(Vec<RequestView>) + Send + Sync + 'static) {
        *self.listener.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(listener));
        self.tell();
    }

    fn tell(&self) {
        if let Some(listener) = &*self.listener.lock().unwrap_or_else(|e| e.into_inner()) {
            listener(self.open());
        }
    }

    /// Requests shown in the window.
    pub fn open(&self) -> Vec<RequestView> {
        self.lock()
            .open
            .iter()
            .filter(|(_, r)| r.state != RequestState::Done)
            .map(|(addon, r)| RequestView {
                id: r.id,
                addon: addon.clone(),
                client: r.client.clone(),
                project: r.project.clone(),
                state: r.state,
            })
            .collect()
    }

    /// A call needs `addon`: joins or makes its request and waits up to
    /// `wait` for the user and the installation. `installed` tells whether
    /// it is installed now (checked again after every change).
    pub fn ask(
        &self,
        addon: &str,
        project_id: &str,
        client: &str,
        project: &str,
        wait: Duration,
    ) -> Answer {
        let deadline = Instant::now() + wait;
        let mut entries = self.lock();
        let made = !entries.open.contains_key(addon);
        if made {
            entries.next_id += 1;
            let id = entries.next_id;
            entries.open.insert(
                addon.to_owned(),
                Request {
                    id,
                    client: client.to_owned(),
                    project: project.to_owned(),
                    project_ids: Vec::new(),
                    state: RequestState::Pending,
                },
            );
        }
        let id = {
            let request = entries.open.get_mut(addon).expect("made above");
            if !request.project_ids.iter().any(|p| p == project_id) {
                request.project_ids.push(project_id.to_owned());
            }
            request.id
        };
        if made {
            drop(entries);
            self.tell();
            entries = self.lock();
        }
        loop {
            if entries.ready.get(addon) == Some(&id) {
                return Answer::Ready;
            }
            match entries.open.get(addon) {
                Some(r) if r.id == id => match r.state {
                    RequestState::Done => return Answer::Ready,
                    RequestState::Failed(reason) => return Answer::Failed(reason),
                    RequestState::Pending
                    | RequestState::Installing
                    | RequestState::Interrupted(_) => {}
                },
                // Gone without installing: denied, Stop work or the end.
                _ => return Answer::Denied,
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Answer::Preparing;
            }
            entries = self
                .changed
                .wait_timeout(entries, left)
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
    }

    /// The add-on of the request `id`, when it is still open.
    pub fn addon_of(&self, id: u64) -> Option<String> {
        self.lock()
            .open
            .iter()
            .find(|(_, r)| r.id == id)
            .map(|(a, _)| a.clone())
    }

    /// The request of `addon` is installing, done or failed.
    pub fn set_state(&self, addon: &str, state: RequestState) {
        {
            let mut entries = self.lock();
            let Some(request) = entries.open.get_mut(addon) else {
                return;
            };
            request.state = state;
            if state == RequestState::Done {
                let id = request.id;
                entries.ready.insert(addon.to_owned(), id);
                entries.open.remove(addon);
            }
        }
        self.changed.notify_all();
        self.tell();
    }

    /// Denied by the user, or Stop work: waiting calls get `addon_denied`.
    pub fn remove(&self, addon: &str) {
        self.lock().open.remove(addon);
        self.changed.notify_all();
        self.tell();
    }

    /// Stop work ends every request (`ui/R14`).
    pub fn clear(&self) {
        self.lock().open.clear();
        self.changed.notify_all();
        self.tell();
    }

    /// The request of `addon` is still pending or installing.
    pub fn waiting(&self, addon: &str) -> bool {
        self.lock().open.get(addon).is_some_and(|r| {
            matches!(
                r.state,
                RequestState::Pending | RequestState::Installing | RequestState::Interrupted(_)
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn the_catalog_has_valid_ids_and_texts() {
        for addon in CATALOG {
            let mut chars = addon.id.chars();
            assert!(chars.next().is_some_and(|c| c.is_ascii_lowercase()));
            assert!(chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'));
            assert!(!addon.packages.is_empty());
            #[cfg(feature = "vm")]
            for package in addon.packages {
                assert!(crate::linux::check_package(package).is_ok(), "{package}");
            }
        }
        assert!(find("browser").unwrap().packages.contains(&"chromium"));
        assert!(find("other").is_none());
    }

    #[test]
    fn added_packages_and_their_size() {
        let out = "Reading lists\nADDED chromium 140.0-1 300000\nADDED fonts-noto-core 2024-1 1000\nBOXMYBOT-DONE\n";
        let (packages, size) = added(out, &Default::default());
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "chromium");
        assert_eq!(size, 301_000 * 1024);
        // A package the agent asked for is not the add-on's (U-164).
        let asked = ["fonts-noto-core".to_owned()].into();
        let (packages, size) = added(out, &asked);
        assert_eq!(packages.len(), 1);
        assert_eq!(size, 300_000 * 1024);
    }

    #[test]
    fn reasons_from_apt() {
        assert_eq!(
            Reason::of_apt("x\nBOXMYBOT-APT no_internet\n"),
            Reason::NoInternet
        );
        assert_eq!(Reason::of_apt("BOXMYBOT-APT disk_full"), Reason::DiskFull);
        assert_eq!(Reason::of_apt("something"), Reason::RepositoryError);
        assert!(
            failed_text("browser", Reason::NoInternet)
                .starts_with("addon_install_failed (no_internet)")
        );
    }

    /// addons.md §Akceptační kritéria 2: one request for two calls; after the
    /// installation the call goes on; a denial gives `addon_denied`.
    #[test]
    fn one_request_for_all_calls_and_its_outcomes() {
        let requests = Arc::new(Requests::default());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let s = seen.clone();
        requests.set_listener(move |open| s.lock().unwrap().push(open.len()));
        let ask = |project: &'static str| {
            let r = requests.clone();
            std::thread::spawn(move || {
                r.ask(
                    "browser",
                    project,
                    "claude",
                    project,
                    Duration::from_secs(5),
                )
            })
        };
        let (first, second) = (ask("p1"), ask("p2"));
        while requests.open().is_empty() {
            std::thread::sleep(Duration::from_millis(10));
        }
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(requests.open().len(), 1, "one request");
        requests.set_state("browser", RequestState::Installing);
        requests.set_state("browser", RequestState::Done);
        assert_eq!(first.join().unwrap(), Answer::Ready);
        assert_eq!(second.join().unwrap(), Answer::Ready);
        assert!(requests.open().is_empty());

        let waiting = ask("p1");
        while requests.open().is_empty() {
            std::thread::sleep(Duration::from_millis(10));
        }
        requests.remove("browser");
        assert_eq!(waiting.join().unwrap(), Answer::Denied);

        // Not decided in time: not an error, the agent calls again.
        let late = requests.ask("browser", "p1", "claude", "p1", Duration::from_millis(50));
        assert_eq!(late, Answer::Preparing);
        assert!(!preparing_text("browser").contains("error:"));
        requests.set_state("browser", RequestState::Failed(Reason::NoInternet));
        let failed = requests.ask("browser", "p1", "claude", "p1", Duration::from_millis(50));
        assert_eq!(failed, Answer::Failed(Reason::NoInternet));
    }

    #[test]
    fn views_follow_the_record_and_the_work() {
        let none = views(&[], &BTreeMap::new());
        assert_eq!(none[0].shown, Shown::NotInstalled);
        let record = InstalledAddon {
            id: "browser".into(),
            installed_at: "2026-12-24T00:00:00Z".into(),
            packages: Vec::new(),
            size_bytes: 5,
            status: Status::Installed,
        };
        let shown = views(std::slice::from_ref(&record), &BTreeMap::new());
        assert_eq!(
            (shown[0].shown, shown[0].size_bytes),
            (Shown::Installed, Some(5))
        );
        let busy = BTreeMap::from([("browser".to_owned(), Shown::Uninstalling)]);
        assert_eq!(views(&[record], &busy)[0].shown, Shown::Uninstalling);
    }
}
