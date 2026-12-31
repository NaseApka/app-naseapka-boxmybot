//! The core side of the network gate (spec features/network/domains.md
//! §Kontrola v jádru). `netgate` in Linux hands every connection of a project
//! over the tunnel of that project, so the project is known from the tunnel,
//! never from Linux. Here every rule is applied: the permission, the
//! protocol, the address the name leads to. Then the core connects itself.

use std::collections::HashMap;
use std::future::Future;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::domains::{self, Grant, Permission, Protocol, Reason, Source};
use crate::logbook::{self, Actor, Component, Level};
use crate::proxy_policy::{self as policy, HttpGate, Reach, Start, TcpWatch};
use crate::store::{self, ProjectsFile, State};

/// Port of the reverse tunnel in the network of a project (netgate's CORE_PORT).
pub const TUNNEL_PORT: u16 = 1081;
/// A blocked connection ends within this time (`network/R7`); a little of it
/// is spent on recognizing the protocol for the record.
const SNIFF: Duration = Duration::from_millis(300);
const CONNECT: Duration = Duration::from_secs(10);
/// How often an open connection checks its permission still exists.
const RECHECK: Duration = Duration::from_secs(5);
const LINE_LIMIT: usize = 300;
/// Blocked connections kept in memory for `run_command`.
const RECENT_LIMIT: usize = 1000;

type Resolved = std::io::Result<Vec<SocketAddr>>;
pub type Resolve =
    Arc<dyn Fn(String, u16) -> Pin<Box<dyn Future<Output = Resolved> + Send>> + Send + Sync>;

/// What the core needs to know about the world; tests replace it.
#[derive(Clone)]
pub struct World {
    pub resolve: Resolve,
    /// Where an address leads; by default [`policy::reach`] with the
    /// addresses of this computer.
    pub reach: Arc<dyn Fn(IpAddr) -> Reach + Send + Sync>,
}

impl World {
    pub fn real() -> Self {
        let own = own_addresses();
        Self {
            resolve: Arc::new(|name, port| {
                Box::pin(async move {
                    let found = tokio::net::lookup_host((name.as_str(), port)).await?;
                    Ok(found.collect())
                })
            }),
            reach: Arc::new(move |ip| policy::reach(ip, &own)),
        }
    }
}

/// Addresses of this computer the traffic leaves from. No packet is sent:
/// connecting a UDP socket only picks the route.
fn own_addresses() -> Vec<IpAddr> {
    let mut own = Vec::new();
    for (bind, to) in [("0.0.0.0:0", "192.0.2.1:9"), ("[::]:0", "[2001:db8::1]:9")] {
        if let Ok(socket) = std::net::UdpSocket::bind(bind)
            && socket.connect(to).is_ok()
            && let Ok(local) = socket.local_addr()
        {
            own.push(local.ip());
        }
    }
    own
}

/// A blocked connection as `run_command` reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocked {
    pub domain: String,
    pub port: u16,
    pub protocol: Option<Protocol>,
    pub reason: Reason,
}

struct Recent {
    folder: PathBuf,
    at: Instant,
    blocked: Blocked,
}

/// The "folder" of the namespace `system` of apt (spec linux.md
/// §Systémové balíčky): no project has it, so no exception or set applies.
pub const SYSTEM: &str = "\u{0}system";

pub struct Gate {
    projects: PathBuf,
    state: PathBuf,
    world: World,
    /// Open FTPS control connections: project and server address.
    ftps: Mutex<HashMap<(PathBuf, IpAddr), usize>>,
    recent: Mutex<Vec<Recent>>,
    work: crate::running_work::Work,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Where the connection goes and under which permission.
struct Decision {
    protocol: Protocol,
    grant: Grant,
    /// Data of the program read while deciding, to be sent first.
    head: Vec<u8>,
}

enum Failure {
    Blocked(Option<Protocol>, Reason),
    /// Allowed, but the server cannot be reached.
    Unreachable,
    /// The program left; nothing to record.
    Gone,
}

impl Gate {
    pub fn new(projects: PathBuf, state: PathBuf, world: World) -> Self {
        Self {
            projects,
            state,
            world,
            ftps: Mutex::default(),
            recent: Mutex::default(),
            work: crate::running_work::Work::default(),
        }
    }

