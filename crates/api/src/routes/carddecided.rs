//! Questions in a card's details, answered independently of its review and movement.

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde_json::Value;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/board/items/{id}/decided", get(decided))
        .route("/board/items/{id}/decide", post(decide))
}

async fn decided(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(app.studio.card_questions(&id, &who).await?))
}

async fn decide(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let text = |key: &str| body.get(key).and_then(Value::as_str);
    let block = text("block").ok_or_else(|| Error::invalid("Say which `block` of the card, by its id."))?;
    let choices = kernel::topics::decide::asked_choices(body.get("choice"));
    Ok(Json(app.studio.answer_card(&id, block, &choices, text("comment"), &who).await?))
}
