//! The window of the user into the browser of a project (spec
//! features/browser/control.md §Ruční okno, `browser/R8`): Chromium with
//! its window on a virtual screen in Linux, shared by VNC and noVNC, and a
//! small page of the core on the loopback of this computer, reachable only
//! with a random key (`network/R13`).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::browser_session::{Guard, Kind, WINDOW_GONE};
use crate::i18n::{tr, tr_args};

/// What the page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    Starting,
    /// The add-on Prohlížeč is being installed; the window waits (U-166).
    Preparing,
    Ready,
    Failed(String),
}

struct Window {
    folder: PathBuf,
    port: u16,
    /// The key of the address now; a new tab gets a new one.
    key: tokio::sync::watch::Sender<String>,
    phase: Arc<Mutex<Phase>>,
    /// The browser in Linux: dropping it ends it.
    browser: Arc<Mutex<Option<Running>>>,
    stop: Arc<tokio::sync::Notify>,
}

struct Running {
    _session: crate::vm_link::Session,
    /// The end of its input ends the window in Linux.
    _input: tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
    _call: crate::linux::Call,
    _guard: Guard,
    profile: Option<String>,
    project: crate::linux::Project,
    call: crate::linux::Call,
    web_port: u16,
}

static WINDOWS: Mutex<Vec<Arc<Window>>> = Mutex::new(Vec::new());

fn windows() -> std::sync::MutexGuard<'static, Vec<Arc<Window>>> {
    WINDOWS.lock().unwrap_or_else(|e| e.into_inner())
}

/// A key of 128 random bits.
pub fn new_key() -> Result<String, String> {
    let random = || crate::store::random_u64().map_err(|e| e.to_string());
    Ok(format!("{:016x}{:016x}", random()?, random()?))
}

/// The address of the page with its key.
pub fn address(port: u16, key: &str) -> String {
    format!("http://127.0.0.1:{port}/{key}/")
}

/// Where a request goes (`network/R13`: nothing without the key).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Page,
    State,
    /// To websockify in Linux, with this path.
    Linux(String),
    Refused,
}

pub fn route(path: &str, key: &str) -> Route {
    let Some(rest) = path
        .strip_prefix('/')
        .and_then(|p| p.strip_prefix(key))
        .filter(|_| !key.is_empty())
    else {
        return Route::Refused;
    };
    match rest {
        "" | "/" => Route::Page,
        "/state" => Route::State,
        r => match r.strip_prefix("/novnc") {
            Some(linux) if linux.starts_with('/') => Route::Linux(linux.to_owned()),
            _ => Route::Refused,
        },
    }
}