    /// Id of the project for the records.
    pub fn project_id(&self, folder: &Path) -> Option<String> {
        let state = State::load(&self.state).ok()?;
        Some(state.project(folder)?.project_id.clone())
    }

    /// What agents do now (`ui/R14`).
    pub fn work(&self) -> &crate::running_work::Work {
        &self.work
    }

    /// `projects.yaml` the gate reads.
    pub fn projects_path(&self) -> &Path {
        &self.projects
    }

    /// Connections of the project blocked since `since`.
    pub fn blocked_since(&self, folder: &Path, since: Instant) -> Vec<Blocked> {
        let mut out: Vec<Blocked> = Vec::new();
        for r in lock(&self.recent).iter() {
            if r.folder == folder && r.at >= since && !out.contains(&r.blocked) {
                out.push(r.blocked.clone());
            }
        }
        out
    }

    /// One connection from the tunnel of the project at `folder`, or of the
    /// namespace `system` of apt at [`SYSTEM`].
    pub async fn handle<S>(self: Arc<Self>, folder: PathBuf, mut stream: S)
    where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let Some(line) = read_line(&mut stream).await else {
            return;
        };
        let mut words = line.split(' ');
        match (words.next(), words.next(), words.next(), words.next()) {
            (Some("D"), Some(name), None, _) => {
                let exists = self.name_exists(name).await;
                let _ = stream.write_all(if exists { b"1\n" } else { b"0\n" }).await;
                let _ = stream.shutdown().await;
            }
            (Some("C"), Some(target), Some("80"), None)
                if target.eq_ignore_ascii_case(crate::git_relay_http::HOST)
                    && folder != Path::new(SYSTEM) =>
            {
                // The backup of this project, never another repository
                // (`github/R7`).
                let (target, upstream) = backup_target(&self.state, &folder, &self.work);
                let id = crate::secrets::random_hex().unwrap_or_else(|_| "0".into());
                let guard: crate::git_relay_http::FetchGuard = {
                    let (state, folder) = (self.state.clone(), folder.clone());
                    Box::new(move |upstream, repository, wants| {
                        let known = State::load(&state)?
                            .project(&folder)
                            .map(|p| p.withheld_files.clone())
                            .unwrap_or_default();
                        let now = crate::withheld::before_fetch(
                            upstream, repository, &folder, wants, &known,
                        )?;
                        store::change_state(&state, |s| {
                            s.project_mut(&folder)?.withheld_files = now;
                            Ok(())
                        })
                    })
                };
                if crate::git_relay_http::serve(stream, target, upstream, id, Some(guard)).await {
                    let (state, at) = (self.state.clone(), crate::project_access::now());
                    let saving = tokio::task::spawn_blocking(move || {
                        crate::backup::pushed(&state, &folder, at)
                    });
                    if let Ok(Err(e)) = saving.await {
                        crate::logbook::warning(
                            crate::logbook::Component::Github,
                            "push_not_saved",
                            "github/state_write",
                        )
                        .detail(&e)
                        .log();
                    }
                }
            }
            (Some("C"), Some(target), Some(port), None) => {
                let Ok(port) = port.parse::<u16>() else {
                    return;
                };
                self.connection(folder, target.to_owned(), port, stream)
                    .await;
            }
            _ => crate::logbook::warning(
                crate::logbook::Component::Network,
                "unknown_request",
                "network/invalid_gate_request",
            )
            .detail(format!("{line:?}"))
            .log(),
        }
    }

