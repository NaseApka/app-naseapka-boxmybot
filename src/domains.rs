//! Allowed domains (spec features/network/domains.md, entities.md
//! §DomainException): pattern syntax, the default list and the decision.

use std::collections::VecDeque;
use std::fmt;

use serde::{Deserialize, Serialize};

/// Domains every project may reach. Only Debian packages and their security
/// fixes, PyPI and Python builds; GitHub must never appear here (`network/R4`).
pub const DEFAULT_DOMAINS: [&str; 5] = [
    "deb.debian.org",
    "security.debian.org",
    "pypi.org",
    "files.pythonhosted.org",
    "releases.astral.sh",
];

/// How many blocked domains a project remembers.
pub const BLOCKED_LIMIT: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    /// The input is a URL; the contained domain is offered instead.
    Address {
        suggestion: String,
    },
    IpAddress,
    Invalid,
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Address { suggestion } => {
                write!(f, "expected a domain, not an address; use {suggestion}")
            }
            Self::IpAddress => write!(f, "an IP address cannot be allowed, use a domain name"),
            Self::Invalid => write!(
                f,
                "invalid domain; use a name like example.com or *.example.com"
            ),
        }
    }
}

impl std::error::Error for DomainError {}

/// A validated pattern: an exact name, or `*.` plus at least two labels.
/// Stored lowercase in punycode.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct DomainPattern(String);

impl DomainPattern {
    pub fn parse(input: &str) -> Result<Self, DomainError> {
        let input = input.trim();
        if looks_like_address(input) {
            if host_of_address(input) == Some("::") {
                return Err(DomainError::IpAddress);
            }
            return Err(match host_of_address(input).map(Self::parse) {
                Some(Ok(pattern)) => DomainError::Address {
                    suggestion: pattern.display(),
                },
                Some(Err(DomainError::IpAddress)) => DomainError::IpAddress,
                _ => DomainError::Invalid,
            });
        }
        if let Some(base) = input.strip_prefix("*.") {
            let base = normalize_host(base)?;
            if !base.contains('.') {
                return Err(DomainError::Invalid);
            }
            return Ok(Self(format!("*.{base}")));
        }
        normalize_host(input).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_wildcard(&self) -> bool {
        self.0.starts_with("*.")
    }

    /// `host` must be normalized by [`normalize_host`].
    pub fn matches(&self, host: &str) -> bool {
        match self.0.strip_prefix('*') {
            // `suffix` starts with a dot, so `x.y` itself never matches `*.x.y`.
            Some(suffix) => host.len() > suffix.len() && host.ends_with(suffix),
            None => self.0 == host,
        }
    }

    /// The original (Unicode) spelling for the user.
    pub fn display(&self) -> String {
        match self.0.strip_prefix("*.") {
            Some(base) => format!("*.{}", idna::domain_to_unicode(base).0),
            None => idna::domain_to_unicode(&self.0).0,
        }
    }
}

impl TryFrom<String> for DomainPattern {
    type Error = DomainError;
    fn try_from(value: String) -> Result<Self, DomainError> {
        Self::parse(&value)
    }
}

impl From<DomainPattern> for String {
    fn from(value: DomainPattern) -> Self {
        value.0
    }
}

fn looks_like_address(input: &str) -> bool {
    input.contains("://") || input.contains(['/', ':', '?', '#', '@'])
}

fn host_of_address(input: &str) -> Option<&str> {
    let rest = input.split_once("://").map_or(input, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?;
    if host.starts_with('[') || host.matches(':').count() > 1 {
        return Some("::"); // IPv6 literal, reported as an IP address below
    }
    host.split(':').next().filter(|h| !h.is_empty())
}

/// Lowercase punycode form of a host name; refuses IP addresses (including
/// the numeric shorthands resolvers accept, e.g. `127.1` or `0x7f000001`).
pub fn normalize_host(host: &str) -> Result<String, DomainError> {
    if host.parse::<std::net::IpAddr>().is_ok() || host == "::" {
        return Err(DomainError::IpAddress);
    }
    let ascii = idna::domain_to_ascii_strict(host).map_err(|_| DomainError::Invalid)?;
    let last = ascii.rsplit('.').next().unwrap_or_default();
    if last.starts_with("0x") || (!last.is_empty() && last.bytes().all(|b| b.is_ascii_digit())) {
        return Err(DomainError::IpAddress);
    }
    if !ascii.contains('.') || ascii.split('.').any(str::is_empty) {
        return Err(DomainError::Invalid);
    }
    Ok(ascii)
}

/// Protocol of an allowed address (spec §Protokoly, `network/R15`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Https,
    Http,
    Ssh,
    Ftps,
    Tcp,
}

impl Protocol {
    pub const ALL: [Self; 5] = [Self::Https, Self::Http, Self::Ssh, Self::Ftps, Self::Tcp];

