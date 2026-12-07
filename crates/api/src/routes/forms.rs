//! A form's routes (card 926; `forms`): reading one (F5) and sending one (F3), as a person in a session the form lets
//! in, what they sent through it (F9, card 1028), and saying who may send it. None asks a scope of its own: the form's senders are what lets a person in, and
//! every miss is told in one sentence (`forms::not_here`).
//!
//! A page's form block names its form by its id, which is its project's alone (C2), and reads it by that among the
//! project's tables (`GET /api/forms/{project}/{form}`): a private table, which forms are most for, has no page row
//! to be named by. It answers the table's name only to whoever the form lets in.
//!
//! Past a form's limit, a send is answered 429 here, with the limit's sentence and when the next is taken as a moment
//! (`next_at`), and a `Retry-After` where there is one: no kind of error is added for it, since nothing else answers
//! so (F4).

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::http::header::RETRY_AFTER;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::{ApiError, ApiResult};
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/forms/{project}/{table}/{form}", get(read).post(send))
        .route("/forms/{project}/{table}/{form}/senders", put(senders))
        .route("/forms/{project}/{table}/{form}/sent", get(sent))
        .route("/forms/{project}/{form}", get(read_in))
}

/// The form as whoever may send it reads it: its questions and nothing else of the table (F5).
async fn read(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, table, form)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(forms::read::read(&app.studio, (&project, &table, &form), &who).await?))
}

/// The form `form` of `project`, found by its id among the project's tables: a page's form block's door (F5, F8).
/// Every miss, a project not there among them, is the form's one sentence.
async fn read_in(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, form)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(forms::read::read_in(&app.studio, (&project, &form), &who).await?))
}

/// `{ "answers": { field: value } }`: one row added, answered with when and what was sent, and `left` where the
/// form's limit is each person's. Past the limit, 429 with its sentence and `next_at`.
async fn send(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, table, form)): Path<(String, String, String)>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let answers = body.get("answers").cloned().unwrap_or(Value::Null);
    let now = app.journal.now_ms();
    match forms::send(&app.studio, (&project, &table, &form), &answers, &who).await {
        Ok(sent) => Ok(Json(sent).into_response()),
        Err(forms::Unsent::Refused(error)) => Err(error.into()),
        Err(forms::Unsent::Over(over)) => {
            let body =
                json!({ "error": { "kind": "limited", "message": over.message, "next_at": over.next_at } });
            let mut answer = (StatusCode::TOO_MANY_REQUESTS, Json(body)).into_response();
            if let Some(next) = over.next_at {
                let seconds = ((next - now).max(0) + 999) / 1000;
                if let Ok(value) = seconds.max(1).to_string().parse() {
                    answer.headers_mut().insert(RETRY_AFTER, value);
                }
            }
            Ok(answer)
        }
    }
}

/// What the asker sent through the form, newest first, from their own `form.sent` and never the rows (F9): `sent`,
/// each its `seq`, `at` and `answers`, and `more` where older ones are read from `?before=<seq>`.
async fn sent(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, table, form)): Path<(String, String, String)>,
    Query(asked): Query<Before>,
) -> ApiResult<Json<Value>> {
    Ok(Json(forms::sent::sent(&app.studio, (&project, &table, &form), &who, asked.before).await?))
}

#[derive(serde::Deserialize)]
struct Before {
    before: Option<u64>,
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
