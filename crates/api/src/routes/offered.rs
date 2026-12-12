//! What a conductor's message offers (`conducting::offered`): what one
//! begins, said before it is taken, and taking it, as whoever asks,
//! through the same door as `mw apply` ([`super::work::applying`]).

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/messages/{id}/offers", get(all))
        .route("/messages/{id}/offers/{key}", get(show).post(take))
}

/// Every offer of a conductor's message, each with what it begins.
async fn all(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let mut shown = Vec::new();
    for offer in app.conducting.offers(&app.engine, &id, &who).await? {
        let begun = offer.begun(&app.engine).await?;
        shown.push(offer.shown(begun.as_ref()));
    }
    Ok(Json(json!({ "message": id, "offers": shown })))
}

/// What the offer begins, and what it began already for whoever asks.
async fn show(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let offer = app.conducting.offer(&app.engine, &id, &key, &who).await?;
    let begun = offer.begun(&app.engine).await?;
    Ok(Json(offer.shown(begun.as_ref())))
}

/// Takes the offer as whoever asks: what it begins, applied as them; or
/// what it began for them already, found by its key.
async fn take(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    // Before anything is read: taking an offer is applying; of what it begins, asked by its name once that is
    // read, before anything is said of what it began (decision 0033).
    who.require_applying()?;
    let offer = app.conducting.offer(&app.engine, &id, &key, &who).await?;
    who.require_apply(&offer.blueprint)?;
    if let Some(begun) = offer.begun(&app.engine).await? {
        app.conducting.taken(&offer, &who, &begun.id, true).await?;
        return Ok(Json(json!({ "instance": begun.id, "found": true, "offer": offer.shown(Some(&begun)) })));
    }
    let body = json!({ "blueprint": offer.blueprint, "params": offer.with, "key": offer.process });
    let mut applied = super::work::applying(&app, who.clone(), &body).await?;
    let process = applied["instance"].as_str().unwrap_or_default().to_string();
    app.conducting.taken(&offer, &who, &process, false).await?;
    applied["found"] = json!(false);
    Ok(Json(applied))
}
