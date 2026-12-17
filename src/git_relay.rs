//! The core's check of every push to the backup on GitHub (spec
//! features/github/backup.md §Cesta k GitHubu, `github/R4`, `github/R7`).
//!
//! A `git-receive-pack` request starts with pkt-lines `<old> <new> <ref>`
//! (the first with capabilities after NUL), a flush, then the pack. The core
//! reads the commands outside Linux and refuses the whole push when one of
//! them deletes a ref, changes an existing tag or touches anything other than
//! branches and tags. Branches are never moved on GitHub by the pack itself:
//! they go under temporary refs and are moved by the API without force.

/// The zero object id of SHA-1 repositories.
pub const ZERO: &str = "0000000000000000000000000000000000000000";
/// Prefix of the temporary refs on GitHub.
pub const INCOMING: &str = "refs/boxmybot/incoming";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub old: String,
    pub new: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub commands: Vec<Command>,
    pub capabilities: Vec<String>,
    /// Where the pack starts in the request body.
    pub pack_at: usize,
}

/// One pkt-line: `Some(payload)`, or `None` for a flush; and the next offset.
pub fn read_pkt(buf: &[u8], at: usize) -> Result<(Option<&[u8]>, usize), String> {
    let head = buf.get(at..at + 4).ok_or("truncated pkt-line")?;
    let head = std::str::from_utf8(head).map_err(|_| "bad pkt-line length")?;
    let len = usize::from_str_radix(head, 16).map_err(|_| "bad pkt-line length")?;
    match len {
        0 => Ok((None, at + 4)),
        1..=3 => Err(format!("unexpected pkt-line {head}")),
        _ => {
            let payload = buf.get(at + 4..at + len).ok_or("truncated pkt-line")?;
            Ok((Some(payload), at + len))
        }
    }
}

pub fn pkt(payload: &[u8]) -> Vec<u8> {
    let mut out = format!("{:04x}", payload.len() + 4).into_bytes();
    out.extend_from_slice(payload);
    out
}

pub const FLUSH: &[u8] = b"0000";

fn is_oid(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

/// Reads the commands of a receive-pack request.
pub fn parse_request(body: &[u8]) -> Result<Request, String> {
    let mut at = 0;
    let mut commands = Vec::new();
    let mut capabilities = Vec::new();
    loop {
        let (line, next) = read_pkt(body, at)?;
        at = next;
        let Some(line) = line else { break };
        let line = std::str::from_utf8(line).map_err(|_| "command is not text")?;
        let line = line.strip_suffix('\n').unwrap_or(line);
        let (command, caps) = match line.split_once('\0') {
            Some((command, caps)) => (command, Some(caps)),
            None => (line, None),
        };
        if let Some(caps) = caps {
            if !commands.is_empty() {
                return Err("capabilities after the first command".into());
            }
            capabilities = caps
                .split(' ')
                .filter(|c| !c.is_empty())
                .map(str::to_owned)
                .collect();
        }
        if command.starts_with("shallow ") || command.starts_with("push-cert") {
            return Err(format!("unsupported push: {command}"));
        }
        let mut parts = command.splitn(3, ' ');
        let (Some(old), Some(new), Some(name)) = (parts.next(), parts.next(), parts.next()) else {
            return Err(format!("bad command: {command}"));
        };
        if !is_oid(old) || !is_oid(new) || name.is_empty() {
            return Err(format!("bad command: {command}"));
        }
        commands.push(Command {
            old: old.into(),
            new: new.into(),
            name: name.into(),
        });
    }
    if commands.is_empty() {
        return Err("push without commands".into());
    }
    Ok(Request {
        commands,
        capabilities,
        pack_at: at,
    })
}

/// Why the core refuses a command (`github/R7`); `None` lets it through.
pub fn refusal(command: &Command) -> Option<&'static str> {
    let branch = command.name.starts_with("refs/heads/");
    let tag = command.name.starts_with("refs/tags/");
    if !branch && !tag {
        return Some("only branches and tags can be sent");
    }
    if command.name.contains("..") || command.name.ends_with('/') {
        return Some("invalid ref name");
    }
    if command.new == ZERO {
        return Some(if branch {
            "deleting a branch is not allowed"
        } else {
            "deleting a tag is not allowed"
        });
    }
    if tag && command.old != ZERO {
        return Some("changing a tag is not allowed");
    }
    None
}

/// Every refused command with its reason; empty means the push may go on.
pub fn refusals(request: &Request) -> Vec<(String, &'static str)> {
    request
        .commands
        .iter()
        .filter_map(|c| refusal(c).map(|r| (c.name.clone(), r)))
        .collect()
}

/// The ref a command goes to on GitHub: branches under a temporary name.
pub fn github_ref(command: &Command, id: &str) -> String {
    match command.name.strip_prefix("refs/heads/") {
        Some(branch) => format!("{INCOMING}/{id}/heads/{branch}"),
        None => command.name.clone(),
    }
}

