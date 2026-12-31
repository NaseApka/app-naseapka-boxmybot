//! Záloha na GitHub in the window: connecting and disconnecting the account
//! (spec features/github/backup.md §Připojení účtu, `github/R2`).
//!
//! The window signs in itself (the device flow needs only the browser), keeps
//! the token in the credential store and the account in `state.yaml`; the
//! core reads both when it needs them.

use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use eframe::egui;

use crate::github::{self, DeviceCode, GithubAccount, Poll};
use crate::i18n::{tr, tr_args};

enum Step {
    /// Not connected, or connected: the state file tells.
    Idle,
    Starting,
    Waiting {
        code: DeviceCode,
        copied: bool,
    },
    Failed(String),
    /// Signed in on GitHub, but the token could not be kept (a locked or
    /// missing keyring): Try again only saves it again (U-122).
    NotSaved {
        error: String,
        unsaved: Unsaved,
    },
}

/// A token and its account that are not saved yet; only in memory.
#[derive(Clone)]
struct Unsaved {
    token: String,
    account: GithubAccount,
}

/// Why connecting failed; with the token when only saving failed.
struct Failure {
    error: String,
    unsaved: Option<Unsaved>,
}

impl From<String> for Failure {
    fn from(error: String) -> Self {
        Failure {
            error,
            unsaved: None,
        }
    }
}

enum Done {
    Code(Result<DeviceCode, String>),
    Connected(Result<GithubAccount, Failure>),
}

/// Stáhnout projekty (`github/R6`): the repositories of the account.
#[derive(Default)]
struct DownloadChoice {
    /// `None` while read.
    repos: Option<Result<Vec<github::Repo>, String>>,
    worker: Option<Receiver<Result<Vec<github::Repo>, String>>>,
    search: String,
    chosen: std::collections::BTreeSet<String>,
}

/// The list without service repositories of the settings backup, known
/// by their marker file (`backup/R1`).
fn not_service(
    http: &dyn github::Http,
    token: &str,
    repos: Vec<github::Repo>,
) -> Vec<github::Repo> {
    #[cfg(feature = "mcp")]
    {
        use crate::settings_backup::{Hub, MARKER, REPO_NAME};
        let hub = Hub { http, token };
        repos
            .into_iter()
            .filter(|r| {
                !(r.name.starts_with(REPO_NAME)
                    && hub.read(&r.full_name, MARKER).is_ok_and(|m| m.is_some()))
            })
            .collect()
    }
    #[cfg(not(feature = "mcp"))]
    {
        let _ = (http, token);
        repos
    }
}

pub struct GithubPanel {
    pub open: bool,
    /// Repositories to download, taken by the window.
    pub requested: Option<Vec<String>>,
    /// Progress of downloads from the core.
    #[cfg(feature = "mcp")]
    pub progress: Vec<crate::downloads::Progress>,
    download: Option<DownloadChoice>,
    /// Obnovit ze zálohy and the offer of Záloha nastavení.
    #[cfg(feature = "mcp")]
    pub restore: crate::restore_ui::RestorePanel,
    step: Step,
    account: Option<Result<Option<GithubAccount>, String>>,
    worker: Option<Receiver<Done>>,
    disconnect_asked: bool,
    disconnected: bool,
}

impl Default for GithubPanel {
    fn default() -> Self {
        Self {
            open: false,
            requested: None,
            #[cfg(feature = "mcp")]
            progress: Vec::new(),
            download: None,
            #[cfg(feature = "mcp")]
            restore: Default::default(),
            step: Step::Idle,
            account: None,
            worker: None,
            disconnect_asked: false,
            disconnected: false,
        }
    }
}

/// The connected account from `state.yaml`.
pub fn load_account() -> Result<Option<GithubAccount>, String> {
    let path = crate::store::state_path()?;
    Ok(crate::store::State::load(&path)?.github_account)
}

fn save_account(account: Option<GithubAccount>) -> Result<(), String> {
    let path = crate::store::state_path()?;
    crate::store::change_state(&path, move |state| {
        state.github_account = account;
        Ok(())
    })
}

