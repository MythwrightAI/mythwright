//! What is attached to a record, a card included (`studio::attaching`):
//! added by whoever may change the record, listed and read by whoever may
//! read it, and taken away into the Trash by whoever may change it. Its file is read at
//! the address every attachment is (`/attachments/{id}`, in `talk.rs`),
//! which goes by the id.

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::routing::{delete, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route(
            "/records/{id}/attachments",
            post(add)
                .get(list)
                .layer(DefaultBodyLimit::max(studio::attachments::MAX_ATTACHMENT_BYTES + 4096)),
        )
        .route("/attachments/{id}/marks", post(mark).get(view))
        .route("/records/{id}/attachments/{attachment}", delete(remove))
}

#[derive(Deserialize)]
struct Named {
    name: String,
    #[serde(default)]
    says: String,
    marks: Option<String>,
}

/// Attaches the body, the file as it is, to the record: what kind of
/// thing it is, is what the request says it is, or else what its name says.
async fn add(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(named): Query<Named>,
    headers: axum::http::HeaderMap,
    bytes: axum::body::Bytes,
) -> ApiResult<Json<Value>> {
    let media = headers.get(axum::http::header::CONTENT_TYPE).and_then(|value| value.to_str().ok());
    let records = &app.studio.records;
    let marks = serde_json::from_str(named.marks.as_deref().unwrap_or("[]"))
        .map_err(|_| kernel::Error::invalid("Give marks as a JSON list of line=reason strings."))?;
    let notes = studio::attaching::Notes { says: named.says, marks };
    Ok(Json(json!(records.attach_log(&id, (&named.name, media), bytes.to_vec(), &who, None, notes).await?)))
}

async fn list(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "attachments": app.studio.records.attachments(&id, &who).await? })))
}

async fn remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, attachment)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    // Into the Trash, with how long it is kept there, as anything deleted is.
    let (gone, trash) = app.studio.records.detach(&id, &attachment, &who, None).await?;
    let mut answer = crate::trash::moved(&app, trash).await;
    answer["attachment"] = json!(gone);
    Ok(Json(answer))
}

#[derive(Deserialize)]
struct View {
    lines: Option<String>,
}

async fn view(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(query): Query<View>,
) -> ApiResult<Json<Value>> {
    Ok(Json(app.studio.records.log_view(&id, query.lines.as_deref(), &who).await?))
}

#[derive(Deserialize)]
struct Change {
    lines: String,
    why: Option<String>,
    #[serde(default)]
    remove: bool,
}

async fn mark(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(change): Json<Change>,
) -> ApiResult<Json<Value>> {
    if change.remove == change.why.is_some() {
        return Err(kernel::Error::invalid(
            "Give a reason to mark the lines or set remove to true to unmark them.",
        )
        .into());
    }
    Ok(Json(json!(app.studio.records.mark(&id, &change.lines, change.why.as_deref(), &who).await?)))
}
