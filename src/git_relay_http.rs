//! The core's end of the way to GitHub (spec features/github/backup.md
//! §Cesta k GitHubu, `github/R4`, `github/R7`): smart HTTP of git for the
//! backup repository of one project. A connection of a project to
//! [`HOST`] comes here instead of the internet; the project is known from
//! its tunnel, the repository from `state.yaml`, never from Linux. The core
//! adds the sign-in and checks every push ([`crate::git_relay`]).

use std::io::Read;
use std::sync::Arc;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::git_relay::{self as relay, RefStatus};
#[cfg(feature = "auto-update")]
use crate::logbook::{self, Actor, Component};
#[cfg(feature = "auto-update")]
use crate::project_access::InterruptedKind;
#[cfg(feature = "auto-update")]
use crate::running_work::{Job, Stoppable, Work};

/// The address the managed git configuration in Linux sends backups to.
pub const HOST: &str = "git.boxmybot.internal";
/// Largest request the relay reads: GitHub refuses files over 100 MB and the
/// pack of a big first push.
const MAX_BODY: usize = 2 * 1024 * 1024 * 1024;
const MAX_HEAD: usize = 64 * 1024;
/// Capabilities the relay understands; others are not advertised, so the
/// client cannot use them (push options, atomic, quiet, …).
const RECEIVE_CAPABILITIES: &[&str] = &[
    "report-status",
    "side-band-64k",
    "ofs-delta",
    "object-format=sha1",
];

pub struct Reply {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
}

