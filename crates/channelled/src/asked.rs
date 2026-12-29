//! A change of a record asked for by whoever may not make it, and decided
//! by a person who could (`told::asks`, `docs/approvals.md`), and a run
//! that waits for a person to let it go on, decided at the same door
//! (`told::goes`): each route a call of it as whoever asks, with nothing
//! decided here but where an agent asked from.

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::{Error, Principal, PrincipalKind};
use serde_json::{Map, Value, json};
use told::{Asks, Came};

use crate::ApiResult;
use crate::{App, Auth};

pub(crate) fn routes() -> Router<App> {
    Router::new()
        .route("/asked", get(listed).post(ask))
        .route("/asked/{id}", get(shown))
        .route("/asked/{id}/approve", post(approve))
        .route("/asked/{id}/decline", post(decline))
        .route("/asked/{id}/withdraw", post(withdraw))
}

pub(crate) fn asks(app: &App) -> Asks {
    Asks::new(&app.journal, &app.studio).reading(&app.engine)
}

fn text<'a>(body: &'a Value, key: &str) -> Option<&'a str> {
    body.get(key).and_then(Value::as_str).filter(|text| !text.trim().is_empty())
}

/// The asks whoever asks made, and those waiting that they could decide;
/// or, said `run`, that run's asks to be let go on, as they are shown to
/// whoever asks, for the run's page.
async fn listed(
    State(app): State<App>,
    Auth(who): Auth,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> ApiResult<Json<Value>> {
    if let Some(run) = query.get("run") {
        return Ok(Json(json!({ "run": run, "asked": asks(&app).of_run(&who, run).await? })));
    }
    Ok(Json(json!({ "asked": asks(&app).listed(&who).await? })))
}

/// One ask, as whoever asks is shown it.
async fn shown(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(asks(&app).shown(&who, &id).await?))
}

/// Asks for `set` of `record`. Made at once where whoever asks may make
/// it; kept and told otherwise, where only scopes are lacking. Where it
/// was asked from is the channel (and thread) said, or, for an agent that
/// says none, the one its turn in hand is in and the thread it was asked
/// under there.
async fn ask(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let record = text(&body, "record").ok_or_else(|| Error::invalid("say which record, as `record`"))?;
    let set: Map<String, Value> = match body.get("set") {
        Some(Value::Object(set)) if !set.is_empty() => set.clone(),
        _ => return Err(Error::invalid("say what is to be set, as `set`: a field and its value each").into()),
    };
    let place = place_of(&app, &who, &body).await?;
    let why = text(&body, "why").unwrap_or_default();
    let came = asks(&app).ask(&who, record, set, why, text(&body, "to"), place).await?;
    Ok(Json(match came {
        Came::Nothing(record) => json!({ "came": "nothing", "record": record }),
        Came::Made(record) => json!({ "came": "made", "record": record }),
        Came::Asked(ask) => {
            // An agent that needs a person for a change is counted as refused by where that came from.
            if who.kind == PrincipalKind::Agent {
                app.agents.refused(&who.id, agents::refusals::PERSON, "record", 1, None).await;
            }
            json!({ "came": "asked", "ask": asks(&app).shown(&who, &ask.id).await?, "to": ask.named })
        }
    }))
}

/// Where something was asked from, for telling whoever asked what came of
/// it: the channel (and thread) said, or, for an agent that says none, the
/// one its turn in hand is in and the thread it was asked under there, or
/// the card it answers on.
///
/// An agent's own turn is leave enough to be told where it is, and is
/// kept as `own`, which nothing a request says sets: `told::asks` asks as
/// it answers whether the agent is there still. Any other channel or
/// thread takes writing in that channel, refused before anything is kept.
pub(crate) async fn place_of(app: &App, who: &Principal, body: &Value) -> ApiResult<Value> {
    let (named, under) = (text(body, "channel"), text(body, "thread"));
    let turn = match who.kind {
        PrincipalKind::Agent => app.agents.asking_in(&who.id).await,
        _ => None,
    };
    if let Some(turn) = &turn
        && let Some(place) = own_turn(app, who, turn, (named, under)).await
    {
        return Ok(place);
    }
    if let Some(channel) = named.or(turn.as_ref().map(|turn| turn.channel.as_str())) {
        let reader = app.studio.channels.may_write(channel, who).await?;
        let thread = match (under, &who.kind) {
            (Some(thread), _) => Some(thread.to_string()),
            (None, PrincipalKind::Agent) => app.agents.asked_under(&reader, &who.id, channel).await,
            (None, _) => None,
        };
        let found = app.studio.channels.get(&reader, channel).await?;
        return Ok(json!({ "channel": found.id, "thread": thread }));
    }
    if who.kind == PrincipalKind::Agent
        && let Some(card) = app.agents.card_in_hand(&who.id).await
    {
        // Asked while it answers on a card: what comes of it is said on that card.
        return Ok(json!({ "card": card }));
    }
    Ok(json!({}))
}

/// The place of the agent `who`'s own `turn`, where `named` and `under`
/// (a channel and a thread, as asked) say no other: nowhere, so that it is
/// told in its inbox, where it could not be told there (the channel is
/// archived or gone), since that refuses no ask. Nothing where they name another.
async fn own_turn(
    app: &App,
    who: &Principal,
    turn: &agents::AskingIn,
    (named, under): (Option<&str>, Option<&str>),
) -> Option<Value> {
    let channels = &app.studio.channels;
    if let Some(named) = named
        && !channels.is_called(&turn.channel, named).await
    {
        return None;
    }
    let Ok(reader) = channels.may_be_told(&turn.channel, who).await else { return Some(json!({})) };
    let thread = app.agents.asked_in_thread(&reader, turn).await;
    if let Some(under) = under {
        // Any message of a thread names it.
        let said = channels.message(&reader, under).await.ok()?;
        if Some(said.thread.unwrap_or(said.id)) != thread {
            return None;
        }
    }
    Some(json!({ "channel": reader.channel(), "thread": thread, "own": true }))
}

/// Whether `who` may be shown the ask `id`, asked before anything is
/// decided or taken back: each answer below is the ask as it is shown,
/// so one who may decide it and not read it (`blueprints:run` without
/// `blueprints:read`, or a key of the asker's that reads no record)
/// would otherwise have it decided and then be refused.
async fn may_be_shown(app: &App, who: &Principal, id: &str) -> ApiResult<()> {
    asks(app).shown(who, id).await?;
    Ok(())
}

async fn approve(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    may_be_shown(&app, &who, &id).await?;
    asks(&app).decide(&who, &id, true, "").await?;
    Ok(Json(asks(&app).shown(&who, &id).await?))
}

/// Declined, with why where it is said.
async fn decline(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    let body = body.map(|Json(body)| body).unwrap_or_default();
    may_be_shown(&app, &who, &id).await?;
    asks(&app).decide(&who, &id, false, text(&body, "why").unwrap_or_default()).await?;
    Ok(Json(asks(&app).shown(&who, &id).await?))
}

/// Taken back by whoever asked for it.
async fn withdraw(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    may_be_shown(&app, &who, &id).await?;
    asks(&app).withdraw(&who, &id).await?;
    Ok(Json(asks(&app).shown(&who, &id).await?))
}
