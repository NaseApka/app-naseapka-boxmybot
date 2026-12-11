//! Checks the core makes for every connection from Linux (spec
//! features/network/domains.md §Kontrola v jádru, §Rozpoznání protokolu),
//! without any input or output: the protocol from the first bytes, the TLS
//! server name and the resolved address. The transport feeds them the data.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::time::Duration;

use crate::domains::{self, Protocol, Reason};

/// Longest accepted start of a connection or request head.
pub const HEAD_LIMIT: usize = 64 * 1024;

/// How long the core waits for the first data of the program.
pub const FIRST_DATA_WAIT: Duration = Duration::from_secs(10);

/// A `tcp` program silent this long is connected (the server speaks first).
pub const TCP_SILENCE: Duration = Duration::from_secs(2);

/// Passive data ports of FTPS.
pub const FTPS_DATA_PORTS: std::ops::RangeInclusive<u16> = 1024..=65535;

/// Answer for the program in Linux when a connection is blocked; only plain
/// HTTP gets a text, everything else is reset (`network/R7`).
pub fn blocked_response(
    domain: &str,
    port: u16,
    protocol: Option<Protocol>,
    reason: Reason,
) -> String {
    let protocol = protocol.map_or("unknown", Protocol::as_str);
    let ask = if reason.can_request() {
        " Use the request_domain tool to ask for it."
    } else {
        ""
    };
    response(
        "403 Forbidden",
        &format!(
            "MCP Buddy blocked access to {domain} (port {port}, protocol {protocol}): {}.{ask}",
            reason.text()
        ),
    )
}

/// Response for a server that cannot be reached.
pub fn unreachable_response(domain: &str) -> String {
    response(
        "502 Bad Gateway",
        &format!("Server {domain} is allowed, but it cannot be reached."),
    )
}

fn response(status: &str, text: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}\n",
        text.len() + 1
    )
}

/// What the first bytes of the program look like; used to refuse a foreign
/// protocol and to record the recognized one.
pub fn sniff(data: &[u8]) -> Option<Protocol> {
    if looks_like_tls(data) {
        Some(Protocol::Https)
    } else if data.starts_with(b"SSH-") {
        Some(Protocol::Ssh)
    } else if is_http_start(data) {
        Some(Protocol::Http)
    } else if is_ftp_command(data) {
        Some(Protocol::Ftps)
    } else {
        None
    }
}

/// A TLS handshake record (ClientHello starts with it).
pub fn looks_like_tls(data: &[u8]) -> bool {
    matches!(data, [22, 3, ..])
}

const METHODS: [&str; 9] = [
    "GET ", "POST ", "PUT ", "HEAD ", "DELETE ", "OPTIONS ", "PATCH ", "CONNECT ", "TRACE ",
];

fn is_http_start(data: &[u8]) -> bool {
    METHODS.iter().any(|m| data.starts_with(m.as_bytes()))
}

fn is_ftp_command(data: &[u8]) -> bool {
    let upper = data.get(..5).map(<[u8]>::to_ascii_uppercase);
    matches!(upper.as_deref(), Some(b"USER ") | Some(b"AUTH "))
}

/// Decision about the start of a connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Start {
    /// More data are needed.
    Incomplete,
    /// Matches; for `http` the head to send has the right `Host`.
    Pass,
    /// Another protocol than the allowed one; what it looked like.
    Refuse(Option<Protocol>),
}

/// Checks the first bytes for `https`, `ssh` and the passive data of FTPS.
/// `http`, `ftps` and `tcp` have their own state: [`HttpGate`],
/// [`ftps_command`], [`TcpWatch`].
pub fn check_start(protocol: Protocol, domain: &str, data: &[u8]) -> Start {
    match protocol {
        Protocol::Https => match client_hello(data) {
            Hello::Incomplete => Start::Incomplete,
            Hello::ServerName(name) if name == domain => Start::Pass,
            // Through a shared CDN another name would reach a refused domain.
            Hello::ServerName(_) => Start::Refuse(Some(Protocol::Https)),
            Hello::NotTls => Start::Refuse(sniff(data)),
        },
        Protocol::Ssh => {
            let prefix = b"SSH-2.0-";
            let n = data.len().min(prefix.len());
            if data[..n] != prefix[..n] {
                Start::Refuse(sniff(data))
            } else if n < prefix.len() {
                Start::Incomplete
            } else {
                Start::Pass
            }
        }
        Protocol::Http | Protocol::Ftps | Protocol::Tcp => {
            unreachable!("{protocol} is checked by its own state")
        }
    }
}

