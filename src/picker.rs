//! The system dialog for choosing a file or a folder. It opens on its own
//! thread: Windows needs seconds for the first one and the window meanwhile
//! shows that something is happening (U-8).

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui;

use crate::i18n::tr;

#[derive(Default)]
pub struct Picker(Option<Receiver<Option<PathBuf>>>);

impl Picker {
    /// Draws the button, disabled while the dialog is open, and opens the
    /// dialog. Returns the chosen path once, in some later frame.
    pub fn button(
        &mut self,
        ui: &mut egui::Ui,
        text: &str,
        dialog: impl FnOnce() -> rfd::FileDialog,
        pick: fn(rfd::FileDialog) -> Option<PathBuf>,
    ) -> Option<PathBuf> {
        let text = if self.0.is_some() {
            tr("picker-opening")
        } else {
            text.to_owned()
        };
        let button = ui.add_enabled(self.0.is_none(), egui::Button::new(text));
        if button.clicked() {
            let dialog = dialog();
            self.run(ui.ctx(), move || pick(dialog));
        }
        self.chosen()
    }

    /// Opens a file dialog without its own button; [`Picker::take`] gives
    /// the result.
    pub fn start(&mut self, ctx: &egui::Context, dialog: rfd::FileDialog) {
        if self.0.is_none() {
            self.run(ctx, move || dialog.pick_file());
        }
    }

    /// The path chosen after [`Picker::start`], once.
    pub fn take(&mut self) -> Option<PathBuf> {
        self.chosen()
    }

    fn run(
        &mut self,
        ctx: &egui::Context,
        pick: impl FnOnce() -> Option<PathBuf> + Send + 'static,
    ) {
        let (sender, receiver) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(pick());
            ctx.request_repaint();
        });
        self.0 = Some(receiver);
    }

    fn chosen(&mut self) -> Option<PathBuf> {
        match self.0.as_ref()?.try_recv() {
            Err(TryRecvError::Empty) => None,
            answer => {
                self.0 = None;
                answer.ok().flatten()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_comes_once_and_a_closed_dialog_frees_the_button() {
        let ctx = egui::Context::default();
        for result in [Some(PathBuf::from("/x")), None] {
            let mut picker = Picker::default();
            let (open, wait) = channel::<()>();
            let answer = result.clone();
            picker.run(&ctx, move || {
                wait.recv().unwrap();
                answer
            });
            assert_eq!(picker.chosen(), None);
            assert!(picker.0.is_some());
            open.send(()).unwrap();
            let mut chosen = None;
            while picker.0.is_some() {
                chosen = picker.chosen();
                std::thread::yield_now();
            }
            assert_eq!(chosen, result);
            assert_eq!(picker.chosen(), None);
        }
    }
}