/// GitHub as the relay sees it; tests use a fake.
pub trait Upstream: Send + Sync {
    fn info_refs(&self, repository: &str, service: &str) -> Result<Reply, String>;
    fn rpc(&self, repository: &str, service: &str, body: Vec<u8>) -> Result<Reply, String>;
    /// A REST call; returns the status and the body.
    fn api(
        &self,
        method: &str,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<(u16, String), String>;
}

/// What the project's backup is, at the moment of the connection.
pub enum Target {
    Repository(String),
    /// Vypnout zálohu (`github/R9`).
    TurnedOff,
    NotBackedUp,
    NotConnected,
}

struct Request {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

async fn read_request<S: AsyncRead + Unpin>(stream: &mut S) -> Result<Request, String> {
    let mut buf = Vec::new();
    let end = loop {
        if let Some(at) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break at;
        }
        if buf.len() > MAX_HEAD {
            return Err("request head too long".into());
        }
        let mut chunk = [0u8; 8192];
        let n = stream.read(&mut chunk).await.map_err(|e| e.to_string())?;
        if n == 0 {
            return Err("connection closed".into());
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    let head = std::str::from_utf8(&buf[..end]).map_err(|_| "request head is not text")?;
    let mut lines = head.split("\r\n");
    let first = lines.next().unwrap_or_default();
    let mut parts = first.split(' ');
    let (Some(method), Some(path)) = (parts.next(), parts.next()) else {
        return Err(format!("bad request line {first:?}"));
    };
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(n, v)| (n.trim().to_owned(), v.trim().to_owned()))
        .collect();
    let mut request = Request {
        method: method.to_owned(),
        path: path.to_owned(),
        headers,
        body: Vec::new(),
    };
    let mut rest = buf[end + 4..].to_vec();
    if request
        .header("Transfer-Encoding")
        .is_some_and(|v| v.eq_ignore_ascii_case("chunked"))
    {
        request.body = read_chunked(stream, rest).await?;
    } else if let Some(length) = request.header("Content-Length") {
        let length: usize = length.parse().map_err(|_| "bad Content-Length")?;
        if length > MAX_BODY {
            return Err("request too large".into());
        }
        while rest.len() < length {
            let mut chunk = vec![0u8; (length - rest.len()).min(1 << 20)];
            let n = stream.read(&mut chunk).await.map_err(|e| e.to_string())?;
            if n == 0 {
                return Err("connection closed".into());
            }
            rest.extend_from_slice(&chunk[..n]);
        }
        rest.truncate(length);
        request.body = rest;
    }
    if request
        .header("Content-Encoding")
        .is_some_and(|v| v.eq_ignore_ascii_case("gzip"))
    {
        let mut plain = Vec::new();
        flate2::read::GzDecoder::new(request.body.as_slice())
            .take(MAX_BODY as u64)
            .read_to_end(&mut plain)
            .map_err(|e| format!("gzip: {e}"))?;
        request.body = plain;
    }
    Ok(request)
}

async fn read_chunked<S: AsyncRead + Unpin>(
    stream: &mut S,
    mut buf: Vec<u8>,
) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    let mut at = 0;
    loop {
        // Size line.
        let line_end = loop {
            if let Some(i) = buf[at..].windows(2).position(|w| w == b"\r\n") {
                break at + i;
            }
            fill(stream, &mut buf).await?;
        };
        let size_text = std::str::from_utf8(&buf[at..line_end]).map_err(|_| "bad chunk size")?;
        let size_text = size_text.split(';').next().unwrap_or_default().trim();
        let size = usize::from_str_radix(size_text, 16).map_err(|_| "bad chunk size")?;
        at = line_end + 2;
        if size == 0 {
            return Ok(body);
        }
        if body.len() + size > MAX_BODY {
            return Err("request too large".into());
        }
        while buf.len() < at + size + 2 {
            fill(stream, &mut buf).await?;
        }
        body.extend_from_slice(&buf[at..at + size]);
        at += size + 2;
    }
}

async fn fill<S: AsyncRead + Unpin>(stream: &mut S, buf: &mut Vec<u8>) -> Result<(), String> {
    let mut chunk = vec![0u8; 1 << 16];
    let n = stream.read(&mut chunk).await.map_err(|e| e.to_string())?;
    if n == 0 {
        return Err("connection closed".into());
    }
    buf.extend_from_slice(&chunk[..n]);
    Ok(())
}

async fn respond<S: AsyncWrite + Unpin>(
    stream: &mut S,
    status: u16,
    content_type: &str,
    body: &[u8],
) {
    let reason = match status {
        200 => "OK",
        403 => "Forbidden",
        404 => "Not Found",
        _ => "Error",
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(body).await;
    let _ = stream.shutdown().await;
}

/// Text git shows to the agent for a refused connection.
fn refusal_text(target: &Target) -> &'static str {
    match target {
        Target::TurnedOff => "The backup of this project was turned off by the user in BoxMyBot.\n",
        Target::NotBackedUp => {
            "This project is not backed up to GitHub. The user can turn the backup on in BoxMyBot.\n"
        }
        Target::NotConnected => {
            "GitHub is not connected in BoxMyBot. The user can connect it in the window.\n"
        }
        Target::Repository(_) => "",
    }
}

/// Leaves only [`RECEIVE_CAPABILITIES`] in a receive-pack advertisement.
pub fn filter_advertisement(body: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut at = 0;
    let mut first_ref = true;
    while at < body.len() {
        let (line, next) = relay::read_pkt(body, at)?;
        at = next;
        let Some(line) = line else {
            out.extend_from_slice(relay::FLUSH);
            continue;
        };
        if line.starts_with(b"#") || !first_ref {
            out.extend(relay::pkt(line));
            continue;
        }
        first_ref = false;
        let text = String::from_utf8_lossy(line);
        let text = text.trim_end_matches('\n');
        let (refline, caps) = text.split_once('\0').unwrap_or((text, ""));
        let kept: Vec<&str> = caps
            .split(' ')
            .filter(|c| RECEIVE_CAPABILITIES.contains(c))
            .collect();
        out.extend(relay::pkt(
            format!("{refline}\0{} agent=boxmybot\n", kept.join(" ")).as_bytes(),
        ));
    }
    Ok(out)
}

fn service_of(path: &str) -> Option<(&'static str, bool)> {
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    for service in ["git-upload-pack", "git-receive-pack"] {
        if path.ends_with("/info/refs")
            && query.split('&').any(|q| q == format!("service={service}"))
        {
            return Some((service, true));
        }
        if path.ends_with(&format!("/{service}")) {
            return Some((service, false));
        }
    }
    None
}

/// Serves one HTTP request of git from a project.
/// Called before the data of a fetch go to git, with the repository and
/// the wanted commits; an error stops the fetch (`github/R11`).
pub type FetchGuard = Box<dyn FnOnce(&dyn Upstream, &str, &[String]) -> Result<(), String> + Send>;

/// Returns whether a push went to GitHub whole (`github/R5`).
pub async fn serve<S>(
    mut stream: S,
    target: Target,
    upstream: Arc<dyn Upstream>,
    id: String,
    guard: Option<FetchGuard>,
) -> bool
where
    S: AsyncRead + AsyncWrite + Unpin + Send,
{
    let request = match read_request(&mut stream).await {
        Ok(request) => request,
        Err(e) => {
            crate::logbook::warning(
                crate::logbook::Component::Github,
                "request_refused",
                "github/invalid_request",
            )
            .detail(&e)
            .log();
            respond(&mut stream, 400, "text/plain", e.as_bytes()).await;
            return false;
        }
    };
    let Target::Repository(repository) = target else {
        respond(
            &mut stream,
            403,
            "text/plain",
            refusal_text(&target).as_bytes(),
        )
        .await;
        return false;
    };
    let Some((service, advertisement)) = service_of(&request.path) else {
        respond(&mut stream, 404, "text/plain", b"not a git request\n").await;
        return false;
    };
    let method_ok = if advertisement {
        request.method == "GET"
    } else {
        request.method == "POST"
    };
    if !method_ok {
        respond(&mut stream, 404, "text/plain", b"not a git request\n").await;
        return false;
    }
    let result = tokio::task::spawn_blocking(move || {
        if advertisement {
            let mut reply = upstream.info_refs(&repository, service)?;
            if service == "git-receive-pack" && reply.status == 200 {
                reply.body = filter_advertisement(&reply.body)?;
            }
            Ok((reply, false))
        } else if service == "git-upload-pack" {
            let wants = crate::withheld::wants(&request.body);
            if let Some(guard) = guard
                && !wants.is_empty()
            {
                guard(upstream.as_ref(), &repository, &wants)?;
            }
            let started = std::time::Instant::now();
            let reply = upstream.rpc(&repository, service, request.body);
            let result = match &reply {
                Ok(reply) if reply.status == 200 => Ok(()),
                Ok(_) => Err("github/fetch_refused"),
                Err(_) => Err("github/fetch_failed"),
            };
            crate::logbook::event(crate::logbook::Component::Github, "fetched")
                .took(started.elapsed())
                .result(result)
                .log();
            Ok((reply?, false))
        } else {
            Ok(push_whole(
                upstream.as_ref(),
                &repository,
                &request.body,
                &id,
            ))
        }
    })
    .await
    .map_err(|e| e.to_string())
    .and_then(|r: Result<(Reply, bool), String>| r);
    match result {
        Ok((reply, whole)) => {
            respond(&mut stream, reply.status, &reply.content_type, &reply.body).await;
            whole
        }
        Err(e) => {
            crate::logbook::warning(
                crate::logbook::Component::Github,
                "request_failed",
                "github/relay_failed",
            )
            .detail(&e)
            .log();
            respond(
                &mut stream,
                502,
                "text/plain",
                format!("GitHub: {e}\n").as_bytes(),
            )
            .await;
            false
        }
    }
}

const RESULT_TYPE: &str = "application/x-git-receive-pack-result";

/// A push (`github/R7`): refused whole, or sent with branches under
/// temporary refs and moved by the API without force.
pub fn push(upstream: &dyn Upstream, repository: &str, body: &[u8], id: &str) -> Reply {
    push_whole(upstream, repository, body, id).0
}

/// [`push`], and whether every ref went to GitHub.
fn push_whole(upstream: &dyn Upstream, repository: &str, body: &[u8], id: &str) -> (Reply, bool) {
    let ok = |body| Reply {
        status: 200,
        content_type: RESULT_TYPE.to_owned(),
        body,
    };
    let request = match relay::parse_request(body) {
        Ok(request) => request,
        Err(e) => {
            let reply = Reply {
                status: 400,
                content_type: "text/plain".into(),
                body: format!("rejected by BoxMyBot: {e}\n").into_bytes(),
            };
            return (reply, false);
        }
    };
    let sideband = request.capabilities.iter().any(|c| c == "side-band-64k");
    let refused = relay::refusals(&request);
    if !refused.is_empty() {
        return (
            ok(relay::refused_report(&request, &refused, sideband)),
            false,
        );
    }
    let sent = relay::rewrite(body, &request, id);
    let all_failed = |reason: &str| -> Vec<RefStatus> {
        request
            .commands
            .iter()
            .map(|c| RefStatus {
                name: c.name.clone(),
                error: Some(reason.to_owned()),
            })
            .collect()
    };
    let reply = match upstream.rpc(repository, "git-receive-pack", sent) {
        Ok(reply) if reply.status == 200 => reply,
        Ok(reply) => {
            let text = String::from_utf8_lossy(&reply.body).trim().to_owned();
            let refs = all_failed(&format!("GitHub answered {}: {text}", reply.status));
            return (ok(relay::report(Ok(()), &refs, sideband)), false);
        }
        Err(e) => return (ok(relay::report(Ok(()), &all_failed(&e), sideband)), false),
    };
    let (unpack, results) = match relay::parse_report(&reply.body) {
        Ok(parsed) => parsed,
        Err(e) => {
            let refs = all_failed(&format!("GitHub: {e}"));
            return (ok(relay::report(Ok(()), &refs, sideband)), false);
        }
    };
    let mut refs = Vec::new();
    for command in &request.commands {
        let sent_as = relay::github_ref(command, id);
        let github = results.iter().find(|r| r.name == sent_as);
        let error = match (&unpack, github) {
            (Err(e), _) => Some(format!("GitHub: unpack {e}")),
            (_, None) => Some("GitHub did not report the ref".to_owned()),
            (_, Some(RefStatus { error: Some(e), .. })) => Some(format!("GitHub: {e}")),
            (_, Some(_)) => match command.name.strip_prefix("refs/heads/") {
                Some(branch) => move_branch(upstream, repository, branch, &command.new).err(),
                None => None,
            },
        };
        refs.push(RefStatus {
            name: command.name.clone(),
            error,
        });
    }
    // The temporary refs go, also after an error.
    for command in &request.commands {
        if command.name.starts_with("refs/heads/") {
            let temporary = relay::github_ref(command, id);
            let path = format!("/repos/{repository}/git/{temporary}");
            if let Err(e) = upstream.api("DELETE", &path, None) {
                crate::logbook::warning(
                    crate::logbook::Component::Github,
                    "temporary_branch_left",
                    "github/delete_temporary_failed",
                )
                .detail(&e)
                .log();
            }
        }
    }
    let whole = unpack.is_ok() && refs.iter().all(|r| r.error.is_none());
    let reply = ok(relay::report(
        unpack.as_ref().map(|_| ()).map_err(|e| e.as_str()),
        &refs,
        sideband,
    ));
    (reply, whole)
}

/// Creates the branch or moves it forward only (`github/R7`).
fn move_branch(
    upstream: &dyn Upstream,
    repository: &str,
    branch: &str,
    sha: &str,
) -> Result<(), String> {
    let (status, _) = upstream.api(
        "GET",
        &format!("/repos/{repository}/git/ref/heads/{branch}"),
        None,
    )?;
    let (status, body) = match status {
        404 => upstream.api(
            "POST",
            &format!("/repos/{repository}/git/refs"),
            Some(serde_json::json!({ "ref": format!("refs/heads/{branch}"), "sha": sha })),
        )?,
        200 => upstream.api(
            "PATCH",
            &format!("/repos/{repository}/git/refs/heads/{branch}"),
            Some(serde_json::json!({ "sha": sha, "force": false })),
        )?,
        other => return Err(format!("GitHub answered {other} for the branch")),
    };
    match status {
        200 | 201 => Ok(()),
        422 => Err("rejected by BoxMyBot: the history of a branch cannot be rewritten".to_owned()),
        other => {
            let message = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(str::to_owned))
                .unwrap_or_default();
            Err(format!("GitHub answered {other} {message}")
                .trim()
                .to_owned())
        }
    }
}