/// Keeps the token and the account; on failure hands the token back so that
/// Try again does not sign in again (U-122).
fn keep(unsaved: Unsaved) -> Result<GithubAccount, Failure> {
    keep_with(unsaved, |u| {
        crate::vault::open()
            .and_then(|vault| vault.set(github::TOKEN_ITEM, u.token.as_bytes()))
            .and_then(|()| save_account(Some(u.account.clone())))
    })
}

fn keep_with(
    unsaved: Unsaved,
    save: impl FnOnce(&Unsaved) -> Result<(), String>,
) -> Result<GithubAccount, Failure> {
    match save(&unsaved) {
        Ok(()) => Ok(unsaved.account),
        Err(error) => Err(Failure {
            error,
            unsaved: Some(unsaved),
        }),
    }
}

/// Waits for the user in the browser, then keeps the token and the account.
#[cfg(feature = "auto-update")]
fn finish_sign_in(code: DeviceCode) -> Result<GithubAccount, Failure> {
    let http = github::Ureq::default();
    let deadline = Instant::now() + Duration::from_secs(code.expires_in.max(60));
    let mut interval = code.interval.max(5);
    let token = loop {
        if Instant::now() >= deadline {
            return Err(tr("github-expired").into());
        }
        std::thread::sleep(Duration::from_secs(interval));
        match github::poll_sign_in(&http, &code).map_err(|e| e.to_string())? {
            Poll::Pending => {}
            Poll::SlowDown(seconds) => interval = seconds.max(interval + 5),
            Poll::Token(token) => break token,
            Poll::Denied => return Err(tr("github-denied").into()),
            Poll::Expired => return Err(tr("github-expired").into()),
        }
    };
    let account = github::account(&http, &token).map_err(|e| e.to_string())?;
    keep(Unsaved { token, account })
}

#[cfg(not(feature = "auto-update"))]
fn finish_sign_in(_: DeviceCode) -> Result<GithubAccount, Failure> {
    Err(String::from("this build cannot reach GitHub").into())
}

#[cfg(feature = "auto-update")]
fn start_sign_in() -> Result<DeviceCode, String> {
    github::start_sign_in(&github::Ureq::default()).map_err(|e| e.to_string())
}

#[cfg(not(feature = "auto-update"))]
fn start_sign_in() -> Result<DeviceCode, String> {
    Err("this build cannot reach GitHub".into())
}

/// Odpojit: the token goes, projects and repositories stay (`github/R2`).
fn disconnect() -> Result<(), String> {
    crate::vault::open()?.delete(github::TOKEN_ITEM)?;
    save_account(None)
}

impl GithubPanel {
    pub fn open(&mut self) {
        self.open = true;
        self.account = None;
        self.disconnected = false;
        if !matches!(self.step, Step::Waiting { .. } | Step::Starting) {
            self.step = Step::Idle;
        }
    }

    fn poll_worker(&mut self) {
        let Some(worker) = &self.worker else {
            return;
        };
        let Ok(done) = worker.try_recv() else {
            return;
        };
        self.worker = None;
        match done {
            Done::Code(Ok(code)) => {
                let (send, receive) = channel();
                let waiting = code.clone();
                std::thread::spawn(move || {
                    let _ = send.send(Done::Connected(finish_sign_in(waiting)));
                });
                self.worker = Some(receive);
                self.step = Step::Waiting {
                    code,
                    copied: false,
                };
            }
            Done::Code(Err(e)) => self.step = Step::Failed(e),
            Done::Connected(Err(Failure {
                error,
                unsaved: Some(unsaved),
            })) => self.step = Step::NotSaved { error, unsaved },
            Done::Connected(Err(Failure { error, .. })) => self.step = Step::Failed(error),
            Done::Connected(Ok(account)) => {
                self.account = Some(Ok(Some(account)));
                self.step = Step::Idle;
            }
        }
    }