/// The request for GitHub: the same pack, branches renamed, only the
/// capabilities the relay understands.
pub fn rewrite(body: &[u8], request: &Request, id: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, command) in request.commands.iter().enumerate() {
        // GitHub sees a new temporary ref for every branch.
        let old = if command.name.starts_with("refs/heads/") {
            ZERO
        } else {
            command.old.as_str()
        };
        let mut line = format!("{old} {} {}", command.new, github_ref(command, id));
        if i == 0 {
            line.push('\0');
            line.push_str("report-status");
            if request.capabilities.iter().any(|c| c == "ofs-delta") {
                line.push_str(" ofs-delta");
            }
            line.push_str(" agent=boxmybot");
        }
        line.push('\n');
        out.extend(pkt(line.as_bytes()));
    }
    out.extend_from_slice(FLUSH);
    out.extend_from_slice(&body[request.pack_at..]);
    out
}

/// Result of one ref in a report-status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefStatus {
    pub name: String,
    pub error: Option<String>,
}

/// The report-status to the client (`github/R7`): `unpack ok`, then `ok` or
/// `ng <ref> <reason>` per ref.
pub fn report(unpack: Result<(), &str>, refs: &[RefStatus], sideband: bool) -> Vec<u8> {
    let mut inner = Vec::new();
    match unpack {
        Ok(()) => inner.extend(pkt(b"unpack ok\n")),
        Err(e) => inner.extend(pkt(format!("unpack {e}\n").as_bytes())),
    }
    for r in refs {
        let line = match &r.error {
            None => format!("ok {}\n", r.name),
            Some(e) => format!("ng {} {e}\n", r.name),
        };
        inner.extend(pkt(line.as_bytes()));
    }
    inner.extend_from_slice(FLUSH);
    if !sideband {
        return inner;
    }
    // Band 1 carries the report, in chunks that fit a pkt-line.
    let mut out = Vec::new();
    for chunk in inner.chunks(65_000) {
        let mut payload = vec![1u8];
        payload.extend_from_slice(chunk);
        out.extend(pkt(&payload));
    }
    out.extend_from_slice(FLUSH);
    out
}

/// The whole push refused, nothing sent to GitHub.
pub fn refused_report(request: &Request, reason_of: &[(String, &str)], sideband: bool) -> Vec<u8> {
    let refs: Vec<RefStatus> = request
        .commands
        .iter()
        .map(|c| {
            let reason = reason_of
                .iter()
                .find(|(name, _)| *name == c.name)
                .map(|(_, r)| *r)
                .unwrap_or("another ref of this push was refused");
            RefStatus {
                name: c.name.clone(),
                error: Some(format!("rejected by BoxMyBot: {reason}")),
            }
        })
        .collect();
    report(Ok(()), &refs, sideband)
}

