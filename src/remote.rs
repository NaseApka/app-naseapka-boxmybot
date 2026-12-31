//! Files on a remote server of a project (spec features/remote/files.md,
//! remote/R1–R7): the model, rules of paths and permissions and the
//! comparison of folders. The transfer itself is a [`RemoteFs`]: SFTP or
//! FTPS in `remote_client`, in memory in tests.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::project_fs::{Kind, ProjectFs};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "mcp", derive(rmcp::schemars::JsonSchema))]
#[cfg_attr(feature = "mcp", schemars(crate = "rmcp::schemars"))]
pub enum Protocol {
    Sftp,
    Ftps,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "mcp", derive(rmcp::schemars::JsonSchema))]
#[cfg_attr(feature = "mcp", schemars(crate = "rmcp::schemars"))]
pub enum Auth {
    #[default]
    Password,
    Key,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "mcp", derive(rmcp::schemars::JsonSchema))]
#[cfg_attr(feature = "mcp", schemars(crate = "rmcp::schemars"))]
pub enum Access {
    Read,
    #[default]
    ReadWrite,
}

/// `RemoteServer` in `projects.yaml` (spec entities.md); never a password.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteServer {
    pub server_id: String,
    pub name: String,
    pub protocol: Protocol,
    pub host: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    pub username: String,
    #[serde(default)]
    pub auth: Auth,
    pub remote_dir: String,
    #[serde(default)]
    pub permission: Access,
    /// Fingerprints `SHA256:…` of SFTP host keys the user confirmed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub host_keys: Vec<String>,
}

impl RemoteServer {
    pub fn port(&self) -> u16 {
        self.port.unwrap_or(match self.protocol {
            Protocol::Sftp => 22,
            Protocol::Ftps => 21,
        })
    }

    /// What the user confirmed; any change, also by hand, needs a new
    /// confirmation (`remote/R2`).
    pub fn fingerprint(&self) -> String {
        let text = serde_json::to_string(self).unwrap_or_default();
        format!("{:x}", Sha256::digest(text.as_bytes()))
    }

    /// Checks what the user or agent filled in.
    pub fn check(&self) -> Result<(), String> {
        if self.name.trim().is_empty() || self.name.len() > 60 {
            return Err("name must have 1 to 60 characters".into());
        }
        if self.host.trim().is_empty() || self.host.contains(['/', ' ', '@']) {
            return Err("host must be a domain or an address, without a path".into());
        }
        if self.username.trim().is_empty() {
            return Err("username is required".into());
        }
        if !self.remote_dir.starts_with('/') {
            return Err("remote_dir must be an absolute path, such as /www".into());
        }
        if self.remote_dir.split('/').any(|p| p == "..") {
            return Err("remote_dir must not contain ..".into());
        }
        if self.protocol == Protocol::Ftps && self.auth == Auth::Key {
            return Err("FTPS has no keys; use a password".into());
        }
        Ok(())
    }

    /// Names of the items of the password and key in the credential store.
    pub fn secret_item(&self, project_id: &str) -> String {
        format!("project/{project_id}/remote/{}", self.server_id)
    }
}

/// Converts a path relative to `remote_dir` into the full one; `..`,
/// absolute paths and empty parts are refused (`remote/R7`).
pub fn remote_path(server: &RemoteServer, relative: &str) -> Result<String, String> {
    let mut parts = Vec::new();
    for part in relative.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                return Err(format!(
                    "path \"{relative}\" leads outside of {}",
                    server.remote_dir
                ));
            }
            p if p.contains('\0') => return Err("invalid path".into()),
            p => parts.push(p),
        }
    }
    let base = server.remote_dir.trim_end_matches('/');
    Ok(if parts.is_empty() {
        if base.is_empty() {
            "/".into()
        } else {
            base.into()
        }
    } else {
        format!("{base}/{}", parts.join("/"))
    })
}

