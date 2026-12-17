//! Files of a saved version, read from git without touching the project
//! folder (spec features/remote/files.md §Srovnání složky, `version`). Git
//! runs in Linux, so files come in batches: starting a command takes about a
//! second and its output is limited.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

use ring::digest;

/// Less than [`crate::linux::STREAM_LIMIT`].
const BATCH_BYTES: u64 = 8_000_000;
/// Keeps the command line short.
const BATCH_FILES: usize = 500;

pub type Running<'a> = Pin<Box<dyn Future<Output = Result<Vec<u8>, String>> + Send + 'a>>;

/// Runs a line of Bash in the project folder and returns its whole standard
/// output; a failed command or a shortened output is an error.
pub trait Shell: Send + Sync {
    fn output(&self, line: String) -> Running<'_>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blob {
    id: String,
    pub size: u64,
}

impl Blob {
    /// Whether `bytes` are the content of this file.
    pub fn is(&self, bytes: &[u8]) -> bool {
        let algorithm = if self.id.len() == 64 {
            &digest::SHA256
        } else {
            &digest::SHA1_FOR_LEGACY_USE_ONLY
        };
        let mut hash = digest::Context::new(algorithm);
        hash.update(format!("blob {}\0", bytes.len()).as_bytes());
        hash.update(bytes);
        let hex: String = hash
            .finish()
            .as_ref()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        hex == self.id
    }
}

pub struct VersionFiles<'a> {
    shell: &'a dyn Shell,
    pub version: String,
    pub files: BTreeMap<String, Blob>,
}

