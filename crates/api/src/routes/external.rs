//! An agent this factory does not start (`agents::external`): invited by
//! whoever may add agents, let in by its invitation, and leaving by its
//! own word; and what waits for it, read as it connects (`channelled::waiting`).

use std::time::Duration;

use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use kernel::Error;
use serde::Deserialize;
use serde_json::{Value, json};

use super::collab::strings;
use super::{required, text};
use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/agent/working", post(say_working))
        .route("/agents/{name}/working", get(working))
        .route("/agent/working-after", get(after).put(set_after))
        .route("/agent/invite", post(invite))
        .route("/agent/join", post(join))
        .route("/agent/leave", post(leave))
        .route("/agent/waiting", get(waiting))
        .route("/agent/seats", get(seats))
        .route("/agent/seats/{turn}", post(answer))
}

/// Makes an external agent, or invites one that is there again, and
/// answers its invitation, once. What it takes is what adding an agent
/// takes, asked where the agent is made.
async fn invite(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let lasts = match text(&body, "expires").filter(|said| !said.trim().is_empty()) {
        Some(said) => Some(Duration::from_millis(kernel::duration::parse(said).map_err(|why| {
            Error::invalid(format!(
                "`{said}` is not how long an invitation works: {why}. Say it as 12h or 3d"
            ))
        })?)),
        None => None,
    };
    // From a template, where one is named: what it holds, where nothing else is said, and its own inbox.
    let template = match text(&body, "template").filter(|name| !name.is_empty()) {
        Some(name) => {
            let mut holds = app.shaped.template_to_use(name)?.holds;
            let inbox: Vec<String> =
                agents::external::usual().into_iter().filter(|one| !holds.contains(one)).collect();
            holds.extend(inbox);
            Some(holds)
        }
        None => None,
    };
    let asked = agents::Invite {
        name: required(&body, "name")?.to_string(),
        project: text(&body, "project").map(str::to_string),
        scopes: strings(&body, "scopes").or(template),
        lasts,
        role: text(&body, "role").map(str::to_string),
        // The program it works with, a word of the person's (card 1346).
        program: text(&body, "program").map(str::to_string),
    };
    // Whether one of that name may be seen, before its groups are counted in what is asked of them below.
    super::agented::visible_if_there(&app, &who, &asked.name).await?;
    // In the groups said and its template's (card 1065), asked before it is made.
    let groups =
        super::grouped::at_the_door(&app, &body, &asked.name, asked.project.as_deref(), &who).await?;
    let invited = app.agents.invite(asked, &who).await?;
    super::grouped::joined_at_the_door(&app, &groups, &invited.agent.name, &who).await?;
    Ok(Json(json!({
        "agent": invited.agent,
        "invitation": invited.invitation,
        "expires": invited.expires,
        // What whoever is to be that agent runs, where it can reach this
        // daemon: the invitation is read from what it is handed, and is
        // in no command.
        "join": format!("{} agent join --url <this factory's address>", brand::CLI),
    })))
}

/// Lets in whoever hands an invitation over, and answers the agent's
/// credential, once. Asked with no session: the invitation is what lets
/// its bearer in, and whoever came with a credential is not asked for it.
/// The agent may say the program it works with (`program`, card 1346),
/// kept where its invitation said none.
async fn join(State(app): State<App>, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let invitation = required(&body, "invitation")?;
    let joined = app.agents.join_with_model(invitation, text(&body, "program"), text(&body, "model")).await?;
    let mut answer = json!(joined);
    answer["needs_model"] = json!(joined.model.is_none());
    if joined.model.is_none() {
        answer["ask"] =
            json!("Which model do you use? Ask whoever invited you to set it with agent set --model.");
    }
    Ok(Json(answer))
}

/// An external agent gives up the credential it asks with.
async fn leave(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    app.agents.unjoin(&who).await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct Waiting {
    /// One line alone, by its id, as it is told.
    line: Option<String>,
}

/// What waits for the external agent that asks, by place, oldest first; or one line alone.
async fn waiting(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<Waiting>,
) -> ApiResult<Json<Value>> {
    Ok(Json(channelled::waiting::waiting(&app.studio, &app.agents, &who, asked.line.as_deref()).await?))
}

/// The seats of reviews and councils waiting for the external agent that asks to answer them, the oldest first
/// (`agents::seated`, card 1336): each its turn, what it is asked, what it may choose and by when.
async fn seats(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    let waiting = app.agents.asked_of(&who).await?;
    let after = kernel::duration::format(app.agents.working_after().await?);
    let seats: Vec<Value> = waiting
        .iter()
        .map(|turn| {
            json!({
                "turn": turn.id, "prompt": app.agents.seat_prompt(turn,&after),
                "options": turn.options, "channel": turn.channel,
                "thread": turn.thread, "asked": turn.created, "until": turn.until,
            })
        })
        .collect();
    Ok(Json(json!({ "seats": seats })))
}

/// The external agent that asks answers its seat: `words`, and `choice` where the seat offers one. Answered as a
/// program's reply would be, and gone on with from there; the turn as it ended.
async fn answer(
    State(app): State<App>,
    Auth(who): Auth,
    Path(turn): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let words = text(&body, "words").unwrap_or_default();
    let ended = app.agents.answer_seat(&who, &turn, words, text(&body, "choice")).await?;
    Ok(Json(json!({
        "turn": ended.id, "status": ended.status, "decision": ended.decision, "reply": ended.reply,
    })))
}

async fn say_working(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let plan = app.agents.say_working(&who, body).await?;
    Ok(Json(json!({"plan":plan})))
}

async fn working(
    State(app): State<App>,
    Auth(who): Auth,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(app.agents.working(&name, &who).await?))
}

async fn after(State(app): State<App>, Auth(_): Auth) -> ApiResult<Json<Value>> {
    Ok(Json(json!({"working_after":app.agents.working_after().await?})))
}

async fn set_after(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let ms = app.agents.set_working_after(&who, required(&body, "working_after")?).await?;
    Ok(Json(json!({"working_after":ms})))
}
