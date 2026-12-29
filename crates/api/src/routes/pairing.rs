//! A local program may ask and wait. Only the session reviewing the request
//! sees names, destinations and conflicts. Refused requests age out normally.
use super::{required, text};
use crate::http::ApiResult;
use crate::state::{App, Bearing};
use agents::paired::Place;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    routing::post,
};
use kernel::{Error, Principal, PrincipalKind, Result, id};
use people::Identity;
use serde_json::{Value, json};
use served::came::Came;

#[derive(Default)]
pub(crate) struct Queue {
    pending: tokio::sync::Mutex<Vec<Ask>>,
    changed: tokio::sync::Notify,
}
struct Ask {
    proof: String,
    ready: std::sync::Arc<tokio::sync::Notify>,
    code: String,
    at: i64,
    wish: Value,
    refused: bool,
    joined: Option<Place>,
    approved: Option<(Bearing, Value, Place)>,
}
const LIFE: i64 = 180_000;
pub fn routes() -> Router<App> {
    Router::new()
        .route("/agent/local", post(request).layer(DefaultBodyLimit::max(2048)))
        .route("/agent/review", post(review))
        .route("/agent/place", post(work))
}

fn local(came: Came) -> Result<()> {
    if !came.here {
        return Err(Error::denied("Use an invitation from another machine."));
    }
    Ok(())
}
fn clean(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_graphic() || *c == ' ').take(80).collect::<String>().trim().to_string()
}
fn word(v: &Value, k: &str) -> Option<String> {
    text(v, k).map(clean).filter(|s| !s.is_empty())
}
fn stale() -> Error {
    Error::conflict("Review the request again. Its place or role changed.")
}
async fn person(app: &App, b: &Bearing) -> Result<Principal> {
    let who = b.who(app).await?;
    if who.kind != PrincipalKind::User || who.key.is_some() {
        return Err(Error::denied("Sign in as a person to review requests."));
    }
    who.require("agents:write")?;
    Ok(who)
}

async fn request(
    State(app): State<App>,
    came: Came,
    headers: axum::http::HeaderMap,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    local(came)?;
    if headers.contains_key("authorization") || headers.contains_key("cookie") {
        return Err(Error::denied("Ask without a sign-in.").into());
    }
    if let Some(nonce) = word(&body, "challenge") {
        let own = gateway::own::Own::kept(&app.place.data).map_err(|e| Error::invalid(e.to_string()))?;
        return Ok(Json(json!({"answer": own.proves_engine(&nonce)})));
    }
    let q = &app.pairing;
    let mut all = q.pending.lock().await;
    let now = app.journal.now_ms();
    all.retain(|a| now < a.at + LIFE);
    if let Some(secret) = text(&body, "proof") {
        let proof = Identity::shows(secret);
        // Only an approval wakes this requester. A refusal, a name
        // collision and no decision have the same public lifetime.
        if body["wait"] == true
            && let Some(ask) = all.iter().find(|a| people::identity::same(&a.proof, &proof))
            && ask.approved.is_none()
            && ask.joined.is_none()
        {
            let ready = ask.ready.clone().notified_owned();
            drop(all);
            let _ = tokio::time::timeout(std::time::Duration::from_secs(10), ready).await;
            all = q.pending.lock().await;
            all.retain(|a| app.journal.now_ms() < a.at + LIFE);
        }
        let Some(a) = all.iter_mut().find(|a| people::identity::same(&a.proof, &proof)) else {
            return Ok(Json(json!({"status":"expired"})));
        };
        if let Some(place) = &a.joined {
            return Ok(Json(json!({"status":"joined","place":place})));
        }
        let Some((session, choice, place)) = a.approved.take() else {
            return Ok(Json(json!({"status":"waiting"})));
        };
        let result = async {
            let who = person(&app, &session).await?;
            if prepare(&app, &who, &a.wish, &choice).await? != place {
                return Err(stale());
            }
            app.agents.change_team(place.clone(), proof, &who, "join").await
        }
        .await;
        if result.is_err() {
            q.changed.notify_waiters();
            return Ok(Json(json!({"status":"waiting"})));
        }
        a.refused = true;
        a.joined = Some(place.clone());
        return Ok(Json(json!({"status":"joined","place":place})));
    }
    if all.len() >= 8 {
        return Err(Error::conflict("Several programs are waiting. Try again in three minutes.").into());
    }
    // Never silently turn a malformed narrow destination into a project request.
    for field in ["channel", "card", "project"] {
        if !body[field].is_null() {
            let value = required(&body, field)?;
            if clean(value) != value {
                return Err(Error::invalid("Give the exact project, channel or card identifier.").into());
            }
        }
    }
    let name = clean(required(&body, "name")?);
    let program = clean(required(&body, "program")?);
    if name.is_empty()
        || program.is_empty()
        || (word(&body, "card").is_some() && word(&body, "channel").is_some())
    {
        return Err(Error::invalid("Give a name, program and at most one card or channel.").into());
    }
    let wish = json!({"name":name,"program":program,"project":word(&body,"project"),"channel":word(&body,"channel"),"card":word(&body,"card")});
    let code = loop {
        let c = format!("{:04}", id::random_below(10000));
        if all.iter().all(|a| a.code != c) {
            break c;
        }
    };
    let secret = id::secret();
    all.push(Ask {
        proof: Identity::shows(&secret),
        ready: Default::default(),
        code: code.clone(),
        at: now,
        wish,
        refused: false,
        joined: None,
        approved: None,
    });
    q.changed.notify_waiters();
    Ok(Json(json!({"code":code,"proof":secret,"expires":now+LIFE})))
}

