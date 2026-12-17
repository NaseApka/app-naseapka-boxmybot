//! Obnovovací kód zálohy (spec features/backup/settings.md §Obnovovací kód,
//! `backup/R3`, `backup/R5`): 25 characters of Crockford Base32 in groups of
//! five, the last five a check. The check is a CRC of degree 25 over the
//! whole code, so every change of one character (5 bits) and every swap of
//! neighbours (at most 10 bits) is found for certain.

/// Crockford Base32 without I, L, O and U.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const DATA: usize = 20;
const LENGTH: usize = 25;
/// x^25 + x^3 + 1: a constant term, so all bursts up to 25 bits are found.
const POLY: u32 = (1 << 25) | (1 << 3) | 1;

fn value(c: char) -> Option<u8> {
    let c = match c.to_ascii_uppercase() {
        'I' | 'L' => '1',
        'O' => '0',
        c => c,
    };
    ALPHABET
        .iter()
        .position(|&a| a as char == c)
        .map(|p| p as u8)
}

/// Remainder of the 5-bit values times x^25.
fn check(values: &[u8]) -> u32 {
    let mut reg: u32 = 0;
    for &v in values {
        for bit in (0..5).rev() {
            let incoming = u32::from((v >> bit) & 1);
            let top = (reg >> 24) & 1;
            reg = (reg << 1) & ((1 << 25) - 1);
            if top ^ incoming == 1 {
                reg ^= POLY & ((1 << 25) - 1);
            }
        }
    }
    reg
}

fn check_values(data: &[u8]) -> [u8; 5] {
    let c = check(data);
    let mut out = [0u8; 5];
    for (i, v) in out.iter_mut().enumerate() {
        *v = ((c >> (20 - 5 * i)) & 31) as u8;
    }
    out
}

fn text(values: &[u8]) -> String {
    values
        .chunks(5)
        .map(|g| {
            g.iter()
                .map(|&v| ALPHABET[v as usize] as char)
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("-")
}

/// A new code from 100 random bits.
pub fn generate() -> Result<String, String> {
    let mut bytes = [0u8; DATA];
    ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut bytes)
        .map_err(|_| "no random numbers")?;
    Ok(from_bytes(&bytes))
}

/// The code of 20 values (5 bits of each byte are used).
pub fn from_bytes(bytes: &[u8; DATA]) -> String {
    let data: Vec<u8> = bytes.iter().map(|b| b & 31).collect();
    let mut values = data.clone();
    values.extend(check_values(&data));
    text(&values)
}

/// What is wrong with a typed code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrong {
    /// Not 25 characters of the alphabet.
    Length(usize),
    /// A character outside the alphabet, at its position (from 1).
    Character(char),
    /// The check does not match; the group (1–5) where the mistake most
    /// likely is, when one change explains it.
    Mistake(Option<usize>),
}

fn values_of(typed: &str) -> Result<Vec<u8>, Wrong> {
    let chars: Vec<char> = typed
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();
    let mut values = Vec::with_capacity(chars.len());
    for c in &chars {
        values.push(value(*c).ok_or(Wrong::Character(*c))?);
    }
    if values.len() != LENGTH {
        return Err(Wrong::Length(values.len()));
    }
    Ok(values)
}

fn valid(values: &[u8]) -> bool {
    check_values(&values[..DATA]) == values[DATA..]
}

/// The code in its canonical form, or what is wrong; case, spaces and
/// dashes do not matter.
pub fn parse(typed: &str) -> Result<String, Wrong> {
    let values = values_of(typed)?;
    if valid(&values) {
        return Ok(text(&values));
    }
    // One substituted character or a swap of neighbours explains it?
    let mut groups = std::collections::BTreeSet::new();
    for i in 0..LENGTH {
        for v in 0..32u8 {
            if v == values[i] {
                continue;
            }
            let mut tried = values.clone();
            tried[i] = v;
            if valid(&tried) {
                groups.insert(i / 5 + 1);
            }
        }
        if i + 1 < LENGTH && values[i] != values[i + 1] {
            let mut tried = values.clone();
            tried.swap(i, i + 1);
            if valid(&tried) {
                groups.insert(i / 5 + 1);
            }
        }
    }
    Err(Wrong::Mistake(if groups.len() == 1 {
        groups.into_iter().next()
    } else {
        None
    }))
}

