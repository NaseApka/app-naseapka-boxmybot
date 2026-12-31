//! Results of the MCP file tools over [`ProjectFs`] (spec
//! features/mcp/interface.md §Nástroje). Messages are for the agent.

use std::fmt;

use globset::{GlobBuilder, GlobMatcher};
use regex::RegexBuilder;

use crate::output::ANSWER_LIMIT;
use crate::project_fs::{FsError, Kind, ProjectFs};

/// Largest image returned by `read_file`.
pub const IMAGE_LIMIT: u64 = 5 * 1024 * 1024;

#[derive(Debug)]
pub enum ToolError {
    Fs(FsError),
    /// `old_text` is not in the file exactly once.
    NotUnique(usize),
    NotText,
    BadArgument(String),
}

impl fmt::Display for ToolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fs(e) => write!(f, "{e}"),
            Self::NotUnique(0) => write!(
                f,
                "old_text was not found, the file is unchanged; read the file and copy the exact text"
            ),
            Self::NotUnique(n) => write!(
                f,
                "old_text occurs {n} times, the file is unchanged; include more surrounding text"
            ),
            Self::NotText => write!(f, "the file is not UTF-8 text"),
            Self::BadArgument(what) => write!(f, "{what}"),
        }
    }
}

impl std::error::Error for ToolError {}

impl From<FsError> for ToolError {
    fn from(e: FsError) -> Self {
        Self::Fs(e)
    }
}

type Result<T> = std::result::Result<T, ToolError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lines {
    All,
    /// 1-based, inclusive; without the end up to the last line.
    Range(usize, Option<usize>),
    Tail(usize),
}

