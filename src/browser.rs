//! The built-in browser (spec features/browser/page.md, `browser/R1`–`R5`).
//! For every call a new Chromium without a window and with an empty
//! temporary profile; it ends with the result, the profile is deleted.
//! Chromium is the add-on `browser` and runs in Linux, in the network
//! namespace of the project under the user `bmb-browser` (`browser-run`).
//! DevTools go through the pipe of the SSH channel, never a network port.

use std::io::{Read, Write};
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

/// Switches of Chromium; the profile, the sandbox and the pipe are set by
/// `browser-run` in Linux.
pub fn switches(viewport: Viewport) -> Vec<String> {
    let mut out = vec!["--headless=new".to_owned()];
    out.extend(window_switches());
    out.extend(HEADLESS_ADDRESSES.map(str::to_owned));
    out.push(format!(
        "--window-size={},{}",
        viewport.width, viewport.height
    ));
    out
}

/// Addresses Chromium calls by itself, moved to where nothing listens, so
/// that the agent sees no blocked address the page never asked for. Only for
/// the headless browser: in a window Chromium shows a bar about an
/// unsupported switch for them (U-110); there the policies of
/// `/etc/chromium/policies/managed/boxmybot.json` turn off the sign-in and
/// the updates instead.
const HEADLESS_ADDRESSES: [&str; 5] = [
    "--google-base-url=http://127.0.0.1:9",
    "--gaia-url=http://127.0.0.1:9",
    "--lso-url=http://127.0.0.1:9",
    "--google-apis-url=http://127.0.0.1:9",
    "--component-updater=url-source=http://127.0.0.1:9",
];

/// The switches of both the headless browser and the window of the user.
pub fn window_switches() -> Vec<String> {
    [
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-extensions",
        "--disable-background-networking",
        "--disable-component-update",
        "--disable-sync",
        "--disable-default-apps",
        "--disable-breakpad",
        "--disable-quic",
        "--disable-features=Translate,MediaRouter,OptimizationHints,DialMediaRouteProvider,AutofillServerCommunication,NetworkTimeServiceQuerying,DnsOverHttps",
        "--force-webrtc-ip-handling-policy=disable_non_proxied_udp",
        "--deny-permission-prompts",
        "--mute-audio",
        "--hide-scrollbars",
    ]
    .map(str::to_owned)
    .into()
}

/// Most of the end of stderr kept for the agent (spec page.md §Předčasné
/// ukončení Chromia).
const TAIL_LINES: usize = 20;
const TAIL_BYTES: usize = 4096;

/// The end of what Chromium wrote to stderr in this run.
#[derive(Debug, Default)]
pub struct Tail {
    lines: std::collections::VecDeque<String>,
    /// A known state seen in any line, also one already out of the end.
    known: Option<Ended>,
}

impl Tail {
    pub fn push(&mut self, line: &str) {
        if self.known.is_none() && Ended::of(line) != Ended::ExitedEarly {
            self.known = Some(Ended::of(line));
        }
        self.lines.push_back(line.trim_end().to_owned());
        while self.lines.len() > TAIL_LINES {
            self.lines.pop_front();
        }
        while self.lines.len() > 1
            && self.lines.iter().map(|l| l.len() + 1).sum::<usize>() > TAIL_BYTES
        {
            self.lines.pop_front();
        }
    }

    /// Why Chromium ended, from everything it wrote.
    pub fn ended(&self) -> Ended {
        self.known.unwrap_or(Ended::ExitedEarly)
    }

    pub fn text(&self) -> String {
        let mut text = self.lines.iter().cloned().collect::<Vec<_>>().join("\n");
        if text.len() > TAIL_BYTES {
            let mut cut = text.len() - TAIL_BYTES;
            while !text.is_char_boundary(cut) {
                cut += 1;
            }
            text.drain(..cut);
        }
        text
    }
}

/// The interactive browser needs at least this memory of Linux (spec
/// control.md §Paměť).
pub const INTERACTIVE_MEMORY_MB: u32 = 1024;

const OUT_OF_MEMORY_HINT: &str = "Linux does not have enough memory for the browser. Do not retry; tell the user to raise the memory of Linux to at least 1024 MB in Settings of BoxMyBot (Linux restarts).";

/// The error of a session of the agent that cannot start with `memory_mb`
/// of Linux, or `None` when it can.
pub fn memory_refusal(memory_mb: u32) -> Option<String> {
    (memory_mb < INTERACTIVE_MEMORY_MB).then(|| {
        format!("browser/out_of_memory: {OUT_OF_MEMORY_HINT}\nmemory of Linux: {memory_mb} MB")
    })
}

/// Why Chromium ended early: the code for the agent and the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    SandboxUnavailable,
    /// Linux ended Chromium for lack of memory (spec control.md §Paměť).
    OutOfMemory,
    ExitedEarly,
}

