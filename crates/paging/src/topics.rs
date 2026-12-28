//! The factory's pages (`topics`, the code's word for them), each a page of a wiki: made, under another or as a wiki
//! of its own, read whole with their replies, replied to, answered, moved in its wiki's tree, put somewhere else and
//! followed, each as whoever asks, and the pages that link to one. Replies, an answer, a status and followers are a
//! page's discussion, which it has or is without (`discussion`). What a page says (its title, body, summary, status
//! and whether it has a discussion) is changed at the door any record is changed by (`PATCH /api/records/{id}`), and
//! goes with its revision all the same; its page saves itself as it is written through `PATCH /api/pages/{id}`, which
//! keeps a sitting in one revision and puts together what was changed elsewhere meanwhile (`Topics::save`).

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::{Error, PrincipalKind};
use serde_json::{Value, json};
use topics::Topics;

use crate::ApiResult;
use crate::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/pages", get(list).post(make))
        .route("/pages/{id}", get(read).patch(save))
        .route("/pages/{id}/live", post(join))
        .route("/pages/{id}/live/steps", post(steps))
        .route("/pages/{id}/live/here", post(here))
        .route("/pages/{id}/replies", post(reply))
        .route("/pages/{id}/answer", post(answer))
        .route("/pages/{id}/place", post(place))
        .route("/pages/{id}/move", post(move_to))
        .route("/pages/{id}/follow", post(follow))
        .route("/pages/{id}/revisions", get(revisions))
        .route("/pages/{id}/visuals", post(visualise))
        .route("/pages/{id}/visuals/{visual}", axum::routing::delete(unvisualise))
        .route("/pages/{id}/visuals/{visual}/stop", post(stop_visual))
        .route("/pages/{id}/visuals/pick", post(pick_visuals))
        .route("/projects/{id}/visuals", get(written).put(set_written))
        .route("/pages/{id}/linked", get(linked))
        .route("/pages/{id}/agents", get(askable))
        .route("/workspaces/{id}/graph", get(graph))
}

/// Saves what a topic's page says, as the page saves itself while it is
/// written: `fields` (its title, body, summary, as a record's change has
/// them), `base` (what the page began from of the documents it saves: its
/// body, its summary), and `sitting` (the page's name for this sitting,
/// letters, digits and dashes). Answers the topic as it is now, and, where
/// a document was changed elsewhere and both changed the same lines
/// differently, `conflicts`: nothing is written, and each such document is
/// handed back by its field with what it says now (`there`) and its places
/// (`places`: `{"agreed"}` or `{"mine", "was", "theirs"}`), to choose and
/// save again with `there` as the base. A page writing with others says the
/// room it saves from and its version there (`live`), and, where what it
/// saves holds steps of its own the room had not yet taken, what the
/// document says at that version (`live.text`), which the room goes from.
async fn save(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let fields =
        body.get("fields").and_then(Value::as_object).cloned().ok_or_else(|| {
            Error::invalid("`fields` is needed: what the page says, each field by its name")
        })?;
    let base = match body.get("base") {
        None | Some(Value::Null) => serde_json::Map::new(),
        Some(Value::Object(base)) if base.values().all(Value::is_string) => base.clone(),
        Some(other) => {
            return Err(Error::invalid(format!(
                "`base` says what the page began from of each document it saves, as text by its field \
                 (`{{\"body\": \"…\"}}`); it is {other}"
            ))
            .into());
        }
    };
    let sitting = kernel::topics::sitting_said(body.get("sitting")).map_err(Error::invalid)?;
    // Saved by a page writing with others, of the document at a version: the room holds what it says there (`live`).
    let live = topics::live::asked(&body)?;
    let documents = topics::live::documents(&fields, live.as_ref())?;
    let sent = fields.clone();
    let (record, conflicts) = keeper(&app).save(&app.live, &id, fields, &base, sitting, &who).await?;
    if let Some(at) = live {
        app.live.saved_as(&record, &sent, &documents, &at);
    }
    let mut answer = json!({ "page": topics::shown(&record) });
    if !conflicts.is_empty() {
        answer["conflicts"] = Value::Object(conflicts);
    }
    Ok(Json(answer))
}

