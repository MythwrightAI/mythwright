//! A channel's details changed: called something else (`talk::renamed`),
//! an open one by its name and one kept to its members by its title, and
//! what it says it is for (`talk::managed`); and who manages it, which is
//! who may do either. Each is asked of whoever manages it
//! (`talk::managed::may_manage`) beside its door.
//!
//! It asks the channel first, as every route of a channel does: one kept
//! from whoever asks answers as a channel that is not there.

use axum::Json;
use axum::extract::{Path, State};
use kernel::Error;
use runner::{ProcessFilter, ProcessInfo};
use serde_json::{Value, json};

use crate::ApiResult;
use crate::{App, Auth};
use kernel::body::{required, text};

/// Calls a channel what `name` says, and has it say it is for what
/// `topic` says, either or both, as whoever manages it. A name is refused
/// while something that is running names it by what it is called, and
/// while an agent is asked something there (`Agents::rename_channel`).
pub(crate) async fn rename(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let (to, topic) = (text(&body, "name"), body.get("topic").and_then(Value::as_str));
    let asks_first = match body.get("asks_first") {
        None | Some(Value::Null) => None,
        Some(Value::Bool(asks)) => Some(*asks),
        Some(_) => {
            return Err(Error::invalid(
                "`asks_first` is true, for a person added to be asked first, or false, for them to be added \
                 straight away",
            )
            .into());
        }
    };
    let (reader, mut channel) = app.studio.channels.writable(&id, &who).await?;
    studio::managed::may_manage(&channel, &who)?;
    // How its invitations go (card 278), said first: it is no part of what it is called.
    if let Some(asks) = asks_first {
        channel = app.studio.channels.ask_first(&reader, &channel.id, asks, &who).await?;
        if to.is_none() && topic.is_none() {
            return Ok(Json(json!(channel)));
        }
    }
    let Some(to) = to else {
        let Some(topic) = topic else {
            return Err(Error::invalid(
                "say what the channel is to be called (`name`), what it is for (`topic`), or whether a person \
                 added is asked first (`asks_first`)",
            )
            .into());
        };
        return Ok(Json(json!(app.studio.channels.describe(&reader, &channel.id, topic, &who).await?)));
    };
    if channel.archived.is_some() {
        return Err(studio::renamed::unarchive_first(&channel).into());
    }
    if studio::renamed::renaming(&channel, to)?.is_some() {
        let filter = ProcessFilter { live_only: true, limit: 10_000, ..ProcessFilter::default() };
        let live = app.engine.processes(filter).await?;
        let naming = named_by_name(&channel, &live);
        if let Some(first) = naming.first() {
            let named: Vec<String> =
                naming.iter().map(|one| format!("`{}` ({}, {})", one.key, one.behaviour, one.id)).collect();
            return Err(Error::conflict(format!(
                "{} is where {} {}, and {} running: it finds the channel by what it is called, and would make \
                 another of that name. Stop it first (`{cli} stop {}`), then rename the channel",
                studio::door::called(&channel),
                named.join(" and "),
                if naming.len() == 1 { "posts" } else { "post" },
                if naming.len() == 1 { "it is" } else { "they are" },
                first.id,
                cli = brand::CLI,
            ))
            .into());
        }
    }
    let renamed = app.agents.rename_channel(&channel.id, to, &who).await?;
    match topic {
        Some(topic) => {
            Ok(Json(json!(app.studio.channels.describe(&reader, &renamed.id, topic, &who).await?)))
        }
        None => Ok(Json(json!(renamed))),
    }
}

/// Makes somebody in a channel one of its managers (`manages: true`) or
/// no longer one, as whoever manages it.
pub(crate) async fn managers(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let member = required(&body, "member")?;
    let Some(manages) = body.get("manages").and_then(Value::as_bool) else {
        return Err(Error::invalid("say whether they are to manage it (`manages`: true or false)").into());
    };
    let reader = app.studio.channels.may_write(&id, &who).await?;
    Ok(Json(json!(app.studio.channels.manage(&reader, &id, member, manages, &who).await?)))
}

/// What says it posts in `channel`, as `posts_in` finds it, naming it by
/// what it is called and not by its id: an open one by its name, and one
/// kept to its members by what its title comes to, which is how making
/// sure of a kept channel finds it again (`Channels::ensure_as`).
fn named_by_name<'a>(channel: &studio::Channel, live: &'a [ProcessInfo]) -> Vec<&'a ProcessInfo> {
    let by_name = |said: Option<&Value>| {
        said.and_then(Value::as_str).is_some_and(|said| {
            let said = said.trim_start_matches('#');
            match (channel.kept, &channel.title) {
                _ if said == channel.id => false,
                (true, Some(title)) => kernel::text::slug(title) == kernel::text::slug(said),
                _ => said == channel.name,
            }
        })
    };
    let names = |one: &ProcessInfo| by_name(one.params.get("channel")) || by_name(one.state.get("channel"));
    let found: Vec<&ProcessInfo> = live.iter().filter(|one| names(one)).collect();
    // Of an instance and what it started, the one at the top: stopping that stops the rest.
    let under = |one: &ProcessInfo| {
        one.parent.as_ref().is_some_and(|parent| found.iter().any(|other| &other.id == parent))
    };
    found.iter().copied().filter(|one| !under(one)).collect()
}