/// GitHub with the token of the connected account; the token never leaves
/// the core (`github/R7`).
#[cfg(feature = "auto-update")]
pub struct GithubUpstream {
    token: String,
    agent: ureq::Agent,
    work: Work,
    folder: std::path::PathBuf,
    project_id: Option<String>,
    /// The push of this connection, from its start to the end.
    push: std::sync::Mutex<Option<Job>>,
}

/// Sends the body of a push; Zastavit práci breaks it off (`ui/R14`), and
/// GitHub drops a push that is not whole.
#[cfg(feature = "auto-update")]
fn send_stoppable(
    request: ureq::RequestBuilder<ureq::typestate::WithBody>,
    body: &[u8],
    job: &Job,
) -> Result<ureq::http::Response<ureq::Body>, ureq::Error> {
    let mut reader = Stoppable {
        inner: body,
        stopped: || job.is_stopped(),
        read: |n| job.progress.bytes(n),
    };
    request
        .header("Content-Length", body.len())
        .send(ureq::SendBody::from_reader(&mut reader))
}

#[cfg(feature = "auto-update")]
impl GithubUpstream {
    pub fn new(
        token: String,
        work: Work,
        folder: std::path::PathBuf,
        project_id: Option<String>,
    ) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(600)))
            .https_only(true)
            .http_status_as_error(false)
            .build()
            .into();
        Self {
            token,
            agent,
            work,
            folder,
            project_id,
            push: std::sync::Mutex::default(),
        }
    }

    fn push(&self) -> std::sync::MutexGuard<'_, Option<Job>> {
        self.push.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn basic(&self) -> String {
        use base64::Engine;
        let pair = format!("x-access-token:{}", self.token);
        format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(pair)
        )
    }

    fn reply(
        response: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<Reply, String> {
        let mut response = response.map_err(|e| format!("GitHub cannot be reached: {e}"))?;
        let status = response.status().as_u16();
        if status == 401 {
            logbook::security(Component::Github, "token_not_valid", Actor::App).log();
        }
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("application/octet-stream")
            .to_owned();
        let body = response
            .body_mut()
            .with_config()
            .limit(MAX_BODY as u64)
            .read_to_vec()
            .map_err(|e| format!("GitHub reply: {e}"))?;
        Ok(Reply {
            status,
            content_type,
            body,
        })
    }
}