/// The page's own name for itself, as a page names its sitting: letters, digits and dashes.
pub(super) fn client_of(body: &Value) -> Result<String, Error> {
    kernel::topics::sitting_said(body.get("client"))
        .ok()
        .flatten()
        .ok_or_else(|| Error::invalid("`client` names the page, in letters, digits and dashes, 64 at most"))
}

/// Joins a document of a page written by several at once (`field`: `body`
/// or `summary`), as the page `client`: the text its steps go from
/// (`base`, at version `based`), the steps since, the version they come
/// to, and who is here.
async fn join(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let client = client_of(&body)?;
    let field = said(&body, "field").unwrap_or("body");
    Ok(Json(keeper(&app).join(&app.live, &id, (field, &client), &who).await?))
}

/// Steps of a document of a page, sent at the version the page has, with the sub-pages whose blocks they took out
/// (`took_out`): `taken` and the version they come to, or what the page is to do first.
async fn steps(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let client = client_of(&body)?;
    let field = said(&body, "field").unwrap_or("body");
    let version = topics::live::number(&body, "version")?
        .ok_or_else(|| Error::invalid("`version` is the version the page has"))?;
    let steps = body
        .get("steps")
        .and_then(Value::as_array)
        .filter(|steps| !steps.is_empty() && steps.iter().all(Value::is_object))
        .cloned()
        .ok_or_else(|| {
            Error::invalid("`steps` is the steps the page made, each an object as its editor writes one")
        })?;
    let room = said(&body, "room")
        .ok_or_else(|| Error::invalid("`room` is the room the page joined, as joining it said"))?;
    // The sub-pages whose blocks these steps took out (card 905, B1), by their ids: for the note that says so.
    let took_out: Vec<String> = match body.get("took_out") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(pages)) if pages.iter().all(Value::is_string) && pages.len() <= 1000 => {
            pages.iter().filter_map(Value::as_str).map(str::to_string).collect()
        }
        Some(_) => {
            return Err(Error::invalid(
                "`took_out` is the pages whose blocks the steps took out, by their ids",
            )
            .into());
        }
    };
    let sent = (steps, took_out.as_slice());
    Ok(Json(keeper(&app).send(&app.live, &id, (field, room, &client, version), sent, &who).await?))
}

/// Where the page `client` is in a page (`field`, `anchor`, `head`, at
/// `version`), or that it went (`gone`): said to whoever reads it, and who
/// is here handed back.
async fn here(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let client = client_of(&body)?;
    let here = if body.get("gone").and_then(Value::as_bool) == Some(true) {
        None
    } else {
        let field = said(&body, "field").map(str::to_string);
        Some((
            field,
            topics::live::number(&body, "anchor")?,
            topics::live::number(&body, "head")?,
            topics::live::number(&body, "version")?.unwrap_or(0),
        ))
    };
    Ok(Json(keeper(&app).here(&app.live, &id, &client, here, &who).await?))
}

fn keeper(app: &App) -> Topics {
    Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()))
}

fn said<'a>(body: &'a Value, key: &str) -> Option<&'a str> {
    body.get(key).and_then(Value::as_str)
}

fn place_of(body: &Value) -> (Option<&str>, Option<&str>) {
    (said(body, "workspace"), said(body, "project"))
}

/// `{ "pages": [...] }`: every page, each its row, where it is and how many replies it has; narrowed, as the forum's
/// views are, to those whose `discussion` is `on` (or `off`), that stand at a `status` (`open`: what is asked), and
/// that whoever asks follows (`followed=true`), each where it is said.
async fn list(
    State(app): State<App>,
    Auth(who): Auth,
    Query(said): Query<Vec<(String, String)>>,
) -> ApiResult<Json<Value>> {
    let narrowed = topics::Narrowed::read(&said).map_err(Error::invalid)?;
    Ok(Json(json!({ "pages": narrowed.of(keeper(&app).list(&who).await?, &who.actor()) })))
}

