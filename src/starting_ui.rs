//! The window while the core starts (spec ui.md §Spouštění, `ui/R17`): it
//! waits for the core and then becomes the usual window.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::{Duration, Instant};

use eframe::egui;

use crate::app::App;
use crate::backend::{Connection, CoreLink, connect_if_listening};
use crate::i18n::tr;
use crate::settings::Settings;
use crate::starting;

/// How often the window asks the core and reads its step.
const POLL: Duration = Duration::from_millis(300);

enum State {
    Waiting {
        settings: Settings,
        connected: Receiver<Result<Option<Connection>, String>>,
    },
    Failed(String),
    Ready(Box<App>),
    Gone,
}

pub struct StartingWindow {
    opened: Instant,
    dir: PathBuf,
    state: State,
}

impl StartingWindow {
    pub fn new(ctx: &egui::Context, dir: PathBuf, settings: Settings) -> Self {
        // The same look as the usual window after it (U-151).
        crate::app::apply_look(ctx, settings.theme);
        let (tx, rx) = std::sync::mpsc::channel();
        let (wait_dir, ctx2) = (dir.clone(), ctx.clone());
        std::thread::spawn(move || {
            let connected = loop {
                if let Some(connected) = connect_if_listening(&wait_dir) {
                    break connected;
                }
                if starting::read(&wait_dir).failed.is_some() {
                    return;
                }
                std::thread::sleep(POLL);
            };
            let _ = tx.send(connected);
            ctx2.request_repaint();
        });
        Self {
            opened: Instant::now(),
            dir,
            state: State::Waiting {
                settings,
                connected: rx,
            },
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let State::Waiting { connected, .. } = &self.state else {
            return;
        };
        let next = match connected.try_recv() {
            Ok(Ok(Some(connection))) => Some(Ok(connection)),
            Ok(Ok(None)) => {
                self.state = State::Gone;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            Ok(Err(e)) => Some(Err(e)),
            Err(TryRecvError::Empty) => None,
            // The waiting ended because the core reported a failure.
            Err(TryRecvError::Disconnected) => Some(Err(String::new())),
        };
        match next {
            Some(Ok(connection)) => {
                let State::Waiting { settings, .. } =
                    std::mem::replace(&mut self.state, State::Gone)
                else {
                    return;
                };
                let backend = Box::new(CoreLink::start(ctx, connection));
                self.state = State::Ready(Box::new(App::new(ctx, settings, backend)));
            }
            Some(Err(e)) => {
                let reported = starting::read(&self.dir).failed;
                self.state = State::Failed(reported.unwrap_or(e));
            }
            None => {}
        }
    }

    fn show(&mut self, ctx: &egui::Context) {
        let failed = match &self.state {
            State::Failed(e) => Some(e.clone()),
            _ => starting::read(&self.dir).failed,
        };
        let shown = match failed {
            Some(e) => starting::shown(
                &starting::Status {
                    step: None,
                    failed: Some(e),
                },
                Duration::ZERO,
            ),
            None => starting::shown(&starting::read(&self.dir), self.opened.elapsed()),
        };
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() / 3.0);
                match &shown.error {
                    Some(detail) => {
                        ui.heading(tr("starting-failed-title"));
                        ui.label(tr("starting-failed-text"));
                        if !detail.is_empty() {
                            egui::CollapsingHeader::new(tr("starting-failed-detail"))
                                .show(ui, |ui| ui.label(detail));
                        }
                    }
                    None => {
                        ui.heading(tr("starting-title"));
                        ui.add_space(12.0);
                        let bar = match shown.progress {
                            Some(done) => egui::ProgressBar::new(done),
                            None => egui::ProgressBar::new(0.0).animate(true),
                        };
                        ui.add(bar.desired_width(360.0));
                        if let Some(step) = &shown.step {
                            ui.label(step);
                        }
                        if shown.antivirus_note {
                            ui.add_space(12.0);
                            ui.label(if cfg!(windows) {
                                tr("starting-antivirus")
                            } else {
                                tr("starting-slow")
                            });
                        }
                    }
                }
            });
        });
    }
}

impl eframe::App for StartingWindow {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.poll(ctx);
        if let State::Ready(app) = &mut self.state {
            eframe::App::update(app.as_mut(), ctx, frame);
            return;
        }
        if matches!(self.state, State::Gone) {
            return;
        }
        self.show(ctx);
        ctx.request_repaint_after(POLL);
    }
}
