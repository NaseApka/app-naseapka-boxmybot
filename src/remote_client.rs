//! Connections to remote servers from the core, outside of Linux (spec
//! features/remote/files.md §Protokoly): SFTP over `russh` and `russh-sftp`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use russh::client;
use russh::keys::{HashAlg, PrivateKey, PrivateKeyWithHashAlg, PublicKeyOrCertificate};
use russh_sftp::client::SftpSession;
use russh_sftp::protocol::StatusCode;

use crate::remote::{Pending, RemoteEntry, RemoteFs, RemoteServer};
use crate::running_work::Stoppable;

const CONNECT_LIMIT: Duration = Duration::from_secs(20);

/// Why a connection failed, with the advice of Vyzkoušet připojení
/// (`remote/R6`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "error", rename_all = "snake_case")]
pub enum ConnectError {
    Unreachable { detail: String },
    UnknownHostKey { fingerprint: String, changed: bool },
    Certificate { detail: String },
    Login,
    MissingDir,
    NoPermission,
    Other { detail: String },
}

impl ConnectError {
    /// The advice for the window (`remote/R6`).
    pub fn advice(&self) -> String {
        use crate::i18n::tr;
        match self {
            Self::Unreachable { .. } => tr("remote-advice-unreachable"),
            Self::UnknownHostKey { changed: false, .. } => tr("remote-advice-host-key"),
            Self::UnknownHostKey { changed: true, .. } => tr("remote-advice-host-key-changed"),
            Self::Certificate { .. } => tr("remote-advice-certificate"),
            Self::Login => tr("remote-advice-login"),
            Self::MissingDir => tr("remote-advice-missing-dir"),
            Self::NoPermission => tr("remote-advice-permission"),
            Self::Other { .. } => tr("remote-advice-other"),
        }
    }

    /// For the agent: it cannot confirm a key itself.
    pub fn for_agent(&self) -> String {
        match self {
            Self::UnknownHostKey { fingerprint, .. } => format!(
                "unknown_host_key: the server presented {fingerprint}; only the user can confirm it in the BoxMyBot window (the Test connection button of the server)"
            ),
            Self::Unreachable { detail } => format!("server unreachable: {detail}"),
            Self::Certificate { detail } => format!("certificate not valid: {detail}"),
            Self::Login => {
                "login refused; the user checks the name and password (or key) in the window".into()
            }
            Self::MissingDir => "remote_dir does not exist on the server".into(),
            Self::NoPermission => "no permission to the folder on the server".into(),
            Self::Other { detail } => detail.clone(),
        }
    }
}

/// Password or key from the credential store; never from the agent.
pub enum Credential {
    Password(String),
    Key(Box<PrivateKey>),
}

struct HostCheck {
    known: Vec<String>,
    seen: Arc<Mutex<Option<String>>>,
}

impl client::Handler for HostCheck {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let PublicKeyOrCertificate::PublicKey { key, .. } = server else {
            return Ok(false);
        };
        let fingerprint = key.fingerprint(HashAlg::Sha256).to_string();
        let known = self.known.iter().any(|k| same_fingerprint(k, &fingerprint));
        *self.seen.lock().unwrap() = Some(fingerprint);
        Ok(known)
    }
}

/// `SHA256:…` as such, or the base64 part of a line of `known_hosts`
/// already turned into a fingerprint by [`parse_host_keys`].
fn same_fingerprint(known: &str, seen: &str) -> bool {
    known.trim().trim_end_matches('=') == seen.trim().trim_end_matches('=')
}

/// Lines in the `known_hosts` format or `SHA256:…`, as pasted by the user
/// (`remote/R4`). Invalid lines are reported.
pub fn parse_host_keys(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for line in text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        if line.starts_with("SHA256:") {
            out.push(line.split_whitespace().next().unwrap_or(line).to_owned());
            continue;
        }
        // known_hosts: [host] type base64 [comment]; or just type base64.
        let words: Vec<&str> = line.split_whitespace().collect();
        let parsed = words
            .windows(2)
            .find_map(|w| russh::keys::PublicKey::from_openssh(&format!("{} {}", w[0], w[1])).ok());
        match parsed {
            Some(key) => out.push(key.fingerprint(HashAlg::Sha256).to_string()),
            None => return Err(format!("not a host key: {line}")),
        }
    }
    Ok(out)
}

pub struct Sftp {
    session: SftpSession,
    _handle: client::Handle<HostCheck>,
}

fn status_of(error: &russh_sftp::client::error::Error) -> Option<StatusCode> {
    match error {
        russh_sftp::client::error::Error::Status(s) => Some(s.status_code),
        _ => None,
    }
}

