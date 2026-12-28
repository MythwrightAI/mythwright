//! Channels: what is said in them, what is attached there, and who is in
//! each.
//!
//! Every route here asks the channel itself before it reads or writes
//! anything of it (`studio::Channels::may_read`, `may_write`,
//! `may_find`, or a method that takes whoever asks): a channel kept to
//! its members answers whoever is not one of them as a channel that is
//! not there does, after the scope has refused whoever lacks it.

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use kernel::Error;
use runner::{ProcessFilter, ProcessInfo};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::ApiResult;
use crate::strings;
use crate::{App, Auth};
use kernel::body::{required, text};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/channels", get(channels).post(channel_create))
        .route("/channels/{id}", get(channel))
        .route("/channels/{id}", delete(channel_remove))
        // Called something else, said what it is for, and who manages it (`channelled/src/renamed.rs`).
        .route("/channels/{id}", patch(crate::renamed::rename))
        .route("/channels/{id}/managers", post(crate::renamed::managers))
        .route("/channels/{id}/messages", get(messages).post(message_post))
        // What a channel offers its agents of discussions (`talk::discussed`).
        .route("/channels/{id}/discussing", get(discussing))
        .route("/channels/{id}/discussions/{root}/end", post(discussion_end))
        // What is applied for a channel, as the Channel tab of the Tools panel lists it.
        .route("/channels/{id}/running", get(running))
        // A file is bigger than anything else that is sent here.
        .route(
            "/channels/{id}/attachments",
            post(attachment_add)
                .layer(DefaultBodyLimit::max(studio::attachments::MAX_ATTACHMENT_BYTES + 4096)),
        )
        // What was put there for a message never sent, let go by whoever put it (card 1184).
        .route("/channels/{id}/attachments/{attachment}", delete(attachment_let_go))
        .route("/attachments/{id}", get(attachment))
        .route("/attachments/{id}/view", get(attachment_view))
        .route("/channels/{id}/members", post(channel_add_person))
        .merge(crate::kept::routes())
        .merge(crate::invitations::routes())
        .merge(crate::limits::routes())
        .merge(crate::archived::routes())
        .route("/people", get(people))
}

async fn channels(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "channels": app.studio.channels.readable(&who).await? })))
}

async fn channel_create(
    State(app): State<App>,
    Auth(who): Auth,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    // Read before anything is made: a channel that names a workspace or
    // a project there is not, or that whoever makes it does not open, or
    // a project and a workspace both, is not made. With neither said it
    // is the usual workspace's own, which is asked the same: a channel is
    // a project's or a workspace's, and is written with which.
    let belongs = crate::belonging(&body)?;
    who.require("channels:write")?;
    let place = crate::opened(&app.studio, belongs, &who).await?;
    let channels = match (belongs, &place) {
        (studio::Belongs::Project(_), _) | (_, None) => app.studio.channels.clone(),
        (_, Some(workspace)) => app.studio.channels.asked_in(workspace),
    };
    let (name, topic) = (required(&body, "name")?, text(&body, "topic").unwrap_or_default());
    // Kept to its members, and whether its agents are asked nowhere
    // else, which is said of a kept one.
    let (kept, alone) = (crate::kept::flag(&body, "kept")?, crate::kept::flag(&body, "alone")?);
    // Who is in it from the first, beside whoever makes it: the people
    // in the write that makes it, and each agent brought in after, which
    // is asked before anything is made whether it could be.
    let (people, agents) = crate::kept::members(&app, &who, &body).await?;
    app.agents.could_be_in(&agents, kept, alone, &who).await?;
    let asked =
        studio::door::Asked { name, project: text(&body, "project"), topic, kept, alone, members: &people };
    let channel = channels.create_as(asked, &who).await?;
    if agents.is_empty() {
        return Ok(Json(json!(channel)));
    }
    for agent in &agents {
        app.agents.bring_in(&channel.id, agent, &who).await.map_err(|refused| {
            let made = studio::door::called(&channel);
            Error::conflict(format!(
                "{made} was made, and `{agent}` was not brought into it: {}",
                refused.message
            ))
        })?;
    }
    let reader = app.studio.channels.may_find(&channel.id, &who).await?;
    Ok(Json(json!(app.studio.channels.get(&reader, &channel.id).await?)))
}

async fn channel(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let reader = app.studio.channels.may_read(&id, &who).await?;
    Ok(Json(json!(app.studio.channels.get(&reader, &id).await?)))
}

