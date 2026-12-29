//! The parts of a line a behaviour told, as whoever's line it is reads
//! them now, and a card such a part lists passed or failed from there, or
//! approved on its own page: what each comes to is the `told` crate's.
//!
//! Each decision may name the commit of the card's branch that was looked
//! at (`seen`, `worked.head` of its diff). Where the branch is elsewhere, it
//! is answered 409 with that commit and where the branch is now beside the
//! sentence ([`later`]), as the move of a card is (`collab::item_change`).

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use kernel::looked::{Looked, SEEN};
use serde_json::{Value, json};

use crate::http::{ApiError, ApiResult};
use crate::state::{App, Auth, Said};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/inbox/{id}/parts", get(parts))
        .route("/inbox/{id}/parts/{part}/cards/{card}", post(press))
        .route("/board/items/{id}/approve", post(approve))
}

async fn parts(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(told::parts((&app.studio, &app.journal, &app.engine), &who, &id).await?))
}

/// Approves a card. The body is optional, as this route read none before it could name a commit: `{ "seen": "<id>" }`.
async fn approve(
    State(app): State<App>,
    Said { who, actor }: Said,
    Path(id): Path<String>,
    body: axum::body::Bytes,
) -> Result<Response, ApiError> {
    // Whatever else was sent here was never read, and is not refused now; but a commit that was meant to be named and
    // cannot be read is never taken for none.
    let body: Value = match String::from_utf8_lossy(&body) {
        said if !said.contains(SEEN) => Value::Null,
        said => serde_json::from_str(&said).map_err(|err| {
            Error::invalid(format!(
                "the body is not JSON ({err}): it is `{{ \"{SEEN}\": \"<commit>\" }}`, or nothing"
            ))
        })?,
    };
    let stage = async |card: &studio::Item| super::routed::takes_approval(&app, card, &who).await;
    let tip = async |card: &studio::Item| tip(&app, card).await;
    answered(told::approve(&app.studio, (&who, &actor), (&id, &body), stage, tip).await)
}

async fn press(
    State(app): State<App>,
    Said { who, actor }: Said,
    Path((id, part, card)): Path<(String, usize, String)>,
    Json(body): Json<Value>,
) -> Result<Response, ApiError> {
    let tip = async |card: &studio::Item| tip(&app, card).await;
    answered(told::press(&app.studio, (&who, &actor), (&id, part, &card), &body, tip).await)
}

/// Where the card's branch is now, where it has one in its project's repository.
pub(super) async fn tip(app: &App, card: &studio::Item) -> Result<Option<String>, Error> {
    match app.studio.projects.dir_of(&card.project) {
        Some(dir) => places::worked::tip(&dir, &card.id).await,
        None => Ok(None),
    }
}

/// What a decision came to, or why it was not made.
fn answered(came: Result<Value, told::Undecided>) -> Result<Response, ApiError> {
    match came {
        Ok(done) => Ok(Json(done).into_response()),
        Err(told::Undecided::Refused(error)) => Err(error.into()),
        Err(told::Undecided::Later { card, looked }) => Ok(later(&card, &looked)),
    }
}

/// Nothing decided about `card`, its branch being elsewhere than at the commit looked at: a conflict, with that commit
/// (`seen`) and where the branch is (`now`, null where it has none) beside its sentence.
pub(super) fn later(card: &str, looked: &Looked) -> Response {
    let now = Some(&looked.now).filter(|now| !now.is_empty());
    let error = json!({
        "kind": kernel::ErrorKind::Conflict.name(), "message": looked.refused(card), SEEN: looked.seen, "now": now,
    });
    (StatusCode::CONFLICT, Json(json!({ "error": error }))).into_response()
}
