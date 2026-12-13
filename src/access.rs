//! What the core does with the access of agents to projects
//! (features/mcp/project-access.md): carries out the user's decisions,
//! removes grants and ends projects left without one.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::linux::Linux;
use crate::project_access::{Interrupted, WorkStopped};
use crate::project_requests::{Decision, ProjectRequests};
use crate::published::Published;
use crate::store;

/// Linux is turned off forcibly after this (`ui/R14`).
const STOP_LIMIT: Duration = Duration::from_secs(4);

/// How often expired grants are looked for besides every call.
pub const EXPIRY_CHECK: Duration = Duration::from_secs(3600);

#[derive(Clone)]
pub struct Access {
    pub requests: Arc<ProjectRequests>,
    pub domain_requests: Arc<crate::domain_requests::DomainRequests>,
    pub published: Published,
    pub linux: Linux,
    pub runtime: tokio::runtime::Handle,
    pub state: PathBuf,
}

impl Access {
    /// The user's decision about a request: creates the folder of a new
    /// project, saves the grant, then answers the agent.
    pub fn decide(&self, decision: &Decision) -> Result<(), String> {
        let request = self
            .requests
            .find(decision.id)
            .ok_or("the request is no longer open")?;
        if !decision.allow {
            self.requests.decide(decision.id, None);
            return Ok(());
        }
        let folder = &request.folder;
        if request.create {
            let root = folder.parent().ok_or("the project has no root folder")?;
            let name = folder.file_name().unwrap_or_default().to_string_lossy();
            crate::projects::create(root, &name).map_err(|e| e.to_string())?;
        }
        let now = crate::agents::now();
        let token = store::change_state(&self.state, |s| s.grant(folder, &request.client, now))?;
        self.requests.decide(decision.id, Some(token));
        Ok(())
    }

    /// Removes a grant at once; a project without any grant is ended.
    pub fn revoke(&self, grant_id: &str) -> Result<(), String> {
        let folder = store::change_state(&self.state, |s| {
            let folder = s.revoke(grant_id);
            Ok(folder.filter(|f| !s.is_granted(f)))
        })?;
        if let Some(folder) = folder {
            self.end(&folder);
        }
        Ok(())
    }

    /// Drops expired grants and ends their projects.
    pub fn expire(&self) -> Result<(), String> {
        let now = crate::agents::now();
        let ended = store::change_state(&self.state, |s| Ok(s.expire(now)))?;
        for folder in ended {
            self.end(&folder);
        }
        Ok(())
    }

    /// Ends the published servers and everything of the project in Linux.
    pub fn end(&self, folder: &Path) {
        self.published.unpublish_project(folder);
        let (linux, folder) = (self.linux.clone(), folder.to_owned());
        self.runtime.spawn(async move {
            if let Some(call) = linux.current()
                && let Err(e) = call.end_project(&folder).await
            {
                eprintln!("access: cannot end {}: {e}", folder.display());
            }
        });
    }

    /// Zastavit práci: remembers it first, so that no call gets through,
    /// then ends everything and turns Linux off (`ui/R14`).
    pub fn stop_work(&self) -> Result<(), String> {
        let call = self.linux.current();
        let interrupted = call
            .as_ref()
            .map(|c| c.running_commands())
            .unwrap_or_default()
            .into_iter()
            .map(|(folder, command, ran)| Interrupted {
                project: folder
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                command: command.chars().take(80).collect(),
                ran_seconds: ran.as_secs(),
            })
            .collect();
        drop(call);
        let at = crate::agents::now();
        store::change_state(&self.state, |s| {
            s.work_stopped = Some(WorkStopped { at, interrupted });
            Ok(())
        })?;
        self.requests.deny_all();
        self.domain_requests.deny_all();
        self.published.unpublish_all();
        let linux = self.linux.clone();
        self.runtime
            .spawn(async move { linux.stop(STOP_LIMIT).await });
        Ok(())
    }

    /// Pokračovat: calls work again; nothing starts by itself.
    pub fn resume_work(&self) -> Result<(), String> {
        store::change_state(&self.state, |s| {
            s.work_stopped = None;
            Ok(())
        })
    }

    pub fn is_stopped(&self) -> bool {
        store::State::load(&self.state).is_ok_and(|s| s.work_stopped.is_some())
    }

    /// Checks expiry every hour for the life of the process.
    pub fn watch_expiry(self) {
        std::thread::spawn(move || {
            loop {
                if let Err(e) = self.expire() {
                    eprintln!("access: {e}");
                }
                std::thread::sleep(EXPIRY_CHECK);
            }
        });
    }
}