#[derive(Debug, PartialEq, Eq)]
pub enum FileContent {
    Text(TextPart),
    Image {
        mime: &'static str,
        bytes: Vec<u8>,
    },
    /// Only the type and size of other files are reported.
    Binary {
        kind: &'static str,
        size: u64,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct TextPart {
    pub text: String,
    /// 1-based number of the first returned line.
    pub first_line: usize,
    pub total_lines: usize,
    pub truncation: Option<Truncation>,
}

/// Why an answer is not complete and how to get the rest.
#[derive(Debug, PartialEq, Eq)]
pub struct Truncation {
    pub total_chars: usize,
    pub how_to_continue: String,
}

pub fn read_file(fs: &ProjectFs, path: &str, lines: Lines) -> Result<FileContent> {
    content(fs.read(path)?, lines)
}

/// What `read_file` returns for a file with these bytes.
pub fn content(bytes: Vec<u8>, lines: Lines) -> Result<FileContent> {
    let size = bytes.len() as u64;
    let image = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(("image/png", "PNG image"))
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some(("image/jpeg", "JPEG image"))
    } else {
        None
    };
    if let Some((mime, kind)) = image {
        return Ok(if size <= IMAGE_LIMIT {
            FileContent::Image { mime, bytes }
        } else {
            FileContent::Binary { kind, size }
        });
    }
    let Some(text) = as_text(bytes) else {
        return Ok(FileContent::Binary {
            kind: "binary file",
            size,
        });
    };
    select_lines(&text, lines).map(FileContent::Text)
}

fn as_text(bytes: Vec<u8>) -> Option<String> {
    String::from_utf8(bytes).ok().filter(|t| !t.contains('\0'))
}

fn select_lines(text: &str, lines: Lines) -> Result<TextPart> {
    let all: Vec<&str> = text.split_inclusive('\n').collect();
    let total = all.len();
    let (from, to) = match lines {
        Lines::All => (0, total),
        Lines::Range(0, _) => {
            return Err(ToolError::BadArgument("start_line starts at 1".into()));
        }
        Lines::Range(start, Some(end)) if end < start => {
            return Err(ToolError::BadArgument(
                "end_line must not be before start_line".into(),
            ));
        }
        Lines::Range(start, end) => ((start - 1).min(total), end.unwrap_or(total).min(total)),
        Lines::Tail(n) => (total.saturating_sub(n), total),
    };
    let selected = &all[from..to];
    let total_chars: usize = selected.iter().map(|l| l.chars().count()).sum();
    let mut part = TextPart {
        text: String::new(),
        first_line: from + 1,
        total_lines: total,
        truncation: None,
    };
    if total_chars <= ANSWER_LIMIT {
        part.text = selected.concat();
        return Ok(part);
    }
    let mut used = 0;
    let mut taken = 0;
    for line in selected {
        let chars = line.chars().count();
        if used + chars > ANSWER_LIMIT {
            break;
        }
        part.text.push_str(line);
        used += chars;
        taken += 1;
    }
    let next = from + taken + 1;
    let how_to_continue = if taken > 0 {
        format!("call read_file with start_line={next} and end_line={to}")
    } else {
        part.text = selected[0].chars().take(ANSWER_LIMIT).collect();
        format!(
            "line {next} is longer than one answer; read it in parts with run_command: \
             sed -n '{next}p' FILE | cut -c {}-{}",
            ANSWER_LIMIT + 1,
            2 * ANSWER_LIMIT
        )
    };
    part.truncation = Some(Truncation {
        total_chars,
        how_to_continue,
    });
    Ok(part)
}

/// Replaces the only occurrence of `old`; otherwise the file stays as it is.
pub fn edit_file(fs: &ProjectFs, path: &str, old: &str, new: &str) -> Result<()> {
    if old.is_empty() {
        return Err(ToolError::BadArgument("old_text must not be empty".into()));
    }
    fs.update(path, |bytes| {
        let text = as_text(bytes).ok_or(ToolError::NotText)?;
        // The agent writes \n; a file with Windows line ends keeps them.
        let crlf = text.contains("\r\n") && !text.replace("\r\n", "").contains('\n');
        let native = |s: &str| {
            if crlf {
                s.replace("\r\n", "\n").replace('\n', "\r\n")
            } else {
                s.to_owned()
            }
        };
        let (old, new) = (native(old), native(new));
        match occurrences(&text, &old) {
            1 => Ok(text.replacen(&old, &new, 1).into_bytes()),
            n => Err(ToolError::NotUnique(n)),
        }
    })
}

/// Counts overlapping occurrences too: `aa` in `aaa` is ambiguous.
fn occurrences(text: &str, needle: &str) -> usize {
    let step = needle.chars().next().map_or(1, char::len_utf8);
    let mut count = 0;
    let mut at = 0;
    while let Some(i) = text[at..].find(needle) {
        count += 1;
        at += i + step;
    }
    count
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Listing {
    pub text: String,
    /// Number of all results, also of those that did not fit.
    pub total: usize,
    pub truncation: Option<Truncation>,
}

#[derive(Default)]
struct Collector {
    out: Listing,
    chars: usize,
    total_chars: usize,
    full: bool,
}

impl Collector {
    fn add(&mut self, line: &str) {
        let chars = line.chars().count() + 1;
        self.out.total += 1;
        self.total_chars += chars;
        self.full |= self.chars + chars > ANSWER_LIMIT;
        if !self.full {
            self.out.text.push_str(line);
            self.out.text.push('\n');
            self.chars += chars;
        }
    }

    fn finish(mut self, hint: &str) -> Listing {
        if self.full {
            self.out.truncation = Some(Truncation {
                total_chars: self.total_chars,
                how_to_continue: hint.to_owned(),
            });
        }
        self.out
    }
}

/// `type size time name` of everything in a folder, one per line.
pub fn list_directory(fs: &ProjectFs, path: &str) -> Result<Listing> {
    let mut found = Collector::default();
    for entry in fs.list(path)? {
        let kind = match entry.kind {
            Kind::File => "file",
            Kind::Dir => "dir",
            Kind::Link => "link",
        };
        let time = entry.modified.map_or_else(|| "-".to_owned(), timestamp);
        found.add(&format!("{kind}\t{}\t{time}\t{}", entry.size, entry.name));
    }
    Ok(found.finish("use find_files with a pattern"))
}

/// `2026-12-10T09:30:00Z`
pub(crate) fn timestamp(time: std::time::SystemTime) -> String {
    let seconds = match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_secs(),
        Err(_) => return "-".to_owned(),
    };
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    // Days to a date in the Gregorian calendar; the year starts in March.
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        rest / 60 % 60,
        rest % 60
    )
}

fn glob(pattern: &str) -> Result<GlobMatcher> {
    GlobBuilder::new(pattern)
        .literal_separator(true)
        .build()
        .map(|g| g.compile_matcher())
        .map_err(|e| ToolError::BadArgument(format!("invalid file pattern: {e}")))
}

/// Calls `visit` with every file under `path`: files of a folder by name,
/// then its subfolders. Links are not
/// followed: their target is either visited itself or outside.
fn walk(
    fs: &ProjectFs,
    path: &str,
    skip_git: bool,
    visit: &mut dyn FnMut(&str) -> Result<()>,
) -> Result<()> {
    let mut folders = vec![path.trim_end_matches('/').to_owned()];
    while let Some(folder) = folders.pop() {
        let mut deeper = Vec::new();
        for entry in fs.list(&folder)? {
            let full = if folder.is_empty() || folder == "." {
                entry.name.clone()
            } else {
                format!("{folder}/{}", entry.name)
            };
            match entry.kind {
                Kind::File => visit(&full)?,
                Kind::Dir if skip_git && entry.name.eq_ignore_ascii_case(".git") => {}
                Kind::Dir => deeper.push(full),
                Kind::Link => {}
            }
        }
        folders.extend(deeper.into_iter().rev());
    }
    Ok(())
}

