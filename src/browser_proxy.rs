//! The proxy of one call of the built-in browser (spec
//! features/browser/page.md §Izolace, `network/R14`). Every connection of
//! Chromium comes here: `localhost` goes to the servers of the chosen
//! project in Linux, anything else through the gate of the project, which
//! lets through only domains allowed to the project and records the rest.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;

/// A connection to a server of the project in Linux.
pub type Stream = Box<dyn Duplex>;

pub trait Duplex: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Duplex for T {}

pub type Opening = Pin<Box<dyn Future<Output = Result<Stream, String>> + Send>>;

/// Where the proxy sends connections.
pub struct Routes {
    /// A port of the project in Linux.
    pub project: Box<dyn Fn(u16) -> Opening + Send + Sync>,
    /// Any other host and port: a request line of the gate (`C host port`)
    /// is written first, then the bytes go both ways.
    pub outside: Box<dyn Fn(String, u16) -> Opening + Send + Sync>,
}

const HEAD_LIMIT: usize = 64 * 1024;

/// What Chromium asked for.
#[derive(Debug, PartialEq, Eq)]
pub enum Asked {
    /// `CONNECT host:port`.
    Tunnel(String, u16),
    /// A plain request with an absolute address; the head is sent on.
    Plain(String, u16),
}

/// Reads the target of a request head.
pub fn parse(head: &str) -> Result<Asked, String> {
    let line = head.lines().next().unwrap_or_default();
    let mut words = line.split(' ');
    let (Some(method), Some(target)) = (words.next(), words.next()) else {
        return Err("no request".into());
    };
    if method.eq_ignore_ascii_case("CONNECT") {
        let (host, port) = split_host(target, 443)?;
        return Ok(Asked::Tunnel(host, port));
    }
    let rest = target
        .strip_prefix("http://")
        .ok_or_else(|| format!("only http and https: {target}"))?;
    let authority = rest.split('/').next().unwrap_or_default();
    let (host, port) = split_host(authority, 80)?;
    Ok(Asked::Plain(host, port))
}

fn split_host(authority: &str, default: u16) -> Result<(String, u16), String> {
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) if !h.ends_with(']') || authority.starts_with('[') => (
            h,
            p.parse::<u16>()
                .map_err(|_| format!("bad port in {authority}"))?,
        ),
        _ => (authority, default),
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');
    if host.is_empty() {
        return Err("no host".into());
    }
    Ok((host.to_ascii_lowercase(), port))
}

/// A plain request as a server expects it: the path instead of the whole
/// address, and one request per connection, so that every next one comes
/// through [`parse`] again.
pub fn origin_form(head: &str) -> String {
    let mut lines = head.split("\r\n");
    let first = lines.next().unwrap_or_default();
    let mut words = first.splitn(3, ' ');
    let (method, target, version) = (
        words.next().unwrap_or_default(),
        words.next().unwrap_or_default(),
        words.next().unwrap_or("HTTP/1.1"),
    );
    let path = target
        .strip_prefix("http://")
        .and_then(|rest| rest.find('/').map(|i| &rest[i..]))
        .unwrap_or("/");
    let mut out = format!("{method} {path} {version}\r\n");
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let name = line.split(':').next().unwrap_or_default().trim();
        if name.eq_ignore_ascii_case("proxy-connection") || name.eq_ignore_ascii_case("connection")
        {
            continue;
        }
        out.push_str(line);
        out.push_str("\r\n");
    }
    out.push_str("Connection: close\r\n\r\n");
    out
}

/// `localhost` in any spelling means the project in Linux.
pub fn is_local(host: &str) -> bool {
    host == "localhost" || host.ends_with(".localhost") || host == "127.0.0.1" || host == "::1"
}

/// Listens on a port of this computer only; returns it and the task. The
/// connections end with the task: they hold the folder of the project open.
pub async fn start(routes: Arc<Routes>) -> Result<(u16, tokio::task::JoinHandle<()>), String> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let task = tokio::spawn(async move {
        let mut connections = tokio::task::JoinSet::new();
        while let Ok((stream, _)) = listener.accept().await {
            while connections.try_join_next().is_some() {}
            connections.spawn(serve(stream, routes.clone()));
        }
    });
    Ok((port, task))
}

async fn serve<S: AsyncRead + AsyncWrite + Unpin + Send>(mut client: S, routes: Arc<Routes>) {
    let mut head = Vec::new();
    let mut byte = [0u8; 1024];
    let end = loop {
        if let Some(at) = head.windows(4).position(|w| w == b"\r\n\r\n") {
            break at + 4;
        }
        if head.len() > HEAD_LIMIT {
            return;
        }
        match client.read(&mut byte).await {
            Ok(0) | Err(_) => return,
            Ok(n) => head.extend_from_slice(&byte[..n]),
        }
    };
    let text = String::from_utf8_lossy(&head[..end]).into_owned();
    let asked = match parse(&text) {
        Ok(asked) => asked,
        Err(_) => {
            let _ = client.write_all(b"HTTP/1.1 405 Not allowed\r\n\r\n").await;
            return;
        }
    };
    let (host, port, tunnel) = match &asked {
        Asked::Tunnel(h, p) => (h.clone(), *p, true),
        Asked::Plain(h, p) => (h.clone(), *p, false),
    };
    let opened = if is_local(&host) {
        (routes.project)(port).await
    } else {
        (routes.outside)(host, port).await
    };
    let Ok(mut server) = opened else {
        let _ = client.write_all(b"HTTP/1.1 502 Bad gateway\r\n\r\n").await;
        return;
    };
    if tunnel {
        if client
            .write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
            .await
            .is_err()
        {
            return;
        }
        // Anything Chromium sent after the head belongs to the tunnel.
        if server.write_all(&head[end..]).await.is_err() {
            return;
        }
    } else {
        let mut sent = origin_form(&text).into_bytes();
        sent.extend_from_slice(&head[end..]);
        if server.write_all(&sent).await.is_err() {
            return;
        }
    }
    let _ = tokio::io::copy_bidirectional(&mut client, &mut server).await;
}