/// The page to print or attach (`backup/R3`): the code as text and QR,
/// what it is for and how to restore. Texts come from the locales.
pub fn page(code: &str) -> Result<String, String> {
    use crate::i18n::tr;
    let qr = qrcode::QrCode::new(code.as_bytes()).map_err(|e| e.to_string())?;
    let svg = qr
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(220, 220)
        .build();
    let escape = |t: String| {
        t.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    Ok(format!(
        "<!doctype html><html lang=\"cs\"><meta charset=\"utf-8\"><title>{title}</title>\
<style>body{{font-family:sans-serif;max-width:40em;margin:2em auto}}\
.code{{font:bold 1.6em monospace;letter-spacing:.1em;margin:1em 0}}</style>\
<h1>{title}</h1><p>{why}</p><div class=\"code\">{code}</div>{svg}\
<h2>{how_title}</h2><p>{how}</p><p>{keep}</p></html>",
        title = escape(tr("code-page-title")),
        why = escape(tr("code-page-why")),
        code = code,
        svg = svg,
        how_title = escape(tr("code-page-how-title")),
        how = escape(tr("code-page-how")),
        keep = escape(tr("code-page-keep")),
    ))
}

/// `mailto:` with the subject and the text of the message; nothing is sent
/// by the app (`backup/R3`).
pub fn mail_link(code: &str) -> String {
    use crate::i18n::{tr, tr_args};
    let encode = |t: &str| {
        t.bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    (b as char).to_string()
                }
                _ => format!("%{b:02X}"),
            })
            .collect::<String>()
    };
    format!(
        "mailto:?subject={}&body={}",
        encode(&tr("code-page-title")),
        encode(&tr_args("code-mail-body", &[("code", code.into())]))
    )
}

/// The code read from a picture with its QR (`backup/R5`).
pub fn from_picture(path: &std::path::Path) -> Result<String, String> {
    let picture = image::open(path).map_err(|e| e.to_string())?.to_luma8();
    let mut prepared = rqrr::PreparedImage::prepare(picture);
    for grid in prepared.detect_grids() {
        if let Ok((_, content)) = grid.decode() {
            return parse(&content).map_err(|e| format!("{e:?}"));
        }
    }
    Err("no QR code in the picture".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_code_has_five_groups_and_is_valid() {
        let code = generate().unwrap();
        assert_eq!(code.len(), 29);
        assert_eq!(code.split('-').count(), 5);
        assert_eq!(parse(&code).unwrap(), code);
        let sloppy = code.to_lowercase().replace('-', " ");
        assert_eq!(parse(&sloppy).unwrap(), code);
    }

    #[test]
    fn every_single_change_and_swap_is_found_with_its_group() {
        for _ in 0..20 {
            let code = generate().unwrap();
            let values = values_of(&code).unwrap();
            for i in 0..LENGTH {
                for v in 0..32u8 {
                    if v == values[i] {
                        continue;
                    }
                    let mut wrong = values.clone();
                    wrong[i] = v;
                    match parse(&text(&wrong)) {
                        Err(Wrong::Mistake(group)) => {
                            assert!(group.is_none() || group == Some(i / 5 + 1));
                        }
                        other => panic!("{other:?} at {i}"),
                    }
                }
                if i + 1 < LENGTH && values[i] != values[i + 1] {
                    let mut wrong = values.clone();
                    wrong.swap(i, i + 1);
                    assert!(matches!(parse(&text(&wrong)), Err(Wrong::Mistake(_))));
                }
            }
        }
    }

    #[test]
    fn printed_qr_is_read_back() {
        let code = generate().unwrap();
        let qr = qrcode::QrCode::new(code.as_bytes()).unwrap();
        let width = qr.width() as u32;
        let colors = qr.to_colors();
        let (scale, quiet) = (8u32, 4u32);
        let size = (width + 2 * quiet) * scale;
        let picture = image::GrayImage::from_fn(size, size, |x, y| {
            let (mx, my) = (x / scale, y / scale);
            let dark = mx >= quiet
                && my >= quiet
                && mx < quiet + width
                && my < quiet + width
                && colors[((my - quiet) * width + (mx - quiet)) as usize] == qrcode::Color::Dark;
            image::Luma([if dark { 0 } else { 255 }])
        });
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("qr.png");
        picture.save(&path).unwrap();
        assert_eq!(from_picture(&path).unwrap(), code);
        let html = page(&code).unwrap();
        assert!(html.contains(&code) && html.contains("<svg"));
        assert!(mail_link(&code).starts_with("mailto:?subject="));
        assert!(mail_link(&code).contains(&code));
    }

    #[test]
    fn confusable_letters_are_read_as_digits() {
        let code = generate().unwrap();
        let typed = code.replace('1', "l").replace('0', "o");
        assert_eq!(parse(&typed).unwrap(), code);
        assert_eq!(parse("ABC"), Err(Wrong::Length(3)));
        assert!(matches!(
            parse(&format!("{}U", &code[..28])),
            Err(Wrong::Character('U'))
        ));
    }
}
