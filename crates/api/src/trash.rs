//! The Trash over HTTP (`studio::trash`): what is in it for whoever asks,
//! giving something back, deleting it for good, and how long what is
//! deleted is kept, which is the owner's to say. And what empties it, as
//! the daemon starts, once an hour by its clock, and when the owner says
//! how long. And a table removed into it (`trash::tabled`).

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

/// The Trash of the factory the app is (`channelled::trashed`).
pub(crate) fn of(app: &App) -> trash::Trash {
    channelled::trashed::of(&crate::routes::channels(app))
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/trash", get(list))
        .route("/trash/{id}", axum::routing::delete(forget))
        .route("/trash/{id}/restore", post(restore))
        .route("/collections/{project}/{name}", axum::routing::delete(remove_table))
        .route("/system/trash", get(said).post(say))
}

/// What a route that deleted something answers (`channelled::trashed::moved`).
pub(crate) async fn moved(app: &App, trash: Option<String>) -> Value {
    channelled::trashed::moved(&crate::routes::channels(app), trash).await
}

/// Finishes what a stop left half done, then empties what is due, as the
/// daemon starts and once an hour after that (`trash::kept`).
pub(crate) async fn keep(app: App) {
    let journal = app.journal.clone();
    trash::kept::keep(move || of(&app), journal).await;
}

/// What is in the Trash for whoever asks; asked of a workspace (`?workspace=`, card 1058), what was its and what
/// was of no project.
async fn list(
    State(app): State<App>,
    Auth(who): Auth,
    axum::extract::Query(asked): axum::extract::Query<crate::routes::spaced::Spaced>,
) -> ApiResult<Json<Value>> {
    let space = crate::routes::spaced::asked(&app, &who, &asked).await?;
    let kept = of(&app).kept().await;
    let mut listed = of(&app).list(&who).await?;
    if let Some(space) = space {
        let mut held = Vec::with_capacity(listed.len());
        for entry in listed {
            if was_of(&app, &space, &entry).await? {
                held.push(entry);
            }
        }
        listed = held;
    }
    Ok(Json(json!({ "trash": listed, "days": kept.days })))
}

/// Whether what is in the Trash was of `space`: a project forgotten, by the workspace it was in; a channel, by its
/// project's or the workspace it was the own of; anything else by its project; what was of none, every workspace's.
async fn was_of(
    app: &App,
    space: &studio::Workspace,
    entry: &studio::trash::Trashed,
) -> kernel::Result<bool> {
    use studio::trash::Kind;
    let whole = || async {
        let journal = app.journal.records_of(None);
        studio::trash::rows(&journal, Some(entry.id.clone())).await.map(|mut found| found.pop())
    };
    match entry.kind {
        Kind::Project => {
            let kept = whole().await?;
            let was = kept.as_ref().and_then(|whole| whole.kept["workspace"].as_str().map(str::to_string));
            Ok(was.is_none_or(|was| was == space.id))
        }
        Kind::Channel => {
            let kept = whole().await?;
            if let Some(project) =
                kept.as_ref().and_then(|whole| whole.kept["channels"][0]["project"].as_str())
            {
                return Ok(space.holds(Some(project)));
            }
            let own = app.studio.workspaces.of_channel(&entry.thing).await?;
            Ok(own.is_none_or(|own| own == space.id))
        }
        // The factory's own place (a page of a wiki, kept as of `@`) is of no project, and so every workspace's (decision 0019).
        _ if entry.project.is_empty() || entry.project == kernel::place::FACTORY => Ok(true),
        _ => Ok(space.holds(Some(&entry.project))),
    }
}

