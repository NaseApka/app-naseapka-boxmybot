//! Remote servers of a project in the core: settings, confirmation,
//! passwords and the work of the MCP tools (spec features/remote/files.md).
//! A server belongs to one project; local files are only those of its
//! [`ProjectFs`] (`remote/R7`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::logbook::Actor;
use crate::project_fs::ProjectFs;
use crate::project_secrets::ProjectSecrets;
use crate::remote::{self, Access, Auth, Protocol, RemoteFs, RemoteServer};
use crate::remote_client::{ConnectError, Credential, Ftps, Sftp};
use crate::store::{self, ProjectsFile, State};
use crate::version_files::VersionFiles;

/// What `remote_sync` uploads.
pub enum Source<'a> {
    /// A folder relative to the project.
    Folder(&'a ProjectFs, &'a str),
    /// A saved version; the project folder is not touched.
    Version(&'a VersionFiles<'a>),
}

impl Source<'_> {
    /// Paths with the size and the time of the change, when it is known.
    fn files(&self) -> Result<BTreeMap<String, (u64, Option<u64>)>, String> {
        match self {
            Self::Folder(fs, dir) => remote::local_files(fs, dir),
            Self::Version(version) => Ok(version
                .files
                .iter()
                .map(|(path, blob)| (path.clone(), (blob.size, None)))
                .collect()),
        }
    }

    fn batches(&self, paths: &[String]) -> Vec<Vec<String>> {
        match self {
            Self::Folder(..) => paths.iter().map(|p| vec![p.clone()]).collect(),
            Self::Version(version) => version.batches(paths),
        }
    }

    async fn read(&self, batch: &[String]) -> Result<Vec<Vec<u8>>, String> {
        match self {
            Self::Folder(fs, dir) => {
                let base = dir.trim_matches('/');
                let read = |path: &String| {
                    let path = if base.is_empty() {
                        path.clone()
                    } else {
                        format!("{base}/{path}")
                    };
                    fs.read(&path).map_err(|e| e.to_string())
                };
                batch.iter().map(read).collect()
            }
            Self::Version(version) => version.read(batch).await,
        }
    }
}

/// What the user did with servers in the window; the core carries it out.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RemoteChange {
    /// Saves and confirms; a new password or key when given.
    Save {
        server: RemoteServer,
        secret: Option<crate::project_secrets::Hidden>,
    },
    Delete {
        server_id: String,
    },
    Test {
        server_id: String,
    },
    TrustHostKey {
        server_id: String,
        fingerprint: String,
    },
}

/// Result of Vyzkoušet připojení for the window.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct TestResult {
    pub server_id: String,
    /// `None`: it works.
    pub error: Option<String>,
    pub advice: Option<String>,
    /// Fingerprint the user may confirm.
    pub fingerprint: Option<String>,
}

impl TestResult {
    pub fn of(server_id: &str, result: Result<(), ConnectError>) -> Self {
        match result {
            Ok(()) => Self {
                server_id: server_id.into(),
                error: None,
                advice: None,
                fingerprint: None,
            },
            Err(e) => Self {
                server_id: server_id.into(),
                advice: Some(e.advice()),
                fingerprint: match &e {
                    ConnectError::UnknownHostKey { fingerprint, .. } => Some(fingerprint.clone()),
                    _ => None,
                },
                error: Some(e.for_agent()),
            },
        }
    }
}

pub struct Remote {
    pub projects: PathBuf,
    pub state: PathBuf,
    pub secrets: Option<ProjectSecrets>,
    /// Told every transferred file (`ui/R14`).
    pub progress: crate::running_work::Progress,
}

/// A server with whether its current settings are confirmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub server: RemoteServer,
    pub confirmed: bool,
    pub has_secret: bool,
}

impl Remote {
    pub fn list(&self, folder: &Path) -> Vec<Listed> {
        let config = ProjectsFile::open(self.projects.clone()).get(folder);
        let state = State::load(&self.state).ok();
        let project = state.as_ref().and_then(|s| s.project(folder));
        config
            .remote_servers
            .into_iter()
            .map(|server| {
                let confirmed = project.is_some_and(|p| {
                    p.remote_confirmed.get(&server.server_id) == Some(&server.fingerprint())
                });
                let has_secret = match (project, &self.secrets) {
                    (Some(p), Some(s)) => s
                        .vault()
                        .get(&secret_name(&server, &p.project_id))
                        .ok()
                        .flatten()
                        .is_some(),
                    _ => false,
                };
                Listed {
                    server,
                    confirmed,
                    has_secret,
                }
            })
            .collect()
    }

