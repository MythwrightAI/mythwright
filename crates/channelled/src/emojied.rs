//! The routes of the factory's own emoji (card 1253), as they ask `emojis`:
//! those it has, listed with who may do what; one's picture, drawn where
//! its name is written; one added with its picture as the body; and one
//! removed into the Trash, as anything deleted is.

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{ApiResult, App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        // A picture larger than an emoji takes is still read, so that it is refused in a sentence that says how large.
        .route("/emoji", get(list).post(add).layer(DefaultBodyLimit::max(emojis::MOST_BYTES * 4)))
        .route("/emoji/{name}", get(picture).delete(remove))
}

/// Every one the factory has, by name, with what whoever asks may do: add
/// one, and remove each (whoever added it, or `admin`).
async fn list(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    let all = app.studio.emojis.list(&who).await?;
    let may_add = who.can(emojis::WRITE);
    let shown: Vec<Value> = all
        .into_iter()
        .map(|one| {
            let may_remove = may_add && (one.by == who.actor() || who.can("admin"));
            let mut one = json!(one);
            one["may_remove"] = json!(may_remove);
            one
        })
        .collect();
    Ok(Json(json!({ "emoji": shown, "may_add": may_add, "most_bytes": emojis::MOST_BYTES })))
}

/// One's picture, as itself: inert opened by itself (an SVG runs nothing), and kept by the browser a day, since a
/// name's picture changes only by its being removed for good and added again, which the client reads anew.
async fn picture(State(app): State<App>, Auth(who): Auth, Path(name): Path<String>) -> ApiResult<Response> {
    let (emoji, bytes) = app.studio.emojis.picture(&name, &who).await?;
    let said = [
        (CONTENT_TYPE, emoji.kind),
        (X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        (CONTENT_SECURITY_POLICY, "sandbox; default-src 'none'; style-src 'unsafe-inline'".to_string()),
        (CACHE_CONTROL, "private, max-age=86400".to_string()),
    ];
    Ok((said, bytes).into_response())
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

/// `?name=shipit`, the picture the body: the one added.
async fn add(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<Named>,
    bytes: axum::body::Bytes,
) -> ApiResult<Json<Value>> {
    let added = app.studio.emojis.add(&asked.name, bytes.to_vec(), &who).await?;
    Ok(Json(json!({ "emoji": added })))
}

/// Removes one into the Trash: what it was, what it is there, and how long it is kept.
async fn remove(State(app): State<App>, Auth(who): Auth, Path(name): Path<String>) -> ApiResult<Json<Value>> {
    let at_once = crate::trashed::of(&app).kept().await.at_once();
    let trash = (!at_once).then(|| app.journal.new_id("trash"));
    let (removed, trash) = app.studio.emojis.remove(&name, &who, trash, studio::trash::put_in).await?;
    let mut answer = crate::trashed::moved(&app, trash).await;
    answer["removed"] = json!(removed);
    Ok(Json(answer))
}