fn root_scopes(app: &App) -> Result<Vec<String>> {
    let holds = app.shaped.template_to_use("worker")?.holds;
    let mut scopes = agents::paired::channel_scopes();
    for scope in ["projects:read", "files:write", "board:read"] {
        if kernel::principal::covers(&holds, scope)
            || (scope == "files:write" && kernel::principal::covers(&holds, "projects:write"))
        {
            scopes.push(scope.into())
        }
    }
    Ok(scopes)
}
async fn card_in(app: &App, project: &str, id: &str, who: &Principal) -> Result<studio::board::Item> {
    let item = app.studio.board.get(id).await?;
    if item.project != project {
        return Err(Error::not_found(format!("there is no card `{id}`")));
    }
    app.studio.board.seen_one(item, who).await
}

async fn prepare(app: &App, who: &Principal, wish: &Value, choice: &Value) -> Result<Place> {
    let name = required(wish, "name")?.to_owned();
    app.agents.fresh_name(&name).await?;
    let project = match word(choice, "project").or_else(|| word(wish, "project")) {
        Some(p) => p,
        None => {
            if let Some(card) = word(wish, "card") {
                let project = app.studio.board.get(&card).await?.project;
                if !who.opens(&project) {
                    return Err(Error::not_found(format!("there is no card `{card}`")));
                }
                project
            } else if let Some(channel) = word(wish, "channel") {
                app.studio.channels.found(&channel, who).await?.project.ok_or_else(stale)?
            } else {
                return Err(Error::invalid("Choose the open project."));
            }
        }
    };
    if !who.opens(&project) {
        return Err(Error::denied("Choose a project you open."));
    }
    app.studio.projects.get(&project).await?;
    let team = app.agents.team(&project).await?;
    let revision = team["revision"].as_u64().ok_or_else(stale)?;
    let card = word(choice, "card").or_else(|| word(wish, "card"));
    let channel = word(choice, "channel").or_else(|| word(wish, "channel"));
    // A narrower request can never become project consent through the picker.
    let root = revision == 0 && card.is_none() && channel.is_none();
    let (channel, scopes) = if let Some(id) = &card {
        card_in(app, &project, id, who).await?;
        if channel.is_some() {
            return Err(stale());
        }
        app.studio.collections.get(&project, studio::board::BOARD).await?.may_read(who)?;
        (None, vec!["board:read".into()])
    } else {
        let c = app.studio.channels.found(channel.as_deref().unwrap_or(&project), who).await?;
        if c.project.as_ref() != Some(&project) || c.kept {
            return Err(Error::invalid("Choose an open channel of this project."));
        }
        (Some(c.id), if root { root_scopes(app)? } else { agents::paired::channel_scopes() })
    };
    for s in &scopes {
        who.require(s)?;
    }
    Ok(Place { name, project, channel, card, root, revision, created: 0, scopes })
}

