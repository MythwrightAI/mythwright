//! Elevated access (`people::elevated`): a session elevated by proving
//! again who it is, ended, and the record of what was done while it
//! lasted; and the layer around every route that writes that record down,
//! and that elevates one request by itself for a terminal on this machine.
//!
//! A session is elevated three ways, all by `POST /api/me/elevate`: with
//! the account's password; for the owner, by proving the data folder can
//! be read (a nonce from `/auth/once/asked` and what the installation's
//! secret makes of it, as `mw open` proves it); or for a page that can do
//! neither, by a code the page asked for (`/me/elevate/asked`) and a
//! terminal answered with that proof. One request is elevated by itself
//! with `x-elevate: <nonce>.<proof>` beside the owner's session: what
//! the command line does for one command, leaving nothing elevated.

use axum::extract::{Query, Request, State};
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::{Error, Principal};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::{ApiError, ApiResult};
use crate::routes::text;
use crate::state::{App, Auth, Bearing};

/// The header that elevates one request by itself.
pub const ONCE: &str = "x-elevate";

pub fn routes() -> Router<App> {
    Router::new()
        .route("/me/elevate", post(elevate).delete(end))
        .route("/me/elevate/asked", post(asked))
        .route("/elevations", get(record))
        .route("/system/elevation", get(minutes).put(say_minutes))
}

/// One request elevated by itself: who it is from, as they are elevated.
/// Read by `state::who`, and by nothing else.
#[derive(Clone)]
pub struct Once(pub Principal);

/// Whether `proof` proves the data folder for `nonce`, which is taken back
/// whatever comes of it.
fn proved(app: &App, nonce: &str, proof: &str) -> Result<(), Error> {
    app.studio.identity.take_nonce(nonce)?;
    let refused = || Error::unauthenticated("that does not prove this factory's data folder can be read");
    let expected = crate::opened::proves(&app.place.data, nonce).map_err(|_| refused())?;
    match people::identity::same(&expected, proof) {
        true => Ok(()),
        false => Err(refused()),
    }
}

/// The session a request was made with, where it is a person's that is
/// let in as it came (its page's key and all): elevation is a session's.
async fn session(parts: &Parts, app: &App) -> Result<String, Error> {
    let bearing = Bearing::of(parts, app).ok_or_else(|| Error::unauthenticated("sign in first"))?;
    bearing.who(app).await?;
    crate::state::token_of(parts, &app.place.cookie).ok_or_else(|| Error::unauthenticated("sign in first"))
}

fn answered(elevation: &people::elevated::Elevation) -> Json<Value> {
    Json(json!({ "elevation": elevation }))
}

/// `{ "password" }`, `{ "nonce", "proof" }` or `{ "code", "nonce", "proof" }`,
/// each with `why` where something asked for it: the session elevated (or,
/// with a code, the page's that waited on it) for the factory's minutes.
async fn elevate(State(app): State<App>, parts: Parts, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let identity = &app.studio.identity;
    let why = text(&body, "why");
    if let Some(code) = text(&body, "code") {
        // Answered from a terminal on this machine, which need not be
        // signed in at all: the proof is what counts.
        let (nonce, proof) =
            (crate::routes::required(&body, "nonce")?, crate::routes::required(&body, "proof")?);
        proved(&app, nonce, proof)?;
        return Ok(answered(&identity.elevate_code(code).await?));
    }
    let token = session(&parts, &app).await?;
    if let Some(password) = body.get("password").and_then(Value::as_str) {
        return Ok(answered(&identity.elevate_with_password(&token, password, why).await?));
    }
    match (text(&body, "nonce"), text(&body, "proof")) {
        (Some(nonce), Some(proof)) => {
            proved(&app, nonce, proof)?;
            Ok(answered(&identity.elevate_owner(&token, why).await?))
        }
        _ => Err(Error::invalid(
            "confirming it's you takes your password (`password`), or, from a terminal on this machine, what its \
             data folder proves (`nonce` and `proof`)",
        )
        .into()),
    }
}

/// A code for this page to show, which a terminal on this machine answers.
async fn asked(State(app): State<App>, parts: Parts, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let token = session(&parts, &app).await?;
    let (code, until) = app.studio.identity.ask_code(&token, text(&body, "why")).await?;
    Ok(Json(json!({ "code": code, "expires": until, "cli": brand::CLI })))
}