/// Passive data of FTPS: any TLS, the server name is not checked (the
/// control channel is encrypted, the address is the control one).
pub fn check_ftps_data(data: &[u8]) -> Start {
    match data {
        [] | [22] => Start::Incomplete,
        _ if looks_like_tls(data) => Start::Pass,
        _ => Start::Refuse(sniff(data)),
    }
}

/// First command of an FTPS control connection, after the server greeting
/// was forwarded: `AUTH TLS`/`AUTH SSL`, or implicit TLS.
pub fn ftps_command(data: &[u8]) -> Start {
    if looks_like_tls(data) {
        return Start::Pass;
    }
    if data.first() == Some(&22) && data.len() < 2 {
        return Start::Incomplete;
    }
    let Some(end) = data.iter().position(|b| *b == b'\n') else {
        return if data.len() > 64 {
            Start::Refuse(sniff(data))
        } else {
            Start::Incomplete
        };
    };
    let line = String::from_utf8_lossy(&data[..end]);
    let line = line.trim_end_matches('\r').to_ascii_uppercase();
    if matches!(line.as_str(), "AUTH TLS" | "AUTH SSL") {
        Start::Pass
    } else {
        Start::Refuse(Some(Protocol::Ftps))
    }
}

/// Watches the first data of a `tcp` program; once it is connected the
/// core keeps reading until enough bytes were seen.
#[derive(Debug, Default)]
pub struct TcpWatch {
    seen: Vec<u8>,
    done: bool,
}

impl TcpWatch {
    /// Bytes needed to tell every refused protocol.
    const ENOUGH: usize = 8;