impl Sftp {
    pub async fn connect(
        server: &RemoteServer,
        credential: Credential,
    ) -> Result<Self, ConnectError> {
        let seen = Arc::new(Mutex::new(None));
        let handler = HostCheck {
            known: server.host_keys.clone(),
            seen: seen.clone(),
        };
        let config = Arc::new(client::Config {
            inactivity_timeout: Some(Duration::from_secs(120)),
            ..client::Config::default()
        });
        let address = (server.host.clone(), server.port());
        let connecting =
            tokio::time::timeout(CONNECT_LIMIT, client::connect(config, address, handler)).await;
        let mut handle = match connecting {
            Err(_) => {
                return Err(ConnectError::Unreachable {
                    detail: "timed out".into(),
                });
            }
            Ok(Ok(handle)) => handle,
            Ok(Err(e)) => {
                if let Some(fingerprint) = seen.lock().unwrap().clone() {
                    return Err(ConnectError::UnknownHostKey {
                        fingerprint,
                        changed: !server.host_keys.is_empty(),
                    });
                }
                return Err(ConnectError::Unreachable {
                    detail: e.to_string(),
                });
            }
        };
        let login = match credential {
            Credential::Password(p) => handle.authenticate_password(&server.username, p).await,
            Credential::Key(key) => {
                let hash = handle
                    .best_supported_rsa_hash()
                    .await
                    .ok()
                    .flatten()
                    .flatten();
                handle
                    .authenticate_publickey(
                        &server.username,
                        PrivateKeyWithHashAlg::new(Arc::new(*key), hash),
                    )
                    .await
            }
        };
        match login {
            Ok(result) if result.success() => {}
            Ok(_) => return Err(ConnectError::Login),
            Err(e) => {
                return Err(ConnectError::Other {
                    detail: e.to_string(),
                });
            }
        }
        let other = |e: russh::Error| ConnectError::Other {
            detail: e.to_string(),
        };
        let channel = handle.channel_open_session().await.map_err(other)?;
        channel
            .request_subsystem(true, "sftp")
            .await
            .map_err(other)?;
        let session =
            SftpSession::new(channel.into_stream())
                .await
                .map_err(|e| ConnectError::Other {
                    detail: e.to_string(),
                })?;
        let sftp = Self {
            session,
            _handle: handle,
        };
        match sftp.session.read_dir(server.remote_dir.clone()).await {
            Ok(_) => Ok(sftp),
            Err(e) => Err(match status_of(&e) {
                Some(StatusCode::NoSuchFile) => ConnectError::MissingDir,
                Some(StatusCode::PermissionDenied) => ConnectError::NoPermission,
                _ => ConnectError::Other {
                    detail: e.to_string(),
                },
            }),
        }
    }
}

fn text(e: russh_sftp::client::error::Error) -> String {
    e.to_string()
}

impl RemoteFs for Sftp {
    fn list<'a>(&'a mut self, dir: &'a str) -> Pending<'a, Vec<RemoteEntry>> {
        Box::pin(async move {
            let listed = self.session.read_dir(dir.to_owned()).await.map_err(text)?;
            Ok(listed
                .map(|e| {
                    let meta = e.metadata();
                    RemoteEntry {
                        name: e.file_name(),
                        is_dir: meta.is_dir(),
                        size: meta.len(),
                        modified: meta.mtime.map(u64::from),
                    }
                })
                .collect())
        })
    }

    fn read<'a>(&'a mut self, path: &'a str) -> Pending<'a, Vec<u8>> {
        Box::pin(async move { self.session.read(path.to_owned()).await.map_err(text) })
    }

    fn write<'a>(&'a mut self, path: &'a str, bytes: &'a [u8]) -> Pending<'a, ()> {
        Box::pin(async move {
            use tokio::io::AsyncWriteExt;
            let mut file = self.session.create(path.to_owned()).await.map_err(text)?;
            file.write_all(bytes).await.map_err(|e| e.to_string())?;
            file.shutdown().await.map_err(|e| e.to_string())
        })
    }

    fn rename<'a>(&'a mut self, from: &'a str, to: &'a str) -> Pending<'a, ()> {
        Box::pin(async move {
            if self
                .session
                .posix_rename(from.to_owned(), to.to_owned())
                .await
                .unwrap_or(false)
            {
                return Ok(());
            }
            // Without the extension rename does not replace.
            let _ = self.session.remove_file(to.to_owned()).await;
            self.session
                .rename(from.to_owned(), to.to_owned())
                .await
                .map_err(text)
        })
    }

    fn mkdir<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()> {
        Box::pin(async move { self.session.create_dir(path.to_owned()).await.map_err(text) })
    }

    fn remove<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()> {
        Box::pin(async move {
            self.session
                .remove_file(path.to_owned())
                .await
                .map_err(text)
        })
    }

    fn rmdir<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()> {
        Box::pin(async move { self.session.remove_dir(path.to_owned()).await.map_err(text) })
    }
}