    async fn name_exists(&self, name: &str) -> bool {
        if name.eq_ignore_ascii_case(crate::git_relay_http::HOST) {
            return true;
        }
        let Ok(name) = domains::normalize_host(name) else {
            return false;
        };
        let found = tokio::time::timeout(CONNECT, (self.world.resolve)(name, 0)).await;
        matches!(found, Ok(Ok(addresses)) if !addresses.is_empty())
    }

    fn config(&self, folder: &Path) -> (Vec<Permission>, Vec<domains::SetRef>, State) {
        if folder == Path::new(SYSTEM) {
            // Only the default list, never exceptions of a project.
            return (Vec::new(), Vec::new(), State::default());
        }
        // Read for every connection: a change of the file applies at once
        // and an invalid one grants nothing new (`network/R6`).
        let config = ProjectsFile::open(self.projects.clone()).get(folder);
        let state = State::load(&self.state).unwrap_or_default();
        (config.allowed_domains, config.allowed_sets, state)
    }

    async fn connection<S>(
        self: Arc<Self>,
        folder: PathBuf,
        target: String,
        port: u16,
        mut stream: S,
    ) where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let shown = target.clone();
        let result = match target.parse::<IpAddr>() {
            Ok(ip) => self.address(&folder, ip, port, &mut stream).await,
            Err(_) => self.name(&folder, &target, port, &mut stream).await,
        };
        match result {
            Ok((server, decision, ftps_control)) => {
                self.relay(folder, target, port, stream, server, decision, ftps_control)
                    .await;
            }
            Err(Failure::Blocked(protocol, reason)) => {
                let domain = domains::normalize_host(&shown).unwrap_or(shown);
                if protocol == Some(Protocol::Http) {
                    let text = policy::blocked_response(&domain, port, protocol, reason);
                    let _ = stream.write_all(text.as_bytes()).await;
                }
                let _ = stream.shutdown().await;
                self.record(&folder, domain, port, protocol, reason).await;
            }
            Err(Failure::Unreachable) => {
                let _ = stream.shutdown().await;
            }
            Err(Failure::Gone) => {}
        }
    }

    /// An address without a name: only passive data of FTPS (spec §Rozpoznání
    /// protokolu).
    async fn address<S>(
        &self,
        folder: &Path,
        ip: IpAddr,
        port: u16,
        stream: &mut S,
    ) -> Result<(TcpStream, Decision, Option<IpAddr>), Failure>
    where
        S: AsyncRead + Unpin,
    {
        let control_open = lock(&self.ftps).contains_key(&(folder.to_owned(), ip));
        if !control_open || !policy::FTPS_DATA_PORTS.contains(&port) {
            let head = sniff(stream).await;
            return Err(Failure::Blocked(
                policy::sniff(&head),
                Reason::AddressWithoutName,
            ));
        }
        let mut head = Vec::new();
        loop {
            match policy::check_ftps_data(&head) {
                Start::Pass => break,
                Start::Refuse(seen) => {
                    return Err(Failure::Blocked(seen, Reason::AddressWithoutName));
                }
                Start::Incomplete => read_more(stream, &mut head, policy::FIRST_DATA_WAIT).await?,
            }
        }
        let server = connect(&[SocketAddr::new(ip, port)]).await?;
        let grant = Grant {
            protocol: Protocol::Ftps,
            source: Source::Default,
        };
        Ok((
            server,
            Decision {
                protocol: Protocol::Ftps,
                grant,
                head,
            },
            None,
        ))
    }

    async fn name<S>(
        &self,
        folder: &Path,
        target: &str,
        port: u16,
        stream: &mut S,
    ) -> Result<(TcpStream, Decision, Option<IpAddr>), Failure>
    where
        S: AsyncRead + AsyncWrite + Unpin,
    {
        let Ok(host) = domains::normalize_host(target) else {
            let head = sniff(stream).await;
            return Err(Failure::Blocked(policy::sniff(&head), Reason::NotAllowed));
        };
        let (exceptions, sets, state) = self.config(folder);
        let grants = domains::grants(&host, port, &exceptions, &sets);
        if grants.is_empty() {
            let head = sniff(stream).await;
            let reason = domains::refusal_without_grant(&host, &exceptions, &sets);
            return Err(Failure::Blocked(policy::sniff(&head), reason));
        }
        let mut decision = decide(&host, &grants, stream).await?;
        let addresses = self
            .addresses(folder, &host, port, &decision.grant, &state)
            .await?;
        let mut server = connect(&addresses).await?;
        let mut ftps_control = None;
        if decision.protocol == Protocol::Ftps && decision.head.is_empty() {
            // The server greets first; then the program must start TLS.
            ftps_control = server.peer_addr().ok().map(|a| a.ip());
            ftps_start(stream, &mut server, &mut decision.head).await?;
        } else if decision.protocol == Protocol::Ftps {
            ftps_control = server.peer_addr().ok().map(|a| a.ip());
        }
        Ok((server, decision, ftps_control))
    }

    /// Addresses the name leads to that the permission may reach.
    async fn addresses(
        &self,
        folder: &Path,
        host: &str,
        port: u16,
        grant: &Grant,
        state: &State,
    ) -> Result<Vec<SocketAddr>, Failure> {
        let resolving = (self.world.resolve)(host.to_owned(), port);
        let found = match tokio::time::timeout(CONNECT, resolving).await {
            Ok(Ok(found)) if !found.is_empty() => found,
            _ => return Err(Failure::Unreachable),
        };
        let local_allowed = match &grant.source {
            Source::Exception(p) => store::local_network_allowed(state, folder, p),
            Source::Default | Source::Set(_) => false,
        };
        let mut refusal = None;
        let mut usable = Vec::new();
        for address in found {
            match (self.world.reach)(address.ip()) {
                Reach::Public => usable.push(address),
                Reach::LocalNetwork if local_allowed => usable.push(address),
                Reach::LocalNetwork => refusal = refusal.or(Some(Reason::LocalNetwork)),
                Reach::Forbidden => refusal = Some(Reason::ThisComputer),
            }
        }
        if usable.is_empty() {
            let reason = refusal.unwrap_or(Reason::NotAllowed);
            return Err(Failure::Blocked(Some(grant.protocol), reason));
        }
        Ok(usable)
    }

    #[allow(clippy::too_many_arguments)]
    async fn relay<S>(
        self: Arc<Self>,
        folder: PathBuf,
        target: String,
        port: u16,
        program: S,
        server: TcpStream,
        decision: Decision,
        ftps_control: Option<IpAddr>,
    ) where
        S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    {
        let key = ftps_control.map(|ip| (folder.clone(), ip));
        if let Some(key) = &key {
            *lock(&self.ftps).entry(key.clone()).or_default() += 1;
        }
        let gate = self.clone();
        let still_allowed = {
            let folder = folder.clone();
            let grant = decision.grant.clone();
            let host = domains::normalize_host(&target).ok();
            move || match (&grant.source, &host) {
                (Source::Default, _) | (_, None) => true,
                (_, Some(host)) => {
                    let (exceptions, sets, _) = gate.config(&folder);
                    domains::grants(host, port, &exceptions, &sets).contains(&grant)
                }
            }
        };
        let host_header = domains::normalize_host(&target).unwrap_or(target);
        let result = pump(program, server, decision, &host_header, port, still_allowed).await;
        if let Some(key) = &key {
            let mut ftps = lock(&self.ftps);
            if let Some(count) = ftps.get_mut(key) {
                *count -= 1;
                if *count == 0 {
                    ftps.remove(key);
                }
            }
        }
        if let Err((protocol, reason)) = result {
            self.record(&folder, host_header, port, protocol, reason)
                .await;
        }
    }

    async fn record(
        &self,
        folder: &Path,
        domain: String,
        port: u16,
        protocol: Option<Protocol>,
        reason: Reason,
    ) {
        {
            let mut recent = lock(&self.recent);
            let blocked = Blocked {
                domain: domain.clone(),
                port,
                protocol,
                reason,
            };
            recent.push(Recent {
                folder: folder.to_owned(),
                at: Instant::now(),
                blocked,
            });
            let excess = recent.len().saturating_sub(RECENT_LIMIT);
            recent.drain(..excess);
        }
        {
            let project = self.project_id(folder);
            let requests = self.work.requests(folder);
            let protocol = protocol.map(Protocol::as_str);
            logbook::event(Component::Network, "connection_blocked")
                .level(Level::Warn)
                .result(Err(reason.code()))
                .project(project.as_deref())
                .requests(requests.clone())
                .address(&domain, protocol, port)
                .log();
            logbook::rejected(Component::Network, "domain_not_allowed", Actor::Agent)
                .project(project.as_deref())
                .requests(requests)
                .address(&domain, protocol, port)
                .log();
        }
        let state = self.state.clone();
        let folder = folder.to_owned();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let saving = tokio::task::spawn_blocking(move || {
            store::change_state(&state, |s| {
                s.record_blocked(&folder, &domain, port, protocol, reason, now)
            })
        });
        if let Ok(Err(e)) = saving.await {
            crate::logbook::warning(
                crate::logbook::Component::Network,
                "blocked_connection_not_saved",
                "network/state_write",
            )
            .detail(&e)
            .log();
        }
    }
}