    /// The agent fills in everything but the password; the server waits
    /// for the user (`remote/R2`).
    pub fn propose(&self, folder: &Path, mut server: RemoteServer) -> Result<(), String> {
        server.check()?;
        let mut file = ProjectsFile::open(self.projects.clone());
        let existing = file.get(folder).remote_servers;
        if let Some(same) = existing.iter().find(|s| s.name == server.name) {
            // Keeps the id (and the password); the change needs a confirmation.
            server.server_id = same.server_id.clone();
            server.host_keys = same.host_keys.clone();
        } else {
            server.server_id =
                crate::secrets::random_hex().map_err(|e| e.to_string())?[..16].to_owned();
            server.host_keys.clear();
        }
        let proposed = server.clone();
        file.update(folder, |c| {
            c.remote_servers.retain(|s| s.name != server.name);
            c.remote_servers.push(server);
        })?;
        self.decided("server_proposed", Actor::Agent, folder, &proposed);
        Ok(())
    }

    /// Saves the user's settings and confirms them (the window only).
    pub fn save_confirmed(&self, folder: &Path, server: RemoteServer) -> Result<(), String> {
        server.check()?;
        let mut file = ProjectsFile::open(self.projects.clone());
        let id = server.server_id.clone();
        let fingerprint = server.fingerprint();
        let confirmed = server.clone();
        file.update(folder, |c| {
            c.remote_servers.retain(|s| s.server_id != id);
            c.remote_servers.push(server);
        })?;
        store::change_state(&self.state, |s| {
            s.project_mut(folder)?
                .remote_confirmed
                .insert(id, fingerprint);
            Ok(())
        })?;
        self.decided("server_confirmed", Actor::User, folder, &confirmed);
        Ok(())
    }

    fn decided(&self, name: &'static str, actor: Actor, folder: &Path, server: &RemoteServer) {
        let state = State::load(&self.state).ok();
        let project = state.as_ref().and_then(|s| s.project(folder));
        let id = project.map(|p| p.project_id.as_str());
        crate::decisions::server(name, actor, id, server);
    }

    pub fn delete(&self, folder: &Path, server_id: &str) -> Result<(), String> {
        let mut file = ProjectsFile::open(self.projects.clone());
        let servers = file.get(folder).remote_servers;
        file.update(folder, |c| {
            c.remote_servers.retain(|s| s.server_id != server_id)
        })?;
        if let Some(server) = servers.iter().find(|s| s.server_id == server_id) {
            self.decided("server_deleted", Actor::User, folder, server);
        }
        let id = store::change_state(&self.state, |s| {
            let p = s.project_mut(folder)?;
            p.remote_confirmed.remove(server_id);
            p.uploaded_paths.remove(server_id);
            Ok(p.project_id.clone())
        })?;
        if let (Some(secrets), Some(server)) = (
            &self.secrets,
            servers.iter().find(|s| s.server_id == server_id),
        ) {
            secrets.vault().delete(&secret_name(server, &id))?;
        }
        Ok(())
    }

    /// Password or private key from the window (`mcp/R18`).
    pub fn set_secret(&self, folder: &Path, server_id: &str, value: &str) -> Result<(), String> {
        let secrets = self
            .secrets
            .as_ref()
            .ok_or_else(crate::project_secrets::unavailable)?;
        let server = self.server_by_id(folder, server_id)?;
        let id = store::change_state(&self.state, |s| {
            Ok(s.project_mut(folder)?.project_id.clone())
        })?;
        secrets
            .vault()
            .set(&secret_name(&server, &id), value.as_bytes())
    }

    fn server_by_id(&self, folder: &Path, server_id: &str) -> Result<RemoteServer, String> {
        ProjectsFile::open(self.projects.clone())
            .get(folder)
            .remote_servers
            .into_iter()
            .find(|s| s.server_id == server_id)
            .ok_or_else(|| "unknown_server".to_owned())
    }

