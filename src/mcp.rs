//! MCP server in the core (SPEC.md §Místní MCP server). Connectors come
//! through the core's pipe, so no network port is opened and only the
//! signed-in user gets in.

use std::future::{Future, poll_fn};
use std::ops::RangeInclusive;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::pin;
use std::sync::Mutex;
use std::task::Poll;
use std::time::Duration;

use rmcp::{ErrorData, ServerHandler, ServiceExt};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream};
use tokio::runtime::{Handle, Runtime};
use tokio::sync::watch;

use crate::i18n::{tr, tr_args};
use crate::ipc::{Connector, Message, Receiver, Sender};
use crate::logbook::{self, Component};

/// Protocol between the connector and the core, sent by the connector. Raise
/// it only when the messages around MCP change, not for new tools.
pub const PROTOCOL: u32 = 1;
/// A copied connector may be older than the core (SPEC.md §Další binárky).
const SUPPORTED: RangeInclusive<u32> = 1..=PROTOCOL;

/// The core waits 5 seconds for the background work.
const STOP_TIMEOUT: Duration = Duration::from_secs(4);
const BUFFER: usize = 64 * 1024;

type Session = Box<dyn Fn(DuplexStream, watch::Receiver<bool>) + Send + Sync>;

/// Runs the sessions. Its runtime is the only one in the process; the app
/// starts its own asynchronous work through `handle`.
pub struct Host {
    runtime: Mutex<Option<Runtime>>,
    handle: Handle,
    start_session: Session,
    stop: watch::Sender<bool>,
    /// Whether the welcome screen is passed (`ui/R11`).
    setup_finished: fn() -> bool,
    /// Open connections of connectors (`ui/R6`, `ui/R13`).
    connected: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl Host {
    /// Without the welcome screen, for tests of the connection.
    pub fn without_setup_check(mut self) -> Self {
        self.setup_finished = || true;
        self
    }

    pub fn start<S: ServerHandler + Clone>(server: S) -> Result<Self, String> {
        Self::start_with(move || server.clone())
    }

    /// `make` gives the server of every new session.
    pub fn start_with<S: ServerHandler>(
        make: impl Fn() -> S + Send + Sync + 'static,
    ) -> Result<Self, String> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| tr_args("mcp-failed", &[("reason", e.to_string().into())]))?;
        let handle = runtime.handle().clone();
        let spawner = handle.clone();
        Ok(Self {
            runtime: Mutex::new(Some(runtime)),
            handle,
            start_session: Box::new(move |stream, stop| {
                spawner.spawn(session(make(), stream, stop));
            }),
            stop: watch::Sender::new(false),
            setup_finished: crate::store::setup_finished,
            connected: Default::default(),
        })
    }

    pub fn handle(&self) -> &Handle {
        &self.handle
    }

    /// Answers a connector and serves its agent on background threads.
    pub fn attach(&self, connector: Connector) {
        let Connector {
            sender,
            receiver,
            version,
            protocol,
        } = connector;
        if *self.stop.borrow() {
            return;
        }
        // Nothing reaches the projects before the welcome screen (`ui/R11`).
        let answer = if !(self.setup_finished)() {
            Message::ConnectorRejected {
                reason: SETUP_PENDING.to_owned(),
            }
        } else if SUPPORTED.contains(&protocol) {
            Message::ConnectorAccepted
        } else {
            Message::ConnectorRejected {
                reason: tr_args(
                    "connector-unsupported",
                    &[
                        ("connector", version.as_str().into()),
                        ("app", crate::VERSION.into()),
                    ],
                ),
            }
        };
        if let Err(e) = sender.send(&answer) {
            crate::events::error("mcp", "answer-connector-failed")
                .io(&e)
                .send();
            return;
        }
        if answer != Message::ConnectorAccepted {
            let code = if (self.setup_finished)() {
                "mcp/unsupported_connector"
            } else {
                "mcp/setup_pending"
            };
            logbook::event(Component::Mcp, "connector_rejected")
                .version("connector_version", &version)
                .result(Err(code))
                .log();
            return;
        }
        let (ours, theirs) = tokio::io::duplex(BUFFER);
        (self.start_session)(theirs, self.stop.subscribe());
        self.bridge(sender, receiver, ours);
    }

    /// The pipe is blocking, the MCP library asynchronous.
    /// Agents connected now.
    pub fn connected(&self) -> usize {
        self.connected.load(std::sync::atomic::Ordering::Relaxed)
    }

    fn bridge(&self, sender: Sender, mut receiver: Receiver, stream: DuplexStream) {
        let (from_server, mut to_server) = tokio::io::split(stream);
        let handle = self.handle.clone();
        let connected = self.connected.clone();
        connected.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        crate::pulse::changed();
        std::thread::spawn(move || {
            loop {
                match receiver.receive_line() {
                    Ok(Some(line)) => {
                        if handle
                            .block_on(to_server.write_all(line.as_bytes()))
                            .is_err()
                        {
                            break; // the session has ended
                        }
                    }
                    Ok(None) => break,
                    Err(e) => {
                        crate::events::error("mcp", "read-connector-failed")
                            .io(&e)
                            .send();
                        break;
                    }
                }
            }
            // The server must see the end of its input.
            let _ = handle.block_on(to_server.shutdown());
            connected.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
            crate::pulse::changed();
        });
        let handle = self.handle.clone();
        std::thread::spawn(move || {
            let mut from_server = BufReader::new(from_server);
            let mut line = String::new();
            loop {
                line.clear();
                match handle.block_on(from_server.read_line(&mut line)) {
                    Ok(0) => break,
                    Ok(_) => {
                        if sender.send_line(&line).is_err() {
                            return; // the reader thread ends the session
                        }
                    }
                    Err(e) => {
                        crate::events::error("mcp", "read-server-failed")
                            .io(&e)
                            .send();
                        break;
                    }
                }
            }
            // The other thread still holds the pipe open: say that it is over.
            let _ = sender.send(&Message::Quit);
        });
    }

    /// Closes the sessions and cancels unfinished calls. Blocks.
    pub fn stop(&self) {
        self.stop.send_replace(true);
        let Some(runtime) = self.runtime.lock().unwrap().take() else {
            return;
        };
        // Sessions hold a receiver each until they end.
        let closed = runtime
            .block_on(async { tokio::time::timeout(STOP_TIMEOUT, self.stop.closed()).await });
        if closed.is_err() {
            crate::events::error("mcp", "stop-timeout")
                .detail(tr("mcp-stop-timeout"))
                .send();
        }
        runtime.shutdown_background();
    }
}