#[cfg(feature = "auto-update")]
impl Upstream for GithubUpstream {
    fn info_refs(&self, repository: &str, service: &str) -> Result<Reply, String> {
        let url = format!("https://github.com/{repository}.git/info/refs?service={service}");
        Self::reply(
            self.agent
                .get(&url)
                .header("Authorization", &self.basic())
                .header("User-Agent", "git/2 boxmybot")
                .call(),
        )
    }

    fn rpc(&self, repository: &str, service: &str, body: Vec<u8>) -> Result<Reply, String> {
        let url = format!("https://github.com/{repository}.git/{service}");
        let request = self
            .agent
            .post(&url)
            .header("Authorization", &self.basic())
            .header("User-Agent", "git/2 boxmybot")
            .header("Content-Type", &format!("application/x-{service}-request"))
            .header("Accept", &format!("application/x-{service}-result"));
        if service != "git-receive-pack" {
            return Self::reply(request.send(&body[..]));
        }
        let mut push = self.push();
        let target = format!("GitHub: {repository}");
        let job = push.insert(
            self.work
                .start(&self.folder, InterruptedKind::Push, &target),
        );
        let started = std::time::Instant::now();
        let reply = Self::reply(send_stoppable(request, &body, job));
        let result = match &reply {
            Ok(reply) if reply.status == 200 => Ok(()),
            Ok(_) => Err("github/push_refused"),
            Err(_) if job.is_stopped() => Err("github/push_stopped"),
            Err(_) => Err("github/push_failed"),
        };
        logbook::event(Component::Github, "pushed")
            .project(self.project_id.as_deref())
            .requests(self.work.requests(&self.folder))
            .number("bytes", body.len() as u64)
            .took(started.elapsed())
            .result(result)
            .single()
            .log();
        reply
    }

