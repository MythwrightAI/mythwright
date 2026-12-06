//! A form's routes (card 926; `forms`): reading one (F5) and sending one (F3), as a person in a session the form lets
//! in, and saying who may send it. None asks a scope of its own: the form's senders are what lets a person in, and
//! every miss is told in one sentence (`forms::not_here`).
//!
//! A page's form block reads its form through the page, by the page's row of the table
//! (`GET /api/pages/{id}/forms/{form}`), beside a table block's `/pages/{id}/part`: never under `/forms`, where its
//! first word would take the place of a project's id (council round 3). It answers the table's name only to whoever
//! the form lets in.
//!
//! Past a form's limit, a send is answered 429 here, with the limit's sentence and when the next is taken as a moment
//! (`next_at`), and a `Retry-After` where there is one: no kind of error is added for it, since nothing else answers
//! so (F4).

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::http::header::RETRY_AFTER;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Json, Router};
use serde_json::{Value, json};
use topics::Topics;

use crate::http::{ApiError, ApiResult};
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/forms/{project}/{table}/{form}", get(read).post(send))
        .route("/forms/{project}/{table}/{form}/senders", put(senders))
        .route("/pages/{id}/forms/{form}", get(read_at))
}

/// The form as whoever may send it reads it: its questions and nothing else of the table (F5).
async fn read(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, table, form)): Path<(String, String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(forms::read::read(&app.studio, (&project, &table, &form), &who).await?))
}

/// The form `form` of the table whose page's row is `id`, read as by its address: a page's form block's door (F5,
/// F8). Every miss, an id that is no table's row among them, is the form's one sentence.
async fn read_at(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, form)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let keeper = Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()));
    let Some((project, table)) = keeper.table_of_part(&id).await else {
        return Err(forms::not_here(&form).into());
    };
    Ok(Json(forms::read::read(&app.studio, (&project, &table, &form), &who).await?))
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
