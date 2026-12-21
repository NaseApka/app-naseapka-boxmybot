//! The built-in browser (spec features/browser/page.md, `browser/R1`–`R5`).
//! For every call a new Chromium without a window and with an empty
//! temporary profile; it ends with the result, the profile is deleted.
//! DevTools go through a pipe, never a network port. All its connections go
//! to the proxy of the call ([`crate::browser_proxy`]).

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use base64::Engine;
use serde::Serialize;
use serde_json::{Value, json};

/// How long the page may load.
pub const LOAD_LIMIT: Duration = Duration::from_secs(30);
/// How long Chromium may take to open its first page.
const FIRST_PAGE_LIMIT: Duration = Duration::from_secs(120);
/// Quiet of the network that counts as loaded.
pub const QUIET: Duration = Duration::from_millis(500);
/// Longest full-page screenshot.
pub const FULL_LIMIT: u32 = 16_000;
const MOBILE_AGENT: &str = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/161.0.0.0 Mobile Safari/537.36";

/// The width of the page (`browser/R4`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
    pub scale: f64,
    pub mobile: bool,
}

impl Viewport {
    /// `desktop` or `mobile`, overridden by `width` and `height`.
    pub fn of(
        device: Option<&str>,
        width: Option<u32>,
        height: Option<u32>,
    ) -> Result<Self, String> {
        let mut v = match device.unwrap_or("desktop") {
            "desktop" => Viewport {
                width: 1280,
                height: 800,
                scale: 1.0,
                mobile: false,
            },
            "mobile" => Viewport {
                width: 390,
                height: 844,
                scale: 3.0,
                mobile: true,
            },
            other => return Err(format!("device is desktop or mobile, not {other}")),
        };
        if let Some(w) = width {
            if !(320..=3840).contains(&w) {
                return Err("width must be 320 to 3840".into());
            }
            v.width = w;
        }
        if let Some(h) = height {
            if !(240..=2160).contains(&h) {
                return Err("height must be 240 to 2160".into());
            }
            v.height = h;
        }
        Ok(v)
    }
}