/// Path of `file` inside the searched folder.
fn relative<'a>(file: &'a str, base: &str) -> &'a str {
    file.strip_prefix(base.trim_end_matches('/'))
        .map_or(file, |rest| rest.trim_start_matches('/'))
}

/// `file:line:text` of every matching line.
pub fn search_text(
    fs: &ProjectFs,
    pattern: &str,
    regex: bool,
    path: &str,
    file_glob: Option<&str>,
) -> Result<Listing> {
    let escaped = if regex {
        pattern.to_owned()
    } else {
        regex::escape(pattern)
    };
    let matcher = RegexBuilder::new(&escaped)
        .build()
        .map_err(|e| ToolError::BadArgument(format!("invalid regular expression: {e}")))?;
    let filter = file_glob.map(glob).transpose()?;
    let mut found = Collector::default();
    let mut search = |file: &str| {
        if filter
            .as_ref()
            .is_some_and(|g| !matches_file(g, file_glob, relative(file, path)))
        {
            return Ok(());
        }
        // An unreadable file (locked, cloud only) does not stop the search.
        let Some(text) = fs.read(file).ok().and_then(as_text) else {
            return Ok(());
        };
        for (i, line) in text.lines().enumerate() {
            if matcher.is_match(line) {
                let line: String = line.chars().take(500).collect();
                found.add(&format!("{file}:{}:{line}", i + 1));
            }
        }
        Ok(())
    };
    if path.is_empty() || fs.metadata(path, true)?.kind == Kind::Dir {
        walk(fs, path, true, &mut search)?;
    } else {
        search(path)?;
    }
    Ok(found.finish("narrow the search with path, glob or a more specific pattern"))
}

/// A pattern without a slash is matched against the file name, as in `rg -g`.
fn matches_file(glob: &GlobMatcher, pattern: Option<&str>, file: &str) -> bool {
    if pattern.is_some_and(|p| p.contains('/')) {
        glob.is_match(file)
    } else {
        glob.is_match(file.rsplit('/').next().unwrap_or(file))
    }
}