    /// A confirmed server of this project by name; another project's is as
    /// unknown as none (`remote/R7`).
    fn server(&self, folder: &Path, name: &str) -> Result<(RemoteServer, String), String> {
        let listed = self.list(folder);
        let found = listed
            .into_iter()
            .find(|l| l.server.name == name)
            .ok_or_else(|| format!("unknown_server: the project has no server \"{name}\""))?;
        if !found.confirmed {
            return Err(format!(
                "server \"{name}\" waits for the user to confirm it in the BoxMyBot window"
            ));
        }
        let state = State::load(&self.state)?;
        let id = state
            .project(folder)
            .map(|p| p.project_id.clone())
            .ok_or("unknown_server")?;
        Ok((found.server, id))
    }

    async fn connect(
        &self,
        server: &RemoteServer,
        project_id: &str,
    ) -> Result<Box<dyn RemoteFs>, ConnectError> {
        let missing = || ConnectError::Login;
        let secret = self
            .secrets
            .as_ref()
            .and_then(|s| {
                s.vault()
                    .get(&secret_name(server, project_id))
                    .ok()
                    .flatten()
            })
            .ok_or_else(missing)?;
        let secret = String::from_utf8(secret).map_err(|_| missing())?;
        match server.protocol {
            Protocol::Sftp => {
                let credential = match server.auth {
                    Auth::Password => Credential::Password(secret),
                    Auth::Key => Credential::Key(Box::new(
                        crate::remote_client::read_key(&secret)
                            .map_err(|detail| ConnectError::Other { detail })?,
                    )),
                };
                Ok(Box::new(Sftp::connect(server, credential).await?))
            }
            Protocol::Ftps => {
                let server = server.clone();
                let ftps = tokio::task::spawn_blocking(move || Ftps::connect(&server, &secret))
                    .await
                    .map_err(|e| ConnectError::Other {
                        detail: e.to_string(),
                    })??;
                Ok(Box::new(ftps))
            }
        }
    }

    /// Vyzkoušet připojení (`remote/R6`): the server may be unconfirmed.
    pub async fn test(&self, folder: &Path, server_id: &str) -> Result<(), ConnectError> {
        let server = self
            .server_by_id(folder, server_id)
            .map_err(|detail| ConnectError::Other { detail })?;
        let id = State::load(&self.state)
            .ok()
            .and_then(|s| s.project(folder).map(|p| p.project_id.clone()))
            .ok_or(ConnectError::Login)?;
        self.connect(&server, &id).await.map(drop)
    }

    /// The user confirms a fingerprint shown after `unknown_host_key`.
    pub fn trust_host_key(
        &self,
        folder: &Path,
        server_id: &str,
        fingerprint: &str,
    ) -> Result<(), String> {
        let mut server = self.server_by_id(folder, server_id)?;
        if !server.host_keys.iter().any(|k| k == fingerprint) {
            server.host_keys.push(fingerprint.to_owned());
        }
        self.decided("host_key_confirmed", Actor::User, folder, &server);
        self.save_confirmed(folder, server)
    }

    async fn open(
        &self,
        folder: &Path,
        name: &str,
    ) -> Result<(RemoteServer, Box<dyn RemoteFs>), String> {
        let (server, id) = self.server(folder, name)?;
        let fs = self
            .connect(&server, &id)
            .await
            .map_err(|e| e.for_agent())?;
        Ok((server, fs))
    }

    fn about(folder: &Path, server: &RemoteServer, remote_dir: &str, local: &str) -> Value {
        json!({
            "project": folder.file_name().map(|n| n.to_string_lossy().into_owned()),
            "server": server.name,
            "remote_dir": remote_dir,
            "local_dir": local,
        })
    }

    pub async fn tool_list(
        &self,
        folder: &Path,
        name: &str,
        path: &str,
        recursive: bool,
    ) -> Result<Value, String> {
        let (server, mut fs) = self.open(folder, name).await?;
        remote::allow(&server, Access::Read)?;
        let full = remote::remote_path(&server, path)?;
        let entries: Vec<Value> = if recursive {
            remote::walk(fs.as_mut(), &full)
                .await?
                .into_iter()
                .map(|(p, e)| json!({"path": p, "type": "file", "size": e.size, "modified": e.modified}))
                .collect()
        } else {
            fs.list(&full)
                .await?
                .into_iter()
                .filter(|e| e.name != "." && e.name != "..")
                .map(|e| json!({"name": e.name, "type": if e.is_dir {"dir"} else {"file"}, "size": e.size, "modified": e.modified}))
                .collect()
        };
        let mut answer = Self::about(folder, &server, &full, "");
        answer["entries"] = entries.into();
        Ok(answer)
    }

