//! An agent brought into a channel (`POST /api/channels/{id}/agents`), its slot made where it has none: what
//! "invite an agent" does in the client. It is the one route of a channel that stays here when the rest went to
//! `channelled`, since it makes an agent as one added by hand is made (`crate::byhand`, `agented::slot_asked`) and
//! from a template (`shaped`).

use agents::SlotSpec;
use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new().route("/channels/{id}/agents", post(channel_bring_in))
}

/// Brings an agent into a channel, creating its slot if it has none. This is
/// what "invite an agent" does in the client.
async fn channel_bring_in(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    // An open channel is found by anybody who may change agents, as it
    // always was. One kept to its members is found by one of them, and
    // an agent is brought into it by one who may write there.
    let reader = app.studio.channels.may_find(&id, &who).await?;
    if !reader.writes() {
        who.require("channels:write")?;
    }
    let channel = app.studio.channels.get(&reader, &id).await?;
    let (asked, more) = (super::agented::slot_asked(&body)?, crate::byhand::more_of(&body));
    // From a template, where one is named: a template of no project makes one of none here too.
    let template = body.get("template").and_then(Value::as_str);
    let (asked, more) = app.shaped.from_template(template, asked, more).await?;
    // Whether one of that name may be seen, before its groups are counted in what is asked of them below.
    super::agented::visible_if_there(&app, &who, &asked.name).await?;
    let project = asked.project.clone().or(channel.project.clone());
    let spec = SlotSpec { project, channel: Some(channel.id.clone()), ..asked };
    // In the groups said and its template's (card 1065), asked before it is made.
    let groups = super::grouped::at_the_door(&app, &body, &spec.name, spec.project.as_deref(), &who).await?;
    // Brought in by what an agent is set up by, as one added by hand is.
    let slot = crate::byhand::add(&app.engine, &app.agents, spec, more, &who).await?;
    super::grouped::joined_at_the_door(&app, &groups, &slot.name, &who).await?;
    Ok(Json(json!({ "agent": slot, "channel": app.studio.channels.get(&reader, &channel.id).await? })))
}