/// What a tool wants to do; refused beyond the permission (`remote/R5`).
pub fn allow(server: &RemoteServer, needs: Access) -> Result<(), String> {
    if server.permission >= needs {
        Ok(())
    } else {
        Err(format!(
            "permission_denied: server \"{}\" allows only {:?}; the user can change it in the project detail",
            server.name, server.permission
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoteEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    /// Seconds since 1970.
    pub modified: Option<u64>,
}

pub type Pending<'a, T> = Pin<Box<dyn Future<Output = Result<T, String>> + Send + 'a>>;

/// One connection to a server; paths are full.
pub trait RemoteFs: Send {
    fn list<'a>(&'a mut self, dir: &'a str) -> Pending<'a, Vec<RemoteEntry>>;
    fn read<'a>(&'a mut self, path: &'a str) -> Pending<'a, Vec<u8>>;
    fn write<'a>(&'a mut self, path: &'a str, bytes: &'a [u8]) -> Pending<'a, ()>;
    /// Replaces `to` when it exists.
    fn rename<'a>(&'a mut self, from: &'a str, to: &'a str) -> Pending<'a, ()>;
    fn mkdir<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()>;
    fn remove<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()>;
    /// Removes an empty folder.
    fn rmdir<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()>;
}

fn parent_and_name(path: &str) -> (&str, &str) {
    match path.rfind('/') {
        Some(0) => ("/", &path[1..]),
        Some(i) => (&path[..i], &path[i + 1..]),
        None => ("", path),
    }
}

/// Creates the folders on the way; existing ones are fine.
async fn make_dirs(fs: &mut dyn RemoteFs, dir: &str) -> Result<(), String> {
    let mut built = String::new();
    for part in dir.split('/').filter(|p| !p.is_empty()) {
        built.push('/');
        built.push_str(part);
        let (parent, name) = parent_and_name(&built);
        let exists = fs
            .list(parent)
            .await
            .map(|l| l.iter().any(|e| e.name == name && e.is_dir))
            .unwrap_or(false);
        if !exists {
            fs.mkdir(&built).await?;
        }
    }
    Ok(())
}

/// Uploads through `.<name>.boxmybot-part`, so a broken transfer leaves no
/// half file (`remote/R1`).
pub async fn upload(fs: &mut dyn RemoteFs, path: &str, bytes: &[u8]) -> Result<(), String> {
    let (parent, name) = parent_and_name(path);
    make_dirs(fs, parent).await?;
    let part = if parent == "/" {
        format!("/.{name}.boxmybot-part")
    } else {
        format!("{parent}/.{name}.boxmybot-part")
    };
    fs.write(&part, bytes).await?;
    fs.rename(&part, path).await
}

/// All files under `dir`, relative to it.
pub async fn walk(
    fs: &mut dyn RemoteFs,
    dir: &str,
) -> Result<BTreeMap<String, RemoteEntry>, String> {
    walk_all(fs, dir).await.map(|(files, _)| files)
}

/// Files and folders under `dir`, relative to it.
pub async fn walk_all(
    fs: &mut dyn RemoteFs,
    dir: &str,
) -> Result<(BTreeMap<String, RemoteEntry>, BTreeSet<String>), String> {
    let mut out = BTreeMap::new();
    let mut dirs = BTreeSet::new();
    let mut todo = vec![String::new()];
    while let Some(rel) = todo.pop() {
        let full = if rel.is_empty() {
            dir.to_owned()
        } else {
            format!("{dir}/{rel}")
        };
        for entry in fs.list(&full).await? {
            if entry.name == "." || entry.name == ".." {
                continue;
            }
            let path = if rel.is_empty() {
                entry.name.clone()
            } else {
                format!("{rel}/{}", entry.name)
            };
            if entry.is_dir {
                dirs.insert(path.clone());
                todo.push(path);
            } else {
                out.insert(path, entry);
            }
        }
    }
    Ok((out, dirs))
}

/// Files of a folder of the project; protected and linked paths are left
/// out by [`ProjectFs`].
pub fn local_files(
    fs: &ProjectFs,
    dir: &str,
) -> Result<BTreeMap<String, (u64, Option<u64>)>, String> {
    let mut out = BTreeMap::new();
    let mut todo = vec![dir.trim_matches('/').to_owned()];
    while let Some(rel) = todo.pop() {
        let listed = fs
            .list(if rel.is_empty() { "." } else { &rel })
            .map_err(|e| e.to_string())?;
        for entry in listed {
            if entry.name == ".git" {
                continue;
            }
            let path = if rel.is_empty() {
                entry.name.clone()
            } else {
                format!("{rel}/{}", entry.name)
            };
            match entry.kind {
                Kind::Dir => todo.push(path),
                Kind::File => {
                    let modified = entry
                        .modified
                        .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs());
                    out.insert(path, (entry.size, modified));
                }
                _ => {}
            }
        }
    }
    let prefix = dir.trim_matches('/');
    Ok(out
        .into_iter()
        .map(|(k, v)| {
            let rel = if prefix.is_empty() {
                k
            } else {
                k[prefix.len() + 1..].to_owned()
            };
            (rel, v)
        })
        .collect())
}

#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub struct SyncReport {
    pub uploaded: Vec<String>,
    pub skipped: usize,
    /// Files and empty folders not in the source (`remote/R5`).
    pub deleted: Vec<String>,
    pub errors: Vec<String>,
    pub bytes: u64,
}