impl Ended {
    /// Only states written in spec page.md §Předčasné ukončení Chromia.
    pub fn of(stderr: &str) -> Self {
        if stderr.contains("No usable sandbox") {
            Ended::SandboxUnavailable
        } else {
            Ended::ExitedEarly
        }
    }

    /// The state from stderr and how Chromium ended: killed (137, SIGKILL)
    /// with no other known state is the killer of Linux for lack of memory.
    pub fn with_status(self, code: Option<i32>, signal: Option<i32>) -> Self {
        match self {
            Ended::ExitedEarly if code == Some(137) || signal == Some(9) => Ended::OutOfMemory,
            other => other,
        }
    }

    pub fn cause(self) -> &'static str {
        match self {
            Ended::SandboxUnavailable => "sandbox_unavailable",
            Ended::OutOfMemory => "out_of_memory",
            Ended::ExitedEarly => "exited_early",
        }
    }

    fn hint(self) -> &'static str {
        match self {
            Ended::SandboxUnavailable => {
                "The built-in browser could not create its sandbox, so it did not start. The system does not allow it (on Ubuntu 26.04 the AppArmor restriction of user namespaces). Do not retry; tell the user that the browser cannot run on this system yet."
            }
            Ended::OutOfMemory => OUT_OF_MEMORY_HINT,
            Ended::ExitedEarly => {
                "The built-in browser ended before it returned a result. You may retry once; if it ends again, tell the user."
            }
        }
    }
}

/// The error for the agent: code, hint, exit code or signal and the end of
/// stderr with secrets masked.
pub fn ended_error(ended: Ended, code: Option<i32>, signal: Option<i32>, stderr: &str) -> String {
    let mut text = format!("browser/{}: {}", ended.cause(), ended.hint());
    match (code, signal) {
        (Some(code), _) => text.push_str(&format!("\nexit code: {code}")),
        (None, Some(signal)) => text.push_str(&format!("\nsignal: {signal}")),
        (None, None) => {}
    }
    let stderr = crate::logbook::masked(stderr);
    if !stderr.trim().is_empty() {
        text.push_str("\nlast lines of Chromium stderr:\n");
        text.push_str(&stderr);
    }
    text
}

/// `Some((code, signal))` once Chromium has ended.
pub type Status = Box<dyn Fn() -> Option<(Option<i32>, Option<i32>)> + Send>;

/// A running Chromium with the pipe of DevTools.
pub struct Chrome {
    stderr: std::sync::Arc<std::sync::Mutex<Tail>>,
    stderr_done: Receiver<()>,
    to: Box<dyn Write + Send>,
    from: Receiver<Value>,
    /// `Some((code, signal))` once ended.
    status: Status,
    /// Ends Chromium with all its helpers.
    end: Box<dyn FnMut() + Send>,
}

impl Chrome {
    /// Chromium started in Linux by `browser-run` over the SSH channel:
    /// stdin and stdout are the pipe of DevTools, stderr is its stderr.
    pub fn in_linux(spawned: crate::vm_link::Spawned) -> Self {
        let crate::vm_link::Spawned {
            input,
            stdout,
            stderr,
            status,
            session,
        } = spawned;
        let mut session = Some(session);
        Self::new(
            Box::new(Sender(input)),
            stdout,
            stderr,
            Box::new(move || {
                let ended = *status.lock().unwrap_or_else(|e| e.into_inner());
                ended.map(|code| (code.map(|c| c as i32), None))
            }),
            Box::new(move || drop(session.take())),
        )
    }

    /// From its parts: the pipe of DevTools (`to`, `stdout`), stderr, the
    /// end status (`Some((code, signal))`) and how to end it.
    pub fn new(
        to: Box<dyn Write + Send>,
        stdout: Receiver<Vec<u8>>,
        stderr: Receiver<Vec<u8>>,
        status: Status,
        end: Box<dyn FnMut() + Send>,
    ) -> Self {
        let (stderr, stderr_done) = tail(Chunks::new(stderr));
        Chrome {
            stderr,
            stderr_done,
            to,
            from: reader(Chunks::new(stdout)),
            status,
            end,
        }
    }
}

/// Writes go to the input of the SSH channel.
struct Sender(tokio::sync::mpsc::UnboundedSender<Vec<u8>>);

impl Write for Sender {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0
            .send(data.to_vec())
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::BrokenPipe))?;
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Chunks of bytes read as a stream; the end when the sender is gone.
struct Chunks {
    from: Receiver<Vec<u8>>,
    left: Vec<u8>,
}

impl Chunks {
    fn new(from: Receiver<Vec<u8>>) -> Self {
        Self {
            from,
            left: Vec::new(),
        }
    }
}

impl Read for Chunks {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.left.is_empty() {
            match self.from.recv() {
                Ok(chunk) => self.left = chunk,
                Err(_) => return Ok(0),
            }
        }
        let n = buffer.len().min(self.left.len());
        buffer[..n].copy_from_slice(&self.left[..n]);
        self.left.drain(..n);
        Ok(n)
    }
}

