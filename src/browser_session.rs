//! The browser of a project beyond one snapshot (spec
//! features/browser/control.md): one browser in Linux at a time, the
//! session of the agent (`browser/R9`, `browser/R11`) and the window of the
//! user (`browser/R8`). Holds everything in memory of the core only.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::browser_profiles::BrowserProfile;

/// How long a call waits for the browser of another project.
pub const WAIT: Duration = Duration::from_secs(30);
/// A session of the agent without a call ends (`browser/R5`).
pub const AGENT_IDLE: Duration = Duration::from_secs(10 * 60);
/// The window ends this long after its last connection (`browser/R8`).
pub const WINDOW_GONE: Duration = Duration::from_secs(10);

pub const BUSY: &str = "browser/busy: the browser in Linux is used by another project right now; only one browser runs at a time. Try again in a while";
pub const OWN_SESSION: &str = "browser/busy: the browser session of this project is running, and only one browser runs at a time. Use browser_screenshot or browser_snapshot in that session, or end it with browser_close first";
pub const IN_USE_BY_USER: &str = "browser/in_use_by_user: the user is using the browser of this project in its window right now; wait until they close it, or ask them";

/// Who has the browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Snapshot,
    Manual,
    Agent,
}

#[derive(Debug, Clone)]
struct Holder {
    folder: PathBuf,
    kind: Kind,
    id: u64,
}

/// What a new user of the browser does with the present one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Take,
    Wait,
    InUseByUser,
    /// A one-time browser of the project whose agent session runs: waiting
    /// would only end in `browser/busy` (U-111).
    OwnSession,
}

/// The rule of one browser (spec control.md §Jeden prohlížeč v Linuxu).
pub fn decide(present: Option<(&Path, Kind)>, folder: &Path, kind: Kind) -> Decision {
    match present {
        None => Decision::Take,
        Some((f, Kind::Manual)) if f == folder && kind != Kind::Manual => Decision::InUseByUser,
        Some((f, Kind::Agent)) if f == folder && kind == Kind::Snapshot => Decision::OwnSession,
        Some(_) => Decision::Wait,
    }
}

static HOLDER: Mutex<Option<Holder>> = Mutex::new(None);
/// Folders whose window of the user is starting: Linux and the browser
/// start a while, and the agent must not take the browser meanwhile
/// (control.md kritérium 12).
static OPENING: Mutex<Vec<(PathBuf, u64)>> = Mutex::new(Vec::new());

/// The window of the user for `folder` is starting until dropped.
#[derive(Debug)]
pub struct Opening(u64);

impl Drop for Opening {
    fn drop(&mut self) {
        OPENING
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|(_, id)| *id != self.0);
        FREED.notify_waiters();
    }
}

/// Marks the window of `folder` as starting; the agent and snapshots of
/// the project get `browser/in_use_by_user` meanwhile.
pub fn window_opening(folder: &Path) -> Opening {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    OPENING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push((folder.to_owned(), id));
    Opening(id)
}

fn opening(folder: &Path) -> bool {
    OPENING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .any(|(f, _)| f == folder)
}
static FREED: tokio::sync::Notify = tokio::sync::Notify::const_new();
static NEXT: AtomicU64 = AtomicU64::new(1);

fn holder() -> std::sync::MutexGuard<'static, Option<Holder>> {
    HOLDER.lock().unwrap_or_else(|e| e.into_inner())
}

/// The browser is this one's until dropped.
#[derive(Debug)]
pub struct Guard(u64);

impl Drop for Guard {
    fn drop(&mut self) {
        let mut h = holder();
        if h.as_ref().is_some_and(|h| h.id == self.0) {
            *h = None;
        }
        drop(h);
        FREED.notify_waiters();
    }
}

/// Takes the browser of Linux for `folder`, waiting at most [`WAIT`].
pub async fn acquire(folder: &Path, kind: Kind) -> Result<Guard, String> {
    acquire_within(folder, kind, WAIT).await
}

