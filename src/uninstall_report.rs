//! The text after an uninstall that left something in the computer (spec
//! macos.md §Odinstalace, U-45). The program itself is already removed.

use crate::cleanup::Left;
use crate::i18n::{tr, tr_args};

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
