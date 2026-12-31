//! Window of the guide for connecting agents (spec features/mcp/connection.md
//! §Návod v okně); the logic is in `agent_setup`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::window_watch::Reading;

use eframe::egui;

use crate::agent_setup::{self, Agent, CodexSetup, CodexState, Connection};
use crate::agents;
use crate::i18n::{tr, tr_args};

const REFRESH: Duration = Duration::from_secs(1);

#[derive(Debug, Default)]
enum Page {
    #[default]
    Closed,
    Choice,
    /// Guides of the chosen agents, one after another.
    Guide(usize, Box<Guide>),
}

#[derive(Debug)]
struct Guide {
    /// Only Codex has a block to paste.
    text: Option<CodexSetup>,
    /// „Zobrazit nastavení“ when it is already set.
    show_block: bool,
    file: PathBuf,
    /// Seconds since 1970.
    since: u64,
    read: Reading,
    connection: Connection,
    copied: bool,
    /// Where the extension was saved.
    extension: Option<PathBuf>,
    /// Shown right under the button it belongs to.
    error: Option<(Place, String)>,
}

/// Where in the guide something failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Connection,
    Extension,
    Copy,
    Open,
}

#[derive(Debug, Default)]
pub struct AgentSetup {
    page: Page,
    /// In the order of `Agent::ALL`.
    chosen: [bool; 2],
}

fn home() -> Result<PathBuf, String> {
    directories::UserDirs::new()
        .map(|user| user.home_dir().to_owned())
        .ok_or_else(|| tr("home-not-found"))
}

fn codex_text() -> Result<CodexSetup, String> {
    let local = crate::paths::dir(crate::paths::Kind::LocalData).map_err(|e| e.to_string())?;
    let connector = agent_setup::connector_copy(&local);
    Ok(agent_setup::codex_setup(&home()?, &connector))
}

impl Guide {
    fn new(agent: Agent) -> Result<Self, String> {
        let since = agents::now();
        Ok(Self {
            text: match agent {
                Agent::Claude => None,
                Agent::Codex => Some(codex_text()?),
            },
            show_block: false,
            file: agent_setup::codex_file(&home()?),
            since,
            read: Reading::now(),
            connection: connection(agent, since)?,
            copied: false,
            extension: None,
            error: None,
        })
    }
}

fn connection(agent: Agent, since: u64) -> Result<Connection, String> {
    let clients = agents::load()?;
    let now = agents::now();
    Ok(agent_setup::connection(agent, &clients, since, now))
}

/// Saves the extension among the downloaded files and shows it there. It is
/// not opened: Claude in Windows does not register the file type.
fn save_extension() -> Result<PathBuf, String> {
    let user = directories::UserDirs::new().ok_or_else(|| tr("home-not-found"))?;
    let dir = user.download_dir().unwrap_or(user.home_dir());
    let target = dir.join(agent_setup::EXTENSION_FILE);
    agent_setup::write_extension(&target, &agent_setup::installed_connector()?)?;
    crate::app::show_in_folder(&target).map_err(|e| {
        tr_args(
            "agent-setup-extension-not-shown",
            &[
                ("path", target.display().to_string().into()),
                ("reason", e.to_string().into()),
            ],
        )
    })?;
    Ok(target)
}

