//! The routes of the agent templates (card 870), under `/api/agent/templates`, which `api` hands to this router as
//! they come, behind the layer that says who is asking. Each is a read or a write of a file of the application project
//! (`shaped::templated`), so what is said of that file is what is said of any file:
//!
//! - `GET /api/agent/templates`, `GET /api/agent/templates/{name}`: every template, or one with its text, to whoever
//!   may read agents;
//! - `PUT /api/agent/templates/{name}`: `{ "text" }`, or `{ "from": <agent>, "title" }` to save an agent's settings as
//!   one; vouched for as whoever saves it, who manages the factory (`admin`) and holds `agents:write` and all it
//!   gives;
//! - `POST /api/agent/templates/{name}/vouch`: vouches for one written some other way, as it says now;
//! - `DELETE /api/agent/templates/{name}`: takes one of the factory's own into the Trash.
//!
//! They are under `/api/agent/`, as `/api/agent/join` is, so that an agent called `templates` is not hidden by them.

use axum::extract::{Extension, Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde_json::{Value, json};

use crate::http::{Caller, Handles, Refused};

/// The routes, under `/api/agent/templates`.
pub fn templates() -> Router<Handles> {
    Router::new()
        .route("/", get(listed))
        .route("/{name}", get(shown).put(saved).delete(removed))
        .route("/{name}/vouch", post(vouched))
}

async fn listed(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
) -> Result<Json<Value>, Refused> {
    caller.who.require("agents:read")?;
    Ok(Json(json!({ "templates": handles.shaped.templates() })))
}

async fn shown(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(name): Path<String>,
) -> Result<Json<Value>, Refused> {
    caller.who.require("agents:read")?;
    Ok(Json(json!({ "template": handles.shaped.template(&name)? })))
}

async fn saved(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(name): Path<String>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Refused> {
    let text = match (body["text"].as_str(), body["from"].as_str()) {
        (Some(text), None) => text.to_string(),
        (None, Some(agent)) => {
            caller.who.require("agents:read")?;
            let slot = handles.agents.slot_for(agent, &caller.who).await?;
            let title = body["title"].as_str().filter(|title| !title.trim().is_empty()).unwrap_or(&name);
            shaped::templates::of_slot(title, &slot)
        }
        _ => {
            return Err(Error::invalid(
                "a template is saved from its text (`text`), or from an agent's settings as they are (`from`, the \
                 agent's name, and `title`)",
            )
            .into());
        }
    };
    Ok(Json(json!({ "template": handles.shaped.save_template(&name, &text, &caller.who).await? })))
}

async fn vouched(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(name): Path<String>,
) -> Result<Json<Value>, Refused> {
    Ok(Json(json!({ "template": handles.shaped.vouch_template(&name, &caller.who).await? })))
}

async fn removed(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(name): Path<String>,
) -> Result<Json<Value>, Refused> {
    handles.shaped.remove_template(&name, &caller.who).await?;
    Ok(Json(json!({ "ok": true })))
}
