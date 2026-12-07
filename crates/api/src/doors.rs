//! The first doors of who opens what (decision 0012, D1 and D5): a route whose path names a project answers whoever
//! does not open it as for a project that is not there, and one whose path names a page whoever does not open its
//! place as for a page that is not there, one layer before its handler, so that no handler of such a route has to ask.
//! A route names a project by a `{project}` in its path, or by the `{id}` after `/projects`; a page by the `{id}` after
//! `/pages`.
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

/// The project a request's path named, put on its answer: what the record of elevated access is kept by
/// (`routes::elevated`, card 1058), read outside the router, where the route it matched is not known.
#[derive(Clone)]
pub struct Named(pub String);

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

/// The page a route's path names: the `{id}` after `/pages`.
pub fn page_named(route: &str, path: &str) -> Option<String> {
    let route = route.strip_prefix("/api").unwrap_or(route);
    let path = path.strip_prefix("/api").unwrap_or(path);
    let (route, path): (Vec<&str>, Vec<&str>) = (route.split('/').collect(), path.split('/').collect());
    (route.get(1) == Some(&"pages") && route.get(2) == Some(&"{id}"))
        .then(|| path.get(2).map(|said| percent(said)))
        .flatten()
}

/// The card or the record a route's path names: the `{id}` after `/board/items`, or after `/records`.
pub fn row_named(route: &str, path: &str) -> Option<(bool, String)> {
    let route = route.strip_prefix("/api").unwrap_or(route);
    let path = path.strip_prefix("/api").unwrap_or(path);
    let (route, path): (Vec<&str>, Vec<&str>) = (route.split('/').collect(), path.split('/').collect());
    match (route.get(1), route.get(2), route.get(3)) {
        (Some(&"board"), Some(&"items"), Some(&"{id}")) => path.get(3).map(|said| (true, percent(said))),
        (Some(&"records"), Some(&"{id}"), _) => path.get(2).map(|said| (false, percent(said))),
        _ => None,
    }
}

/// The form a route's path names: the `{form}` after `/forms`.
fn form_named(route: &str, path: &str) -> Option<String> {
    let route = route.strip_prefix("/api").unwrap_or(route);
    let path = path.strip_prefix("/api").unwrap_or(path);
    let (route, path): (Vec<&str>, Vec<&str>) = (route.split('/').collect(), path.split('/').collect());
    if route.get(1) != Some(&"forms") {
        return None;
    }
    let at = route.iter().position(|part| *part == "{form}")?;
    path.get(at).map(|said| percent(said))
}

/// A part of a path as it was written, its `%xx` read.
fn percent(said: &str) -> String {
    let bytes = said.as_bytes();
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
            (one, _, _) => {
                out.push(one);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Answers whoever does not open the project a route names as for one that is not there (D1), whoever does not open
/// the place of the page it names as for a page that is not there (D5), and whoever does not open where the card or the
/// record it names is as for one that is not there (D2).
pub async fn layer(State(app): State<App>, request: Request, next: Next) -> Response {
    let route = request.extensions().get::<MatchedPath>().map(|at| at.as_str().to_string());
    let path = request.uri().path().to_string();
    let project = route.as_deref().and_then(|route| named(route, &path));
    let page = route.as_deref().and_then(|route| page_named(route, &path));
    let row = route.as_deref().and_then(|route| row_named(route, &path));
    if project.is_none() && page.is_none() && row.is_none() {
        return next.run(request).await;
    }
    let named = project.clone();
    let (mut parts, body) = request.into_parts();
    let Ok(who) = crate::state::who(&parts, &app).await else {
        return next.run(Request::from_parts(parts, body)).await;
    };
    if let Some(project) = project
        && !who.opens(&project)
    {
        // A form's every miss is its one sentence, a project not there among them (card 926, S6): one not opened
        // is told it too, so that the form's door and this one are never told apart.
        if let Some(form) = route.as_deref().and_then(|route| form_named(route, &path)) {
            return ApiError(forms::not_here(&form)).into_response();
        }
        return ApiError(Error::not_found(format!("there is no project `{project}`"))).into_response();
    }
    if let Some(page) = page
        && !who.opens.every()
    {
        // Found as the factory finds it, and held to its place: one that is not found is the handler's to say so.
        let topics = topics::Topics::new(app.journal.clone(), app.studio.clone(), None);
        if let Ok(found) = topics.find(&page, &Principal::system()).await
            && !who.opens.row_opened(kernel::place::FACTORY, kernel::topics::TOPICS, &found.data)
        {
            let cli = brand::CLI;
            return ApiError(Error::not_found(format!(
                "there is no page `{page}`: `{cli} page list` says which there are"
            )))
            .into_response();
        }
    }
    if let Some((card, id)) = row
        && !who.opens.every()
        && let Ok((table, record)) = app.studio.collections.record(&id).await
        && !who.opens.row_opened(&table.project, &table.name, &record.data)
    {
        let said =
            if card { format!("there is no card `{id}`") } else { format!("there is no record `{id}`") };
        return ApiError(Error::not_found(said)).into_response();
    }
    parts.extensions.insert(Known(who));
    let mut answer = next.run(Request::from_parts(parts, body)).await;
    if let Some(project) = named {
        answer.extensions_mut().insert(Named(project));
    }
    answer
}