/// Turns a panic of a tool into an error. The library would leave the agent
/// waiting for an answer forever.
pub async fn guard<T>(call: impl Future<Output = Result<T, ErrorData>>) -> Result<T, ErrorData> {
    let mut call = pin!(call);
    poll_fn(
        |cx| match catch_unwind(AssertUnwindSafe(|| call.as_mut().poll(cx))) {
            Ok(poll) => poll,
            // The panic hook has already logged the reason.
            Err(_) => Poll::Ready(Err(ErrorData::internal_error(tr("mcp-tool-failed"), None))),
        },
    )
    .await
}

async fn stopped(stop: &mut watch::Receiver<bool>) {
    // An error means that the host is gone, which is a stop too.
    let _ = stop.wait_for(|stop| *stop).await;
}

async fn session<S: ServerHandler>(
    server: S,
    stream: DuplexStream,
    mut stop: watch::Receiver<bool>,
) {
    let starting = server.serve(stream);
    let running = tokio::select! {
        started = starting => match started {
            Ok(running) => running,
            Err(e) => {
                crate::events::error("mcp", "session-start-failed").detail(e).send();
                return;
            }
        },
        () = stopped(&mut stop) => return,
    };
    let cancel = running.cancellation_token();
    let waiting = running.waiting();
    tokio::pin!(waiting);
    let ended = tokio::select! {
        ended = &mut waiting => ended,
        () = stopped(&mut stop) => {
            cancel.cancel();
            waiting.await
        }
    };
    if let Err(e) = ended {
        crate::events::error("mcp", "session-failed")
            .detail(e)
            .send();
    }
}

/// The agent's error before the welcome screen is passed (`ui/R11`).
pub const SETUP_PENDING: &str = "BoxMyBot is waiting for the user to finish setup in its window.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panic_in_a_tool_is_an_error_for_the_agent() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let call = guard::<()>(async { panic!("expected in the test") });
        let result = runtime.block_on(call);
        assert_eq!(result.unwrap_err().message, tr("mcp-tool-failed"));
    }
}
