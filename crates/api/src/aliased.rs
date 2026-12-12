//! The ids projects had, answering for them at the doors for as long as
//! the factory keeps an alias (`projects::aliases`): a command, a script,
//! a request of the API and a link that still say an old id are answered
//! as for the id the project has now, with nothing asked of a route.
//!
//! Before any route is matched, a request that names a project by an old
//! id that still answers is made to name it by its id: where a route names
//! a project in its path (the part after `/api/<family>/` that is a
//! `{project}`, or the `{id}` after `/projects`, as `doors` reads it), in
//! `?project=`, in a JSON body's `project`, in the topic a script says
//! (`/api/emit/<topic>`, `/in/<key>/<topic>`, where a word of the topic is
//! the old id: what the scopes of its keys were carried to); and a link of
//! the client's (`/<id>/…`), or a library's, page's or site's, is sent on
//! to where it is now. While no old id answers, nothing is read of a
//! request at all. Where a route names something else at that place in
//! its path (a channel, a page), it is left as it is.
//!
//! How long an old id answers is the factory owner's to say
//! (`GET`/`PUT /api/project-aliases`, `mw project aliases --days N`).

use axum::Json;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, StatusCode, Uri, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

/// The families of the API whose next part names a project.
const NAMED: &[&str] =
    &["board", "collections", "conductors", "fills", "forms", "live", "otlp", "projects", "sites"];
/// The pages served beside the API whose next part names a project.
const SERVED: &[&str] = &["library", "pages", "sites"];
/// The most of a body that is read for the project it names: more is let through as it came.
const MOST_READ: usize = 1024 * 1024;

pub fn routes() -> Router<App> {
    Router::new().route("/project-aliases", get(listed).put(kept))
}

/// The ids projects had, and how many days one answers.
async fn listed(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("projects:read")?;
    let mut aliases = app.studio.projects.aliases();
    aliases.retain(|alias| who.opens(&alias.project));
    Ok(Json(json!({ "days": app.studio.projects.alias_days(), "aliases": aliases })))
}

/// Says how many days an old id answers: `{ "days": 30 }`, the factory owner's to say.
async fn kept(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let days =
        body.get("days").and_then(Value::as_u64).and_then(|days| u32::try_from(days).ok()).ok_or_else(
            || kernel::Error::invalid("`days` is needed: how many days an old id answers, a whole number"),
        )?;
    let days = app.studio.projects.keep_aliases_for(days, &who).await?;
    Ok(Json(json!({ "days": days, "aliases": app.studio.projects.aliases() })))
}

/// Has a request that names a project by an old id name it by its id, or
/// sends a link on to where it is now (see the module's words).
pub async fn layer(State(app): State<App>, request: Request, next: Next) -> Response {
    let projects = &app.studio.projects;
    if !projects.any_alias_answers() {
        return next.run(request).await;
    }
    let now = |id: &str| projects.named_now(id);
    let (mut parts, body) = request.into_parts();
    let path = parts.uri.path().to_string();
    let segments: Vec<&str> = path.split('/').collect();
    let api = segments.get(1) == Some(&"api");
    let mut carried: Vec<String> = segments.iter().map(|segment| segment.to_string()).collect();
    let mut changed = false;
    let at = if api { 2 } else { 1 };
    let family = segments.get(at).copied().unwrap_or_default();
    let named = if api { NAMED.contains(&family) } else { SERVED.contains(&family) };
    if named && let Some(project) = segments.get(at + 1).and_then(|said| now(said)) {
        carried[at + 1] = project;
        changed = true;
    }
    // A topic a script says, whose words are what its key's scopes were carried to.
    let topic_at = match (api, family, segments.len()) {
        (true, "emit", 4) => Some(3),
        (false, "in", 4) => Some(3),
        _ => None,
    };
    if let Some(topic_at) = topic_at {
        let topic = topic_carried(segments[topic_at], &now);
        if topic != segments[topic_at] {
            carried[topic_at] = topic;
            changed = true;
        }
    }
    // A link of the client's, or a page served beside the API, is sent on to where it is now.
    let link = !api && (named || (segments.len() > 1 && now(segments[1]).is_some()));
    if link && !named {
        carried[1] = now(segments[1]).unwrap_or_default();
        changed = true;
    }
    let query = parts.uri.query().map(|query| query_carried(query, &now));
    let query_changed = query.as_ref().is_some_and(|(_, changed)| *changed);
    if link && changed && matches!(parts.method, Method::GET | Method::HEAD) {
        let mut to = carried.join("/");
        if let Some((query, _)) = &query {
            to = format!("{to}?{query}");
        }
        let mut answer = StatusCode::PERMANENT_REDIRECT.into_response();
        if let Ok(to) = HeaderValue::from_str(&to) {
            answer.headers_mut().insert(header::LOCATION, to);
        }
        return answer;
    }
    if changed || query_changed {
        let mut to = carried.join("/");
        if let Some((query, _)) = &query {
            to = format!("{to}?{query}");
        }
        if let Ok(uri) = to.parse::<Uri>() {
            parts.uri = uri;
        }
    }
    let json = parts
        .headers
        .get(header::CONTENT_TYPE)
        .and_then(|kind| kind.to_str().ok())
        .is_some_and(|kind| kind.starts_with("application/json"));
    let small = parts
        .headers
        .get(header::CONTENT_LENGTH)
        .and_then(|length| length.to_str().ok()?.parse::<usize>().ok())
        .is_some_and(|length| length <= MOST_READ);
    if !(json && small) {
        return next.run(Request::from_parts(parts, body)).await;
    }
    let Ok(bytes) = to_bytes(body, MOST_READ).await else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    let carried_body = serde_json::from_slice::<Value>(&bytes).ok().and_then(|mut said| {
        let project = said.get("project").and_then(Value::as_str).and_then(now)?;
        said["project"] = json!(project);
        serde_json::to_vec(&said).ok()
    });
    let body = match carried_body {
        Some(carried) => {
            parts.headers.insert(header::CONTENT_LENGTH, HeaderValue::from(carried.len()));
            Body::from(carried)
        }
        None => Body::from(bytes),
    };
    next.run(Request::from_parts(parts, body)).await
}

/// A topic whose words that are old ids say the projects' ids now.
fn topic_carried(topic: &str, now: &impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut word = String::new();
    for letter in topic.chars().chain(std::iter::once('\0')) {
        if letter == '.' || letter == '\0' {
            out.push_str(&now(&word).unwrap_or_else(|| word.clone()));
            word.clear();
            if letter != '\0' {
                out.push(letter);
            }
        } else {
            word.push(letter);
        }
    }
    out
}

/// A query whose `project` is an old id, saying the project's id now; and whether it was.
fn query_carried(query: &str, now: &impl Fn(&str) -> Option<String>) -> (String, bool) {
    let mut changed = false;
    let pairs: Vec<String> = query
        .split('&')
        .map(|pair| match pair.split_once('=') {
            Some(("project", said)) => match now(said) {
                Some(project) => {
                    changed = true;
                    format!("project={project}")
                }
                None => pair.to_string(),
            },
            _ => pair.to_string(),
        })
        .collect();
    (pairs.join("&"), changed)
}
