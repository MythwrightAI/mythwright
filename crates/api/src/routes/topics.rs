//! A forum's topics (`topics`), each a page of a wiki: made, under another or as a wiki of its own, read whole with
//! their replies, replied to, answered, moved in its wiki's tree, put
//! somewhere else and followed, each as whoever asks, and the pages that link to one. What a topic says (its title, body, summary and status)
//! is changed at the door any record is changed by
//! (`PATCH /api/records/{id}`), and goes with its revision all the same;
//! its page saves itself as it is written through `PATCH /api/topics/{id}`,
//! which keeps a sitting in one revision and puts together what was
//! changed elsewhere meanwhile (`Topics::save`).

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde_json::{Value, json};
use topics::Topics;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new()
        .route("/topics", get(list).post(make))
        .route("/topics/{id}", get(read).patch(save))
        .route("/topics/{id}/live", post(join))
        .route("/topics/{id}/live/steps", post(steps))
        .route("/topics/{id}/live/here", post(here))
        .route("/topics/{id}/replies", post(reply))
        .route("/topics/{id}/answer", post(answer))
        .route("/topics/{id}/place", post(place))
        .route("/topics/{id}/move", post(move_to))
        .route("/topics/{id}/follow", post(follow))
        .route("/topics/{id}/revisions", get(revisions))
        .route("/topics/{id}/visuals", post(visualise))
        .route("/topics/{id}/visuals/{visual}", axum::routing::delete(unvisualise))
        .route("/topics/{id}/visuals/{visual}/stop", post(stop_visual))
        .route("/topics/{id}/visuals/pick", post(pick_visuals))
        .route("/projects/{id}/visuals", get(written).put(set_written))
        .route("/topics/{id}/linked", get(linked))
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
/// save again with `there` as the base.
async fn save(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let fields =
        body.get("fields").and_then(Value::as_object).cloned().ok_or_else(|| {
            Error::invalid("`fields` is needed: what the topic says, each field by its name")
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
    // Saved by a page writing with others, of the document at a version: the room holds what was kept as its text there.
    let live = live_of(&body)?;
    let sent = fields.clone();
    let (record, conflicts) = keeper(&app).save(&id, fields, &base, sitting, &who).await?;
    if let Some((room, version)) = live {
        for field in ["body", "summary"] {
            let kept = record.data.get(field).and_then(Value::as_str);
            if kept.is_some() && sent.get(field).and_then(Value::as_str) == kept {
                app.live.saved(&record.id, field, (&room, version), kept.unwrap_or_default());
            }
        }
    }
    let mut answer = json!({ "topic": topics::shown(&record) });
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

/// The room a page writing with others saves from, and the version of it: `{"room": "…", "version": 3}`.
fn live_of(body: &Value) -> Result<Option<(String, u64)>, Error> {
    let Some(said) = body.get("live").filter(|said| !said.is_null()) else { return Ok(None) };
    match (said.get("room").and_then(Value::as_str), number(said, "version")?) {
        (Some(room), Some(version)) => Ok(Some((room.to_string(), version))),
        _ => Err(Error::invalid(
            "`live` says the room a page writing with others saves from and its version there: \
             `{\"room\": \"…\", \"version\": 3}`",
        )),
    }
}

fn number(body: &Value, key: &str) -> Result<Option<u64>, Error> {
    match body.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(said) => said
            .as_u64()
            .map(Some)
            .ok_or_else(|| Error::invalid(format!("`{key}` is a whole number of nought or more"))),
    }
}

/// Joins a document of a topic written by several at once (`field`: `body`
/// or `summary`), as the page `client`: the text its steps go from
/// (`base`, at version `based`), the steps since, the version they come
/// to, and who is here.
async fn join(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    client_of(&body)?;
    let field = said(&body, "field").unwrap_or("body");
    Ok(Json(keeper(&app).join(&app.live, &id, field, &who).await?))
}

/// Steps of a document of a topic, sent at the version the page has:
/// `taken` and the version they come to, or what the page is to do first.
async fn steps(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let client = client_of(&body)?;
    let field = said(&body, "field").unwrap_or("body");
    let version =
        number(&body, "version")?.ok_or_else(|| Error::invalid("`version` is the version the page has"))?;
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
    Ok(Json(keeper(&app).send(&app.live, &id, (field, room, &client, version), steps, &who).await?))
}

/// Where the page `client` is in a topic (`field`, `anchor`, `head`, at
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
            number(&body, "anchor")?,
            number(&body, "head")?,
            number(&body, "version")?.unwrap_or(0),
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

/// `{ "topics": [...] }`: every topic, each its row, where it is and how many replies it has.
async fn list(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "topics": keeper(&app).list(&who).await? })))
}