/// Where a backup connection of the project goes; the token is read for
/// every connection, so disconnecting applies at once (`github/R2`).
fn backup_target(
    state_path: &Path,
    folder: &Path,
    work: &crate::running_work::Work,
) -> (
    crate::git_relay_http::Target,
    Arc<dyn crate::git_relay_http::Upstream>,
) {
    use crate::git_relay_http::{GithubUpstream, Target};
    let state = State::load(state_path).unwrap_or_default();
    let backup = state
        .projects
        .iter()
        .find(|p| store::same_folder(&p.path, folder))
        .and_then(|p| p.backup.clone());
    let token = crate::vault::open()
        .and_then(|v| v.get(crate::github::TOKEN_ITEM))
        .ok()
        .flatten()
        .and_then(|t| String::from_utf8(t).ok());
    let target = match (&backup, &token) {
        (None, _) => Target::NotBackedUp,
        (Some(b), _) if !b.enabled => Target::TurnedOff,
        (Some(_), None) => Target::NotConnected,
        (Some(_), _) if state.github_account.is_none() => Target::NotConnected,
        (Some(b), Some(_)) => Target::Repository(b.repository.clone()),
    };
    (
        target,
        Arc::new(GithubUpstream::new(
            token.unwrap_or_default(),
            work.clone(),
            folder.to_owned(),
            state.project(folder).map(|p| p.project_id.clone()),
        )),
    )
}

