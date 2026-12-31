//! A serial port of the emulator that is always read (U-114). On Windows QEMU
//! writes to the socket of a port and waits in its main loop until the
//! core takes the bytes. A connection of the core that waits to write to the
//! same port then never reads, QEMU never reads either, and the whole Linux
//! stops. Here a task reads the port all the time into a buffer, so a write
//! of QEMU always ends.

#![cfg_attr(not(windows), allow(dead_code))]

use std::collections::VecDeque;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, ReadBuf, ReadHalf, WriteHalf};

/// Past this many unread bytes the task waits for the reader; before that the
/// emulator never waits for the core.
const LIMIT: usize = 64 << 20;

#[derive(Default)]
struct Read {
    bytes: VecDeque<u8>,
    /// The end of the port, or why reading it failed.
    end: Option<std::io::Result<()>>,
    reader: Option<Waker>,
    pump: Option<Waker>,
}

struct Shared<T> {
    read: Mutex<Read>,
    write: Mutex<WriteHalf<T>>,
}

/// Clones use the same port.
pub struct PumpedPort<T>(Arc<Shared<T>>);

impl<T> Clone for PumpedPort<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

fn lock<V>(m: &Mutex<V>) -> std::sync::MutexGuard<'_, V> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl<T: AsyncRead + AsyncWrite + Send + 'static> PumpedPort<T> {
    /// Starts reading `port` on the current runtime.
    pub fn start(port: T) -> Self {
        let (from, to) = tokio::io::split(port);
        let shared = Arc::new(Shared {
            read: Mutex::default(),
            write: Mutex::new(to),
        });
        tokio::spawn(pump(from, Arc::downgrade(&shared)));
        Self(shared)
    }
}

async fn pump<T: AsyncRead>(mut from: ReadHalf<T>, shared: std::sync::Weak<Shared<T>>) {
    let mut buffer = vec![0; 64 << 10];
    loop {
        // Wait while the reader is far behind.
        std::future::poll_fn(|cx| {
            let Some(shared) = shared.upgrade() else {
                return Poll::Ready(());
            };
            let mut read = lock(&shared.read);
            if read.bytes.len() < LIMIT {
                Poll::Ready(())
            } else {
                read.pump = Some(cx.waker().clone());
                Poll::Pending
            }
        })
        .await;
        let got = from.read(&mut buffer).await;
        let Some(shared) = shared.upgrade() else {
            return;
        };
        let mut read = lock(&shared.read);
        let done = match got {
            Ok(0) => {
                read.end = Some(Ok(()));
                true
            }
            Ok(n) => {
                read.bytes.extend(&buffer[..n]);
                false
            }
            Err(e) => {
                read.end = Some(Err(e));
                true
            }
        };
        if let Some(waker) = read.reader.take() {
            waker.wake();
        }
        if done {
            return;
        }
    }
}

impl<T: AsyncRead + AsyncWrite> AsyncRead for PumpedPort<T> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let mut read = lock(&self.0.read);
        if !read.bytes.is_empty() {
            let n = buf.remaining().min(read.bytes.len());
            let (a, b) = read.bytes.as_slices();
            let first = n.min(a.len());
            buf.put_slice(&a[..first]);
            buf.put_slice(&b[..n - first]);
            read.bytes.drain(..n);
            if let Some(waker) = read.pump.take() {
                waker.wake();
            }
            return Poll::Ready(Ok(()));
        }
        match &read.end {
            Some(Ok(())) => Poll::Ready(Ok(())),
            Some(Err(e)) => Poll::Ready(Err(std::io::Error::new(e.kind(), e.to_string()))),
            None => {
                read.reader = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

impl<T: AsyncRead + AsyncWrite> AsyncWrite for PumpedPort<T> {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut *lock(&self.0.write)).poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut *lock(&self.0.write)).poll_flush(cx)
    }

    /// The end of one connection must not close the port.
    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;

    /// The other end writes much more than a pipe holds while nobody reads
    /// the port; its writes end anyway, and everything arrives in order.
    #[tokio::test]
    async fn the_other_end_never_waits_for_the_reader() {
        let (ours, mut theirs) = tokio::io::duplex(4096);
        let mut port = PumpedPort::start(ours);
        let data: Vec<u8> = (0..1_000_000u32).map(|i| (i % 251) as u8).collect();
        tokio::time::timeout(std::time::Duration::from_secs(10), theirs.write_all(&data))
            .await
            .expect("the write waited for the reader")
            .unwrap();
        drop(theirs);
        let mut got = Vec::new();
        port.read_to_end(&mut got).await.unwrap();
        assert_eq!(got, data);
    }

    /// Writing goes on while the other end writes too (the deadlock of U-114).
    #[tokio::test]
    async fn both_ends_write_at_once() {
        let (ours, theirs) = tokio::io::duplex(4096);
        let mut port = PumpedPort::start(ours);
        let (mut their_read, mut their_write) = tokio::io::split(theirs);
        let block = vec![7u8; 500_000];
        let theirs_writes = {
            let block = block.clone();
            tokio::spawn(async move { their_write.write_all(&block).await })
        };
        // The other end reads only after its own write has ended.
        tokio::time::timeout(std::time::Duration::from_secs(10), theirs_writes)
            .await
            .expect("deadlock")
            .unwrap()
            .unwrap();
        let reading = tokio::spawn(async move {
            let mut got = vec![0; 500_000];
            their_read.read_exact(&mut got).await.map(|_| got)
        });
        port.write_all(&block).await.unwrap();
        assert_eq!(reading.await.unwrap().unwrap(), block);
        let mut got = vec![0; 500_000];
        port.read_exact(&mut got).await.unwrap();
        assert_eq!(got, block);
    }

    #[tokio::test]
    async fn shutdown_keeps_the_port() {
        let (ours, mut theirs) = tokio::io::duplex(64);
        let mut port = PumpedPort::start(ours);
        port.shutdown().await.unwrap();
        port.write_all(b"ok").await.unwrap();
        let mut got = [0; 2];
        theirs.read_exact(&mut got).await.unwrap();
        assert_eq!(&got, b"ok");
    }
}