/// The gate of the project as a route: it decides by the same rules as for
/// commands in Linux and records blocked domains.
pub fn through_gate(
    gate: Arc<crate::gate::Gate>,
    folder: std::path::PathBuf,
) -> Box<dyn Fn(String, u16) -> Opening + Send + Sync> {
    Box::new(move |host, port| {
        let (gate, folder) = (gate.clone(), folder.clone());
        Box::pin(async move {
            let (ours, theirs) = tokio::io::duplex(64 * 1024);
            let (mut ours, theirs) = (ours, theirs);
            ours.write_all(format!("C {host} {port}\n").as_bytes())
                .await
                .map_err(|e| e.to_string())?;
            tokio::spawn(gate.handle(folder, theirs));
            Ok(Box::new(ours) as Stream)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_are_read() {
        assert_eq!(
            parse("CONNECT example.com:443 HTTP/1.1\r\nHost: x\r\n\r\n"),
            Ok(Asked::Tunnel("example.com".into(), 443))
        );
        assert_eq!(
            parse("GET http://LocalHost:8000/a?b HTTP/1.1\r\n\r\n"),
            Ok(Asked::Plain("localhost".into(), 8000))
        );
        assert_eq!(
            parse("GET http://example.com/ HTTP/1.1\r\n\r\n"),
            Ok(Asked::Plain("example.com".into(), 80))
        );
        assert_eq!(
            parse("CONNECT [::1]:5173 HTTP/1.1\r\n\r\n"),
            Ok(Asked::Tunnel("::1".into(), 5173))
        );
        assert!(parse("GET file:///etc/passwd HTTP/1.1\r\n\r\n").is_err());
        assert!(parse("GET ftp://x/ HTTP/1.1\r\n\r\n").is_err());
    }

    #[test]
    fn plain_requests_go_on_with_the_path_only() {
        let head = "GET http://localhost:8000/a/b?c=1 HTTP/1.1\r\nHost: localhost:8000\r\nProxy-Connection: keep-alive\r\nAccept: */*\r\n\r\n";
        assert_eq!(
            origin_form(head),
            "GET /a/b?c=1 HTTP/1.1\r\nHost: localhost:8000\r\nAccept: */*\r\nConnection: close\r\n\r\n"
        );
        assert!(origin_form("GET http://x HTTP/1.1\r\n\r\n").starts_with("GET / HTTP/1.1"));
    }

    #[test]
    fn localhost_means_the_project() {
        for h in ["localhost", "app.localhost", "127.0.0.1", "::1"] {
            assert!(is_local(h), "{h}");
        }
        assert!(!is_local("localhost.example.com"));
    }

    #[tokio::test]
    async fn local_requests_go_to_the_project_and_others_to_the_gate() {
        let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
        let (a, b) = (seen.clone(), seen.clone());
        let routes = Arc::new(Routes {
            project: Box::new(move |port| {
                a.lock().unwrap().push(format!("project {port}"));
                Box::pin(async move {
                    let (ours, mut theirs) = tokio::io::duplex(1024);
                    tokio::spawn(async move {
                        let mut buf = [0u8; 512];
                        let _ = theirs.read(&mut buf).await;
                        let _ = theirs
                            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nhi")
                            .await;
                    });
                    Ok(Box::new(ours) as Stream)
                })
            }),
            outside: Box::new(move |host, port| {
                b.lock().unwrap().push(format!("gate {host} {port}"));
                Box::pin(async { Err("blocked".to_owned()) })
            }),
        });
        let (port, task) = start(routes).await.unwrap();
        let mut c = tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .unwrap();
        c.write_all(b"GET http://localhost:8000/ HTTP/1.1\r\nHost: localhost:8000\r\n\r\n")
            .await
            .unwrap();
        let mut out = vec![0u8; 256];
        let n = c.read(&mut out).await.unwrap();
        assert!(String::from_utf8_lossy(&out[..n]).ends_with("hi"));
        let mut c = tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .unwrap();
        c.write_all(b"CONNECT evil.example:443 HTTP/1.1\r\n\r\n")
            .await
            .unwrap();
        let mut answer = String::new();
        c.read_to_string(&mut answer).await.unwrap();
        assert!(answer.starts_with("HTTP/1.1 502"), "{answer}");
        assert_eq!(
            *seen.lock().unwrap(),
            vec![
                "project 8000".to_owned(),
                "gate evil.example 443".to_owned()
            ]
        );
        task.abort();
    }
}