/// The session's elevation ended, where it had one.
async fn end(State(app): State<App>, parts: Parts) -> ApiResult<Json<Value>> {
    let token = session(&parts, &app).await?;
    Ok(Json(json!({ "ended": app.studio.identity.end_elevation(&token).await? })))
}

#[derive(Deserialize)]
struct Asked {
    /// Everybody's, for whoever manages the factory; one's own otherwise.
    #[serde(default)]
    all: bool,
    limit: Option<usize>,
    /// Of one workspace (card 1058): what was done of its projects, and of none.
    workspace: Option<String>,
}

/// The record of elevated access, newest first. Asked of a workspace, each elevation keeps what was done of its
/// projects and of none, and one that did something, all of it elsewhere, is left out.
async fn record(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<Asked>,
) -> ApiResult<Json<Value>> {
    let spaced = super::spaced::Spaced { workspace: asked.workspace.clone() };
    let space = super::spaced::asked(&app, &who, &spaced).await?;
    let mut kept = app.studio.identity.record(&who, asked.all, asked.limit.unwrap_or(100)).await?;
    if let Some(space) = space {
        kept.retain_mut(|one| {
            let did = one.did.len();
            one.did.retain(|done| space.holds(done["project"].as_str()));
            did == 0 || !one.did.is_empty()
        });
    }
    Ok(Json(json!({ "elevations": kept })))
}

async fn minutes(State(app): State<App>, Auth(_who): Auth) -> ApiResult<Json<Value>> {
    Ok(Json(json!({
        "minutes": app.studio.identity.minutes().await,
        "fewest": people::elevated::FEWEST,
        "most": people::elevated::MOST,
    })))
}

/// `{ "minutes": N }`: how long elevated access lasts from the next on.
async fn say_minutes(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let minutes = body
        .get("minutes")
        .and_then(Value::as_u64)
        .ok_or_else(|| Error::invalid("`minutes` is a number of minutes"))?;
    let minutes = app.studio.identity.say_minutes(minutes.min(u64::from(u32::MAX)) as u32, &who).await?;
    Ok(Json(json!({ "minutes": minutes })))
}

/// Around every route of the API: one request elevated by itself where it
/// says so (`x-elevate`), and what a request made elevated did written
/// down after it is answered, under its elevation.
pub async fn layer(State(app): State<App>, request: Request, next: Next) -> Response {
    if !request.uri().path().starts_with("/api/") {
        return next.run(request).await;
    }
    let (mut parts, body) = request.into_parts();
    let (method, path) = (parts.method.to_string(), parts.uri.path().to_string());
    let route = parts
        .extensions
        .get::<axum::extract::MatchedPath>()
        .map_or(path.clone(), |at| at.as_str().to_string());
    let mut under = None;
    if let Some(said) = parts.headers.get(ONCE).and_then(|value| value.to_str().ok()).map(str::to_string) {
        match once(&app, &parts, &said, &format!("{method} {path}")).await {
            Ok((who, id)) => {
                parts.extensions.insert(Once(who));
                under = Some(id);
            }
            Err(refused) => return ApiError(refused).into_response(),
        }
    }
    let under = under.or_else(|| {
        crate::state::token_of(&parts, &app.place.cookie)
            .and_then(|token| app.studio.identity.elevation_of(&token))
    });
    let response = next.run(Request::from_parts(parts, body)).await;
    let status = response.status().as_u16();
    // The project its path named, as the doors found it, by which the record is listed in each workspace's Settings.
    let project = response.extensions().get::<crate::doors::Named>().map(|named| named.0.clone());
    // What was refused for want of a sign-in was not done by anybody.
    if let Some(id) = under.filter(|_| status != 401) {
        let _ = app.studio.identity.did(&id, (&method, &path, &route), project.as_deref(), status).await;
    }
    response
}

/// The owner's session of this request, elevated for it alone by proving
/// the data folder: who it is from, and the elevation it is written under.
async fn once(app: &App, parts: &Parts, said: &str, why: &str) -> Result<(Principal, String), Error> {
    let (nonce, proof) = said.split_once('.').ok_or_else(|| {
        Error::invalid(format!(
            "`{ONCE}` is a nonce from `/api/auth/once/asked`, a full stop, and what proves it"
        ))
    })?;
    let token = session(parts, app).await?;
    proved(app, nonce, proof)?;
    app.studio.identity.elevate_once(&token, why).await
}
