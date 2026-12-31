//! Záznamy in Nastavení (spec features/app/logging.md §Uložení do souboru,
//! `logging/R6`): shows what would be saved and saves exactly that.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui;

use crate::i18n::{tr, tr_args};
use crate::logbook;

/// The preview leaves this much of the window around itself.
const AROUND: f32 = 80.0;

/// The preview cut into rows that fit the window; nothing is left out. All
/// rows are equally high, so only the visible ones are drawn.
struct Rows {
    /// Characters in a row.
    width: usize,
    /// Bytes of the content and the number of the record.
    rows: Vec<(std::ops::Range<usize>, usize)>,
}

impl Rows {
    /// A row ends after a comma between items when one fits, so values are
    /// not cut in the middle (U-61); a longer piece is cut by characters.
    fn new(content: &str, width: usize) -> Self {
        let mut rows = Vec::new();
        let mut at = 0;
        for (record, line) in content.split_inclusive('\n').enumerate() {
            let text = line.trim_end_matches(['\n', '\r']);
            let chars: Vec<(usize, char)> = text.char_indices().collect();
            let mut first = 0;
            while chars.len() - first > width {
                let limit = first + width;
                let comma = (first + 1..=limit).rev().find(|&i| chars[i - 1].1 == ',');
                let end = comma.unwrap_or(limit);
                rows.push((at + chars[first].0..at + chars[end].0, record));
                first = end;
            }
            let start = chars.get(first).map_or(text.len(), |c| c.0);
            rows.push((at + start..at + text.len(), record));
            at += line.len();
        }
        Self { width, rows }
    }
}

enum Saved {
    Done(PathBuf),
    Failed(String),
}

#[derive(Default)]
pub struct LogsPanel {
    preview: Option<Arc<String>>,
    rows: Option<Rows>,
    saving: Option<Receiver<Option<Saved>>>,
    saved: Option<Saved>,
    /// Saving for Nahlásit problém: starts in Stažené soubory and tells
    /// where it saved (`repair/R4`).
    told: bool,
}

