//! Diagnostics "Zkontrolovat, že vše funguje" (spec features/app/diagnostics.md,
//! ui/R5, ui/R10). The order of steps, what depends on what and the text for
//! AI are here and testable without Linux; the steps themselves are a
//! [`Probe`] (the real one in the core).

use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};

use crate::i18n::tr;

/// Detail of a browser step nobody finished; shown as skipped.
pub const NOT_CLICKED: &str = "the test page was not opened";
/// Detail of the screenshot without the add-on Prohlížeč; shown as skipped,
/// not a failure (`addons/R4`).
pub const BROWSER_NOT_INSTALLED: &str = "the browser add-on is not installed";
/// Detail of the browser steps while the add-on Prohlížeč is being
/// installed; shown as skipped without waiting (spec features/app/addons.md
/// §Diagnostika).
pub const BROWSER_INSTALLING: &str = "the browser add-on is being installed";
/// Detail of the agent step before any agent connected; shown as skipped.
pub const NOT_CONNECTED: &str = "no agent has connected yet";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Step {
    Linux,
    Files,
    Command,
    WebServer,
    Internet,
    AllowedDomain,
    DeniedDomain,
    UserBrowser,
    Agent,
}

pub const STEPS: [Step; 9] = [
    Step::Linux,
    Step::Files,
    Step::Command,
    Step::WebServer,
    Step::Internet,
    Step::AllowedDomain,
    Step::DeniedDomain,
    Step::UserBrowser,
    Step::Agent,
];

impl Step {
    pub fn name(self) -> String {
        match self {
            Self::Linux => tr("diag-step-linux"),
            Self::Files => tr("diag-step-files"),
            Self::Command => tr("diag-step-command"),
            Self::WebServer => tr("diag-step-web"),
            Self::Internet => tr("diag-step-internet"),
            Self::AllowedDomain => tr("diag-step-allowed"),
            Self::DeniedDomain => tr("diag-step-denied"),
            Self::UserBrowser => tr("diag-step-browser"),
            Self::Agent => tr("diag-step-agent"),
        }
    }

    /// Stable error code of the step's failure in the records.
    pub fn failure_code(self) -> &'static str {
        match self {
            Self::Linux => "step_linux_failed",
            Self::Files => "step_files_failed",
            Self::Command => "step_command_failed",
            Self::WebServer => "step_web_server_failed",
            Self::Internet => "step_internet_failed",
            Self::AllowedDomain => "step_allowed_domain_failed",
            Self::DeniedDomain => "step_denied_domain_failed",
            Self::UserBrowser => "step_user_browser_failed",
            Self::Agent => "step_agent_failed",
        }
    }

    /// What the user does when the step fails.
    pub fn advice(self) -> String {
        match self {
            Self::Linux => tr("diag-advice-linux"),
            Self::Files => tr("diag-advice-files"),
            Self::Command => tr("diag-advice-command"),
            Self::WebServer => tr("diag-advice-web"),
            Self::Internet => tr("diag-advice-internet"),
            Self::AllowedDomain => tr("diag-advice-allowed"),
            Self::DeniedDomain => tr("diag-advice-denied"),
            Self::UserBrowser => tr("diag-advice-browser"),
            Self::Agent => tr("diag-advice-agent"),
        }
    }

    /// The step that must succeed before this one.
    fn needs(self) -> Option<Step> {
        match self {
            Self::Linux | Self::Internet | Self::Agent => None,
            Self::AllowedDomain => Some(Self::Internet),
            Self::UserBrowser => Some(Self::WebServer),
            _ => Some(Self::Linux),
        }
    }
}

/// What a failed step tells the user.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    /// Czech, what to do.
    pub advice: String,
    /// Technical detail under „Podrobnosti“ and the text for AI.
    pub detail: String,
    /// The add-on whose check or installation failed; Opravit installs it
    /// again (spec features/app/repair.md §Tlačítko Opravit).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addon: Option<String>,
}

impl Failure {
    pub fn new(step: Step, detail: impl Into<String>) -> Self {
        Self {
            advice: step.advice(),
            detail: detail.into(),
            addon: None,
        }
    }
}

/// What Opravit does at a failed step (`repair/R3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Repair {
    /// The system part of Linux is made again.
    SystemPart,
    /// The add-on is uninstalled and installed again.
    Addon(String),
}

