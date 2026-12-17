//! How much of this machine's memory what the factory starts may use (`hosting::memory`, card 1519): how the limits
//! stand, and whoever manages the factory saying what they are, held at once.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use hosting::memory::Standing;
use kernel::Source;
use serde_json::Value;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new().route("/system/memory", get(read).put(change))
}

async fn read(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Standing>> {
    who.require("admin")?;
    Ok(Json(app.hosting.memory().standing()))
}

/// `{ "all": "12 GB" | "usual" | "none", "each": ... }`, each only where it is to change.
async fn change(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Standing>> {
    who.require("admin")?;
    Ok(Json(app.hosting.memory().change(&body, Source::actor(who.actor())).await?))
}