pub struct SyncPlan {
    pub upload: Vec<String>,
    pub skipped: usize,
    /// Files on the server that are not in the source, whoever made them.
    pub delete: Vec<String>,
    /// Folders with no file of the source under them, deepest first.
    pub delete_dirs: Vec<String>,
}

/// What to transfer: changed size, or newer on the computer; and what the
/// source does not have, to delete (`remote/R5`).
pub fn plan(
    local: &BTreeMap<String, (u64, Option<u64>)>,
    remote: &BTreeMap<String, RemoteEntry>,
    remote_dirs: &BTreeSet<String>,
) -> SyncPlan {
    let mut upload = Vec::new();
    let mut skipped = 0;
    for (path, (size, modified)) in local {
        let same = remote.get(path).is_some_and(|r| {
            r.size == *size && matches!((modified, r.modified), (Some(l), Some(r)) if *l <= r)
        });
        if same {
            skipped += 1;
        } else {
            upload.push(path.clone());
        }
    }
    let delete = remote
        .keys()
        .filter(|path| !local.contains_key(*path))
        .cloned()
        .collect();
    let mut delete_dirs: Vec<String> = remote_dirs
        .iter()
        .filter(|dir| {
            let prefix = format!("{dir}/");
            !local.keys().any(|path| path.starts_with(&prefix))
        })
        .cloned()
        .collect();
    // Deeper folders first, so each is empty when its turn comes.
    delete_dirs.sort_by_key(|d| std::cmp::Reverse(d.matches('/').count()));
    SyncPlan {
        upload,
        skipped,
        delete,
        delete_dirs,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A server in memory.
    #[derive(Default)]
    pub struct Memory {
        pub files: BTreeMap<String, (Vec<u8>, u64)>,
        pub dirs: BTreeSet<String>,
        /// Fails writes of this file, as a broken connection.
        pub break_on: Option<String>,
    }

    impl RemoteFs for Memory {
        fn list<'a>(&'a mut self, dir: &'a str) -> Pending<'a, Vec<RemoteEntry>> {
            Box::pin(async move {
                let prefix = if dir == "/" {
                    "/".to_owned()
                } else {
                    format!("{dir}/")
                };
                let mut out = Vec::new();
                for (path, (bytes, at)) in &self.files {
                    if let Some(name) = path.strip_prefix(&prefix).filter(|n| !n.contains('/')) {
                        out.push(RemoteEntry {
                            name: name.into(),
                            is_dir: false,
                            size: bytes.len() as u64,
                            modified: Some(*at),
                        });
                    }
                }
                for path in &self.dirs {
                    if let Some(name) = path
                        .strip_prefix(&prefix)
                        .filter(|n| !n.contains('/') && !n.is_empty())
                    {
                        out.push(RemoteEntry {
                            name: name.into(),
                            is_dir: true,
                            size: 0,
                            modified: None,
                        });
                    }
                }
                Ok(out)
            })
        }
        fn read<'a>(&'a mut self, path: &'a str) -> Pending<'a, Vec<u8>> {
            Box::pin(async move {
                self.files
                    .get(path)
                    .map(|f| f.0.clone())
                    .ok_or("no such file".into())
            })
        }
        fn write<'a>(&'a mut self, path: &'a str, bytes: &'a [u8]) -> Pending<'a, ()> {
            Box::pin(async move {
                if self.break_on.as_deref().is_some_and(|b| path.contains(b)) {
                    // Half written, then the connection broke.
                    self.files.insert(
                        path.into(),
                        (bytes[..bytes.len() / 2].to_vec(), 9_999_999_999),
                    );
                    return Err("connection lost".into());
                }
                self.files
                    .insert(path.into(), (bytes.to_vec(), 9_999_999_999));
                Ok(())
            })
        }
        fn rename<'a>(&'a mut self, from: &'a str, to: &'a str) -> Pending<'a, ()> {
            Box::pin(async move {
                let f = self.files.remove(from).ok_or("no such file")?;
                self.files.insert(to.into(), f);
                Ok(())
            })
        }
        fn mkdir<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()> {
            Box::pin(async move {
                self.dirs.insert(path.into());
                Ok(())
            })
        }
        fn remove<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()> {
            Box::pin(async move {
                self.files
                    .remove(path)
                    .map(drop)
                    .ok_or("no such file".into())
            })
        }
        fn rmdir<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()> {
            Box::pin(async move {
                let prefix = format!("{path}/");
                if self.files.keys().any(|f| f.starts_with(&prefix)) {
                    return Err("folder not empty".into());
                }
                self.dirs.retain(|d| d != path && !d.starts_with(&prefix));
                Ok(())
            })
        }
    }

    pub fn server(permission: Access) -> RemoteServer {
        RemoteServer {
            server_id: "s1".into(),
            name: "web".into(),
            protocol: Protocol::Sftp,
            host: "example.com".into(),
            port: None,
            username: "u".into(),
            auth: Auth::Password,
            remote_dir: "/www".into(),
            permission,
            host_keys: vec![],
        }
    }

    #[test]
    fn paths_stay_in_remote_dir() {
        // Criterion 6.
        let s = server(Access::ReadWrite);
        assert_eq!(remote_path(&s, "a/b.txt").unwrap(), "/www/a/b.txt");
        assert_eq!(remote_path(&s, "").unwrap(), "/www");
        assert_eq!(remote_path(&s, "/a").unwrap(), "/www/a");
        for bad in ["../x", "a/../../x", "a\\..\\x"] {
            assert!(remote_path(&s, bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn permissions() {
        // Criterion 4.
        let read = server(Access::Read);
        assert!(allow(&read, Access::Read).is_ok());
        assert!(allow(&read, Access::ReadWrite).is_err());
        let write = server(Access::ReadWrite);
        assert!(allow(&write, Access::ReadWrite).is_ok());
    }

    #[test]
    fn any_change_needs_a_new_confirmation() {
        let s = server(Access::ReadWrite);
        let mut changed = s.clone();
        changed.host = "evil.example".into();
        assert_ne!(s.fingerprint(), changed.fingerprint());
        let mut ftps_key = s.clone();
        ftps_key.protocol = Protocol::Ftps;
        ftps_key.auth = Auth::Key;
        assert!(ftps_key.check().is_err());
        let mut relative = s;
        relative.remote_dir = "www".into();
        assert!(relative.check().is_err());
    }

    fn block<T>(f: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(f)
    }

    #[test]
    fn broken_upload_leaves_no_half_file_and_the_next_finishes() {
        // Criterion 5.
        let mut m = Memory {
            break_on: Some("big".into()),
            ..Default::default()
        };
        assert!(block(upload(&mut m, "/www/big.bin", b"0123456789")).is_err());
        assert!(!m.files.contains_key("/www/big.bin"));
        m.break_on = None;
        block(upload(&mut m, "/www/big.bin", b"0123456789")).unwrap();
        assert_eq!(m.files["/www/big.bin"].0, b"0123456789");
        assert!(!m.files.contains_key("/www/.big.bin.boxmybot-part"));
    }

    #[test]
    fn sync_deletes_everything_the_source_lacks() {
        // Criterion 4: also files the app did not upload, and part files.
        let local = BTreeMap::from([("index.html".to_owned(), (10, Some(100)))]);
        let remote = BTreeMap::from([
            (
                "index.html".to_owned(),
                RemoteEntry {
                    name: "index.html".into(),
                    is_dir: false,
                    size: 10,
                    modified: Some(200),
                },
            ),
            (
                "old.html".to_owned(),
                RemoteEntry {
                    name: "old.html".into(),
                    is_dir: false,
                    size: 1,
                    modified: Some(1),
                },
            ),
            (
                "theirs.php".to_owned(),
                RemoteEntry {
                    name: "theirs.php".into(),
                    is_dir: false,
                    size: 1,
                    modified: Some(1),
                },
            ),
        ]);
        let mut remote = remote;
        remote.insert(
            "x/.a.boxmybot-part".to_owned(),
            RemoteEntry {
                name: ".a.boxmybot-part".into(),
                is_dir: false,
                size: 1,
                modified: Some(1),
            },
        );
        let dirs = BTreeSet::from(["x".to_owned(), "x/y".to_owned()]);
        let p = plan(&local, &remote, &dirs);
        assert!(p.upload.is_empty());
        assert_eq!(p.skipped, 1);
        assert_eq!(p.delete, ["old.html", "theirs.php", "x/.a.boxmybot-part"]);
        assert_eq!(p.delete_dirs, ["x/y", "x"]);
    }

    #[test]
    fn changed_files_are_uploaded() {
        let local = BTreeMap::from([
            ("a".to_owned(), (5, Some(300))),
            ("b".to_owned(), (5, Some(100))),
            ("c".to_owned(), (6, Some(100))),
        ]);
        let entry = |size| RemoteEntry {
            name: String::new(),
            is_dir: false,
            size,
            modified: Some(200),
        };
        let remote = BTreeMap::from([
            ("a".to_owned(), entry(5)),
            ("b".to_owned(), entry(5)),
            ("c".to_owned(), entry(5)),
        ]);
        let p = plan(&local, &remote, &BTreeSet::new());
        assert_eq!(p.upload, ["a", "c"]);
    }
}
