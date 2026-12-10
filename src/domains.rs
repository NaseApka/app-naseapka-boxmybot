//! Allowed domains (spec features/network/domains.md, entities.md
//! §DomainException): pattern syntax, the default list and the decision.

use std::collections::VecDeque;
use std::fmt;

use serde::{Deserialize, Serialize};

/// Domains every project may reach. Only Alpine packages, PyPI and Python
/// builds; GitHub must never appear here (`network/R4`).
pub const DEFAULT_DOMAINS: [&str; 4] = [
    "dl-cdn.alpinelinux.org",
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

/// Whether a project with the given exceptions may reach `host`.
pub fn is_allowed(host: &str, exceptions: &[DomainPattern]) -> bool {
    DEFAULT_DOMAINS.contains(&host) || exceptions.iter().any(|p| p.matches(host))
}

/// Adds an exception; returns `false` when it was already there.
pub fn add_exception(exceptions: &mut Vec<DomainPattern>, pattern: DomainPattern) -> bool {
    if exceptions.contains(&pattern) {
        return false;
    }
    exceptions.push(pattern);
    true
}

/// A domain the project was refused (`network/R10`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockedDomain {
    pub domain: String,
    /// Unix time in seconds.
    pub last_at: u64,
    pub count: u64,
}

/// Blocked domains of one project, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlockedList(VecDeque<BlockedDomain>);

impl BlockedList {
    pub fn record(&mut self, domain: &str, now: u64) {
        let count = match self.0.iter().position(|b| b.domain == domain) {
            Some(i) => self.0.remove(i).map_or(0, |b| b.count),
            None => 0,
        };
        self.0.push_back(BlockedDomain {
            domain: domain.to_owned(),
            last_at: now,
            count: count + 1,
        });
        while self.0.len() > BLOCKED_LIMIT {
            self.0.pop_front();
        }
    }

    /// Drops every entry the project may reach now.
    pub fn forget_allowed(&mut self, exceptions: &[DomainPattern]) {
        self.0.retain(|b| !is_allowed(&b.domain, exceptions));
    }

    /// Entries blocked at `since` or later (`network/R8` uses 24 hours).
    pub fn since(&self, since: u64) -> impl Iterator<Item = &BlockedDomain> {
        self.0.iter().filter(move |b| b.last_at >= since)
    }

    pub fn iter(&self) -> impl Iterator<Item = &BlockedDomain> {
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

    #[test]
    fn default_list_has_no_upload_services() {
        for host in ["github.com", "registry.npmjs.org", "codeload.github.com"] {
            assert!(!is_allowed(host, &[]));
        }
        assert!(is_allowed("pypi.org", &[]));
    }

    #[test]
    fn duplicates_are_not_added() {
        let mut list = vec![p("a.cz")];
        assert!(!add_exception(&mut list, p("A.cz")));
        assert!(add_exception(&mut list, p("*.a.cz")));
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn blocked_list_counts_limits_and_forgets() {
        let mut list = BlockedList::default();
        list.record("a.cz", 10);
        list.record("b.cz", 20);
        list.record("a.cz", 30);
        let a = list.iter().find(|b| b.domain == "a.cz").unwrap();
        assert_eq!((a.count, a.last_at), (2, 30));
        assert_eq!(list.iter().count(), 2);
        assert_eq!(list.since(25).count(), 1);
        list.forget_allowed(&[p("a.cz")]);
        assert_eq!(list.iter().count(), 1);
        for i in 0..300 {
            list.record(&format!("d{i}.cz"), 100 + i);
        }
        assert_eq!(list.iter().count(), BLOCKED_LIMIT);
        assert_eq!(list.iter().last().unwrap().domain, "d299.cz");
    }
}