    fn api(
        &self,
        method: &str,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<(u16, String), String> {
        use crate::github::Http;
        // Zastavit práci: no branch moves any more; temporary refs still go.
        if method != "DELETE" && self.push().as_ref().is_some_and(Job::is_stopped) {
            return Err(crate::project_access::USER_STOPPED.to_owned());
        }
        crate::github::Ureq::default().send(
            method,
            &format!("https://api.github.com{path}"),
            Some(&self.token),
            body.as_ref(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git_relay::{FLUSH, ZERO, pkt};
    use std::sync::Mutex;

    const A: &str = "1111111111111111111111111111111111111111";
    const B: &str = "2222222222222222222222222222222222222222";

    /// GitHub that accepts every pack and keeps branches in a map.
    #[derive(Default)]
    struct FakeHub {
        branches: Mutex<std::collections::BTreeMap<String, String>>,
        /// Branch moves GitHub refuses as not fast-forward.
        non_ff: Vec<String>,
        calls: Mutex<Vec<String>>,
        rpc_calls: Mutex<usize>,
    }

    impl Upstream for FakeHub {
        fn info_refs(&self, _: &str, _: &str) -> Result<Reply, String> {
            let mut body = pkt(b"# service=git-receive-pack\n");
            body.extend_from_slice(FLUSH);
            body.extend(pkt(format!("{A} refs/heads/main\0report-status side-band-64k ofs-delta push-options atomic quiet delete-refs agent=git/github\n").as_bytes()));
            body.extend(pkt(format!("{B} refs/tags/v1\n").as_bytes()));
            body.extend_from_slice(FLUSH);
            Ok(Reply {
                status: 200,
                content_type: "x".into(),
                body,
            })
        }

        fn rpc(&self, _: &str, _: &str, body: Vec<u8>) -> Result<Reply, String> {
            *self.rpc_calls.lock().unwrap() += 1;
            let request = relay::parse_request(&body)?;
            let refs: Vec<RefStatus> = request
                .commands
                .iter()
                .map(|c| RefStatus {
                    name: c.name.clone(),
                    error: None,
                })
                .collect();
            Ok(Reply {
                status: 200,
                content_type: RESULT_TYPE.into(),
                body: relay::report(Ok(()), &refs, false),
            })
        }

        fn api(
            &self,
            method: &str,
            path: &str,
            body: Option<serde_json::Value>,
        ) -> Result<(u16, String), String> {
            self.calls.lock().unwrap().push(format!("{method} {path}"));
            let mut branches = self.branches.lock().unwrap();
            if method == "GET" {
                let name = path.rsplit("/git/ref/heads/").next().unwrap();
                return Ok((
                    if branches.contains_key(name) {
                        200
                    } else {
                        404
                    },
                    String::new(),
                ));
            }
            if method == "PATCH" {
                let name = path.rsplit("/git/refs/heads/").next().unwrap().to_owned();
                assert_eq!(body.as_ref().unwrap()["force"], false);
                if self.non_ff.contains(&name) {
                    return Ok((422, r#"{"message":"Update is not a fast forward"}"#.into()));
                }
                branches.insert(name, body.unwrap()["sha"].as_str().unwrap().into());
                return Ok((200, String::new()));
            }
            if method == "POST" {
                let body = body.unwrap();
                let name = body["ref"]
                    .as_str()
                    .unwrap()
                    .trim_start_matches("refs/heads/")
                    .to_owned();
                branches.insert(name, body["sha"].as_str().unwrap().into());
                return Ok((201, String::new()));
            }
            Ok((204, String::new()))
        }
    }

    fn push_body(lines: &[(&str, &str, &str)]) -> Vec<u8> {
        let mut out = Vec::new();
        for (i, (o, n, r)) in lines.iter().enumerate() {
            let line = if i == 0 {
                format!("{o} {n} {r}\0report-status ofs-delta\n")
            } else {
                format!("{o} {n} {r}\n")
            };
            out.extend(pkt(line.as_bytes()));
        }
        out.extend_from_slice(FLUSH);
        out.extend_from_slice(b"PACK");
        out
    }

    fn text(reply: &Reply) -> String {
        String::from_utf8_lossy(&reply.body).into_owned()
    }

    /// Reads a request on a local port; returns the header and how many bytes
    /// of the body came.
    #[cfg(feature = "auto-update")]
    fn received(listener: std::net::TcpListener) -> std::thread::JoinHandle<(String, usize)> {
        use std::io::{Read, Write};
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(5)))
                .unwrap();
            let mut all = Vec::new();
            let mut buf = [0; 4096];
            loop {
                let head = all.windows(4).position(|w| w == b"\r\n\r\n");
                if let Some(end) = head
                    && all.len() >= end + 4 + 100_000
                {
                    let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
                    break;
                }
                match stream.read(&mut buf) {
                    Ok(n) if n > 0 => all.extend_from_slice(&buf[..n]),
                    _ => break,
                }
            }
            let end = all.windows(4).position(|w| w == b"\r\n\r\n").unwrap_or(0);
            let head = String::from_utf8_lossy(&all[..end]).to_lowercase();
            (head, all.len().saturating_sub(end + 4))
        })
    }

    #[cfg(feature = "auto-update")]
    #[test]
    fn push_is_sent_whole_or_broken_off_by_the_user() {
        let body = vec![7; 100_000];
        for stop in [false, true] {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}/x", listener.local_addr().unwrap());
            let server = received(listener);
            let work = Work::default();
            let folder = std::path::Path::new("web");
            let job = work.start(folder, InterruptedKind::Push, "GitHub: me/web");
            if stop {
                work.stop_all();
            }
            let sent = send_stoppable(ureq::post(&url), &body, &job);
            assert_eq!(sent.is_err(), stop);
            drop(sent);
            let (head, bytes) = server.join().unwrap();
            assert_eq!(bytes, if stop { 0 } else { body.len() });
            if !stop {
                assert!(head.contains("content-length: 100000"), "{head}");
                assert!(!head.contains("transfer-encoding"), "{head}");
                assert_eq!(work.running()[0].bytes, 100_000);
            }
        }
    }

    #[cfg(feature = "auto-update")]
    #[test]
    fn no_branch_moves_after_the_user_stopped_the_push() {
        let work = Work::default();
        let hub = GithubUpstream::new(String::new(), work.clone(), "web".into(), None);
        *hub.push() = Some(work.start("web".as_ref(), InterruptedKind::Push, "GitHub"));
        work.stop_all();
        let moved = move_branch(&hub, "me/web", "main", A);
        assert!(moved.unwrap_err().starts_with("user_stopped"));
    }

    #[test]
    fn ordinary_push_moves_branches_by_api_and_removes_temporary_refs() {
        let hub = FakeHub::default();
        hub.branches.lock().unwrap().insert("main".into(), A.into());
        let reply = push(
            &hub,
            "jan/web",
            &push_body(&[
                (A, B, "refs/heads/main"),
                (ZERO, B, "refs/heads/change/x"),
                (ZERO, A, "refs/tags/v2"),
            ]),
            "id1",
        );
        let report = text(&reply);
        assert!(report.contains("unpack ok"), "{report}");
        assert!(
            report.contains("ok refs/heads/main")
                && report.contains("ok refs/heads/change/x")
                && report.contains("ok refs/tags/v2"),
            "{report}"
        );
        assert_eq!(hub.branches.lock().unwrap()["main"], B);
        assert_eq!(hub.branches.lock().unwrap()["change/x"], B);
        let calls = hub.calls.lock().unwrap();
        assert!(
            calls.contains(
                &"DELETE /repos/jan/web/git/refs/boxmybot/incoming/id1/heads/main".to_owned()
            ),
            "{calls:?}"
        );
        assert!(
            calls.contains(
                &"DELETE /repos/jan/web/git/refs/boxmybot/incoming/id1/heads/change/x".to_owned()
            ),
            "{calls:?}"
        );
    }

    #[test]
    fn rewritten_history_is_refused_by_the_api_and_github_does_not_change() {
        let hub = FakeHub {
            non_ff: vec!["main".into()],
            ..FakeHub::default()
        };
        hub.branches.lock().unwrap().insert("main".into(), A.into());
        let report = text(&push(
            &hub,
            "jan/web",
            &push_body(&[(A, B, "refs/heads/main")]),
            "id2",
        ));
        assert!(report.contains("ng refs/heads/main rejected by BoxMyBot: the history of a branch cannot be rewritten"), "{report}");
        assert_eq!(hub.branches.lock().unwrap()["main"], A);
        assert!(
            hub.calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.starts_with("DELETE"))
        );
    }