    /// Port filled in for the user; `tcp` has none, the user enters it.
    pub fn default_port(self) -> Option<u16> {
        match self {
            Self::Https => Some(443),
            Self::Http => Some(80),
            Self::Ssh => Some(22),
            Self::Ftps => Some(21),
            Self::Tcp => None,
        }
    }

    /// Only web protocols accept `*.` patterns (`network/R3`).
    pub fn allows_wildcard(self) -> bool {
        matches!(self, Self::Https | Self::Http)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Https => "https",
            Self::Http => "http",
            Self::Ssh => "ssh",
            Self::Ftps => "ftps",
            Self::Tcp => "tcp",
        }
    }

    pub fn parse(input: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.as_str() == input)
    }
}

impl fmt::Display for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PermissionError {
    Domain(DomainError),
    /// `*.` with a protocol other than `https` or `http`.
    WildcardProtocol,
    /// `tcp` without a port, or port 0.
    Port,
}

impl fmt::Display for PermissionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(e) => e.fmt(f),
            Self::WildcardProtocol => {
                write!(f, "a pattern with *. is allowed only for https and http")
            }
            Self::Port => write!(f, "the port must be 1-65535; tcp needs a port"),
        }
    }
}

impl std::error::Error for PermissionError {}

/// One allowed triple: domain, protocol and port (entities.md §DomainException).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "RawPermission", into = "RawPermission")]
pub struct Permission {
    pattern: DomainPattern,
    protocol: Protocol,
    port: u16,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPermission {
    pattern: String,
    protocol: Protocol,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    port: Option<u16>,
}

impl Permission {
    /// `port` defaults by the protocol.
    pub fn new(
        pattern: &str,
        protocol: Protocol,
        port: Option<u16>,
    ) -> Result<Self, PermissionError> {
        let pattern = DomainPattern::parse(pattern).map_err(PermissionError::Domain)?;
        if pattern.is_wildcard() && !protocol.allows_wildcard() {
            return Err(PermissionError::WildcardProtocol);
        }
        let port = port
            .or(protocol.default_port())
            .filter(|p| *p != 0)
            .ok_or(PermissionError::Port)?;
        Ok(Self {
            pattern,
            protocol,
            port,
        })
    }

    pub fn https(pattern: &str) -> Result<Self, PermissionError> {
        Self::new(pattern, Protocol::Https, None)
    }

    pub fn pattern(&self) -> &DomainPattern {
        &self.pattern
    }

    pub fn protocol(&self) -> Protocol {
        self.protocol
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// `host` must be normalized by [`normalize_host`].
    pub fn covers(&self, host: &str, port: u16) -> bool {
        self.port == port && self.pattern.matches(host)
    }
}

impl TryFrom<RawPermission> for Permission {
    type Error = PermissionError;
    fn try_from(raw: RawPermission) -> Result<Self, PermissionError> {
        Self::new(&raw.pattern, raw.protocol, raw.port)
    }
}

impl From<Permission> for RawPermission {
    fn from(p: Permission) -> Self {
        Self {
            pattern: p.pattern.into(),
            protocol: p.protocol,
            port: Some(p.port),
        }
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({} {})",
            self.pattern.display(),
            self.protocol,
            self.port
        )
    }
}

/// One released version of a set; every entry is `https` on 443.
#[derive(Debug)]
pub struct SetVersion {
    pub version: u32,
    pub hosts: &'static [&'static str],
}

/// A named list of addresses defined in code (`network/R18`).
#[derive(Debug)]
pub struct SetDefinition {
    pub id: &'static str,
    pub name: &'static str,
    /// Anyone can upload content there (`ui.md` §Upozornění na riziko).
    pub anyone_uploads: bool,
    /// All released versions, oldest first; the last one is current.
    pub versions: &'static [SetVersion],
}