    pub async fn tool_download(
        &self,
        folder: &Path,
        project: &ProjectFs,
        name: &str,
        remote_path: &str,
        local_path: &str,
    ) -> Result<Value, String> {
        let (server, mut fs) = self.open(folder, name).await?;
        remote::allow(&server, Access::Read)?;
        let full = remote::remote_path(&server, remote_path)?;
        let bytes = fs.read(&full).await?;
        project
            .write(local_path, &bytes)
            .map_err(|e| e.to_string())?;
        self.progress.file(bytes.len());
        let mut answer = Self::about(folder, &server, &full, local_path);
        answer["files"] = 1.into();
        answer["bytes"] = bytes.len().into();
        Ok(answer)
    }

    pub async fn tool_upload(
        &self,
        folder: &Path,
        project: &ProjectFs,
        name: &str,
        local_path: &str,
        remote_path: &str,
    ) -> Result<Value, String> {
        let (server, mut fs) = self.open(folder, name).await?;
        remote::allow(&server, Access::ReadWrite)?;
        let full = remote::remote_path(&server, remote_path)?;
        let bytes = project.read(local_path).map_err(|e| e.to_string())?;
        remote::upload(fs.as_mut(), &full, &bytes).await?;
        self.progress.file(bytes.len());
        let relative = full
            .trim_start_matches(server.remote_dir.trim_end_matches('/'))
            .trim_start_matches('/')
            .to_owned();
        self.note_uploaded(folder, &server.server_id, [relative])?;
        let mut answer = Self::about(folder, &server, &full, local_path);
        answer["files"] = 1.into();
        answer["bytes"] = bytes.len().into();
        Ok(answer)
    }

    fn note_uploaded(
        &self,
        folder: &Path,
        server_id: &str,
        paths: impl IntoIterator<Item = String>,
    ) -> Result<(), String> {
        let paths: Vec<String> = paths.into_iter().collect();
        store::change_state(&self.state, |s| {
            s.project_mut(folder)?
                .uploaded_paths
                .entry(server_id.to_owned())
                .or_default()
                .extend(paths);
            Ok(())
        })
    }

