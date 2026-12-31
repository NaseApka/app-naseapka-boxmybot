//! Warning about a project whose folder disappeared (spec
//! features/projects/projects.md §Chybějící složka, `projects/R17`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use eframe::egui;

use crate::i18n::{tr, tr_args};
use crate::missing::{Missing, Resolve};

/// Which part of the warning is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    /// The row of buttons.
    Buttons,
    /// Choosing among the folders without data; `None` until one is picked.
    Pick(Option<PathBuf>),
    /// The second confirmation of the deletion.
    ConfirmDelete,
}

/// How long the core may take to compare after Vrátím složku na místo.
const RECHECK: std::time::Duration = std::time::Duration::from_secs(3);

/// Which warning is open and what the user picked in it.
#[derive(Debug, Default)]
pub struct MissingDialog {
    /// Put off until the app starts again.
    later: BTreeSet<PathBuf>,
    open: Option<(PathBuf, Step)>,
    /// Vrátím složku na místo was pressed at this time.
    recheck: Option<std::time::Instant>,
}

fn name(folder: &Path) -> String {
    folder
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// A text over the whole width of the dialog, wrapped.
fn wrapped(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) {
    ui.add(egui::Label::new(text).wrap());
}

impl MissingDialog {
    /// Opens the warning again from the row of the project.
    pub fn reopen(&mut self, missing: &Missing) {
        self.later.remove(&missing.folder);
        self.open = Some((missing.folder.clone(), Step::Buttons));
        self.recheck = None;
    }

    /// Draws the warning; returns the user's decision.
    pub fn show(&mut self, ctx: &egui::Context, list: &[Missing]) -> Option<Resolve> {
        // The folder came back or the project was resolved: nothing to ask.
        if let Some((folder, _)) = &self.open
            && !list.iter().any(|m| &m.folder == folder)
        {
            self.open = None;
            self.recheck = None;
        }
        if self.open.is_none()
            && let Some(next) = list
                .iter()
                .find(|m| !m.downloading && !self.later.contains(&m.folder))
        {
            self.open = Some((next.folder.clone(), Step::Buttons));
        }
        let (folder, mut step) = self.open.clone()?;
        let missing = list.iter().find(|m| m.folder == folder && !m.downloading)?;
        let still_gone = self.recheck.is_some_and(|at| at.elapsed() >= RECHECK);
        if self.recheck.is_some() && !still_gone {
            ctx.request_repaint_after(RECHECK);
        }
        let project = name(&folder);
        use crate::app::{Action, Choice};
        let action = |text: String, danger: bool| Action { text, danger };
        // The buttons of the current step and what each does.
        #[derive(Clone)]
        enum Do {
            Attach(PathBuf),
            Pick,
            Recheck,
            AskDelete,
            Delete,
            Back,
        }
        let mut buttons: Vec<(Action, Do)> = Vec::new();
        match &step {
            Step::Buttons => {
                if let Some(suggested) = &missing.suggested {
                    buttons.push((
                        action(
                            tr_args("missing-attach", &[("folder", name(suggested).into())]),
                            false,
                        ),
                        Do::Attach(suggested.clone()),
                    ));
                }
                buttons.push((action(tr("missing-attach-other"), false), Do::Pick));
                buttons.push((action(tr("missing-will-return"), false), Do::Recheck));
                buttons.push((action(tr("missing-deleted"), true), Do::AskDelete));
            }
            Step::Pick(picked) => {
                if let Some(to) = picked {
                    buttons.push((
                        action(
                            tr_args("missing-attach", &[("folder", name(to).into())]),
                            false,
                        ),
                        Do::Attach(to.clone()),
                    ));
                }
                buttons.push((action(tr("missing-delete-back"), false), Do::Back));
            }
            Step::ConfirmDelete => {
                buttons.push((action(tr("missing-delete-yes"), true), Do::Delete));
                buttons.push((action(tr("missing-delete-back"), false), Do::Back));
            }
        }
        // The template draws the actions right to left from Zrušit and wraps
        // them: the first action stays on the first row next to Zrušit
        // (spec projects.md, „stojí v řadě první“).
        let (actions, effects): (Vec<Action>, Vec<Do>) = buttons.into_iter().unzip();
        let choice =
            crate::app::confirm_dialog(ctx, "missing", &tr("missing-title"), &actions, |ui| {
                ui.scope(|ui| {
                    ui.visuals_mut().override_text_color = Some(ui.visuals().error_fg_color);
                    wrapped(
                        ui,
                        tr_args("missing-text", &[("project", project.clone().into())]),
                    );
                });
                wrapped(
                    ui,
                    tr_args(
                        "missing-path",
                        &[("path", folder.display().to_string().into())],
                    ),
                );
                if still_gone {
                    wrapped(ui, tr("missing-still-gone"));
                }
                ui.separator();
                match &mut step {
                    Step::ConfirmDelete => {
                        wrapped(
                            ui,
                            tr_args(
                                "missing-delete-confirm",
                                &[("project", project.clone().into())],
                            ),
                        );
                    }
                    Step::Pick(picked) => {
                        if missing.free.is_empty() {
                            wrapped(ui, tr("missing-no-free"));
                        }
                        for free in &missing.free {
                            ui.radio_value(picked, Some(free.clone()), name(free));
                        }
                    }
                    Step::Buttons => {}
                }
                wrapped(ui, tr("missing-cancel-hint"));
            });
        let mut decided = None;
        let mut later = false;
        match choice {
            None => {}
            Some(Choice::Cancel) => later = true,
            Some(Choice::Action(i)) => match effects[i].clone() {
                Do::Attach(to) => {
                    decided = Some(Resolve::Attach {
                        folder: folder.clone(),
                        to,
                    })
                }
                Do::Pick => step = Step::Pick(None),
                Do::Recheck => {
                    self.recheck = Some(std::time::Instant::now());
                    decided = Some(Resolve::Recheck {
                        folder: folder.clone(),
                    });
                }
                Do::AskDelete => step = Step::ConfirmDelete,
                Do::Delete => {
                    decided = Some(Resolve::Deleted {
                        folder: folder.clone(),
                    })
                }
                Do::Back => step = Step::Buttons,
            },
        }
        let open = true;
        let recheck = matches!(decided, Some(Resolve::Recheck { .. }));
        if later || !open || (decided.is_some() && !recheck) {
            self.later.insert(folder);
            self.open = None;
            self.recheck = None;
        } else if let Some((_, open_step)) = &mut self.open {
            *open_step = step;
        }
        decided
    }
}

/// Rows of missing projects in the list; returns the one to resolve.
pub fn rows<'a>(ui: &mut egui::Ui, list: &'a [Missing], root: &Path) -> Option<&'a Missing> {
    let mut picked = None;
    for missing in list.iter().filter(|m| m.folder.parent() == Some(root)) {
        if missing.downloading {
            ui.label(tr_args(
                "missing-row-downloading",
                &[("project", name(&missing.folder).into())],
            ));
            continue;
        }
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr_args("missing-row", &[("project", name(&missing.folder).into())]),
            );
            let delete = ui
                .add(crate::style::danger_button(ui, &tr("missing-delete-data")))
                .clicked();
            ui.add_space(crate::style::DANGER_GAP);
            if ui.button(tr("missing-attach-other")).clicked() || delete {
                picked = Some(missing);
            }
        });
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: egui::Key) -> egui::RawInput {
        egui::RawInput {
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        }
    }

    /// Draws two frames (a window is measured in the first) and then one
    /// with `input`; returns the texts, the decision and whether radio
    /// buttons were drawn.
    fn draw_with(
        dialog: &mut MissingDialog,
        list: &[Missing],
        input: Option<egui::RawInput>,
    ) -> (String, Option<Resolve>) {
        let ctx = egui::Context::default();
        let mut decided = None;
        let mut output = None;
        for raw in [
            egui::RawInput::default(),
            egui::RawInput::default(),
            input.unwrap_or_default(),
        ] {
            output = Some(ctx.run(raw, |ctx| {
                if let Some(d) = dialog.show(ctx, list) {
                    decided = Some(d);
                }
            }));
        }
        let mut texts = String::new();
        for shape in output.unwrap().shapes {
            if let egui::Shape::Text(text) = shape.shape {
                texts.push_str(text.galley.text());
                texts.push('\n');
            }
        }
        (texts, decided)
    }

    fn draw(dialog: &mut MissingDialog, list: &[Missing]) -> (String, Option<Resolve>) {
        draw_with(dialog, list, None)
    }

    fn missing() -> Missing {
        Missing {
            folder: PathBuf::from("/root/web"),
            suggested: Some(PathBuf::from("/root/web2")),
            free: vec![PathBuf::from("/root/web2"), PathBuf::from("/root/other")],
            downloading: false,
        }
    }

    #[test]
    fn a_folder_being_downloaded_asks_nothing() {
        let mut dialog = MissingDialog::default();
        let downloading = Missing {
            downloading: true,
            ..missing()
        };
        let (texts, decided) = draw(&mut dialog, &[downloading]);
        assert!(decided.is_none());
        assert!(!texts.contains(&tr("missing-deleted")), "{texts}");
        assert!(dialog.open.is_none());
    }

    #[test]
    fn warning_has_one_row_of_buttons_without_close_and_disappears_when_resolved() {
        let mut dialog = MissingDialog::default();
        let (texts, decided) = draw(&mut dialog, &[missing()]);
        assert!(decided.is_none());
        for key in [
            tr_args("missing-attach", &[("folder", "web2".into())]),
            tr("missing-attach-other"),
            tr("missing-will-return"),
            tr("missing-deleted"),
            tr("cancel"),
            tr("missing-cancel-hint"),
        ] {
            assert!(texts.contains(&key), "{key} in {texts}");
        }
        assert!(!texts.contains(&tr("close")), "{texts}");
        assert_eq!(
            dialog.open,
            Some((PathBuf::from("/root/web"), Step::Buttons))
        );
        let (texts, _) = draw(&mut dialog, &[]);
        assert!(!texts.contains(&tr("cancel")));
        assert!(dialog.open.is_none());
    }

    #[test]
    fn attach_stands_first_in_the_row() {
        let mut dialog = MissingDialog::default();
        let ctx = egui::Context::default();
        let mut output = None;
        for _ in 0..3 {
            output = Some(ctx.run(egui::RawInput::default(), |ctx| {
                dialog.show(ctx, &[missing()]);
            }));
        }
        let pos = |text: &str| {
            output
                .as_ref()
                .unwrap()
                .shapes
                .iter()
                .find_map(|c| match &c.shape {
                    egui::Shape::Text(t) if t.galley.text() == text => Some(t.pos),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{text}"))
        };
        let attach = pos(&tr_args("missing-attach", &[("folder", "web2".into())]));
        let cancel = pos(&tr("cancel"));
        let delete = pos(&tr("missing-deleted"));
        // On the first row of buttons, right next to Zrušit.
        assert!((attach.y - cancel.y).abs() < 1.0, "{attach:?} {cancel:?}");
        assert!(attach.x < cancel.x);
        for other in [tr("missing-attach-other"), tr("missing-will-return")] {
            let p = pos(&other);
            assert!(p.y > attach.y + 1.0 || p.x < attach.x, "{other}");
        }
        // The irreversible action ends on the last row, on the left.
        assert!(delete.y >= attach.y);
    }

    #[test]
    fn every_button_is_whole_inside_the_dialog() {
        let mut dialog = MissingDialog::default();
        let ctx = egui::Context::default();
        let mut output = None;
        let input = || egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 670.0),
            )),
            ..Default::default()
        };
        for _ in 0..3 {
            output = Some(ctx.run(input(), |ctx| {
                dialog.show(ctx, &[missing()]);
            }));
        }
        let area = ctx
            .memory(|m| m.area_rect(egui::Id::new("missing")))
            .unwrap();
        for clipped in &output.unwrap().shapes {
            if let egui::Shape::Text(t) = &clipped.shape {
                let rect = t.visual_bounding_rect();
                assert!(
                    area.expand(1.0).contains_rect(rect),
                    "{} {rect:?} {area:?}",
                    t.galley.text()
                );
            }
        }
    }

    #[test]
    fn enter_starts_nothing() {
        let mut dialog = MissingDialog::default();
        let (_, decided) = draw_with(&mut dialog, &[missing()], Some(key(egui::Key::Enter)));
        assert_eq!(decided, None);
        assert!(dialog.open.is_some());
    }

    #[test]
    fn escape_puts_it_off_until_reopened() {
        let mut dialog = MissingDialog::default();
        let (_, decided) = draw_with(&mut dialog, &[missing()], Some(key(egui::Key::Escape)));
        assert!(decided.is_none());
        assert!(dialog.open.is_none());
        let (texts, _) = draw(&mut dialog, &[missing()]);
        assert!(!texts.contains(&tr("cancel")));
        dialog.reopen(&missing());
        let (texts, _) = draw(&mut dialog, &[missing()]);
        assert!(texts.contains(&tr("cancel")));
    }

    #[test]
    fn folder_still_gone_after_will_return_keeps_the_dialog_with_a_note() {
        let mut dialog = MissingDialog::default();
        dialog.reopen(&missing());
        dialog.recheck = Some(std::time::Instant::now() - RECHECK);
        let (texts, _) = draw(&mut dialog, &[missing()]);
        assert!(texts.contains(&tr("missing-still-gone")), "{texts}");
        assert!(dialog.open.is_some());
        // The folder is back: the core no longer lists it.
        draw(&mut dialog, &[]);
        assert!(dialog.open.is_none());
    }

    #[test]
    fn picking_another_folder_offers_only_free_folders() {
        let mut dialog = MissingDialog::default();
        dialog.reopen(&missing());
        dialog.open = Some((PathBuf::from("/root/web"), Step::Pick(None)));
        let (texts, _) = draw(&mut dialog, &[missing()]);
        assert!(texts.contains("other") && texts.contains("web2"), "{texts}");
        assert!(!texts.contains(&tr_args("missing-attach", &[("folder", "other".into())])));
        dialog.open = Some((
            PathBuf::from("/root/web"),
            Step::Pick(Some(PathBuf::from("/root/other"))),
        ));
        let (texts, _) = draw(&mut dialog, &[missing()]);
        assert!(texts.contains(&tr_args("missing-attach", &[("folder", "other".into())])));
    }
}
