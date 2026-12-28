//! The grants people give agents to say things for them (decision 0029,
//! `people::granted`): given, listed, read with their uses, and withdrawn.
//!
//! A grant is given only by a person signed in themselves, directly: never
//! with a key, never by an agent, and never by what the daemon asks of its
//! own routes for somebody (`commands::Within`: the bot, a saved request).
//! Its giver may write in its channel, its agent is there to be named, and
//! the member it addresses is in the channel. Each grant read is settled
//! first: one whose date, uses, condition, giver, agent or channel says it
//! has ended is ended then, and said so (`crate::granted::settled`).

use axum::extract::{Extension, Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use kernel::body::text;
use people::granted::{Asked, not_given_by};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::commands::Within;
use crate::granted::settled;
use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/grants", get(list).post(give))
        .route("/grants/usual", get(usual).put(usual_set))
        .route("/grants/{id}", get(one))
        .route("/grants/{id}/withdraw", post(withdraw))
}

#[derive(Deserialize)]
struct Listed {
    /// Only those given to this agent.
    agent: Option<String>,
}

/// The grants the asker may read, each settled: those they gave and those
/// given to them, or every one for whoever manages the factory.
async fn list(
    State(app): State<App>,
    Auth(who): Auth,
    Query(listed): Query<Listed>,
) -> ApiResult<Json<Value>> {
    let mut grants = Vec::new();
    for grant in app.studio.grants.list(&who).await? {
        if listed.agent.as_deref().is_some_and(|agent| agent != grant.agent) {
            continue;
        }
        grants.push(settled(&app, grant).await);
    }
    Ok(Json(json!({ "grants": grants })))
}

/// One grant, settled, with its uses and those refused under it.
async fn one(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let grant = settled(&app, app.studio.grants.get(&id, &who).await?).await;
    let uses = app.studio.grants.uses(&grant.id).await?;
    Ok(Json(json!({ "grant": grant, "uses": uses })))
}

/// How long a grant lasts where its giver says nothing: `{ "days": 7 }`,
/// `null` for never.
async fn usual(State(app): State<App>, Auth(_who): Auth) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "days": app.studio.grants.usual_days().await? })))
}

/// Says it, as whoever manages the factory: `{ "days": 30 }`, or `{ "days": null }` for never.
async fn usual_set(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let days = match body.get("days") {
        Some(Value::Null) => None,
        Some(days) => Some(days.as_i64().ok_or_else(|| {
            Error::invalid("`days` is a number of days, one or more, or null for a grant that never ends")
        })?),
        None => return Err(Error::invalid("say `days`: a number of days, or null for never").into()),
    };
    Ok(Json(json!({ "days": app.studio.grants.set_usual_days(days, &who).await? })))
}

/// Gives a grant as the asker: `{ "agent", "channel", "to", "days" | "forever", "uses", "why" }`.
async fn give(
    State(app): State<App>,
    Auth(who): Auth,
    within: Option<Extension<Within>>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    if let Some(refused) = not_given_by(&who) {
        return Err(refused.into());
    }
    if within.is_some() {
        return Err(Error::denied(
            "a grant is given by a person directly, never through the bot or a saved request: give it in the \
             client or from your own terminal",
        )
        .into());
    }
    let agent = text(&body, "agent").ok_or_else(|| Error::invalid("say which agent it is for: `agent`"))?;
    let channel =
        text(&body, "channel").ok_or_else(|| Error::invalid("say which channel it is for: `channel`"))?;
    let naming = text(&body, "to")
        .map(|to| to.trim().trim_start_matches('@').to_lowercase())
        .filter(|to| !to.is_empty())
        .ok_or_else(|| Error::invalid("say whom its messages are to, a member of the channel: `to`"))?;
    let channels = &app.studio.channels;
    let reader = channels.may_write(channel, &who).await?;
    let found = channels.get(&reader, channel).await?;
    app.agents.slot_for(agent, &who).await?;
    let agent_actor = format!("agent:{agent}");
    if !found.members.iter().any(|member| member.actor == agent_actor) {
        return Err(Error::invalid(format!(
            "{agent} is not in #{}: an agent says things only where it is a member, so add it there first",
            found.name
        ))
        .into());
    }
    let member = found.members.iter().find(|member| {
        let (kind, id) = member.actor.split_once(':').unwrap_or((member.actor.as_str(), ""));
        match kind {
            "user" => people::handle(&member.name) == naming,
            _ => id == naming || member.name.to_lowercase() == naming,
        }
    });
    let Some(member) = member else {
        return Err(Error::invalid(format!(
            "nobody in #{} is called `{naming}`: a grant addresses a member of its channel, a council, a person or \
             an agent there",
            found.name
        ))
        .into());
    };
    if member.actor == agent_actor {
        return Err(Error::invalid(format!("{agent} would be addressing itself: say another member")).into());
    }
    let forever = body.get("forever").and_then(Value::as_bool).unwrap_or(false);
    let days = body.get("days").and_then(Value::as_i64);
    let lasts = app.studio.grants.lasts(days, forever).await?;
    let asked = Asked {
        agent: agent.to_string(),
        channel: found.id.clone(),
        channel_name: found.name.clone(),
        naming: naming.clone(),
        why: text(&body, "why").unwrap_or_default().to_string(),
        lasts,
        uses: body.get("uses").and_then(Value::as_i64),
        ends_when: crate::granted::ends_when(&app, &body, &who).await?,
    };
    let grant = app.studio.grants.give(&who, asked).await?;
    // Made known in the channel by its speaker, as the owner asked: who may say what there, for whom, and until when.
    let lasting = match grant.until {
        Some(until) => format!("until {}", kernel::clock::rfc3339(until).get(..10).unwrap_or_default()),
        None => "until it is withdrawn".to_string(),
    };
    let said = format!(
        "{} gave {agent} leave to say things to {naming} here, for them, {lasting} (grant {}).",
        grant.giver_name, grant.id
    );
    let _ = channels.post_speaker(&reader, &found.id, &said, studio::Place::default()).await;
    Ok(Json(json!(grant)))
}

/// Withdraws a grant, as its giver or whoever manages the factory.
async fn withdraw(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.studio.grants.withdraw(&id, &who).await?)))
}
