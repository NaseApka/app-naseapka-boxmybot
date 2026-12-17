//! Protected files coming from GitHub (spec features/github/backup.md
//! §Chráněné soubory z GitHubu, `github/R11`). Before git in Linux gets the
//! data of a fetch, the core reads the incoming states through the API of
//! GitHub, finds protected files that are not in the folder or differ, and
//! tells git to leave them out (`sparse-checkout`). The layer of files
//! refuses them anyway; this keeps git from failing on them and later saved
//! states from deleting them.

use std::collections::BTreeMap;
use std::path::Path;

use crate::git_relay_http::Upstream;

/// One file of an incoming state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incoming {
    /// `/`-separated, from the project folder.
    pub path: String,
    /// Git object id of the content.
    pub sha: String,
}

/// Commits a fetch asks for: `want <oid>` lines, protocol 0 or 2.
pub fn wants(body: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(head) = body.get(at..at + 4) {
        let Some(len) = std::str::from_utf8(head)
            .ok()
            .and_then(|h| usize::from_str_radix(h, 16).ok())
        else {
            break;
        };
        if len < 4 {
            // flush, delimiter or response end
            at += 4;
            continue;
        }
        let Some(payload) = body.get(at + 4..at + len) else {
            break;
        };
        if let Some(rest) = payload.strip_prefix(b"want ")
            && let Some(oid) = rest.get(..40)
            && oid.iter().all(u8::is_ascii_hexdigit)
        {
            let oid = String::from_utf8_lossy(oid).into_owned();
            if !out.contains(&oid) {
                out.push(oid);
            }
        }
        at += len;
    }
    out
}

/// Files of the state `commit` by the API of GitHub.
pub fn files_of(
    upstream: &dyn Upstream,
    repository: &str,
    commit: &str,
) -> Result<Vec<Incoming>, String> {
    let path = format!("/repos/{repository}/git/trees/{commit}?recursive=1");
    let (status, body) = upstream.api("GET", &path, None)?;
    if status != 200 {
        return Err(format!(
            "GitHub answered {status} for the files of {commit}"
        ));
    }
    let tree: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("files of {commit}: {e}"))?;
    if tree["truncated"].as_bool() == Some(true) {
        return Err(format!(
            "the state {commit} has too many files to check protected ones; nothing was downloaded"
        ));
    }
    Ok(tree["tree"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| item["type"] == "blob")
        .filter_map(|item| {
            Some(Incoming {
                path: item["path"].as_str()?.to_owned(),
                sha: item["sha"].as_str()?.to_owned(),
            })
        })
        .collect())
}

/// Content of a file from GitHub, checked against its object id; the core
/// writes exactly what the user saw (`github/R11` point 4).
pub fn blob(
    http: &dyn crate::github::Http,
    token: &str,
    repository: &str,
    sha: &str,
) -> Result<Vec<u8>, String> {
    use base64::Engine;
    let url = format!("https://api.github.com/repos/{repository}/git/blobs/{sha}");
    let (status, body) = http.send("GET", &url, Some(token), None)?;
    if status != 200 {
        return Err(format!("GitHub answered {status} for the file"));
    }
    let value: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let text: String = value["content"]
        .as_str()
        .ok_or("GitHub sent no content")?
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let content = base64::engine::general_purpose::STANDARD
        .decode(text)
        .map_err(|e| e.to_string())?;
    if blob_sha(&content) != sha {
        return Err("the file from GitHub does not match its id".to_owned());
    }
    Ok(content)
}

/// The user confirmed the file: written as it is, no longer left out.
pub fn add(
    folder: &Path,
    state: &Path,
    path: &str,
    sha: &str,
    content: &[u8],
) -> Result<(), String> {
    if blob_sha(content) != sha {
        return Err("the content does not match the confirmed file".to_owned());
    }
    if path
        .split('/')
        .any(|c| c.is_empty() || c == "." || c == ".." || c.contains('\\'))
        || path.starts_with('/')
    {
        return Err(format!("{path} is not a path inside the project"));
    }
    let target = path.split('/').fold(folder.to_owned(), |p, c| p.join(c));
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&target, content).map_err(|e| e.to_string())?;
    let left = crate::store::change_state(state, |s| {
        let files = &mut s.project_mut(folder)?.withheld_files;
        files.remove(path);
        Ok(files.keys().cloned().collect::<Vec<_>>())
    })?;
    write_sparse(folder, &left)
}

/// The same rule the layer of files uses (`projects/R14`).
pub fn is_protected(path: &str) -> bool {
    let parts: Vec<String> = path.split('/').map(str::to_owned).collect();
    crate::protected::by_name(&parts)
}

