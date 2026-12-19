//! The GitHub account (spec features/github/backup.md §Připojení účtu,
//! `github/R2`, `github/R8`): sign-in with the device flow of the OAuth app of
//! NašeApka, the account behind the token, private repositories.
//!
//! The functions taking an [`Http`] do one request each; parsing is separate
//! and tested without the network.

use serde::{Deserialize, Serialize};

/// Public id of the OAuth app "BoxMyBot" of NašeApka; the device flow needs
/// no secret.
pub const CLIENT_ID: &str = "Ov23li1Ua90o1KRfVNHZ";
pub const SCOPE: &str = "repo";
/// Name of the token in the credential store (spec entities.md).
pub const TOKEN_ITEM: &str = "github/token";
/// Where the user revokes the access on GitHub too (`github/R2`).
pub const REVOKE_URL: &str =
    "https://github.com/settings/connections/applications/Ov23li1Ua90o1KRfVNHZ";
pub const SIGNUP_URL: &str = "https://github.com/signup";

const DEVICE_CODE_URL: &str = "https://github.com/login/device/code";
const TOKEN_URL: &str = "https://github.com/login/oauth/access_token";
const API: &str = "https://api.github.com";

/// The connected account, in `state.yaml` without the token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GithubAccount {
    pub id: u64,
    pub login: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl GithubAccount {
    /// Author of saved states (`github/R8`).
    pub fn author(&self) -> (String, String) {
        let name = self
            .name
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .unwrap_or(&self.login);
        (
            name.to_owned(),
            format!("{}+{}@users.noreply.github.com", self.id, self.login),
        )
    }
}

#[cfg(feature = "vm")]
/// Git configuration of the project in Linux: the author, and the backup
/// only while it is on and an account is connected (`github/R7`, `github/R9`).
pub fn git_setup(state: &crate::store::State, folder: &std::path::Path) -> crate::linux::GitSetup {
    let (name, email) = author(state.github_account.as_ref());
    let repository = state
        .project(folder)
        .and_then(|p| p.backup.as_ref())
        .filter(|b| b.enabled && state.github_account.is_some())
        .map(|b| b.repository.clone());
    crate::linux::GitSetup {
        name,
        email,
        repository,
    }
}

/// Author without an account (`github/R12`).
pub const ANONYMOUS_AUTHOR: (&str, &str) = ("BoxMyBot user", "user@boxmybot.invalid");

pub fn author(account: Option<&GithubAccount>) -> (String, String) {
    match account {
        Some(account) => account.author(),
        None => (ANONYMOUS_AUTHOR.0.to_owned(), ANONYMOUS_AUTHOR.1.to_owned()),
    }
}

/// What the window shows while waiting for the user (`github/R2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Poll {
    Pending,
    /// Wait longer between attempts, by this many seconds in total.
    SlowDown(u64),
    Token(String),
    Denied,
    Expired,
}

/// A failed call of GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The token is not valid any more: connect again (`github/R2`).
    Unauthorized,
    /// A name is taken (creating a repository).
    Exists,
    NotFound,
    Other(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Unauthorized => f.write_str("GitHub did not accept the sign-in"),
            Error::Exists => f.write_str("the name already exists on GitHub"),
            Error::NotFound => f.write_str("not found on GitHub"),
            Error::Other(e) => f.write_str(e),
        }
    }
}

/// One HTTP exchange; the real one is [`Ureq`], tests use a fake.
pub trait Http {
    /// `body` is JSON when given; returns the status and the body.
    fn send(
        &self,
        method: &str,
        url: &str,
        token: Option<&str>,
        body: Option<&serde_json::Value>,
    ) -> Result<(u16, String), String>;
}

pub fn parse_device_code(body: &str) -> Result<DeviceCode, Error> {
    serde_json::from_str(body).map_err(|e| Error::Other(format!("device code: {e}")))
}

