//! The documents a channel keeps to hand (`talk::docs`), as whoever asks
//! may see them (`agents::docs`): listed to whoever reads the channel,
//! added to and taken from by whoever may write in it. And the tabs it
//! pins to its Tools panel for everybody in it (`talk::pins`), each
//! listed to whoever reads it and may read what it shows, pinned and
//! unpinned by its managers (`agents::pins`). And that somebody is
//! writing there just now (`talk::typing`), said by whoever may write in it.
//!
//! Each asks the channel first, as every route of a channel does: one
//! kept from whoever asks answers as a channel that is not there. An
//! entry is added only by somebody who may read what it names, which is
//! asked here, since the channel knows no library and no project's files.

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Principal;
use serde::Deserialize;
use serde_json::{Value, json};
use studio::docs::Doc;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/channels/{id}/docs", get(listed).post(add).delete(remove))
        .route("/channels/{id}/pins", get(pins).post(pin).delete(unpin))
        .route("/channels/{id}/typing", post(typing))
}

/// The channel's documents as `who` may see them.
async fn seen(app: &App, id: &str, who: &Principal) -> ApiResult<Json<Value>> {
    let reader = app.studio.channels.may_read(id, who).await?;
    let kept = app.studio.channels.docs(&reader, id).await?;
    Ok(Json(json!({ "docs": app.agents.docs_seen(kept, who).await })))
}

/// Leave for `who` to change what `id` keeps to hand. Each change is
/// answered with the documents as they then are, which is reading the
/// channel, so that is asked too, before anything is changed: a key that
/// writes in channels and reads none would otherwise have its change made
/// and then be refused.
async fn may_change(app: &App, id: &str, who: &Principal) -> ApiResult<talk::Reader> {
    let reader = app.studio.channels.may_write(id, who).await?;
    app.studio.channels.may_read(id, who).await?;
    Ok(reader)
}

async fn listed(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    seen(&app, &id, &who).await
}

/// Adds a document, which whoever asks has to be able to read.
async fn add(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let reader = may_change(&app, &id, &who).await?;
    let doc = Doc::asked(&body)?;
    app.agents.may_add_doc(&doc, &who).await?;
    app.studio.channels.add_doc(&reader, &id, &doc, &who).await?;
    seen(&app, &id, &who).await
}

#[derive(Deserialize)]
struct Taken {
    doc: String,
}

/// Takes an entry away, as it is said: whatever it names now, or nothing.
async fn remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(taken): Query<Taken>,
) -> ApiResult<Json<Value>> {
    let reader = may_change(&app, &id, &who).await?;
    app.studio.channels.remove_doc(&reader, &id, &taken.doc, &who).await?;
    seen(&app, &id, &who).await
}

/// The tabs a channel pins for everybody in it, those `who` may read.
async fn pins(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "pins": app.agents.pins_seen(&id, &who).await? })))
}

/// Pins `tab` for everybody in the channel, by one of its managers who may read what it shows.
async fn pin(
    app: State<App>,
    who: Auth,
    id: Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    app.agents.pin_for_everyone(&id, body.get("tab").unwrap_or(&Value::Null), &who.0).await?;
    pins(app, who, id).await
}

#[derive(Deserialize)]
struct Unpinned {
    key: String,
}

/// Unpins the tab known as `key` for everybody in the channel, by one of its managers.
async fn unpin(
    app: State<App>,
    who: Auth,
    id: Path<String>,
    Query(asked): Query<Unpinned>,
) -> ApiResult<Json<Value>> {
    app.agents.unpin_for_everyone(&id, &asked.key, &who.0).await?;
    pins(app, who, id).await
}

/// Says that `who` is writing in the channel just now: in the thread of
/// the message `thread` names, where the body names one.
async fn typing(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let reader = app.studio.channels.may_write(&id, &who).await?;
    let thread = body.get("thread").and_then(Value::as_str);
    app.studio.channels.typing(&reader, &id, thread, &who).await?;
    Ok(Json(json!({ "said": true })))
}
