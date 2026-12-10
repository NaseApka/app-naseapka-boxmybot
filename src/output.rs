//! Command output: masking of secrets, length limit and the background
//! buffer (spec features/sandbox/commands.md).

use std::collections::VecDeque;

/// Longest text answer in characters (`mcp/R13`).
pub const ANSWER_LIMIT: usize = 20_000;
/// Output of a background command kept by the core.
pub const BACKGROUND_LIMIT: usize = 5_000_000;

const MASK: &[u8] = b"***";
/// Lines of a multi-line secret are masked from this length.
const LINE_MIN: usize = 8;

/// Everything to hide for the given secret values, longest first.
fn needles<'a>(secrets: impl IntoIterator<Item = &'a str>) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = Vec::new();
    for secret in secrets {
        if !secret.is_empty() {
            out.push(secret.as_bytes().to_vec());
        }
        if secret.contains('\n') {
            out.extend(
                secret
                    .lines()
                    .filter(|l| l.chars().count() >= LINE_MIN)
                    .map(|l| l.as_bytes().to_vec()),
            );
        }
    }
    out.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    out.dedup();
    out
}

/// Replaces secrets in a stream arriving in arbitrary pieces. Keeps back the
/// tail that may still turn out to be the start of a secret.
pub struct Masker {
    needles: Vec<Vec<u8>>,
    held: Vec<u8>,
}

impl Masker {
    pub fn new<'a>(secrets: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            needles: needles(secrets),
            held: Vec::new(),
        }
    }

    pub fn push(&mut self, piece: &[u8]) -> Vec<u8> {
        self.held.extend_from_slice(piece);
        self.drain(false)
    }

    /// The rest after the stream ended.
    pub fn finish(mut self) -> Vec<u8> {
        self.drain(true)
    }

    fn drain(&mut self, end: bool) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.held.len());
        let mut at = 0;
        while at < self.held.len() {
            let rest = &self.held[at..];
            // A longer secret may still be arriving: wait, do not settle for
            // a shorter one or let its beginning out.
            if !end
                && self
                    .needles
                    .iter()
                    .any(|n| n.len() > rest.len() && n.starts_with(rest))
            {
                break;
            }
            match self.needles.iter().find(|n| rest.starts_with(n)) {
                Some(n) => {
                    out.extend_from_slice(MASK);
                    at += n.len();
                }
                None => {
                    out.push(rest[0]);
                    at += 1;
                }
            }
        }
        self.held.drain(..at);
        out
    }
}

/// Start and end of a text that does not fit the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortened {
    pub text: String,
    pub truncated: bool,
    pub total_chars: usize,
}

/// Keeps the beginning and the end, `limit` characters in total.
pub fn shorten(text: &str, limit: usize) -> Shortened {
    let total_chars = text.chars().count();
    if total_chars <= limit {
        return Shortened {
            text: text.to_owned(),
            truncated: false,
            total_chars,
        };
    }
    let marker = format!("\n[... {} characters omitted ...]\n", total_chars - limit);
    let keep = limit.saturating_sub(marker.chars().count());
    let head = keep / 2;
    let mut out: String = text.chars().take(head).collect();
    out.push_str(&marker);
    out.extend(text.chars().skip(total_chars - (keep - head)));
    Shortened {
        text: out,
        truncated: true,
        total_chars,
    }
}