/// FTPS with explicit TLS, passive mode only, the certificate checked by
/// the system against the name of the server (`remote/R3`). Plain FTP does
/// not exist.
pub struct Ftps(Option<suppaftp::RustlsFtpStream>);

fn tls_config() -> Result<Arc<rustls::ClientConfig>, String> {
    use rustls_platform_verifier::BuilderVerifierExt;
    // ring, not aws-lc: that one needs NASM to build for Windows.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_platform_verifier()
        .map_err(|e| e.to_string())?
        .with_no_client_auth();
    Ok(Arc::new(config))
}

fn ftp_error(e: suppaftp::FtpError) -> ConnectError {
    use suppaftp::{FtpError, Status};
    match e {
        FtpError::ConnectionError(e) => ConnectError::Unreachable {
            detail: e.to_string(),
        },
        FtpError::SecureError(detail) => ConnectError::Certificate { detail },
        FtpError::UnexpectedResponse(r) if r.status == Status::NotLoggedIn => ConnectError::Login,
        FtpError::UnexpectedResponse(r) if r.status == Status::FileUnavailable => {
            ConnectError::MissingDir
        }
        other => ConnectError::Other {
            detail: other.to_string(),
        },
    }
}

impl Ftps {
    /// Blocking: call it from `spawn_blocking`.
    pub fn connect(server: &RemoteServer, password: &str) -> Result<Self, ConnectError> {
        use std::net::ToSocketAddrs;
        let address = (server.host.as_str(), server.port())
            .to_socket_addrs()
            .map_err(|e| ConnectError::Unreachable {
                detail: e.to_string(),
            })?
            .next()
            .ok_or_else(|| ConnectError::Unreachable {
                detail: "no address".into(),
            })?;
        let plain = suppaftp::RustlsFtpStream::connect_timeout(address, CONNECT_LIMIT)
            .map_err(ftp_error)?;
        let config = tls_config().map_err(|detail| ConnectError::Other { detail })?;
        // A server refusing AUTH TLS ends here: nothing is sent unencrypted.
        let mut ftp = plain
            .into_secure(suppaftp::RustlsConnector::from(config), &server.host)
            .map_err(|e| match ftp_error(e) {
                ConnectError::Other { detail } | ConnectError::Certificate { detail } => {
                    ConnectError::Certificate { detail }
                }
                other => other,
            })?;
        ftp.set_mode(suppaftp::Mode::Passive);
        ftp.login(server.username.as_str(), password)
            .map_err(ftp_error)?;
        ftp.transfer_type(suppaftp::types::FileType::Binary)
            .map_err(ftp_error)?;
        ftp.cwd(&server.remote_dir).map_err(ftp_error)?;
        Ok(Self(Some(ftp)))
    }

    fn with<T: Send + 'static>(
        &mut self,
        work: impl FnOnce(&mut suppaftp::RustlsFtpStream) -> suppaftp::FtpResult<T> + Send + 'static,
    ) -> Pending<'_, T> {
        Box::pin(async move {
            let mut ftp = self.0.take().ok_or("the connection was lost")?;
            let (ftp, result) = tokio::task::spawn_blocking(move || {
                let result = work(&mut ftp);
                (ftp, result)
            })
            .await
            .map_err(|e| e.to_string())?;
            self.0 = Some(ftp);
            result.map_err(|e| e.to_string())
        })
    }
}

/// The work of [`Ftps::with`] runs on its own thread: once the returned guard
/// is gone, as when the user stops the call, the other part says so and the
/// transfer ends.
fn wanted() -> (Arc<()>, impl Fn() -> bool + Send + 'static) {
    let wanted = Arc::new(());
    let weak = Arc::downgrade(&wanted);
    (wanted, move || weak.strong_count() == 0)
}

fn unix(time: std::time::SystemTime) -> Option<u64> {
    time.duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs())
}