/// `{ "title", "body"?, "discussion"?, "status"?, "workspace"? | "project"? | "under"? }`: a page, made a wiki of its
/// own where it is said to be, or in the usual workspace; or a page under the page `under` names, of its wiki's place.
/// It has a discussion where `discussion` is true or `status` says `open` or `standing`, and neither otherwise.
async fn make(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let title =
        said(&body, "title").ok_or_else(|| Error::invalid("a page is called something: say its `title`"))?;
    let words = said(&body, "body").unwrap_or_default();
    let status = match body.get("status") {
        None | Some(Value::Null) => None,
        Some(Value::String(status)) => Some(status.as_str()),
        Some(_) => return Err(Error::invalid("`status` is `open` or `standing`, or null for none").into()),
    };
    let discussion = match body.get("discussion") {
        None | Some(Value::Null) => false,
        Some(said) => said.as_bool().ok_or_else(|| Error::invalid("`discussion` is true or false"))?,
    };
    let made = match said(&body, "under") {
        Some(under) => {
            if place_of(&body) != (None, None) {
                return Err(Error::invalid(
                    "a page made under another is where that page's wiki is: say `under`, or where it is \
                     (`workspace` or `project`), and not both",
                )
                .into());
            }
            keeper(&app).make_under(title, words, under, (status, discussion), &who).await?
        }
        None => keeper(&app).make(title, words, place_of(&body), (status, discussion), &who).await?,
    };
    Ok(Json(made))
}

/// `{ "page": {...}, "replies": [...], "path", "pages" }`, by its id or its title.
async fn read(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).read(&id, &who).await?))
}

/// `{ "body", "parent"? }`: a reply, under the one it answers: `{ "seq" }`.
async fn reply(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let words = said(&body, "body").ok_or_else(|| Error::invalid("a reply says something: its `body`"))?;
    let parent = match body.get("parent") {
        None | Some(Value::Null) => None,
        Some(parent) => Some(
            parent
                .as_u64()
                .ok_or_else(|| Error::invalid("`parent` is the number the reply it answers was said at"))?,
        ),
    };
    Ok(Json(json!({ "seq": keeper(&app).reply(&id, words, parent, &who).await? })))
}

/// `{ "reply": <number> | null }`: the reply that answered it, or none, which opens it again; refused
/// of a page with no status, which is no question, and of one with no discussion.
async fn answer(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let reply = match body.get("reply") {
        None | Some(Value::Null) => None,
        Some(reply) => {
            Some(reply.as_u64().or_else(|| reply.as_str().and_then(|said| said.parse().ok())).ok_or_else(
                || Error::invalid("`reply` is the number the reply that answered it was said at"),
            )?)
        }
    };
    Ok(Json(keeper(&app).answered(&id, reply, &who).await?))
}

/// `{ "workspace" | "project" }`: a page, with every page under it, given
/// to another owner; one under another comes out from under it. Neither
/// said is refused.
async fn place(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).place(&id, place_of(&body), &who).await?))
}

/// `{ "under": <page> | null, "before"?: <page> | null }`: moved under the
/// page `under` names, or to the top with `null`, where it is a wiki of its
/// own; before the page `before` names, or at the end of that level.
async fn move_to(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let named = |key: &str| match body.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(page)) => Ok(Some(page.as_str())),
        Some(_) => Err(Error::invalid(format!("`{key}` names a page, by its id or its title, or is null"))),
    };
    if body.get("under").is_none() {
        return Err(Error::invalid(
            "say where it goes: `under`, the page it goes under, or `null` for the top, where it is a wiki of its own",
        )
        .into());
    }
    Ok(Json(keeper(&app).move_to(&id, named("under")?, named("before")?, &who).await?))
}

/// `{ "follows": true | false, "pages"?, "often"?, "at"? }`, of whoever
/// asks: the page as it then is. How it is followed is kept as anything
/// followed is (`follows::followed`).
async fn follow(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    channelled::follows::followed(&app.channels, &who, "page", &id, &body).await?;
    Ok(Json(keeper(&app).read(&id, &who).await?["page"].take()))
}

/// `{ "revisions": [...] }`, oldest first.
async fn revisions(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "revisions": keeper(&app).revisions(&id, &who).await? })))
}