async fn review(
    State(app): State<App>,
    came: Came,
    parts: axum::http::request::Parts,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    local(came)?;
    let session =
        Bearing::of(&parts, &app).ok_or_else(|| Error::unauthenticated("Sign in to review requests."))?;
    let mut who = person(&app, &session).await?;
    let q = &app.pairing;
    let mut all = q.pending.lock().await;
    if body["wait"] == true
        && all.iter().all(|a| a.refused || a.approved.is_some() || a.at + LIFE <= app.journal.now_ms())
    {
        let changed = q.changed.notified();
        drop(all);
        let _ = tokio::time::timeout(std::time::Duration::from_secs(20), changed).await;
        who = person(&app, &session).await?;
        all = q.pending.lock().await;
    }
    let now = app.journal.now_ms();
    all.retain(|a| now < a.at + LIFE);
    let action = text(&body, "action").unwrap_or("list");
    if action == "team" || action == "promote" {
        let project = required(&body, "project")?;
        if !who.opens(project) {
            return Err(stale().into());
        }
        let team = app.agents.team(project).await?;
        let scopes = root_scopes(&app)?;
        for s in &scopes {
            who.require(s)?;
        }
        if action == "team" {
            let away = if let Some(root) = team["root"].as_str() {
                let slot = app.agents.slot(root).await?;
                let status = app.agents.standing(&slot).await?;
                status.working.is_none() && status.connected.is_none()
            } else {
                false
            };
            let choose = team["revision"] != 0 && team["root"].is_null();
            return Ok(Json(json!({
                "team":team, "root_scopes":scopes, "away":away, "choose_root":choose
            })));
        }
        let name = required(&body, "name")?;
        let key = app.journal.kv_get("agent.local.names", name).await?.ok_or_else(stale)?;
        let digest = key.as_str().ok_or_else(stale)?;
        let mut place = app.agents.paired(digest).await?;
        if place.project != project
            || place.root
            || body["revision"] != place.revision
            || body["scopes"] != json!(scopes)
        {
            return Err(stale().into());
        }
        let main = app.studio.channels.found(project, &who).await?;
        if main.kept || main.project.as_deref() != Some(project) {
            return Err(stale().into());
        }
        place.channel = Some(main.id);
        place.root = true;
        place.scopes = scopes;
        app.agents.change_team(place, digest.into(), &who, "promote").await?;
        return Ok(Json(app.agents.team(project).await?));
    }
    if action == "list" {
        let mut pending = vec![];
        for a in all.iter().filter(|a| !a.refused && a.approved.is_none()) {
            let why = app.agents.fresh_name(required(&a.wish, "name")?).await.err().map(|e| e.message);
            pending.push(json!({"asked":a.at,"age_seconds":(now-a.at)/1000,"code":a.code,"reported":a.wish,"refused":why}));
        }
        return Ok(Json(json!({"pending":pending})));
    }
    let a = all
        .iter_mut()
        .find(|a| !a.refused && a.approved.is_none() && body["code"] == a.code && body["asked"] == a.at)
        .ok_or_else(stale)?;
    if action == "deny" {
        a.refused = true;
        return Ok(Json(json!({"status":"declined"})));
    }
    let place = prepare(&app, &who, &a.wish, &body).await?;
    if action == "preview" {
        return Ok(Json(json!({"place":place,"team":app.agents.team(&place.project).await?})));
    }
    if action != "allow" || body["place"] != json!(place) {
        return Err(stale().into());
    }
    a.approved = Some((session, body, place));
    a.ready.notify_waiters();
    Ok(Json(json!({"status":"reserved"})))
}