async fn read_line<S: AsyncRead + Unpin>(stream: &mut S) -> Option<String> {
    let mut line = Vec::new();
    let mut byte = [0u8; 1];
    while line.len() < LINE_LIMIT {
        let read = tokio::time::timeout(CONNECT, stream.read(&mut byte)).await;
        match read {
            Ok(Ok(1)) if byte[0] == b'\n' => return String::from_utf8(line).ok(),
            Ok(Ok(1)) => line.push(byte[0]),
            _ => return None,
        }
    }
    None
}

/// The first data of a blocked program, for the record.
async fn sniff<S: AsyncRead + Unpin>(stream: &mut S) -> Vec<u8> {
    let mut head = vec![0u8; 64];
    match tokio::time::timeout(SNIFF, stream.read(&mut head)).await {
        Ok(Ok(n)) => head.truncate(n),
        _ => head.clear(),
    }
    head
}

/// Reads more of the program's data within `wait`.
async fn read_more<S: AsyncRead + Unpin>(
    stream: &mut S,
    head: &mut Vec<u8>,
    wait: Duration,
) -> Result<(), Failure> {
    if head.len() > policy::HEAD_LIMIT {
        return Err(Failure::Blocked(
            policy::sniff(head),
            Reason::ProtocolNotAllowed,
        ));
    }
    let mut buffer = [0u8; 16 * 1024];
    match tokio::time::timeout(wait, stream.read(&mut buffer)).await {
        Ok(Ok(0)) | Ok(Err(_)) => Err(Failure::Gone),
        Ok(Ok(n)) => {
            head.extend_from_slice(&buffer[..n]);
            Ok(())
        }
        Err(_) => Err(Failure::Blocked(
            policy::sniff(head),
            Reason::ProtocolNotAllowed,
        )),
    }
}