impl SetDefinition {
    pub fn current(&self) -> &SetVersion {
        self.versions.last().expect("a set has a version")
    }

    pub fn version(&self, version: u32) -> Option<&SetVersion> {
        self.versions.iter().find(|v| v.version == version)
    }
}

pub const SETS: [SetDefinition; 2] = [
    SetDefinition {
        id: "github",
        name: "GitHub",
        anyone_uploads: true,
        versions: &[SetVersion {
            version: 1,
            hosts: &[
                "github.com",
                "api.github.com",
                "codeload.github.com",
                "objects.githubusercontent.com",
                "raw.githubusercontent.com",
                "release-assets.githubusercontent.com",
                "ghcr.io",
                "pkg-containers.githubusercontent.com",
            ],
        }],
    },
    SetDefinition {
        id: "npm",
        name: "npm",
        anyone_uploads: true,
        versions: &[SetVersion {
            version: 1,
            hosts: &["registry.npmjs.org", "registry.yarnpkg.com"],
        }],
    },
];

pub fn set(id: &str) -> Option<&'static SetDefinition> {
    SETS.iter().find(|s| s.id == id)
}

/// Sets containing `host` on `https` 443, for "allow the whole set".
pub fn sets_with(host: &str) -> Vec<&'static SetDefinition> {
    SETS.iter()
        .filter(|s| s.current().hosts.contains(&host))
        .collect()
}

/// A set added to a project with its accepted version (entities.md §AllowedSet).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "RawSetRef", into = "RawSetRef")]
pub struct SetRef {
    id: String,
    version: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSetRef {
    id: String,
    version: u32,
}

impl SetRef {
    /// The current version of a known set.
    pub fn current(id: &str) -> Option<Self> {
        set(id).map(|s| Self {
            id: s.id.to_owned(),
            version: s.current().version,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn version(&self) -> u32 {
        self.version
    }

    pub fn definition(&self) -> &'static SetDefinition {
        set(&self.id).expect("validated set id")
    }

    pub fn hosts(&self) -> &'static [&'static str] {
        self.definition()
            .version(self.version)
            .expect("validated set version")
            .hosts
    }

    /// Newer version offered for approval in the project detail.
    pub fn newer(&self) -> Option<&'static SetVersion> {
        let current = self.definition().current();
        (current.version > self.version).then_some(current)
    }
}

impl TryFrom<RawSetRef> for SetRef {
    type Error = String;
    fn try_from(raw: RawSetRef) -> Result<Self, String> {
        let def = set(&raw.id).ok_or_else(|| format!("unknown set {}", raw.id))?;
        def.version(raw.version)
            .ok_or_else(|| format!("set {} has no version {}", raw.id, raw.version))?;
        Ok(Self {
            id: def.id.to_owned(),
            version: raw.version,
        })
    }
}

impl From<SetRef> for RawSetRef {
    fn from(s: SetRef) -> Self {
        Self {
            id: s.id,
            version: s.version,
        }
    }
}

/// Where a permission for a connection comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    Default,
    Set(&'static str),
    Exception(Permission),
}

/// A permission matching the domain and port of a connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
    pub protocol: Protocol,
    pub source: Source,
}

/// All permissions of a project for `host` (normalized) and `port`. Empty
/// means the connection is refused; see [`refusal_without_grant`].
pub fn grants(host: &str, port: u16, exceptions: &[Permission], sets: &[SetRef]) -> Vec<Grant> {
    let mut out = Vec::new();
    if port == 443 && DEFAULT_DOMAINS.contains(&host) {
        out.push(Grant {
            protocol: Protocol::Https,
            source: Source::Default,
        });
    }
    for s in sets {
        if port == 443 && s.hosts().contains(&host) {
            out.push(Grant {
                protocol: Protocol::Https,
                source: Source::Set(s.definition().id),
            });
        }
    }
    for e in exceptions {
        if e.covers(host, port) {
            out.push(Grant {
                protocol: e.protocol,
                source: Source::Exception(e.clone()),
            });
        }
    }
    out
}