    /// Try again after only saving failed: the same token, no new sign-in.
    fn save_again(&mut self, unsaved: Unsaved) {
        let (send, receive) = channel();
        std::thread::spawn(move || {
            let _ = send.send(Done::Connected(keep(unsaved)));
        });
        self.worker = Some(receive);
        self.step = Step::Starting;
    }

    fn connect(&mut self) {
        let (send, receive) = channel();
        std::thread::spawn(move || {
            let _ = send.send(Done::Code(start_sign_in()));
        });
        self.worker = Some(receive);
        self.step = Step::Starting;
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        self.poll_worker();
        if self.worker.is_some() {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
        let account = self.account.get_or_insert_with(load_account).clone();
        let mut connect = false;
        let mut save_again = None;
        let mut disconnect_now = false;
        let open = crate::app::dialog(ctx, "github", &tr("github-title"), |ui| {
            ui.set_max_width(520.0);
            match &account {
                Err(e) => {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
                Ok(Some(account)) if !self.disconnect_asked => {
                    ui.label(tr_args(
                        "github-connected",
                        &[("login", account.login.as_str().into())],
                    ));
                    ui.label(tr("github-connected-hint"));
                    ui.add_space(8.0);
                    self.download_part(ui);
                    #[cfg(feature = "mcp")]
                    self.restore.show(ui);
                    // Apart from the actions above, so a click on them never
                    // lands on it after the content changes (U-123).
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(crate::style::DANGER_GAP);
                    if ui
                        .add(crate::style::danger_button(ui, &tr("github-disconnect")))
                        .clicked()
                    {
                        self.disconnect_asked = true;
                    }
                }
                Ok(Some(_)) => {
                    ui.label(tr("github-disconnect-confirm"));
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add(crate::style::danger_button(ui, &tr("github-disconnect")))
                            .clicked()
                        {
                            disconnect_now = true;
                        }
                        if ui.button(tr("github-back")).clicked() {
                            self.disconnect_asked = false;
                        }
                    });
                }
                Ok(None) => self.not_connected(ui, &mut connect, &mut save_again),
            }
        });
        if !open {
            self.open = false;
            self.disconnect_asked = false;
        }
        if connect {
            self.connect();
        }
        if let Some(unsaved) = save_again {
            self.save_again(unsaved);
        }
        if disconnect_now {
            self.disconnect_asked = false;
            match disconnect() {
                Ok(()) => {
                    self.disconnected = true;
                    self.account = Some(Ok(None));
                }
                Err(e) => self.account = Some(Err(e)),
            }
        }
    }