/// What the page did (`browser/R3`).
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Report {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_status: Option<u16>,
    pub title: String,
    /// The page was still loading after [`LOAD_LIMIT`].
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub still_loading: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub navigation_error: Option<String>,
    pub console: Vec<Message>,
    pub exceptions: Vec<Message>,
    pub failed_requests: Vec<Failed>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Message {
    pub level: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Failed {
    pub url: String,
    pub error: String,
}

/// A screenshot (`browser/R2`, `browser/R4`).
#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    pub png: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// Longer than [`FULL_LIMIT`] and cut.
    pub cut: bool,
}

/// Where Chromium is: next to the emulator in the installation.
pub fn executable(image: &Path) -> PathBuf {
    if let Some(path) = std::env::var_os("BOXMYBOT_CHROMIUM") {
        return PathBuf::from(path);
    }
    let folder = image.parent().unwrap_or(image);
    if cfg!(windows) {
        folder.join("chromium").join("chrome.exe")
    } else if cfg!(target_os = "macos") {
        // `image` is Contents/Resources/vm; Chromium is an app in
        // Contents/Helpers (spec macos.md §Balíček a instalace).
        let contents = folder.parent().unwrap_or(folder);
        contents.join("Helpers/Chromium.app/Contents/MacOS/Chromium")
    } else {
        folder.join("chromium").join("chrome")
    }
}

fn switches(profile: &Path, proxy: u16, viewport: Viewport) -> Vec<String> {
    let mut out: Vec<String> = [
        "--headless=new",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-extensions",
        "--disable-background-networking",
        "--disable-component-update",
        "--disable-sync",
        "--disable-default-apps",
        "--disable-breakpad",
        "--disable-quic",
        "--disable-features=Translate,MediaRouter,OptimizationHints,DialMediaRouteProvider,AutofillServerCommunication,NetworkTimeServiceQuerying",
        // Chromium itself connects to its search page; the agent would see
        // a blocked address the page never asked for. Nothing listens here.
        "--google-base-url=http://127.0.0.1:9",
        "--force-webrtc-ip-handling-policy=disable_non_proxied_udp",
        "--deny-permission-prompts",
        "--mute-audio",
        "--hide-scrollbars",
        // All connections go to the proxy, localhost too; names are left
        // to it.
        "--proxy-bypass-list=<-loopback>",
        "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1",
    ]
    .map(str::to_owned)
    .into();
    out.push(format!("--proxy-server=http://127.0.0.1:{proxy}"));
    out.push(format!("--user-data-dir={}", profile.display()));
    out.push(format!(
        "--window-size={},{}",
        viewport.width, viewport.height
    ));
    if std::env::var_os("BOXMYBOT_CHROMIUM_NO_SANDBOX").is_some() {
        // Containers of the tests only; the app keeps the sandbox.
        out.push("--no-sandbox".into());
    }
    out
}

/// A running Chromium with the pipe of DevTools.
struct Chrome {
    child: std::process::Child,
    /// Ends Chromium with all its helpers when dropped (Windows).
    #[cfg(windows)]
    _job: std::os::windows::io::OwnedHandle,
    to: Box<dyn Write + Send>,
    from: Receiver<Value>,
}

#[cfg(unix)]
fn launch(exe: &Path, args: &[String]) -> Result<Chrome, String> {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    // The pipe is fd 3 (to Chromium) and 4 (from it): the shell puts
    // stdin and stdout there. A group of its own ends with all helpers.
    let mut child = Command::new("sh")
        .process_group(0)
        .arg("-c")
        .arg("exec \"$0\" \"$@\" 3<&0 4>&1 0</dev/null 1>/dev/null")
        .arg(exe)
        .arg("--remote-debugging-pipe")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot start Chromium {}: {e}", exe.display()))?;
    let to = child.stdin.take().ok_or("no pipe to Chromium")?;
    let from = child.stdout.take().ok_or("no pipe from Chromium")?;
    Ok(Chrome {
        child,
        to: Box::new(to),
        from: reader(from),
    })
}

#[cfg(windows)]
fn launch(exe: &Path, args: &[String]) -> Result<Chrome, String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let (chrome_reads, we_write) = std::io::pipe().map_err(|e| e.to_string())?;
    let (we_read, chrome_writes) = std::io::pipe().map_err(|e| e.to_string())?;
    let read = crate::win32::inheritable(&chrome_reads).map_err(|e| e.to_string())?;
    let write = crate::win32::inheritable(&chrome_writes).map_err(|e| e.to_string())?;
    let child = Command::new(exe)
        .arg("--remote-debugging-pipe")
        .arg(format!("--remote-debugging-io-pipes={read},{write}"))
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("cannot start Chromium {}: {e}", exe.display()))?;
    // Only Chromium keeps its ends; closing ours lets a broken pipe show.
    drop(chrome_reads);
    drop(chrome_writes);
    let job = crate::win32::end_with(&child).map_err(|e| format!("job of Chromium: {e}"))?;
    Ok(Chrome {
        _job: job,
        child,
        to: Box::new(we_write),
        from: reader(we_read),
    })
}

/// Messages of DevTools end with a zero byte.
fn reader(mut from: impl Read + Send + 'static) -> Receiver<Value> {
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buffer = Vec::new();
        let mut chunk = [0u8; 64 * 1024];
        loop {
            let n = match from.read(&mut chunk) {
                Ok(0) | Err(_) => return,
                Ok(n) => n,
            };
            buffer.extend_from_slice(&chunk[..n]);
            while let Some(end) = buffer.iter().position(|b| *b == 0) {
                let message: Vec<u8> = buffer.drain(..=end).collect();
                if let Ok(value) = serde_json::from_slice(&message[..end])
                    && send.send(value).is_err()
                {
                    return;
                }
            }
        }
    });
    receive
}