    /// `Err` when the data are another protocol; the connection ends.
    pub fn feed(&mut self, data: &[u8]) -> Result<(), Option<Protocol>> {
        if self.done {
            return Ok(());
        }
        self.seen.extend_from_slice(data);
        let found = if looks_like_tls(&self.seen) {
            Some(Protocol::Https)
        } else {
            sniff(&self.seen)
        };
        if found.is_some() {
            return Err(found);
        }
        if self.seen.len() >= Self::ENOUGH {
            self.done = true;
            self.seen = Vec::new();
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Body {
    Length(u64),
    /// Inside a chunked body: bytes left of the current chunk, then CRLF.
    Chunked(ChunkState),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ChunkState {
    Size(Vec<u8>),
    Data(u64),
    DataEnd(u8),
    Trailer(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum HttpState {
    Head(Vec<u8>),
    Body(Body),
    /// Waiting for the answer to an `Upgrade` request.
    UpgradeAsked,
    /// After `101 Switching Protocols`: only forwarded.
    Upgraded,
}

/// Plain HTTP: every request of a persistent connection is checked and gets
/// `Host` of the connection's domain (`network/R16`).
#[derive(Debug)]
pub struct HttpGate {
    host: String,
    state: HttpState,
    /// A request without a body that asked to upgrade.
    upgrade_pending: bool,
}

impl HttpGate {
    /// `host` as sent in the header: domain, plus `:port` when not 80.
    pub fn new(domain: &str, port: u16) -> Self {
        let host = if port == 80 {
            domain.to_owned()
        } else {
            format!("{domain}:{port}")
        };
        Self {
            host,
            state: HttpState::Head(Vec::new()),
            upgrade_pending: false,
        }
    }

    /// Data from the program; returns what to send to the server, or the
    /// refused protocol.
    pub fn from_program(&mut self, mut data: &[u8]) -> Result<Vec<u8>, Option<Protocol>> {
        let mut out = Vec::new();
        while !data.is_empty() {
            match &mut self.state {
                HttpState::Upgraded => {
                    out.extend_from_slice(data);
                    return Ok(out);
                }
                // Nothing may follow an upgrade request before the answer.
                HttpState::UpgradeAsked => return Err(sniff(data)),
                HttpState::Head(head) => {
                    let start = head.len().saturating_sub(3);
                    let take = data.len().min(HEAD_LIMIT + 1 - head.len().min(HEAD_LIMIT));
                    head.extend_from_slice(&data[..take]);
                    data = &data[take..];
                    if !METHODS.iter().any(|m| {
                        let n = head.len().min(m.len());
                        head[..n] == m.as_bytes()[..n]
                    }) {
                        return Err(sniff(head));
                    }
                    let Some(end) = find(&head[start..], b"\r\n\r\n").map(|i| start + i + 4) else {
                        if head.len() > HEAD_LIMIT {
                            return Err(Some(Protocol::Http));
                        }
                        continue;
                    };
                    // Bytes after the head belong to the body or the next request.
                    let mut tail = head.split_off(end);
                    let head = std::mem::take(head);
                    let (rewritten, body, upgrade) =
                        rewrite_head(&head, &self.host).ok_or_else(|| sniff(&head))?;
                    out.extend_from_slice(&rewritten);
                    self.state = match body {
                        _ if upgrade => HttpState::UpgradeAsked,
                        Some(body) => HttpState::Body(body),
                        None => HttpState::Head(Vec::new()),
                    };
                    self.upgrade_pending = upgrade;
                    tail.extend_from_slice(data);
                    let more = self.from_program(&tail)?;
                    out.extend(more);
                    return Ok(out);
                }
                HttpState::Body(body) => {
                    let used = advance_body(body, data, &mut out)?;
                    data = &data[used..];
                    if body_done(body) {
                        self.state = HttpState::Head(Vec::new());
                    }
                }
            }
        }
        Ok(out)
    }

    /// The status line of a response from the server; a successful upgrade
    /// turns the connection into a forwarded channel.
    pub fn from_server(&mut self, status_line: &[u8]) {
        if self.state == HttpState::UpgradeAsked {
            let switched = status_line.starts_with(b"HTTP/1.1 101");
            self.state = if switched {
                HttpState::Upgraded
            } else {
                HttpState::Head(Vec::new())
            };
            self.upgrade_pending = false;
        }
    }

    /// Whether an upgrade request waits for its answer.
    pub fn awaits_upgrade(&self) -> bool {
        self.upgrade_pending
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// New head with `Host` replaced; the body framing and whether the request
/// asks to upgrade. `None` when it is not an HTTP/1.x request.
fn rewrite_head(head: &[u8], host: &str) -> Option<(Vec<u8>, Option<Body>, bool)> {
    let text = std::str::from_utf8(head).ok()?;
    let text = text.strip_suffix("\r\n\r\n")?;
    let mut lines = text.split("\r\n");
    let request = lines.next()?;
    let mut parts = request.split(' ');
    let (Some(method), Some(target), Some(version), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    if !METHODS.iter().any(|m| m.trim_end() == method)
        || method == "CONNECT"
        || !matches!(version, "HTTP/1.1" | "HTTP/1.0")
        || !target.starts_with('/') && target != "*"
    {
        return None;
    }
    let mut out = format!("{request}\r\nHost: {host}\r\n");
    let mut body = None;
    let mut upgrade = false;
    for line in lines {
        let (name, value) = line.split_once(':')?;
        // A bare CR or LF or a folded line could smuggle another header.
        if name.is_empty() || name.contains([' ', '\t']) || line.contains(['\r', '\n', '\0']) {
            return None;
        }
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            "host" => continue,
            "content-length" => {
                let len = value.parse().ok()?;
                if body.is_some() {
                    return None;
                }
                body = Some(Body::Length(len));
            }
            "transfer-encoding" => {
                if !value.eq_ignore_ascii_case("chunked") || body.is_some() {
                    return None;
                }
                body = Some(Body::Chunked(ChunkState::Size(Vec::new())));
            }
            "upgrade" => upgrade = true,
            _ => {}
        }
        out.push_str(line);
        out.push_str("\r\n");
    }
    out.push_str("\r\n");
    if upgrade && body.is_some() {
        return None;
    }
    let body = body.filter(|b| *b != Body::Length(0));
    Some((out.into_bytes(), body, upgrade))
}

fn body_done(body: &Body) -> bool {
    matches!(body, Body::Length(0))
}

/// Consumes body bytes; returns how many were used.
fn advance_body(
    body: &mut Body,
    data: &[u8],
    out: &mut Vec<u8>,
) -> Result<usize, Option<Protocol>> {
    match body {
        Body::Length(left) => {
            let n = data.len().min(usize::try_from(*left).unwrap_or(usize::MAX));
            out.extend_from_slice(&data[..n]);
            *left -= n as u64;
            Ok(n)
        }
        Body::Chunked(state) => {
            let mut used = 0;
            while used < data.len() {
                let b = data[used];
                used += 1;
                out.push(b);
                match state {
                    ChunkState::Size(line) => {
                        line.push(b);
                        if line.len() > 1024 {
                            return Err(Some(Protocol::Http));
                        }
                        if line.ends_with(b"\r\n") {
                            let text = std::str::from_utf8(&line[..line.len() - 2])
                                .map_err(|_| Some(Protocol::Http))?;
                            let size = text.split(';').next().unwrap_or_default().trim();
                            let size =
                                u64::from_str_radix(size, 16).map_err(|_| Some(Protocol::Http))?;
                            *state = if size == 0 {
                                ChunkState::Trailer(Vec::new())
                            } else {
                                ChunkState::Data(size)
                            };
                        }
                    }
                    ChunkState::Data(left) => {
                        // The byte just pushed is data; copy the rest in bulk.
                        let n = (data.len() - used)
                            .min(usize::try_from(*left - 1).unwrap_or(usize::MAX));
                        out.extend_from_slice(&data[used..used + n]);
                        used += n;
                        *left -= 1 + n as u64;
                        if *left == 0 {
                            *state = ChunkState::DataEnd(0);
                        }
                    }
                    ChunkState::DataEnd(seen) => {
                        let expected = if *seen == 0 { b'\r' } else { b'\n' };
                        if b != expected {
                            return Err(Some(Protocol::Http));
                        }
                        *seen += 1;
                        if *seen == 2 {
                            *state = ChunkState::Size(Vec::new());
                        }
                    }
                    ChunkState::Trailer(line) => {
                        line.push(b);
                        if line.len() > HEAD_LIMIT {
                            return Err(Some(Protocol::Http));
                        }
                        if line.as_slice() == b"\r\n" {
                            *body = Body::Length(0);
                            return Ok(used);
                        }
                        if line.ends_with(b"\r\n") {
                            line.clear();
                        }
                    }
                }
            }
            Ok(used)
        }
    }
}

/// Where a resolved address leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Public,
    /// The local network: only for an exact name entered by the user.
    LocalNetwork,
    /// This computer, or an address with no ordinary use: never.
    Forbidden,
}

/// Classifies a resolved address; `own` are the addresses of this computer.
pub fn reach(ip: IpAddr, own: &[IpAddr]) -> Reach {
    let ip = match ip {
        IpAddr::V6(v6) => embedded_v4(v6).map_or(ip, IpAddr::V4),
        IpAddr::V4(_) => ip,
    };
    if own.contains(&ip) {
        return Reach::Forbidden;
    }
    match ip {
        IpAddr::V4(ip) => v4_reach(ip),
        IpAddr::V6(ip) => {
            let s = ip.segments();
            let reserved = (s[0] == 0x2001 && (s[1] < 0x0200 || s[1] == 0x0db8))
                || (s[0] == 0x3fff && s[1] < 0x1000);
            if (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80 {
                Reach::LocalNetwork
            } else if (s[0] & 0xe000) == 0x2000 && !reserved {
                Reach::Public
            } else {
                Reach::Forbidden
            }
        }
    }
}

/// IPv4 address an IPv6 one leads to (mapped, NAT64, 6to4).
fn embedded_v4(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return Some(v4);
    }
    let s = ip.segments();
    let join = |a: u16, b: u16| Ipv4Addr::from((u32::from(a) << 16) | u32::from(b));
    if s[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
        Some(join(s[6], s[7]))
    } else if s[0] == 0x2002 {
        Some(join(s[1], s[2]))
    } else {
        None
    }
}

fn v4_reach(ip: Ipv4Addr) -> Reach {
    let [a, b, c, _] = ip.octets();
    let local = a == 10
        || (a == 100 && (64..128).contains(&b))
        || (a == 169 && b == 254)
        || (a == 172 && (16..32).contains(&b))
        || (a == 192 && b == 168);
    let reserved = a == 0
        || a == 127
        || a >= 224
        || (a == 192 && b == 0 && (c == 0 || c == 2))
        || (a == 198 && (b == 18 || b == 19))
        || (a == 198 && b == 51 && c == 100)
        || (a == 203 && b == 0 && c == 113);
    match (local, reserved) {
        (true, _) => Reach::LocalNetwork,
        (_, true) => Reach::Forbidden,
        _ => Reach::Public,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hello {
    /// More bytes are needed.
    Incomplete,
    /// Not a TLS ClientHello, or one without a usable server name.
    NotTls,
    ServerName(String),
}

/// Server name (SNI) from the first bytes a client sends through a tunnel.
pub fn client_hello(bytes: &[u8]) -> Hello {
    // Joins the handshake message, which may be split into several records.
    let mut message = Vec::new();
    let mut rest = bytes;
    loop {
        if message.len() >= 4 {
            if message[0] != 1 {
                return Hello::NotTls;
            }
            let need = be(&message[1..4]) + 4;
            if need > HEAD_LIMIT {
                return Hello::NotTls;
            }
            if message.len() >= need {
                return match server_name(&message[4..need]) {
                    Some(name) => Hello::ServerName(name),
                    None => Hello::NotTls,
                };
            }
        }
        match rest {
            [] => return Hello::Incomplete,
            [kind, ..] if *kind != 22 => return Hello::NotTls,
            [_, major, ..] if *major != 3 => return Hello::NotTls,
            [_, _, _, hi, lo, body @ ..] => {
                let len = be(&[*hi, *lo]);
                if len == 0 {
                    return Hello::NotTls;
                }
                if body.len() < len {
                    return Hello::Incomplete;
                }
                message.extend_from_slice(&body[..len]);
                rest = &body[len..];
            }
            _ => return Hello::Incomplete,
        }
    }
}

fn be(bytes: &[u8]) -> usize {
    bytes.iter().fold(0, |n, b| (n << 8) | usize::from(*b))
}

/// Takes a value prefixed with its length in `width` bytes.
fn take<'a>(input: &mut &'a [u8], width: usize) -> Option<&'a [u8]> {
    let len = be(input.get(..width)?);
    let value = input.get(width..width + len)?;
    *input = &input[width + len..];
    Some(value)
}

fn server_name(mut body: &[u8]) -> Option<String> {
    body = body.get(34..)?; // version and random
    take(&mut body, 1)?; // session id
    take(&mut body, 2)?; // cipher suites
    take(&mut body, 1)?; // compression
    let mut extensions = take(&mut body, 2)?;
    let mut found = None;
    while !extensions.is_empty() {
        let kind = be(extensions.get(..2)?);
        extensions = &extensions[2..];
        let mut data = take(&mut extensions, 2)?;
        if kind == 0 {
            let mut names = take(&mut data, 2)?;
            let (&name_type, tail) = names.split_first()?;
            names = tail;
            let name = take(&mut names, 2)?;
            // Exactly one host name; anything else is ambiguous.
            if name_type != 0 || !names.is_empty() || found.is_some() {
                return None;
            }
            found = Some(domains::normalize_host(std::str::from_utf8(name).ok()?).ok()?);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate() -> HttpGate {
        HttpGate::new("example.com", 80)
    }

    #[test]
    fn http_host_is_set_for_every_request() {
        let mut g = gate();
        let out = g
            .from_program(
                b"GET /a HTTP/1.1\r\nHost: evil.org\r\nAccept: */*\r\n\r\n\
                  POST /b HTTP/1.1\r\nContent-Length: 3\r\n\r\nxyzGET /c HTTP/1.1\r\nHost: x\r\n\r\n",
            )
            .unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "GET /a HTTP/1.1\r\nHost: example.com\r\nAccept: */*\r\n\r\n\
             POST /b HTTP/1.1\r\nHost: example.com\r\nContent-Length: 3\r\n\r\nxyz\
             GET /c HTTP/1.1\r\nHost: example.com\r\n\r\n"
        );
        assert_eq!(
            HttpGate::new("example.com", 8080)
                .from_program(b"GET / HTTP/1.1\r\n\r\n")
                .unwrap(),
            b"GET / HTTP/1.1\r\nHost: example.com:8080\r\n\r\n"
        );
    }

    #[test]
    fn http_split_into_pieces_and_chunked_body() {
        let all: &[u8] = b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n\
            3\r\nabc\r\n0\r\n\r\nGET /next HTTP/1.1\r\n\r\n";
        let mut g = gate();
        let mut out = Vec::new();
        for b in all {
            out.extend(g.from_program(&[*b]).unwrap());
        }
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.ends_with("0\r\n\r\nGET /next HTTP/1.1\r\nHost: example.com\r\n\r\n"),
            "{text}"
        );
        // Something else hidden after the body is refused.
        let mut g = gate();
        assert!(
            g.from_program(b"POST / HTTP/1.1\r\nContent-Length: 1\r\n\r\nxSSH-2.0-x\r\n")
                .is_err()
        );
    }

    #[test]
    fn http_refuses_other_protocols_and_proxy_forms() {
        for data in [
            &b"SSH-2.0-OpenSSH\r\n"[..],
            b"\x16\x03\x01\x00\x05hello",
            b"USER anonymous\r\n",
            b"CONNECT evil.org:443 HTTP/1.1\r\n\r\n",
            b"GET http://evil.org/ HTTP/1.1\r\n\r\n",
            b"GET / HTTP/2.0\r\n\r\n",
            b"GET / HTTP/1.1\r\nA: b\nHost: evil.org\r\n\r\n",
            b"GET / HTTP/1.1\r\nHost : evil.org\r\n\r\n",
            b"GET / HTTP/1.1\r\nContent-Length: 1\r\nTransfer-Encoding: chunked\r\n\r\n",
        ] {
            assert!(
                gate().from_program(data).is_err(),
                "{:?}",
                String::from_utf8_lossy(data)
            );
        }
    }

    #[test]
    fn websocket_is_forwarded_only_after_101() {
        let upgrade = b"GET /ws HTTP/1.1\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n";
        let mut g = gate();
        g.from_program(upgrade).unwrap();
        assert!(g.awaits_upgrade());
        assert!(g.from_program(b"\x81\x05hello").is_err());

        let mut g = gate();
        g.from_program(upgrade).unwrap();
        g.from_server(b"HTTP/1.1 101 Switching Protocols");
        assert_eq!(g.from_program(b"\x81\x05hello").unwrap(), b"\x81\x05hello");

        let mut g = gate();
        g.from_program(upgrade).unwrap();
        g.from_server(b"HTTP/1.1 400 Bad Request");
        assert!(g.from_program(b"GET / HTTP/1.1\r\n\r\n").is_ok());
        assert!(g.from_program(b"\x81\x05hello").is_err());
    }

    #[test]
    fn https_needs_the_connection_name() {
        let tls = records(&hello(&["Example.com"]), 9999);
        assert_eq!(
            check_start(Protocol::Https, "example.com", &tls),
            Start::Pass
        );
        assert_eq!(
            check_start(Protocol::Https, "example.com", &tls[..10]),
            Start::Incomplete
        );
        assert_eq!(
            check_start(Protocol::Https, "cdn.example.com", &tls),
            Start::Refuse(Some(Protocol::Https))
        );
        let anonymous = records(&hello(&[]), 9999);
        assert!(matches!(
            check_start(Protocol::Https, "example.com", &anonymous),
            Start::Refuse(_)
        ));
        assert_eq!(
            check_start(Protocol::Https, "example.com", b"SSH-2.0-OpenSSH\r\n"),
            Start::Refuse(Some(Protocol::Ssh))
        );
        assert_eq!(
            check_start(Protocol::Https, "example.com", b"GET / HTTP/1.1\r\n"),
            Start::Refuse(Some(Protocol::Http))
        );
    }

    #[test]
    fn ssh_needs_its_banner() {
        assert_eq!(
            check_start(Protocol::Ssh, "a.cz", b"SSH-2.0-OpenSSH_9\r\n"),
            Start::Pass
        );
        assert_eq!(
            check_start(Protocol::Ssh, "a.cz", b"SSH-2"),
            Start::Incomplete
        );
        let tls = records(&hello(&["a.cz"]), 9999);
        assert_eq!(
            check_start(Protocol::Ssh, "a.cz", &tls),
            Start::Refuse(Some(Protocol::Https))
        );
        assert!(matches!(
            check_start(Protocol::Ssh, "a.cz", b"SSH-1.5-x"),
            Start::Refuse(_)
        ));
    }

    #[test]
    fn ftps_must_start_encryption() {
        assert_eq!(ftps_command(b"AUTH TLS\r\n"), Start::Pass);
        assert_eq!(ftps_command(b"auth ssl\r\n"), Start::Pass);
        assert_eq!(ftps_command(b"AUTH T"), Start::Incomplete);
        assert_eq!(ftps_command(&records(&hello(&["a.cz"]), 9999)), Start::Pass);
        assert_eq!(
            ftps_command(b"USER anonymous\r\n"),
            Start::Refuse(Some(Protocol::Ftps))
        );
        assert_eq!(
            ftps_command(b"PASS x\r\n"),
            Start::Refuse(Some(Protocol::Ftps))
        );
        assert_eq!(check_ftps_data(&records(&hello(&[]), 9999)), Start::Pass);
        assert_eq!(check_ftps_data(b"plain data"), Start::Refuse(None));
        assert!(FTPS_DATA_PORTS.contains(&1024) && !FTPS_DATA_PORTS.contains(&1023));
    }

    #[test]
    fn tcp_refuses_known_protocols() {
        for data in [
            records(&hello(&["a.cz"]), 9999),
            b"GET / HTTP/1.1\r\n".to_vec(),
            b"SSH-2.0-x\r\n".to_vec(),
            b"USER x\r\n".to_vec(),
            b"AUTH TLS\r\n".to_vec(),
        ] {
            let mut w = TcpWatch::default();
            // Split at every point, so a protocol cannot hide in pieces.
            let (a, b) = data.split_at(2);
            let refused = w.feed(a).is_err() || w.feed(b).is_err();
            assert!(refused, "{:?}", String::from_utf8_lossy(&data));
        }
        let mut w = TcpWatch::default();
        assert!(w.feed(b"\x00\x00\x00\x08postgres").is_ok());
        assert!(
            w.feed(b"GET / HTTP/1.1").is_ok(),
            "checked only at the start"
        );
    }

    #[test]
    fn refusal_is_told_apart_from_unreachable() {
        let blocked = blocked_response("evil.org", 80, Some(Protocol::Http), Reason::NotAllowed);
        assert!(blocked.starts_with("HTTP/1.1 403 "));
        assert!(blocked.contains(
            "MCP Buddy blocked access to evil.org (port 80, protocol http): the domain is not allowed. \
             Use the request_domain tool to ask for it."
        ));
        let local = blocked_response("nas.cz", 80, Some(Protocol::Http), Reason::LocalNetwork);
        assert!(!local.contains("request_domain"));
        let down = unreachable_response("example.com");
        assert!(down.starts_with("HTTP/1.1 502 "));
        assert!(!down.contains("blocked"));
        let body = down.split("\r\n\r\n").nth(1).unwrap();
        assert!(down.contains(&format!("Content-Length: {}\r\n", body.len())));
    }

    #[test]
    fn addresses_are_classified() {
        let check = |ips: &[&str], expected: Reach| {
            for ip in ips {
                assert_eq!(reach(ip.parse().unwrap(), &[]), expected, "{ip}");
            }
        };
        check(
            &[
                "127.0.0.1",
                "0.0.0.0",
                "224.0.0.1",
                "255.255.255.255",
                "::1",
                "::",
                "ff02::1",
                "::ffff:127.0.0.1",
                "64:ff9b::7f00:1",
                "2002:7f00:1::",
                "2001:db8::1",
            ],
            Reach::Forbidden,
        );
        check(
            &[
                "10.1.2.3",
                "172.16.0.1",
                "172.31.9.9",
                "192.168.1.1",
                "169.254.1.1",
                "100.64.0.1",
                "fe80::1",
                "fc00::1",
                "::ffff:192.168.1.1",
            ],
            Reach::LocalNetwork,
        );
        check(
            &[
                "151.101.0.223",
                "172.32.0.1",
                "2a04:4e42::223",
                "::ffff:1.1.1.1",
            ],
            Reach::Public,
        );
    }

    #[test]
    fn own_address_is_never_allowed() {
        let own = ["192.168.1.5".parse().unwrap(), "2a00::5".parse().unwrap()];
        for ip in ["192.168.1.5", "::ffff:192.168.1.5", "2a00::5"] {
            assert_eq!(reach(ip.parse().unwrap(), &own), Reach::Forbidden);
        }
        assert_eq!(
            reach("192.168.1.6".parse().unwrap(), &own),
            Reach::LocalNetwork
        );
    }

    fn sized(width: usize, data: &[u8]) -> Vec<u8> {
        let len = (data.len() as u32).to_be_bytes();
        [&len[4 - width..], data].concat()
    }

    fn hello(names: &[&str]) -> Vec<u8> {
        let mut ext = vec![0, 10, 0, 0];
        if !names.is_empty() {
            let list: Vec<u8> = names
                .iter()
                .flat_map(|n| [vec![0], sized(2, n.as_bytes())].concat())
                .collect();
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
        [vec![1], sized(3, &body)].concat()
    }

    fn records(message: &[u8], size: usize) -> Vec<u8> {
        message
            .chunks(size)
            .flat_map(|c| [vec![22, 3, 1], sized(2, c)].concat())
            .collect()
    }

    #[test]
    fn server_name_is_read_even_when_split() {
        let message = hello(&["Example.com"]);
        let expected = Hello::ServerName("example.com".into());
        assert_eq!(client_hello(&records(&message, 9999)), expected);
        assert_eq!(client_hello(&records(&message, 7)), expected);
        let whole = records(&message, 9999);
        for n in 0..whole.len() {
            assert_eq!(client_hello(&whole[..n]), Hello::Incomplete, "{n}");
        }
    }

    #[test]
    fn missing_ambiguous_or_foreign_protocol_is_not_tls() {
        for names in [
            &[][..],
            &["example.com", "evil.org"][..],
            &["127.0.0.1"][..],
        ] {
            assert_eq!(client_hello(&records(&hello(names), 9999)), Hello::NotTls);
        }
        assert_eq!(
            client_hello(b"GET / HTTP/1.1\r\nHost: evil.org"),
            Hello::NotTls
        );
        assert_eq!(client_hello(b"SSH-2.0-x"), Hello::NotTls);
    }
}
