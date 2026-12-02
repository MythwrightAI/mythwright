//! Somebody's inbox: the box of things addressed to them
//! (`talk::inbox`), read, marked read and put away by its owner.
//!
//! No route here takes whose box is meant: it is the box of whoever
//! asks, a person, an agent with its own credential, or a key as its
//! maker where the key itself was given the scope. So a line that is
//! somebody else's is one that is not there, in the same words, for
//! whoever asks and whatever they hold. What a line says of a message
//! is read from the message as whoever asks may read it now
//! (`Channels::inbox_of`).
//!
//! The bell is the lines of the box that are news (`talk::notices`), read
//! a window at a time (`/notices`) and all read at once; each of its lines
//! is read by its id as any line is. Beside them, the kinds of notice, and
//! whoever asks choosing which of them they are told.

use axum::extract::{Path, Query, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use kernel::{Error, Principal};
use serde::Deserialize;
use serde_json::{Value, json};
use talk::inbox::{Line, READ};
use talk::notices::KindAsked;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/inbox", get(inbox))
        .route("/inbox/read", post(read_in))
        .route("/inbox/{id}", get(line))
        .route("/inbox/{id}/read", post(read))
        .route("/inbox/{id}/unread", post(unread))
        .route("/inbox/{id}/away", post(away))
        .route("/notices", get(notices))
        .route("/notices/read", post(read_notices))
        .route("/notices/kinds", get(kinds))
        .route("/notices/kinds/{kind}", put(set_kind).delete(remove_kind))
        .route("/notices/chosen/{kind}", put(choose))
}

#[derive(Deserialize)]
struct Window {
    /// The line the window begins after.
    before: Option<String>,
    limit: Option<usize>,
    /// What was put away too.
    #[serde(default)]
    all: bool,
}

/// A window of the bell of whoever asks, the latest first, how many wait
/// unread there, and whether there are more after it.
async fn notices(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<Window>,
) -> ApiResult<Json<Value>> {
    let limit = asked.limit.unwrap_or(talk::bell::WINDOW);
    let (lines, unread, more) =
        app.studio.channels.notices_of(&who, asked.before.as_deref(), limit, asked.all).await?;
    Ok(Json(json!({ "lines": lines, "unread": unread, "more": more })))
}

/// Says every line of the bell of whoever asks was read.
async fn read_notices(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    let inbox = &app.studio.channels.inbox;
    let mut answer = json!({ "read": inbox.read_notices(&who).await? });
    if who.can(READ) {
        answer["unread"] = json!(inbox.notices_unread(&who).await?);
    }
    Ok(Json(answer))
}

#[derive(Deserialize)]
struct Of {
    project: Option<String>,
}

/// Every kind of notice, with what stands for whoever asks, of a project where one is said.
async fn kinds(State(app): State<App>, Auth(who): Auth, Query(of): Query<Of>) -> ApiResult<Json<Value>> {
    if let Some(project) = &of.project {
        app.studio.projects.get(project).await?;
    }
    Ok(Json(json!({ "kinds": app.studio.channels.notice_kinds(&who, of.project.as_deref()).await? })))
}

/// Makes or changes a kind of notice, checked against what its event is described as.
async fn set_kind(
    State(app): State<App>,
    Auth(who): Auth,
    Path(kind): Path<String>,
    Json(asked): Json<KindAsked>,
) -> ApiResult<Json<Value>> {
    let channels = &app.studio.channels;
    let was = channels.notice_kinds(&who, None).await?.into_iter().find(|one| one.kind.kind == kind);
    let topic = asked.topic.clone().or(was.map(|was| was.kind.topic)).unwrap_or_default();
    let spec = app.engine.registry().own_events().iter().find(|spec| spec.topic == topic.trim()).cloned();
    Ok(Json(json!({ "kind": channels.set_notice_kind(&who, &kind, asked, spec).await? })))
}