#[derive(Deserialize)]
struct MessagesQuery {
    before: Option<String>,
    limit: Option<usize>,
    /// A message: read the thread it is part of instead of the channel.
    thread: Option<String>,
}

async fn messages(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(query): Query<MessagesQuery>,
) -> ApiResult<Json<Value>> {
    // A thread is read in the channel of the path: a message of another
    // channel names nothing here.
    let (channels, reader) = (&app.studio.channels, app.studio.channels.may_read(&id, &who).await?);
    let mut messages = match &query.thread {
        Some(message) => channels.thread(&reader, message).await?,
        None => channels.messages(&reader, &id, query.before.as_deref(), query.limit.unwrap_or(100)).await?,
    };
    // A file of a project something names is read as whoever reads the message may read it.
    served::attachments::seen_all(&app.studio, &who, &mut messages).await;
    Ok(Json(json!({ "messages": messages })))
}

#[derive(Deserialize)]
struct RemoveQuery {
    /// Whatever says it posts there.
    #[serde(default)]
    force: bool,
}

/// Takes a channel away into the Trash, with what was said in it. The
/// owner's to do, and refused while something that is running says it
/// posts there, unless told to all the same: its next word would be said
/// to nothing.
async fn channel_remove(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(how): Query<RemoveQuery>,
) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    // Found as whoever asks finds it: the owner's scope is asked, and of
    // a channel kept to its members whether they read it.
    let found = app.studio.channels.may_find(&id, &who).await?;
    let channel = app.studio.channels.get(&found, &id).await?;
    if !how.force {
        let filter = ProcessFilter { live_only: true, limit: 10_000, ..ProcessFilter::default() };
        let live = app.engine.processes(filter).await?;
        let posting = posts_in(&channel, &live);
        if let Some(first) = posting.first() {
            let named: Vec<String> =
                posting.iter().map(|one| format!("`{}` ({}, {})", one.key, one.behaviour, one.id)).collect();
            return Err(Error::conflict(format!(
                "#{} is where {} {}, and {} running. Stop it first (`{cli} stop {}`), or remove the channel all the \
                 same with `--force`: what it says there next will fail",
                channel.name,
                named.join(" and "),
                if posting.len() == 1 { "posts" } else { "post" },
                if posting.len() == 1 { "it is" } else { "they are" },
                first.id,
                cli = brand::CLI,
            ))
            .into());
        }
    }
    // Into the Trash, which is the one door: or for good where the
    // factory keeps nothing that is deleted.
    let (gone, trash) = crate::trashed::of(&app).delete_channel(&channel.id, &who).await?;
    // What agents were asked there was kept with what had been said there.
    app.agents.forget_channel(&gone.id).await?;
    app.studio.workspaces.forgot_channel(&gone.id).await?;
    let mut answer = crate::trashed::moved(&app, trash).await;
    answer["id"] = json!(gone.id);
    answer["name"] = json!(gone.name);
    if gone.kept {
        answer["title"] = json!(gone.title);
    }
    Ok(Json(answer))
}

/// What is running for a channel: the instances that say they post
/// there, as [`posts_in`] finds them, each as an instance is shown. A
/// list of every live instance is bounded (`/processes`), and which of
/// them post in a channel is a rule of the daemon's, so it is said here
/// once and not worked out by a page from part of the list. For whoever
/// reads the channel and may read what is applied.
async fn running(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let channels = &app.studio.channels;
    let reader = channels.may_read(&id, &who).await?;
    who.require("blueprints:read")?;
    let channel = channels.get(&reader, &id).await?;
    let filter = ProcessFilter { live_only: true, limit: 10_000, ..ProcessFilter::default() };
    let live = app.engine.processes(filter).await?;
    let posting: Vec<ProcessInfo> = posts_in(&channel, &live).into_iter().cloned().collect();
    Ok(Json(json!({ "channel": channel.id, "instances": app.engine.shown(posting) })))
}

pub(crate) use talk::bots::posts_in;