/// Why a connection without a grant is refused: the domain may be allowed on
/// another port or protocol.
pub fn refusal_without_grant(host: &str, exceptions: &[Permission], sets: &[SetRef]) -> Reason {
    let known = DEFAULT_DOMAINS.contains(&host)
        || sets.iter().any(|s| s.hosts().contains(&host))
        || exceptions.iter().any(|e| e.pattern.matches(host));
    if known {
        Reason::ProtocolNotAllowed
    } else {
        Reason::NotAllowed
    }
}

/// Whether the triple is already allowed (`request_domain` answers at once).
pub fn is_allowed(permission: &Permission, exceptions: &[Permission], sets: &[SetRef]) -> bool {
    if exceptions.contains(permission) {
        return true;
    }
    let host = permission.pattern.as_str();
    !permission.pattern.is_wildcard()
        && grants(host, permission.port, &[], sets)
            .iter()
            .any(|g| g.protocol == permission.protocol)
}

/// Why a connection was blocked (spec §Zablokovaná spojení).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    NotAllowed,
    ProtocolNotAllowed,
    LocalNetwork,
    ThisComputer,
    AddressWithoutName,
}

impl Reason {
    /// For the records (`logging/R1`).
    pub fn code(self) -> &'static str {
        match self {
            Self::NotAllowed => "network/not_allowed",
            Self::ProtocolNotAllowed => "network/protocol_not_allowed",
            Self::LocalNetwork => "network/local_network",
            Self::ThisComputer => "network/this_computer",
            Self::AddressWithoutName => "network/address_without_name",
        }
    }

    /// Text for the agent.
    pub fn text(self) -> &'static str {
        match self {
            Self::NotAllowed => "the domain is not allowed",
            Self::ProtocolNotAllowed => "the domain is allowed only for another protocol or port",
            Self::LocalNetwork => {
                "the domain leads to the local network; only the user can allow it, \
                 by entering the exact name in the project detail"
            }
            Self::ThisComputer => "addresses of this computer are never reachable",
            Self::AddressWithoutName => "connection to an address without a name",
        }
    }

    /// Whether the agent may ask with `request_domain` and the window offers
    /// the entry for ticking.
    pub fn can_request(self) -> bool {
        !matches!(self, Self::LocalNetwork | Self::ThisComputer)
    }
}

/// A connection the project was refused (entities.md §BlockedConnection).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockedConnection {
    /// Normalized name, or the address for a connection without a name.
    pub domain: String,
    pub port: u16,
    /// Recognized protocol; `None` is stored as `unknown`.
    #[serde(with = "recognized")]
    pub protocol: Option<Protocol>,
    pub reason: Reason,
    /// Unix time in seconds.
    pub last_at: u64,
    pub count: u64,
}

mod recognized {
    use super::Protocol;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(p: &Option<Protocol>, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(p.map_or("unknown", Protocol::as_str))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Protocol>, D::Error> {
        let text = String::deserialize(d)?;
        if text == "unknown" {
            return Ok(None);
        }
        Protocol::parse(&text)
            .map(Some)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown protocol {text}")))
    }
}

/// Blocked connections of one project, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlockedList(VecDeque<BlockedConnection>);

impl BlockedList {
    /// The triple is kept once; the latest reason wins.
    pub fn record(
        &mut self,
        domain: &str,
        port: u16,
        protocol: Option<Protocol>,
        reason: Reason,
        now: u64,
    ) {
        let count = match self
            .0
            .iter()
            .position(|b| b.domain == domain && b.port == port && b.protocol == protocol)
        {
            Some(i) => self.0.remove(i).map_or(0, |b| b.count),
            None => 0,
        };
        self.0.push_back(BlockedConnection {
            domain: domain.to_owned(),
            port,
            protocol,
            reason,
            last_at: now,
            count: count + 1,
        });
        while self.0.len() > BLOCKED_LIMIT {
            self.0.pop_front();
        }
    }

    /// Drops every entry the project may reach now.
    pub fn forget_allowed(&mut self, exceptions: &[Permission], sets: &[SetRef]) {
        self.0.retain(|b| {
            let Some(protocol) = b.protocol else {
                return true;
            };
            !grants(&b.domain, b.port, exceptions, sets)
                .iter()
                .any(|g| g.protocol == protocol)
        });
    }