/// Paths matching a pattern such as `**/*.html`, relative to the project.
pub fn find_files(fs: &ProjectFs, pattern: &str, path: &str) -> Result<Listing> {
    let matcher = glob(pattern)?;
    let mut found = Collector::default();
    walk(fs, path, false, &mut |file| {
        if matcher.is_match(relative(file, path)) {
            found.add(file);
        }
        Ok(())
    })?;
    Ok(found.finish("narrow the search with path or a more specific pattern"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> (tempfile::TempDir, ProjectFs) {
        let dir = tempfile::tempdir().unwrap();
        let fs = ProjectFs::open(dir.path()).unwrap();
        (dir, fs)
    }

    fn text(fs: &ProjectFs, path: &str, lines: Lines) -> TextPart {
        match read_file(fs, path, lines).unwrap() {
            FileContent::Text(t) => t,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn time_is_a_date() {
        let at = |s| timestamp(std::time::UNIX_EPOCH + std::time::Duration::from_secs(s));
        assert_eq!(at(0), "1970-01-01T00:00:00Z");
        assert_eq!(at(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(at(1_796_860_799), "2026-12-09T23:59:59Z");
    }

    #[test]
    fn reads_range_and_tail() {
        let (_dir, fs) = project();
        fs.write("a.txt", b"1\n2\n3\n4").unwrap();
        let t = text(&fs, "a.txt", Lines::Range(2, Some(3)));
        assert_eq!(
            (t.text.as_str(), t.first_line, t.total_lines),
            ("2\n3\n", 2, 4)
        );
        assert_eq!(text(&fs, "a.txt", Lines::Range(4, None)).text, "4");
        assert_eq!(text(&fs, "a.txt", Lines::Range(9, None)).text, "");
        assert_eq!(text(&fs, "a.txt", Lines::Tail(2)).text, "3\n4");
        assert!(read_file(&fs, "a.txt", Lines::Range(3, Some(2))).is_err());
        assert!(read_file(&fs, "a.txt", Lines::Range(0, None)).is_err());
    }

    #[test]
    fn long_file_can_be_read_to_the_end_by_the_hint() {
        let (_dir, fs) = project();
        let content: String = (1..=30_000).map(|i| format!("{i}\n")).collect();
        fs.write("a.txt", content.as_bytes()).unwrap();
        let mut lines = Lines::All;
        let mut got = String::new();
        loop {
            let part = text(&fs, "a.txt", lines);
            assert!(part.text.chars().count() <= ANSWER_LIMIT);
            got.push_str(&part.text);
            let Some(t) = part.truncation else { break };
            let numbers: Vec<usize> = t
                .how_to_continue
                .split(|c: char| !c.is_ascii_digit())
                .filter_map(|n| n.parse().ok())
                .collect();
            lines = Lines::Range(numbers[0], Some(numbers[1]));
        }
        assert_eq!(got, content);
    }

    #[test]
    fn one_huge_line_is_cut_with_a_hint() {
        let (_dir, fs) = project();
        fs.write("a.js", "č".repeat(50_000).as_bytes()).unwrap();
        let part = text(&fs, "a.js", Lines::All);
        assert_eq!(part.text.chars().count(), ANSWER_LIMIT);
        assert!(
            part.truncation
                .unwrap()
                .how_to_continue
                .contains("run_command")
        );
    }

    #[test]
    fn images_and_binaries() {
        let (_dir, fs) = project();
        fs.write("a.png", b"\x89PNG\r\n\x1a\nrest").unwrap();
        fs.write("b.bin", b"a\0b").unwrap();
        let mut big = b"\x89PNG\r\n\x1a\n".to_vec();
        big.resize(IMAGE_LIMIT as usize + 1, 0);
        fs.write("big.png", &big).unwrap();
        assert!(matches!(
            read_file(&fs, "a.png", Lines::All).unwrap(),
            FileContent::Image {
                mime: "image/png",
                ..
            }
        ));
        assert!(matches!(
            read_file(&fs, "b.bin", Lines::All).unwrap(),
            FileContent::Binary { size: 3, .. }
        ));
        assert!(matches!(
            read_file(&fs, "big.png", Lines::All).unwrap(),
            FileContent::Binary { .. }
        ));
    }

    #[test]
    fn edit_requires_exactly_one_occurrence() {
        let (_dir, fs) = project();
        fs.write("a.txt", b"aaa\r\nb\r\n").unwrap();
        for (old, count) in [("aa", 2), ("x", 0)] {
            let err = edit_file(&fs, "a.txt", old, "y").unwrap_err();
            assert!(matches!(err, ToolError::NotUnique(n) if n == count));
            assert_eq!(fs.read("a.txt").unwrap(), b"aaa\r\nb\r\n");
        }
        assert!(edit_file(&fs, "a.txt", "", "y").is_err());
        edit_file(&fs, "a.txt", "aaa\nb", "c\nd").unwrap();
        assert_eq!(fs.read("a.txt").unwrap(), b"c\r\nd\r\n");
    }

    #[test]
    fn search_skips_git_and_binaries() {
        let (_dir, fs) = project();
        fs.write("src/a.rs", b"one\nfoo(1)\n").unwrap();
        fs.write("src/b.txt", b"foo(2)\n").unwrap();
        fs.write("c.bin", b"foo(3)\0").unwrap();
        std::fs::create_dir_all(_dir.path().join(".git")).unwrap();
        std::fs::write(_dir.path().join(".git/x"), "foo(4)").unwrap();
        let all = search_text(&fs, "foo(", false, "", None).unwrap();
        assert_eq!(all.text, "src/a.rs:2:foo(1)\nsrc/b.txt:1:foo(2)\n");
        let rs = search_text(&fs, r"fo+\(\d", true, "src", Some("*.rs")).unwrap();
        assert_eq!(rs.text, "src/a.rs:2:foo(1)\n");
        let one = search_text(&fs, "foo", false, "src/b.txt", None).unwrap();
        assert_eq!(one.total, 1);
        assert!(search_text(&fs, "(", true, "", None).is_err());
        assert!(search_text(&fs, "x", false, "../", None).is_err());
    }

    #[test]
    fn find_by_mask_and_truncation() {
        let (_dir, fs) = project();
        fs.write("index.html", b"").unwrap();
        fs.write("a/b/c.html", b"").unwrap();
        fs.write("a/b/c.css", b"").unwrap();
        let all = find_files(&fs, "**/*.html", "").unwrap();
        assert_eq!(all.text, "index.html\na/b/c.html\n");
        assert_eq!(find_files(&fs, "*.html", "").unwrap().total, 1);
        assert_eq!(find_files(&fs, "b/*.css", "a").unwrap().text, "a/b/c.css\n");

        let lines = "match\n".repeat(5_000);
        fs.write("big.txt", lines.as_bytes()).unwrap();
        let cut = search_text(&fs, "match", false, "", None).unwrap();
        assert_eq!(cut.total, 5_000);
        assert!(cut.text.chars().count() <= ANSWER_LIMIT);
        assert!(cut.truncation.is_some());
    }
}