    pub async fn tool_sync(
        &self,
        folder: &Path,
        source: Source<'_>,
        name: &str,
        remote_dir: &str,
        delete: bool,
        dry_run: bool,
    ) -> Result<Value, String> {
        let (server, mut fs) = self.open(folder, name).await?;
        self.sync(
            folder,
            source,
            &server,
            fs.as_mut(),
            remote_dir,
            delete,
            dry_run,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn sync(
        &self,
        folder: &Path,
        source: Source<'_>,
        server: &RemoteServer,
        fs: &mut dyn RemoteFs,
        remote_dir: &str,
        delete: bool,
        dry_run: bool,
    ) -> Result<Value, String> {
        remote::allow(
            server,
            if delete {
                Access::ReadWriteDelete
            } else {
                Access::ReadWrite
            },
        )?;
        let full = remote::remote_path(server, remote_dir)?;
        let local = source.files()?;
        // A folder not made yet is empty.
        let remote_files = remote::walk(fs, &full).await.unwrap_or_default();
        let base_rel = full
            .trim_start_matches(server.remote_dir.trim_end_matches('/'))
            .trim_start_matches('/')
            .to_owned();
        let join = |p: &str| {
            if base_rel.is_empty() {
                p.to_owned()
            } else {
                format!("{base_rel}/{p}")
            }
        };
        let uploaded_before: std::collections::BTreeSet<String> = State::load(&self.state)?
            .project(folder)
            .and_then(|p| p.uploaded_paths.get(&server.server_id).cloned())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|p| {
                if base_rel.is_empty() {
                    Some(p)
                } else {
                    p.strip_prefix(&format!("{base_rel}/")).map(str::to_owned)
                }
            })
            .collect();
        let mut plan = remote::plan(&local, &remote_files, &uploaded_before, delete);
        if let Source::Version(version) = &source {
            // A version has no times of files, e.g. going back to an older
            // one: the same size means the content decides.
            let mut changed = Vec::new();
            for path in plan.upload {
                let blob = &version.files[&path];
                let same = remote_files.get(&path).is_some_and(|r| r.size == blob.size)
                    && fs
                        .read(&format!("{full}/{path}"))
                        .await
                        .is_ok_and(|bytes| blob.is(&bytes));
                if same {
                    plan.skipped += 1;
                } else {
                    changed.push(path);
                }
            }
            plan.upload = changed;
        }
        let mut report = remote::SyncReport {
            skipped: plan.skipped,
            not_deleted: plan.not_deleted,
            ..Default::default()
        };
        if dry_run {
            report.uploaded = plan.upload;
            report.deleted = plan.delete;
        } else {
            for batch in source.batches(&plan.upload) {
                let contents = match source.read(&batch).await {
                    Ok(contents) => contents,
                    Err(e) => {
                        let failed = batch.iter().map(|path| format!("{path}: {e}"));
                        report.errors.extend(failed);
                        continue;
                    }
                };
                for (path, bytes) in batch.into_iter().zip(contents) {
                    match remote::upload(fs, &format!("{full}/{path}"), &bytes).await {
                        Ok(()) => {
                            report.bytes += bytes.len() as u64;
                            self.progress.file(bytes.len());
                            self.note_uploaded(folder, &server.server_id, [join(&path)])?;
                            report.uploaded.push(path);
                        }
                        Err(e) => report.errors.push(format!("{path}: {e}")),
                    }
                }
            }
            for path in plan.delete {
                match fs.remove(&format!("{full}/{path}")).await {
                    Ok(()) => report.deleted.push(path),
                    Err(e) => report.errors.push(format!("{path}: {e}")),
                }
            }
        }
        let mut answer = match &source {
            Source::Folder(_, dir) => Self::about(folder, server, &full, dir),
            Source::Version(version) => {
                let mut answer = Self::about(folder, server, &full, "");
                answer["version"] = version.version.as_str().into();
                answer
            }
        };
        answer["dry_run"] = dry_run.into();
        answer["result"] = serde_json::to_value(&report).map_err(|e| e.to_string())?;
        Ok(answer)
    }

    pub async fn tool_delete(
        &self,
        folder: &Path,
        name: &str,
        remote_path: &str,
    ) -> Result<Value, String> {
        let (server, mut fs) = self.open(folder, name).await?;
        remote::allow(&server, Access::ReadWriteDelete)?;
        let full = remote::remote_path(&server, remote_path)?;
        if full == server.remote_dir.trim_end_matches('/') {
            return Err("remote_path must name a file inside remote_dir".into());
        }
        fs.remove(&full).await?;
        let mut answer = Self::about(folder, &server, &full, "");
        answer["deleted"] = true.into();
        Ok(answer)
    }
}

impl Remote {
    /// Carries out a change from the window; `Test` returns its result.
    pub async fn apply(
        &self,
        folder: &Path,
        change: RemoteChange,
    ) -> Result<Option<TestResult>, String> {
        match change {
            RemoteChange::Save { mut server, secret } => {
                if server.server_id.is_empty() {
                    server.server_id =
                        crate::secrets::random_hex().map_err(|e| e.to_string())?[..16].to_owned();
                }
                let id = server.server_id.clone();
                self.save_confirmed(folder, server)?;
                if let Some(secret) = secret.filter(|s| !s.0.is_empty()) {
                    self.set_secret(folder, &id, &secret.0)?;
                }
                Ok(None)
            }
            RemoteChange::Delete { server_id } => self.delete(folder, &server_id).map(|()| None),
            RemoteChange::TrustHostKey {
                server_id,
                fingerprint,
            } => self
                .trust_host_key(folder, &server_id, &fingerprint)
                .map(|()| None),
            RemoteChange::Test { server_id } => {
                let result = self.test(folder, &server_id).await;
                Ok(Some(TestResult::of(&server_id, result)))
            }
        }
    }
}

fn secret_name(server: &RemoteServer, project_id: &str) -> String {
    server.secret_item(project_id)
}

/// Removes passwords of all servers of a project whose data are deleted.
pub fn delete_all(secrets: &ProjectSecrets, servers: &[RemoteServer], project_id: &str) {
    for server in servers {
        let _ = secrets.vault().delete(&secret_name(server, project_id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::tests::server;
    use std::sync::Arc;

    fn world() -> (tempfile::TempDir, Remote, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a");
        let b = dir.path().join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let remote = Remote {
            projects: dir.path().join("projects.yaml"),
            state: dir.path().join("state.yaml"),
            secrets: Some(ProjectSecrets::new(Arc::new(
                crate::vault::Memory::default(),
            ))),
            progress: Default::default(),
        };
        (dir, remote, a, b)
    }

    #[test]
    fn proposal_waits_and_any_change_needs_confirmation() {
        // Criterion 1, remote/R2.
        let (_dir, r, a, _) = world();
        r.propose(&a, server(Access::ReadWrite)).unwrap();
        let listed = r.list(&a);
        assert_eq!(listed.len(), 1);
        assert!(!listed[0].confirmed);
        assert!(
            r.server(&a, "web")
                .unwrap_err()
                .contains("waits for the user")
        );
        r.save_confirmed(&a, listed[0].server.clone()).unwrap();
        assert!(r.list(&a)[0].confirmed);
        // The agent changes the host: confirmation is gone.
        let mut changed = server(Access::ReadWrite);
        changed.host = "other.example".into();
        r.propose(&a, changed).unwrap();
        assert!(!r.list(&a)[0].confirmed);
        // So does an edit of projects.yaml by hand.
        r.save_confirmed(&a, r.list(&a)[0].server.clone()).unwrap();
        let text = std::fs::read_to_string(&r.projects).unwrap();
        std::fs::write(&r.projects, text.replace("read_write", "read_write_delete")).unwrap();
        assert!(!r.list(&a)[0].confirmed);
    }

    #[test]
    fn server_of_another_project_is_unknown() {
        // Criterion 6, remote/R7.
        let (_dir, r, a, b) = world();
        r.propose(&a, server(Access::ReadWrite)).unwrap();
        r.save_confirmed(&a, r.list(&a)[0].server.clone()).unwrap();
        assert!(
            r.server(&b, "web")
                .unwrap_err()
                .starts_with("unknown_server")
        );
        assert!(r.server(&a, "web").is_ok());
    }

    #[test]
    fn password_is_in_the_store_not_in_files() {
        let (_dir, r, a, _) = world();
        r.propose(&a, server(Access::ReadWrite)).unwrap();
        let id = r.list(&a)[0].server.server_id.clone();
        r.set_secret(&a, &id, "very-secret-pass").unwrap();
        assert!(r.list(&a)[0].has_secret);
        for file in [&r.projects, &r.state] {
            assert!(
                !std::fs::read_to_string(file)
                    .unwrap()
                    .contains("very-secret-pass")
            );
        }
        r.delete(&a, &id).unwrap();
        assert!(r.list(&a).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn going_back_to_an_older_version_uploads_files_of_the_same_size() {
        use crate::remote::tests::Memory;
        use crate::version_files::tests::{Local, block, git};
        let (_dir, r, a, _) = world();
        r.propose(&a, server(Access::ReadWriteDelete)).unwrap();
        let target = r.list(&a)[0].server.clone();
        git(&a, &["init", "-q", "-b", "main"]);
        for (n, text) in [("1", "old"), ("2", "new")] {
            std::fs::write(a.join("index.html"), text).unwrap();
            std::fs::write(a.join("same.css"), "same").unwrap();
            if n == "2" {
                std::fs::write(a.join("extra.html"), "x").unwrap();
            }
            git(&a, &["add", "-A"]);
            git(&a, &["commit", "-q", "-m", n]);
            git(&a, &["tag", "-a", &format!("v{n}"), "-m", n]);
        }
        let shell = Local(a.clone());
        let mut fs = Memory::default();
        let mut sync = |version: &str, dry_run: bool| {
            let files = block(VersionFiles::load(&shell, version)).unwrap();
            let source = Source::Version(&files);
            block(r.sync(&a, source, &target, &mut fs, "", true, dry_run)).unwrap()
        };
        let first = sync("v2", false);
        assert_eq!(first["result"]["uploaded"].as_array().unwrap().len(), 3);
        let dry = sync("v1", true);
        let back = sync("v1", false);
        for answer in [&dry, &back] {
            assert_eq!(answer["version"], "v1");
            assert_eq!(answer["result"]["uploaded"], json!(["index.html"]));
            assert_eq!(answer["result"]["skipped"], 1);
            assert_eq!(answer["result"]["deleted"], json!(["extra.html"]));
        }
        assert_eq!(fs.files["/www/index.html"].0, b"old");
        assert_eq!(std::fs::read(a.join("index.html")).unwrap(), b"new");
    }
}