impl<'a> VersionFiles<'a> {
    /// Lists the files of `version` (`v<N>`). Links and submodules are left
    /// out, as they are from a folder.
    pub async fn load(shell: &'a dyn Shell, version: &str) -> Result<Self, String> {
        let number = version.strip_prefix('v').unwrap_or_default();
        if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("version must be v<N>, not \"{version}\""));
        }
        let listed = shell
            .output(format!("git ls-tree -r -z -l refs/tags/{version}"))
            .await
            .map_err(|e| format!("cannot read version {version}: {e}"))?;
        Ok(Self {
            shell,
            version: version.to_owned(),
            files: parse(&listed)?,
        })
    }

    /// Splits `paths` into groups for [`VersionFiles::read`].
    pub fn batches(&self, paths: &[String]) -> Vec<Vec<String>> {
        let mut out: Vec<Vec<String>> = Vec::new();
        let mut bytes = 0;
        for path in paths {
            let size = self.files.get(path).map_or(0, |b| b.size);
            match out.last_mut() {
                Some(last) if last.len() < BATCH_FILES && bytes + size <= BATCH_BYTES => {
                    last.push(path.clone());
                    bytes += size;
                }
                _ => {
                    out.push(vec![path.clone()]);
                    bytes = size;
                }
            }
        }
        out
    }

    /// Contents of one of the [`VersionFiles::batches`], in its order.
    pub async fn read(&self, batch: &[String]) -> Result<Vec<Vec<u8>>, String> {
        let blobs = batch
            .iter()
            .map(|p| {
                self.files
                    .get(p)
                    .ok_or_else(|| format!("{p}: no such file"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let total: u64 = blobs.iter().map(|b| b.size).sum();
        let mut bytes = Vec::new();
        if let [one] = blobs.as_slice()
            && one.size > BATCH_BYTES
        {
            while (bytes.len() as u64) < one.size {
                let line = format!(
                    "git cat-file blob {} | tail -c +{} | head -c {BATCH_BYTES}",
                    one.id,
                    bytes.len() + 1
                );
                let piece = self.shell.output(line).await?;
                if piece.is_empty() {
                    break;
                }
                bytes.extend(piece);
            }
        } else if total > 0 {
            let ids: Vec<&str> = blobs.iter().map(|b| b.id.as_str()).collect();
            let line = format!(
                "for id in {}; do git cat-file blob \"$id\" || exit 1; done",
                ids.join(" ")
            );
            bytes = self.shell.output(line).await?;
        }
        let mut rest = bytes.as_slice();
        let mut out = Vec::with_capacity(blobs.len());
        for (path, blob) in batch.iter().zip(blobs) {
            let content = usize::try_from(blob.size)
                .ok()
                .and_then(|size| rest.split_at_checked(size))
                .filter(|(content, _)| blob.is(content));
            let Some((content, after)) = content else {
                return Err(format!("{path}: git returned a different content"));
            };
            out.push(content.to_vec());
            rest = after;
        }
        Ok(out)
    }
}

/// Entries of `git ls-tree -r -z -l`: `<mode> <type> <id> <size>\t<path>`.
fn parse(listed: &[u8]) -> Result<BTreeMap<String, Blob>, String> {
    let mut files = BTreeMap::new();
    for entry in listed.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let entry = std::str::from_utf8(entry)
            .map_err(|_| "the version has a file name that is not UTF-8".to_owned())?;
        let unexpected = || format!("unexpected answer of git: {entry}");
        let (about, path) = entry.split_once('\t').ok_or_else(unexpected)?;
        let about: Vec<&str> = about.split_whitespace().collect();
        let [mode, kind, id, size] = about.as_slice() else {
            return Err(unexpected());
        };
        if *kind != "blob" || *mode == "120000" {
            continue;
        }
        // Git lets a crafted tree contain such names; the path goes to a server.
        if path.contains('\\') || path.split('/').any(|p| matches!(p, "" | "." | "..")) {
            return Err(format!("the version has an unsafe path \"{path}\""));
        }
        let blob = Blob {
            id: (*id).to_owned(),
            size: size.parse().map_err(|_| unexpected())?,
        };
        files.insert(path.to_owned(), blob);
    }
    Ok(files)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// Bash on this computer.
    pub struct Local(pub PathBuf);

    impl Shell for Local {
        fn output(&self, line: String) -> Running<'_> {
            Box::pin(async move {
                let out = Command::new("bash")
                    .args(["-c", &line])
                    .current_dir(&self.0)
                    .output()
                    .map_err(|e| e.to_string())?;
                if out.status.success() {
                    Ok(out.stdout)
                } else {
                    Err(String::from_utf8_lossy(&out.stderr).into_owned())
                }
            })
        }
    }

    pub fn git(dir: &Path, args: &[&str]) {
        let status = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@t.invalid"])
            .args(args)
            .current_dir(dir)
            .status()
            .unwrap();
        assert!(status.success(), "{args:?}");
    }

    pub fn block<T>(f: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(f)
    }

    #[test]
    fn crafted_path_is_refused() {
        let id = "a".repeat(40);
        for bad in ["../x", "a/../../x", "a\\..\\x", "/x"] {
            let listed = format!("100644 blob {id}       3\t{bad}\0");
            assert!(parse(listed.as_bytes()).is_err(), "{bad}");
        }
        let link = format!("120000 blob {id}       3\tlink\0");
        assert!(parse(link.as_bytes()).unwrap().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn contents_are_whole_bytes_of_the_version() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        let big: Vec<u8> = (0..BATCH_BYTES + 5).map(|i| (i * 7 % 251) as u8).collect();
        let binary = b"\xff\x00\r\n\xfe";
        std::fs::create_dir(path.join("größe")).unwrap();
        std::fs::write(path.join("big.bin"), &big).unwrap();
        std::fs::write(path.join("empty"), "").unwrap();
        std::fs::write(path.join("größe/b in"), binary).unwrap();
        git(path, &["init", "-q", "-b", "main"]);
        git(path, &["add", "-A"]);
        git(path, &["commit", "-q", "-m", "1"]);
        git(path, &["tag", "-a", "v1", "-m", "1"]);
        // The folder is already elsewhere and must stay so.
        std::fs::write(path.join("größe/b in"), "newer").unwrap();
        let shell = Local(path.to_owned());
        let version = block(VersionFiles::load(&shell, "v1")).unwrap();
        let names: Vec<String> = version.files.keys().cloned().collect();
        assert_eq!(names, ["big.bin", "empty", "größe/b in"]);
        let batches = version.batches(&names);
        assert_eq!(batches.len(), 2, "the big file is read alone");
        let read: Vec<Vec<u8>> = batches
            .iter()
            .flat_map(|b| block(version.read(b)).unwrap())
            .collect();
        assert!(read[0] == big);
        assert_eq!(read[1], b"");
        assert_eq!(read[2], binary);
        assert_eq!(std::fs::read(path.join("größe/b in")).unwrap(), b"newer");
        for bad in ["v2", "main", "v1; touch x", "v"] {
            assert!(block(VersionFiles::load(&shell, bad)).is_err(), "{bad}");
        }
        assert!(!path.join("x").exists());
    }
}