/// Keeps the end of stderr; the receiver gets a message when it is closed.
fn tail(
    from: impl Read + Send + 'static,
) -> (std::sync::Arc<std::sync::Mutex<Tail>>, Receiver<()>) {
    use std::io::BufRead;
    let kept = std::sync::Arc::new(std::sync::Mutex::new(Tail::default()));
    let (done, done_receiver) = std::sync::mpsc::channel();
    let writing = kept.clone();
    std::thread::spawn(move || {
        let mut reader = std::io::BufReader::new(from);
        let mut line = Vec::new();
        while matches!(reader.read_until(b'\n', &mut line), Ok(n) if n > 0) {
            writing
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(&String::from_utf8_lossy(&line));
            line.clear();
        }
        let _ = done.send(());
    });
    (kept, done_receiver)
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
    /// Chromium was asked to close and ended.
    closed: bool,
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
        self.chrome.to.write_all(&bytes).map_err(|_| self.ended())?;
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
                Err(RecvTimeoutError::Disconnected) => return Err(self.ended()),
            }
        }
    }

    /// Chromium ended before the result: waits for its end and stderr,
    /// writes the code down (no text of Chromium) and gives the error for
    /// the agent (spec page.md §Předčasné ukončení Chromia).
    fn ended(&mut self) -> String {
        let deadline = Instant::now() + Duration::from_secs(2);
        let status = loop {
            match (self.chrome.status)() {
                Some(status) => break Some(status),
                None if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                None => break None,
            }
        };
        let _ = self
            .chrome
            .stderr_done
            .recv_timeout(deadline.saturating_duration_since(Instant::now()));
        let (stderr, ended) = {
            let tail = self.chrome.stderr.lock().unwrap_or_else(|e| e.into_inner());
            (tail.text(), tail.ended())
        };
        let code = status.and_then(|s| s.0);
        let signal = status.and_then(|s| s.1);
        let ended = ended.with_status(code, signal);
        let mut record = crate::logbook::failure(
            crate::logbook::Component::Browser,
            "ended_unexpectedly",
            "browser/process_ended",
        )
        .cause(ended.cause())
        .exit_code(code.map(|c| c as u32));
        if let Some(signal) = signal {
            record = record.number("signal", signal as u64);
        }
        record.log();
        // Not an error of the window while the add-on is being installed
        // (spec features/app/addons.md §Pád prohlížeče během instalace).
        if !crate::addon_service::installing("browser") {
            crate::health::report(if ended == Ended::OutOfMemory {
                crate::health::Problem::BrowserOutOfMemory
            } else {
                crate::health::Problem::BrowserCrashed
            });
        }
        ended_error(ended, code, signal, &stderr)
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
        self.close();
    }
}

