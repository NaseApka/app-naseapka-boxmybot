//! SFTP server for the project folder mounted in Linux (spec
//! features/projects/files.md). Translates the protocol to `ProjectFs`; all
//! rules are there. One server sees one project.

use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::io::{Read, Seek, SeekFrom, Write};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use russh_sftp::protocol::{
    Attrs, Data, File as Item, FileAttributes, Handle, Name, OpenFlags, Packet, SftpHandle, Status,
    StatusCode, Version,
};
use russh_sftp::server::{Handler, StatusReply};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::task::block_in_place;

use crate::folder_watch::Known;
use crate::project_fs::{Entry, FsError, Kind, ProjectFs, WriteMode};

/// Atomic replacement; without it programs lose a file between two steps.
const POSIX_RENAME: &str = "posix-rename@openssh.com";
const FSYNC: &str = "fsync@openssh.com";
/// Entries in one answer to a directory listing.
const LIST_BATCH: usize = 200;
const READ_MAX: u32 = 255 * 1024;

enum Open {
    File(std::fs::File),
    Dir(std::vec::IntoIter<Entry>),
}

/// Number of requests of each kind and the time the core spent on them.
#[derive(Default)]
pub struct Stats(Mutex<BTreeMap<&'static str, (u32, Duration)>>);

impl Stats {
    /// Takes what has been counted so far.
    pub fn take(&self) -> BTreeMap<&'static str, (u32, Duration)> {
        std::mem::take(&mut *self.0.lock().expect("stats lock"))
    }
}

struct Timer {
    stats: Arc<Stats>,
    kind: &'static str,
    started: Instant,
}

impl Timer {
    fn start(stats: &Arc<Stats>, kind: &'static str) -> Self {
        Self {
            stats: stats.clone(),
            kind,
            started: Instant::now(),
        }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        let mut stats = self.stats.0.lock().expect("stats lock");
        let (count, time) = stats.entry(self.kind).or_default();
        *count += 1;
        *time += self.started.elapsed();
    }
}

struct Server {
    fs: Arc<ProjectFs>,
    stats: Arc<Stats>,
    open: HashMap<u64, Open>,
    /// Handles open for writing with their paths.
    writing: HashMap<u64, String>,
    next: u64,
    /// Told what Linux changes itself (`projects/R12`).
    known: Arc<Known>,
    /// Told when the server is gone and holds nothing of the folder.
    released: Option<tokio::sync::oneshot::Sender<()>>,
}

impl Drop for Server {
    fn drop(&mut self) {
        // Files left open by a broken connection.
        self.open.clear();
        for (_, path) in self.writing.drain() {
            self.known.written(&path);
        }
        let _ = self.released.take().map(|r| r.send(()));
    }
}

/// A stream that ends for the reader when the sender is dropped. The library
/// serves in a task of its own, which nothing else can end, and the task
/// holds the folder open: Windows then does not delete it.
struct Ending<S> {
    stream: S,
    end: Option<tokio::sync::oneshot::Receiver<()>>,
    ended: bool,
}

impl<S: AsyncRead + Unpin> AsyncRead for Ending<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        if self.is_ended(cx) {
            return Poll::Ready(Ok(()));
        }
        Pin::new(&mut self.stream).poll_read(cx, buf)
    }
}

