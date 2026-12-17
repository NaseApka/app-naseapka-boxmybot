//! The window after an uninstall that left something in the computer (spec
//! macos.md §Odinstalace, U-45). The program itself is already removed.

use eframe::egui;

use crate::cleanup::Left;
use crate::i18n::{tr, tr_args};

pub const WINDOW_SIZE: [f32; 2] = [520.0, 300.0];

/// Plain text of the window, also for a terminal.
pub fn text(left: &Left) -> String {
    let mut lines = vec![tr("uninstall-left")];
    lines.extend(left.passwords.as_ref().map(|_| passwords()));
    lines.extend(left.others.iter().map(|o| other(o)));
    lines.extend(left.passwords.clone());
    lines.join("\n")
}

fn passwords() -> String {
    if cfg!(target_os = "macos") {
        tr("uninstall-left-passwords-macos")
    } else {
        tr("uninstall-left-passwords")
    }
}

fn other(item: &str) -> String {
    tr_args("uninstall-left-other", &[("item", item.into())])
}

pub struct Report {
    left: Left,
}

impl Report {
    pub fn new(ctx: &egui::Context, left: Left) -> Self {
        crate::style::apply(ctx);
        Self { left }
    }

    pub fn show(&self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            crate::app::scroll_area(ctx).show(ui, |ui| {
                ui.heading(tr("uninstall-left-title"));
                ui.label(tr("uninstall-left"));
                ui.add_space(8.0);
                if let Some(reason) = &self.left.passwords {
                    ui.label(passwords());
                    ui.collapsing(tr("technical-detail"), |ui| ui.monospace(reason));
                }
                for item in &self.left.others {
                    ui.label(other(item));
                }
                ui.add_space(8.0);
                if ui.button(tr("close")).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        });
    }
}

impl eframe::App for Report {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.show(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_is_left_and_what_to_do() {
        let left = Left {
            passwords: Some("zbus".into()),
            others: vec!["/home/jan/x: denied".into()],
        };
        let text = text(&left);
        for part in [tr("uninstall-left"), passwords(), other(&left.others[0])] {
            assert!(text.contains(&part), "{part} in {text}");
        }
        let only = Left {
            passwords: None,
            ..left
        };
        assert!(!super::text(&only).contains(&passwords()));
    }
}