/// `{ "agents": [...] }`: each agent the factory starts that may be named on the page, by `name`, with `asked: false`
/// and `why` where naming it there would not ask it (card 1244): what its comment box says of one as it is named.
async fn askable(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    let said = app.agents.askable_on(&id, &who).await?;
    let agents: Vec<Value> = said
        .into_iter()
        .map(|(name, why)| match why {
            Some(why) => json!({ "name": name, "asked": false, "why": why }),
            None => json!({ "name": name, "asked": true }),
        })
        .collect();
    Ok(Json(json!({ "agents": agents })))
}

/// `{ "linked": [...] }`: the pages that link to it, each its id, its title and the wiki it is in, by title.
async fn linked(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "linked": keeper(&app).linked(&id, &who).await? })))
}

/// A workspace's things and what links them, as the reader may read them (`topics::graph`): narrowed by `project`
/// and `kind`, each said once for each of several or with commas between.
async fn graph(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(said): Query<Vec<(String, String)>>,
) -> ApiResult<Json<Value>> {
    let asked = kernel::graph::Asked::read(&said).map_err(Error::invalid)?;
    Ok(Json(keeper(&app).graph(&id, &asked, &who).await?))
}

/// `{ "kind": "passage" | "simulation", "on"?, "passage"?, "heading"?, "around"?, "agent"? }`: asks one of the page's
/// project's agents for a visual of it (its tutor where `agent` names none); or `{ "again": "v2", "asked"?, "agent"? }`:
/// one of its visuals made again, with the changes asked. Either with `"environment"?`, the one of the project's it is
/// made under: its only one where none is named, and refused naming them where it has several. What the page's visual
/// is now, being made. An agent whoever asks is not shown is refused as a name nobody has, and nothing is asked for.
async fn visualise(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let said = |key: &str| body.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    app.agents.may_name(&said("agent"), &who).await?;
    let on = match body.get("on") {
        None | Some(Value::Null) => None,
        Some(on) => Some(json!(kernel::anchor::read(Some(on))?)),
    };
    let again = Some(said("again")).filter(|again| !again.is_empty());
    let kind = Some(said("kind")).filter(|kind| !kind.is_empty()).unwrap_or_else(|| "passage".to_string());
    let asking = topics::visuals::Asking {
        kind,
        on,
        passage: said("passage"),
        heading: said("heading"),
        around: said("around"),
        agent: said("agent"),
        again,
        asked: said("asked"),
        shows: said("shows"),
        environment: Some(said("environment")).filter(|under| !under.is_empty()),
        // An agent asking while it answers on a page: where it is that page, the visual is the reply's (`topics::asked`).
        answering: if who.kind == PrincipalKind::Agent {
            app.agents.page_in_hand(&who.id).await
        } else {
            None
        },
    };
    Ok(Json(keeper(&app).visualise(&id, asking, &who).await?))
}

/// Stops one of a page's visuals being made, and its agent's turn with it: the page as it then is.
async fn stop_visual(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, visual)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).stop(&id, &visual, &who).await?))
}

/// `{ "agent"?, "environment"? }`: the agent named (the project's tutor where none is) asked to name the passages of a
/// page a moving picture would help most, as many as the page lacks of the most its project gives one, and a visual
/// asked for of each it names, under the environment named (as a visual is): `{ "most" }`, how many at most. An agent
/// is named as for one visual.
async fn pick_visuals(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let agent = body.get("agent").and_then(Value::as_str).unwrap_or_default();
    app.agents.may_name(agent, &who).await?;
    let under = body.get("environment").and_then(Value::as_str);
    Ok(Json(json!({ "most": keeper(&app).pick(&id, agent, under, &who).await? })))
}

/// `{ "on", "most" }`: whether a project's pages are given visuals as they are written, and how many at most a page.
async fn written(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!(keeper(&app).written(&project, &who).await?)))
}

/// `{ "on"?, "most"? }`: sets it, each where it is said. What it is now.
async fn set_written(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!(keeper(&app).set_written(&project, body.get("on"), body.get("most"), &who).await?)))
}

/// Takes one of a page's visuals away, its file into the Trash.
async fn unvisualise(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, visual)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(keeper(&app).unvisualise(&id, &visual, &who).await?))
}
