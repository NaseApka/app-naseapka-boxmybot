//! Checks made by the proxy (spec features/network/domains.md §Cesta do
//! internetu), without any input or output: request head, TLS server name
//! and the resolved address. The transport calls them for every connection.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::domains::{self, DomainPattern};

/// Longest accepted request head.
pub const HEAD_LIMIT: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// `CONNECT host:port`; must continue with TLS for the same name.
    Tunnel { host: String, port: u16 },
    /// Plain HTTP; `head` is the head to send to the server.
    Http {
        host: String,
        port: u16,
        head: Vec<u8>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Malformed,
    /// Blocked by the rules; the name is recorded for the project.
    Blocked(String),
}

impl Refusal {
    /// The complete HTTP response for the program in Linux.
    pub fn response(&self) -> String {
        match self {
            Self::Malformed => response("400 Bad Request", "MCP Buddy: malformed proxy request."),
            Self::Blocked(domain) => response("403 Forbidden", &blocked_text(domain)),
        }
    }
}

/// Text telling a blocked domain apart from an unreachable server.
pub fn blocked_text(domain: &str) -> String {
    format!(
        "MCP Buddy blocked access to domain {domain}. Use the request_domain tool to ask for it."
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

/// Evaluates a request head (up to and including the empty line).
pub fn evaluate(head: &[u8], exceptions: &[DomainPattern]) -> Result<Target, Refusal> {
    let text = std::str::from_utf8(head).map_err(|_| Refusal::Malformed)?;
    let text = text.strip_suffix("\r\n\r\n").ok_or(Refusal::Malformed)?;
    let mut lines = text.split("\r\n");
    let mut parts = lines.next().ok_or(Refusal::Malformed)?.split(' ');
    let (Some(method), Some(uri), Some(version), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(Refusal::Malformed);
    };
    if method.is_empty() || !matches!(version, "HTTP/1.1" | "HTTP/1.0") {
        return Err(Refusal::Malformed);
    }
    if method == "CONNECT" {
        let (host, port) = split_authority(uri, None)?;
        return Ok(Target::Tunnel {
            host: allowed_host(host, exceptions)?,
            port,
        });
    }
    let rest = strip_scheme(uri).ok_or(Refusal::Malformed)?;
    let cut = rest.find(['/', '?']).unwrap_or(rest.len());
    let (authority, path) = rest.split_at(cut);
    let (host, port) = split_authority(authority, Some(80))?;
    let host = allowed_host(host, exceptions)?;
    let slash = if path.starts_with('/') { "" } else { "/" };
    let mut out = format!("{method} {slash}{path} HTTP/1.1\r\nHost: {host}");
    if port != 80 {
        out.push_str(&format!(":{port}"));
    }
    out.push_str("\r\n");
    for line in lines {
        let (name, _) = line.split_once(':').ok_or(Refusal::Malformed)?;
        // A bare CR or LF or a folded line could smuggle another header.
        if name.is_empty() || name.contains([' ', '\t']) || line.contains(['\r', '\n', '\0']) {
            return Err(Refusal::Malformed);
        }
        // One request per connection, so every request is checked again.
        // Upgrade would turn it into an unchecked channel.
        let dropped = ["host", "connection", "keep-alive", "upgrade"];
        let lower = name.to_ascii_lowercase();
        if !dropped.contains(&lower.as_str()) && !lower.starts_with("proxy-") {
            out.push_str(line);
            out.push_str("\r\n");
        }
    }
    out.push_str("Connection: close\r\n\r\n");
    Ok(Target::Http {
        host,
        port,
        head: out.into_bytes(),
    })
}

fn strip_scheme(uri: &str) -> Option<&str> {
    let (scheme, rest) = uri.split_once("://")?;
    scheme.eq_ignore_ascii_case("http").then_some(rest)
}

fn split_authority(authority: &str, default: Option<u16>) -> Result<(&str, u16), Refusal> {
    if authority.contains('@') {
        return Err(Refusal::Malformed);
    }
    if let Some(rest) = authority.strip_prefix('[') {
        // IPv6 literal: never allowed, reported as such.
        let host = rest.split(']').next().unwrap_or(rest);
        return Err(Refusal::Blocked(host.to_owned()));
    }
    match authority.split_once(':') {
        Some((host, port)) => Ok((host, port.parse().map_err(|_| Refusal::Malformed)?)),
        None => Ok((authority, default.ok_or(Refusal::Malformed)?)),
    }
}

fn allowed_host(host: &str, exceptions: &[DomainPattern]) -> Result<String, Refusal> {
    let name = domains::normalize_host(host).map_err(|_| Refusal::Blocked(host.to_owned()))?;
    if domains::is_allowed(&name, exceptions) {
        Ok(name)
    } else {
        Err(Refusal::Blocked(name))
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

/// Response for a name leading to the local network that the user did not
/// enter. Not recorded among the blocked domains.
pub fn local_network_response(domain: &str) -> String {
    response(
        "403 Forbidden",
        &format!(
            "MCP Buddy blocked access to domain {domain}: it leads to the local network. \
             Only the user can allow it, by entering the domain in the project detail in MCP Buddy."
        ),
    )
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

    fn exceptions() -> Vec<DomainPattern> {
        vec![DomainPattern::parse("example.com").unwrap()]
    }

    fn eval(head: &str) -> Result<Target, Refusal> {
        evaluate(head.as_bytes(), &exceptions())
    }

    fn blocked(name: &str) -> Result<Target, Refusal> {
        Err(Refusal::Blocked(name.to_owned()))
    }

    #[test]
    fn connect_only_to_allowed_names() {
        assert_eq!(
            eval("CONNECT Example.com:443 HTTP/1.1\r\nHost: x\r\n\r\n"),
            Ok(Target::Tunnel {
                host: "example.com".into(),
                port: 443
            })
        );
        for (host, name) in [
            ("evil.org", "evil.org"),
            ("www.example.com", "www.example.com"),
            ("93.184.216.34", "93.184.216.34"),
            ("2130706433", "2130706433"),
            ("localhost", "localhost"),
        ] {
            let head = format!("CONNECT {host}:443 HTTP/1.1\r\n\r\n");
            assert_eq!(eval(&head), blocked(name), "{host}");
        }
        assert_eq!(eval("CONNECT [::1]:443 HTTP/1.1\r\n\r\n"), blocked("::1"));
    }

    #[test]
    fn http_host_header_follows_the_address() {
        let got = eval(
            "GET http://example.com/a?b HTTP/1.1\r\nHost: evil.org\r\nProxy-Authorization: x\r\n\
             Connection: Upgrade\r\nUpgrade: websocket\r\nAccept: */*\r\n\r\n",
        );
        let Ok(Target::Http { host, port, head }) = got else {
            panic!("{got:?}");
        };
        assert_eq!((host.as_str(), port), ("example.com", 80));
        assert_eq!(
            String::from_utf8(head).unwrap(),
            "GET /a?b HTTP/1.1\r\nHost: example.com\r\nAccept: */*\r\nConnection: close\r\n\r\n"
        );
        assert_eq!(
            eval("GET http://evil.org/ HTTP/1.1\r\nHost: example.com\r\n\r\n"),
            blocked("evil.org")
        );
    }

    #[test]
    fn malformed_heads() {
        for head in [
            "GET / HTTP/1.1\r\n\r\n",
            "GET ftp://example.com/ HTTP/1.1\r\n\r\n",
            "GET http://example.com/ HTTP/1.1\r\nA: b\nHost: evil.org\r\n\r\n",
            "GET http://example.com/ HTTP/1.1\r\nHost : evil.org\r\n\r\n",
            "GET http://user@example.com/ HTTP/1.1\r\n\r\n",
            "CONNECT example.com HTTP/1.1\r\n\r\n",
            "CONNECT example.com:443 HTTP/1.1\r\n",
            "\r\n\r\n",
        ] {
            assert_eq!(eval(head), Err(Refusal::Malformed), "{head:?}");
        }
    }

    #[test]
    fn refusal_is_told_apart_from_unreachable() {
        let blocked = Refusal::Blocked("evil.org".into()).response();
        assert!(blocked.starts_with("HTTP/1.1 403 "));
        assert!(blocked.contains(
            "MCP Buddy blocked access to domain evil.org. Use the request_domain tool to ask for it."
        ));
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