/// Takes a kind of notice away: one that ships is turned off instead.
async fn remove_kind(
    State(app): State<App>,
    Auth(who): Auth,
    Path(kind): Path<String>,
) -> ApiResult<Json<Value>> {
    app.studio.channels.remove_notice_kind(&who, &kind).await?;
    Ok(Json(json!({ "removed": kind })))
}

#[derive(Deserialize)]
struct Choice {
    /// Whether it is told; nothing takes the choice back.
    told: Option<bool>,
    project: Option<String>,
    /// For everybody of the project, by whoever manages it.
    #[serde(default)]
    whole: bool,
}

/// Says whether notices of a kind are told to whoever asks, or to everybody of a project.
async fn choose(
    State(app): State<App>,
    Auth(who): Auth,
    Path(kind): Path<String>,
    Json(choice): Json<Choice>,
) -> ApiResult<Json<Value>> {
    if let Some(project) = &choice.project {
        app.studio.projects.get(project).await?;
    }
    let channels = &app.studio.channels;
    let told =
        channels.choose_notice(&who, &kind, choice.project.as_deref(), choice.whole, choice.told).await?;
    Ok(Json(json!({ "kind": kind, "told": told })))
}

#[derive(Deserialize)]
struct Asked {
    /// What was put away too.
    #[serde(default)]
    all: bool,
}

/// The lines of whoever asks, the latest first, and how many wait unread.
async fn inbox(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<Asked>,
) -> ApiResult<Json<Value>> {
    let (lines, unread) = app.studio.channels.inbox_of(&who, asked.all).await?;
    Ok(Json(json!({ "lines": lines, "unread": unread })))
}

/// One line of whoever asks, put away or not, as they are shown it: for
/// a page of the line itself. Somebody else's answers as one that is
/// not there.
async fn line(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.studio.channels.inbox_line(&who, &id).await?)))
}

/// What a change to one line is answered with. Whoever also reads the
/// box is given the line as it now is and how many wait unread, as the
/// client shows them; whoever may only change it (`inbox:write` alone)
/// is given what changed and nothing that reading the box would tell,
/// neither the line's words nor the count. The change is made before
/// this is asked, so nothing here may refuse it.
async fn changed(app: &App, who: &Principal, line: Line) -> ApiResult<Json<Value>> {
    if !who.can(READ) {
        return Ok(Json(json!({ "line": { "id": line.id, "read": line.read, "away": line.away } })));
    }
    let inbox = &app.studio.channels.inbox;
    Ok(Json(
        json!({ "line": line, "unread": inbox.unread(who).await?, "notices": inbox.notices_unread(who).await? }),
    ))
}

/// Says one line that was read waits unread again.
async fn unread(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let line = app.studio.channels.inbox.unread_again(&who, &id).await?;
    changed(&app, &who, line).await
}

/// Says one line was read.
async fn read(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let line = app.studio.channels.inbox.read(&who, &id).await?;
    changed(&app, &who, line).await
}

/// Says every line was read, or every line that opens one place
/// (`place`, a channel's id).
async fn read_in(
    State(app): State<App>,
    Auth(who): Auth,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    let body = body.map(|Json(body)| body).unwrap_or_default();
    let place = match body.get("place") {
        None | Some(Value::Null) => None,
        Some(Value::String(place)) if !place.is_empty() => Some(place.as_str()),
        Some(_) => {
            return Err(Error::invalid("`place` is the id of the channel whose lines were read").into());
        }
    };
    let inbox = &app.studio.channels.inbox;
    let mut answer = json!({ "read": inbox.read_in(&who, place).await? });
    if who.can(READ) {
        answer["unread"] = json!(inbox.unread(&who).await?);
        answer["notices"] = json!(inbox.notices_unread(&who).await?);
    }
    Ok(Json(answer))
}

/// Puts one line away.
async fn away(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let line = app.studio.channels.inbox.away(&who, &id).await?;
    changed(&app, &who, line).await
}