pub async fn acquire_within(folder: &Path, kind: Kind, wait: Duration) -> Result<Guard, String> {
    let deadline = tokio::time::Instant::now() + wait;
    loop {
        let freed = FREED.notified();
        if kind != Kind::Manual && opening(folder) {
            return Err(IN_USE_BY_USER.to_owned());
        }
        {
            let mut h = holder();
            match decide(
                h.as_ref().map(|h| (h.folder.as_path(), h.kind)),
                folder,
                kind,
            ) {
                Decision::Take => {
                    let id = NEXT.fetch_add(1, Ordering::Relaxed);
                    *h = Some(Holder {
                        folder: folder.to_owned(),
                        kind,
                        id,
                    });
                    return Ok(Guard(id));
                }
                Decision::InUseByUser => return Err(IN_USE_BY_USER.to_owned()),
                Decision::OwnSession => return Err(OWN_SESSION.to_owned()),
                Decision::Wait => {}
            }
        }
        if tokio::time::timeout_at(deadline, freed).await.is_err() {
            return Err(BUSY.to_owned());
        }
    }
}

/// Whether the window of the user is open for `folder`.
pub fn in_window(folder: &Path) -> bool {
    holder()
        .as_ref()
        .is_some_and(|h| h.kind == Kind::Manual && h.folder == folder)
}

/// The profile attached to the project of `folder`.
pub fn profile_of(folder: &Path) -> Option<BrowserProfile> {
    let state = crate::store::State::load(&crate::store::state_path().ok()?).ok()?;
    let id = state.project(folder)?.project_id.clone();
    crate::browser_profiles::of_project(&state.browser_profiles, &id).cloned()
}

/// The profile `running` as it is recorded now (its mode may have changed);
/// `None` without a profile or when it is no longer attached.
pub fn current_mode(running: Option<&BrowserProfile>) -> Option<BrowserProfile> {
    let running = running?;
    let state = crate::store::State::load(&crate::store::state_path().ok()?).ok()?;
    current_in(&state.browser_profiles, running)
}

fn current_in(profiles: &[BrowserProfile], running: &BrowserProfile) -> Option<BrowserProfile> {
    profiles
        .iter()
        .find(|p| p.profile_id == running.profile_id && p.attached_project_id.is_some())
        .cloned()
}

/// The user of Linux the browser of a project runs as.
pub fn browser_user(profile: Option<&BrowserProfile>) -> String {
    profile.map_or_else(|| "bmb-browser".to_owned(), |p| p.linux_user.clone())
}

// ----- The end of a browser with a profile: its save (`browser/R12`). -----

static SAVES: Mutex<crate::backup_sync::ProfileSaves> =
    Mutex::new(crate::backup_sync::ProfileSaves::new());

/// A browser with the profile ended, the profile was detached or the
/// project closed: the profile is saved once within 30 s.
pub fn profile_ended(profile_id: &str) {
    SAVES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .trigger(profile_id, crate::project_access::now());
}

/// Profiles whose save is due now.
pub fn due_saves() -> Vec<String> {
    SAVES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .due(crate::project_access::now())
}

/// Saves of profiles of the project wait: closing the project saves now.
pub fn take_save(profile_id: &str) -> bool {
    SAVES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take(profile_id)
}

// ----- The session of the agent. -----

struct AgentSession {
    folder: PathBuf,
    /// The run of Linux it lives in; a new start has none of it.
    run: usize,
    profile: Option<BrowserProfile>,
    live: Arc<Mutex<crate::browser::Live>>,
    last: Instant,
    id: u64,
    _call: crate::linux::Call,
    _guard: Guard,
}

static AGENT: tokio::sync::Mutex<Option<AgentSession>> = tokio::sync::Mutex::const_new(None);

/// What a tool gets with the browser.
pub struct Session {
    pub live: Arc<Mutex<crate::browser::Live>>,
    pub profile: Option<BrowserProfile>,
}

/// The session of the agent in the project, started by the first tool.
pub async fn agent(
    call: &crate::linux::Call,
    project: &crate::linux::Project,
) -> Result<Session, String> {
    agent_with(call, project, || profile_of(&project.folder)).await
}

