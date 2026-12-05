//! The first door of who opens what (decision 0008, D1): a route whose path names a project answers whoever does not
//! open it as for a project that is not there, one layer before its handler, so that no handler of such a route has
//! to ask. A route names a project by a `{project}` in its path, or by the `{id}` after `/projects`.
//!
//! Who is asking is worked out here once and handed to the handler with the request ([`Known`], read by
//! `state::who`), so that the layer costs nothing a handler would not have done. A request that says nobody is let
//! through: its handler refuses it as it always did.

use axum::extract::{MatchedPath, Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use kernel::{Error, Principal};

use crate::http::ApiError;
use crate::state::App;

/// Who a request is from, as the layer found them: read by `state::who` instead of asking again.
#[derive(Clone)]
pub struct Known(pub Principal);

/// The project a route's path names, from what it was matched as and what was asked: the `{project}` in it, or the
/// `{id}` after `/projects`.
pub fn named(route: &str, path: &str) -> Option<String> {
    let route = route.strip_prefix("/api").unwrap_or(route);
    let path = path.strip_prefix("/api").unwrap_or(path);
    let (route, path): (Vec<&str>, Vec<&str>) = (route.split('/').collect(), path.split('/').collect());
    route.iter().zip(&path).enumerate().find_map(|(at, (part, said))| {
        let names = *part == "{project}" || (*part == "{id}" && at > 0 && route[at - 1] == "projects");
        names.then(|| said.to_string())
    })
}

/// Answers whoever does not open the project a route names as for one that is not there (D1).
pub async fn layer(State(app): State<App>, request: Request, next: Next) -> Response {
    let route = request.extensions().get::<MatchedPath>().map(|at| at.as_str().to_string());
    let Some(project) = route.and_then(|route| named(&route, request.uri().path())) else {
        return next.run(request).await;
    };
    let (mut parts, body) = request.into_parts();
    let Ok(who) = crate::state::who(&parts, &app).await else {
        return next.run(Request::from_parts(parts, body)).await;
    };
    if !who.opens(&project) {
        return ApiError(Error::not_found(format!("there is no project `{project}`"))).into_response();
    }
    parts.extensions.insert(Known(who));
    next.run(Request::from_parts(parts, body)).await
}