/// Opens the settings in a text editor; the app never creates the file.
/// Notepad offers to create a missing one, other editors do not.
fn open_settings(file: &Path) -> Result<(), String> {
    let found = if cfg!(windows) {
        file.parent().is_some_and(Path::is_dir)
    } else {
        file.is_file()
    };
    if !found {
        return Err(tr_args(
            "agent-setup-file-missing",
            &[("path", file.display().to_string().into())],
        ));
    }
    let mut command = std::process::Command::new(if cfg!(windows) {
        "notepad"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    });
    if cfg!(target_os = "macos") {
        command.arg("-t");
    }
    let mut child = command.arg(file).spawn().map_err(|e| e.to_string())?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

impl AgentSetup {
    pub fn open(&mut self) {
        self.page = Page::Choice;
        if self.chosen == [false; 2] {
            self.chosen[0] = true;
        }
    }

    fn agents(&self) -> Vec<Agent> {
        let chosen = Agent::ALL.into_iter().zip(self.chosen);
        chosen.filter(|(_, on)| *on).map(|(a, _)| a).collect()
    }

    /// Draws the guide; an error that does not let a page open is returned.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<String> {
        if matches!(self.page, Page::Closed) {
            return None;
        }
        let chosen = self.agents();
        let last = match &self.page {
            Page::Guide(i, _) => *i + 1 >= chosen.len(),
            _ => false,
        };
        let title = match &self.page {
            Page::Guide(i, _) => {
                tr_args("agent-setup-title", &[("agent", chosen[*i].name().into())])
            }
            _ => tr("agent-setup-choice"),
        };
        let (mut close, mut back, mut next) = (false, false, false);
        let in_guide = matches!(self.page, Page::Guide(..));
        let (page, choices) = (&mut self.page, &mut self.chosen);
        let dismissed = crate::app::dialog_with(
            ctx,
            "agent-setup",
            &title,
            |ui| match page {
                Page::Guide(i, guide) => show_guide(ui, chosen[*i], guide),
                _ => {
                    ui.label(tr("agent-setup-choice-text"));
                    for (agent, on) in Agent::ALL.into_iter().zip(choices) {
                        ui.checkbox(on, agent.name());
                    }
                    ui.add_space(6.0);
                    ui.weak(tr("agent-setup-terminal"));
                }
            },
            |ui| {
                if last {
                    close = ui.button(tr("agent-setup-done")).clicked();
                } else {
                    let button = egui::Button::new(tr("agent-setup-next"));
                    next = ui.add_enabled(!chosen.is_empty(), button).clicked();
                    close = ui.button(tr("agent-setup-skip")).clicked();
                }
                if in_guide {
                    back = ui.button(tr("agent-setup-back")).clicked();
                }
            },
        );
        if close || dismissed {
            self.page = Page::Closed;
            return None;
        }
        let target = match &self.page {
            Page::Guide(0, _) if back => {
                self.page = Page::Choice;
                return None;
            }
            Page::Guide(i, _) if back => i - 1,
            Page::Guide(i, _) if next => i + 1,
            Page::Choice if next => 0,
            _ => return None,
        };
        // The checkboxes may have changed in this frame.
        let agent = *self.agents().get(target)?;
        match Guide::new(agent) {
            Ok(guide) => {
                self.page = Page::Guide(target, Box::new(guide));
                None
            }
            Err(e) => {
                self.page = Page::Closed;
                Some(e)
            }
        }
    }
}

fn step(ui: &mut egui::Ui, number: &mut u32, text: &str) {
    ui.add_space(6.0);
    ui.strong(tr_args(
        "agent-setup-step",
        &[("number", (*number).into()), ("text", text.into())],
    ));
    *number += 1;
}

fn show_guide(ui: &mut egui::Ui, agent: Agent, guide: &mut Guide) {
    if guide.read.is_old(REFRESH) {
        guide.read = Reading::now();
        match connection(agent, guide.since) {
            Ok(connection) => guide.connection = connection,
            Err(e) => guide.error = Some((Place::Connection, e)),
        }
        // The user may have edited the file meanwhile (`mcp/R2`).
        if guide.text.is_some()
            && let Ok(text) = codex_text()
        {
            guide.text = Some(text);
        }
    }
    // On top: seen without scrolling the moment the agent connects.
    show_connection(ui, agent, guide);
    show_error(ui, guide, Place::Connection);
    ui.separator();
    let mut number = 1;
    if agent == Agent::Claude {
        step(ui, &mut number, &tr("agent-setup-claude-extension"));
        ui.label(tr("agent-setup-claude-extension-text"));
        if ui.button(tr("agent-setup-save-extension")).clicked() {
            match save_extension() {
                Ok(path) => (guide.extension, guide.error) = (Some(path), None),
                Err(e) => guide.error = Some((Place::Extension, e)),
            }
        }
        show_error(ui, guide, Place::Extension);
        if let Some(path) = &guide.extension {
            ui.weak(tr_args(
                "agent-setup-extension-saved",
                &[("path", path.display().to_string().into())],
            ));
        }
        for text in [
            tr("agent-setup-install-settings"),
            tr("agent-setup-install-extensions"),
            tr("agent-setup-install-file"),
            tr("agent-setup-install-confirm"),
        ] {
            ui.label(format!("• {text}"));
        }
    }
    if agent == Agent::Codex {
        codex_steps(ui, &mut number, guide);
    }
    step(ui, &mut number, &tr("agent-setup-restart"));
    ui.label(tr_args(
        "agent-setup-restart-text",
        &[("agent", agent.name().into())],
    ));
    ui.separator();
    ui.strong(tr("agent-setup-know"));
    for text in [
        tr("agent-setup-know-project"),
        tr("agent-setup-know-tools"),
        tr("agent-setup-know-outside"),
        tr("agent-setup-know-liability"),
    ] {
        ui.label(format!("• {text}"));
    }
    ui.weak(match agent {
        Agent::Claude => tr("agent-setup-remove-claude"),
        Agent::Codex => tr("agent-setup-remove-codex"),
    });
}