    /// Entries blocked at `since` or later (`network/R8` uses 24 hours).
    pub fn since(&self, since: u64) -> impl Iterator<Item = &BlockedConnection> {
        self.0.iter().filter(move |b| b.last_at >= since)
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &BlockedConnection> {
        self.0.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> DomainPattern {
        DomainPattern::parse(s).unwrap()
    }

    #[test]
    fn exact_and_wildcard() {
        assert!(p("Example.COM").matches("example.com"));
        assert!(!p("example.com").matches("www.example.com"));
        let w = p("*.microsoft.com");
        assert!(w.matches("a.microsoft.com"));
        assert!(w.matches("a.b.microsoft.com"));
        assert!(!w.matches("microsoft.com"));
        assert!(!w.matches("evilmicrosoft.com"));
        assert!(!w.matches("microsoft.com.evil.org"));
    }

    #[test]
    fn invalid_patterns() {
        for s in [
            "*",
            "*.com",
            "",
            "a..b",
            "*.*.com",
            "a.*.com",
            "x y.com",
            "com",
            "example.com.",
        ] {
            assert_eq!(DomainPattern::parse(s), Err(DomainError::Invalid), "{s}");
        }
        for s in [
            "127.0.0.1",
            "::1",
            "127.1",
            "0x7f.1",
            "http://10.0.0.1/x",
            "[::1]:80",
        ] {
            assert_eq!(DomainPattern::parse(s), Err(DomainError::IpAddress), "{s}");
        }
    }

    #[test]
    fn address_suggests_domain() {
        for s in [
            "https://User@Docs.Example.com:8080/a?b#c",
            "docs.example.com/a",
            "docs.example.com:443",
        ] {
            assert_eq!(
                DomainPattern::parse(s),
                Err(DomainError::Address {
                    suggestion: "docs.example.com".into()
                }),
                "{s}"
            );
        }
    }

    #[test]
    fn punycode_is_stored_unicode_shown() {
        let d = p("*.Háčky.cz");
        assert_eq!(d.as_str(), "*.xn--hky-ela4t.cz");
        assert_eq!(d.display(), "*.háčky.cz");
        assert!(d.matches(&normalize_host("www.háčky.cz").unwrap()));
    }

    fn perm(s: &str, protocol: Protocol, port: Option<u16>) -> Permission {
        Permission::new(s, protocol, port).unwrap()
    }

    #[test]
    fn default_list_has_no_upload_services() {
        for host in ["github.com", "registry.npmjs.org", "codeload.github.com"] {
            assert!(grants(host, 443, &[], &[]).is_empty(), "{host}");
        }
        let g = grants("pypi.org", 443, &[], &[]);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].protocol, Protocol::Https);
        assert!(grants("pypi.org", 80, &[], &[]).is_empty());
    }

    #[test]
    fn permission_validation() {
        assert_eq!(perm("a.cz", Protocol::Ssh, None).port(), 22);
        assert_eq!(perm("a.cz", Protocol::Ftps, None).port(), 21);
        assert_eq!(perm("*.a.cz", Protocol::Http, None).port(), 80);
        for p in [Protocol::Ssh, Protocol::Ftps, Protocol::Tcp] {
            assert_eq!(
                Permission::new("*.a.cz", p, Some(5000)),
                Err(PermissionError::WildcardProtocol)
            );
        }
        assert_eq!(
            Permission::new("a.cz", Protocol::Tcp, None),
            Err(PermissionError::Port)
        );
        assert_eq!(
            Permission::new("a.cz", Protocol::Https, Some(0)),
            Err(PermissionError::Port)
        );
        assert!(matches!(
            Permission::new("10.0.0.1", Protocol::Ssh, None),
            Err(PermissionError::Domain(DomainError::IpAddress))
        ));
    }

    #[test]
    fn triple_is_exact() {
        let ex = [perm("example.com", Protocol::Https, None)];
        assert_eq!(grants("example.com", 443, &ex, &[]).len(), 1);
        assert!(grants("example.com", 80, &ex, &[]).is_empty());
        assert!(grants("example.com", 8443, &ex, &[]).is_empty());
        assert_eq!(
            refusal_without_grant("example.com", &ex, &[]),
            Reason::ProtocolNotAllowed
        );
        assert_eq!(
            refusal_without_grant("evil.org", &ex, &[]),
            Reason::NotAllowed
        );
        assert_eq!(
            refusal_without_grant("pypi.org", &[], &[]),
            Reason::ProtocolNotAllowed
        );
    }