/// The client of DevTools; events between answers are kept.
struct Cdp {
    chrome: Chrome,
    next: u64,
    events: Vec<Value>,
}

impl Cdp {
    fn send(&mut self, method: &str, params: Value, session: Option<&str>) -> Result<u64, String> {
        self.next += 1;
        let mut message = json!({"id": self.next, "method": method, "params": params});
        if let Some(session) = session {
            message["sessionId"] = session.into();
        }
        let mut bytes = message.to_string().into_bytes();
        bytes.push(0);
        self.chrome
            .to
            .write_all(&bytes)
            .map_err(|e| format!("Chromium closed its pipe: {e}"))?;
        Ok(self.next)
    }

    fn call(
        &mut self,
        method: &str,
        params: Value,
        session: Option<&str>,
    ) -> Result<Value, String> {
        self.call_within(method, params, session, LOAD_LIMIT)
    }

    fn call_within(
        &mut self,
        method: &str,
        params: Value,
        session: Option<&str>,
        limit: Duration,
    ) -> Result<Value, String> {
        let id = self.send(method, params, session)?;
        let deadline = Instant::now() + limit;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.chrome.from.recv_timeout(left) {
                Ok(m) if m["id"] == id => {
                    return match m.get("error") {
                        Some(e) => Err(format!(
                            "{method}: {}",
                            e["message"].as_str().unwrap_or("error")
                        )),
                        None => Ok(m["result"].clone()),
                    };
                }
                Ok(m) => self.events.push(m),
                Err(RecvTimeoutError::Timeout) => return Err(format!("{method}: no answer")),
                Err(RecvTimeoutError::Disconnected) => {
                    crate::logbook::failure(
                        crate::logbook::Component::Browser,
                        "ended_unexpectedly",
                        "browser/process_ended",
                    )
                    .log();
                    crate::health::report(crate::health::Problem::BrowserCrashed);
                    return Err("Chromium ended".into());
                }
            }
        }
    }

    /// The next event until `deadline`.
    fn event(&mut self, deadline: Instant) -> Option<Value> {
        if !self.events.is_empty() {
            return Some(self.events.remove(0));
        }
        let left = deadline.saturating_duration_since(Instant::now());
        self.chrome.from.recv_timeout(left).ok()
    }
}

