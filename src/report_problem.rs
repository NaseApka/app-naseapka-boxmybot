//! Nahlásit problém (spec features/app/repair.md §Nahlásit problém,
//! `repair/R4`): a message for the support the user sends from their own
//! mail program. The app sends nothing itself.

use std::path::{Path, PathBuf};

use eframe::egui;

use crate::i18n::{tr, tr_args};

/// Where the message goes.
pub const SUPPORT: &str = "podpora@naseapka.cz";

/// „BoxMyBot <verze>: <krok>“.
pub fn subject(step: &str) -> String {
    format!("{} {}: {step}", crate::DISPLAY_NAME, crate::VERSION)
}

/// The text for the support; with an attachment it asks to attach the saved
/// file. `text` is the text for AI of the diagnostics, already without
/// secrets and the user's name (`ui/R10`).
pub fn body(text: &str, attachment: Option<&Path>) -> String {
    let mut body = text.trim_end().to_owned();
    if let Some(file) = attachment {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        let folder = file.parent().map(Path::display);
        body.push_str("\n\n");
        body.push_str(&tr_args(
            "report-attach-sentence",
            &[
                ("file", name.into_owned().into()),
                (
                    "folder",
                    folder.map(|f| f.to_string()).unwrap_or_default().into(),
                ),
            ],
        ));
    }
    body
}

/// `mailto:` with the subject and the body (RFC 6068).
pub fn mailto(subject: &str, body: &str) -> String {
    format!(
        "mailto:{SUPPORT}?subject={}&body={}",
        encode(subject),
        encode(&body.replace('\n', "\r\n"))
    )
}

fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Opens the mail program; `false` when the system has none for `mailto:`.
fn open_mail(url: &str) -> bool {
    #[cfg(windows)]
    let mut command = {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", ""]).arg(url);
        c
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut c = std::process::Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(url);
        c
    };
    command.status().is_ok_and(|s| s.success())
}

/// The open dialog.
pub struct Dialog {
    step: String,
    text: String,
    attach: bool,
    logs: crate::logs_ui::LogsPanel,
    /// Otevřít e-mail waits for the saved file.
    mailing: bool,
    /// The mail program did not open.
    no_mail: bool,
    copied: bool,
}

impl Dialog {
    pub fn new(step: &str, text: &str) -> Self {
        Self {
            step: step.to_owned(),
            text: text.to_owned(),
            attach: true,
            logs: crate::logs_ui::LogsPanel::default(),
            mailing: false,
            no_mail: false,
            copied: false,
        }
    }

    fn send(&mut self, attachment: Option<PathBuf>) {
        let url = mailto(
            &subject(&self.step),
            &body(&self.text, attachment.as_deref()),
        );
        self.no_mail = !open_mail(&url);
        if !self.no_mail
            && let Some(folder) = attachment.as_deref().and_then(Path::parent)
        {
            let _ = crate::app::open_path(folder);
        }
    }

    /// `false` once the user closes it.
    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        if self.mailing {
            match self.logs.take_saved() {
                Some(Some(path)) => {
                    self.mailing = false;
                    self.send(Some(path));
                }
                Some(None) => self.mailing = false,
                None => {}
            }
        }
        let (mut close, mut copy, mut mail) = (false, false, false);
        let mailing = self.mailing;
        let dismissed = crate::app::dialog_with(
            ctx,
            "report-problem",
            &tr("report-problem"),
            |ui| {
                ui.label(tr("report-text"));
                egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| ui.monospace(body(&self.text, None)));
                ui.checkbox(&mut self.attach, tr("report-attach"));
                self.logs.show(ui);
                if self.no_mail {
                    ui.colored_label(ui.visuals().error_fg_color, tr("report-no-mail"));
                }
                if self.copied {
                    ui.label(tr("antivirus-copied"));
                }
            },
            |ui| {
                close = ui.button(tr("close")).clicked();
                copy = ui.button(tr("report-copy")).clicked();
                mail = ui
                    .add_enabled(!mailing, egui::Button::new(tr("report-mail")))
                    .clicked();
            },
        );
        if copy {
            ctx.copy_text(format!(
                "{}\n{}\n\n{}",
                SUPPORT,
                subject(&self.step),
                body(&self.text, None)
            ));
            self.copied = true;
        }
        if mail {
            if self.attach {
                self.mailing = true;
                self.logs.save_to_downloads(ctx);
            } else {
                self.send(None);
            }
        }
        self.logs.window(ctx);
        !(dismissed || close)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_subject_has_the_version_and_the_step() {
        assert_eq!(
            subject("Linux"),
            format!("BoxMyBot {}: Linux", crate::VERSION)
        );
    }

    #[test]
    fn the_mail_goes_to_the_support_with_an_encoded_text() {
        let url = mailto("BoxMyBot 1.0: Příkaz", "a & b\nc");
        assert!(url.starts_with("mailto:podpora@naseapka.cz?subject=BoxMyBot%201.0%3A%20P%C5%99"));
        assert!(url.ends_with("&body=a%20%26%20b%0D%0Ac"));
    }

    #[test]
    fn with_an_attachment_the_body_names_the_file_and_its_folder() {
        let file = Path::new("/home/x/Downloads/BoxMyBot-logs.jsonl");
        let text = body("step failed\n", Some(file));
        assert!(text.starts_with("step failed\n\n"));
        assert!(text.contains("BoxMyBot-logs.jsonl"));
        assert!(text.contains("/home/x/Downloads"));
        assert_eq!(body("step failed\n", None), "step failed");
    }
}
