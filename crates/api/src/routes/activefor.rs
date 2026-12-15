//! How long after its last request an external agent with no stream open reads as working (decision 0045, card 1490,
//! `agents::activefor`): `GET /api/agents/presence/active-for` says it, to whoever may read the agents, in
//! milliseconds with the usual and the most; `PUT` with `{ "active_for": "15m" }` (`0s` for never, `usual`) says
//! another, by whoever may change them and never an external agent, and holds at once.

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use kernel::Error;
use serde_json::Value;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new().route("/agents/presence/active-for", get(said).put(say))
}

async fn said(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("agents:read")?;
    Ok(Json(agents::activefor::said(app.agents.active_for())))
}

async fn say(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let asked = body["active_for"].as_str().ok_or_else(|| {
        Error::invalid("say how long with `active_for`, a duration as `15m`, `0s` for never, or `usual`")
    })?;
    let ms = app.agents.keep_active_for(asked, &who).await?;
    Ok(Json(agents::activefor::said(ms)))
}