    #[test]
    fn refused_push_sends_nothing_to_github() {
        let hub = FakeHub::default();
        for lines in [
            vec![(A, ZERO, "refs/heads/main")],
            vec![(A, B, "refs/heads/main"), (A, ZERO, "refs/tags/v1")],
            vec![(A, B, "refs/tags/v1")],
            vec![(ZERO, A, "refs/boxmybot/incoming/x/heads/main")],
        ] {
            let report = text(&push(&hub, "jan/web", &push_body(&lines), "id"));
            assert!(report.contains("rejected by BoxMyBot"), "{report}");
            assert!(!report.contains("ok refs/"), "{report}");
        }
        assert_eq!(*hub.rpc_calls.lock().unwrap(), 0);
        assert!(hub.calls.lock().unwrap().is_empty());
    }

    #[test]
    fn advertisement_offers_only_understood_capabilities() {
        let hub = FakeHub::default();
        let filtered = filter_advertisement(&hub.info_refs("", "").unwrap().body).unwrap();
        let text = String::from_utf8_lossy(&filtered);
        assert!(
            text.contains("report-status side-band-64k ofs-delta agent=boxmybot"),
            "{text}"
        );
        for gone in ["push-options", "atomic", "quiet", "delete-refs"] {
            assert!(!text.contains(gone), "{text}");
        }
        assert!(text.contains("refs/tags/v1"));
    }