    #[test]
    fn permissions_round_trip_through_yaml() {
        let list = vec![
            perm("*.Example.com", Protocol::Http, None),
            perm("srv.cz", Protocol::Tcp, Some(5432)),
        ];
        let text = serde_yaml_ng::to_string(&list).unwrap();
        assert!(text.contains("protocol: tcp"), "{text}");
        let back: Vec<Permission> = serde_yaml_ng::from_str(&text).unwrap();
        assert_eq!(back, list);
        let short: Vec<Permission> =
            serde_yaml_ng::from_str("- {pattern: a.cz, protocol: ssh}").unwrap();
        assert_eq!(short[0].port(), 22);
        for bad in [
            "- {pattern: '*.a.cz', protocol: ssh}",
            "- {pattern: a.cz, protocol: tcp}",
            "- {pattern: a.cz, protocol: gopher}",
            "- {pattern: a.cz, protocol: https, port: 70000}",
            "- {pattern: a.cz}",
        ] {
            assert!(
                serde_yaml_ng::from_str::<Vec<Permission>>(bad).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn sets_keep_the_accepted_version() {
        let github = SetRef::current("github").unwrap();
        assert!(github.definition().anyone_uploads);
        assert_eq!(
            grants(
                "codeload.github.com",
                443,
                &[],
                std::slice::from_ref(&github)
            )
            .len(),
            1
        );
        assert!(
            grants(
                "codeload.github.com",
                22,
                &[],
                std::slice::from_ref(&github)
            )
            .is_empty()
        );
        assert!(github.newer().is_none());
        assert!(serde_yaml_ng::from_str::<SetRef>("{id: github, version: 99}").is_err());
        assert!(serde_yaml_ng::from_str::<SetRef>("{id: nope, version: 1}").is_err());
        assert_eq!(sets_with("registry.npmjs.org")[0].id, "npm");
        for s in &SETS {
            for v in s.versions {
                for h in v.hosts {
                    assert_eq!(normalize_host(h).as_deref(), Ok(*h));
                }
            }
        }
    }

    #[test]
    fn already_allowed_triples() {
        let sets = [SetRef::current("npm").unwrap()];
        let ex = [perm("a.cz", Protocol::Ssh, None)];
        assert!(is_allowed(&perm("a.cz", Protocol::Ssh, None), &ex, &sets));
        assert!(is_allowed(
            &Permission::https("registry.npmjs.org").unwrap(),
            &ex,
            &sets
        ));
        assert!(is_allowed(
            &Permission::https("pypi.org").unwrap(),
            &ex,
            &sets
        ));
        assert!(!is_allowed(
            &perm("pypi.org", Protocol::Http, None),
            &ex,
            &sets
        ));
        assert!(!is_allowed(
            &perm("a.cz", Protocol::Tcp, Some(22)),
            &ex,
            &sets
        ));
    }

    #[test]
    fn blocked_list_counts_limits_and_forgets() {
        let mut list = BlockedList::default();
        let https = Some(Protocol::Https);
        list.record("a.cz", 443, https, Reason::NotAllowed, 10);
        list.record("b.cz", 443, https, Reason::NotAllowed, 20);
        list.record("a.cz", 443, https, Reason::NotAllowed, 30);
        list.record(
            "a.cz",
            22,
            Some(Protocol::Ssh),
            Reason::ProtocolNotAllowed,
            31,
        );
        let a = list
            .iter()
            .find(|b| b.domain == "a.cz" && b.port == 443)
            .unwrap();
        assert_eq!((a.count, a.last_at), (2, 30));
        assert_eq!(list.iter().count(), 3);
        assert_eq!(list.since(25).count(), 2);
        list.forget_allowed(&[Permission::https("a.cz").unwrap()], &[]);
        assert_eq!(list.iter().count(), 2);
        for i in 0..300 {
            list.record(&format!("d{i}.cz"), 443, None, Reason::NotAllowed, 100 + i);
        }
        assert_eq!(list.iter().count(), BLOCKED_LIMIT);
        assert_eq!(list.iter().last().unwrap().domain, "d299.cz");
        let text = serde_yaml_ng::to_string(&list).unwrap();
        assert!(text.contains("protocol: unknown"));
        assert_eq!(serde_yaml_ng::from_str::<BlockedList>(&text).unwrap(), list);
    }
}