impl RemoteFs for Ftps {
    fn list<'a>(&'a mut self, dir: &'a str) -> Pending<'a, Vec<RemoteEntry>> {
        let dir = dir.to_owned();
        Box::pin(async move {
            let lines = self.with(move |ftp| match ftp.mlsd(Some(&dir)) {
                Ok(lines) => Ok((true, lines)),
                Err(_) => ftp.list(Some(&dir)).map(|l| (false, l)),
            });
            let (mlsd, lines) = lines.await?;
            Ok(lines
                .iter()
                .filter_map(|line| {
                    let file = if mlsd {
                        suppaftp::list::ListParser::parse_mlsd(line).ok()?
                    } else {
                        suppaftp::list::ListParser::parse_posix(line)
                            .or_else(|_| suppaftp::list::ListParser::parse_dos(line))
                            .ok()?
                    };
                    Some(RemoteEntry {
                        name: file.name().to_owned(),
                        is_dir: file.is_directory(),
                        size: file.size() as u64,
                        modified: unix(file.modified()),
                    })
                })
                .filter(|e| e.name != "." && e.name != "..")
                .collect())
        })
    }

    fn read<'a>(&'a mut self, path: &'a str) -> Pending<'a, Vec<u8>> {
        let path = path.to_owned();
        Box::pin(async move {
            let (wanted, stopped) = wanted();
            let read = self.with(move |ftp| {
                ftp.retr(&path, |inner| {
                    let mut bytes = Vec::new();
                    let mut reader = Stoppable {
                        inner,
                        stopped: &stopped,
                        read: |_| {},
                    };
                    std::io::Read::read_to_end(&mut reader, &mut bytes)
                        .map(|_| bytes)
                        .map_err(suppaftp::FtpError::ConnectionError)
                })
            });
            let bytes = read.await;
            drop(wanted);
            bytes
        })
    }

    fn write<'a>(&'a mut self, path: &'a str, bytes: &'a [u8]) -> Pending<'a, ()> {
        let (path, bytes) = (path.to_owned(), bytes.to_vec());
        Box::pin(async move {
            let (wanted, stopped) = wanted();
            let write = self.with(move |ftp| {
                let mut reader = Stoppable {
                    inner: std::io::Cursor::new(bytes),
                    stopped,
                    read: |_| {},
                };
                ftp.put_file(&path, &mut reader)
            });
            let written = write.await;
            drop(wanted);
            written.map(drop)
        })
    }

    fn rename<'a>(&'a mut self, from: &'a str, to: &'a str) -> Pending<'a, ()> {
        let (from, to) = (from.to_owned(), to.to_owned());
        Box::pin(async move {
            self.with(move |ftp| {
                // Many servers do not replace on rename.
                let _ = ftp.rm(&to);
                ftp.rename(&from, &to)
            })
            .await
        })
    }

    fn mkdir<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()> {
        let path = path.to_owned();
        Box::pin(async move { self.with(move |ftp| ftp.mkdir(&path)).await })
    }

    fn remove<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()> {
        let path = path.to_owned();
        Box::pin(async move { self.with(move |ftp| ftp.rm(&path)).await })
    }

    fn rmdir<'a>(&'a mut self, path: &'a str) -> Pending<'a, ()> {
        let path = path.to_owned();
        Box::pin(async move { self.with(move |ftp| ftp.rmdir(&path)).await })
    }
}

/// A new Ed25519 key: the private part for the credential store and the
/// public one in the OpenSSH format for the user (`remote/R4`).
pub fn new_key() -> Result<(String, String), String> {
    let key = PrivateKey::random(&mut rand::rng(), russh::keys::Algorithm::Ed25519)
        .map_err(|e| e.to_string())?;
    let private = key
        .to_openssh(russh::keys::ssh_key::LineEnding::LF)
        .map_err(|e| e.to_string())?
        .to_string();
    let public = key.public_key().to_openssh().map_err(|e| e.to_string())?;
    Ok((private, format!("{public} boxmybot")))
}

pub fn read_key(text: &str) -> Result<PrivateKey, String> {
    PrivateKey::from_openssh(text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_host_keys() {
        let (_, public) = new_key().unwrap();
        let line = format!("example.com {public}");
        let keys = parse_host_keys(&format!("# comment\n{line}\nSHA256:abc= x\n")).unwrap();
        assert_eq!(keys.len(), 2);
        assert!(keys[0].starts_with("SHA256:"));
        assert_eq!(keys[1], "SHA256:abc=");
        assert!(parse_host_keys("nonsense").is_err());
    }

    #[test]
    fn new_keys_round_trip() {
        let (private, public) = new_key().unwrap();
        assert!(public.starts_with("ssh-ed25519 "));
        assert!(read_key(&private).is_ok());
    }
}
