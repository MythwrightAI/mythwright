//! Somebody's inbox: the box of things addressed to them
//! (`talk::inbox`), read, marked read and put away by its owner.
//!
//! No route here takes whose box is meant: it is the box of whoever
//! asks, a person, an agent with its own credential, or a key as its
//! maker where the key itself was given the scope. So a line that is
//! somebody else's is one that is not there, in the same words, for
//! whoever asks and whatever they hold. What a line says of a message
//! is read from the message as whoever asks may read it now
//! (`Channels::inbox_of`).
//!
//! News said from an event is a line of the box as any other (`notice`,
//! `talk::notices`; card 1307 took away the bell that was a shelf of its
//! own). Beside the lines, the kinds of notice (`/inbox/kinds`), and
//! whoever asks choosing which of them they are told (`/inbox/chosen`).

use axum::extract::{Path, Query, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use kernel::{Error, Principal};
use serde::Deserialize;
use serde_json::{Value, json};
use talk::inbox::{Line, READ};
use talk::notices::KindAsked;
use talk::tabs::{Tab, Tabs};

use crate::ApiResult;
use crate::{App, Auth};

pub(crate) fn routes() -> Router<App> {
    Router::new()
        .route("/inbox", get(inbox))
        .route("/inbox/tabs", get(tabs))
        .route("/inbox/tabs/{kind}", put(set_tab))
        .route("/inbox/read", post(read_in))
        .route("/inbox/{id}", get(line))
        .route("/inbox/{id}/reply", post(reply))
        .route("/inbox/{id}/read", post(read))
        .route("/inbox/{id}/unread", post(unread))
        .route("/inbox/{id}/away", post(away))
        .route("/inbox/kinds", get(kinds))
        .route("/inbox/kinds/{kind}", put(set_kind).delete(remove_kind))
        .route("/inbox/chosen/{kind}", put(choose))
}

#[derive(Deserialize)]
struct Of {
    project: Option<String>,
}

/// That `project`, said in a query or a body, is there for `who`: asked
/// before it is looked up, whose words say the new id of one renamed.
async fn opened(app: &App, who: &Principal, project: &str) -> ApiResult<()> {
    if !who.opens(project) {
        return Err(Error::not_found(format!("there is no project `{project}`")).into());
    }
    app.studio.projects.get(project).await?;
    Ok(())
}

/// Every kind of notice, with what stands for whoever asks, of a project where one is said.
async fn kinds(State(app): State<App>, Auth(who): Auth, Query(of): Query<Of>) -> ApiResult<Json<Value>> {
    if let Some(project) = &of.project {
        opened(&app, &who, project).await?;
    }
    Ok(Json(json!({ "kinds": app.studio.channels.notice_kinds(&who, of.project.as_deref()).await? })))
}

/// Makes or changes a kind of notice, checked against what its event is described as.
async fn set_kind(
    State(app): State<App>,
    Auth(who): Auth,
    Path(kind): Path<String>,
    Json(asked): Json<KindAsked>,
) -> ApiResult<Json<Value>> {
    let channels = &app.studio.channels;
    let was = channels.notice_kinds(&who, None).await?.into_iter().find(|one| one.kind.kind == kind);
    let topic = asked.topic.clone().or(was.map(|was| was.kind.topic)).unwrap_or_default();
    let spec = app.engine.registry().own_events().iter().find(|spec| spec.topic == topic.trim()).cloned();
    Ok(Json(json!({ "kind": channels.set_notice_kind(&who, &kind, asked, spec).await? })))
}

/// Takes a kind of notice away: one that ships is turned off instead.
async fn remove_kind(
    State(app): State<App>,
    Auth(who): Auth,
    Path(kind): Path<String>,
) -> ApiResult<Json<Value>> {
    app.studio.channels.remove_notice_kind(&who, &kind).await?;
    Ok(Json(json!({ "removed": kind })))
}

#[derive(Deserialize)]
struct Choice {
    /// Whether it is told; nothing takes the choice back.
    told: Option<bool>,
    project: Option<String>,
    /// For everybody of the project, by whoever manages it.
    #[serde(default)]
    whole: bool,
}

/// Says whether notices of a kind are told to whoever asks, or to everybody of a project.
async fn choose(
    State(app): State<App>,
    Auth(who): Auth,
    Path(kind): Path<String>,
    Json(choice): Json<Choice>,
) -> ApiResult<Json<Value>> {
    if let Some(project) = &choice.project {
        opened(&app, &who, project).await?;
    }
    let channels = &app.studio.channels;
    let told =
        channels.choose_notice(&who, &kind, choice.project.as_deref(), choice.whole, choice.told).await?;
    Ok(Json(json!({ "kind": kind, "told": told })))
}

#[derive(Deserialize)]
struct Asked {
    tab: Option<Tab>,
    /// What was put away too.
    #[serde(default)]
    all: bool,
    /// Only what is delivered to whoever asks: of an external agent, the kinds its slot hears (`heard`).
    #[serde(default)]
    heard: bool,
}

/// The lines of whoever asks, the latest first, and how many wait unread
/// in the whole box. With `heard`, only the lines delivered to them: what
/// follows a box asks so (`inbox --follow`).
async fn inbox(
    State(app): State<App>,
    Auth(who): Auth,
    Query(asked): Query<Asked>,
) -> ApiResult<Json<Value>> {
    let (tabs, mut lines, counts) = app.studio.channels.inbox_tab(&who, asked.all, asked.tab).await?;
    if asked.heard {
        heard(&app, &who, &mut lines, |line| line.line.kind.as_str()).await?;
    }
    let lines: Vec<_> = lines.iter().map(|shown| placed(&tabs, shown)).collect();
    Ok(Json(json!({ "lines": lines, "unread": counts.messages+counts.notifications,"unread_by_tab":counts })))
}

async fn tabs(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Tabs>> {
    Ok(Json(app.studio.channels.inbox.tabs(&who).await?))
}

#[derive(Deserialize)]
struct TabChoice {
    tab: Tab,
}

async fn set_tab(
    State(app): State<App>,
    Auth(who): Auth,
    Path(kind): Path<String>,
    Json(choice): Json<TabChoice>,
) -> ApiResult<Json<Value>> {
    app.studio.channels.inbox.set_tab(&who, kind.clone(), choice.tab).await?;
    Ok(Json(json!({"kind":kind,"tab":choice.tab})))
}

fn placed(tabs: &Tabs, shown: &talk::inboxed::Shown) -> Value {
    let mut value = json!(shown);
    value["tab"] = json!(tabs.shown(shown));
    value
}

/// Keeps of `lines` of the box of whoever asks those delivered to them: of an agent, the kinds of line its slot
/// hears (`agents::hears`), asked of its row as they are handed on, so that a change holds from the next line told.
/// A person's, a key's and a box of an agent that hears every kind are kept whole. What hands on a box (`inbox
/// --follow`, and what waits for an agent as it connects) asks this, and the box itself keeps every line.
pub(crate) async fn heard<T>(
    app: &App,
    who: &Principal,
    lines: &mut Vec<T>,
    kind: impl Fn(&T) -> &str,
) -> Result<(), Error> {
    if who.kind != kernel::PrincipalKind::Agent {
        return Ok(());
    }
    if let Some(slot) = app.agents.find(&who.id).await? {
        lines.retain(|line| slot.delivered(kind(line)));
    }
    Ok(())
}

/// One line of whoever asks, put away or not, as they are shown it: for
/// a page of the line itself. Somebody else's answers as one that is
/// not there.
async fn line(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let channels = &app.studio.channels;
    let mut shown = channels.inbox_line(&who, &id).await?;
    let tabs = channels.inbox.tabs(&who).await?;
    if shown.line.kind == talk::inbox::Kind::Notice {
        let (latest, messages) = channels.inbox.thread(&who, &id).await?;
        shown.line = latest;
        let mut value = placed(&tabs, &shown);
        value["thread"] = json!(messages);
        let mut actions = json!({});
        if !shown.line.about.is_empty() {
            actions["open"] = json!(shown.line.about);
        }
        if who.can(talk::inbox::WRITE)
            && channels
                .notice_kinds(&who, shown.line.project.as_deref())
                .await?
                .iter()
                .any(|kind| kind.kind.kind == shown.line.why)
        {
            actions["off"] = json!(shown.line.why);
        }
        value["actions"] = actions;
        return Ok(Json(value));
    }
    Ok(Json(placed(&tabs, &shown)))
}

#[derive(Deserialize)]
struct Reply {
    body: String,
}

async fn reply(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(asked): Json<Reply>,
) -> ApiResult<Json<Value>> {
    let inbox = &app.studio.channels.inbox;
    who.require(talk::inbox::WRITE)?;
    let shown = app.studio.channels.inbox_line(&who, &id).await?;
    // An agent answers from its own conversation line. It never needs
    // the id of the notice in the sender's box.
    if shown.line.kind == talk::inbox::Kind::Message && shown.said.is_some_and(|said| said.conversation) {
        let message = app
            .studio
            .channels
            .post(&shown.line.place, &who, &asked.body, shown.line.said_by.as_deref())
            .await?;
        return Ok(Json(json!({"message":message.id})));
    }
    if shown.line.kind != talk::inbox::Kind::Notice {
        return Err(Error::invalid("Choose a notice or a conversation to reply to.").into());
    }
    let mut agents = Vec::new();
    for name in talk::channels::addressed(&asked.body) {
        // An agent they are not shown is plain words, as a name nobody has is.
        let shown = app.agents.find(&name).await?.is_some_and(|slot| slot.shown_to(&who));
        if shown && who.actor() != format!("agent:{name}") {
            agents.push(name);
        }
    }
    let message = if agents.is_empty() {
        inbox.reply(&who, &id, &asked.body).await?
    } else {
        app.agents.converse_on("Inbox reply", &asked.body, &[], &agents, &who, Some(&id)).await?.1.id
    };
    Ok(Json(json!({"message":message})))
}

/// What a change to one line is answered with. Whoever also reads the
/// box is given the line as it now is and how many wait unread, as the
/// client shows them; whoever may only change it (`inbox:write` alone)
/// is given what changed and nothing that reading the box would tell,
/// neither the line's words nor the count. The change is made before
/// this is asked, so nothing here may refuse it.
async fn changed(app: &App, who: &Principal, line: Line) -> ApiResult<Json<Value>> {
    if !who.can(READ) {
        return Ok(Json(json!({ "line": { "id": line.id, "read": line.read, "away": line.away } })));
    }
    let inbox = &app.studio.channels.inbox;
    Ok(Json(json!({ "line": line, "unread": inbox.unread(who).await? })))
}

/// Says one line that was read waits unread again.
async fn unread(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let line = app.studio.channels.inbox.unread_again(&who, &id).await?;
    changed(&app, &who, line).await
}

/// Says one line was read.
async fn read(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let line = app.studio.channels.inbox.read(&who, &id).await?;
    changed(&app, &who, line).await
}

/// Says every line was read, or every line that opens one place
/// (`place`, a channel's id).
async fn read_in(
    State(app): State<App>,
    Auth(who): Auth,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    let body = body.map(|Json(body)| body).unwrap_or_default();
    let place = match body.get("place") {
        None | Some(Value::Null) => None,
        Some(Value::String(place)) if !place.is_empty() => Some(place.as_str()),
        Some(_) => {
            return Err(Error::invalid("`place` is the id of the channel whose lines were read").into());
        }
    };
    let inbox = &app.studio.channels.inbox;
    let tab = body
        .get("tab")
        .map(|value| serde_json::from_value::<Tab>(value.clone()))
        .transpose()
        .map_err(|_| Error::invalid("Choose messages or notifications for the inbox tab."))?;
    let mut answer = json!({ "read": inbox.read_tab(&who, place,tab).await? });
    if who.can(READ) {
        answer["unread"] = json!(inbox.unread(&who).await?);
    }
    Ok(Json(answer))
}

/// Puts one line away.
async fn away(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let line = app.studio.channels.inbox.away(&who, &id).await?;
    changed(&app, &who, line).await
}