async fn message_post(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    // What the layer in front of every route found of a grant the request named (decision 0029): read here alone.
    voucher: Option<axum::Extension<studio::granted::Voucher>>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    if let Some(axum::Extension(voucher)) = voucher {
        return crate::vouched::post(&app, &who, &id, &body, voucher).await;
    }
    // What goes with it was put here first, and is named by id. With
    // something attached, a message need say nothing.
    let attached = strings(&body, "attachments").unwrap_or_default();
    // What an agent posts for itself while it is answering somebody in a
    // thread of this channel is said in that thread, as its answer will
    // be, unless it says a thread or says the channel itself (`top`): a
    // page it made for whoever asked is theirs to find where they asked.
    // Anybody else, an agent with nothing in hand here, and one asked in
    // the channel itself, post where they say, as they always did.
    let top = body.get("top").and_then(Value::as_bool).unwrap_or(false);
    let reader = app.studio.channels.may_write(&id, &who).await?;
    let asked = match (&who.kind, text(&body, "thread")) {
        (kernel::PrincipalKind::Agent, None) if !top => app.agents.asked_under(&reader, &who.id, &id).await,
        _ => None,
    };
    // An agent with a turn in hand here says what wrote it as its answer will.
    let model = match who.kind {
        kernel::PrincipalKind::Agent => app.agents.model_in_hand(&reader, &who.id, &id).await,
        _ => None,
    };
    // And which project it is of, as its own answers say it.
    let about = match who.kind {
        kernel::PrincipalKind::Agent => app.agents.slot(&who.id).await.ok().and_then(|slot| slot.project),
        _ => None,
    };
    let place = studio::Place {
        reply_to: text(&body, "reply_to"),
        thread: text(&body, "thread").or(asked.as_deref()),
        model: model.as_deref(),
        attachments: &attached,
        // What its author marks it as: a plan, something to discuss.
        mark: text(&body, "mark"),
        about: about.as_deref(),
        ..studio::Place::default()
    };
    let said = if attached.is_empty() { required(&body, "body")? } else { text(&body, "body").unwrap_or("") };
    let message = app.studio.channels.post_at(&id, &who, said, place).await?;
    // What a file of a project it names is now, as whoever posted it may read it.
    let mut answered = [message];
    served::attachments::seen_all(&app.studio, &who, &mut answered).await;
    let [message] = &answered;
    let mut said = json!(message);
    // Said to whoever posts and to nobody after: not everybody who reads this opens the file's project.
    if app.agents.kept_from_some(&message.channel, &message.attachments).await {
        said["kept_from_some"] = json!(true);
    }
    Ok(Json(said))
}

/// What a channel offers its agents of discussions, as whoever reads it
/// may see: nothing where it offers none.
async fn discussing(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    let channels = &app.studio.channels;
    let reader = channels.may_read(&id, &who).await?;
    let channel = channels.get(&reader, &id).await?;
    let offered = channels.discussing(&channel.id);
    let open = channels.discussions_in(&reader, &channel.id).await?;
    let open: Vec<Value> = open
        .iter()
        .map(|one| json!({ "root": one.root, "status": one.status, "stretch": one.stretch }))
        .collect();
    Ok(Json(json!({
        "channel": channel.id,
        "settings": offered.as_ref().map(|settings| settings.said()),
        "taking": offered.map(|settings| settings.taking()).unwrap_or_default(),
        "discussions": open,
    })))
}

/// Ends a discussion of a channel, going or waiting for a person, as
/// whoever writes there: what its stretch has in hand is called off, as a
/// stop calls it off, once it is said to have been ended by them.
async fn discussion_end(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, root)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let ended = app.studio.channels.end_discussion(&who, &id, &root).await?;
    // A stretch is held by the text, or by the behaviour that took its place.
    for held_by in ["std/discussion", "std/discussion@2"] {
        let filter = ProcessFilter {
            live_only: true,
            behaviour: Some(held_by.into()),
            limit: 100_000,
            ..Default::default()
        };
        let stretches = app.engine.processes(filter).await?;
        for stretch in stretches.iter().filter(|one| one.params["root"] == json!(root)) {
            app.engine.stop(&stretch.id).await?;
        }
    }
    Ok(Json(
        json!({ "root": ended.root, "status": ended.status, "turns": ended.turns, "stretch": ended.stretch }),
    ))
}

#[derive(Deserialize)]
struct AttachQuery {
    name: String,
    /// Where whoever attaches it has it, as their system has it whole: a
    /// file of a project there is posted as that file (`posted`).
    from: Option<String>,
}