pub fn parse_poll(body: &str, interval: u64) -> Result<Poll, Error> {
    #[derive(Deserialize)]
    struct Reply {
        access_token: Option<String>,
        error: Option<String>,
        interval: Option<u64>,
    }
    let reply: Reply =
        serde_json::from_str(body).map_err(|e| Error::Other(format!("token: {e}")))?;
    if let Some(token) = reply.access_token.filter(|t| !t.is_empty()) {
        return Ok(Poll::Token(token));
    }
    match reply.error.as_deref() {
        Some("authorization_pending") => Ok(Poll::Pending),
        Some("slow_down") => Ok(Poll::SlowDown(reply.interval.unwrap_or(interval + 5))),
        Some("access_denied") => Ok(Poll::Denied),
        Some("expired_token") => Ok(Poll::Expired),
        Some(other) => Err(Error::Other(format!("GitHub sign-in: {other}"))),
        None => Err(Error::Other("GitHub sign-in: empty reply".into())),
    }
}

fn status_error(status: u16, body: &str) -> Error {
    match status {
        401 => Error::Unauthorized,
        404 => Error::NotFound,
        422 if body.contains("already exists") => Error::Exists,
        _ => {
            let message = serde_json::from_str::<serde_json::Value>(body)
                .ok()
                .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(str::to_owned))
                .unwrap_or_default();
            Error::Other(
                format!("GitHub answered {status} {message}")
                    .trim()
                    .to_owned(),
            )
        }
    }
}

fn call(
    http: &dyn Http,
    method: &str,
    url: &str,
    token: Option<&str>,
    body: Option<&serde_json::Value>,
) -> Result<String, Error> {
    let (status, text) = http.send(method, url, token, body).map_err(Error::Other)?;
    if (200..300).contains(&status) {
        Ok(text)
    } else {
        Err(status_error(status, &text))
    }
}

pub fn start_sign_in(http: &dyn Http) -> Result<DeviceCode, Error> {
    let body = serde_json::json!({ "client_id": CLIENT_ID, "scope": SCOPE });
    parse_device_code(&call(http, "POST", DEVICE_CODE_URL, None, Some(&body))?)
}

pub fn poll_sign_in(http: &dyn Http, code: &DeviceCode) -> Result<Poll, Error> {
    let body = serde_json::json!({
        "client_id": CLIENT_ID,
        "device_code": code.device_code,
        "grant_type": "urn:ietf:params:oauth:grant-type:device_code",
    });
    parse_poll(
        &call(http, "POST", TOKEN_URL, None, Some(&body))?,
        code.interval,
    )
}

/// The account behind a token; [`Error::Unauthorized`] for an invalid one.
pub fn account(http: &dyn Http, token: &str) -> Result<GithubAccount, Error> {
    let text = call(http, "GET", &format!("{API}/user"), Some(token), None)?;
    serde_json::from_str(&text).map_err(|e| Error::Other(format!("account: {e}")))
}

/// A repository of the account.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Repo {
    pub name: String,
    pub full_name: String,
    pub private: bool,
    pub clone_url: String,
    pub owner: Owner,
    /// Empty for an empty repository.
    #[serde(default)]
    pub default_branch: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Owner {
    pub id: u64,
    pub login: String,
}

/// Creates a private repository; a taken name gets a number (`github/R3`).
pub fn create_private_repo(http: &dyn Http, token: &str, wanted: &str) -> Result<Repo, Error> {
    let started = std::time::Instant::now();
    let created = create(http, token, wanted);
    #[cfg(feature = "vm")]
    crate::logbook::event(crate::logbook::Component::Github, "repository_created")
        .took(started.elapsed())
        .result(
            created
                .as_ref()
                .map(|_| ())
                .map_err(|_| "github/create_repository_failed"),
        )
        .log();
    #[cfg(not(feature = "vm"))]
    let _ = started;
    created
}