    #[test]
    fn requests_are_recognised() {
        assert_eq!(
            service_of("/backup.git/info/refs?service=git-receive-pack"),
            Some(("git-receive-pack", true))
        );
        assert_eq!(
            service_of("/backup.git/git-upload-pack"),
            Some(("git-upload-pack", false))
        );
        assert_eq!(service_of("/backup.git/info/refs?service=git-other"), None);
        assert_eq!(service_of("/x"), None);
    }

    #[tokio::test]
    async fn turned_off_backup_refuses_with_the_reason() {
        let (mut client, server) = tokio::io::duplex(1 << 16);
        let hub: Arc<dyn Upstream> = Arc::new(FakeHub::default());
        let task = tokio::spawn(serve(server, Target::TurnedOff, hub, "id".into(), None));
        client
            .write_all(b"GET /backup.git/info/refs?service=git-receive-pack HTTP/1.1\r\nHost: git.boxmybot.internal\r\n\r\n")
            .await
            .unwrap();
        let mut out = String::new();
        client.read_to_string(&mut out).await.unwrap();
        task.await.unwrap();
        assert!(out.starts_with("HTTP/1.1 403"), "{out}");
        assert!(out.contains("turned off by the user"), "{out}");
    }

    #[tokio::test]
    async fn chunked_gzip_push_is_read_whole() {
        use std::io::Write;
        let body = push_body(&[(A, ZERO, "refs/heads/main")]);
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(&body).unwrap();
        let gz = gz.finish().unwrap();
        let mut raw = b"POST /backup.git/git-receive-pack HTTP/1.1\r\nTransfer-Encoding: chunked\r\nContent-Encoding: gzip\r\n\r\n".to_vec();
        for chunk in gz.chunks(7) {
            raw.extend(format!("{:x}\r\n", chunk.len()).as_bytes());
            raw.extend_from_slice(chunk);
            raw.extend_from_slice(b"\r\n");
        }
        raw.extend_from_slice(b"0\r\n\r\n");
        let (mut client, server) = tokio::io::duplex(1 << 20);
        let hub: Arc<dyn Upstream> = Arc::new(FakeHub::default());
        let task = tokio::spawn(serve(
            server,
            Target::Repository("jan/web".into()),
            hub,
            "id".into(),
            None,
        ));
        client.write_all(&raw).await.unwrap();
        let mut out = String::new();
        client.read_to_string(&mut out).await.unwrap();
        task.await.unwrap();
        assert!(out.starts_with("HTTP/1.1 200"), "{out}");
        assert!(
            out.contains(
                "ng refs/heads/main rejected by BoxMyBot: deleting a branch is not allowed"
            ),
            "{out}"
        );
    }

