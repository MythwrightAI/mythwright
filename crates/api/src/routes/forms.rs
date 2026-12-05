//! A form's routes (card 926, F3; `forms`): sending one, as a person in a
//! session the form lets in, and saying who may send it. Neither asks a
//! scope of its own: the form's senders are what lets a person in, and
//! every miss is told in one sentence (`forms::not_here`).

use axum::extract::{Path, State};
use axum::routing::{post, put};
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/forms/{project}/{table}/{form}", post(send))
        .route("/forms/{project}/{table}/{form}/senders", put(senders))
}

/// `{ "answers": { field: value } }`: one row added, answered with when and what was sent.
async fn send(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, table, form)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let answers = body.get("answers").cloned().unwrap_or(Value::Null);
    Ok(Json(forms::send(&app.studio, (&project, &table, &form), &answers, &who).await?))
}

/// `{ "senders": ["members", "user:<id>", "group:<id>"] }`: the form's view as it is now.
async fn senders(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, table, form)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let said: Vec<String> = body
        .get("senders")
        .and_then(Value::as_array)
        .map(|all| all.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default();
    let view = forms::senders(&app.studio, (&project, &table, &form), &said, &who).await?;
    Ok(Json(json!({ "view": view })))
}
