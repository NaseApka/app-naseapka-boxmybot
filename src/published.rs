//! Servers from Linux published on this computer (spec
//! features/network/published-servers.md, `network/R1`, `network/R13`).
//! Only loopback addresses are bound, so nothing is reachable from the
//! network and the firewall of the system never asks.

use std::collections::HashMap;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use tokio::net::TcpListener;

use crate::linux::{Call, Linux, Project};
use crate::ports::{self, Assignment};
use crate::store::{self, State};

/// How often a published server is checked: is Linux on and does the
/// server still listen.
const CHECK: Duration = Duration::from_secs(3);

/// The answer to the agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub port: u16,
    /// The remembered number of the project is used by another program.
    pub occupied: Option<u16>,
}

impl Outcome {
    pub fn url(&self) -> String {
        format!("http://localhost:{}/", self.port)
    }
}

/// A published server as the window shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub folder: PathBuf,
    pub linux_port: u16,
    pub outcome: Outcome,
}

struct Server {
    outcome: Outcome,
    tasks: Vec<tokio::task::AbortHandle>,
}

impl Drop for Server {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
    }
}

type Key = (PathBuf, u16);

type Listener = Box<dyn Fn(Vec<crate::ports::PublishedAddress>) + Send + Sync>;

#[derive(Default)]
struct Servers(Mutex<HashMap<Key, Server>>, Mutex<Option<Listener>>);

impl Servers {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<Key, Server>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Tells the window; call without holding the lock.
    fn tell(&self) {
        // Read under the lock of the listener: the last call tells the newest.
        if let Some(listener) = &*self.1.lock().unwrap_or_else(|e| e.into_inner()) {
            let list = addresses(&self.lock());
            listener(list);
        }
    }

    fn remove(&self, key: &Key) -> bool {
        let removed = self.lock().remove(key);
        // Dropped outside the lock: it aborts the tasks, maybe this one.
        let found = removed.is_some();
        if found {
            self.tell();
        }
        drop(removed);
        found
    }
}

fn addresses(servers: &HashMap<Key, Server>) -> Vec<crate::ports::PublishedAddress> {
    let mut list: Vec<_> = servers
        .iter()
        .map(|((folder, linux_port), s)| crate::ports::PublishedAddress {
            folder: folder.clone(),
            linux_port: *linux_port,
            port: s.outcome.port,
            occupied: s.outcome.occupied,
        })
        .collect();
    list.sort_by(|a, b| (&a.folder, a.linux_port).cmp(&(&b.folder, b.linux_port)));
    list
}

#[derive(Clone)]
pub struct Published {
    linux: Linux,
    state: PathBuf,
    servers: Arc<Servers>,
}

/// Whether the port can be bound on loopback right now.
fn is_free(port: u16) -> bool {
    std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok()
}

impl Published {
    pub fn new(linux: Linux, state: PathBuf) -> Self {
        Self {
            linux,
            state,
            servers: Arc::default(),
        }
    }

    /// Publishes the server on `linux_port`; the same port again gives the
    /// same address.
    pub async fn publish(
        &self,
        call: &Call,
        project: &Project,
        linux_port: u16,
    ) -> Result<Outcome, String> {
        if linux_port == 0 {
            return Err("port must be 1-65535".to_owned());
        }
        if !call.listening(project, linux_port).await? {
            return Err(format!(
                "nothing listens on port {linux_port} in the project; start the server first \
                 (start_background_command) and publish it when it listens"
            ));
        }
        let key = (project.folder.clone(), linux_port);
        if let Some(server) = self.servers.lock().get(&key) {
            match server.outcome.occupied {
                // Back on the remembered number once it is free.
                Some(occupied) if is_free(occupied) => {}
                _ => return Ok(server.outcome.clone()),
            }
        }
        // The old address ends before the remembered number is bound again.
        self.servers.remove(&key);
        let (listeners, outcome) = self.bind(&project.folder).await?;
        let mut tasks = Vec::new();
        for listener in listeners {
            let serve = serve(listener, self.linux.clone(), project.clone(), linux_port);
            tasks.push(tokio::spawn(serve).abort_handle());
        }
        let watch = watch(
            Arc::downgrade(&self.servers),
            self.linux.clone(),
            project.clone(),
            linux_port,
            call.run_id(),
        );
        tasks.push(tokio::spawn(watch).abort_handle());
        let server = Server {
            outcome: outcome.clone(),
            tasks,
        };
        self.servers.lock().insert(key, server);
        self.servers.tell();
        Ok(outcome)
    }