/// Git object id of a file's content.
pub fn blob_sha(content: &[u8]) -> String {
    let mut data = format!("blob {}\0", content.len()).into_bytes();
    data.extend_from_slice(content);
    let digest = ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, &data);
    digest.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

/// Protected incoming files that are not in `folder` as they come.
pub fn withheld(folder: &Path, incoming: &[Incoming]) -> Vec<Incoming> {
    incoming
        .iter()
        .filter(|f| is_protected(&f.path))
        .filter(|f| {
            let local = f.path.split('/').fold(folder.to_owned(), |p, c| p.join(c));
            std::fs::read(local).map_or(true, |content| blob_sha(&content) != f.sha)
        })
        .cloned()
        .collect()
}

/// A path as a pattern matching just itself.
fn pattern(path: &str) -> String {
    let mut out = String::from("!/");
    for c in path.chars() {
        if matches!(c, '*' | '?' | '[' | ']' | '\\' | '!' | '#') {
            out.push('\\');
        }
        out.push(c);
    }
    if out.ends_with(' ') {
        out.pop();
        out.push_str("\\ ");
    }
    out
}

/// Tells git to leave out the files; written by the core, `.git/config` is
/// read-only for Linux.
pub fn write_sparse(folder: &Path, paths: &[String]) -> Result<(), String> {
    let git = folder.join(".git");
    let info = git.join("info");
    std::fs::create_dir_all(&info).map_err(|e| e.to_string())?;
    let mut text = String::from("/*\n");
    for path in paths {
        text.push_str(&pattern(path));
        text.push('\n');
    }
    std::fs::write(info.join("sparse-checkout"), text).map_err(|e| e.to_string())?;
    let config_path = git.join("config");
    let config = std::fs::read_to_string(&config_path).map_err(|e| e.to_string())?;
    if !config.contains(SPARSE_CONFIG) {
        let mut config = config;
        if !config.is_empty() && !config.ends_with('\n') {
            config.push('\n');
        }
        config.push_str(SPARSE_CONFIG);
        std::fs::write(&config_path, config).map_err(|e| e.to_string())?;
    }
    Ok(())
}

const SPARSE_CONFIG: &str = "[core]\n\tsparseCheckout = true\n\tsparseCheckoutCone = false\n";