impl Drop for Cdp {
    fn drop(&mut self) {
        // Asked nicely, then ended: no process stays (`browser/R5`).
        let _ = self.send("Browser.close", json!({}), None);
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(3) {
            if matches!(self.chrome.child.try_wait(), Ok(Some(_))) {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        end_all(&self.chrome.child);
        let _ = self.chrome.child.kill();
        let _ = self.chrome.child.wait();
    }
}

/// Ends the helpers of Chromium too (renderers, zygote): the whole group.
#[cfg(unix)]
fn end_all(child: &std::process::Child) {
    let group = format!("-{}", child.id());
    let _ = std::process::Command::new("kill")
        .args(["-KILL", "--", &group])
        .stderr(std::process::Stdio::null())
        .status();
}

#[cfg(windows)]
fn end_all(_child: &std::process::Child) {
    // The job of the process ends the helpers when `Chrome` is dropped.
}

fn text_of(args: &Value) -> String {
    args.as_array()
        .into_iter()
        .flatten()
        .map(|a| {
            a.get("value")
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                })
                .or_else(|| a["description"].as_str().map(str::to_owned))
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn source(url: &Value, line: &Value) -> Option<String> {
    let url = url.as_str().filter(|u| !u.is_empty())?;
    Some(match line.as_u64() {
        Some(l) => format!("{url}:{}", l + 1),
        None => url.to_owned(),
    })
}

/// Opens `url` and collects what happened until it loaded.
fn open(cdp: &mut Cdp, url: &str, viewport: Viewport) -> Result<(String, Report), String> {
    let _ = cdp.call(
        "Browser.setDownloadBehavior",
        json!({"behavior": "deny"}),
        None,
    );
    // The first page waits for Chromium to start; the first start after an
    // install or update takes over 30 s on Windows while the antivirus
    // scans the new files (U-76).
    let target = cdp.call_within(
        "Target.createTarget",
        json!({"url": "about:blank"}),
        None,
        FIRST_PAGE_LIMIT,
    )?;
    let attached = cdp.call(
        "Target.attachToTarget",
        json!({"targetId": target["targetId"], "flatten": true}),
        None,
    )?;
    let session = attached["sessionId"]
        .as_str()
        .ok_or("no session")?
        .to_owned();
    let s = Some(session.as_str());
    for domain in [
        "Page.enable",
        "Network.enable",
        "Runtime.enable",
        "Log.enable",
    ] {
        cdp.call(domain, json!({}), s)?;
    }
    cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": viewport.width, "height": viewport.height,
               "deviceScaleFactor": viewport.scale, "mobile": viewport.mobile}),
        s,
    )?;
    if viewport.mobile {
        cdp.call(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled": true, "maxTouchPoints": 5}),
            s,
        )?;
        cdp.call(
            "Emulation.setUserAgentOverride",
            json!({"userAgent": MOBILE_AGENT}),
            s,
        )?;
    }
    let mut report = Report {
        url: url.to_owned(),
        ..Report::default()
    };
    let navigated = cdp.call("Page.navigate", json!({"url": url}), s)?;
    if let Some(e) = navigated["errorText"].as_str().filter(|e| !e.is_empty()) {
        report.navigation_error = Some(e.to_owned());
        return Ok((session, report));
    }
    let main_frame = navigated["frameId"].as_str().unwrap_or_default().to_owned();
    let deadline = Instant::now() + LOAD_LIMIT;
    let mut loaded = false;
    let mut in_flight: std::collections::BTreeMap<String, String> = Default::default();
    let mut quiet_since = Instant::now();
    loop {
        if loaded && in_flight.is_empty() && quiet_since.elapsed() >= QUIET {
            break;
        }
        if Instant::now() >= deadline {
            report.still_loading = true;
            break;
        }
        let wait = (Instant::now() + Duration::from_millis(100)).min(deadline);
        let Some(event) = cdp.event(wait) else {
            continue;
        };
        let p = &event["params"];
        match event["method"].as_str().unwrap_or_default() {
            "Page.loadEventFired" => {
                loaded = true;
                quiet_since = Instant::now();
            }
            "Network.requestWillBeSent" => {
                let id = p["requestId"].as_str().unwrap_or_default().to_owned();
                in_flight.insert(
                    id,
                    p["request"]["url"].as_str().unwrap_or_default().to_owned(),
                );
            }
            "Network.responseReceived" => {
                let status = p["response"]["status"].as_u64().unwrap_or(0) as u16;
                let url = p["response"]["url"].as_str().unwrap_or_default().to_owned();
                if p["type"] == "Document"
                    && p["frameId"] == main_frame.as_str()
                    && report.http_status.is_none()
                {
                    report.http_status = Some(status);
                }
                if status >= 400 {
                    report.failed_requests.push(Failed {
                        url,
                        error: format!("HTTP {status}"),
                    });
                }
            }
            "Network.loadingFinished" => {
                in_flight.remove(p["requestId"].as_str().unwrap_or_default());
                quiet_since = Instant::now();
            }
            "Network.loadingFailed" => {
                if let Some(url) = in_flight.remove(p["requestId"].as_str().unwrap_or_default()) {
                    let reason = p["blockedReason"]
                        .as_str()
                        .or(p["errorText"].as_str())
                        .unwrap_or("failed");
                    if p["canceled"] != true {
                        report.failed_requests.push(Failed {
                            url,
                            error: reason.to_owned(),
                        });
                    }
                }
                quiet_since = Instant::now();
            }
            "Runtime.consoleAPICalled" => {
                let level = p["type"].as_str().unwrap_or_default();
                if matches!(level, "error" | "warning" | "assert") {
                    let frame = &p["stackTrace"]["callFrames"][0];
                    report.console.push(Message {
                        level: if level == "warning" {
                            "warning"
                        } else {
                            "error"
                        }
                        .to_owned(),
                        text: text_of(&p["args"]),
                        source: source(&frame["url"], &frame["lineNumber"]),
                    });
                }
            }
            "Log.entryAdded" => {
                let e = &p["entry"];
                let level = e["level"].as_str().unwrap_or_default();
                if matches!(level, "error" | "warning") {
                    report.console.push(Message {
                        level: level.to_owned(),
                        text: e["text"].as_str().unwrap_or_default().to_owned(),
                        source: source(&e["url"], &e["lineNumber"]),
                    });
                }
            }
            "Runtime.exceptionThrown" => {
                let d = &p["exceptionDetails"];
                let text = d["exception"]["description"]
                    .as_str()
                    .or(d["text"].as_str())
                    .unwrap_or("exception")
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .to_owned();
                report.exceptions.push(Message {
                    level: "error".into(),
                    text,
                    source: source(&d["url"], &d["lineNumber"]),
                });
            }
            _ => {}
        }
    }
    let title = cdp.call(
        "Runtime.evaluate",
        json!({"expression": "document.title", "returnByValue": true}),
        s,
    )?;
    report.title = title["result"]["value"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    Ok((session, report))
}

/// Width and height of a PNG from its header.
pub fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    if png.len() < 24 || &png[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let read = |at: usize| u32::from_be_bytes([png[at], png[at + 1], png[at + 2], png[at + 3]]);
    Some((read(16), read(20)))
}

fn screenshot(
    cdp: &mut Cdp,
    session: &str,
    viewport: Viewport,
    full: bool,
) -> Result<Shot, String> {
    let s = Some(session);
    let mut params = json!({"format": "png"});
    let mut cut = false;
    if full {
        let metrics = cdp.call("Page.getLayoutMetrics", json!({}), s)?;
        let height = metrics["cssContentSize"]["height"]
            .as_f64()
            .unwrap_or(0.0)
            .ceil() as u32;
        cut = height > FULL_LIMIT;
        params = json!({
            "format": "png",
            "captureBeyondViewport": true,
            "clip": {"x": 0, "y": 0, "width": viewport.width,
                     "height": height.clamp(1, FULL_LIMIT), "scale": 1},
        });
    }
    let shot = cdp.call("Page.captureScreenshot", params, s)?;
    let png = base64::engine::general_purpose::STANDARD
        .decode(shot["data"].as_str().unwrap_or_default())
        .map_err(|e| e.to_string())?;
    let (width, height) = png_size(&png).ok_or("Chromium sent no PNG")?;
    Ok(Shot {
        png,
        width,
        height,
        cut,
    })
}

/// One call: a new Chromium, the page, the result; the process and the
/// profile are gone afterwards, also after an error (`browser/R5`).
pub fn visit(
    exe: &Path,
    proxy: u16,
    url: &str,
    viewport: Viewport,
    shot: Option<bool>,
) -> Result<(Report, Option<Shot>), String> {
    let profile = std::env::temp_dir().join(format!(
        "boxmybot-browser-{}",
        crate::secrets::random_hex().map_err(|e| e.to_string())?
    ));
    std::fs::create_dir_all(&profile).map_err(|e| e.to_string())?;
    let result = (|| {
        let chrome = launch(exe, &switches(&profile, proxy, viewport))?;
        let mut cdp = Cdp {
            chrome,
            next: 0,
            events: Vec::new(),
        };
        let (session, report) = open(&mut cdp, url, viewport)?;
        let picture = match shot {
            Some(full) if report.navigation_error.is_none() => {
                Some(screenshot(&mut cdp, &session, viewport, full)?)
            }
            _ => None,
        };
        Ok((report, picture))
        // `cdp` ends Chromium here.
    })();
    // Chromium may still hold files for a moment.
    for _ in 0..20 {
        if std::fs::remove_dir_all(&profile).is_ok() || !profile.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    result
}

/// One at a time; others wait (`browser/R5`).
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The page `path` of the server on `port` of a project in Linux: the proxy
/// of the call, Chromium, the result. Without a gate nothing outside the
/// project is reachable.
pub async fn visit_project(
    linux: &crate::linux::Linux,
    project: &crate::linux::Project,
    gate: Option<std::sync::Arc<crate::gate::Gate>>,
    port: u16,
    path: &str,
    viewport: Viewport,
    shot: Option<bool>,
) -> Result<(Report, Option<Shot>), String> {
    use crate::browser_proxy::{Routes, Stream};
    let _one = ONE.lock().await;
    let (for_project, linux_handle) = (project.clone_handle(), linux.clone());
    let outside: Box<dyn Fn(String, u16) -> crate::browser_proxy::Opening + Send + Sync> =
        match gate {
            Some(gate) => crate::browser_proxy::through_gate(gate, project.folder.clone()),
            None => Box::new(|_, _| Box::pin(async { Err("no network".to_owned()) })),
        };
    let routes = std::sync::Arc::new(Routes {
        project: Box::new(move |port| {
            let (linux, project) = (linux_handle.clone(), for_project.clone_handle());
            Box::pin(async move {
                let call = linux.current().ok_or("Linux is not running")?;
                let stream = call.tunnel(&project, port).await?;
                Ok(Box::new(stream) as Stream)
            })
        }),
        outside,
    });
    let (proxy, task) = crate::browser_proxy::start(routes).await?;
    let exe = executable(linux.image());
    let url = format!("http://localhost:{port}{path}");
    let visited = tokio::task::spawn_blocking(move || visit(&exe, proxy, &url, viewport, shot))
        .await
        .map_err(|e| e.to_string());
    task.abort();
    visited?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devices_and_sizes() {
        let d = Viewport::of(None, None, None).unwrap();
        assert_eq!((d.width, d.height, d.mobile), (1280, 800, false));
        let m = Viewport::of(Some("mobile"), None, None).unwrap();
        assert_eq!(
            (m.width, m.height, m.scale, m.mobile),
            (390, 844, 3.0, true)
        );
        let w = Viewport::of(Some("mobile"), Some(800), Some(600)).unwrap();
        assert_eq!((w.width, w.height, w.mobile), (800, 600, true));
        assert!(Viewport::of(Some("tablet"), None, None).is_err());
        assert!(Viewport::of(None, Some(100), None).is_err());
        assert!(Viewport::of(None, None, Some(3000)).is_err());
    }

    #[test]
    fn all_connections_go_to_the_proxy() {
        let s = switches(
            Path::new("/tmp/p"),
            4321,
            Viewport::of(None, None, None).unwrap(),
        );
        assert!(s.contains(&"--proxy-server=http://127.0.0.1:4321".to_owned()));
        assert!(s.contains(&"--proxy-bypass-list=<-loopback>".to_owned()));
        assert!(
            s.iter()
                .any(|a| a.starts_with("--host-resolver-rules=MAP * ~NOTFOUND"))
        );
        assert!(s.contains(&"--disable-quic".to_owned()));
        assert!(!s.iter().any(|a| a.starts_with("--remote-debugging-port")));
    }

    #[test]
    fn png_header_gives_the_size() {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend(100u32.to_be_bytes());
        png.extend(50u32.to_be_bytes());
        assert_eq!(png_size(&png), Some((100, 50)));
        assert_eq!(png_size(b"nope"), None);
    }
}