/// Picks the permission by the first data of the program.
async fn decide<S: AsyncRead + Unpin>(
    host: &str,
    grants: &[Grant],
    stream: &mut S,
) -> Result<Decision, Failure> {
    let has = |p: Protocol| grants.iter().find(|g| g.protocol == p).cloned();
    let silent_ok = has(Protocol::Ftps).or_else(|| has(Protocol::Tcp));
    let wait = if silent_ok.is_some() {
        policy::TCP_SILENCE
    } else {
        policy::FIRST_DATA_WAIT
    };
    let mut head = Vec::new();
    let mut buffer = [0u8; 16 * 1024];
    match tokio::time::timeout(wait, stream.read(&mut buffer)).await {
        Ok(Ok(0)) | Ok(Err(_)) => return Err(Failure::Gone),
        Ok(Ok(n)) => head.extend_from_slice(&buffer[..n]),
        Err(_) => {
            // Silent: a protocol where the server speaks first.
            return match silent_ok {
                Some(grant) => Ok(Decision {
                    protocol: grant.protocol,
                    grant,
                    head,
                }),
                None => Err(Failure::Blocked(None, Reason::ProtocolNotAllowed)),
            };
        }
    }
    loop {
        let seen = policy::sniff(&head);
        let tls = policy::looks_like_tls(&head);
        let choice = if tls {
            has(Protocol::Https).or_else(|| has(Protocol::Ftps))
        } else {
            match seen {
                Some(Protocol::Ssh) => has(Protocol::Ssh),
                Some(Protocol::Http) => has(Protocol::Http),
                Some(_) => None,
                None => has(Protocol::Tcp),
            }
        };
        let Some(grant) = choice else {
            // Too little to tell an SSH banner from other data yet.
            if head.len() < 8 && (b"SSH-2.0-".starts_with(&head) || head.len() < 4) {
                read_more(stream, &mut head, policy::FIRST_DATA_WAIT).await?;
                continue;
            }
            return Err(Failure::Blocked(seen, Reason::ProtocolNotAllowed));
        };
        let start = match grant.protocol {
            Protocol::Https | Protocol::Ssh => policy::check_start(grant.protocol, host, &head),
            Protocol::Ftps => policy::ftps_command(&head),
            Protocol::Http | Protocol::Tcp => Start::Pass,
        };
        match start {
            Start::Pass => {
                return Ok(Decision {
                    protocol: grant.protocol,
                    grant,
                    head,
                });
            }
            Start::Incomplete => read_more(stream, &mut head, policy::FIRST_DATA_WAIT).await?,
            Start::Refuse(seen) => {
                return Err(Failure::Blocked(seen, Reason::ProtocolNotAllowed));
            }
        }
    }
}

async fn connect(addresses: &[SocketAddr]) -> Result<TcpStream, Failure> {
    for address in addresses {
        if let Ok(Ok(stream)) = tokio::time::timeout(CONNECT, TcpStream::connect(address)).await {
            let _ = stream.set_nodelay(true);
            return Ok(stream);
        }
    }
    Err(Failure::Unreachable)
}

