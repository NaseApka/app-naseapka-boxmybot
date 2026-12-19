//! Acceptance criteria 1-4, 6 and 10 of features/network/domains.md with
//! servers on this computer; names resolve to them through a fake world.

use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream};
use tokio::net::TcpListener;

const ROOT: &str = if cfg!(windows) { "C:/root" } else { "/root" };

struct Test {
    _dir: tempfile::TempDir,
    gate: Arc<Gate>,
    projects: PathBuf,
}

/// A server that answers `reply` to the first data and remembers it.
async fn server(greeting: &'static [u8]) -> (u16, Arc<Mutex<Vec<u8>>>) {
    let listener = TcpListener::bind("0.0.0.0:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let keep = seen.clone();
    tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            let seen = keep.clone();
            tokio::spawn(async move {
                let _ = stream.write_all(greeting).await;
                let mut buffer = [0u8; 4096];
                while let Ok(n) = stream.read(&mut buffer).await {
                    if n == 0 {
                        break;
                    }
                    lock(&seen).extend_from_slice(&buffer[..n]);
                    let _ = stream.write_all(b"OK").await;
                }
            });
        }
    });
    (port, seen)
}

impl Test {
    /// `names`: name, the address it leads to and the port of its server.
    fn new(yaml: &str, names: Vec<(&'static str, IpAddr, u16)>) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let projects = dir.path().join("projects.yaml");
        std::fs::write(&projects, yaml.replace("ROOT", ROOT)).unwrap();
        let names = Arc::new(names);
        let world = World {
            resolve: Arc::new(move |name, _| {
                let names = names.clone();
                Box::pin(async move {
                    Ok(names
                        .iter()
                        .filter(|(n, ..)| *n == name)
                        .map(|(_, ip, port)| SocketAddr::new(*ip, *port))
                        .collect())
                })
            }),
            // 127.0.0.1 stands for the internet, .2 the local network, .3 this computer.
            reach: Arc::new(|ip| match ip.to_string().as_str() {
                "127.0.0.2" => Reach::LocalNetwork,
                "127.0.0.3" => Reach::Forbidden,
                _ => Reach::Public,
            }),
        };
        let gate = Arc::new(Gate::new(
            projects.clone(),
            dir.path().join("state.yaml"),
            world,
        ));
        Self {
            _dir: dir,
            gate,
            projects,
        }
    }

    fn folder(name: &str) -> PathBuf {
        Path::new(ROOT).join(name)
    }

    async fn open(&self, project: &str, target: &str, port: u16) -> DuplexStream {
        let (mut ours, theirs) = tokio::io::duplex(1 << 16);
        ours.write_all(format!("C {target} {port}\n").as_bytes())
            .await
            .unwrap();
        tokio::spawn(self.gate.clone().handle(Self::folder(project), theirs));
        ours
    }

    /// Sends `data` and returns what comes back until the end, within 5 s.
    async fn talk(&self, project: &str, target: &str, port: u16, data: &[u8]) -> Vec<u8> {
        let mut stream = self.open(project, target, port).await;
        let _ = stream.write_all(data).await;
        let mut answer = Vec::new();
        let mut buffer = [0u8; 4096];
        let deadline = Instant::now() + Duration::from_secs(5);
        while let Ok(Ok(n)) =
            tokio::time::timeout_at(deadline.into(), stream.read(&mut buffer)).await
        {
            if n == 0 {
                break;
            }
            answer.extend_from_slice(&buffer[..n]);
            if answer.ends_with(b"OK") {
                break;
            }
        }
        answer
    }

    fn blocked(&self, project: &str) -> Vec<Blocked> {
        self.gate.blocked_since(
            &Self::folder(project),
            Instant::now() - Duration::from_secs(60),
        )
    }
}

fn sized(width: usize, data: &[u8]) -> Vec<u8> {
    let len = (data.len() as u32).to_be_bytes();
    [&len[4 - width..], data].concat()
}

/// TLS ClientHello with `name` as SNI (or none).
fn hello(name: Option<&str>) -> Vec<u8> {
    let mut ext = vec![0, 10, 0, 0];
    if let Some(name) = name {
        let list = [vec![0], sized(2, name.as_bytes())].concat();
        ext.extend([vec![0, 0], sized(2, &sized(2, &list))].concat());
    }
    let body = [
        vec![3, 3],
        vec![7; 32],
        sized(1, &[1; 32]),
        sized(2, &[0x13, 1]),
        sized(1, &[0]),
        sized(2, &ext),
    ]
    .concat();
    let message = [vec![1], sized(3, &body)].concat();
    [vec![22, 3, 1], sized(2, &message)].concat()
}

fn local() -> IpAddr {
    "127.0.0.1".parse().unwrap()
}

fn reasons(blocked: &[Blocked]) -> Vec<(String, Option<Protocol>, Reason)> {
    blocked
        .iter()
        .map(|b| (b.domain.clone(), b.protocol, b.reason))
        .collect()
}

#[tokio::test]
async fn names_protocols_and_addresses_are_checked() {
    let (https, seen) = server(b"").await;
    let yaml = "ROOT/A:\n  allowed_domains:\n  - {pattern: example.com, protocol: https}\n  \
                - {pattern: web.cz, protocol: http}\n  - {pattern: home.cz, protocol: https}\n  \
                - {pattern: me.cz, protocol: https}\n";
    let t = Test::new(
        yaml,
        vec![
            ("example.com", local(), https),
            ("web.cz", local(), https),
            ("evil.org", local(), https),
            ("home.cz", "127.0.0.2".parse().unwrap(), https),
            ("me.cz", "127.0.0.3".parse().unwrap(), https),
        ],
    );
    // 1, 2: TLS with the right name passes, nothing else.
    let answer = t
        .talk("A", "example.com", 443, &hello(Some("example.com")))
        .await;
    assert!(answer.ends_with(b"OK"));
    assert_eq!(*lock(&seen), hello(Some("example.com")));
    let started = Instant::now();
    assert!(
        t.talk("A", "example.com", 443, &hello(Some("evil.org")))
            .await
            .is_empty()
    );
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "6: ends within 1 s"
    );
    assert!(
        t.talk("A", "example.com", 443, &hello(None))
            .await
            .is_empty()
    );
    assert!(
        t.talk("A", "example.com", 443, b"SSH-2.0-OpenSSH_9\r\n")
            .await
            .is_empty()
    );
    assert!(
        t.talk("A", "evil.org", 443, &hello(Some("evil.org")))
            .await
            .is_empty()
    );
    assert!(
        t.talk("A", "93.184.216.34", 443, &hello(Some("example.com")))
            .await
            .is_empty()
    );
    // 3: the same name on another port or protocol.
    assert!(
        t.talk("A", "example.com", 8443, &hello(Some("example.com")))
            .await
            .is_empty()
    );
    let refused = t
        .talk("A", "example.com", 80, b"GET / HTTP/1.1\r\n\r\n")
        .await;
    assert!(String::from_utf8_lossy(&refused).starts_with("HTTP/1.1 403"));
    // 4: another project has none of it.
    assert!(
        t.talk("B", "example.com", 443, &hello(Some("example.com")))
            .await
            .is_empty()
    );
    // 10, 1: an agent proposal could not reach these; entered by the user they
    // lead to the local network, never to this computer.
    // macOS answers on 127.0.0.1 only, the other loopback addresses need an
    // alias made by an administrator.
    if !cfg!(target_os = "macos") {
        let answer = t.talk("A", "home.cz", 443, &hello(Some("home.cz"))).await;
        assert!(
            answer.ends_with(b"OK"),
            "entered by the user: {:?}",
            t.blocked("A")
        );
    }
    assert!(
        t.talk("A", "me.cz", 443, &hello(Some("me.cz")))
            .await
            .is_empty()
    );