/// `{ "beside": true }` gives a file back beside whatever is at its place
/// now, where something is. `{ "only": { "kind": "project", "channel": C } }`
/// holds it to a project of the workspace whose own channel C is, as a
/// restore said in that channel is held (`catalogue::trash`): it only
/// narrows, so whoever sends it may.
async fn restore(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    body: Option<Json<Value>>,
) -> ApiResult<Json<Value>> {
    let body = body.map(|Json(body)| body).unwrap_or_default();
    let beside = body.get("beside").and_then(Value::as_bool).unwrap_or(false);
    let only = only(&app, &who, &body["only"]).await?;
    let (entry, at, said) = of(&app).restore_only(&id, beside, only.as_ref(), &who).await?;
    if entry.kind == kernel::trash::Kind::Channel {
        app.agents.channel_back(&at, entry.at).await?;
    }
    // A card given back is waited on again by every card that names it, which is told to look again (card 1342).
    if entry.kind == kernel::trash::Kind::Record && entry.table.as_deref() == Some(studio::board::BOARD) {
        app.studio.board.given_back(&at).await?;
    }
    let mut answer = json!({ "restored": entry, "at": at });
    if let Some(said) = said {
        answer["said"] = json!(said);
    }
    // A project removed whole has back what went with it: its channels, and what was applied for it (card 1463).
    if entry.kind == kernel::trash::Kind::Project && entry.kept["removed"].is_object() {
        let left = crate::removed::given_back(&app, &at, &entry.kept["removed"], &who).await;
        if !left.is_empty() {
            answer["left"] = json!(left);
        }
    }
    Ok(Json(answer))
}

/// What a restore is held to (`trash::Only`), read from what was asked: a kind, and a channel whose workspace a
/// project is to have been in. A project's channel holds it to nothing but its own project, which is not in the
/// Trash while its channel is there, so it is refused; so is a channel the asker cannot find, as not there.
async fn only(app: &App, who: &kernel::Principal, asked: &Value) -> kernel::Result<Option<trash::Only>> {
    if asked.is_null() {
        return Ok(None);
    }
    let kind =
        match &asked["kind"] {
            Value::Null => None,
            said => Some(serde_json::from_value::<kernel::trash::Kind>(said.clone()).map_err(|_| {
                kernel::Error::invalid(format!("`{said}` is no kind of thing the Trash keeps"))
            })?),
        };
    let Some(channel) = asked["channel"].as_str() else {
        return Ok(Some(trash::Only { kind, workspace: None }));
    };
    if kind != Some(kernel::trash::Kind::Project) {
        return Err(kernel::Error::invalid(
            "only a project is held to a channel's workspace: say `\"kind\": \"project\"` with the channel",
        ));
    }
    let reader = app.studio.channels.may_find(channel, who).await?;
    let found = app.studio.channels.get(&reader, channel).await?;
    if let Some(project) = found.project {
        return Err(kernel::Error::invalid(format!(
            "#{} is the channel of `{project}`, and gives back no other project: a project is given back in a \
             channel of its workspace's own",
            found.name
        )));
    }
    let Some(workspace) = app.studio.workspaces.of_channel(&found.id).await? else {
        return Err(kernel::Error::invalid(format!(
            "#{} is of no workspace, and gives back no project",
            found.name
        )));
    };
    Ok(Some(trash::Only { kind, workspace: Some(workspace) }))
}

/// A table, a library or mockups, removed into the Trash; refused where something keeps it, among which the
/// tables a project's settings are kept in.
async fn remove_table(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    let settings: Vec<(&str, &str)> = settings::file::KINDS
        .iter()
        .flat_map(|kind| kind.tables.iter().map(|table| (*table, kind.name)))
        .collect();
    let trash = of(&app).remove_table(&project, &name, &settings, &who).await?;
    Ok(Json(moved(&app, trash).await))
}

async fn forget(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "gone": of(&app).forget(&id, &who).await? })))
}

async fn said(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    Ok(Json(json!(of(&app).kept().await)))
}

/// `{ "days": N | "always" }`. What has been there longer is emptied at
/// once, and the answer says how many went.
async fn say(State(app): State<App>, Auth(who): Auth, Json(asked): Json<Value>) -> ApiResult<Json<Value>> {
    // Before anything is read of what was asked: whose this is to change.
    who.require("admin")?;
    let days = trash::kept::days_said(&asked)?;
    let kept = of(&app).keep_for(days, &who).await?;
    let gone = trash::kept::empty(&of(&app), &app.journal).await?;
    let mut answer = json!(kept);
    answer["gone"] = json!(gone);
    Ok(Json(answer))
}
