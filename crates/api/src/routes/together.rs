//! Several reads asked in one request (card 1296): `GET /api/together?get=<path>&get=<path>…`, each `<path>` one of the
//! API's own as the client writes it (`/projects/shop/tree`, with its own query), and answered with each one's status
//! and body in the order asked.
//!
//! A client opened over a link between two machines asked four things of every project as it started (its files, its
//! tables, its outline and its environments): a hundred requests for twenty-five projects, six at a time as a browser
//! sends them, each waiting the link's time there and back. Asked together they are one.
//!
//! Each is asked of this daemon's own routes as whoever asked them all, already let in (`commands::Within`), so each is
//! answered as it would be alone: held to the same scopes, the same doors (a project whoever asks does not open is not
//! there, decision 0012), refused in the same words. Nothing here decides who may read what. Only reads: a `GET`, never
//! this route itself, and never a stream (the event stream, a file sent in parts), which is answered as refused,
//! unread, to be asked alone.
//!
//! Each is asked at rest (`Principal::at_rest`), as the bot and the runner ask: what is held only while elevated is a
//! person's act done directly, and the record of elevated access writes each by its own address, which a read asked
//! inside this one has none of (`routes::elevated::layer`). So a read that takes elevation, a kept channel one is not
//! in, is refused here in the elevate kind even to a session elevated now, and is asked alone, where it is written down.

use axum::Router;
use axum::body::{Body, HttpBody};
use axum::extract::{Query, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{Method, Request, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use futures_util::StreamExt;
use kernel::{Error, Principal};
use serde_json::json;
use tower::ServiceExt;

use crate::http::ApiResult;
use crate::state::{App, Auth};

/// The most asked in one request.
pub const MOST: usize = 200;
/// How many of them are asked at once.
const AT_ONCE: usize = 32;
/// The most read of what one of them answered.
const LARGEST: usize = 16 * 1024 * 1024;

pub(super) fn routes() -> Router<App> {
    Router::new().route("/together", get(together))
}

async fn together(
    State(app): State<App>,
    Auth(who): Auth,
    Query(said): Query<Vec<(String, String)>>,
) -> ApiResult<Response> {
    let asked: Vec<String> =
        said.into_iter().filter(|(word, _)| word == "get").map(|(_, path)| path).collect();
    if asked.is_empty() {
        return Err(
            Error::invalid("say what is asked: `get=<path>` for each, as `get=/projects/shop/tree`").into()
        );
    }
    if asked.len() > MOST {
        return Err(Error::invalid(format!(
            "{} were asked together, and at most {MOST} are: ask the rest in another",
            asked.len()
        ))
        .into());
    }
    // The routes are put together once for all of them.
    let routes = super::router(app);
    let answers: Vec<Vec<u8>> = futures_util::stream::iter(asked)
        .map(|path| {
            let (routes, who) = (routes.clone(), who.clone());
            async move { one(routes, &who, path).await }
        })
        .buffered(AT_ONCE)
        .collect()
        .await;
    // Each answer as its route wrote it, put in the list as it is: nothing is read into values and written again.
    let mut out = Vec::with_capacity(answers.iter().map(Vec::len).sum::<usize>() + 16);
    out.extend_from_slice(b"{\"answers\":[");
    for (at, answer) in answers.iter().enumerate() {
        if at > 0 {
            out.push(b',');
        }
        out.extend_from_slice(answer);
    }
    out.extend_from_slice(b"]}");
    Ok(([(CONTENT_TYPE, "application/json")], out).into_response())
}

/// Why `path` is not one that is asked together, or nothing where it is.
fn refused(path: &str) -> Option<String> {
    let route = path.split('?').next().unwrap_or_default();
    if !route.starts_with('/') || route.starts_with("//") {
        return Some(format!(
            "`{path}` is not a path of the API: write it as the client does, from `/` after `/api`"
        ));
    }
    if route == "/together" || route.starts_with("/together/") {
        return Some("what is asked together is never asked together again".into());
    }
    None
}

/// `{ "get", "status", "body" }`, written out, with `body` the JSON `written` as it is.
fn answer(path: &str, status: StatusCode, written: &[u8]) -> Vec<u8> {
    let mut out = format!("{{\"get\":{},\"status\":{},\"body\":", json!(path), status.as_u16()).into_bytes();
    out.extend_from_slice(if written.is_empty() { b"null" } else { written });
    out.push(b'}');
    out
}

/// One of them, as its own route answers it: `{ "get", "status", "body" }`, the body nothing where there was none.
async fn one(routes: Router, who: &Principal, path: String) -> Vec<u8> {
    let said = |status: StatusCode, message: String| {
        answer(
            &path,
            status,
            json!({ "error": { "kind": "invalid", "message": message } }).to_string().as_bytes(),
        )
    };
    if let Some(why) = refused(&path) {
        return said(StatusCode::BAD_REQUEST, why);
    }
    let request = Request::builder()
        .method(Method::GET)
        .uri(format!("/api{path}"))
        .header(header::HOST, "localhost")
        .body(Body::empty());
    let mut request = match request {
        Ok(request) => request,
        Err(err) => return said(StatusCode::BAD_REQUEST, format!("`{path}` could not be asked: {err}")),
    };
    // At rest: an elevated read asked in here would go unrecorded (the module's doc).
    request.extensions_mut().insert(crate::commands::Within(who.at_rest()));
    let Ok(response) = routes.oneshot(request).await;
    let status = response.status();
    let json = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|kind| kind.to_str().ok())
        .is_some_and(|kind| kind.starts_with("application/json"));
    match response.body().size_hint().exact() {
        Some(0) => return answer(&path, status, b""),
        // A stream may never end, and what is not JSON is not said here: either is asked alone.
        None => {
            return said(StatusCode::BAD_REQUEST, format!("`{path}` answers with a stream: ask it alone"));
        }
        Some(_) if !json => {
            return said(
                StatusCode::BAD_REQUEST,
                format!("`{path}` answers with what is not JSON: ask it alone"),
            );
        }
        Some(_) => {}
    }
    match axum::body::to_bytes(response.into_body(), LARGEST).await {
        // Held to being JSON, without making anything of it, before it is put among the rest as it is.
        Ok(bytes) if serde_json::from_slice::<serde::de::IgnoredAny>(&bytes).is_ok() => {
            answer(&path, status, &bytes)
        }
        Ok(_) => {
            said(StatusCode::BAD_GATEWAY, format!("`{path}` answered with what is not JSON: ask it alone"))
        }
        Err(_) => said(
            StatusCode::PAYLOAD_TOO_LARGE,
            format!("what `{path}` answers is larger than is answered together: ask it alone"),
        ),
    }
}