fn create(http: &dyn Http, token: &str, wanted: &str) -> Result<Repo, Error> {
    let base = repo_name(wanted);
    for attempt in 1..=50 {
        let name = if attempt == 1 {
            base.clone()
        } else {
            format!("{base}-{attempt}")
        };
        let body = serde_json::json!({ "name": name, "private": true, "auto_init": false });
        match call(
            http,
            "POST",
            &format!("{API}/user/repos"),
            Some(token),
            Some(&body),
        ) {
            Ok(text) => {
                return serde_json::from_str(&text)
                    .map_err(|e| Error::Other(format!("repository: {e}")));
            }
            Err(Error::Exists) => continue,
            Err(e) => return Err(e),
        }
    }
    Err(Error::Other(format!("no free name for {base}")))
}

/// A repository by its owner and name; [`Error::NotFound`] also when the
/// token cannot see it.
pub fn repo(http: &dyn Http, token: &str, full_name: &str) -> Result<Repo, Error> {
    let text = call(
        http,
        "GET",
        &format!("{API}/repos/{full_name}"),
        Some(token),
        None,
    )?;
    serde_json::from_str(&text).map_err(|e| Error::Other(format!("repository: {e}")))
}

/// Repositories the account owns, all pages (`github/R6`).
pub fn own_repos(http: &dyn Http, token: &str) -> Result<Vec<Repo>, Error> {
    let mut repos = Vec::new();
    for page in 1..=50 {
        let url = format!("{API}/user/repos?affiliation=owner&per_page=100&page={page}");
        let text = call(http, "GET", &url, Some(token), None)?;
        let batch: Vec<Repo> =
            serde_json::from_str(&text).map_err(|e| Error::Other(format!("repositories: {e}")))?;
        let last = batch.len() < 100;
        repos.extend(batch);
        if last {
            break;
        }
    }
    Ok(repos)
}

/// The owner and name in a `https://github.com/<owner>/<name>(.git)` or
/// `git@github.com:<owner>/<name>(.git)` address; other hosts give `None`.
pub fn full_name_of(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://github.com/")
        .or_else(|| url.strip_prefix("http://github.com/"))
        .or_else(|| url.strip_prefix("git@github.com:"))
        .or_else(|| url.strip_prefix("ssh://git@github.com/"))?;
    let rest = rest.trim_end_matches('/');
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    let mut parts = rest.split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    (parts.next().is_none() && !owner.is_empty() && !name.is_empty())
        .then(|| format!("{owner}/{name}"))
}