/// Reads GitHub's report-status (without side-band) into ref results.
pub fn parse_report(body: &[u8]) -> Result<(Result<(), String>, Vec<RefStatus>), String> {
    let mut at = 0;
    let mut unpack = Err("no report".to_owned());
    let mut refs = Vec::new();
    while at < body.len() {
        let (line, next) = read_pkt(body, at)?;
        at = next;
        let Some(line) = line else { break };
        let line = String::from_utf8_lossy(line);
        let line = line.trim_end_matches('\n');
        if let Some(rest) = line.strip_prefix("unpack ") {
            unpack = if rest == "ok" {
                Ok(())
            } else {
                Err(rest.to_owned())
            };
        } else if let Some(name) = line.strip_prefix("ok ") {
            refs.push(RefStatus {
                name: name.to_owned(),
                error: None,
            });
        } else if let Some(rest) = line.strip_prefix("ng ") {
            let (name, reason) = rest.split_once(' ').unwrap_or((rest, "failed"));
            refs.push(RefStatus {
                name: name.to_owned(),
                error: Some(reason.to_owned()),
            });
        }
    }
    Ok((unpack, refs))
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "1111111111111111111111111111111111111111";
    const B: &str = "2222222222222222222222222222222222222222";

    fn body(lines: &[String]) -> Vec<u8> {
        let mut out = Vec::new();
        for line in lines {
            out.extend(pkt(line.as_bytes()));
        }
        out.extend_from_slice(FLUSH);
        out.extend_from_slice(b"PACKdata");
        out
    }

    fn request(lines: &[(&str, &str, &str)]) -> Request {
        let lines: Vec<String> = lines
            .iter()
            .enumerate()
            .map(|(i, (o, n, r))| {
                if i == 0 {
                    format!("{o} {n} {r}\0report-status side-band-64k ofs-delta\n")
                } else {
                    format!("{o} {n} {r}\n")
                }
            })
            .collect();
        parse_request(&body(&lines)).unwrap()
    }

    #[test]
    fn commands_and_pack_are_found() {
        let r = request(&[(A, B, "refs/heads/main"), (ZERO, A, "refs/tags/v1")]);
        assert_eq!(r.commands.len(), 2);
        assert_eq!(r.commands[1].name, "refs/tags/v1");
        assert!(r.capabilities.contains(&"side-band-64k".to_owned()));
        let raw = body(&[format!("{A} {B} refs/heads/main\0report-status\n")]);
        let r = parse_request(&raw).unwrap();
        assert_eq!(&raw[r.pack_at..], b"PACKdata");
    }

    #[test]
    fn ordinary_push_of_a_branch_and_a_new_tag_passes() {
        let r = request(&[
            (A, B, "refs/heads/main"),
            (ZERO, B, "refs/heads/change/x"),
            (ZERO, A, "refs/tags/v2"),
        ]);
        assert!(refusals(&r).is_empty());
    }

    #[test]
    fn deleting_and_changing_tags_and_other_refs_are_refused() {
        for (old, new, name, reason) in [
            (
                A,
                ZERO,
                "refs/heads/main",
                "deleting a branch is not allowed",
            ),
            (A, ZERO, "refs/tags/v1", "deleting a tag is not allowed"),
            (A, B, "refs/tags/v1", "changing a tag is not allowed"),
            (
                ZERO,
                A,
                "refs/notes/commits",
                "only branches and tags can be sent",
            ),
            (
                ZERO,
                A,
                "refs/boxmybot/incoming/x/heads/main",
                "only branches and tags can be sent",
            ),
            (ZERO, A, "HEAD", "only branches and tags can be sent"),
        ] {
            let r = request(&[(A, B, "refs/heads/ok"), (old, new, name)]);
            assert_eq!(refusals(&r), vec![(name.to_owned(), reason)], "{name}");
            // The whole push is refused: every ref gets ng.
            let report =
                String::from_utf8_lossy(&refused_report(&r, &refusals(&r), false)).to_string();
            assert!(
                report.contains(&format!("ng {name} rejected by BoxMyBot: {reason}")),
                "{report}"
            );
            assert!(
                report.contains("ng refs/heads/ok rejected by BoxMyBot"),
                "{report}"
            );
            assert!(!report.contains("ok refs/"), "{report}");
        }
    }

    #[test]
    fn force_push_cannot_hide_in_the_old_value() {
        // A forced update looks like any update; the branch goes to a
        // temporary ref and the API refuses a non-fast-forward later.
        let raw = body(&[format!("{A} {B} refs/heads/main\0report-status\n")]);
        let r = parse_request(&raw).unwrap();
        let out = rewrite(&raw, &r, "abc");
        let sent = parse_request(&out).unwrap();
        assert_eq!(
            sent.commands[0].name,
            "refs/boxmybot/incoming/abc/heads/main"
        );
        assert_eq!(sent.commands[0].old, ZERO);
        assert_eq!(sent.commands[0].new, B);
    }

    #[test]
    fn rewritten_request_keeps_the_pack_and_tags() {
        let raw = body(&[
            format!("{A} {B} refs/heads/main\0report-status side-band-64k ofs-delta\n"),
            format!("{ZERO} {A} refs/tags/v1\n"),
        ]);
        let r = parse_request(&raw).unwrap();
        let out = rewrite(&raw, &r, "id1");
        let sent = parse_request(&out).unwrap();
        assert_eq!(sent.commands[1].name, "refs/tags/v1");
        assert_eq!(
            sent.capabilities,
            vec!["report-status", "ofs-delta", "agent=boxmybot"]
        );
        assert!(out.ends_with(b"PACKdata"));
    }

    #[test]
    fn malformed_requests_are_errors() {
        assert!(parse_request(b"").is_err());
        assert!(parse_request(FLUSH).is_err());
        assert!(parse_request(&body(&["x y z\n".to_owned()])).is_err());
        assert!(parse_request(&body(&[format!("shallow {A}\n")])).is_err());
        assert!(read_pkt(b"0002", 0).is_err());
        assert!(read_pkt(b"00ff", 0).is_err());
    }

    #[test]
    fn report_round_trips_and_uses_side_band() {
        let refs = [
            RefStatus {
                name: "refs/heads/main".into(),
                error: None,
            },
            RefStatus {
                name: "refs/tags/v1".into(),
                error: Some("rejected by BoxMyBot: x".into()),
            },
        ];
        let plain = report(Ok(()), &refs, false);
        let (unpack, parsed) = parse_report(&plain).unwrap();
        assert_eq!(unpack, Ok(()));
        assert_eq!(parsed, refs);
        let banded = report(Ok(()), &refs, true);
        let (first, _) = read_pkt(&banded, 0).unwrap();
        assert_eq!(first.unwrap()[0], 1);
    }
}