    /// Picks the number and binds both loopback addresses.
    async fn bind(&self, folder: &Path) -> Result<(Vec<TcpListener>, Outcome), String> {
        let state = State::load(&self.state)?;
        let own = state
            .project(folder)
            .map(|p| p.ports.clone())
            .unwrap_or_default();
        let others: Vec<u16> = state
            .projects
            .iter()
            .filter(|p| !store::same_folder(&p.path, folder))
            .flat_map(|p| p.ports.iter().copied())
            .collect();
        let in_use: Vec<u16> = self
            .servers
            .lock()
            .iter()
            .filter(|((f, _), s)| f == folder && s.outcome.occupied.is_none())
            .map(|(_, s)| s.outcome.port)
            .collect();
        let assignment = ports::assign(&own, &in_use, &others, is_free)
            .ok_or("no free port is left on this computer")?;
        let (wanted, occupied) = match assignment {
            Assignment::Remembered(port) | Assignment::New(port) => (port, None),
            Assignment::Temporary { occupied } => (0, Some(occupied)),
        };
        let v4 = TcpListener::bind((Ipv4Addr::LOCALHOST, wanted))
            .await
            .map_err(|e| format!("cannot open port {wanted} on this computer: {e}"))?;
        let port = v4.local_addr().map_err(|e| e.to_string())?.port();
        let mut listeners = vec![v4];
        // A computer without IPv6 has only the first; browsers fall back to it.
        match TcpListener::bind(SocketAddr::from((Ipv6Addr::LOCALHOST, port))).await {
            Ok(v6) => listeners.push(v6),
            Err(e) => crate::logbook::warning(
                crate::logbook::Component::Network,
                "server_without_ipv6",
                "network/ipv6_bind",
            )
            .os_error(&e)
            .detail(&e)
            .log(),
        }
        if let Assignment::New(port) = assignment {
            let folder = folder.to_owned();
            store::change_state(&self.state, move |state| {
                let ports = &mut state.project_mut(&folder)?.ports;
                if !ports.contains(&port) {
                    ports.push(port);
                    ports.sort_unstable();
                }
                Ok(())
            })?;
        }
        Ok((listeners, Outcome { port, occupied }))
    }

    /// Published servers, for the window.
    pub fn list(&self) -> Vec<Listed> {
        let mut listed: Vec<Listed> = self
            .servers
            .lock()
            .iter()
            .map(|((folder, linux_port), s)| Listed {
                folder: folder.clone(),
                linux_port: *linux_port,
                outcome: s.outcome.clone(),
            })
            .collect();
        listed.sort_by(|a, b| (&a.folder, a.linux_port).cmp(&(&b.folder, b.linux_port)));
        listed
    }

