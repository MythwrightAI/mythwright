//! A channel to make an extension in with an agent (card 1123): the person who asks, an agent of the factory that is
//! running, and the factory's conductor, in a channel named for the extension to be. As it opens, the conductor says
//! there, for the person, how an extension is made, with a link to the guide (`docs/extensions.md`, `mw help
//! extension`); and then tells the agent, by its name, what the channel is for, which is the agent's first turn there.
//!
//! What either says is words of `behaviours/std/prompts/conductor/` (`agents::prompts::EXTENSION_EXPLAINED` and
//! `EXTENSION_ASKED`), read as they are told: the factory's own where it changed them, else as they ship.
//!
//! Nothing here installs anything: installing a package takes `admin` (`POST /api/packages`), and what the agent
//! writes is installed by the person when they have looked at it. Opening the channel takes what making a channel
//! with an agent in it takes: `channels:write`, and `agents:write` to bring the agent in.

use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use kernel::Error;
use kernel::body::{required, text};
use serde_json::{Value, json};

use crate::{ApiResult, App, Auth};

/// Where the guide to making an extension is opened in the client: the page about the program, at its guide.
pub const GUIDE: &str = "/about#docs/extensions";

pub fn routes() -> Router<App> {
    Router::new().route("/packages/create", post(opened))
}

/// `POST /api/packages/create`: `{ "name": "tracker", "agent": "builder", "workspace"? }`, answered with the channel.
async fn opened(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    who.require("channels:write")?;
    let name = kernel::text::slug(required(&body, "name")?);
    if name.is_empty() {
        return Err(Error::invalid(
            "an extension is called by a word of small letters, digits and `-` (`tracker`): say what it is to be called",
        )
        .into());
    }
    let agent = required(&body, "agent")?;
    // Before anything is said of the agent: a workspace whoever asks is not shown is not there for them. One they do
    // not open is refused in words of this door's own, since no `project` is said here.
    let belongs = text(&body, "workspace").map_or(studio::Belongs::Nothing, studio::Belongs::Workspace);
    let workspace =
        crate::opened(&app.studio, belongs, &who).await.map_err(|refused| match refused.kind {
            kernel::ErrorKind::Denied => Error::denied(
                "the channel to make an extension in is a workspace's own, and you do not open the workspace this one \
                 would be in: say a `workspace` you are one of the people of, or ask one of its people to let you in",
            ),
            _ => refused,
        })?;
    // Asked before anything is made: one that does not run here, or is stopping, would not hear what it is told.
    let slot = app.agents.slot_for(agent, &who).await?;
    if !slot.active || slot.leaving || slot.external() {
        return Err(Error::invalid(format!(
            "`{agent}` is not running in this factory, and would not hear what it is asked: choose an agent that is \
             (`{} agent list`)",
            brand::CLI
        ))
        .into());
    }
    app.agents.could_be_in(&[agent.to_string()], false, false, &who).await?;
    let channels = match &workspace {
        Some(workspace) => app.studio.channels.asked_in(workspace),
        None => app.studio.channels.clone(),
    };
    let called = format!("extension-{name}");
    let topic = format!("Making the extension {name} with {agent}.");
    let asked = studio::door::Asked { name: &called, topic: &topic, ..studio::door::Asked::default() };
    let channel = channels.create_as(asked, &who).await?;
    let made = studio::door::called(&channel);
    let unfinished = |refused: Error| {
        Error::conflict(format!("{made} was made, and not all of it was set up: {}", refused.message))
    };
    app.agents.bring_in(&channel.id, agent, &who).await.map_err(unfinished)?;
    // Called nothing yet, whoever asked is not called that to their agent.
    let person = match who.name.as_str() {
        kernel::UNNAMED => "the person who opened this channel",
        named => named,
    };
    let engine = Some(&app.engine);
    let with = [
        ("product", brand::DISPLAY),
        ("cli", brand::CLI),
        ("name", name.as_str()),
        ("agent", agent),
        ("person", person),
        ("guide", GUIDE),
    ];
    // Said by the leave of whoever asked, who made the channel and is in it: the conductor comes to it by what it says.
    let reader = app.studio.channels.may_write(&channel.id, &who).await?;
    for prompt in [&agents::prompts::EXTENSION_EXPLAINED, &agents::prompts::EXTENSION_ASKED] {
        let words = prompt.told(engine, None, &with);
        let place = studio::Place::default();
        app.studio.channels.post_speaker(&reader, &channel.id, &words, place).await.map_err(unfinished)?;
    }
    Ok(Json(json!(app.studio.channels.get(&reader, &channel.id).await?)))
}