fn show_error(ui: &mut egui::Ui, guide: &Guide, place: Place) {
    if let Some((at, e)) = &guide.error
        && *at == place
    {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
}

/// The block with the connection for the settings of Codex; the file is
/// only read (`mcp/R2`, `mcp/R20`).
fn codex_steps(ui: &mut egui::Ui, number: &mut u32, guide: &mut Guide) {
    let Some(setup) = guide.text.clone() else {
        return;
    };
    let path = guide.file.display().to_string();
    match &setup.state {
        CodexState::Configured => {
            ui.strong(format!("✔ {}", tr("agent-setup-codex-done")));
            ui.toggle_value(&mut guide.show_block, tr("agent-setup-codex-show"));
            if !guide.show_block {
                return;
            }
        }
        CodexState::Differs { table, keys } => {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                tr_args(
                    "agent-setup-codex-differs",
                    &[
                        ("path", path.as_str().into()),
                        ("keys", keys.join(", ").into()),
                    ],
                ),
            );
            ui.label(tr("agent-setup-codex-current"));
            egui::Frame::group(ui.style()).show(ui, |ui| {
                for line in table.lines() {
                    let key = line.split('=').next().unwrap_or("").trim();
                    let text = egui::RichText::new(line).monospace();
                    if keys.iter().any(|k| k == key) {
                        ui.label(text.color(ui.visuals().warn_fg_color).strong());
                    } else {
                        ui.label(text);
                    }
                }
            });
        }
        CodexState::Invalid { line } => {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr_args(
                    "agent-setup-codex-invalid",
                    &[("path", path.as_str().into()), ("line", (*line).into())],
                ),
            );
        }
        CodexState::Unreadable(reason) => {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr_args(
                    "agent-setup-codex-unreadable",
                    &[
                        ("path", path.as_str().into()),
                        ("reason", reason.as_str().into()),
                    ],
                ),
            );
        }
        CodexState::Missing => {}
    }
    step(ui, number, &tr("agent-setup-codex-copy"));
    ui.label(tr("agent-setup-codex-copy-text"));
    egui::Frame::group(ui.style()).show(ui, |ui| {
        let text = egui::RichText::new(&setup.block).monospace();
        ui.add(egui::Label::new(text).extend());
    });
    ui.horizontal_wrapped(|ui| {
        if ui.button(tr("agent-setup-copy")).clicked() {
            ui.ctx().copy_text(setup.block.clone());
            (guide.copied, guide.error) = (true, None);
        }
        if guide.copied {
            ui.label(format!("✔ {}", tr("agent-setup-copied")));
        }
    });
    show_error(ui, guide, Place::Copy);
    step(ui, number, &tr("agent-setup-paste"));
    ui.label(match setup.state {
        CodexState::Differs { .. } | CodexState::Configured => tr("agent-setup-paste-replace"),
        _ => tr("agent-setup-paste-text"),
    });
    if cfg!(windows) {
        ui.label(tr("agent-setup-paste-notepad"));
    }
    ui.monospace(path);
    if ui.button(tr("agent-setup-open-file")).clicked() {
        guide.error = open_settings(&guide.file).err().map(|e| (Place::Open, e));
    }
    show_error(ui, guide, Place::Open);
}

