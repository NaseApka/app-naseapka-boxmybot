//! Záznamy in Nastavení (spec features/app/logging.md §Uložení do souboru,
//! `logging/R6`): shows what would be saved and saves exactly that.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui;

use crate::i18n::{tr, tr_args};
use crate::logbook;

const WIDTH: f32 = 640.0;

enum Saved {
    Done,
    Failed(String),
}

#[derive(Default)]
pub struct LogsPanel {
    preview: Option<Arc<String>>,
    saving: Option<Receiver<Option<Saved>>>,
    saved: Option<Saved>,
}

/// Under a temporary name first: no half file stays.
fn write(path: &Path, content: &str) -> Result<(), String> {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".part");
    let part = path.with_file_name(name);
    let written = std::fs::write(&part, content).and_then(|()| std::fs::rename(&part, path));
    written.map_err(|e| {
        let _ = std::fs::remove_file(&part);
        match e.kind() {
            std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded => {
                tr("logs-disk-full")
            }
            _ => tr_args("logs-save-failed", &[("reason", e.to_string().into())]),
        }
    })
}

fn load() -> Result<Arc<String>, String> {
    logbook::export(&logbook::folder()?)
        .map(Arc::new)
        .map_err(|e| tr_args("logs-read-failed", &[("reason", e.into())]))
}

impl LogsPanel {
    fn save(&mut self, content: Arc<String>, ctx: &egui::Context) {
        let (sender, receiver) = channel();
        self.saving = Some(receiver);
        self.saved = None;
        let ctx = ctx.clone();
        // The dialog of the system blocks.
        std::thread::spawn(move || {
            let chosen: Option<PathBuf> = rfd::FileDialog::new()
                .set_file_name(logbook::export_name())
                .save_file();
            let saved = chosen.map(|path| match write(&path, &content) {
                Ok(()) => Saved::Done,
                Err(e) => Saved::Failed(e),
            });
            let _ = sender.send(saved);
            ctx.request_repaint();
        });
    }

    /// The content seen in the preview, or read now.
    fn save_clicked(&mut self, ctx: &egui::Context) {
        let content = self.preview.clone().map_or_else(load, Ok);
        match content {
            Ok(content) => self.save(content, ctx),
            Err(e) => self.saved = Some(Saved::Failed(e)),
        }
    }

    fn result(&mut self, ui: &mut egui::Ui) {
        let mut again = false;
        match &self.saved {
            Some(Saved::Done) => {
                ui.label(tr("logs-saved"));
            }
            Some(Saved::Failed(reason)) => {
                ui.colored_label(ui.visuals().error_fg_color, reason);
                again = ui.button(tr("logs-try-again")).clicked();
            }
            None => {}
        }
        if again {
            self.save_clicked(&ui.ctx().clone());
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        if let Some(receiver) = &self.saving {
            match receiver.try_recv() {
                Ok(saved) => {
                    self.saved = saved;
                    self.saving = None;
                }
                Err(TryRecvError::Disconnected) => self.saving = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        ui.separator();
        ui.strong(tr("logs-title"));
        ui.label(tr("logs-text"));
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("logs-preview")).clicked() {
                self.saved = None;
                match load() {
                    Ok(content) => self.preview = Some(content),
                    Err(e) => self.saved = Some(Saved::Failed(e)),
                }
            }
            let free = self.saving.is_none();
            if ui
                .add_enabled(free, egui::Button::new(tr("logs-save")))
                .clicked()
            {
                self.save_clicked(&ui.ctx().clone());
            }
        });
        if self.preview.is_none() {
            self.result(ui);
        }
    }

    /// Whether the preview is open; it lies over Nastavení.
    pub fn is_open(&self) -> bool {
        self.preview.is_some()
    }

    pub fn window(&mut self, ctx: &egui::Context) {
        let Some(content) = self.preview.clone() else {
            return;
        };
        let (mut close, mut save) = (false, false);
        let free = self.saving.is_none();
        let height = ctx.screen_rect().height() * 0.8 - 200.0;
        let dismissed = crate::app::dialog_of_width(
            ctx,
            "logs-preview",
            &tr("logs-preview-title"),
            WIDTH,
            |ui| {
                ui.label(tr("logs-contains"));
                let lines: Vec<&str> = content.lines().collect();
                let row = ui.text_style_height(&egui::TextStyle::Monospace);
                // Only the visible rows are drawn.
                egui::ScrollArea::both()
                    .id_salt("logs")
                    .max_height(height)
                    .auto_shrink(false)
                    .scroll_source(crate::app::scroll_source(ui.ctx()))
                    .show_rows(ui, row, lines.len(), |ui, rows| {
                        for line in &lines[rows] {
                            let text = egui::RichText::new(*line).monospace();
                            ui.add(egui::Label::new(text).extend());
                        }
                    });
                self.result(ui);
            },
            |ui| {
                close = ui.button(tr("close")).clicked();
                save = ui
                    .add_enabled(free, egui::Button::new(tr("logs-save")))
                    .clicked();
            },
        );
        if save {
            self.save_clicked(ctx);
        }
        if close || dismissed {
            self.preview = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_file_is_whole_or_none() {
        // Criterion 9.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("záznamy.jsonl");
        write(&path, "{}\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{}\n");
        let nowhere = dir.path().join("není/záznamy.jsonl");
        assert!(write(&nowhere, "{}\n").is_err());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn full_disk_is_said_and_leaves_no_file() {
        // `/dev/full` reports a full disk for every write.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("logs.jsonl");
        std::os::unix::fs::symlink("/dev/full", dir.path().join("logs.jsonl.part")).unwrap();
        assert_eq!(write(&path, "{}\n").unwrap_err(), tr("logs-disk-full"));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
}