/// The chosen file always as `.jsonl`, or Windows could not open it (U-55).
/// The system asked about replacing the name the user wrote, not about this
/// one: an existing file stays.
fn with_extension(path: PathBuf) -> PathBuf {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("jsonl"))
    {
        return path;
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let named = |tail: String| path.with_file_name(format!("{name}{tail}.jsonl"));
    let free = (2..).map(|n| named(format!(" ({n})")));
    std::iter::once(named(String::new()))
        .chain(free)
        .find(|p| !p.exists())
        .expect("some number is free")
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
    /// Saves the records for Nahlásit problém, choosing the place with
    /// Stažené soubory first; [`LogsPanel::take_saved`] then tells the file.
    pub fn save_to_downloads(&mut self, ctx: &egui::Context) {
        self.told = true;
        self.save_clicked(ctx);
    }

    /// After [`LogsPanel::save_to_downloads`]: `Some(Some(file))` once saved,
    /// `Some(None)` when cancelled or failed, `None` while it runs.
    pub fn take_saved(&mut self) -> Option<Option<PathBuf>> {
        if let Some(receiver) = &self.saving {
            match receiver.try_recv() {
                Ok(saved) => {
                    self.saved = saved;
                    self.saving = None;
                }
                Err(TryRecvError::Disconnected) => self.saving = None,
                Err(TryRecvError::Empty) => return None,
            }
        }
        if !std::mem::take(&mut self.told) {
            return None;
        }
        Some(match &self.saved {
            Some(Saved::Done(path)) => Some(path.clone()),
            _ => None,
        })
    }

    fn save(&mut self, content: Arc<String>, ctx: &egui::Context) {
        let (sender, receiver) = channel();
        self.saving = Some(receiver);
        self.saved = None;
        let ctx = ctx.clone();
        let downloads = self.told;
        // The dialog of the system blocks.
        std::thread::spawn(move || {
            let mut dialog = rfd::FileDialog::new();
            if downloads
                && let Some(dirs) = directories::UserDirs::new()
                && let Some(folder) = dirs.download_dir()
            {
                dialog = dialog.set_directory(folder);
            }
            let chosen: Option<PathBuf> = dialog
                .add_filter(tr("logs-file-type"), &["jsonl"])
                .set_file_name(logbook::export_name())
                .save_file()
                .map(with_extension);
            let saved = chosen.map(|path| match write(&path, &content) {
                Ok(()) => Saved::Done(path),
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
            Some(Saved::Done(_)) => {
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
                    Ok(content) => (self.preview, self.rows) = (Some(content), None),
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
        let screen = ctx.screen_rect();
        let height = screen.height() * 0.8 - 200.0;
        let width = screen.width() - AROUND;
        let dismissed = crate::app::dialog_of_width(
            ctx,
            "logs-preview",
            &tr("logs-preview-title"),
            width,
            |ui| {
                ui.label(tr("logs-contains"));
                let font = egui::TextStyle::Monospace.resolve(ui.style());
                let row = ui.text_style_height(&egui::TextStyle::Monospace);
                let letter = ui.fonts(|fonts| fonts.glyph_width(&font, 'n'));
                // Not under the scroll bar.
                let space = ui.available_width() - 2.0 * ui.spacing().scroll.allocated_width();
                let fits = ((space / letter) as usize).max(20);
                if self.rows.as_ref().is_none_or(|rows| rows.width != fits) {
                    self.rows = Some(Rows::new(&content, fits));
                }
                let rows = &self.rows.as_ref().expect("cut above").rows;
                egui::ScrollArea::vertical()
                    .id_salt("logs")
                    .max_height(height)
                    .auto_shrink(false)
                    .scroll_source(crate::app::scroll_source(ui.ctx()))
                    .show_rows(ui, row, rows.len(), |ui, visible| {
                        crate::app::scroll_by_keys(ui);
                        for (bytes, record) in &rows[visible] {
                            let (rect, _) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), row),
                                egui::Sense::hover(),
                            );
                            // Tells one record from the next.
                            if record % 2 == 1 {
                                // Without gaps between the rows of a record.
                                let gap = ui.spacing().item_spacing.y / 2.0;
                                let rect = rect.expand2(egui::vec2(0.0, gap));
                                ui.painter()
                                    .rect_filled(rect, 0.0, ui.visuals().faint_bg_color);
                            }
                            // From the left edge, so records start under each
                            // other (U-61); `put` would center the row.
                            ui.painter().text(
                                rect.left_center(),
                                egui::Align2::LEFT_CENTER,
                                &content[bytes.clone()],
                                font.clone(),
                                ui.visuals().text_color(),
                            );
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
    fn preview_has_everything_in_rows_that_fit() {
        let content = "žluťoučký kůň\n\n{\"a\":1}\n";
        let rows = Rows::new(content, 5).rows;
        let texts: Vec<&str> = rows.iter().map(|(r, _)| &content[r.clone()]).collect();
        assert_eq!(texts, ["žluťo", "učký ", "kůň", "", "{\"a\":", "1}"]);
        let records: Vec<usize> = rows.iter().map(|(_, n)| *n).collect();
        assert_eq!(records, [0, 0, 0, 1, 2, 2]);
    }

    #[test]
    fn preview_rows_end_after_a_comma() {
        // U-61: a value is not cut when a comma fits in the row.
        let content = "{\"version\":\"0.1.0\",\"event\":\"update/check_failed\"}\n";
        let rows = Rows::new(content, 24).rows;
        let texts: Vec<&str> = rows.iter().map(|(r, _)| &content[r.clone()]).collect();
        assert_eq!(
            texts,
            [
                "{\"version\":\"0.1.0\",",
                "\"event\":\"update/check_fa",
                "iled\"}"
            ]
        );
        assert_eq!(texts.concat(), content.trim_end());
    }

    #[test]
    fn chosen_file_always_has_the_extension() {
        // U-55.
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        assert_eq!(with_extension(at("a.JSONL")), at("a.JSONL"));
        assert_eq!(
            with_extension(at("pro podporu 17.12")),
            at("pro podporu 17.12.jsonl")
        );
        std::fs::write(at("b.jsonl"), "").unwrap();
        assert_eq!(with_extension(at("b")), at("b (2).jsonl"));
    }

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