/// [`agent`] with the profile of a new session from `profile`.
pub async fn agent_with(
    call: &crate::linux::Call,
    project: &crate::linux::Project,
    profile: impl FnOnce() -> Option<BrowserProfile>,
) -> Result<Session, String> {
    {
        let mut agent = AGENT.lock().await;
        if let Some(s) = agent.as_mut()
            && s.folder == project.folder
            && s.run == call.run_id()
        {
            s.last = Instant::now();
            return Ok(Session {
                live: s.live.clone(),
                profile: s.profile.clone(),
            });
        }
    }
    if let Some(refusal) = crate::browser::memory_refusal(call.memory_mb()) {
        return Err(refusal);
    }
    let guard = acquire(&project.folder, Kind::Agent).await?;
    let profile = profile();
    let spawned = call
        .spawn_browser(
            project,
            profile.as_ref(),
            false,
            &crate::browser::switches(crate::browser::Viewport::of(None, None, None)?),
        )
        .await?;
    let chrome = crate::browser::Chrome::in_linux(spawned);
    let live = tokio::task::spawn_blocking(move || crate::browser::Live::start(chrome))
        .await
        .map_err(|e| e.to_string())??;
    let live = Arc::new(Mutex::new(live));
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut agent = AGENT.lock().await;
    let ended = agent.take();
    *agent = Some(AgentSession {
        folder: project.folder.clone(),
        run: call.run_id(),
        profile: profile.clone(),
        live: live.clone(),
        last: Instant::now(),
        id,
        _call: call.clone_handle(),
        _guard: guard,
    });
    drop(agent);
    if let Some(ended) = ended {
        end_agent_session(ended).await;
    }
    tokio::spawn(watch_idle(id));
    Ok(Session { live, profile })
}

async fn watch_idle(id: u64) {
    loop {
        tokio::time::sleep(Duration::from_secs(15)).await;
        let mut agent = AGENT.lock().await;
        match agent.as_ref() {
            Some(s) if s.id == id && s.last.elapsed() >= AGENT_IDLE => {
                let s = agent.take();
                drop(agent);
                if let Some(s) = s {
                    end_agent_session(s).await;
                }
                return;
            }
            Some(s) if s.id == id => {}
            _ => return,
        }
    }
}

async fn end_agent_session(session: AgentSession) {
    let profile = session.profile.as_ref().map(|p| p.profile_id.clone());
    // Dropping the page ends Chromium (blocking: it asks it to close).
    // Closed explicitly: a holder of the page still in a call must not keep
    // Chromium alive until the next browser kills it unwritten.
    let live = session.live.clone();
    drop(session);
    let _ = tokio::task::spawn_blocking(move || {
        if let Ok(mut page) = live.lock() {
            page.close();
        }
    })
    .await;
    if let Some(id) = profile {
        profile_ended(&id);
    }
}

/// `browser_close`, or the end of everything of a project.
pub async fn close_agent(folder: &Path) -> bool {
    let mut agent = AGENT.lock().await;
    if agent.as_ref().is_some_and(|s| s.folder == folder) {
        let s = agent.take();
        drop(agent);
        if let Some(s) = s {
            end_agent_session(s).await;
        }
        return true;
    }
    false
}

/// Ends every browser of the project: closing it, detaching or attaching
/// a profile, Zastavit práci. Says whether one ran.
pub async fn end_project(folder: &Path) -> bool {
    let agent = close_agent(folder).await;
    let window = crate::browser_window::close(folder).await;
    agent || window
}

