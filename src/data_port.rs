//! Which serial port carries the project folder without SSH (spec runtime.md
//! §Datový port složky projektu, `sandbox/R17`, `sandbox/R18`). Kept only in
//! the memory of the core, for one run of the emulator.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Ports that must stay free for SSH connections after a data port is given.
pub const KEEP_FOR_SSH: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Owner {
    project_id: String,
    folder: PathBuf,
}

#[derive(Debug)]
pub struct DataPorts {
    /// Ports projects may use, data and SSH together.
    pool: Vec<u8>,
    assigned: HashMap<u8, Owner>,
    /// Out of use until the emulator starts again.
    retired: HashSet<u8>,
    /// A session is on the port or has not released its folder yet.
    busy: HashSet<u8>,
}

impl DataPorts {
    pub fn new(pool: impl IntoIterator<Item = u8>) -> Self {
        Self {
            pool: pool.into_iter().collect(),
            assigned: HashMap::new(),
            retired: HashSet::new(),
            busy: HashSet::new(),
        }
    }

    /// Whether SSH may not use `port`: it is given to a project or retired.
    pub fn reserved(&self, port: u8) -> bool {
        self.assigned.contains_key(&port) || self.retired.contains(&port)
    }

    /// The data port for a new session of the project, marked busy; `None`
    /// means the folder goes over SSH. `ssh_used` tells the ports SSH
    /// connections hold now.
    pub fn take(
        &mut self,
        project_id: &str,
        folder: &Path,
        ssh_used: impl Fn(u8) -> bool,
    ) -> Option<u8> {
        let mine = self
            .assigned
            .iter()
            .find(|(_, o)| o.project_id == project_id)
            .map(|(port, o)| (*port, o.folder == folder));
        match mine {
            Some((port, true)) => {
                if self.busy.contains(&port) {
                    // The previous session still holds the folder.
                    return None;
                }
                self.busy.insert(port);
                return Some(port);
            }
            // Another folder of the project: never the same port.
            Some((port, false)) => self.retire(port),
            None => {}
        }
        let free: Vec<u8> = self
            .pool
            .iter()
            .copied()
            .filter(|p| !self.reserved(*p) && !ssh_used(*p))
            .collect();
        // The last free ports stay for SSH; the highest one is taken, SSH
        // takes the lowest.
        if free.len() < KEEP_FOR_SSH + 1 {
            return None;
        }
        let port = *free.last()?;
        self.assigned.insert(
            port,
            Owner {
                project_id: project_id.to_owned(),
                folder: folder.to_owned(),
            },
        );
        self.busy.insert(port);
        Some(port)
    }

    /// The session ended and its folder is released: the port may serve
    /// the same project again.
    pub fn released(&mut self, port: u8) {
        self.busy.remove(&port);
    }

    /// Never used again in this run of the emulator.
    pub fn retire(&mut self, port: u8) {
        self.assigned.remove(&port);
        self.busy.remove(&port);
        self.retired.insert(port);
    }

    #[cfg(test)]
    fn assigned_to(&self, port: u8) -> Option<&str> {
        self.assigned.get(&port).map(|o| o.project_id.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ports() -> DataPorts {
        DataPorts::new(2..=30)
    }

    #[test]
    fn a_project_keeps_its_port_after_the_session_ends() {
        let mut p = ports();
        let port = p.take("a", Path::new("/r/a"), |_| false).unwrap();
        // Busy until the folder is released: no second session meanwhile.
        assert_eq!(p.take("a", Path::new("/r/a"), |_| false), None);
        p.released(port);
        assert_eq!(p.take("a", Path::new("/r/a"), |_| false), Some(port));
        assert_eq!(p.assigned_to(port), Some("a"));
    }

    #[test]
    fn a_port_belongs_to_one_project() {
        let mut p = ports();
        let a = p.take("a", Path::new("/r/a"), |_| false).unwrap();
        p.released(a);
        let b = p.take("b", Path::new("/r/b"), |_| false).unwrap();
        assert_ne!(a, b);
        assert!(p.reserved(a) && p.reserved(b));
    }

    #[test]
    fn another_folder_retires_the_port() {
        let mut p = ports();
        let old = p.take("a", Path::new("/r/a"), |_| false).unwrap();
        p.released(old);
        let new = p.take("a", Path::new("/r/moved"), |_| false).unwrap();
        assert_ne!(old, new);
        assert!(p.reserved(old), "a retired port is not given to SSH either");
        assert_eq!(p.assigned_to(old), None);
    }

    #[test]
    fn five_ports_stay_free_for_ssh() {
        let mut p = DataPorts::new(2..=9);
        // 8 ports: data for 3 projects leaves 5.
        for (n, id) in ["a", "b", "c"].iter().enumerate() {
            let folder = PathBuf::from(format!("/r/{id}"));
            assert!(p.take(id, &folder, |_| false).is_some(), "project {n}");
        }
        assert_eq!(p.take("d", Path::new("/r/d"), |_| false), None);
        // Ports SSH holds count as used.
        let mut q = DataPorts::new(2..=9);
        assert_eq!(q.take("a", Path::new("/r/a"), |port| port < 5), None);
    }

    #[test]
    fn a_retired_port_is_never_given_again() {
        let mut p = DataPorts::new(2..=7);
        let port = p.take("a", Path::new("/r/a"), |_| false).unwrap();
        p.retire(port);
        // 5 ports left: none for data any more.
        assert_eq!(p.take("a", Path::new("/r/a"), |_| false), None);
    }
}