/// Whether the agent of the guide has connected (`mcp/R4`).
fn show_connection(ui: &mut egui::Ui, agent: Agent, guide: &mut Guide) {
    let when = |at| agents::ago(at, agents::now());
    match &guide.connection {
        Connection::Waiting => {
            ui.label(tr("agent-setup-waiting"));
        }
        Connection::Late => {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                tr_args("agent-setup-late", &[("agent", agent.name().into())]),
            );
            if ui.button(tr("agent-setup-again")).clicked() {
                guide.since = agents::now();
                guide.connection = Connection::Waiting;
            }
        }
        Connection::Connected(client) => {
            ui.strong(format!(
                "✔ {}",
                tr_args(
                    "agent-setup-connected",
                    &[
                        ("agent", client.display_name().into()),
                        ("when", when(client.last_seen_at).into()),
                    ],
                )
            ));
        }
        Connection::Other(client) => {
            ui.label(tr_args(
                "agent-setup-other",
                &[
                    ("agent", client.display_name().into()),
                    ("when", when(client.last_seen_at).into()),
                ],
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_guides_open_one_after_another() {
        let ctx = egui::Context::default();
        let mut setup = AgentSetup::default();
        assert!(setup.show(&ctx).is_none());
        setup.open();
        setup.chosen = [true, true];
        assert_eq!(setup.agents(), Agent::ALL);
        for (i, agent) in Agent::ALL.into_iter().enumerate() {
            let mut guide = Guide::new(agent).unwrap();
            for connection in [
                Connection::Waiting,
                Connection::Late,
                Connection::Other(agents::AgentClient::new("x", "1")),
            ] {
                guide.connection = connection;
                let _ = ctx.run(Default::default(), |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| show_guide(ui, agent, &mut guide));
                });
            }
            setup.page = Page::Guide(i, Box::new(guide));
            for _ in 0..2 {
                let _ = ctx.run(Default::default(), |ctx| {
                    assert!(setup.show(ctx).is_none());
                });
            }
            assert!(matches!(setup.page, Page::Guide(..)));
        }
    }

    /// Draws the open guide; returns the place of the text `find`.
    fn frame(
        ctx: &egui::Context,
        setup: &mut AgentSetup,
        events: Vec<egui::Event>,
        find: &str,
    ) -> Option<egui::Pos2> {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 640.0),
            )),
            events,
            ..Default::default()
        };
        let output = ctx.run(input, |ctx| {
            assert!(setup.show(ctx).is_none());
        });
        output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(t) if t.galley.text() == find => {
                    Some(t.pos + t.galley.size() / 2.0)
                }
                _ => None,
            })
    }

    /// An error on top of the guide would be out of sight (U-30).
    #[test]
    fn error_is_next_to_its_button() {
        let ctx = egui::Context::default();
        let mut guide = Guide::new(Agent::Codex).unwrap();
        guide.error = Some((Place::Open, "broken".into()));
        let mut setup = AgentSetup {
            page: Page::Guide(0, Box::new(guide)),
            chosen: [false, true],
        };
        let open = tr("agent-setup-open-file");
        let mut place = |text: &str| {
            let _ = frame(&ctx, &mut setup, vec![], text);
            frame(&ctx, &mut setup, vec![], text)
        };
        let (button, error) = (place(&open), place("broken"));
        if let (Some(button), Some(error)) = (button, error) {
            let below = error.y - button.y;
            assert!(below > 0.0 && below < 40.0, "{below}");
        } else {
            panic!("{button:?} {error:?}");
        }
    }

    #[test]
    fn click_on_copy_is_not_lost() {
        let ctx = egui::Context::default();
        crate::style::apply(&ctx);
        let guide = Guide::new(Agent::Codex).unwrap();
        let mut setup = AgentSetup {
            page: Page::Guide(0, Box::new(guide)),
            chosen: [false, true],
        };
        let copy = tr("agent-setup-copy");
        let mut place = None;
        for _ in 0..4 {
            place = frame(&ctx, &mut setup, vec![], &copy);
        }
        let pos = place.unwrap();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(
            &ctx,
            &mut setup,
            vec![egui::Event::PointerMoved(pos)],
            &copy,
        );
        frame(&ctx, &mut setup, vec![button(true)], &copy);
        frame(&ctx, &mut setup, vec![button(false)], &copy);
        let Page::Guide(_, guide) = &setup.page else {
            panic!("the guide closed");
        };
        assert!(guide.copied);
    }
}