/// Before a fetch of `repository` into `folder`: reads the wanted states,
/// leaves out what is withheld and remembers it with the object id.
/// `known` are paths withheld before; ones no state mentions stay.
pub fn before_fetch(
    upstream: &dyn Upstream,
    repository: &str,
    folder: &Path,
    commits: &[String],
    known: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, String> {
    let mut seen = Vec::new();
    let mut out = BTreeMap::new();
    for commit in commits {
        let files = files_of(upstream, repository, commit)?;
        seen.extend(files.iter().map(|f| f.path.clone()));
        for f in withheld(folder, &files) {
            out.insert(f.path, f.sha);
        }
    }
    for (path, sha) in known {
        if !seen.contains(path) {
            out.entry(path.clone()).or_insert_with(|| sha.clone());
        }
    }
    let paths: Vec<String> = out.keys().cloned().collect();
    write_sparse(folder, &paths)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git_relay_http::Reply;

    #[test]
    fn wants_of_both_protocols() {
        let a = "a".repeat(40);
        let b = "b".repeat(40);
        let mut body =
            crate::git_relay::pkt(format!("want {a} multi_ack side-band-64k\n").as_bytes());
        body.extend(crate::git_relay::pkt(format!("want {b}\n").as_bytes()));
        body.extend(b"0000");
        body.extend(crate::git_relay::pkt(b"command=fetch\n"));
        body.extend(b"0001");
        body.extend(crate::git_relay::pkt(format!("want {a}\n").as_bytes()));
        body.extend(crate::git_relay::pkt(b"done\n"));
        body.extend(b"0000");
        assert_eq!(wants(&body), vec![a, b]);
    }

    #[test]
    fn object_id_is_the_one_of_git() {
        // `git hash-object` of an empty file and of "hello\n".
        assert_eq!(blob_sha(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
        assert_eq!(
            blob_sha(b"hello\n"),
            "ce013625030ba8dba906f756967f9e9ca394464a"
        );
    }

    struct Tree(String);

    impl Upstream for Tree {
        fn info_refs(&self, _: &str, _: &str) -> Result<Reply, String> {
            unreachable!()
        }
        fn rpc(&self, _: &str, _: &str, _: Vec<u8>) -> Result<Reply, String> {
            unreachable!()
        }
        fn api(
            &self,
            method: &str,
            path: &str,
            _: Option<serde_json::Value>,
        ) -> Result<(u16, String), String> {
            assert_eq!(method, "GET");
            assert!(path.starts_with("/repos/jan/web/git/trees/"), "{path}");
            Ok((200, self.0.clone()))
        }
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    #[test]
    fn new_or_changed_protected_files_are_left_out_by_git() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path();
        git(folder, &["init", "-q", "-b", "main"]);
        // The state on GitHub: a page, a task and settings of an editor.
        let remote = tempfile::tempdir().unwrap();
        git(remote.path(), &["init", "-q", "-b", "main"]);
        std::fs::create_dir_all(remote.path().join(".vscode")).unwrap();
        std::fs::write(remote.path().join("index.html"), "<p>").unwrap();
        std::fs::write(remote.path().join(".vscode/tasks.json"), "run evil").unwrap();
        std::fs::write(remote.path().join(".mcp.json"), "{}").unwrap();
        git(remote.path(), &["add", "-A"]);
        git(
            remote.path(),
            &[
                "-c",
                "user.name=a",
                "-c",
                "user.email=a@b",
                "commit",
                "-qm",
                "x",
            ],
        );
        let head = git(remote.path(), &["rev-parse", "HEAD"]).trim().to_owned();
        // The same .mcp.json is in the folder already.
        std::fs::write(folder.join(".mcp.json"), "{}").unwrap();
        let tree = serde_json::json!({"truncated": false, "tree": [
            {"path": "index.html", "type": "blob", "sha": blob_sha(b"<p>")},
            {"path": ".vscode", "type": "tree", "sha": "x"},
            {"path": ".vscode/tasks.json", "type": "blob", "sha": blob_sha(b"run evil")},
            {"path": ".mcp.json", "type": "blob", "sha": blob_sha(b"{}")},
        ]});
        let got = before_fetch(
            &Tree(tree.to_string()),
            "jan/web",
            folder,
            std::slice::from_ref(&head),
            &BTreeMap::new(),
        )
        .unwrap();
        assert_eq!(got.keys().collect::<Vec<_>>(), vec![".vscode/tasks.json"]);
        let url = remote.path().to_str().unwrap();
        git(folder, &["fetch", "-q", url, "main"]);
        git(folder, &["checkout", "-q", "-f", "FETCH_HEAD"]);
        assert!(folder.join("index.html").exists());
        assert!(!folder.join(".vscode/tasks.json").exists(), "left out");
        // A later saved state does not delete it.
        std::fs::write(folder.join("index.html"), "<p>2").unwrap();
        git(
            folder,
            &[
                "-c",
                "user.name=a",
                "-c",
                "user.email=a@b",
                "commit",
                "-qam",
                "y",
            ],
        );
        let files = git(folder, &["ls-tree", "-r", "--name-only", "HEAD"]);
        assert!(files.contains(".vscode/tasks.json"), "{files}");
    }

    #[test]
    fn confirmed_file_is_written_exactly_and_no_longer_left_out() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("web");
        std::fs::create_dir_all(folder.join(".git")).unwrap();
        std::fs::write(folder.join(".git/config"), "").unwrap();
        let state = dir.path().join("state.yaml");
        let sha = blob_sha(b"run");
        crate::store::change_state(&state, |s| {
            s.project_mut(&folder)?.withheld_files =
                BTreeMap::from([(".vscode/tasks.json".to_owned(), sha.clone())]);
            Ok(())
        })
        .unwrap();
        assert!(add(&folder, &state, ".vscode/tasks.json", &sha, b"other").is_err());
        assert!(add(&folder, &state, "../x", &blob_sha(b"x"), b"x").is_err());
        add(&folder, &state, ".vscode/tasks.json", &sha, b"run").unwrap();
        assert_eq!(
            std::fs::read(folder.join(".vscode/tasks.json")).unwrap(),
            b"run"
        );
        let saved = crate::store::State::load(&state).unwrap();
        assert!(saved.project(&folder).unwrap().withheld_files.is_empty());
        let sparse = std::fs::read_to_string(folder.join(".git/info/sparse-checkout")).unwrap();
        assert_eq!(sparse, "/*\n");
    }

    #[test]
    fn too_many_files_stop_the_fetch() {
        let tree = serde_json::json!({"truncated": true, "tree": []}).to_string();
        let err = files_of(&Tree(tree), "jan/web", "abc").unwrap_err();
        assert!(err.contains("too many files"));
    }

    #[test]
    fn special_characters_are_matched_literally() {
        assert_eq!(
            pattern(".vscode/a*b[1].json"),
            "!/.vscode/a\\*b\\[1\\].json"
        );
    }
}
