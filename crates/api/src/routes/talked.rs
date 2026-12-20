//! A card's conversation with agents (`agents::carded`): who follows what
//! is said on it, for whoever may read the board; who has said something
//! on each record of a table, for whoever may read its records, which a
//! card's face shows as faces; and what its work
//! changed on its own branch, for whoever may read the board and the
//! project's files, which an agent asked on the card is pointed to.

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/board/items/{id}/talking", get(talking))
        .route("/board/items/{id}/diff", get(diff))
        .route("/board/items/{id}/file", get(file))
        .route("/collections/{project}/{name}/talked", get(talked))
}

/// Who follows the card's comments, and what its board says of following.
async fn talking(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("board:read")?;
    let card = app.studio.board.get(&id).await?;
    app.studio.collections.get(&card.project, studio::board::BOARD).await?.may_read(&who)?;
    let (talk, followed) = app.agents.following(&card).await;
    Ok(Json(json!({
        "card": id,
        "following": talk.following,
        "follows": followed.follows,
        "done": card.status == followed.done,
        "finished_in": followed.done,
    })))
}

/// Who said something on each record of a table, by the record's id: each
/// once, by actor and the name they said it under, in the order they first
/// did, with nothing for a record nothing was said on.
async fn talked(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
) -> ApiResult<Json<Value>> {
    Ok(Json(json!({ "talked": app.studio.records.talked(&project, &name, &who).await? })))
}

#[derive(serde::Deserialize)]
struct Whole {
    #[serde(default)]
    whole: bool,
    #[serde(default)]
    named: bool,
}

/// What the card's work changed on its branch: its commits, git's summary,
/// and with `whole` the change itself. With `named`, the commits of what its
/// project's folder is on whose words name it too, for a card whose branch
/// is gone or that never had one.
async fn diff(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(asked): Query<Whole>,
) -> ApiResult<Json<Value>> {
    who.require("board:read")?;
    who.require("projects:read")?;
    let card = app.studio.board.get(&id).await?;
    app.studio.collections.get(&card.project, studio::board::BOARD).await?.may_read(&who)?;
    let dir = app.studio.projects.dir_of(&card.project);
    let worked = match &dir {
        Some(dir) => places::worked::worked(dir, &card.id, asked.whole).await?,
        None => None,
    };
    let named = match &dir {
        Some(dir) if asked.named => json!(places::noted::naming(dir, &card.id).await),
        _ => Value::Null,
    };
    let mut answer = match worked {
        Some(worked) => json!({ "card": id, "worked": worked }),
        None => json!({
            "card": id,
            "worked": null,
            "said": format!("`{id}` has no branch of its own in its project's repository: nothing has been worked on it apart"),
        }),
    };
    if !named.is_null() {
        answer["named"] = named;
    }
    Ok(Json(answer))
}

#[derive(serde::Deserialize)]
struct Asked {
    path: String,
}

/// A file as it stands at the tip of the card's branch (card 983), to whoever may read the card: what its review draws
/// rendered. `{ "path", "text", "cut" }`; a file the branch has not got is not there.
async fn file(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(asked): Query<Asked>,
) -> ApiResult<Json<Value>> {
    who.require("board:read")?;
    who.require("projects:read")?;
    let card = app.studio.board.get(&id).await?;
    app.studio.collections.get(&card.project, studio::board::BOARD).await?.may_read(&who)?;
    let missing = || kernel::Error::not_found(format!("`{id}`'s branch has no file `{}`", asked.path));
    let dir = app.studio.projects.dir_of(&card.project).ok_or_else(missing)?;
    let (text, cut) = places::worked::file_at(&dir, &card.id, &asked.path).await?.ok_or_else(missing)?;
    Ok(Json(json!({ "card": id, "path": asked.path, "text": text, "cut": cut })))
}
