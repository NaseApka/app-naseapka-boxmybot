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
use russh::{Channel, ChannelMsg, ChannelStream};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::store::random_u64;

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

pub struct OnlyHost(PublicKey);

impl client::Handler for OnlyHost {
    type Error = russh::Error;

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

/// One SSH connection, for one user.
pub struct Link(Handle<OnlyHost>);

impl Link {
    /// Wakes the server on the port and logs in as `user`.
    pub async fn open(
        mut stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
        keys: &Keys,
        user: &str,
    ) -> Result<Self, String> {
        greet(&mut stream).await.map_err(|e| e.to_string())?;
        let config = client::Config {
            inactivity_timeout: None,
            preferred: russh::Preferred {
                // Nothing to compress for: the port is memory of one computer.
                compression: Cow::Borrowed(&[russh::compression::NONE]),
                ..russh::Preferred::default()
            },
            ..client::Config::default()
        };
        let host = OnlyHost(keys.host.public_key().clone());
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

    /// Runs a command whose input and output are the returned stream.
    pub async fn stream(&self, command: &str) -> Result<ChannelStream<Msg>, String> {
        Ok(self.exec(command).await?.into_stream())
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
    let line = format!("BUDDY {nonce}\n");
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
