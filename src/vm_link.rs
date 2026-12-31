//! SSH between the core and Linux over a serial port of the virtual machine
//! (spec runtime.md §Spojení jádra s Linuxem). No network is involved.

use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;

use russh::client::{self, Handle, Msg};
use russh::keys::{
    Algorithm, PrivateKey, PrivateKeyWithHashAlg, PublicKey, PublicKeyOrCertificate,
    ssh_key::LineEnding,
};
use russh::{Channel, ChannelMsg, ChannelStream, cipher};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::store::random_u64;

/// Ciphers of the connection, the first one is used.
pub const CIPHERS: &[cipher::Name] = &[cipher::CHACHA20_POLY1305];

/// New keys for every start of Linux; never stored by the app.
pub struct Keys {
    host: PrivateKey,
    client: Arc<PrivateKey>,
}

impl Keys {
    pub fn generate() -> Result<Self, String> {
        let key =
            || PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519).map_err(|e| e.to_string());
        Ok(Self {
            host: key()?,
            client: Arc::new(key()?),
        })
    }

    /// Private key of the SSH server, for `fw_cfg`.
    pub fn host_file(&self) -> Result<String, String> {
        let text = self.host.to_openssh(LineEnding::LF);
        text.map(|t| t.to_string()).map_err(|e| e.to_string())
    }

    /// Public key of the core, for `fw_cfg`.
    pub fn client_file(&self) -> Result<String, String> {
        let text = self.client.public_key().to_openssh();
        text.map(|t| t + "\n").map_err(|e| e.to_string())
    }
}

/// Channels Linux opens to the core: connections of the network gate
/// through the reverse tunnel of the project.
pub type Forwards = tokio::sync::mpsc::UnboundedReceiver<Channel<Msg>>;

pub struct OnlyHost(
    PublicKey,
    Option<tokio::sync::mpsc::UnboundedSender<Channel<Msg>>>,
);

impl client::Handler for OnlyHost {
    type Error = russh::Error;

    async fn server_channel_open_forwarded_tcpip(
        &mut self,
        channel: Channel<Msg>,
        _connected_address: &str,
        _connected_port: u32,
        _originator_address: &str,
        _originator_port: u32,
        reply: client::ChannelOpenHandle,
        _session: &mut client::Session,
    ) -> Result<(), Self::Error> {
        // Dropping `reply` without a receiver refuses the channel.
        if let Some(forwards) = &self.1 {
            reply.accept().await;
            let _ = forwards.send(channel);
        }
        Ok(())
    }

    async fn check_server_key(
        &mut self,
        server: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        Ok(match server {
            PublicKeyOrCertificate::PublicKey { key, .. } => key.key_data() == self.0.key_data(),
            PublicKeyOrCertificate::Certificate(_) => false,
        })
    }
}

/// Result of a finished command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Output {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// `None`: ended by a signal or with the connection.
    pub exit_code: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Out,
    Err,
}

/// A command started by [`Link::spawn`].
pub struct Spawned {
    pub input: tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
    pub stdout: std::sync::mpsc::Receiver<Vec<u8>>,
    pub stderr: std::sync::mpsc::Receiver<Vec<u8>>,
    /// `Some(code)` once ended; the code is `None` after a signal or a lost
    /// connection.
    pub status: Arc<std::sync::Mutex<Option<Option<u32>>>>,
    /// Dropping it closes the session: Linux ends the command.
    pub session: Session,
}

/// The SSH session of a spawned command. Dropping it closes the channel
/// properly (EOF and close), so that Linux ends the command; just dropping
/// the task would leave the channel, and the command, open on the shared
/// connection.
pub struct Session {
    stop: Option<tokio::sync::oneshot::Sender<()>>,
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

/// One SSH connection, for one user.
pub struct Link(Handle<OnlyHost>);

impl Link {
    /// Wakes the server on the port and logs in as `user`.
    pub async fn open(
        stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
        keys: &Keys,
        user: &str,
        ciphers: &'static [cipher::Name],
    ) -> Result<Self, String> {
        Self::open_with(stream, keys, user, ciphers, None).await
    }

    /// Like [`Link::open`]; channels forwarded from Linux go to the returned
    /// receiver after [`Link::forward_remote`].
    pub async fn open_forwarding(
        stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
        keys: &Keys,
        user: &str,
        ciphers: &'static [cipher::Name],
    ) -> Result<(Self, Forwards), String> {
        let (send, receive) = tokio::sync::mpsc::unbounded_channel();
        let link = Self::open_with(stream, keys, user, ciphers, Some(send)).await?;
        Ok((link, receive))
    }