/// Keeps a file to go with a message that is about to be posted in this
/// channel. The body is the file as it is; what kind of thing it is, is
/// what the request says it is, or else what its name says.
async fn attachment_add(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(query): Query<AttachQuery>,
    headers: axum::http::HeaderMap,
    bytes: axum::body::Bytes,
) -> ApiResult<Json<Value>> {
    let channels = &app.studio.channels;
    let reader = channels.may_write(&id, &who).await?;
    let channel = channels.get(&reader, &id).await?;
    let media = headers.get(axum::http::header::CONTENT_TYPE).and_then(|value| value.to_str().ok());
    let file = match &query.from {
        Some(from) => served::attachments::recognised(&app.studio, &who, &channel, from, &bytes).await,
        None => None,
    };
    if let Some((project, path)) = file {
        who.require("channels:write")?;
        let mut kept =
            channels.attachments.add_file(&reader, &channel.id, &who.actor(), &project, &path).await?;
        served::attachments::seen(&app.studio, &who, &mut kept).await;
        return Ok(Json(json!(kept)));
    }
    let kept =
        channels.attachments.add(&reader, &channel.id, &who, &query.name, media, bytes.to_vec()).await?;
    Ok(Json(json!(kept)))
}

/// Lets go of something put in a channel for a message that was never sent:
/// whoever put it took it out of what they write (`Attachments::let_go`).
async fn attachment_let_go(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, attachment)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    who.require("channels:write")?;
    let channels = &app.studio.channels;
    let reader = channels.may_write(&id, &who).await?;
    let channel = channels.get(&reader, &id).await?;
    channels.attachments.let_go(&reader, &channel.id, &who.actor(), &attachment).await?;
    Ok(Json(json!({ "let_go": attachment })))
}

/// An attachment that is a page, as it is shown in a channel
/// (`served::attachments::view`).
async fn attachment_view(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(asked): Query<Whole>,
) -> ApiResult<axum::response::Response> {
    Ok(served::attachments::view(&app.studio, &who, &id, asked.whole.is_some_and(|whole| whole == "1"))
        .await?)
}

/// `?whole=1`: the view with no padding of its own, for a page that fills its box.
#[derive(serde::Deserialize)]
struct Whole {
    whole: Option<String>,
}

/// The file of an attachment (`served::attachments::file_of`), or the part
/// of it a player asks for (`Range`).
async fn attachment(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    headers: axum::http::HeaderMap,
) -> ApiResult<axum::response::Response> {
    let range = headers.get(axum::http::header::RANGE).and_then(|said| said.to_str().ok());
    Ok(served::attachments::file_of(&app.studio, &who, &id, range).await?)
}

/// The people with an account on this installation: who can be added to a
/// channel. Names only; an address is its owner's and an administrator's.
async fn people(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("channels:read")?;
    let people: Vec<Value> = app
        .studio
        .identity
        .accounts()
        .await?
        .into_iter()
        .map(|account| json!({ "actor": account.principal().actor(), "name": account.name }))
        .collect();
    Ok(Json(json!({ "people": people })))
}

/// Adds somebody to a channel: a person who has an account here, or an
/// agent that is there (`agent:<its name>`), which is brought in as an
/// agent is brought into any channel.
async fn channel_add_person(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    // Whoever may write in a channel adds to it: of one kept to its
    // members, one of them, and nobody adds themselves to one. A person
    // is added straight away or invited, as the channel says (card 278);
    // an agent is brought in straight away, having no inbox to accept from.
    let reader = app.studio.channels.may_write(&id, &who).await?;
    let actor = required(&body, "actor")?;
    let (person, invitation) = match actor.strip_prefix("agent:") {
        Some(agent) => {
            app.agents.bring_in(&id, agent, &who).await?;
            (None, None)
        }
        None => {
            let person = crate::kept::person(&app, actor).await?;
            match app.studio.channels.invite(&reader, &id, actor, &person.name, &who).await? {
                talk::invited::Invited::Added(_) => (Some(person), None),
                talk::invited::Invited::Asked(invitation) => (Some(person), Some(invitation)),
            }
        }
    };
    let found = app.studio.channels.get(&reader, &id).await?;
    let unopened = person.and_then(|person| app.studio.channels.unopened_by(&found, actor, &person.name));
    let mut channel = json!(found);
    if let Some(unopened) = unopened {
        channel["unopened"] = json!(unopened);
    }
    if let Some(invitation) = invitation {
        channel["invitation"] = json!(invitation);
    }
    Ok(Json(channel))
}