impl<S> Ending<S> {
    /// Whether the session was ended; also wakes a waiting write.
    fn is_ended(&mut self, cx: &mut Context<'_>) -> bool {
        let told = |end: &mut tokio::sync::oneshot::Receiver<()>| Pin::new(end).poll(cx).is_ready();
        if !self.ended && self.end.as_mut().is_some_and(told) {
            self.ended = true;
        }
        self.ended
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Ending<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        // A blocked output must not keep the session alive (runtime.md
        // §Datový port složky projektu, bod 4).
        if self.is_ended(cx) {
            return Poll::Ready(Err(std::io::ErrorKind::BrokenPipe.into()));
        }
        Pin::new(&mut self.stream).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

/// Serves one mounted folder until the stream ends.
pub async fn serve(
    stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
    fs: Arc<ProjectFs>,
    stats: Arc<Stats>,
) {
    let known = Arc::new(Known::new(fs.root()));
    serve_until(stream, fs, stats, None, known).await;
}

/// Like [`serve`], also until the other side of `end` is dropped. The
/// result is told when the server no longer holds the folder.
pub async fn serve_until(
    stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
    fs: Arc<ProjectFs>,
    stats: Arc<Stats>,
    end: Option<tokio::sync::oneshot::Receiver<()>>,
    known: Arc<Known>,
) -> tokio::sync::oneshot::Receiver<()> {
    let (released, gone) = tokio::sync::oneshot::channel();
    let stream = Ending {
        stream,
        end,
        ended: false,
    };
    let server = Server {
        fs,
        stats,
        open: HashMap::new(),
        writing: HashMap::new(),
        next: 0,
        known,
        released: Some(released),
    };
    russh_sftp::server::run(stream, server).await;
    gone
}

type Reply<T> = Result<T, StatusReply>;

/// An attempt to cross a boundary of the project from Linux (`logging/R4`).
fn note_rejected(known: &Known, e: &FsError) {
    use crate::logbook::{Actor, Component, rejected};
    let what = match e {
        FsError::Outside => "path_outside_project",
        FsError::Protected(_) => "protected_file",
        _ => return,
    };
    rejected(Component::Files, what, Actor::Agent)
        .project(known.project_id())
        .log();
}

fn refused(e: FsError) -> StatusReply {
    let code = match &e {
        FsError::Outside | FsError::Protected(_) => StatusCode::PermissionDenied,
        FsError::NotSupported(_) => StatusCode::OpUnsupported,
        FsError::Io(e) => return io(e),
        _ => StatusCode::Failure,
    };
    code.with_message(e.to_string())
}

fn io(e: &std::io::Error) -> StatusReply {
    let code = match e.kind() {
        std::io::ErrorKind::NotFound => StatusCode::NoSuchFile,
        std::io::ErrorKind::PermissionDenied => StatusCode::PermissionDenied,
        _ => StatusCode::Failure,
    };
    code.with_message(e.to_string())
}

fn ok(id: u32) -> Status {
    Status {
        id,
        status_code: StatusCode::Ok,
        error_message: String::new(),
        language_tag: String::new(),
    }
}

fn relative(path: &str) -> &str {
    match path.trim_start_matches('/') {
        "" => ".",
        relative => relative,
    }
}

fn seconds(time: Option<SystemTime>) -> u32 {
    time.and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .and_then(|d| u32::try_from(d.as_secs()).ok())
        .unwrap_or(0)
}

/// Everything is shown with rights 755, so that scripts can be started.
fn attributes(entry: &Entry) -> FileAttributes {
    let kind = match entry.kind {
        Kind::File => 0o100_000,
        Kind::Dir => 0o040_000,
        Kind::Link => 0o120_000,
    };
    let modified = seconds(entry.modified);
    let mut attributes = FileAttributes::empty();
    attributes.size = Some(entry.size);
    attributes.permissions = Some(kind | 0o755);
    attributes.atime = Some(modified);
    attributes.mtime = Some(modified);
    attributes
}

/// Size and time of the change are applied; rights and owner succeed
/// without an effect.
fn apply(file: &std::fs::File, wanted: &FileAttributes) -> std::io::Result<()> {
    if let Some(size) = wanted.size {
        file.set_len(size)?;
    }
    if let Some(modified) = wanted.mtime {
        file.set_modified(UNIX_EPOCH + Duration::from_secs(modified.into()))?;
    }
    Ok(())
}

impl Server {
    fn remember(&mut self, id: u32, item: Open) -> Handle {
        self.next += 1;
        self.open.insert(self.next, item);
        Handle {
            id,
            handle: self.next.to_string().into(),
        }
    }

    fn find(&mut self, handle: &SftpHandle) -> Reply<&mut Open> {
        key(handle)
            .and_then(|key| self.open.get_mut(&key))
            .ok_or_else(|| StatusCode::Failure.with_message("unknown handle"))
    }

    fn file(&mut self, handle: &SftpHandle) -> Reply<&mut std::fs::File> {
        match self.find(handle)? {
            Open::File(file) => Ok(file),
            Open::Dir(_) => Err(StatusCode::Failure.with_message("not a file")),
        }
    }

    fn attributes_of(&self, id: u32, path: &str, follow: bool) -> Reply<Attrs> {
        let path = relative(path);
        let entry = block_in_place(|| self.fs.metadata(path, follow))
            .inspect_err(|e| note_rejected(&self.known, e))
            .map_err(refused)?;
        Ok(Attrs {
            id,
            attrs: attributes(&entry),
        })
    }
}

fn key(handle: &SftpHandle) -> Option<u64> {
    std::str::from_utf8(handle.as_bytes()).ok()?.parse().ok()
}

impl Handler for Server {
    type Error = StatusReply;

    fn unimplemented(&self) -> StatusReply {
        StatusCode::OpUnsupported.into()
    }

    async fn init(&mut self, _: u32, _: HashMap<String, String>) -> Reply<Version> {
        let mut version = Version::new();
        for extension in [POSIX_RENAME, FSYNC] {
            version
                .extensions
                .insert(extension.to_owned(), "1".to_owned());
        }
        Ok(version)
    }

    async fn open(
        &mut self,
        id: u32,
        path: String,
        flags: OpenFlags,
        _: FileAttributes,
    ) -> Reply<Handle> {
        let _time = Timer::start(&self.stats, "open");
        let path = relative(&path);
        let has = |flag| flags.contains(flag);
        let writes = has(OpenFlags::WRITE) || has(OpenFlags::APPEND);
        // Before opening, which may already empty the file.
        if writes {
            self.known.writes(path);
        }
        let file = block_in_place(|| {
            if !writes {
                return self.fs.open_read(path);
            }
            let exclusive = has(OpenFlags::CREATE) && has(OpenFlags::EXCLUDE);
            let mode = WriteMode {
                read: has(OpenFlags::READ),
                // Every write carries its offset, so appending is up to Linux.
                append: false,
                truncate: has(OpenFlags::TRUNCATE) && !exclusive,
                create: has(OpenFlags::CREATE) && !exclusive,
                create_new: exclusive,
            };
            self.fs.open_write(path, mode)
        })
        .inspect_err(|e| note_rejected(&self.known, e))
        .map_err(refused);
        if writes && file.is_err() {
            block_in_place(|| self.known.written(path));
        }
        let handle = self.remember(id, Open::File(file?.into_std()));
        if writes {
            self.writing.insert(self.next, path.to_owned());
        }
        Ok(handle)
    }

    async fn close(&mut self, id: u32, handle: SftpHandle) -> Reply<Status> {
        let _time = Timer::start(&self.stats, "close");
        let item = key(&handle).and_then(|key| self.open.remove(&key));
        let written = key(&handle).and_then(|key| self.writing.remove(&key));
        block_in_place(|| {
            drop(item);
            if let Some(path) = written {
                self.known.written(&path);
            }
        });
        Ok(ok(id))
    }

    async fn read(&mut self, id: u32, handle: SftpHandle, offset: u64, len: u32) -> Reply<Data> {
        let _time = Timer::start(&self.stats, "read");
        let file = self.file(&handle)?;
        let data = block_in_place(|| {
            file.seek(SeekFrom::Start(offset))?;
            let mut data = Vec::new();
            file.take(len.min(READ_MAX).into()).read_to_end(&mut data)?;
            Ok(data)
        })
        .map_err(|e| io(&e))?;
        if data.is_empty() {
            return Err(StatusCode::Eof.into());
        }
        Ok(Data { id, data })
    }

    async fn write(
        &mut self,
        id: u32,
        handle: SftpHandle,
        offset: u64,
        data: Vec<u8>,
    ) -> Reply<Status> {
        let _time = Timer::start(&self.stats, "write");
        let file = self.file(&handle)?;
        block_in_place(|| {
            file.seek(SeekFrom::Start(offset))?;
            file.write_all(&data)
        })
        .map_err(|e| io(&e))?;
        Ok(ok(id))
    }

    async fn lstat(&mut self, id: u32, path: String) -> Reply<Attrs> {
        let _time = Timer::start(&self.stats, "lstat");
        self.attributes_of(id, &path, false)
    }

    async fn stat(&mut self, id: u32, path: String) -> Reply<Attrs> {
        let _time = Timer::start(&self.stats, "stat");
        self.attributes_of(id, &path, true)
    }

    async fn fstat(&mut self, id: u32, handle: SftpHandle) -> Reply<Attrs> {
        let _time = Timer::start(&self.stats, "fstat");
        let meta = self.file(&handle)?.metadata().map_err(|e| io(&e))?;
        let entry = Entry {
            name: String::new(),
            kind: Kind::File,
            size: meta.len(),
            modified: meta.modified().ok(),
        };
        Ok(Attrs {
            id,
            attrs: attributes(&entry),
        })
    }

    async fn setstat(&mut self, id: u32, path: String, wanted: FileAttributes) -> Reply<Status> {
        let _time = Timer::start(&self.stats, "setstat");
        let path = relative(&path);
        block_in_place(|| {
            let entry = self
                .fs
                .metadata(path, true)
                .inspect_err(|e| note_rejected(&self.known, e))
                .map_err(refused)?;
            if entry.kind != Kind::File || (wanted.size.is_none() && wanted.mtime.is_none()) {
                return Ok(());
            }
            let mode = WriteMode::default();
            let file = self
                .fs
                .open_write(path, mode)
                .inspect_err(|e| note_rejected(&self.known, e))
                .map_err(refused)?;
            self.known.writes(path);
            let applied = apply(&file.into_std(), &wanted).map_err(|e| io(&e));
            self.known.written(path);
            applied
        })?;
        Ok(ok(id))
    }

    async fn fsetstat(
        &mut self,
        id: u32,
        handle: SftpHandle,
        wanted: FileAttributes,
    ) -> Reply<Status> {
        let _time = Timer::start(&self.stats, "fsetstat");
        let file = self.file(&handle)?;
        block_in_place(|| apply(file, &wanted)).map_err(|e| io(&e))?;
        Ok(ok(id))
    }

    async fn opendir(&mut self, id: u32, path: String) -> Reply<Handle> {
        let _time = Timer::start(&self.stats, "opendir");
        let path = relative(&path);
        let entries = block_in_place(|| self.fs.list(path))
            .inspect_err(|e| note_rejected(&self.known, e))
            .map_err(refused)?;
        Ok(self.remember(id, Open::Dir(entries.into_iter())))
    }

    async fn readdir(&mut self, id: u32, handle: SftpHandle) -> Reply<Name> {
        let _time = Timer::start(&self.stats, "readdir");
        let Open::Dir(entries) = self.find(&handle)? else {
            return Err(StatusCode::Failure.with_message("not a folder"));
        };
        let files: Vec<Item> = entries
            .take(LIST_BATCH)
            .map(|entry| Item::new(entry.name.clone(), attributes(&entry)))
            .collect();
        if files.is_empty() {
            return Err(StatusCode::Eof.into());
        }
        Ok(Name { id, files })
    }

    async fn remove(&mut self, id: u32, path: String) -> Reply<Status> {
        let _time = Timer::start(&self.stats, "remove");
        let path = relative(&path);
        block_in_place(|| {
            let done = self.fs.remove_file(path);
            self.known.changed_by_linux(path);
            done
        })
        .inspect_err(|e| note_rejected(&self.known, e))
        .map_err(refused)?;
        Ok(ok(id))
    }

    async fn mkdir(&mut self, id: u32, path: String, _: FileAttributes) -> Reply<Status> {
        let _time = Timer::start(&self.stats, "mkdir");
        let path = relative(&path);
        block_in_place(|| {
            let done = self.fs.create_dir(path);
            self.known.changed_by_linux(path);
            done
        })
        .inspect_err(|e| note_rejected(&self.known, e))
        .map_err(refused)?;
        Ok(ok(id))
    }

    async fn rmdir(&mut self, id: u32, path: String) -> Reply<Status> {
        let _time = Timer::start(&self.stats, "rmdir");
        let path = relative(&path);
        block_in_place(|| {
            let done = self.fs.remove_dir(path);
            self.known.changed_by_linux(path);
            done
        })
        .inspect_err(|e| note_rejected(&self.known, e))
        .map_err(refused)?;
        Ok(ok(id))
    }

    async fn realpath(&mut self, id: u32, path: String) -> Reply<Name> {
        let _time = Timer::start(&self.stats, "realpath");
        let path = match relative(&path) {
            "." => "/".to_owned(),
            path => format!("/{path}"),
        };
        Ok(Name {
            id,
            files: vec![Item::dummy(path)],
        })
    }

    async fn rename(&mut self, id: u32, from: String, to: String) -> Reply<Status> {
        let _time = Timer::start(&self.stats, "rename");
        let (from, to) = (relative(&from), relative(&to));
        block_in_place(|| {
            let done = self.fs.rename(from, to);
            self.known.changed_by_linux(from);
            self.known.changed_by_linux(to);
            done
        })
        .inspect_err(|e| note_rejected(&self.known, e))
        .map_err(refused)?;
        Ok(ok(id))
    }

    async fn readlink(&mut self, id: u32, path: String) -> Reply<Name> {
        let _time = Timer::start(&self.stats, "readlink");
        let path = relative(&path);
        let target = block_in_place(|| self.fs.read_link(path))
            .inspect_err(|e| note_rejected(&self.known, e))
            .map_err(refused)?;
        Ok(Name {
            id,
            files: vec![Item::dummy(target)],
        })
    }

    async fn symlink(&mut self, _: u32, link: String, target: String) -> Reply<Status> {
        let _time = Timer::start(&self.stats, "symlink");
        Err(match self.fs.symlink(&target, relative(&link)) {
            Err(e) => refused(e),
            Ok(()) => StatusCode::OpUnsupported.into(),
        })
    }

    async fn extended(&mut self, id: u32, request: String, data: Vec<u8>) -> Reply<Packet> {
        let _time = Timer::start(&self.stats, "extended");
        let mut rest = data.as_slice();
        let mut next = || string(&mut rest).ok_or(StatusReply::new(StatusCode::BadMessage));
        match request.as_str() {
            POSIX_RENAME => {
                let (from, to) = (name(next()?)?, name(next()?)?);
                self.rename(id, from, to).await.map(Packet::Status)
            }
            FSYNC => {
                let handle = SftpHandle::from(next()?.to_vec());
                let file = self.file(&handle)?;
                block_in_place(|| file.sync_all()).map_err(|e| io(&e))?;
                Ok(Packet::Status(ok(id)))
            }
            _ => Err(StatusCode::OpUnsupported.into()),
        }
    }
}

/// One length-prefixed string of an extended request.
fn string<'a>(rest: &mut &'a [u8]) -> Option<&'a [u8]> {
    let (len, tail) = rest.split_first_chunk::<4>()?;
    let (value, tail) = tail.split_at_checked(u32::from_be_bytes(*len) as usize)?;
    *rest = tail;
    Some(value)
}