    async fn open_with(
        mut stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
        keys: &Keys,
        user: &str,
        ciphers: &'static [cipher::Name],
        forwards: Option<tokio::sync::mpsc::UnboundedSender<Channel<Msg>>>,
    ) -> Result<Self, String> {
        greet(&mut stream).await.map_err(|e| e.to_string())?;
        let config = client::Config {
            inactivity_timeout: None,
            preferred: russh::Preferred {
                cipher: Cow::Borrowed(ciphers),
                // Nothing to compress for: the port is memory of one computer.
                compression: Cow::Borrowed(&[russh::compression::NONE]),
                ..russh::Preferred::default()
            },
            ..client::Config::default()
        };
        let host = OnlyHost(keys.host.public_key().clone(), forwards);
        let mut handle = client::connect_stream(Arc::new(config), stream, host)
            .await
            .map_err(|e| e.to_string())?;
        let key = PrivateKeyWithHashAlg::new(keys.client.clone(), None);
        let login = handle.authenticate_publickey(user, key).await;
        if !login.map_err(|e| e.to_string())?.success() {
            return Err(format!("Linux refused the key of the app for {user}"));
        }
        Ok(Self(handle))
    }

    async fn exec(&self, command: &str) -> Result<Channel<Msg>, String> {
        let channel = self.0.channel_open_session().await;
        let channel = channel.map_err(|e| e.to_string())?;
        channel
            .exec(true, command)
            .await
            .map_err(|e| e.to_string())?;
        Ok(channel)
    }

    /// Runs a command with an empty input to its end.
    pub async fn run(&self, command: &str) -> Result<Output, String> {
        let mut channel = self.exec(command).await?;
        channel.eof().await.map_err(|e| e.to_string())?;
        let mut output = Output::default();
        while let Some(message) = channel.wait().await {
            match message {
                ChannelMsg::Data { data } => output.stdout.extend_from_slice(&data),
                ChannelMsg::ExtendedData { data, ext: 1 } => output.stderr.extend_from_slice(&data),
                ChannelMsg::ExitStatus { exit_status } => output.exit_code = Some(exit_status),
                ChannelMsg::Failure => return Err("Linux did not start the command".into()),
                _ => {}
            }
        }
        Ok(output)
    }

    /// Runs a command with an empty input and hands its output over as it
    /// comes. Variables are passed outside of the command line. Once the
    /// program ends, its children get `rest` to finish what they print.
    /// Returns the exit code, `None` after a signal.
    pub async fn run_with(
        &self,
        command: &str,
        variables: &[(String, String)],
        rest: Duration,
        mut on_output: impl FnMut(Stream, &[u8]),
    ) -> Result<Option<u32>, String> {
        let text = |e: russh::Error| e.to_string();
        let mut channel = self.0.channel_open_session().await.map_err(text)?;
        for (name, value) in variables {
            channel.set_env(false, name, value).await.map_err(text)?;
        }
        channel.exec(true, command).await.map_err(text)?;
        channel.eof().await.map_err(text)?;
        let mut ended = None;
        loop {
            let message = match ended {
                None => channel.wait().await,
                Some(_) => tokio::time::timeout(rest, channel.wait())
                    .await
                    .unwrap_or(None),
            };
            match message {
                Some(ChannelMsg::Data { data }) => on_output(Stream::Out, &data),
                Some(ChannelMsg::ExtendedData { data, ext: 1 }) => on_output(Stream::Err, &data),
                Some(ChannelMsg::ExitStatus { exit_status }) => ended = Some(Some(exit_status)),
                Some(ChannelMsg::ExitSignal { .. }) => ended = Some(None),
                Some(ChannelMsg::Failure) => return Err("Linux did not start the command".into()),
                Some(_) => {}
                None => break,
            }
        }
        // The server forgets the session even when a child still holds it.
        let _ = channel.close().await;
        ended.ok_or_else(|| "the connection with Linux was lost".to_owned())
    }

    /// Runs a command with `input`; its output is not expected.
    pub async fn write(&self, command: &str, input: &[u8]) -> Result<(), String> {
        let mut channel = self.exec(command).await?;
        channel.data(input).await.map_err(|e| e.to_string())?;
        channel.eof().await.map_err(|e| e.to_string())?;
        let mut error = Vec::new();
        while let Some(message) = channel.wait().await {
            match message {
                ChannelMsg::ExtendedData { data, ext: 1 } => error.extend_from_slice(&data),
                ChannelMsg::ExitStatus { exit_status: 0 } => return Ok(()),
                _ => {}
            }
        }
        Err(String::from_utf8_lossy(&error).trim().to_owned())
    }