/// A repository name from the name of a project: letters without diacritics,
/// digits, `-`, `_`, `.`; at most 100 characters (`github/R3`).
pub fn repo_name(project: &str) -> String {
    use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
    let mut out = String::new();
    for c in project.nfd().filter(|c| !is_combining_mark(*c)) {
        if c.is_ascii_alphanumeric() || matches!(c, '_' | '.') {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches(|c| c == '-' || c == '.').to_owned();
    let mut out: String = out.chars().take(100).collect();
    if out.is_empty() {
        out = "project".to_owned();
    }
    out
}

/// The real HTTP client.
#[cfg(feature = "auto-update")]
pub struct Ureq(ureq::Agent);

#[cfg(feature = "auto-update")]
impl Default for Ureq {
    fn default() -> Self {
        Self(
            ureq::Agent::config_builder()
                .timeout_global(Some(std::time::Duration::from_secs(60)))
                .https_only(true)
                .http_status_as_error(false)
                .build()
                .into(),
        )
    }
}

#[cfg(feature = "auto-update")]
impl Http for Ureq {
    fn send(
        &self,
        method: &str,
        url: &str,
        token: Option<&str>,
        body: Option<&serde_json::Value>,
    ) -> Result<(u16, String), String> {
        let agent = format!("{}/{}", crate::APP_NAME, crate::VERSION);
        let auth = token.map(|t| format!("Bearer {t}"));
        macro_rules! headers {
            ($request:expr) => {{
                let mut request = $request
                    .header("User-Agent", &agent)
                    .header("Accept", "application/json")
                    .header("X-GitHub-Api-Version", "2022-11-28");
                if let Some(auth) = &auth {
                    request = request.header("Authorization", auth);
                }
                request
            }};
        }
        let response = match (method, body) {
            ("GET", _) => headers!(self.0.get(url)).call(),
            ("DELETE", _) => headers!(self.0.delete(url)).call(),
            (_, Some(body)) => {
                let request = match method {
                    "POST" => self.0.post(url),
                    "PATCH" => self.0.patch(url),
                    "PUT" => self.0.put(url),
                    other => return Err(format!("unsupported method {other}")),
                };
                headers!(request).send_json(body)
            }
            (other, None) => return Err(format!("{other} without a body")),
        };
        let mut response = response.map_err(|e| format!("GitHub cannot be reached: {e}"))?;
        let status = response.status().as_u16();
        let text = response
            .body_mut()
            .with_config()
            .limit(20 * 1024 * 1024)
            .read_to_string()
            .map_err(|e| format!("GitHub reply: {e}"))?;
        Ok((status, text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "vm")]
    #[test]
    fn git_setup_redirects_only_an_enabled_backup_with_an_account() {
        use crate::store::{Backup, State};
        let folder = std::path::Path::new("/p/web");
        let mut state = State::default();
        state.project_mut(folder).unwrap().backup = Some(Backup {
            enabled: true,
            repository: "jan/web".into(),
            remote: "origin".into(),
            last_pushed_at: None,
        });
        let setup = git_setup(&state, folder);
        assert_eq!(setup.name, ANONYMOUS_AUTHOR.0);
        assert_eq!(setup.repository, None, "no account, no redirect");
        state.github_account = Some(GithubAccount {
            id: 7,
            login: "jan".into(),
            name: Some("Jan".into()),
        });
        let setup = git_setup(&state, folder);
        assert_eq!(setup.email, "7+jan@users.noreply.github.com");
        assert_eq!(setup.repository.as_deref(), Some("jan/web"));
        state
            .project_mut(folder)
            .unwrap()
            .backup
            .as_mut()
            .unwrap()
            .enabled = false;
        assert_eq!(git_setup(&state, folder).repository, None);
        assert_eq!(
            git_setup(&state, std::path::Path::new("/p/x")).repository,
            None
        );
    }
    use std::cell::RefCell;

    /// Method, address, token and body.
    type Request = (String, String, Option<String>, Option<serde_json::Value>);

    /// Answers in order and records the requests.
    struct Fake {
        answers: RefCell<Vec<(u16, String)>>,
        requests: RefCell<Vec<Request>>,
    }

    impl Fake {
        fn new(answers: &[(u16, &str)]) -> Self {
            Self {
                answers: RefCell::new(
                    answers
                        .iter()
                        .rev()
                        .map(|(s, b)| (*s, b.to_string()))
                        .collect(),
                ),
                requests: RefCell::default(),
            }
        }
    }

    impl Http for Fake {
        fn send(
            &self,
            method: &str,
            url: &str,
            token: Option<&str>,
            body: Option<&serde_json::Value>,
        ) -> Result<(u16, String), String> {
            self.requests.borrow_mut().push((
                method.into(),
                url.into(),
                token.map(str::to_owned),
                body.cloned(),
            ));
            self.answers.borrow_mut().pop().ok_or("no answer".into())
        }
    }

    #[test]
    fn sign_in_asks_for_repo_scope_of_the_app_without_a_secret() {
        let http = Fake::new(&[(
            200,
            r#"{"device_code":"d","user_code":"ABCD-1234","verification_uri":"https://github.com/login/device","expires_in":899,"interval":5}"#,
        )]);
        let code = start_sign_in(&http).unwrap();
        assert_eq!(code.user_code, "ABCD-1234");
        let (_, url, token, body) = http.requests.borrow()[0].clone();
        assert_eq!(url, DEVICE_CODE_URL);
        assert!(token.is_none());
        let body = body.unwrap();
        assert_eq!(body["client_id"], CLIENT_ID);
        assert_eq!(body["scope"], "repo");
        assert!(body.get("client_secret").is_none());
    }

    #[test]
    fn poll_answers_are_understood() {
        let p = |b| parse_poll(b, 5).unwrap();
        assert_eq!(p(r#"{"error":"authorization_pending"}"#), Poll::Pending);
        assert_eq!(
            p(r#"{"error":"slow_down","interval":10}"#),
            Poll::SlowDown(10)
        );
        assert_eq!(p(r#"{"error":"slow_down"}"#), Poll::SlowDown(10));
        assert_eq!(p(r#"{"error":"access_denied"}"#), Poll::Denied);
        assert_eq!(p(r#"{"error":"expired_token"}"#), Poll::Expired);
        assert_eq!(
            p(r#"{"access_token":"gho_x","token_type":"bearer","scope":"repo"}"#),
            Poll::Token("gho_x".into())
        );
        assert!(parse_poll(r#"{"error":"incorrect_client_credentials"}"#, 5).is_err());
    }

    #[test]
    fn invalid_token_is_told_apart() {
        let http = Fake::new(&[(401, r#"{"message":"Bad credentials"}"#)]);
        assert_eq!(account(&http, "t").unwrap_err(), Error::Unauthorized);
    }

    #[test]
    fn author_is_name_or_login_with_noreply_address() {
        let mut account = GithubAccount {
            id: 42,
            login: "jan".into(),
            name: Some("Jan Novák".into()),
        };
        assert_eq!(
            account.author(),
            ("Jan Novák".into(), "42+jan@users.noreply.github.com".into())
        );
        account.name = Some(" ".into());
        assert_eq!(account.author().0, "jan");
        assert_eq!(
            author(None),
            ("BoxMyBot user".into(), "user@boxmybot.invalid".into())
        );
    }

    #[test]
    fn taken_name_gets_a_number_and_the_repository_is_private() {
        let created = r#"{"name":"Muj-web-2","full_name":"jan/Muj-web-2","private":true,"clone_url":"https://github.com/jan/Muj-web-2.git","owner":{"id":42,"login":"jan"}}"#;
        let http = Fake::new(&[
            (
                422,
                r#"{"message":"Repository creation failed.","errors":[{"message":"name already exists on this account"}]}"#,
            ),
            (201, created),
        ]);
        let repo = create_private_repo(&http, "t", "Můj web").unwrap();
        assert_eq!(repo.name, "Muj-web-2");
        let requests = http.requests.borrow();
        assert_eq!(requests[0].3.as_ref().unwrap()["name"], "Muj-web");
        assert_eq!(requests[1].3.as_ref().unwrap()["name"], "Muj-web-2");
        assert!(
            requests
                .iter()
                .all(|r| r.3.as_ref().unwrap()["private"] == true)
        );
        assert!(requests.iter().all(|r| r.2.as_deref() == Some("t")));
    }

    #[test]
    fn repository_names_keep_only_allowed_characters() {
        assert_eq!(repo_name("Můj web – nový!"), "Muj-web-novy");
        assert_eq!(repo_name("a_b.c"), "a_b.c");
        assert_eq!(repo_name("..."), "project");
        assert_eq!(repo_name(&"x".repeat(150)).len(), 100);
    }

    #[test]
    fn github_addresses_are_recognised() {
        for url in [
            "https://github.com/jan/web.git",
            "https://github.com/jan/web",
            "git@github.com:jan/web.git",
            "ssh://git@github.com/jan/web.git",
        ] {
            assert_eq!(full_name_of(url).as_deref(), Some("jan/web"), "{url}");
        }
        assert_eq!(full_name_of("https://gitlab.com/jan/web.git"), None);
        assert_eq!(full_name_of("https://github.com/jan"), None);
    }

    #[test]
    fn all_pages_of_repositories_are_read() {
        let one = r#"{"name":"a","full_name":"jan/a","private":true,"clone_url":"u","owner":{"id":1,"login":"jan"}}"#;
        let full = format!("[{}]", vec![one; 100].join(","));
        let http = Fake::new(&[(200, &full), (200, &format!("[{one}]"))]);
        assert_eq!(own_repos(&http, "t").unwrap().len(), 101);
        assert!(http.requests.borrow()[1].1.contains("page=2"));
    }
}
