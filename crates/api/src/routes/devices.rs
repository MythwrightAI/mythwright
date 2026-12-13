//! The other devices of a fleet: inviting and removing them on a hub,
//! joining and leaving on a member, and the link itself.
//!
//! The link's three paths take no credential of the usual kind, and are
//! not left open by that: what is sent to them is sealed for this hub by
//! a device proving its key, or it is refused (`link::sealed`).

use std::convert::Infallible;
use std::net::SocketAddr;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::{ConnectInfo, Path, State};
use axum::http::header::{CONTENT_TYPE, HOST, RETRY_AFTER};
use axum::http::{HeaderMap, StatusCode};
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use gateway::wire::{HELLO_PATH, HELLO2_PATH, LINK_PATH, REPORT_PATH};
use gateway::{Shut, invited};
use kernel::Error;
use serde_json::{Value, json};

use super::required;
use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    // The link's paths are named by the gateway, which is also what calls
    // them from the member's side.
    let under_api = |path: &'static str| path.strip_prefix("/api").unwrap_or(path);
    Router::new()
        .route("/devices", get(devices).post(device_invite))
        .route("/devices/{name}", delete(device_remove))
        .route("/gateway/join", post(join))
        .route("/gateway/leave", post(leave))
        .route("/gateway/hub/link", post(link_version))
        .route("/gateway/programs", get(programs).put(send_programs))
        .route(under_api(HELLO_PATH), post(hello))
        .route(under_api(HELLO2_PATH), post(hello2))
        .route(under_api(LINK_PATH), post(link))
        .route(under_api(REPORT_PATH), post(report))
}

/// The fleet's members as this device knows them, and this device's own
/// link to a hub, if it has joined one. `id` is the short name of the key
/// this installation proves on a link: what a hub or a member sees of it.
async fn devices(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("fleet:read")?;
    Ok(Json(json!({
        "this": app.journal.device(),
        "id": app.gateway.id(),
        "devices": app.gateway.devices().await?,
        "hub": app.gateway.uplink(),
        // That the hub it had joined took this device out, where it did.
        "unjoined": app.gateway.unjoined().await,
    })))
}

/// Whether this factory runs programs on its own machine, and the device a
/// step's goes to where it runs none (`gateway::programs`).
async fn programs(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("fleet:read")?;
    let device = app.gateway.programs_go_to().await;
    Ok(Json(json!({ "runs": app.hosting.runs().word(), "device": device })))
}

/// Names that device, `{ "device": "builder-1" }`, or none, `{ "device": null }`.
async fn send_programs(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let device = match body.get("device") {
        Some(Value::String(device)) => Some(device.as_str()),
        Some(Value::Null) => None,
        _ => return Err(Error::invalid("say which device with `device`, a name, or `null` for none").into()),
    };
    let device = app.gateway.send_programs_to(device, &who).await?;
    Ok(Json(json!({ "runs": app.hosting.runs().word(), "device": device })))
}

/// Makes an invitation for a device and returns it, once, with the
/// command to run on that device (`gateway::invited`).
async fn device_invite(
    State(app): State<App>,
    Auth(who): Auth,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let name = required(&body, "name")?;
    let expires = invited::lasts(&body)?;
    let host = headers.get(HOST).and_then(|host| host.to_str().ok());
    let guessed = || invited::reached_at(host, app.addr, app.names.told(), folders::own_url(app.addr));
    let (at, local) = invited::places(&body, guessed);
    let made = app.gateway.invite(name, expires, at.clone(), &who).await?;
    Ok(Json(invited::answer(&made, &at, local, app.addr)))
}

async fn device_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    app.gateway.remove(&name, &who).await?;
    Ok(Json(json!({ "ok": true })))
}