async fn work(State(app): State<App>, came: Came, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    local(came)?;
    let digest = Identity::shows(required(&body, "key")?);
    let place = app.agents.paired(&digest).await?;
    let slot = app.agents.slot(&place.name).await?;
    let mut who = app.agents.principal_of(&slot);
    who.opens = kernel::Opens::project(&place.project);
    who.scopes = place.scopes.clone();

    let action = required(&body, "action")?;
    if action == "leave" {
        app.agents.change_team(place, digest, &who, "leave").await?;
        return Ok(Json(json!({"left":true})));
    }
    app.agents.worked(&who);
    let project = &place.project;
    if action == "status" {
        return Ok(Json(json!(place)));
    }
    if action == "card" && (place.root || place.card.is_some()) {
        who.require("board:read")?;
        let id =
            if place.root { required(&body, "card")? } else { place.card.as_deref().ok_or_else(stale)? };
        if text(&body, "card").is_some_and(|asked| asked != id) {
            return Err(Error::denied("This key opens only its approved card.").into());
        }
        app.studio.collections.get(project, studio::board::BOARD).await?.may_read(&who)?;
        let item = card_in(&app, project, id, &who).await?;
        return Ok(Json(json!(item)));
    }
    if place.root && matches!(action, "read_file" | "write_file") {
        who.require("projects:read")?;
        let path = required(&body, "path")?;
        if action == "write_file" {
            return Ok(Json(
                super::files::written(
                    &app,
                    project,
                    path,
                    (required(&body, "content")?.as_bytes(), None),
                    false,
                    &who,
                )
                .await?,
            ));
        }
        app.studio.projects.may_read_path(project, path, &who).await?;
        return Ok(Json(json!({"content":app.studio.projects.read(project,path).await?})));
    }
    if let Some(channel) = &place.channel {
        if let Some(asked) = text(&body, "channel")
            && asked != channel
        {
            return Err(Error::denied("This key opens only its approved channel.").into());
        }
        let channels = &app.studio.channels;
        let c = channels.found(channel, &who).await?;
        if c.id != *channel
            || c.kept
            || c.project.as_ref() != Some(project)
            || !c.members.iter().any(|m| m.actor == who.actor())
        {
            return Err(stale().into());
        }
        if action == "post" {
            let message = required(&body, "body")?;
            if talk::channels::addressed(message).contains(&channels.speaker.name()) {
                return Err(Error::denied("A place key cannot run channel commands.").into());
            }
            let writer = channels.may_write(channel, &who).await?;
            return Ok(Json(
                json!({"id":channels.post_as(&writer,channel,(&who.actor(),&who.name),message,Default::default()).await?.id}),
            ));
        }
        if action == "inbox" {
            who.require("inbox:read")?;
            let (lines, _) = channels.inbox_of(&who, false).await?;
            let reader = channels.may_read(channel, &who).await?;
            let mut messages = Vec::new();
            for shown in
                lines.into_iter().filter(|s| s.line.place == *channel && channelled::waiting::waits(&slot, s))
            {
                let line = shown.line;
                if let Ok(m) = channels.message(&reader, &line.about).await
                    && m.channel == *channel
                {
                    messages.push(json!({"id":m.id,"author":m.author,"body":m.body,"thread":m.thread}));
                }
            }
            return Ok(Json(json!({"messages":messages})));
        }
        if action == "messages" {
            let reader = channels.may_read(channel, &who).await?;
            let messages = channels.messages(&reader, channel, None, 100).await?;
            let lines = messages
                .iter()
                .map(|m| json!({"id":m.id,"author":m.author,"body":m.body,"thread":m.thread}))
                .collect::<Vec<_>>();
            return Ok(Json(json!({"messages":lines})));
        }
    }
    Err(Error::denied("This key does not allow that action.").into())
}