impl Step {
    /// `None` where the cause is outside the app: only advice stays.
    pub fn repair(self, failure: &Failure) -> Option<Repair> {
        match self {
            Self::Linux | Self::Files | Self::Command => Some(Repair::SystemPart),
            Self::WebServer => failure.addon.clone().map(Repair::Addon),
            Self::Internet
            | Self::AllowedDomain
            | Self::DeniedDomain
            | Self::UserBrowser
            | Self::Agent => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Running,
    Ok,
    Failed(Failure),
    /// Skipped for a failed earlier step, or not finished (no click).
    Skipped(String),
    /// Deliberately not checked: the add-on is not installed. Running the
    /// check again changes nothing, so it does not count as unverified (U-174).
    NotInstalled(String),
}

/// Steps the summary counts as not verified: not those that passed, still
/// run, or check an add-on that is not installed (U-16, U-174).
pub fn unverified_count(results: &[(Step, Outcome)]) -> usize {
    results
        .iter()
        .filter(|(_, o)| !matches!(o, Outcome::Ok | Outcome::Running | Outcome::NotInstalled(_)))
        .count()
}

/// Steps not checked because an add-on is not installed.
pub fn not_installed_count(results: &[(Step, Outcome)]) -> usize {
    results
        .iter()
        .filter(|(_, o)| matches!(o, Outcome::NotInstalled(_)))
        .count()
}

pub type Pending<'a> = Pin<Box<dyn Future<Output = Result<(), Failure>> + Send + 'a>>;

/// The work of each step.
pub trait Probe: Send + Sync {
    fn step(&self, step: Step) -> Pending<'_>;
}

/// Runs every step in order; `report` gets each change at once.
pub async fn run(probe: &dyn Probe, mut report: impl FnMut(Step, Outcome) + Send) -> bool {
    let mut done: Vec<(Step, bool)> = Vec::new();
    for step in STEPS {
        if let Some(needed) = step.needs()
            && done.iter().any(|(s, ok)| *s == needed && !ok)
        {
            let why = crate::i18n::tr_args("diag-skipped", &[("step", needed.name().into())]);
            report(step, Outcome::Skipped(why));
            done.push((step, false));
            continue;
        }
        report(step, Outcome::Running);
        let result = probe.step(step).await;
        let ok = result.is_ok()
            || matches!(&result, Err(f) if f.detail == BROWSER_NOT_INSTALLED || f.detail == BROWSER_INSTALLING);
        report(
            step,
            match result {
                Ok(()) => Outcome::Ok,
                Err(f) if f.detail == NOT_CLICKED => {
                    Outcome::Skipped(tr("diag-browser-not-clicked"))
                }
                Err(f) if f.detail == NOT_CONNECTED => Outcome::Skipped(tr("diag-advice-agent")),
                Err(f) if f.detail == BROWSER_NOT_INSTALLED => {
                    Outcome::NotInstalled(tr("diag-browser-not-installed"))
                }
                Err(f) if f.detail == BROWSER_INSTALLING => Outcome::Skipped(crate::i18n::tr_args(
                    "diag-addon-installing",
                    &[("addon", tr("addon-browser-name").into())],
                )),
                Err(f) => {
                    // Written once here, where the failure is handled (U-76).
                    crate::events::error("diagnostics", step.failure_code())
                        .detail(&f.detail)
                        .send();
                    Outcome::Failed(f)
                }
            },
        );
        done.push((step, ok));
    }
    // A skipped browser step (nobody clicked) and no agent yet are not
    // failures of a healthy computer (criterion 1).
    done.iter()
        .all(|(step, ok)| *ok || matches!(step, Step::UserBrowser | Step::Agent))
}

/// The progress the window shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub results: Vec<(Step, Outcome)>,
    /// Address of the test page for Otevřít zkušební stránku.
    pub url: Option<String>,
    /// `Some(all passed)` at the end.
    pub finished: Option<bool>,
    /// Text for AI, when something failed.
    pub ai_text: Option<String>,
    /// Not run, the user stopped all work (§Zastavená práce).
    #[serde(default)]
    pub work_stopped: bool,
}

impl Report {
    pub fn set(&mut self, step: Step, outcome: Outcome) {
        match self.results.iter_mut().find(|(s, _)| *s == step) {
            Some(found) => found.1 = outcome,
            None => self.results.push((step, outcome)),
        }
    }

