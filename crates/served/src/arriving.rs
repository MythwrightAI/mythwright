//! A daemon answers while a copy of another factory is put in place for
//! it to start from.
//!
//! A factory started from a copy (`up --from`) has the copy put in place
//! before it is a factory (`folders::arrival`): for one whose journals have
//! grown to many gigabytes that is minutes of copying, with no database yet
//! to answer anything from. It listens first, as every start does
//! (`api::Node::start`), and until the copy is in place every request is
//! answered at once, refused as unavailable with how far it has come
//! ([`answering`]), which `status` prints: nothing waits on a connection
//! nobody takes.
//!
//! Only answered: whoever may stop it is whoever has its terminal or its
//! process, since until its database is in place there is nobody to sign
//! in as.

use std::future::Future;
use std::sync::Arc;

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use kernel::{Error, Result};
use serde_json::json;
use tokio::net::TcpListener;

/// What is said of how far it has come, asked again for each request.
pub type Said = Arc<dyn Fn() -> String + Send + Sync>;

/// Does `work`, answering each request at `listener` meanwhile with what
/// `said` says then; and once `work` is done, has answered everything it
/// took and leaves `listener` to whatever serves it next.
pub async fn answering<T>(listener: &TcpListener, said: Said, work: impl Future<Output = T>) -> Result<T> {
    let interim = TcpListener::from_std(beside(listener)?)
        .map_err(|err| Error::unavailable(format!("cannot answer while the copy is put in place: {err}")))?;
    let router = Router::new().fallback(move || {
        let said = said.clone();
        async move { refused(&said()) }
    });
    let (done, over) = tokio::sync::oneshot::channel::<()>();
    let serving = tokio::spawn(async move {
        let _ = axum::serve(interim, router)
            .with_graceful_shutdown(async move {
                let _ = over.await;
            })
            .await;
    });
    let out = work.await;
    let _ = done.send(());
    let _ = serving.await;
    Ok(out)
}

fn refused(said: &str) -> Response {
    let body = json!({ "error": { "kind": "unavailable", "message": said }, "arriving": true });
    (StatusCode::SERVICE_UNAVAILABLE, Json(body)).into_response()
}

/// A second handle on what `listener` listens with, which takes the
/// connections that come while it is served and none after it is let go.
fn beside(listener: &TcpListener) -> Result<std::net::TcpListener> {
    let cannot = |err: std::io::Error| {
        Error::unavailable(format!("cannot answer while the copy is put in place: {err}"))
    };
    #[cfg(unix)]
    let handle = std::os::fd::AsFd::as_fd(listener).try_clone_to_owned().map_err(cannot)?;
    #[cfg(windows)]
    let handle = std::os::windows::io::AsSocket::as_socket(listener).try_clone_to_owned().map_err(cannot)?;
    let held = std::net::TcpListener::from(handle);
    held.set_nonblocking(true).map_err(cannot)?;
    Ok(held)
}
