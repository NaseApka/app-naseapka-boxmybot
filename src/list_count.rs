//! Item count in the overview header (architecture.md §6d Počet položek
//! přehledu, SPEC.md §Počet položek přehledu).

/// Title with the total count of filtered items, e.g. "Název (1 234)".
/// An unknown count (`None`) shows the bare title, never zero.
pub fn counted_title(title: &str, total: Option<usize>) -> String {
    match total {
        Some(total) => format!("{title} ({})", group_thousands(total)),
        None => title.to_owned(),
    }
}

/// Groups digits by three with a no-break space (Czech convention).
fn group_thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{a0}');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_thousands() {
        assert_eq!(counted_title("Název", Some(1234)), "Název (1\u{a0}234)");
        assert_eq!(counted_title("Název", Some(12)), "Název (12)");
        assert_eq!(
            counted_title("Název", Some(1_000_000)),
            "Název (1\u{a0}000\u{a0}000)"
        );
    }

    #[test]
    fn unknown_count_is_not_zero() {
        assert_eq!(counted_title("Název", None), "Název");
    }
}