    pub fn running(&self) -> bool {
        !self.results.is_empty() && self.finished.is_none()
    }
}

/// What the text for AI says about the computer.
#[derive(Debug, Clone, Default)]
pub struct Environment {
    pub app_version: String,
    pub system: String,
    pub memory_mb: u64,
    pub cpus: usize,
    pub antivirus: Option<String>,
    /// The user profile, replaced by `%USERPROFILE%` (`ui/R10`).
    pub profile: Option<String>,
    /// The user name, never in the text.
    pub user: Option<String>,
}

/// Text for AI: failed steps, versions, memory, antivirus; never secrets,
/// tokens, names of projects, the user name or content of files.
pub fn ai_text(results: &[(Step, Outcome)], env: &Environment) -> String {
    let mut out = String::from("BoxMyBot diagnostics failed.\n");
    out.push_str(&format!(
        "App {}; system {}; memory of Linux {} MB; {} CPU cores; antivirus {}\n",
        env.app_version,
        env.system,
        env.memory_mb,
        env.cpus,
        env.antivirus.as_deref().unwrap_or("unknown")
    ));
    for (step, outcome) in results {
        let line = match outcome {
            Outcome::Ok => "ok".to_owned(),
            Outcome::Running => "not finished".to_owned(),
            Outcome::Skipped(why) => format!("skipped: {why}"),
            Outcome::NotInstalled(why) => format!("not installed: {why}"),
            Outcome::Failed(f) => format!("FAILED: {} ({})", f.advice, f.detail),
        };
        out.push_str(&format!("- {step:?}: {line}\n"));
    }
    clean(&out, env)
}

fn clean(text: &str, env: &Environment) -> String {
    let mut text = text.to_owned();
    if let Some(profile) = env.profile.as_deref().filter(|p| !p.is_empty()) {
        text = text.replace(profile, "%USERPROFILE%");
        text = text.replace(&profile.replace('\\', "/"), "%USERPROFILE%");
    }
    if let Some(user) = env.user.as_deref().filter(|u| u.len() >= 2) {
        text = text.replace(user, "<user>");
    }
    text
}

/// Line for `--test`.
pub fn console_line(step: Step, outcome: &Outcome) -> Option<String> {
    let name = step.name();
    Some(match outcome {
        Outcome::Running => return None,
        Outcome::Ok => format!("[ OK ] {name}"),
        Outcome::Skipped(why) | Outcome::NotInstalled(why) => format!("[ -- ] {name}: {why}"),
        Outcome::Failed(f) => {
            format!("[CHYBA] {name}: {}\n        {}", f.advice, f.detail)
        }
    })
}

#[cfg(feature = "mcp")]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_has_its_own_failure_code() {
        let codes: std::collections::BTreeSet<_> = STEPS.iter().map(|s| s.failure_code()).collect();
        assert_eq!(codes.len(), STEPS.len());
        assert!(
            codes
                .iter()
                .all(|c| c.chars().all(|ch| ch.is_ascii_lowercase() || ch == '_'))
        );
    }
    use std::collections::HashMap;

    struct Fake(HashMap<Step, Result<(), Failure>>);

    impl Probe for Fake {
        fn step(&self, step: Step) -> Pending<'_> {
            let result = self.0.get(&step).cloned().unwrap_or(Ok(()));
            Box::pin(async move { result })
        }
    }

    fn finished(fake: Fake) -> (bool, Vec<(Step, Outcome)>) {
        let mut seen = Vec::new();
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let ok = rt.block_on(run(&fake, |s, o| {
            if o != Outcome::Running {
                seen.push((s, o));
            }
        }));
        (ok, seen)
    }

    #[test]
    fn healthy_computer_passes_every_step() {
        // Criterion 1.
        let (ok, seen) = finished(Fake(HashMap::new()));
        assert!(ok);
        assert_eq!(seen.len(), STEPS.len());
        assert!(seen.iter().all(|(_, o)| *o == Outcome::Ok));
    }

    /// addons.md AK 13 (U-156): while the add-on Prohlížeč is being
    /// installed both browser steps are skipped with its text, no failure.
    #[test]
    fn the_browser_steps_are_skipped_while_the_add_on_is_installed() {
        let installing = |step| (step, Err(Failure::new(step, BROWSER_INSTALLING)));
        let (ok, seen) = finished(Fake(HashMap::from([
            installing(Step::WebServer),
            installing(Step::UserBrowser),
        ])));
        assert!(ok);
        let text = crate::i18n::tr_args(
            "diag-addon-installing",
            &[("addon", tr("addon-browser-name").into())],
        );
        // The Czech text is the one of the spec.
        assert!(
            include_str!("../locales/cs/app.ftl").contains(
                "diag-addon-installing = Doplněk { $addon } se právě instaluje; po dokončení spusťte kontrolu znovu."
            )
        );
        for step in [Step::WebServer, Step::UserBrowser] {
            let outcome = &seen.iter().find(|(x, _)| *x == step).unwrap().1;
            assert_eq!(outcome, &Outcome::Skipped(text.clone()), "{step:?}");
        }
    }

    #[test]
    fn missing_browser_add_on_is_not_counted_as_unverified() {
        // U-174: checking again would not change a step of an add-on that is
        // not installed, so the summary must not ask for it.
        let missing = Failure::new(Step::WebServer, BROWSER_NOT_INSTALLED);
        let (ok, seen) = finished(Fake(HashMap::from([(Step::WebServer, Err(missing))])));
        assert!(ok);
        let web = &seen
            .iter()
            .rev()
            .find(|(s, _)| *s == Step::WebServer)
            .unwrap()
            .1;
        assert!(matches!(web, Outcome::NotInstalled(_)), "{web:?}");
        let last: Vec<(Step, Outcome)> = STEPS
            .iter()
            .filter_map(|s| seen.iter().rev().find(|(x, _)| x == s).cloned())
            .collect();
        assert_eq!(unverified_count(&last), 0);
        assert_eq!(not_installed_count(&last), 1);
    }

    #[test]
    fn skipped_for_a_failure_still_counts_as_unverified() {
        let results = vec![
            (Step::Linux, Outcome::Ok),
            (Step::AllowedDomain, Outcome::Skipped("x".into())),
            (Step::WebServer, Outcome::NotInstalled("y".into())),
        ];
        assert_eq!(unverified_count(&results), 1);
        assert_eq!(not_installed_count(&results), 1);
    }

    #[test]
    fn without_internet_allowed_domain_is_skipped_others_finish() {
        // Criterion 2.
        let fail = Failure::new(Step::Internet, "connect: timed out");
        let (ok, seen) = finished(Fake(HashMap::from([(Step::Internet, Err(fail))])));
        assert!(!ok);
        let of = |s| seen.iter().find(|(x, _)| *x == s).unwrap().1.clone();
        assert!(matches!(of(Step::Internet), Outcome::Failed(f) if f.advice.contains("internet")));
        assert!(matches!(of(Step::AllowedDomain), Outcome::Skipped(_)));
        assert_eq!(of(Step::DeniedDomain), Outcome::Ok);
        assert_eq!(of(Step::Agent), Outcome::Ok);
    }

    #[test]
    fn failed_linux_skips_what_needs_it() {
        let fail = Failure::new(Step::Linux, "qemu: exit 1");
        let (_, seen) = finished(Fake(HashMap::from([(Step::Linux, Err(fail))])));
        for step in [
            Step::Files,
            Step::Command,
            Step::WebServer,
            Step::UserBrowser,
        ] {
            assert!(
                seen.iter()
                    .any(|(s, o)| *s == step && matches!(o, Outcome::Skipped(_)))
            );
        }
        assert!(
            seen.iter()
                .any(|(s, o)| *s == Step::Internet && *o == Outcome::Ok)
        );
    }

    #[test]
    fn text_for_ai_hides_the_user() {
        // Criterion 4.
        let env = Environment {
            app_version: "0.1.0".into(),
            system: "Windows 11".into(),
            profile: Some(r"C:\Users\novakova".into()),
            user: Some("novakova".into()),
            ..Default::default()
        };
        let fail = Failure::new(Step::Files, r"cannot read C:\Users\novakova\AppData\x");
        let text = ai_text(&[(Step::Files, Outcome::Failed(fail))], &env);
        assert!(text.contains(r"%USERPROFILE%\AppData"), "{text}");
        assert!(!text.contains("novakova"), "{text}");
    }
}

/// What `--test` prints before the welcome screen is passed (spec
/// features/app/diagnostics.md, `ui/R11`).
pub const SETUP_FIRST: &str = "Finish setup in the BoxMyBot window first.";

/// `--test` runs only after the user agreed on the welcome screen (`ui/R11`).
pub fn test_allowed(setup_finished: bool) -> Result<(), &'static str> {
    if setup_finished {
        Ok(())
    } else {
        Err(SETUP_FIRST)
    }
}

#[cfg(test)]
mod setup_gate_tests {
    use super::*;

    #[test]
    fn the_test_does_not_run_before_the_welcome_screen_is_passed() {
        assert_eq!(
            test_allowed(false),
            Err("Finish setup in the BoxMyBot window first.")
        );
        assert_eq!(test_allowed(true), Ok(()));
    }
}
