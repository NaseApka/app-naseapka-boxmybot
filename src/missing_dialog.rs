//! Warning about a project whose folder disappeared (spec
//! features/projects/projects.md §Chybějící složka, `projects/R17`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use eframe::egui;

use crate::i18n::{tr, tr_args};
use crate::missing::{Missing, Resolve};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Choice {
    Attach(PathBuf),
    Other(Option<PathBuf>),
    Deleted,
}

/// Which warning is open and what the user picked in it.
#[derive(Debug, Default)]
pub struct MissingDialog {
    /// Put off until the app starts again.
    later: BTreeSet<PathBuf>,
    open: Option<(PathBuf, Choice)>,
    /// The second confirmation of the deletion is shown.
    confirm_delete: bool,
}

fn name(folder: &Path) -> String {
    folder
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn first_choice(missing: &Missing) -> Choice {
    match &missing.suggested {
        Some(folder) => Choice::Attach(folder.clone()),
        None => Choice::Other(None),
    }
}

impl MissingDialog {
    /// Opens the warning again from the row of the project.
    pub fn reopen(&mut self, missing: &Missing) {
        self.later.remove(&missing.folder);
        self.open = Some((missing.folder.clone(), first_choice(missing)));
        self.confirm_delete = false;
    }

    /// Draws the warning; returns the user's decision.
    pub fn show(&mut self, ctx: &egui::Context, list: &[Missing]) -> Option<Resolve> {
        // The folder came back or the project was resolved: nothing to ask.
        if let Some((folder, _)) = &self.open
            && !list.iter().any(|m| &m.folder == folder)
        {
            self.open = None;
            self.confirm_delete = false;
        }
        if self.open.is_none()
            && let Some(next) = list.iter().find(|m| !self.later.contains(&m.folder))
        {
            self.open = Some((next.folder.clone(), first_choice(next)));
        }
        let (folder, mut choice) = self.open.clone()?;
        let missing = list.iter().find(|m| m.folder == folder)?;
        let mut decided = None;
        let mut close = false;
        // Esc, a click outside or Zavřít put it off, as Rozhodnout později.
        let open = crate::app::dialog(ctx, "missing", &tr("missing-title"), |ui| {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr_args("missing-text", &[("project", name(&folder).into())]),
            );
            ui.label(tr_args(
                "missing-path",
                &[("path", folder.display().to_string().into())],
            ));
            ui.separator();
            if self.confirm_delete {
                ui.label(tr_args(
                    "missing-delete-confirm",
                    &[("project", name(&folder).into())],
                ));
                ui.horizontal(|ui| {
                    if ui.button(tr("missing-delete-yes")).clicked() {
                        decided = Some(Resolve::Deleted {
                            folder: folder.clone(),
                        });
                    }
                    if ui.button(tr("missing-delete-back")).clicked() {
                        self.confirm_delete = false;
                    }
                });
                return;
            }
            if let Some(suggested) = &missing.suggested {
                ui.radio_value(
                    &mut choice,
                    Choice::Attach(suggested.clone()),
                    tr_args("missing-attach-new", &[("folder", name(suggested).into())]),
                );
            }
            let other = match &choice {
                Choice::Other(picked) => picked.clone(),
                _ => None,
            };
            if ui
                .radio(
                    matches!(choice, Choice::Other(_)),
                    tr("missing-attach-other"),
                )
                .clicked()
            {
                choice = Choice::Other(other.clone());
            }
            if let Choice::Other(picked) = &mut choice {
                if missing.free.is_empty() {
                    ui.label(tr("missing-no-free"));
                }
                for free in &missing.free {
                    ui.horizontal(|ui| {
                        ui.add_space(20.0);
                        ui.radio_value(picked, Some(free.clone()), name(free));
                    });
                }
            }
            ui.radio_value(&mut choice, Choice::Deleted, tr("missing-deleted"));
            ui.separator();
            ui.horizontal(|ui| {
                let ready = !matches!(choice, Choice::Other(None));
                if ui
                    .add_enabled(ready, egui::Button::new(tr("missing-continue")))
                    .clicked()
                {
                    match &choice {
                        Choice::Attach(to) | Choice::Other(Some(to)) => {
                            decided = Some(Resolve::Attach {
                                folder: folder.clone(),
                                to: to.clone(),
                            });
                        }
                        Choice::Deleted => self.confirm_delete = true,
                        Choice::Other(None) => {}
                    }
                }
                if ui.button(tr("missing-will-return")).clicked()
                    || ui.button(tr("missing-later")).clicked()
                {
                    close = true;
                }
            });
        });
        let close = close || !open;
        if close || decided.is_some() {
            self.later.insert(folder);
            self.open = None;
            self.confirm_delete = false;
        } else if let Some((_, open_choice)) = &mut self.open {
            *open_choice = choice;
        }
        decided
    }
}

/// Rows of missing projects in the list; returns the one to resolve.
pub fn rows<'a>(ui: &mut egui::Ui, list: &'a [Missing], root: &Path) -> Option<&'a Missing> {
    let mut picked = None;
    for missing in list.iter().filter(|m| m.folder.parent() == Some(root)) {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr_args("missing-row", &[("project", name(&missing.folder).into())]),
            );
            if ui.button(tr("missing-attach-other")).clicked()
                || ui.button(tr("missing-delete-data")).clicked()
            {
                picked = Some(missing);
            }
        });
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw(dialog: &mut MissingDialog, list: &[Missing]) -> (String, Option<Resolve>) {
        let ctx = egui::Context::default();
        let mut decided = None;
        // A window is measured in the first frame and drawn in the second.
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            decided = dialog.show(ctx, list);
        });
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            decided = dialog.show(ctx, list);
        });
        let mut texts = String::new();
        for shape in output.shapes {
            if let egui::Shape::Text(text) = shape.shape {
                texts.push_str(text.galley.text());
                texts.push('\n');
            }
        }
        (texts, decided)
    }

    fn missing() -> Missing {
        Missing {
            folder: PathBuf::from("/root/web"),
            suggested: Some(PathBuf::from("/root/web2")),
            free: vec![PathBuf::from("/root/web2"), PathBuf::from("/root/other")],
        }
    }

    #[test]
    fn warning_offers_the_renamed_folder_and_disappears_when_resolved() {
        let mut dialog = MissingDialog::default();
        let (texts, decided) = draw(&mut dialog, &[missing()]);
        assert!(decided.is_none());
        for key in [
            tr_args("missing-attach-new", &[("folder", "web2".into())]),
            tr("missing-deleted"),
            tr("missing-later"),
            tr("missing-will-return"),
        ] {
            assert!(texts.contains(&key), "{key} in {texts}");
        }
        assert_eq!(
            dialog.open,
            Some((
                PathBuf::from("/root/web"),
                Choice::Attach(PathBuf::from("/root/web2"))
            ))
        );
        let (texts, _) = draw(&mut dialog, &[]);
        assert!(!texts.contains(&tr("missing-later")));
        assert!(dialog.open.is_none());
    }

    #[test]
    fn put_off_warning_stays_closed_until_reopened() {
        let mut dialog = MissingDialog::default();
        dialog.later.insert(PathBuf::from("/root/web"));
        let (texts, _) = draw(&mut dialog, &[missing()]);
        assert!(!texts.contains(&tr("missing-later")));
        dialog.reopen(&missing());
        let (texts, _) = draw(&mut dialog, &[missing()]);
        assert!(texts.contains(&tr("missing-later")));
    }
}