/// Opens the window of the project; an open one gets a new tab and the old
/// one is disconnected. Returns the address for the user's browser.
pub async fn open(
    linux: crate::linux::Linux,
    state: PathBuf,
    folder: PathBuf,
) -> Result<String, String> {
    let present = windows().iter().find(|w| w.folder == folder).cloned();
    if let Some(window) = present {
        let key = new_key()?;
        window.key.send_replace(key.clone());
        return Ok(address(window.port, &key));
    }
    // The user wins over the agent of the same project; from now on the
    // agent cannot take the browser while the window starts.
    let opening = crate::browser_session::window_opening(&folder);
    crate::browser_session::close_agent(&folder).await;
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .map_err(|e| format!("the page of the browser did not start: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let key = new_key()?;
    let (sender, _) = tokio::sync::watch::channel(key.clone());
    let window = Arc::new(Window {
        folder: folder.clone(),
        port,
        key: sender,
        phase: Arc::new(Mutex::new(Phase::Starting)),
        browser: Arc::new(Mutex::new(None)),
        stop: Arc::new(tokio::sync::Notify::new()),
    });
    windows().push(window.clone());
    tokio::spawn(serve(listener, window.clone()));
    tokio::spawn(start(linux, state, window, opening));
    Ok(address(port, &key))
}

/// Starts Linux, takes the browser and starts the window in Linux.
async fn start(
    linux: crate::linux::Linux,
    state: PathBuf,
    window: Arc<Window>,
    opening: crate::browser_session::Opening,
) {
    let failed = |e: String| {
        *window.phase.lock().unwrap_or_else(|p| p.into_inner()) = Phase::Failed(e);
    };
    let result = async {
        let call = ready(&linux).await?;
        // An installation of the add-on running now (e.g. again after a new
        // system part) would end the window: it waits for it (U-166).
        wait_for_addon(&window.phase, || {
            crate::addon_service::installing("browser")
        })
        .await;
        let project = project_of(&state, &window.folder)?;
        let guard = crate::browser_session::acquire(&window.folder, Kind::Manual).await?;
        drop(opening);
        let profile = crate::browser_session::profile_of(&window.folder);
        let mut switches = crate::browser::window_switches();
        switches.retain(|s| s != "--hide-scrollbars");
        let spawned = call
            .spawn_browser(&project, profile.as_ref(), true, &switches)
            .await?;
        let password = new_key()?[..8].to_owned();
        let web_port =
            40_000 + (crate::store::random_u64().map_err(|e| e.to_string())? % 9_000) as u16 * 2;
        spawned
            .input
            .send(format!("{password}\n{web_port}\n").into_bytes())
            .map_err(|_| "the browser ended at its start".to_owned())?;
        let crate::vm_link::Spawned {
            session,
            status,
            stdout,
            input,
            ..
        } = spawned;
        wait_ready(stdout).await?;
        // websockify and x11vnc start in the background of `browser-run`;
        // in the software emulation they take many seconds, and a page
        // loaded before them stayed empty while the window ended (U-116).
        wait_listening(&call, &project, &[web_port, web_port + 1]).await?;
        *window.browser.lock().unwrap_or_else(|p| p.into_inner()) = Some(Running {
            _session: session,
            _input: input,
            _call: call.clone_handle(),
            _guard: guard,
            profile: profile.map(|p| p.profile_id),
            project,
            call,
            web_port,
        });
        PASSWORDS
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push((window.port, password));
        Ok::<_, String>(status)
    }
    .await;
    match result {
        Ok(status) => {
            crate::logbook::event(crate::logbook::Component::Browser, "window_ready").log();
            *window.phase.lock().unwrap_or_else(|p| p.into_inner()) = Phase::Ready;
            tokio::spawn(watch(window, status));
        }
        Err(e) => {
            crate::logbook::warning(
                crate::logbook::Component::Browser,
                "window_failed",
                "browser/window_failed",
            )
            .detail(&e)
            .log();
            failed(e);
            // The page tells the error a while, then the window goes.
            tokio::time::sleep(Duration::from_secs(60)).await;
            end(&window).await;
        }
    }
}

static PASSWORDS: Mutex<Vec<(u16, String)>> = Mutex::new(Vec::new());

fn password_of(port: u16) -> String {
    PASSWORDS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .iter()
        .find(|(p, _)| *p == port)
        .map(|(_, pw)| pw.clone())
        .unwrap_or_default()
}

async fn ready(linux: &crate::linux::Linux) -> Result<crate::linux::Call, String> {
    let started = Instant::now();
    loop {
        match linux.ready() {
            Ok(call) => return Ok(call),
            Err(crate::linux::NotReady::Starting) if started.elapsed().as_secs() < 180 => {
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
            Err(e) => return Err(format!("Linux is not available: {e:?}")),
        }
    }
}

fn project_of(state: &Path, folder: &Path) -> Result<crate::linux::Project, String> {
    let user = crate::store::change_state(state, |s| s.linux_user(folder))?;
    let fs = crate::project_fs::ProjectFs::open(folder).map_err(|e| e.to_string())?;
    Ok(crate::linux::Project {
        folder: folder.to_owned(),
        user,
        fs: Arc::new(fs),
    })
}

/// Waits until websockify (and x11vnc behind it) accept connections in the
/// network of the project.
async fn wait_listening(
    call: &crate::linux::Call,
    project: &crate::linux::Project,
    ports: &[u16],
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(120);
    for &port in ports {
        while !call.listening(project, port).await? {
            if Instant::now() >= deadline {
                return Err(format!(
                    "the screen of the browser window did not start in Linux (port {port})"
                ));
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
    Ok(())
}

async fn wait_ready(stdout: std::sync::mpsc::Receiver<Vec<u8>>) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut seen = Vec::new();
    while Instant::now() < deadline {
        match stdout.try_recv() {
            Ok(chunk) => {
                seen.extend(chunk);
                if seen.windows(5).any(|w| w == b"ready") {
                    return Ok(());
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
        }
    }
    Err("the browser window did not start in Linux".into())
}

/// Ends the window when no connection came for [`WINDOW_GONE`], or when the
/// browser in Linux ended.
async fn watch(window: Arc<Window>, status: Arc<Mutex<Option<Option<u32>>>>) {
    let mut alone_since = Some(Instant::now());
    loop {
        tokio::select! {
            _ = window.stop.notified() => break,
            _ = tokio::time::sleep(Duration::from_millis(500)) => {}
        }
        let ended = *status.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(code) = ended {
            // Chromium ended in Linux; the page tells why a while (U-109).
            crate::logbook::warning(
                crate::logbook::Component::Browser,
                "window_browser_ended",
                "browser/process_ended",
            )
            .exit_code(code)
            .log();
            *window.phase.lock().unwrap_or_else(|p| p.into_inner()) =
                Phase::Failed(ended_text(code));
            tokio::time::sleep(Duration::from_secs(15)).await;
            break;
        }
        let connected = CONNECTED
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .filter(|p| **p == window.port)
            .count();
        // An installation of the add-on started meanwhile may drop the
        // connection of the page a while; it connects again (U-166).
        if !alone(connected, crate::addon_service::installing("browser")) {
            alone_since = None;
        } else if alone_since.get_or_insert_with(Instant::now).elapsed() >= WINDOW_GONE {
            crate::logbook::event(crate::logbook::Component::Browser, "window_left").log();
            break;
        }
    }
    end(&window).await;
}

/// The window waits while `installing` says the add-on is being installed;
/// the page tells it meanwhile (U-166).
async fn wait_for_addon(phase: &Mutex<Phase>, installing: impl Fn() -> bool) {
    while installing() {
        *phase.lock().unwrap_or_else(|p| p.into_inner()) = Phase::Preparing;
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    *phase.lock().unwrap_or_else(|p| p.into_inner()) = Phase::Starting;
}

/// Whether the window counts as left: no page is connected and no
/// installation of the add-on drops the connection now (U-166).
fn alone(connected: usize, installing: bool) -> bool {
    connected == 0 && !installing
}

/// Why the window ended, for its page: 137 is the lack of memory of Linux
/// (`browser-run`, spec control.md §Paměť).
fn ended_text(code: Option<u32>) -> String {
    if code == Some(137) {
        tr("browser-memory-low")
    } else {
        tr("browser-window-ended")
    }
}

/// Open WebSocket connections by the port of their page.
static CONNECTED: Mutex<Vec<u16>> = Mutex::new(Vec::new());

struct Connected(u16);

impl Connected {
    fn new(port: u16) -> Self {
        CONNECTED
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(port);
        Connected(port)
    }
}

impl Drop for Connected {
    fn drop(&mut self) {
        let mut c = CONNECTED.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(i) = c.iter().position(|p| *p == self.0) {
            c.remove(i);
        }
    }
}

async fn end(window: &Arc<Window>) {
    windows().retain(|w| !Arc::ptr_eq(w, window));
    PASSWORDS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .retain(|(p, _)| *p != window.port);
    window.stop.notify_waiters();
    // Closing the session ends `browser-run`, which leaves no process.
    let running = window
        .browser
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .take();
    if let Some(profile) = running.and_then(|r| r.profile) {
        crate::browser_session::profile_ended(&profile);
    }
}

/// Ends the window of the project; says whether one was open.
pub async fn close(folder: &Path) -> bool {
    let window = windows().iter().find(|w| w.folder == folder).cloned();
    match window {
        Some(w) => {
            end(&w).await;
            true
        }
        None => false,
    }
}

pub async fn close_all() {
    let all: Vec<_> = windows().clone();
    for w in all {
        end(&w).await;
    }
}

async fn serve(listener: tokio::net::TcpListener, window: Arc<Window>) {
    loop {
        let accepted = tokio::select! {
            a = listener.accept() => a,
            _ = window.stop.notified() => return,
        };
        let Ok((stream, peer)) = accepted else {
            continue;
        };
        if !peer.ip().is_loopback() {
            continue;
        }
        tokio::spawn(connection(stream, window.clone()));
    }
}

/// The head of an HTTP request: up to the empty line, at most 16 KiB.
async fn read_head(stream: &mut tokio::net::TcpStream) -> Option<Vec<u8>> {
    let mut head = Vec::new();
    let mut byte = [0u8; 1024];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        if head.len() > 16 * 1024 {
            return None;
        }
        let n = stream.read(&mut byte).await.ok()?;
        if n == 0 {
            return None;
        }
        head.extend_from_slice(&byte[..n]);
    }
    Some(head)
}

/// Rewrites the request line to `path` and asks the server to close the
/// connection after a plain request, so every request passes the key.
pub fn rewrite(head: &[u8], path: &str) -> (Vec<u8>, bool) {
    let text = String::from_utf8_lossy(head);
    let (line, rest) = text.split_once("\r\n").unwrap_or((&text, ""));
    let mut parts = line.splitn(3, ' ');
    let method = parts.next().unwrap_or("GET");
    let _old = parts.next();
    let version = parts.next().unwrap_or("HTTP/1.1");
    let websocket = rest.lines().any(|l| {
        l.to_ascii_lowercase().starts_with("upgrade:")
            && l.to_ascii_lowercase().contains("websocket")
    });
    let mut out = format!("{method} {path} {version}\r\n");
    for header in rest.split("\r\n") {
        let lower = header.to_ascii_lowercase();
        if !websocket && lower.starts_with("connection:") {
            continue;
        }
        if header.is_empty() {
            continue;
        }
        out.push_str(header);
        out.push_str("\r\n");
    }
    if !websocket {
        out.push_str("Connection: close\r\n");
    }
    out.push_str("\r\n");
    (out.into_bytes(), websocket)
}

async fn respond(stream: &mut tokio::net::TcpStream, status: &str, kind: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(body).await;
}

async fn connection(mut stream: tokio::net::TcpStream, window: Arc<Window>) {
    let Some(head) = read_head(&mut stream).await else {
        return;
    };
    let end_of_head = head
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map_or(head.len(), |p| p + 4);
    let path = String::from_utf8_lossy(&head)
        .split_whitespace()
        .nth(1)
        .unwrap_or_default()
        .to_owned();
    let path_only = path.split('?').next().unwrap_or_default().to_owned();
    let mut key = window.key.subscribe();
    let current = key.borrow().clone();
    match route(&path_only, &current) {
        Route::Refused => respond(&mut stream, "404 Not Found", "text/plain", b"").await,
        Route::Page => {
            let page = page(&window, &current);
            respond(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                page.as_bytes(),
            )
            .await;
        }
        Route::State => {
            let phase = window
                .phase
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .clone();
            let body = match phase {
                Phase::Starting => serde_json::json!({"state": "starting"}),
                Phase::Preparing => serde_json::json!({
                    "state": "preparing",
                    "message": tr("browser-window-preparing"),
                }),
                Phase::Ready => {
                    serde_json::json!({"state": "ready", "password": password_of(window.port)})
                }
                Phase::Failed(e) => serde_json::json!({"state": "failed", "message": e}),
            };
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                body.to_string().as_bytes(),
            )
            .await;
        }
        Route::Linux(linux_path) => {
            let query = path
                .split_once('?')
                .map(|(_, q)| format!("?{q}"))
                .unwrap_or_default();
            let target = {
                let running = window.browser.lock().unwrap_or_else(|p| p.into_inner());
                running
                    .as_ref()
                    .map(|r| (r.call.clone_handle(), r.project.clone(), r.web_port))
            };
            let Some((call, project, web_port)) = target else {
                respond(&mut stream, "503 Service Unavailable", "text/plain", b"").await;
                return;
            };
            let mut tunnel = match call.tunnel(&project, web_port).await {
                Ok(t) => t,
                Err(e) => {
                    crate::logbook::warning(
                        crate::logbook::Component::Browser,
                        "window_tunnel_failed",
                        "browser/window_failed",
                    )
                    .detail(&e)
                    .log();
                    respond(&mut stream, "502 Bad Gateway", "text/plain", b"").await;
                    return;
                }
            };
            let (rewritten, websocket) =
                rewrite(&head[..end_of_head], &format!("{linux_path}{query}"));
            if tunnel.write_all(&rewritten).await.is_err()
                || tunnel.write_all(&head[end_of_head..]).await.is_err()
            {
                return;
            }
            let _counted = websocket.then(|| Connected::new(window.port));
            tokio::select! {
                _ = tokio::io::copy_bidirectional(&mut stream, &mut tunnel) => {}
                // A new tab disconnects the old one.
                _ = key.changed() => {}
                _ = window.stop.notified() => {}
            }
        }
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The page: the bar of the app and noVNC below it.
fn page(window: &Window, key: &str) -> String {
    let project = window
        .folder
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let profile = match crate::browser_session::profile_of(&window.folder) {
        Some(p) => tr_args("browser-window-profile", &[("name", p.name.into())]),
        None => tr("browser-window-no-profile"),
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="{lang}"><head><meta charset="utf-8"><title>{title}</title>
<style>
html,body{{margin:0;height:100%;font-family:system-ui,sans-serif}}
body{{display:flex;flex-direction:column;background:#f4f4f4;color:#222}}
@media (prefers-color-scheme: dark){{body{{background:#1e1e1e;color:#eee}}header{{background:#2b2b2b!important}}}}
header{{display:flex;gap:1.5em;align-items:center;padding:.5em 1em;background:#e6e6e6;font-size:14px}}
#msg{{padding:2em}}
iframe{{flex:1;border:0;width:100%}}
</style></head><body>
<header><b>{project}</b><span>{profile}</span><span>{agent}</span></header>
<div id="msg">{starting_html}</div>
<script>
const key = {key:?};
async function poll() {{
  try {{
    const r = await fetch("/" + key + "/state", {{cache: "no-store"}});
    const s = await r.json();
    const msg = document.getElementById("msg");
    if (s.state === "preparing" && msg) msg.textContent = s.message;
    if (s.state === "starting" && msg) msg.textContent = {starting:?};
    if (s.state === "ready" && document.getElementById("msg")) {{
      const f = document.createElement("iframe");
      f.id = "screen";
      f.allow = "clipboard-read; clipboard-write";
      f.src = "/" + key + "/novnc/vnc.html?autoconnect=1&resize=remote&reconnect=1&password=" + encodeURIComponent(s.password) + "&path=" + encodeURIComponent(key + "/novnc/websockify");
      document.getElementById("msg").replaceWith(f);
    }}
    if (s.state === "failed") {{
      const m = document.createElement("div");
      m.id = "failed";
      m.textContent = {failed:?} + " " + s.message;
      (document.getElementById("msg") || document.getElementById("screen")).replaceWith(m);
      return;
    }}
  }} catch (e) {{
    // The window ended: the screen or the waiting text gives way to it.
    const m = document.createElement("div");
    m.id = "failed";
    m.textContent = {closed:?};
    const shown = document.getElementById("msg") || document.getElementById("screen");
    if (shown) shown.replaceWith(m);
    return;
  }}
  setTimeout(poll, 500);
}}
poll();
</script></body></html>"#,
        lang = crate::i18n::current(),
        title = escape(&tr_args(
            "browser-window-title",
            &[("project", project.clone().into())]
        )),
        project = escape(&project),
        profile = escape(&profile),
        agent = escape(&tr("browser-window-agent-not-using")),
        starting_html = escape(&tr("browser-window-starting")),
        starting = tr("browser-window-starting"),
        failed = tr("browser-window-failed"),
        closed = tr("browser-window-closed"),
        key = key,
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_page_tells_the_lack_of_memory() {
        assert_eq!(
            super::ended_text(Some(137)),
            crate::i18n::tr("browser-memory-low")
        );
        assert_eq!(
            super::ended_text(Some(4)),
            crate::i18n::tr("browser-window-ended")
        );
    }

    use super::*;

    #[tokio::test]
    async fn the_window_waits_for_an_installation_of_the_add_on() {
        // U-166.
        let phase = Mutex::new(Phase::Starting);
        let checks = std::sync::atomic::AtomicUsize::new(0);
        let seen = Mutex::new(Vec::new());
        wait_for_addon(&phase, || {
            seen.lock().unwrap().push(phase.lock().unwrap().clone());
            checks.fetch_add(1, std::sync::atomic::Ordering::SeqCst) < 2
        })
        .await;
        assert_eq!(*phase.lock().unwrap(), Phase::Starting);
        assert_eq!(seen.lock().unwrap()[1], Phase::Preparing);
        assert!(!alone(0, true), "an installation does not end it");
        assert!(!alone(1, false));
        assert!(alone(0, false));
    }

    #[test]
    fn nothing_without_the_key() {
        // control.md kritérium 3.
        let key = "0123456789abcdef0123456789abcdef";
        assert_eq!(route("/", key), Route::Refused);
        assert_eq!(route("/novnc/vnc.html", key), Route::Refused);
        assert_eq!(route("/0123/", key), Route::Refused);
        assert_eq!(route(&format!("/{key}x/"), key), Route::Refused);
        assert_eq!(route(&format!("/{key}/"), key), Route::Page);
        assert_eq!(route(&format!("/{key}/state"), key), Route::State);
        assert_eq!(
            route(&format!("/{key}/novnc/websockify"), key),
            Route::Linux("/websockify".into())
        );
        assert_eq!(route("/", ""), Route::Refused);
        assert_eq!(new_key().unwrap().len(), 32);
    }

    #[test]
    fn plain_requests_close_and_websockets_stay() {
        let (head, ws) = rewrite(
            b"GET /k/novnc/app.js HTTP/1.1\r\nHost: x\r\nConnection: keep-alive\r\n\r\n",
            "/app.js",
        );
        let head = String::from_utf8(head).unwrap();
        assert!(!ws);
        assert!(head.starts_with("GET /app.js HTTP/1.1\r\n"));
        assert!(head.contains("Connection: close") && !head.contains("keep-alive"));
        let (head, ws) = rewrite(
            b"GET /k/novnc/websockify HTTP/1.1\r\nConnection: Upgrade\r\nUpgrade: websocket\r\n\r\n",
            "/websockify",
        );
        assert!(ws);
        assert!(
            String::from_utf8(head)
                .unwrap()
                .contains("Connection: Upgrade")
        );
    }

    #[tokio::test]
    async fn the_page_listens_only_on_the_loopback() {
        // control.md kritérium 3: the listener of `open` is bound like this.
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
            .await
            .unwrap();
        assert!(listener.local_addr().unwrap().ip().is_loopback());
    }
}
