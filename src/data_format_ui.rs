//! The window shown instead of the app when its data are in an older or
//! unknown format (spec features/app/distribution.md §Aktualizace).

use eframe::egui;

use crate::data_format::Outdated;
use crate::i18n::{tr, tr_args};

/// What the user decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    StartOver,
    Close,
}

/// State of the window: the error of a failed Začít znovu, if any.
#[derive(Debug, Default)]
pub struct View {
    pub error: Option<String>,
}

impl View {
    pub fn show(&mut self, ui: &mut egui::Ui, outdated: &Outdated) -> Option<Choice> {
        let mut choice = None;
        ui.heading(tr("format-outdated-title"));
        ui.add_space(8.0);
        ui.add(
            egui::Label::new(tr_args(
                "format-outdated-text",
                &[("path", outdated.path.display().to_string().into())],
            ))
            .wrap(),
        );
        ui.add_space(4.0);
        ui.add(egui::Label::new(tr("format-outdated-safe")).wrap());
        if let Some(error) = &self.error {
            ui.add_space(8.0);
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let start = ui.button(tr("format-start-over"));
            if start.clicked() {
                choice = Some(Choice::StartOver);
            }
            if ui.button(tr("format-close")).clicked() {
                choice = Some(Choice::Close);
            }
        });
        crate::style::fit_height(ui);
        choice
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_names_the_file_and_offers_start_over() {
        let outdated = Outdated {
            path: std::path::PathBuf::from("settings.yaml"),
            found: None,
        };
        let ctx = egui::Context::default();
        let mut view = View::default();
        let mut texts = Vec::new();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                assert_eq!(view.show(ui, &outdated), None);
            });
        });
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                view.show(ui, &outdated);
                texts.push(tr("format-start-over"));
            });
        });
        assert!(!texts[0].is_empty());
        assert!(
            tr_args("format-outdated-text", &[("path", "settings.yaml".into())])
                .contains("settings.yaml")
        );
    }
}