/// Last [`BACKGROUND_LIMIT`] bytes of a background command, addressed by the
/// position in the whole output.
#[derive(Debug, Default)]
pub struct BackgroundOutput {
    bytes: VecDeque<u8>,
    dropped: u64,
    limit: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BackgroundRead {
    pub text: String,
    /// Where `text` really starts; later than asked when the part is gone.
    pub start: u64,
    pub next_offset: u64,
    pub older_part_lost: bool,
    /// More output is available right now at `next_offset`.
    pub more: bool,
}

impl BackgroundOutput {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            ..Self::default()
        }
    }

    pub fn push(&mut self, piece: &[u8]) {
        self.bytes.extend(piece);
        let excess = self.bytes.len().saturating_sub(self.limit);
        self.bytes.drain(..excess);
        self.dropped += excess as u64;
    }

    pub fn end(&self) -> u64 {
        self.dropped + self.bytes.len() as u64
    }

    /// Reads from `offset` at most `max_chars` characters.
    pub fn read(&self, offset: u64, max_chars: usize) -> BackgroundRead {
        let start = offset.clamp(self.dropped, self.end());
        let from = usize::try_from(start - self.dropped).expect("within the buffer");
        // 4 bytes is the longest UTF-8 character.
        let window: Vec<u8> = self
            .bytes
            .iter()
            .skip(from)
            .take(max_chars.saturating_mul(4))
            .copied()
            .collect();
        let mut text = String::new();
        let mut used = 0;
        let mut chars = 0;
        'chunks: for chunk in window.utf8_chunks() {
            for c in chunk.valid().chars() {
                if chars == max_chars {
                    break 'chunks;
                }
                text.push(c);
                used += c.len_utf8();
                chars += 1;
            }
            if chunk.invalid().is_empty() {
                continue;
            }
            // A character cut by the end of data is left for the next read.
            let at_end = used + chunk.invalid().len() == window.len();
            let incomplete =
                std::str::from_utf8(chunk.invalid()).is_err_and(|e| e.error_len().is_none());
            if chars == max_chars || (at_end && incomplete && used > 0) {
                break;
            }
            text.push(char::REPLACEMENT_CHARACTER);
            used += chunk.invalid().len();
            chars += 1;
        }
        let next_offset = start + used as u64;
        BackgroundRead {
            text,
            start,
            next_offset,
            older_part_lost: offset < self.dropped,
            more: next_offset < self.end(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mask(secrets: &[&str], pieces: &[&str]) -> String {
        let mut m = Masker::new(secrets.iter().copied());
        let mut out = Vec::new();
        for piece in pieces {
            out.extend(m.push(piece.as_bytes()));
        }
        out.extend(m.finish());
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn masks_for_every_split() {
        let text = "x hunter2 hunter hunter2hunter2 y";
        for i in 0..=text.len() {
            for j in i..=text.len() {
                let got = mask(&["hunter2"], &[&text[..i], &text[i..j], &text[j..]]);
                assert_eq!(got, "x *** hunter ****** y", "{i} {j}");
            }
        }
    }

    #[test]
    fn longer_secret_wins_over_its_prefix() {
        for pieces in [&["abcdef"][..], &["abcd", "ef"][..], &["a", "bcdef"][..]] {
            assert_eq!(mask(&["abcd", "abcdef"], pieces), "***");
        }
        assert_eq!(mask(&["abcd", "abcdef"], &["abcd", "zz"]), "***zz");
    }

    #[test]
    fn lines_of_multiline_secret_are_masked() {
        let key = "BEGIN KEY\nabcdefgh12345\nend";
        assert_eq!(mask(&[key], &[key]), "***");
        assert_eq!(
            mask(&[key], &["> abcdefgh12345\r\n> end"]),
            "> ***\r\n> end"
        );
    }

    #[test]
    fn nothing_is_held_back_without_reason() {
        let mut m = Masker::new(["secret"]);
        assert_eq!(m.push(b"hello se"), b"hello ");
        assert_eq!(m.push(b"lf"), b"self");
    }

    #[test]
    fn shorten_keeps_both_ends_within_limit() {
        let text: String = ('a'..='z').cycle().take(1_000_000).collect();
        let s = shorten(&format!("ZAČÁTEK{text}KONEC"), ANSWER_LIMIT);
        assert!(s.truncated);
        assert_eq!(s.total_chars, 1_000_012);
        assert!(s.text.chars().count() <= ANSWER_LIMIT);
        assert!(s.text.starts_with("ZAČÁTEK") && s.text.ends_with("KONEC"));
        assert!(!shorten("krátký", 6).truncated);
    }

    #[test]
    fn background_positions_survive_dropping() {
        let mut out = BackgroundOutput::new(10);
        out.push(b"0123456789abcde");
        let r = out.read(0, 100);
        assert_eq!((r.text.as_str(), r.start), ("56789abcde", 5));
        assert!(r.older_part_lost && !r.more);
        assert_eq!(r.next_offset, 15);
        out.push(b"fg");
        let r = out.read(15, 1);
        assert_eq!((r.text.as_str(), r.next_offset, r.more), ("f", 16, true));
        assert_eq!(out.read(999, 10).text, "");
    }

    #[test]
    fn background_does_not_split_characters() {
        let mut out = BackgroundOutput::new(100);
        let bytes = "ač".as_bytes();
        out.push(&bytes[..2]);
        let r = out.read(0, 10);
        assert_eq!((r.text.as_str(), r.next_offset), ("a", 1));
        out.push(&bytes[2..]);
        assert_eq!(out.read(1, 10).text, "č");
        out.push(&[0xff, b'x']);
        assert_eq!(out.read(3, 10).text, "\u{fffd}x");
    }
}
