//! Port numbers of published servers (spec
//! features/network/published-servers.md §Čísla portů).

/// A server of a project published on this computer, for the window.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PublishedAddress {
    pub folder: std::path::PathBuf,
    /// Port of the server in Linux.
    pub linux_port: u16,
    /// Port on this computer: `http://localhost:<port>/`.
    pub port: u16,
    /// The remembered number is used by another program; the address is temporary.
    pub occupied: Option<u16>,
}

/// First number handed out to a project.
pub const FIRST_PORT: u16 = 6020;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assignment {
    /// The project's remembered number.
    Remembered(u16),
    /// A new number; the caller stores it permanently with the project.
    New(u16),
    /// The remembered number is occupied by another program; the caller binds
    /// any free port outside the assigned ones and tells the agent.
    Temporary { occupied: u16 },
}

/// Picks a number for another server of a project.
///
/// `own` are the numbers remembered by the project, `in_use` those of them
/// already publishing a server, `others` the numbers of all other projects
/// and `is_free` asks Windows whether the port can be bound now.
pub fn assign(
    own: &[u16],
    in_use: &[u16],
    others: &[u16],
    is_free: impl Fn(u16) -> bool,
) -> Option<Assignment> {
    let mut idle: Vec<u16> = own
        .iter()
        .copied()
        .filter(|p| !in_use.contains(p))
        .collect();
    idle.sort_unstable();
    if let Some(&port) = idle.first() {
        return Some(if is_free(port) {
            Assignment::Remembered(port)
        } else {
            Assignment::Temporary { occupied: port }
        });
    }
    (FIRST_PORT..=u16::MAX)
        .find(|p| !own.contains(p) && !others.contains(p) && is_free(*p))
        .map(Assignment::New)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_is_lowest_unassigned_free() {
        let got = assign(&[], &[], &[6020, 6022], |p| p != 6021);
        assert_eq!(got, Some(Assignment::New(6023)));
        assert_eq!(assign(&[], &[], &[], |_| true), Some(Assignment::New(6020)));
    }

    #[test]
    fn remembered_is_reused_lowest_first() {
        let own = [6025, 6021];
        assert_eq!(
            assign(&own, &[], &[], |_| true),
            Some(Assignment::Remembered(6021))
        );
        assert_eq!(
            assign(&own, &[6021], &[], |_| true),
            Some(Assignment::Remembered(6025))
        );
        assert_eq!(
            assign(&own, &[6021, 6025], &[6020], |_| true),
            Some(Assignment::New(6022))
        );
    }

    #[test]
    fn occupied_number_is_kept_for_later() {
        assert_eq!(
            assign(&[6020], &[], &[], |_| false),
            Some(Assignment::Temporary { occupied: 6020 })
        );
    }
}