/// Ends every browser (Zastavit práci, `ui/R14`).
pub async fn end_all() {
    let folder = AGENT.lock().await.as_ref().map(|s| s.folder.clone());
    if let Some(folder) = folder {
        close_agent(&folder).await;
    }
    crate::browser_window::close_all().await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_is_only_of_the_profile_the_browser_runs_with() {
        // U-104: a chosen but not attached profile limits nothing.
        use crate::browser_profiles::{self as bp, AgentMode};
        let mut all = Vec::new();
        let p = bp::create(&mut all, "Ucty", AgentMode::ViewOnly, "p1".into(), 0).unwrap();
        assert_eq!(current_in(&all, &p), None, "not attached");
        all[0].attached_project_id = Some("x".into());
        all[0].agent_mode = AgentMode::FullControl;
        let now = current_in(&all, &p).unwrap();
        assert_eq!(now.agent_mode, AgentMode::FullControl, "the mode of now");
    }

    #[test]
    fn one_browser_and_the_window_of_the_user_wins() {
        let a = Path::new("/a");
        let b = Path::new("/b");
        assert_eq!(decide(None, a, Kind::Agent), Decision::Take);
        assert_eq!(
            decide(Some((a, Kind::Manual)), a, Kind::Agent),
            Decision::InUseByUser
        );
        assert_eq!(
            decide(Some((a, Kind::Manual)), a, Kind::Snapshot),
            Decision::InUseByUser
        );
        assert_eq!(
            decide(Some((a, Kind::Agent)), b, Kind::Agent),
            Decision::Wait
        );
        assert_eq!(
            decide(Some((a, Kind::Manual)), b, Kind::Snapshot),
            Decision::Wait
        );
    }

    #[test]
    fn a_snapshot_beside_the_own_session_of_the_agent_does_not_wait() {
        let a = Path::new("/a");
        let b = Path::new("/b");
        assert_eq!(
            decide(Some((a, Kind::Agent)), a, Kind::Snapshot),
            Decision::OwnSession
        );
        assert_eq!(
            decide(Some((a, Kind::Agent)), b, Kind::Snapshot),
            Decision::Wait
        );
        assert!(OWN_SESSION.starts_with("browser/busy:"));
        assert!(OWN_SESSION.contains("browser_close"));
    }

    #[tokio::test]
    async fn a_starting_window_of_the_user_ends_and_refuses_the_agent() {
        // control.md kritérium 12.
        let folder = Path::new("/k12-a");
        let agent = acquire_within(folder, Kind::Agent, Duration::from_millis(10))
            .await
            .unwrap();
        let opening = window_opening(folder);
        let refused = acquire_within(folder, Kind::Agent, Duration::from_millis(10)).await;
        assert_eq!(refused.unwrap_err(), IN_USE_BY_USER);
        let snapshot = acquire_within(folder, Kind::Snapshot, Duration::from_millis(10)).await;
        assert_eq!(snapshot.unwrap_err(), IN_USE_BY_USER);
        drop(agent);
        let manual = acquire_within(folder, Kind::Manual, Duration::from_millis(10))
            .await
            .unwrap();
        drop(opening);
        let refused = acquire_within(folder, Kind::Agent, Duration::from_millis(10)).await;
        assert_eq!(refused.unwrap_err(), IN_USE_BY_USER);
        drop(manual);
        let other = acquire_within(Path::new("/k12-b"), Kind::Agent, Duration::from_millis(10));
        drop(other.await.unwrap());
    }

    #[tokio::test]
    async fn another_project_gets_busy_and_the_first_keeps_its_browser() {
        // control.md kritérium 11 (s kratší lhůtou místo 30 s).
        let first = acquire_within(Path::new("/k11-a"), Kind::Agent, Duration::from_millis(10))
            .await
            .unwrap();
        let second =
            acquire_within(Path::new("/k11-b"), Kind::Agent, Duration::from_millis(50)).await;
        assert_eq!(second.unwrap_err(), BUSY);
        assert!(
            holder()
                .as_ref()
                .is_some_and(|h| h.folder == Path::new("/k11-a"))
        );
        // Freed, the waiting one gets it.
        let waiting = tokio::spawn(acquire_within(
            Path::new("/k11-b"),
            Kind::Agent,
            Duration::from_secs(5),
        ));
        tokio::time::sleep(Duration::from_millis(20)).await;
        drop(first);
        assert!(waiting.await.unwrap().is_ok());
    }

    #[test]
    fn a_save_merges_the_ends_within_30_s() {
        profile_ended("feed01");
        profile_ended("feed01");
        assert!(take_save("feed01"));
        assert!(!take_save("feed01"));
    }
}