/// `{ "title", "body"?, "status"?, "workspace"? | "project"? | "under"? }`:
/// a topic, made a wiki of its own where it is said to be, or in the usual
/// workspace; or a page under the page `under` names, of its wiki's place.
/// It has no status unless `status` says `open` or `standing`.
async fn make(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let title =
        said(&body, "title").ok_or_else(|| Error::invalid("a topic is called something: say its `title`"))?;
    let words = said(&body, "body").unwrap_or_default();
    let status = match body.get("status") {
        None | Some(Value::Null) => None,
        Some(Value::String(status)) => Some(status.as_str()),
        Some(_) => return Err(Error::invalid("`status` is `open` or `standing`, or null for none").into()),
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
            keeper(&app).make_under(title, words, under, status, &who).await?
        }
        None => keeper(&app).make(title, words, place_of(&body), status, &who).await?,
    };
    Ok(Json(made))
}

/// `{ "topic": {...}, "replies": [...] }`, by its id or its title.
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
/// of a topic with no status, which is no question.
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

/// `{ "workspace" | "project" }`: a wiki, with every page under it, put
/// somewhere else.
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
    super::follows::followed(&app, &who, "page", &id, &body).await?;
    Ok(Json(topics::shown(&keeper(&app).find(&id, &who).await?)))
}

/// `{ "revisions": [...] }`, oldest first.
async fn revisions(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "revisions": keeper(&app).revisions(&id, &who).await? })))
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

/// Asks the agent that wrote a page of a project, as it writes it, to name the passages a moving picture would help
/// most, where the project gives its pages visuals as they are written (`topics::picked`): one page after another, in
/// the order they were written.
pub(crate) async fn follow_writers(app: App) {
    let mut heard = app.journal.follow_every(app.journal.now(), "topic.revised");
    while let Ok(event) = heard.next().await {
        let (Some(record), Some(by)) = (said(&event.data, "record"), said(&event.data, "by")) else {
            continue;
        };
        if by.starts_with("agent:") && event.data.get("project").is_some_and(Value::is_string) {
            keeper(&app).written_by(record, by).await;
        }
    }
}

/// Gives a project with a board the table of its setting of visuals picked as its pages are written, beside the
/// board (`topics::picked`): each as its board is made, and every one there is as the node starts, which gives a
/// project from before its row as the journal kept the setting.
pub(crate) async fn follow_boards(app: App) {
    let mut heard = app.journal.follow_every(app.journal.now(), "collection.ensured");
    if let Ok(projects) = app.studio.projects.list().await {
        for project in projects {
            if matches!(app.studio.collections.find(&project.id, studio::board::BOARD).await, Ok(Some(_))) {
                let _ = keeper(&app).given_written(&project.id).await;
            }
        }
    }
    while let Ok(event) = heard.next().await {
        if said(&event.data, "name") != Some(studio::board::BOARD) {
            continue;
        }
        if let Some(project) = said(&event.data, "project") {
            let _ = keeper(&app).given_written(project).await;
        }
    }
}

/// Keeps every topic somewhere there is as projects and workspaces are
/// taken away: told by what is said of each, and asked again at once.
pub(crate) async fn follow_places(app: App) {
    let mut heard = app.journal.follow_every(app.journal.now(), "project.removed,workspace.removed");
    while let Ok(event) = heard.next().await {
        let gone = event.data.get("workspace").and_then(Value::as_str).zip(said(&event.data, "to"));
        let _ = keeper(&app).settle(gone.filter(|_| event.topic == "workspace.removed")).await;
    }
}

/// `{ "kind": "passage" | "simulation", "on"?, "passage"?, "heading"?, "around"?, "agent"? }`: asks one of the page's
/// project's agents for a visual of it (its tutor where `agent` names none); or `{ "again": "v2", "asked"?, "agent"? }`:
/// one of its visuals made again, with the changes asked. What the page's visual is now, being made.
async fn visualise(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let said = |key: &str| body.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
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

/// `{ "agent"? }`: the agent named (the project's tutor where none is) asked to name the passages of a page a moving
/// picture would help most, as many as the page lacks of the most its project gives one, and a visual asked for of
/// each it names: `{ "most" }`, how many at most.
async fn pick_visuals(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let agent = body.get("agent").and_then(Value::as_str).unwrap_or_default();
    Ok(Json(json!({ "most": keeper(&app).pick(&id, agent, &who).await? })))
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
