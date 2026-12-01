//! A folder served as plain files: the program a static site's builder
//! hosts (`site serve`, `behaviours::builders`), as the store program is
//! hosted, so that a site is served wherever the factory runs with nothing
//! more installed.
//!
//! It reads and never writes. A path names a file inside the folder, held
//! there as the client's own files are (`client::within`: no `..`, no
//! drive, no link out of it); a folder's address is its `index.html`; and
//! a path that is nothing is the folder's `404.html` where it has one.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use kernel::{Error, Result};
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::client::{content_type, within};

/// A folder that is being served.
pub struct FolderServer {
    pub addr: SocketAddr,
    stop: oneshot::Sender<()>,
    served: JoinHandle<()>,
}

impl FolderServer {
    /// Serves `folder` at `listen`, or says why it cannot.
    pub async fn start(folder: &Path, listen: SocketAddr) -> Result<FolderServer> {
        if !folder.is_dir() {
            return Err(Error::not_found(format!(
                "there is no folder {} to serve: build what makes it first, or say the folder it is",
                folder.display()
            )));
        }
        let listener = TcpListener::bind(listen)
            .await
            .map_err(|err| Error::unavailable(format!("cannot listen on {listen}: {err}")))?;
        let addr = listener.local_addr()?;
        let router = Router::new().fallback(file).with_state(folder.to_path_buf());
        let (stop, stopped) = oneshot::channel::<()>();
        let served = tokio::spawn(async move {
            let _ = axum::serve(listener, router)
                .with_graceful_shutdown(async {
                    let _ = stopped.await;
                })
                .await;
        });
        Ok(FolderServer { addr, stop, served })
    }

    /// Where it answers.
    pub fn url(&self) -> String {
        format!("http://{}", self.addr)
    }

    /// Stops serving, and returns when nothing answers any more.
    pub async fn stop(self) {
        let _ = self.stop.send(());
        let _ = self.served.await;
    }
}

/// The file a path names: itself, a folder's `index.html`, or else the
/// folder's `404.html` under the status that says nothing is there.
async fn file(State(root): State<PathBuf>, uri: Uri) -> Response {
    let asked = uri.path().trim_start_matches('/').trim_end_matches('/');
    let asked = percent_decoded(asked);
    let page = |name: &str| match asked.is_empty() {
        true => name.to_string(),
        false => format!("{asked}/{name}"),
    };
    let found = within(&root, &asked).or_else(|| within(&root, &page("index.html")));
    match found {
        Some(path) => sent(StatusCode::OK, &path).await,
        None => match within(&root, "404.html") {
            Some(path) => sent(StatusCode::NOT_FOUND, &path).await,
            None => (StatusCode::NOT_FOUND, "Nothing is here.").into_response(),
        },
    }
}

async fn sent(status: StatusCode, path: &Path) -> Response {
    match tokio::fs::read(path).await {
        Ok(bytes) => (status, [(header::CONTENT_TYPE, content_type(path))], bytes).into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "Nothing is here.").into_response(),
    }
}

/// A path as it was written before it was put into an address: `%20` is a space.
fn percent_decoded(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = |one: u8| (one as char).to_digit(16);
        match (bytes[at], bytes.get(at + 1).copied().and_then(hex), bytes.get(at + 2).copied().and_then(hex))
        {
            (b'%', Some(high), Some(low)) => {
                out.push((high * 16 + low) as u8);
                at += 3;
            }
            (one, ..) => {
                out.push(one);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