/// Makes this device a member of the fleet whose hub made `invitation`.
async fn join(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let allow: Option<Vec<String>> = body
        .get("allow")
        .and_then(Value::as_array)
        .map(|scopes| scopes.iter().filter_map(|scope| scope.as_str().map(str::to_string)).collect());
    if body.get("token").is_some() || body.get("url").is_some() {
        return Err(Error::invalid(format!(
            "a device no longer joins by an address and a credential, which crossed in the clear. \
             On the hub, run `{0} device invite <name>`; here, `{0} device join <invitation>`",
            brand::CLI
        ))
        .into());
    }
    app.gateway.join(required(&body, "invitation")?, allow, &who).await?;
    Ok(Json(json!({ "hub": app.gateway.uplink() })))
}

/// Lets this device link to its hub in version 1 again (card 969): `{ "link": 1 }`, for a hub put back on an older
/// program. Version 2 is gone to again where the hub says it has it.
async fn link_version(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let link =
        body.get("link").and_then(Value::as_u64).ok_or_else(|| Error::invalid("`link` is a version: 1"))?;
    let now = app.gateway.link_in(u8::try_from(link).unwrap_or(0), &who).await?;
    Ok(Json(json!({ "link": now, "hub": app.gateway.uplink() })))
}

async fn leave(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    app.gateway.leave(&who).await?;
    Ok(Json(json!({ "ok": true })))
}

/// On its way down: a member is asked to come back shortly rather than
/// find out by being cut off.
fn restarting() -> Response {
    let wait = [(RETRY_AFTER, "5")];
    let body = json!({ "error": { "kind": "unavailable", "message": "the hub is restarting" } });
    (StatusCode::SERVICE_UNAVAILABLE, wait, Json(body)).into_response()
}

fn sealed(bytes: Vec<u8>) -> Response {
    ([(CONTENT_TYPE, "application/octet-stream")], bytes).into_response()
}

/// A device's first message of the handshake; the answer is this hub's.
/// Whether the device is let in is said inside the answer, sealed for it.
async fn hello(
    State(app): State<App>,
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    body: Bytes,
) -> ApiResult<Response> {
    if app.engine.is_halting() {
        return Ok(restarting());
    }
    answered(app.gateway.hello(&body, from.ip()).await)
}

/// The same in version 2, the hybrid handshake (card 969).
async fn hello2(
    State(app): State<App>,
    ConnectInfo(from): ConnectInfo<SocketAddr>,
    body: Bytes,
) -> ApiResult<Response> {
    if app.engine.is_halting() {
        return Ok(restarting());
    }
    answered(app.gateway.hello2(&body, from.ip()).await)
}

/// What is sent back for a first message: the sealed answer, or words where nothing can be sealed.
fn answered(answer: std::result::Result<Vec<u8>, Shut>) -> ApiResult<Response> {
    match answer {
        Ok(answer) => Ok(sealed(answer)),
        // Nothing can be sealed for whoever sent this, so it is told in
        // words; a device takes those as proof of nothing.
        Err(Shut::Unread(message)) => Err(Error::denied(message).into()),
        Err(Shut::Later { wait, message }) => {
            let seconds = [(RETRY_AFTER, wait.as_secs().max(1).to_string())];
            let body = json!({ "error": { "kind": "unavailable", "message": message } });
            Ok((StatusCode::TOO_MANY_REQUESTS, seconds, Json(body)).into_response())
        }
        Err(Shut::Failed(err)) => Err(err.into()),
    }
}

/// A member's link: the request stays open and commands are sent down it
/// as they arise, each a sealed frame on a line of its own. Closing it,
/// from either end, is the link going down.
async fn link(State(app): State<App>, body: Bytes) -> ApiResult<Response> {
    if app.engine.is_halting() {
        return Ok(restarting());
    }
    let stream = app.gateway.sealed_link(&body).await?;
    let events = futures_util::stream::unfold(stream, |mut stream| async move {
        let line = stream.next().await?;
        let frame: Result<SseEvent, Infallible> = Ok(SseEvent::default().data(line));
        Some((frame, stream))
    });
    let alive = KeepAlive::new().interval(Duration::from_secs(15)).text("still here");
    Ok(Sse::new(events).keep_alive(alive).into_response())
}

async fn report(State(app): State<App>, body: Bytes) -> ApiResult<Response> {
    Ok(sealed(app.gateway.sealed_report(&body).await?))
}