fn name(bytes: &[u8]) -> Reply<String> {
    String::from_utf8(bytes.to_vec()).map_err(|_| StatusCode::BadMessage.into())
}

#[cfg(test)]
mod tests {
    use russh_sftp::client::SftpSession;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;

    /// Through the protocol, the way `sshfs` reaches the folder.
    #[tokio::test(flavor = "multi_thread")]
    async fn rules_of_the_project_folder_apply() {
        let temp = tempfile::tempdir().unwrap();
        let web = temp.path().join("web");
        std::fs::create_dir_all(web.join(".git")).unwrap();
        std::fs::write(web.join(".git/config"), "original").unwrap();
        std::fs::write(temp.path().join("secret"), "secret").unwrap();
        let (ours, theirs) = tokio::io::duplex(1 << 16);
        let stats = Arc::new(Stats::default());
        let fs = Arc::new(ProjectFs::open(&web).unwrap());
        tokio::spawn(serve(theirs, fs, stats.clone()));
        let client = SftpSession::new(ours).await.unwrap();

        let content = vec![7; 700_000];
        let mut file = client.create("/a").await.unwrap();
        file.write_all(&content).await.unwrap();
        file.shutdown().await.unwrap();
        assert_eq!(std::fs::read(web.join("a")).unwrap(), content);
        let mut read = Vec::new();
        let mut file = client.open("a").await.unwrap();
        file.read_to_end(&mut read).await.unwrap();
        assert_eq!(read, content);

        client.rename("/a", "/b").await.unwrap();
        client.create_dir("/dir").await.unwrap();
        let names = client.read_dir("/").await.unwrap();
        let mut names: Vec<String> = names.map(|e| e.file_name()).collect();
        names.sort();
        assert_eq!(names, [".git", "b", "dir"]);
        let shown = client.metadata("/b").await.unwrap();
        assert_eq!(shown.permissions.unwrap() & 0o777, 0o755);

        assert_eq!(
            client.read("/.git/config").await.unwrap(),
            b"original",
            "reading a protected file is allowed"
        );
        assert!(client.create("/.git/config").await.is_err());
        assert!(client.remove_file("/.git/config").await.is_err());
        assert!(client.read("/../secret").await.is_err());
        assert!(client.symlink("/link", "b").await.is_err());
        assert!(client.create("/B").await.is_err(), "differs only in case");
        assert_eq!(
            std::fs::read_to_string(web.join(".git/config")).unwrap(),
            "original"
        );
        assert_eq!(stats.take()["mkdir"].0, 1);
    }
}