    /// Starts a command and hands over its input, output and end: bytes for
    /// `input` go to its stdin (dropping the sender ends it), stdout and
    /// stderr come in their receivers, `status` is set once it ends
    /// (`Some(code)`, `None` after a signal). Closing `input`'s channel and
    /// dropping the result closes the session, which ends the command.
    pub async fn spawn(&self, command: &str) -> Result<Spawned, String> {
        let mut channel = self.exec(command).await?;
        let (input, mut inputs) = tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();
        let (stdout_send, stdout) = std::sync::mpsc::channel();
        let (stderr_send, stderr) = std::sync::mpsc::channel();
        let status = Arc::new(std::sync::Mutex::new(None));
        let ended = status.clone();
        let (stop, mut stopped) = tokio::sync::oneshot::channel::<()>();
        tokio::spawn(async move {
            let mut open = true;
            let mut result: Option<Option<u32>> = None;
            loop {
                tokio::select! {
                    _ = &mut stopped => {
                        let _ = channel.eof().await;
                        let _ = channel.close().await;
                        break;
                    }
                    data = inputs.recv(), if open => match data {
                        Some(data) => {
                            if channel.data(&data[..]).await.is_err() {
                                open = false;
                            }
                        }
                        None => {
                            open = false;
                            let _ = channel.eof().await;
                        }
                    },
                    message = channel.wait() => match message {
                        Some(ChannelMsg::Data { data }) => {
                            let _ = stdout_send.send(data.to_vec());
                        }
                        Some(ChannelMsg::ExtendedData { data, ext: 1 }) => {
                            let _ = stderr_send.send(data.to_vec());
                        }
                        Some(ChannelMsg::ExitStatus { exit_status }) => result = Some(Some(exit_status)),
                        Some(ChannelMsg::ExitSignal { .. }) => result = Some(None),
                        Some(_) => {}
                        None => break,
                    },
                }
            }
            *ended.lock().unwrap_or_else(|e| e.into_inner()) = Some(result.flatten());
        });
        Ok(Spawned {
            input,
            stdout,
            stderr,
            status,
            session: Session { stop: Some(stop) },
        })
    }

    pub fn is_closed(&self) -> bool {
        self.0.is_closed()
    }

    /// Runs a command whose input and output are the returned stream.
    pub async fn stream(&self, command: &str) -> Result<ChannelStream<Msg>, String> {
        Ok(self.exec(command).await?.into_stream())
    }

    /// Asks Linux to listen on `127.0.0.1:<port>` in the network of the
    /// project and to pass every connection to the core.
    pub async fn forward_remote(&self, port: u16) -> Result<(), String> {
        self.0
            .tcpip_forward("127.0.0.1", u32::from(port))
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// A connection to `127.0.0.1:<port>` on the Linux side, in the network
    /// of the logged-in project.
    pub async fn tunnel(&self, port: u16) -> Result<ChannelStream<Msg>, String> {
        let channel = self
            .0
            .channel_open_direct_tcpip("127.0.0.1", u32::from(port), "127.0.0.1", 0)
            .await
            .map_err(|e| e.to_string())?;
        Ok(channel.into_stream())
    }

    pub async fn close(self) -> Result<(), String> {
        self.0
            .disconnect(russh::Disconnect::ByApplication, "", "")
            .await
            .map_err(|e| e.to_string())?;
        // The port is free only after the task of the connection ends; it
        // reports our own disconnection as an error.
        let _ = self.0.await;
        Ok(())
    }
}

/// Agrees with `serve-port` on the start of a new connection. Everything
/// before its answer is a remainder of the previous one; `GO` tells the
/// other side to skip what we repeated while it was not listening.
async fn greet(stream: &mut (impl AsyncRead + AsyncWrite + Unpin)) -> std::io::Result<()> {
    let nonce = format!("{:016x}", random_u64()?);
    let line = format!("BOXMYBOT {nonce}\n");
    loop {
        // A line break first ends whatever the port has left unread.
        stream.write_all(format!("\n{line}").as_bytes()).await?;
        match tokio::time::timeout(Duration::from_secs(1), find(stream, line.as_bytes())).await {
            Ok(found) => {
                found?;
                return stream.write_all(format!("GO {nonce}\n").as_bytes()).await;
            }
            Err(_) => continue,
        }
    }
}

async fn find(stream: &mut (impl AsyncRead + Unpin), line: &[u8]) -> std::io::Result<()> {
    let mut seen = Vec::new();
    while !seen.ends_with(line) {
        seen.push(stream.read_u8().await?);
        if seen.len() > line.len() {
            seen.remove(0);
        }
    }
    Ok(())
}