    /// Told about every change of the published servers.
    pub fn set_listener(
        &self,
        listener: impl Fn(Vec<crate::ports::PublishedAddress>) + Send + Sync + 'static,
    ) {
        *self.servers.1.lock().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(listener));
        self.servers.tell();
    }

    /// Ends publishing; the user turned it off in the window.
    pub fn unpublish(&self, folder: &Path, linux_port: u16) -> bool {
        self.servers.remove(&(folder.to_owned(), linux_port))
    }

    /// Ends every address (`ui/R14`).
    pub fn unpublish_all(&self) {
        let removed: Vec<Server> = self.servers.lock().drain().map(|(_, s)| s).collect();
        if !removed.is_empty() {
            self.servers.tell();
        }
    }

    /// Ends every address of a project (deleted, missing folder).
    pub fn unpublish_project(&self, folder: &Path) {
        let removed: Vec<Server> = {
            let mut servers = self.servers.lock();
            let keys: Vec<Key> = servers
                .keys()
                .filter(|(f, _)| f == folder)
                .cloned()
                .collect();
            keys.iter().filter_map(|k| servers.remove(k)).collect()
        };
        if !removed.is_empty() {
            self.servers.tell();
        }
    }
}

/// Passes every connection to the server in Linux. Open connections are
/// never ended for being idle (WebSocket), only with the publishing.
async fn serve(listener: TcpListener, linux: Linux, project: Project, linux_port: u16) {
    let mut connections = tokio::task::JoinSet::new();
    loop {
        let Ok((mut stream, _)) = listener.accept().await else {
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        let linux = linux.clone();
        let project = project.clone();
        while connections.try_join_next().is_some() {}
        connections.spawn(async move {
            let Some(call) = linux.current() else {
                return;
            };
            let tunnel = match call.tunnel(&project, linux_port).await {
                Ok(tunnel) => tunnel,
                Err(e) => {
                    crate::logbook::warning(
                        crate::logbook::Component::Network,
                        "server_not_reached",
                        "network/tunnel_failed",
                    )
                    .detail(&e)
                    .log();
                    return;
                }
            };
            // The connection keeps no Linux awake by itself; its server does.
            drop(call);
            let mut tunnel = tunnel;
            let _ = tokio::io::copy_bidirectional(&mut stream, &mut tunnel).await;
        });
    }
}

/// Ends publishing when Linux turns off or the server stops listening.
async fn watch(
    servers: Weak<Servers>,
    linux: Linux,
    project: Project,
    linux_port: u16,
    run_id: usize,
) {
    loop {
        tokio::time::sleep(CHECK).await;
        let alive = match linux.current() {
            Some(call) if call.run_id() == run_id => {
                // A failed check is not taken for an ended server.
                call.listening(&project, linux_port).await.unwrap_or(true)
            }
            _ => false,
        };
        if !alive {
            if let Some(servers) = servers.upgrade() {
                // Removing the server aborts this task as well.
                servers.remove(&(project.folder.clone(), linux_port));
            }
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_is_plain_localhost() {
        let outcome = Outcome {
            port: 6020,
            occupied: None,
        };
        assert_eq!(outcome.url(), "http://localhost:6020/");
    }

    #[test]
    fn bound_port_is_not_free() {
        let held = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = held.local_addr().unwrap().port();
        assert!(!is_free(port));
        drop(held);
    }

    #[tokio::test]
    async fn new_number_is_remembered_and_occupied_gives_temporary() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("state.yaml");
        let published = Published::new(Linux::without_image(dir.path()), state.clone());
        let folder = dir.path().join("web");
        let (listeners, first) = published.bind(&folder).await.unwrap();
        assert!(first.occupied.is_none());
        // Reachable only from this computer (`network/R13`).
        for listener in &listeners {
            assert!(listener.local_addr().unwrap().ip().is_loopback());
        }
        assert!(first.port >= ports::FIRST_PORT);
        let saved = State::load(&state).unwrap();
        assert_eq!(saved.project(&folder).unwrap().ports, vec![first.port]);
        // Held by "another program": the next bind is temporary.
        let (_, second) = published.bind(&folder).await.unwrap();
        assert_eq!(second.occupied, Some(first.port));
        assert_ne!(second.port, first.port);
        drop(listeners);
        // Another test may have taken the freed number meanwhile.
        if is_free(first.port) {
            let (_, third) = published.bind(&folder).await.unwrap();
            assert_eq!(
                third,
                Outcome {
                    port: first.port,
                    occupied: None
                }
            );
        }
    }
}
