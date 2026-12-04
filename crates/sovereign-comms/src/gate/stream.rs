//! The stream the gate hands out. The TLS connection itself stays with the gate, in a relay task
//! the persona's session holds, so that ending the session ends the connection (LG2); each read on
//! the handed-out side is bounded (LG5).

use std::fmt;
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, DuplexStream, ReadBuf};
use tokio::net::TcpStream;
use tokio::task::AbortHandle;
use tokio::time::Sleep;
use tokio_rustls::client::TlsStream;

const RELAY_BUFFER: usize = 64 * 1024;

/// A connection the gate let through: TLS, both validations passed.
pub struct GateStream {
    inner: DuplexStream,
    read_bound: Duration,
    waiting: Option<Pin<Box<Sleep>>>,
}

impl fmt::Debug for GateStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GateStream").finish_non_exhaustive()
    }
}

/// Starts the relay between the TLS connection and the stream handed out.
pub(crate) fn relay(mut tls: TlsStream<TcpStream>, read_bound: Duration) -> (GateStream, AbortHandle) {
    let (ours, theirs) = tokio::io::duplex(RELAY_BUFFER);
    let task = tokio::spawn(async move {
        let mut theirs = theirs;
        let _ = tokio::io::copy_bidirectional(&mut tls, &mut theirs).await;
    });
    (GateStream { inner: ours, read_bound, waiting: None }, task.abort_handle())
}

impl AsyncRead for GateStream {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let this = &mut *self;
        match Pin::new(&mut this.inner).poll_read(cx, buf) {
            Poll::Ready(r) => {
                this.waiting = None;
                Poll::Ready(r)
            }
            Poll::Pending => {
                let bound = this.read_bound;
                let sleep = this.waiting.get_or_insert_with(|| Box::pin(tokio::time::sleep(bound)));
                match sleep.as_mut().poll(cx) {
                    Poll::Ready(()) => {
                        this.waiting = None;
                        Poll::Ready(Err(io::Error::new(io::ErrorKind::TimedOut, "the mail server stopped answering")))
                    }
                    Poll::Pending => Poll::Pending,
                }
            }
        }
    }
}

impl AsyncWrite for GateStream {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}