    #[tokio::test]
    async fn fetch_waits_for_the_check_of_protected_files() {
        let mut body = pkt(format!("want {A} side-band-64k\n").as_bytes());
        body.extend_from_slice(FLUSH);
        body.extend(pkt(b"done\n"));
        let mut raw = format!(
            "POST /backup.git/git-upload-pack HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            body.len()
        )
        .into_bytes();
        raw.extend_from_slice(&body);
        let (mut client, server) = tokio::io::duplex(1 << 20);
        let hub = Arc::new(FakeHub::default());
        let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let wanted = seen.clone();
        let guard: FetchGuard = Box::new(move |_, repository, wants| {
            wanted
                .lock()
                .unwrap()
                .push((repository.to_owned(), wants.to_vec()));
            Err("the state has too many files".into())
        });
        let upstream: Arc<dyn Upstream> = hub.clone();
        let task = tokio::spawn(serve(
            server,
            Target::Repository("jan/web".into()),
            upstream,
            "id".into(),
            Some(guard),
        ));
        client.write_all(&raw).await.unwrap();
        let mut out = String::new();
        client.read_to_string(&mut out).await.unwrap();
        task.await.unwrap();
        assert_eq!(
            *seen.lock().unwrap(),
            vec![("jan/web".to_owned(), vec![A.to_owned()])]
        );
        assert!(out.starts_with("HTTP/1.1 502"), "{out}");
        assert!(out.contains("too many files"), "{out}");
        assert_eq!(*hub.rpc_calls.lock().unwrap(), 0, "nothing downloaded");
    }
}
