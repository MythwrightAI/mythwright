//! How long the factory keeps its Agent requests (card 1245, the crate `requested`): `GET /api/agents/requests/kept`
//! says so many days, to whoever may read the agents; `PUT` with `{ "days": N }` says another, by whoever may change
//! them, and trims to it at once. The rows themselves are the factory's table `agent-requests`, read as any table is
//! (`/api/collections/@/agent-requests/...`), each held to whoever opens where it was asked and its agent.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use kernel::Error;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new().route("/agents/requests/kept", get(kept).put(keep))
}

fn keeper(app: &App) -> requested::Requested {
    requested::Requested::new(app.journal.clone(), app.studio.clone())
}

async fn kept(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    Ok(Json(json!({ "days": keeper(&app).kept().await, "most": requested::MOST_DAYS })))
}

async fn keep(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let days = body["days"]
        .as_u64()
        .ok_or_else(|| Error::invalid("say how many days with `days`, a whole number"))?;
    let days = keeper(&app).keep_for(u32::try_from(days).unwrap_or(u32::MAX), &who).await?;
    Ok(Json(json!({ "days": days, "most": requested::MOST_DAYS })))
}