    /// Seznam repozitářů s hledáním a výběrem, průběh po repozitářích.
    fn download_part(&mut self, ui: &mut egui::Ui) {
        #[cfg(feature = "mcp")]
        if !self.progress.is_empty() {
            ui.strong(tr("download-progress"));
            for p in &self.progress {
                use crate::downloads::Step;
                let name = p.repository.as_str();
                let line = match &p.step {
                    Step::Waiting => tr_args("download-waiting", &[("repository", name.into())]),
                    Step::Running => tr_args("download-running", &[("repository", name.into())]),
                    Step::Done => tr_args("download-done", &[("repository", name.into())]),
                    Step::Exists => tr_args("download-exists", &[("repository", name.into())]),
                    Step::Failed(e) => tr_args(
                        "download-failed",
                        &[("repository", name.into()), ("reason", e.as_str().into())],
                    ),
                };
                ui.label(line);
            }
            ui.separator();
        }
        let Some(choice) = &mut self.download else {
            if ui.button(tr("download-open")).clicked() {
                let (send, receive) = channel();
                std::thread::spawn(move || {
                    let read = (|| {
                        let token = crate::vault::open()
                            .and_then(|v| v.get(github::TOKEN_ITEM))
                            .ok()
                            .flatten()
                            .and_then(|t| String::from_utf8(t).ok())
                            .ok_or_else(|| tr("github-token-missing"))?;
                        let http = github::Ureq::default();
                        let repos = github::own_repos(&http, &token).map_err(|e| e.to_string())?;
                        Ok(not_service(&http, &token, repos))
                    })();
                    let _ = send.send(read);
                });
                self.download = Some(DownloadChoice {
                    worker: Some(receive),
                    ..DownloadChoice::default()
                });
            }
            return;
        };
        if let Some(read) = choice.worker.as_ref().and_then(|w| w.try_recv().ok()) {
            choice.repos = Some(read);
            choice.worker = None;
        }
        ui.strong(tr("download-title"));
        ui.label(tr("download-intro"));
        match &choice.repos {
            None => {
                ui.ctx().request_repaint_after(Duration::from_millis(300));
                ui.horizontal(|ui| {
                    crate::app::busy(ui);
                    ui.label(tr("download-reading"));
                });
            }
            Some(Err(e)) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    tr_args("download-read-failed", &[("reason", e.as_str().into())]),
                );
            }
            Some(Ok(repos)) => {
                ui.horizontal(|ui| {
                    ui.label(tr("download-search"));
                    ui.text_edit_singleline(&mut choice.search);
                });
                let wanted = choice.search.to_lowercase();
                crate::app::scroll_area(ui.ctx())
                    .max_height(240.0)
                    .show(ui, |ui| {
                        for repo in repos
                            .iter()
                            .filter(|r| r.full_name.to_lowercase().contains(&wanted))
                        {
                            let mut on = choice.chosen.contains(&repo.full_name);
                            if ui.checkbox(&mut on, repo.full_name.as_str()).changed() {
                                if on {
                                    choice.chosen.insert(repo.full_name.clone());
                                } else {
                                    choice.chosen.remove(&repo.full_name);
                                }
                            }
                        }
                        if repos.is_empty() {
                            ui.label(tr("download-none"));
                        }
                    });
                let count = choice.chosen.len();
                let button =
                    egui::Button::new(tr_args("download-start", &[("count", count.into())]));
                if ui.add_enabled(count > 0, button).clicked() {
                    self.requested = Some(choice.chosen.iter().cloned().collect());
                    self.download = None;
                }
            }
        }
    }

    fn not_connected(
        &mut self,
        ui: &mut egui::Ui,
        connect: &mut bool,
        save_again: &mut Option<Unsaved>,
    ) {
        if self.disconnected {
            ui.label(tr("github-disconnected"));
            ui.hyperlink_to(tr("github-revoke"), github::REVOKE_URL);
            ui.add_space(8.0);
        }
        match &mut self.step {
            Step::Idle => {
                ui.label(tr("github-intro"));
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr("github-no-account"));
                    ui.hyperlink_to(tr("github-signup"), github::SIGNUP_URL);
                });
                ui.add_space(8.0);
                if ui.button(tr("github-connect")).clicked() {
                    *connect = true;
                }
            }
            Step::Starting => {
                ui.horizontal(|ui| {
                    crate::app::busy(ui);
                    ui.label(tr("github-starting"));
                });
            }
            Step::Waiting { code, copied } => {
                ui.label(tr("github-code-intro"));
                ui.add_space(4.0);
                ui.label(egui::RichText::new(&code.user_code).monospace().size(24.0));
                ui.add_space(4.0);
                if ui.button(tr("github-copy-open")).clicked() {
                    ui.ctx().copy_text(code.user_code.clone());
                    ui.ctx()
                        .open_url(egui::OpenUrl::new_tab(&code.verification_uri));
                    *copied = true;
                }
                if *copied {
                    ui.weak(tr("github-copied"));
                }
                ui.add_space(4.0);
                ui.label(tr("github-waiting"));
            }
            Step::Failed(e) => {
                ui.colored_label(ui.visuals().error_fg_color, e.as_str());
                if ui.button(tr("github-try-again")).clicked() {
                    *connect = true;
                }
            }
            Step::NotSaved { error, unsaved } => {
                ui.colored_label(ui.visuals().error_fg_color, error.as_str());
                if ui.button(tr("github-try-again")).clicked() {
                    *save_again = Some(unsaved.clone());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_token_that_was_not_saved_stays_for_try_again() {
        // U-122: a locked or missing keyring; Try again only saves again.
        let account = GithubAccount {
            id: 1,
            login: "someone".into(),
            name: None,
        };
        let unsaved = Unsaved {
            token: "token-1".into(),
            account,
        };
        let Err(failure) = keep_with(unsaved, |_| Err("keyring".into())) else {
            panic!("saving failed");
        };
        let kept = failure.unsaved.clone().expect("the token stays");
        assert_eq!(kept.token, "token-1");

        let mut panel = GithubPanel::default();
        let (send, receive) = channel();
        send.send(Done::Connected(Err(failure))).unwrap();
        panel.worker = Some(receive);
        panel.poll_worker();
        assert!(matches!(panel.step, Step::NotSaved { .. }));

        let again = keep_with(kept, |u| {
            assert_eq!(u.token, "token-1");
            Ok(())
        });
        assert!(again.is_ok());
    }

    use super::*;

    fn draw(panel: &mut GithubPanel, account: Option<GithubAccount>) -> String {
        let ctx = egui::Context::default();
        crate::i18n::apply(Some("cs"));
        panel.open = true;
        panel.account = Some(Ok(account));
        #[cfg(feature = "mcp")]
        {
            panel.restore.off = true;
        }
        let mut texts = String::new();
        // The first frame only measures the dialog.
        let _ = ctx.run(egui::RawInput::default(), |ctx| panel.show(ctx));
        let output = ctx.run(egui::RawInput::default(), |ctx| panel.show(ctx));
        for shape in output.shapes {
            if let egui::Shape::Text(text) = shape.shape {
                texts.push_str(text.galley.text());
                texts.push('\n');
            }
        }
        texts
    }

    #[cfg(feature = "mcp")]
    #[test]
    fn service_repository_is_not_offered_for_download() {
        struct Hub;
        impl github::Http for Hub {
            fn send(
                &self,
                _: &str,
                url: &str,
                _: Option<&str>,
                _: Option<&serde_json::Value>,
            ) -> Result<(u16, String), String> {
                if url.ends_with("/jan/boxmybot-settings/contents/boxmybot-backup.json") {
                    return Ok((200, r#"{"content": "e30="}"#.into()));
                }
                Ok((404, "{}".into()))
            }
        }
        let repo = |name: &str| github::Repo {
            name: name.into(),
            full_name: format!("jan/{name}"),
            private: true,
            clone_url: String::new(),
            owner: github::Owner {
                id: 1,
                login: "jan".into(),
            },
            default_branch: "main".into(),
        };
        let left = not_service(
            &Hub,
            "t",
            vec![
                repo("web"),
                repo("boxmybot-settings"),
                repo("boxmybot-settings-old"),
            ],
        );
        let names: Vec<_> = left.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["web", "boxmybot-settings-old"]);
    }

    #[test]
    fn without_account_explains_and_offers_to_connect() {
        let texts = draw(&mut GithubPanel::default(), None);
        assert!(texts.contains(&tr("github-connect")), "{texts}");
        assert!(texts.contains(&tr("github-signup")), "{texts}");
    }

    #[test]
    fn waiting_shows_the_code_with_copy_and_open() {
        let mut panel = GithubPanel {
            step: Step::Waiting {
                code: DeviceCode {
                    device_code: "d".into(),
                    user_code: "WDJB-MJHT".into(),
                    verification_uri: "https://github.com/login/device".into(),
                    expires_in: 900,
                    interval: 5,
                },
                copied: false,
            },
            ..GithubPanel::default()
        };
        let texts = draw(&mut panel, None);
        assert!(texts.contains("WDJB-MJHT"), "{texts}");
        assert!(texts.contains(&tr("github-copy-open")), "{texts}");
    }

    #[test]
    fn connected_shows_login_and_disconnect() {
        let account = GithubAccount {
            id: 1,
            login: "jan".into(),
            name: None,
        };
        let texts = draw(&mut GithubPanel::default(), Some(account));
        assert!(texts.contains("jan"), "{texts}");
        assert!(texts.contains(&tr("github-disconnect")), "{texts}");
    }
}