    tokio::time::sleep(Duration::from_millis(500)).await;
    let a = reasons(&t.blocked("A"));
    let https = Some(Protocol::Https);
    for expected in [
        ("example.com".to_owned(), https, Reason::ProtocolNotAllowed),
        (
            "example.com".to_owned(),
            Some(Protocol::Ssh),
            Reason::ProtocolNotAllowed,
        ),
        ("evil.org".to_owned(), https, Reason::NotAllowed),
        (
            "93.184.216.34".to_owned(),
            https,
            Reason::AddressWithoutName,
        ),
        (
            "example.com".to_owned(),
            Some(Protocol::Http),
            Reason::ProtocolNotAllowed,
        ),
        ("me.cz".to_owned(), https, Reason::ThisComputer),
    ] {
        assert!(a.contains(&expected), "{expected:?} in {a:?}");
    }
    assert_eq!(
        reasons(&t.blocked("B")),
        vec![("example.com".to_owned(), https, Reason::NotAllowed)]
    );
    // Written down for list_blocked_connections, never as a question; the
    // record is saved in the background.
    let saved = || {
        State::load(&t._dir.path().join("state.yaml"))
            .unwrap()
            .project(&Test::folder("A"))
            .map_or(0, |p| p.blocked_connections.iter().count())
    };
    let started = Instant::now();
    while saved() < 6 {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "saved {}",
            saved()
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

#[tokio::test]
async fn local_network_needs_a_name_from_the_user() {
    let (port, _) = server(b"").await;
    let yaml = "ROOT/A:\n  allowed_domains:\n  - {pattern: nas.cz, protocol: https}\n";
    let t = Test::new(yaml, vec![("nas.cz", "127.0.0.2".parse().unwrap(), port)]);
    let nas = Permission::https("nas.cz").unwrap();
    store::change_state(&t.gate.state, |s| {
        s.project_mut(&Test::folder("A"))?
            .agent_originated_domains
            .push(nas);
        Ok(())
    })
    .unwrap();
    assert!(
        t.talk("A", "nas.cz", 443, &hello(Some("nas.cz")))
            .await
            .is_empty()
    );
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(t.blocked("A")[0].reason, Reason::LocalNetwork);
}

#[tokio::test]
async fn http_gets_the_host_of_the_connection() {
    let (port, seen) = server(b"").await;
    let yaml = "ROOT/A:\n  allowed_domains:\n  - {pattern: web.cz, protocol: http}\n";
    let t = Test::new(yaml, vec![("web.cz", local(), port)]);
    let answer = t
        .talk(
            "A",
            "web.cz",
            80,
            b"GET / HTTP/1.1\r\nHost: evil.org\r\n\r\n",
        )
        .await;
    assert!(answer.ends_with(b"OK"));
    assert_eq!(&*lock(&seen), b"GET / HTTP/1.1\r\nHost: web.cz\r\n\r\n");
}

#[tokio::test]
async fn ftps_must_encrypt_and_data_go_to_its_server() {
    let (port, seen) = server(b"220 hello\r\n").await;
    let (data_port, data_seen) = server(b"").await;
    let yaml = "ROOT/A:\n  allowed_domains:\n  - {pattern: ftp.cz, protocol: ftps}\n";
    let t = Test::new(yaml, vec![("ftp.cz", local(), port)]);
    // USER before AUTH TLS fails after the greeting.
    let answer = t.talk("A", "ftp.cz", 21, b"").await;
    assert_eq!(answer, b"220 hello\r\n");
    let mut control = t.open("A", "ftp.cz", 21).await;
    let mut greeting = [0u8; 11];
    control.read_exact(&mut greeting).await.unwrap();
    control.write_all(b"AUTH TLS\r\n").await.unwrap();
    let mut ok = [0u8; 2];
    control.read_exact(&mut ok).await.unwrap();
    assert_eq!(&ok, b"OK");
    assert_eq!(&*lock(&seen), b"AUTH TLS\r\n");
    // Passive data: TLS to the address of the open control connection only.
    let answer = t.talk("A", "127.0.0.1", data_port, &hello(None)).await;
    assert!(answer.ends_with(b"OK"));
    assert!(
        t.talk("A", "127.0.0.1", data_port, b"plain")
            .await
            .is_empty()
    );
    assert!(
        t.talk("B", "127.0.0.1", data_port, &hello(None))
            .await
            .is_empty()
    );
    assert_eq!(*lock(&data_seen), hello(None));
    drop(control);

    let mut user = t.open("A", "ftp.cz", 21).await;
    user.read_exact(&mut greeting).await.unwrap();
    user.write_all(b"USER anonymous\r\n").await.unwrap();
    let mut rest = Vec::new();
    let read = tokio::time::timeout(Duration::from_secs(2), user.read_to_end(&mut rest));
    assert!(read.await.is_ok() && rest.is_empty());
    assert!(!lock(&seen).ends_with(b"USER anonymous\r\n"));
}

#[tokio::test]
async fn tcp_refuses_known_protocols_and_passes_silent_ones() {
    let (port, _) = server(b"+server first\r\n").await;
    let yaml = "ROOT/A:\n  allowed_domains:\n  - {pattern: db.cz, protocol: tcp, port: 5432}\n";
    let t = Test::new(yaml, vec![("db.cz", local(), port)]);
    let answer = t
        .talk("A", "db.cz", 5432, b"\x00\x00\x00\x08\x04\xd2\x16\x2f")
        .await;
    assert!(answer.ends_with(b"OK"));
    for data in [
        &hello(Some("db.cz"))[..],
        b"GET / HTTP/1.1\r\n\r\n",
        b"SSH-2.0-x\r\n",
        b"USER x\r\n",
    ] {
        let answer = t.talk("A", "db.cz", 5432, data).await;
        assert!(
            !answer.ends_with(b"OK"),
            "{:?}",
            String::from_utf8_lossy(data)
        );
    }
}

#[tokio::test]
async fn names_are_answered_and_unknown_ones_are_not() {
    let t = Test::new("", vec![("a.cz", local(), 1)]);
    for (name, answer) in [("a.cz", "1\n"), ("nothing.cz", "0\n"), ("-bad-.cz", "0\n")] {
        let (mut ours, theirs) = tokio::io::duplex(1024);
        ours.write_all(format!("D {name}\n").as_bytes())
            .await
            .unwrap();
        tokio::spawn(t.gate.clone().handle(Test::folder("A"), theirs));
        let mut got = String::new();
        ours.read_to_string(&mut got).await.unwrap();
        assert_eq!(got, answer, "{name}");
    }
    let _ = &t.projects;
}