impl Cdp {
    /// Asked nicely, then ended: no process stays (`browser/R5`). Runs once;
    /// later calls do nothing.
    fn close(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        // Directly: a dead Chromium is already written down.
        let _ = self
            .chrome
            .to
            .write_all(b"{\"id\":0,\"method\":\"Browser.close\",\"params\":{}}\0");
        let started = Instant::now();
        // A profile writes its cookies to disk at the end (`browser/R10`).
        while started.elapsed() < Duration::from_secs(10) {
            if (self.chrome.status)().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        // Closing the session ends `browser-run`, which ends the whole group
        // of Chromium and deletes the profile.
        (self.chrome.end)();
    }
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
    let session = start_target(cdp, viewport)?;
    let report = navigate(cdp, &session, url)?;
    Ok((session, report))
}

/// The first page of a new Chromium, with downloads refused.
fn start_target(cdp: &mut Cdp, viewport: Viewport) -> Result<String, String> {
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
    // The renderer of the first page may start later still: the first
    // answers of the page wait as long as the page itself (U-139).
    let attached = cdp.call_within(
        "Target.attachToTarget",
        json!({"targetId": target["targetId"], "flatten": true}),
        None,
        FIRST_PAGE_LIMIT,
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
        cdp.call_within(domain, json!({}), s, FIRST_PAGE_LIMIT)?;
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
    Ok(session)
}

/// Goes to `url` in the page `session` and waits until it loaded.
fn navigate(cdp: &mut Cdp, session: &str, url: &str) -> Result<Report, String> {
    let s = Some(session);
    let navigated = cdp.call("Page.navigate", json!({"url": url}), s)?;
    let main_frame = navigated["frameId"].as_str().unwrap_or_default().to_owned();
    let mut report = Report {
        url: url.to_owned(),
        ..Report::default()
    };
    if let Some(e) = navigated["errorText"].as_str().filter(|e| !e.is_empty()) {
        report.navigation_error = Some(e.to_owned());
        return Ok(report);
    }
    wait_loaded(cdp, session, &main_frame, &mut report)?;
    Ok(report)
}

/// Collects what the page does until it loaded and the network is quiet.
fn wait_loaded(
    cdp: &mut Cdp,
    session: &str,
    main_frame: &str,
    report: &mut Report,
) -> Result<(), String> {
    let s = Some(session);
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
                    && p["frameId"] == main_frame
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
    Ok(())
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

/// One call: the new Chromium, the page, the result; the process and the
/// profile are gone afterwards, also after an error (`browser/R5`).
pub fn visit(
    chrome: Chrome,
    url: &str,
    viewport: Viewport,
    shot: Option<bool>,
) -> Result<(Report, Option<Shot>), String> {
    let mut cdp = Cdp {
        chrome,
        next: 0,
        events: Vec::new(),
        closed: false,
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
}

/// Roles of the tree of accessibility the agent can act on; they get a
/// `ref` (spec control.md §Ovládání agentem).
const ACTIONABLE: &[&str] = &[
    "link",
    "button",
    "textbox",
    "searchbox",
    "combobox",
    "listbox",
    "checkbox",
    "radio",
    "switch",
    "slider",
    "spinbutton",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "option",
    "tab",
    "treeitem",
];

/// Roles left out of the text when they have no name: only their children
/// are shown.
const PLAIN: &[&str] = &[
    "generic",
    "none",
    "presentation",
    "InlineTextBox",
    "LineBreak",
];

/// The text of a page from `Accessibility.getFullAXTree` and the DOM nodes
/// of the refs: `refs[n - 1]` is `e<n>`.
pub fn tree_text(nodes: &Value) -> (String, Vec<i64>) {
    let empty = Vec::new();
    let nodes = nodes.as_array().unwrap_or(&empty);
    let by_id: std::collections::HashMap<&str, &Value> = nodes
        .iter()
        .filter_map(|n| Some((n["nodeId"].as_str()?, n)))
        .collect();
    let root = nodes
        .iter()
        .find(|n| n.get("parentId").is_none())
        .or(nodes.first());
    let mut out = String::new();
    let mut refs = Vec::new();
    // Depth first, children in order; the depth counts shown nodes only.
    let mut stack: Vec<(&Value, usize, &str)> = root.map(|r| vec![(r, 0, "")]).unwrap_or_default();
    while let Some((node, depth, parent_name)) = stack.pop() {
        let role = node["role"]["value"].as_str().unwrap_or_default();
        let name = node["name"]["value"].as_str().unwrap_or_default().trim();
        let value = match &node["value"]["value"] {
            Value::String(v) => v.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        };
        let ignored = node["ignored"] == true;
        let shown = !ignored
            && !role.is_empty()
            && !(PLAIN.contains(&role) && name.is_empty())
            // A text repeating the name of its parent says nothing new.
            && !(role == "StaticText" && (name.is_empty() || name == parent_name));
        let mut child_depth = depth;
        if shown {
            out.push_str(&"  ".repeat(depth));
            out.push_str(if role == "StaticText" { "text" } else { role });
            if !name.is_empty() {
                out.push_str(&format!(" \"{}\"", name.replace('\n', " ")));
            }
            if !value.is_empty() {
                out.push_str(&format!(" value=\"{}\"", value.replace('\n', " ")));
            }
            if ACTIONABLE.contains(&role)
                && let Some(dom) = node["backendDOMNodeId"].as_i64()
            {
                refs.push(dom);
                out.push_str(&format!(" [e{}]", refs.len()));
            }
            out.push('\n');
            child_depth = depth + 1;
        }
        let children: Vec<&Value> = node["childIds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| by_id.get(c.as_str().unwrap_or_default()).copied())
            .collect();
        // StaticText repeats the name of its parent through InlineTextBox.
        if role != "StaticText" {
            for child in children.into_iter().rev() {
                stack.push((child, child_depth, name));
            }
        }
    }
    (out, refs)
}

/// `e<N>` to its index; anything else is no ref.
pub fn ref_index(text: &str) -> Option<usize> {
    let n: usize = text.strip_prefix('e')?.parse().ok()?;
    (n >= 1).then(|| n - 1)
}

pub const STALE_REF: &str = "browser/stale_ref: the page changed since the last browser_snapshot, so this ref is no longer valid; call browser_snapshot again and use a ref from it";

/// A download the browser finished.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Downloaded {
    /// The name of the file in the directory of the browser.
    pub guid: String,
    pub name: String,
    pub size: u64,
}

pub const DOWNLOAD_LIMIT: u64 = 1_000_000_000;
pub const DOWNLOAD_TIME: Duration = Duration::from_secs(5 * 60);

/// A browser kept for the agent across calls (`browser/R9`): one page, the
/// refs of its last snapshot.
pub struct Live {
    cdp: Cdp,
    session: String,
    viewport: Viewport,
    refs: Vec<i64>,
    /// The page changed after the last snapshot.
    stale: bool,
}

impl Live {
    /// Closes Chromium now, so that it writes the profile, even while other
    /// holders of the page still exist; they get errors afterwards.
    pub fn close(&mut self) {
        self.cdp.close();
    }

    pub fn start(chrome: Chrome) -> Result<Self, String> {
        let mut cdp = Cdp {
            chrome,
            next: 0,
            events: Vec::new(),
            closed: false,
        };
        let viewport = Viewport::of(None, None, None)?;
        let session = start_target(&mut cdp, viewport)?;
        cdp.call("DOM.enable", json!({}), Some(&session))?;
        Ok(Live {
            cdp,
            session,
            viewport,
            refs: Vec::new(),
            stale: true,
        })
    }

    /// Events since the last call: a navigation or a new document makes
    /// the refs stale.
    fn drain(&mut self) {
        while let Ok(event) = self.cdp.chrome.from.try_recv() {
            self.cdp.events.push(event);
        }
        for event in self.cdp.events.drain(..) {
            let method = event["method"].as_str().unwrap_or_default();
            let main = event["params"]["frame"]["parentId"].is_null();
            if (method == "Page.frameNavigated" && main) || method == "DOM.documentUpdated" {
                self.stale = true;
            }
        }
    }

    pub fn open(&mut self, url: &str) -> Result<Report, String> {
        self.drain();
        let report = navigate(&mut self.cdp, &self.session, url)?;
        self.stale = true;
        self.finish(report)
    }

    pub fn back(&mut self) -> Result<Report, String> {
        self.drain();
        let s = Some(self.session.as_str());
        let history = self.cdp.call("Page.getNavigationHistory", json!({}), s)?;
        let current = history["currentIndex"].as_u64().unwrap_or(0) as usize;
        let entries = history["entries"].as_array().cloned().unwrap_or_default();
        if current == 0 || entries.len() <= current {
            return Err("browser/no_history: there is no page to go back to".into());
        }
        let entry = &entries[current - 1];
        self.cdp.call(
            "Page.navigateToHistoryEntry",
            json!({"entryId": entry["id"]}),
            s,
        )?;
        let mut report = Report {
            url: entry["url"].as_str().unwrap_or_default().to_owned(),
            ..Report::default()
        };
        let frame = self.main_frame()?;
        wait_loaded(&mut self.cdp, &self.session, &frame, &mut report)?;
        self.stale = true;
        self.finish(report)
    }

    fn main_frame(&mut self) -> Result<String, String> {
        let tree = self
            .cdp
            .call("Page.getFrameTree", json!({}), Some(&self.session))?;
        Ok(tree["frameTree"]["frame"]["id"]
            .as_str()
            .unwrap_or_default()
            .to_owned())
    }

    /// The address and the title now.
    fn finish(&mut self, mut report: Report) -> Result<Report, String> {
        let s = Some(self.session.as_str());
        let now = self.cdp.call(
            "Runtime.evaluate",
            json!({"expression": "[location.href, document.title]", "returnByValue": true}),
            s,
        )?;
        if let Some(url) = now["result"]["value"][0].as_str() {
            report.url = url.to_owned();
        }
        if let Some(title) = now["result"]["value"][1].as_str() {
            report.title = title.to_owned();
        }
        Ok(report)
    }

    /// The page now: what `browser_page_status` reports without loading it.
    pub fn status(&mut self) -> Result<Report, String> {
        self.drain();
        self.finish(Report::default())
    }

    /// Address, title and the text of the page with refs (`browser/R9`).
    pub fn snapshot(&mut self) -> Result<(Report, String), String> {
        self.drain();
        let report = self.finish(Report::default())?;
        let tree = self.cdp.call(
            "Accessibility.getFullAXTree",
            json!({}),
            Some(&self.session),
        )?;
        let (text, refs) = tree_text(&tree["nodes"]);
        self.refs = refs;
        self.stale = false;
        Ok((report, text))
    }

    pub fn screenshot(&mut self, full: bool) -> Result<Shot, String> {
        self.drain();
        screenshot(&mut self.cdp, &self.session.clone(), self.viewport, full)
    }

    /// The DOM node of a ref, while the page has not changed.
    fn node(&mut self, reference: &str) -> Result<i64, String> {
        self.drain();
        let index = ref_index(reference).ok_or_else(|| {
            format!("browser/bad_ref: {reference} is not a ref like e12 from browser_snapshot")
        })?;
        if self.stale {
            return Err(STALE_REF.into());
        }
        self.refs
            .get(index)
            .copied()
            .ok_or_else(|| STALE_REF.to_owned())
    }

    fn object(&mut self, node: i64) -> Result<String, String> {
        let resolved = self
            .cdp
            .call(
                "DOM.resolveNode",
                json!({"backendNodeId": node}),
                Some(&self.session),
            )
            .map_err(|_| STALE_REF.to_owned())?;
        resolved["object"]["objectId"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| STALE_REF.to_owned())
    }

    /// Clicks the middle of the element (`browser_click`).
    pub fn click(&mut self, reference: &str) -> Result<Report, String> {
        let node = self.node(reference)?;
        self.click_node(node)?;
        self.settle()
    }

    fn click_node(&mut self, node: i64) -> Result<(), String> {
        let s = Some(self.session.as_str());
        let _ = self.cdp.call(
            "DOM.scrollIntoViewIfNeeded",
            json!({"backendNodeId": node}),
            s,
        );
        let model = self
            .cdp
            .call("DOM.getBoxModel", json!({"backendNodeId": node}), s)
            .map_err(|_| STALE_REF.to_owned())?;
        let quad: Vec<f64> = model["model"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_f64)
            .collect();
        if quad.len() < 8 {
            return Err("browser/not_clickable: the element has no area on the page".into());
        }
        let x = (quad[0] + quad[2] + quad[4] + quad[6]) / 4.0;
        let y = (quad[1] + quad[3] + quad[5] + quad[7]) / 4.0;
        for kind in ["mouseMoved", "mousePressed", "mouseReleased"] {
            self.cdp.call(
                "Input.dispatchMouseEvent",
                json!({"type": kind, "x": x, "y": y, "button": "left", "clickCount": 1}),
                s,
            )?;
        }
        Ok(())
    }

    /// Focuses a field, clears it and types `value` (`browser_fill`).
    pub fn fill(&mut self, reference: &str, value: &str, submit: bool) -> Result<Report, String> {
        let node = self.node(reference)?;
        let object = self.object(node)?;
        let s = Some(self.session.as_str());
        self.cdp
            .call("DOM.focus", json!({"backendNodeId": node}), s)
            .map_err(|_| "browser/not_editable: the element cannot take text".to_owned())?;
        self.cdp.call(
            "Runtime.callFunctionOn",
            json!({"objectId": object, "functionDeclaration": "function(){if('value' in this){this.value='';}else if(this.isContentEditable){this.textContent='';}this.dispatchEvent(new Event('input',{bubbles:true}));}"}),
            s,
        )?;
        self.cdp
            .call("Input.insertText", json!({"text": value}), s)?;
        if submit {
            for kind in ["keyDown", "keyUp"] {
                self.cdp.call(
                    "Input.dispatchKeyEvent",
                    json!({"type": kind, "key": "Enter", "code": "Enter",
                           "windowsVirtualKeyCode": 13, "nativeVirtualKeyCode": 13,
                           "text": if kind == "keyDown" { "\r" } else { "" }}),
                    s,
                )?;
            }
        }
        self.settle()
    }

    /// Chooses an item of a list by its value or text (`browser_select`).
    pub fn select(&mut self, reference: &str, option: &str) -> Result<Report, String> {
        let node = self.node(reference)?;
        let object = self.object(node)?;
        let chosen = self.cdp.call(
            "Runtime.callFunctionOn",
            json!({"objectId": object, "arguments": [{"value": option}], "returnByValue": true,
                   "functionDeclaration": "function(o){if(this.tagName!=='SELECT')return 'not_a_list';for(const x of this.options){if(x.value===o||x.textContent.trim()===o){this.value=x.value;this.dispatchEvent(new Event('input',{bubbles:true}));this.dispatchEvent(new Event('change',{bubbles:true}));return 'ok';}}return 'no_option';}"}),
            Some(&self.session),
        )?;
        match chosen["result"]["value"].as_str() {
            Some("ok") => self.settle(),
            Some("not_a_list") => Err(
                "browser/not_a_list: the element is not a list to choose from; use browser_click"
                    .into(),
            ),
            _ => Err(format!("browser/no_option: the list has no item {option}")),
        }
    }

    /// Clicks a link and waits for the download in `dir`, at most
    /// [`DOWNLOAD_LIMIT`] and [`DOWNLOAD_TIME`] (`browser_download`).
    pub fn download(&mut self, reference: &str, dir: &str) -> Result<Downloaded, String> {
        let node = self.node(reference)?;
        self.cdp.call(
            "Browser.setDownloadBehavior",
            json!({"behavior": "allowAndName", "downloadPath": dir, "eventsEnabled": true}),
            None,
        )?;
        let result = self.wait_download(node);
        let _ = self.cdp.call(
            "Browser.setDownloadBehavior",
            json!({"behavior": "deny"}),
            None,
        );
        result
    }

    fn wait_download(&mut self, node: i64) -> Result<Downloaded, String> {
        self.click_node(node)?;
        let deadline = Instant::now() + DOWNLOAD_TIME;
        let mut started: Option<(String, String)> = None;
        let began = Instant::now();
        loop {
            if started.is_none() && began.elapsed() > LOAD_LIMIT {
                return Err(
                    "browser/no_download: the click started no download within 30 s".into(),
                );
            }
            if Instant::now() >= deadline {
                if let Some((guid, _)) = &started {
                    let _ = self
                        .cdp
                        .call("Browser.cancelDownload", json!({"guid": guid}), None);
                }
                return Err(
                    "browser/download_too_slow: the download did not finish within 5 minutes"
                        .into(),
                );
            }
            let Some(event) = self.cdp.event(Instant::now() + Duration::from_millis(200)) else {
                continue;
            };
            let p = &event["params"];
            match event["method"].as_str().unwrap_or_default() {
                "Browser.downloadWillBegin" => {
                    started = Some((
                        p["guid"].as_str().unwrap_or_default().to_owned(),
                        p["suggestedFilename"]
                            .as_str()
                            .unwrap_or("download")
                            .to_owned(),
                    ));
                }
                "Browser.downloadProgress" => {
                    let Some((guid, name)) = &started else {
                        continue;
                    };
                    if p["guid"] != guid.as_str() {
                        continue;
                    }
                    let received = p["receivedBytes"].as_f64().unwrap_or(0.0) as u64;
                    if received > DOWNLOAD_LIMIT
                        || p["totalBytes"].as_f64().unwrap_or(0.0) as u64 > DOWNLOAD_LIMIT
                    {
                        let _ =
                            self.cdp
                                .call("Browser.cancelDownload", json!({"guid": guid}), None);
                        return Err(
                            "browser/download_too_large: the file is larger than 1 GB".into()
                        );
                    }
                    match p["state"].as_str() {
                        Some("completed") => {
                            return Ok(Downloaded {
                                guid: guid.clone(),
                                name: safe_name(name),
                                size: received,
                            });
                        }
                        Some("canceled") => {
                            return Err(
                                "browser/download_canceled: the page canceled the download".into(),
                            );
                        }
                        _ => {}
                    }
                }
                "Page.frameNavigated" if event["params"]["frame"]["parentId"].is_null() => {
                    self.stale = true;
                }
                "DOM.documentUpdated" => self.stale = true,
                // Nothing else of the page matters here.
                _ => {}
            }
        }
    }

    /// After an input: a navigation it started is waited for.
    fn settle(&mut self) -> Result<Report, String> {
        let until = Instant::now() + Duration::from_millis(500);
        let mut navigated = None;
        while let Some(event) = self.cdp.event(until) {
            let method = event["method"].as_str().unwrap_or_default();
            if method == "Page.frameNavigated" && event["params"]["frame"]["parentId"].is_null() {
                navigated = event["params"]["frame"]["id"].as_str().map(str::to_owned);
                self.stale = true;
                break;
            }
            if method == "Page.frameStartedLoading" || method == "DOM.documentUpdated" {
                self.stale = true;
            }
        }
        let mut report = Report::default();
        if let Some(frame) = navigated {
            wait_loaded(&mut self.cdp, &self.session.clone(), &frame, &mut report)?;
        }
        self.finish(report)
    }
}

/// A file name of a download without folders or a leading dot.
pub fn safe_name(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|c| {
            if c == '/' || c == '\\' || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let name = name.trim_start_matches('.').trim();
    if name.is_empty() {
        "download".to_owned()
    } else {
        name.to_owned()
    }
}

/// The page `path` of the server on `port` of a project in Linux. Chromium
/// runs in the network of the project: `localhost` is the project, anything
/// else goes through its gate.
pub async fn visit_project(
    call: &crate::linux::Call,
    project: &crate::linux::Project,
    port: u16,
    path: &str,
    viewport: Viewport,
    shot: Option<bool>,
) -> Result<(Report, Option<Shot>), String> {
    let profile = crate::browser_session::profile_of(&project.folder);
    let _one =
        crate::browser_session::acquire(&project.folder, crate::browser_session::Kind::Snapshot)
            .await?;
    let spawned = call
        .spawn_browser(project, profile.as_ref(), false, &switches(viewport))
        .await?;
    let chrome = Chrome::in_linux(spawned);
    let url = format!("http://localhost:{port}{path}");
    tokio::task::spawn_blocking(move || visit(chrome, &url, viewport, shot))
        .await
        .map_err(|e| e.to_string())?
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
    fn no_port_no_quic_and_no_way_around_the_gate() {
        let s = switches(Viewport::of(None, None, None).unwrap());
        assert!(s.contains(&"--disable-quic".to_owned()));
        assert!(s.contains(&"--window-size=1280,800".to_owned()));
        assert!(!s.iter().any(|a| a.starts_with("--remote-debugging-port")));
        assert!(!s.iter().any(|a| a.contains("no-sandbox")));
        assert!(!s.iter().any(|a| a.starts_with("--proxy")));
    }

    #[test]
    fn tail_keeps_the_last_lines_and_bytes() {
        let mut tail = Tail::default();
        for n in 0..30 {
            tail.push(&format!("line {n}\n"));
        }
        assert_eq!(tail.ended(), Ended::ExitedEarly);
        let text = tail.text();
        assert!(
            text.starts_with("line 10\n") && text.ends_with("line 29"),
            "{text}"
        );
        let mut tail = Tail::default();
        tail.push("FATAL: No usable sandbox!");
        for _ in 0..5 {
            tail.push(&"č".repeat(1000));
        }
        assert!(tail.text().len() <= TAIL_BYTES);
        assert!(!tail.text().contains("sandbox"));
        assert_eq!(tail.ended(), Ended::SandboxUnavailable);
    }

    #[test]
    fn known_states_have_their_code() {
        let fatal = "[1:1:1223/104122.734035:FATAL:content/browser/zygote_host/zygote_host_impl_linux.cc:145] No usable sandbox!";
        assert_eq!(Ended::of(fatal), Ended::SandboxUnavailable);
        assert_eq!(Ended::of("Segmentation fault"), Ended::ExitedEarly);
        let error = ended_error(Ended::of(fatal), None, Some(5), fatal);
        assert!(error.starts_with(
            "browser/sandbox_unavailable: The built-in browser could not create its sandbox"
        ));
        assert!(error.contains("signal: 5") && error.contains("No usable sandbox!"));
        let error = ended_error(Ended::ExitedEarly, Some(1), None, "");
        assert_eq!(error.lines().last(), Some("exit code: 1"));
    }

    #[test]
    fn png_header_gives_the_size() {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        png.extend(100u32.to_be_bytes());
        png.extend(50u32.to_be_bytes());
        assert_eq!(png_size(&png), Some((100, 50)));
        assert_eq!(png_size(b"nope"), None);
    }

    #[test]
    fn the_page_as_text_gives_refs_to_controls_only() {
        let nodes = json!([
            {"nodeId": "1", "role": {"value": "RootWebArea"}, "name": {"value": "Objednávka"}, "childIds": ["2", "3", "4", "6"]},
            {"nodeId": "2", "parentId": "1", "role": {"value": "heading"}, "name": {"value": "Košík"}, "childIds": ["5"]},
            {"nodeId": "5", "parentId": "2", "role": {"value": "StaticText"}, "name": {"value": "Košík"}, "childIds": []},
            {"nodeId": "3", "parentId": "1", "role": {"value": "generic"}, "name": {"value": ""}, "childIds": ["7"]},
            {"nodeId": "7", "parentId": "3", "role": {"value": "textbox"}, "name": {"value": "E-mail"}, "value": {"value": "a@b.cz"}, "backendDOMNodeId": 41},
            {"nodeId": "4", "parentId": "1", "role": {"value": "button"}, "name": {"value": "Odeslat"}, "backendDOMNodeId": 42},
            {"nodeId": "6", "parentId": "1", "ignored": true, "role": {"value": "link"}, "name": {"value": "skrytý"}, "backendDOMNodeId": 43}
        ]);
        let (text, refs) = tree_text(&nodes);
        assert_eq!(refs, vec![41, 42]);
        assert_eq!(
            text,
            "RootWebArea \"Objednávka\"\n  heading \"Košík\"\n  textbox \"E-mail\" value=\"a@b.cz\" [e1]\n  button \"Odeslat\" [e2]\n"
        );
        assert_eq!(ref_index("e2"), Some(1));
        assert_eq!(ref_index("e0"), None);
        assert_eq!(ref_index("12"), None);
    }

    #[test]
    fn a_download_keeps_no_folder_in_its_name() {
        assert_eq!(safe_name("../../etc/passwd"), "_.._etc_passwd");
        assert_eq!(safe_name(".bashrc"), "bashrc");
        assert_eq!(safe_name(""), "download");
        assert_eq!(safe_name("faktura 2026.pdf"), "faktura 2026.pdf");
    }

    #[test]
    fn killed_chromium_is_out_of_memory() {
        assert_eq!(
            Ended::ExitedEarly.with_status(Some(137), None),
            Ended::OutOfMemory
        );
        assert_eq!(
            Ended::ExitedEarly.with_status(None, Some(9)),
            Ended::OutOfMemory
        );
        assert_eq!(
            Ended::ExitedEarly.with_status(Some(1), None),
            Ended::ExitedEarly
        );
        assert_eq!(
            Ended::SandboxUnavailable.with_status(Some(137), None),
            Ended::SandboxUnavailable
        );
        assert!(
            ended_error(Ended::OutOfMemory, Some(137), None, "")
                .starts_with("browser/out_of_memory:")
        );
    }

    #[test]
    fn an_interactive_browser_needs_1024_mb() {
        assert!(
            memory_refusal(512)
                .unwrap()
                .starts_with("browser/out_of_memory:")
        );
        assert_eq!(memory_refusal(1024), None);
        assert_eq!(memory_refusal(2048), None);
    }

    #[test]
    fn the_window_of_the_user_has_no_switch_chromium_warns_about() {
        let window = window_switches();
        for s in HEADLESS_ADDRESSES {
            assert!(!window.iter().any(|w| w == s), "{s}");
        }
        let headless = switches(Viewport::of(None, None, None).unwrap());
        assert!(headless.iter().any(|s| s.starts_with("--gaia-url=")));
    }

    #[test]
    fn the_window_of_the_user_has_no_headless_switch() {
        assert!(
            !window_switches()
                .iter()
                .any(|s| s.starts_with("--headless"))
        );
        assert!(
            switches(Viewport::of(None, None, None).unwrap())
                .contains(&"--headless=new".to_owned())
        );
    }
}
