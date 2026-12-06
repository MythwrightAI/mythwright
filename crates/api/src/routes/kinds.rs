//! A board's columns and the colour each is drawn in, its kinds of card,
//! what of those that ship it is offered, and a card's parts. The kinds are rows of the table beside the board
//! (`kinds`, `std/board`), changed as any rows are; what is here is what
//! ships of them and is offered (`studio::defaults`): `GET` says the
//! kinds and the offer, `POST` takes a kind (one that ships, by its name,
//! with what it ships as, given back from the Trash where it was taken
//! away; any other, made), or turns what is offered down.

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use behaviours::board::{KINDS, kinds};
use kernel::Error;
use serde_json::{Map, Value, json};
use studio::defaults::BY;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/board/{project}/columns", post(columns))
        .route("/board/{project}/kinds", get(listed).post(changed))
        .route("/board/items/{id}/parts", get(parts))
}

/// A board's columns arranged, left to right (`columns`), and drawn in
/// colours (`colours`: `{"done": "green"}`, a column `null` to draw it as
/// its board declares), either or both: the columns and the colour each
/// is then drawn in.
async fn columns(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let board = &app.studio.board;
    let (columns, colours) = (channelled::strings(&body, "columns"), body.get("colours"));
    if columns.is_none() && colours.is_none() {
        return Err(Error::invalid(
            "say `columns`, the board's columns left to right, or `colours`, the colour each is drawn in \
             (`{\"done\": \"green\"}`), or both",
        )
        .into());
    }
    if let Some(columns) = columns {
        board.set_columns(&project, columns, &who).await?;
    }
    if let Some(colours) = colours {
        let colours = colours.as_object().ok_or_else(|| {
            Error::invalid("`colours` says a colour for each column, or null to draw it as its board declares, as in `{\"done\": \"green\"}`")
        })?;
        board.set_colours(&project, colours, &who).await?;
    }
    let colours = coloured(board.colours(&project).await?);
    Ok(Json(json!({ "columns": board.columns(&project).await?, "colours": colours })))
}

/// The colour each column is drawn in, as the API says it: an object by column.
pub(crate) fn coloured(colours: Vec<(String, String)>) -> Value {
    Value::Object(colours.into_iter().map(|(column, hue)| (column, Value::String(hue))).collect())
}

/// The kinds that ship, as rows.
fn shipped() -> Vec<Map<String, Value>> {
    kinds().as_array().into_iter().flatten().filter_map(|row| row.as_object().cloned()).collect()
}

/// What a kind that ships is called, by its word.
fn shipped_as(word: &str) -> Option<Map<String, Value>> {
    let word = kernel::text::slug(word);
    shipped().into_iter().find(|row| {
        row.get(BY).and_then(Value::as_str) == Some(word.as_str())
            || row.get("title").and_then(Value::as_str).map(kernel::text::slug) == Some(word.clone())
    })
}

async fn listed(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
) -> ApiResult<Json<Value>> {
    let kinds = app.studio.records.list(&project, KINDS, &who).await?;
    let offered = app.studio.records.defaults_offered((&project, KINDS), &shipped(), BY, &who).await?;
    Ok(Json(json!({ "kinds": kinds, "offered": offered })))
}

/// `{ "add": "<name>", "description": …, "colour": …, "icon": … }`, `{ "take": [<name>…] }`
/// or `{ "decline": [<name>…] }`.
async fn changed(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let records = &app.studio.records;
    let words = |key: &str| -> Vec<String> {
        body.get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect()
    };
    let added = if let Some(name) =
        body.get("add").and_then(Value::as_str).map(str::trim).filter(|name| !name.is_empty())
    {
        match shipped_as(name) {
            Some(_) => {
                records.take_defaults((&project, KINDS), &shipped(), &[name.to_string()], BY, &who).await?
            }
            None => {
                let mut row = Map::new();
                row.insert("title".into(), json!(name));
                for cell in ["description", "colour", "icon"] {
                    if let Some(said) = body.get(cell).and_then(Value::as_str).filter(|said| !said.is_empty())
                    {
                        row.insert(cell.into(), json!(said));
                    }
                }
                vec![records.add(&project, KINDS, row, &who, None).await?]
            }
        }
    } else if !words("take").is_empty() {
        given_back(&app, &project, &words("take"), &who).await;
        records.take_defaults((&project, KINDS), &shipped(), &words("take"), BY, &who).await?
    } else if !words("decline").is_empty() {
        records.decline_defaults((&project, KINDS), &shipped(), &words("decline"), BY, &who).await?;
        Vec::new()
    } else {
        return Err(Error::invalid(
            "say what to do with the board's kinds: `add` a kind by its name, `take` those offered, or `decline` them",
        )
        .into());
    };
    let kinds = records.list(&project, KINDS, &who).await?;
    let offered = records.defaults_offered((&project, KINDS), &shipped(), BY, &who).await?;
    Ok(Json(json!({ "added": added, "kinds": kinds, "offered": offered })))
}

/// Gives back from the Trash, for `who`, each kind of `words` that ships
/// and was taken away from `project`'s board, the latest first, so that
/// the cards that were of it are of it again; what is not there is given
/// as it ships ([`studio::Records::take_defaults`]).
async fn given_back(app: &App, project: &str, words: &[String], who: &kernel::Principal) {
    let trash = crate::trash::of(app);
    let Ok(all) = trash.list(who).await else { return };
    for row in words.iter().filter_map(|word| shipped_as(word)) {
        // What a row in the Trash was called is all a listing says of it.
        let called = kernel::text::slug(row.get("title").and_then(Value::as_str).unwrap_or_default());
        let gone = all.iter().find(|entry| {
            entry.project == project
                && entry.table.as_deref() == Some(KINDS)
                && entry.may
                && kernel::text::slug(&entry.called) == called
        });
        if let Some(gone) = gone {
            let _ = trash.restore(&gone.id, false, who).await;
        }
    }
}

async fn parts(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(json!(app.studio.board.parts(&id, &who).await?)))
}