/// Passes the greeting of the server, then the program must ask for TLS.
async fn ftps_start<S: AsyncRead + AsyncWrite + Unpin>(
    program: &mut S,
    server: &mut TcpStream,
    head: &mut Vec<u8>,
) -> Result<(), Failure> {
    let mut buffer = [0u8; 4096];
    let mut asked = [0u8; 4096];
    loop {
        tokio::select! {
            read = server.read(&mut buffer) => {
                let n = read.map_err(|_| Failure::Unreachable)?;
                if n == 0 {
                    return Err(Failure::Unreachable);
                }
                program.write_all(&buffer[..n]).await.map_err(|_| Failure::Gone)?;
                program.flush().await.map_err(|_| Failure::Gone)?;
            }
            read = program.read(&mut asked) => {
                let n = read.map_err(|_| Failure::Gone)?;
                if n == 0 {
                    return Err(Failure::Gone);
                }
                head.extend_from_slice(&asked[..n]);
                match policy::ftps_command(head) {
                    Start::Pass => return Ok(()),
                    Start::Incomplete => {}
                    Start::Refuse(seen) => {
                        return Err(Failure::Blocked(seen, Reason::ProtocolNotAllowed));
                    }
                }
            }
        }
    }
}

/// Copies both ways, checking HTTP requests and the start of `tcp`.
/// `Err` when the program switched to a refused protocol.
async fn pump<S>(
    mut program: S,
    mut server: TcpStream,
    decision: Decision,
    host: &str,
    port: u16,
    still_allowed: impl Fn() -> bool + Send + Sync + 'static,
) -> Result<(), (Option<Protocol>, Reason)>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut http = (decision.protocol == Protocol::Http).then(|| HttpGate::new(host, port));
    let mut tcp = (decision.protocol == Protocol::Tcp).then(TcpWatch::default);
    let refused = |seen| Err((seen, Reason::ProtocolNotAllowed));
    let mut first = decision.head;
    if let Some(gate) = &mut http {
        first = match gate.from_program(&first) {
            Ok(out) => out,
            Err(seen) => return refused(seen),
        };
    }
    if let Some(watch) = &mut tcp
        && let Err(seen) = watch.feed(&first)
    {
        return refused(seen);
    }
    if server.write_all(&first).await.is_err() {
        return Ok(());
    }
    let still_allowed = Arc::new(still_allowed);
    let mut from_program = [0u8; 32 * 1024];
    let mut from_server = [0u8; 32 * 1024];
    let mut program_open = true;
    let mut server_open = true;
    let mut recheck = tokio::time::interval(RECHECK);
    recheck.tick().await;
    while program_open || server_open {
        tokio::select! {
            read = program.read(&mut from_program), if program_open => {
                let n = read.unwrap_or(0);
                if n == 0 {
                    program_open = false;
                    let _ = server.shutdown().await;
                    continue;
                }
                let mut data = from_program[..n].to_vec();
                if let Some(gate) = &mut http {
                    data = match gate.from_program(&data) {
                        Ok(out) => out,
                        Err(seen) => return refused(seen),
                    };
                }
                if let Some(watch) = &mut tcp && let Err(seen) = watch.feed(&data) {
                    return refused(seen);
                }
                if server.write_all(&data).await.is_err() {
                    return Ok(());
                }
            }
            read = server.read(&mut from_server), if server_open => {
                let n = read.unwrap_or(0);
                if n == 0 {
                    server_open = false;
                    let _ = program.shutdown().await;
                    continue;
                }
                if let Some(gate) = &mut http && gate.awaits_upgrade() {
                    let line = from_server[..n].split(|b| *b == b'\r').next().unwrap_or_default();
                    gate.from_server(line);
                }
                // A channel of the tunnel sends only what is flushed.
                if program.write_all(&from_server[..n]).await.is_err()
                    || program.flush().await.is_err()
                {
                    return Ok(());
                }
            }
            _ = recheck.tick() => {
                let check = still_allowed.clone();
                // Removing the permission ends its open connections.
                if !tokio::task::spawn_blocking(move || check()).await.unwrap_or(true) {
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
