//! What is asked is done whole, whether or not whoever asked stays to read
//! the answer.
//!
//! A request is served in the task of its connection, and a connection
//! that closes takes that task's work with it. A caller that sent a
//! request whole and closed the connection at once found nothing done,
//! with nothing said (no event, no run, no row), and could not tell that
//! from a request that was done and whose answer it lost; nor could one
//! that sent it again by its key.
//!
//! So a request that may change anything is done in a task of its own
//! ([`layer`]), and the connection waits for that task's answer without
//! holding its work: a caller that leaves loses the answer, never what it
//! asked for. What it asked is then as if it had waited (an event, a run,
//! a row, read as any other), and sending it again by the same key finds
//! it there. A request not sent whole is not begun, since its body cannot
//! be read. Reads are served where they are: a read nobody waits for is
//! nothing lost, and a stream of events ends with its reader.
//!
//! That task is begun the first time the request is looked at, and the
//! server looks for the end of a connection before it looks at a request
//! that came with it: a connection closed at once was found closed, and
//! the request dropped, before anything of it ran. So the end of what a
//! connection sends is told to the server one look late ([`Later`]): the
//! request that came before it is looked at first, and its task begun.
//! [`serve`] answers on connections read so, each request knowing where it
//! came from, as the daemon's routes read it (`served::came`).

use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::task::{Context, Poll};

use axum::Router;
use axum::extract::Request;
use axum::http::{Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::serve::ListenerExt;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};

/// Whether a request may change anything: any but a read.
fn changes(request: &Request) -> bool {
    !matches!(*request.method(), Method::GET | Method::HEAD | Method::OPTIONS)
}

/// Does a request that may change anything in a task of its own, which
/// goes on to its end whether or not its connection does. Outside every
/// other layer, since any of them may wait. What is said inside the chain
/// of the event that asked (`kernel::chain`) is carried into the task, so
/// that a round of requests is still known for one.
pub async fn layer(request: Request, next: Next) -> Response {
    if !changes(&request) {
        return next.run(request).await;
    }
    let chain = kernel::chain::current();
    let done = tokio::spawn(kernel::chain::within(chain, next.run(request)));
    match done.await {
        Ok(answer) => answer,
        // A route that panicked goes on as it would have where it was.
        Err(err) if err.is_panic() => std::panic::resume_unwind(err.into_panic()),
        // Only as the daemon itself ends.
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "the daemon is stopping").into_response(),
    }
}

/// A connection whose end is told one look late: the first read that finds
/// it ended says there is nothing yet, and asks to be looked at again at
/// once, so that what the server does between two reads (looking at the
/// request that came) is done first. Every read after that is told.
pub struct Later {
    io: TcpStream,
    told_late: bool,
}

impl AsyncRead for Later {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let room = buf.remaining();
        let before = buf.filled().len();
        let read = Pin::new(&mut self.io).poll_read(cx, buf);
        let ended = matches!(read, Poll::Ready(Ok(()))) && room > 0 && buf.filled().len() == before;
        if ended && !self.told_late {
            self.told_late = true;
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        read
    }
}

impl AsyncWrite for Later {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.io).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.io).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.io).poll_shutdown(cx)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.io).poll_write_vectored(cx, bufs)
    }

    fn is_write_vectored(&self) -> bool {
        self.io.is_write_vectored()
    }
}

/// Where the daemon listens, each connection read as [`Later`].
pub struct Listening(pub TcpListener);

impl axum::serve::Listener for Listening {
    type Io = Later;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Later, SocketAddr) {
        let (io, addr) = axum::serve::Listener::accept(&mut self.0).await;
        (Later { io, told_late: false }, addr)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.0.local_addr()
    }
}

/// Answers `router` on `listener` until the task it is in is ended, each
/// request knowing where its connection came from, as `served::came` reads.
pub async fn serve(listener: TcpListener, router: Router) -> io::Result<()> {
    let listening = Listening(listener).tap_io(|_: &mut Later| {});
    axum::serve(listening, router.into_make_service_with_connect_info::<SocketAddr>()).await
}
