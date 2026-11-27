//! A card routed again by hand: sent to the stage a person or an agent
//! names, with why, in place of where its merge's router sent it
//! (`docs/working/behaviours.md`, *How work merges*).
//!
//! A card that rides a train whose gates are running is never moved in the
//! middle of it: what is asked is said (`card.routed`, who and why), and the
//! train that has it keeps it and sends the card there once it lands. Any
//! other card is moved there at once, the move saying who and why, which is
//! one write with its event; a card waiting for a train in the column it
//! leaves is taken out of the train as any card moved away is.

use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use conductor::InstanceFilter;
use kernel::{Error, Source};
use serde_json::{Value, json};

use super::text;
use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new().route("/board/items/{id}/route", post(route))
}

/// The column of the stage `named` (by its title or its column), and its
/// title, from `project`'s stages.
async fn stage_of(
    app: &App,
    project: &str,
    named: &str,
    who: &kernel::Principal,
) -> Result<(String, String), Error> {
    let rows = app.studio.records.list(project, "stages", who).await?;
    let mut called = Vec::new();
    for row in &rows {
        let title = row.data.get("title").and_then(Value::as_str).unwrap_or_default().to_string();
        let column = match row.data.get("column").and_then(Value::as_str).filter(|column| !column.is_empty())
        {
            Some(column) => column.to_string(),
            None => kernel::rows::slug(&title),
        };
        if title == named || column == named {
            return Ok((column, title));
        }
        called.push(format!("`{title}`"));
    }
    Err(Error::invalid(format!(
        "`{project}` has no stage called `{named}`: its stages are {}",
        if called.is_empty() { "none".to_string() } else { called.join(", ") }
    )))
}

/// Whether `card` rides a train whose gates are running in its column.
async fn riding(app: &App, project: &str, column: &str, card: &str) -> Result<bool, Error> {
    let filter = InstanceFilter {
        live_only: true,
        roots_only: true,
        project: Some(project.to_string()),
        limit: 1000,
        ..InstanceFilter::default()
    };
    let train = format!("train-{column}");
    let standing = app.engine.instances(filter).await?;
    let Some(keeper) = standing.iter().find(|one| one.key == train) else { return Ok(false) };
    let riding = keeper.state.get("riding").and_then(Value::as_array).cloned().unwrap_or_default();
    Ok(riding.iter().any(|one| one.get("card").and_then(Value::as_str) == Some(card)))
}

async fn route(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require("board:write")?;
    let to = text(&body, "to")
        .ok_or_else(|| Error::invalid("where to? give `to`, a stage by its title or column"))?;
    let why = text(&body, "why").unwrap_or_default().to_string();
    let card = app.studio.board.get(&id).await?;
    let (column, title) = stage_of(&app, &card.project, to, &who).await?;
    let said = match why.is_empty() {
        true => format!("routed to {title}"),
        false => format!("routed to {title}: {why}"),
    };
    if riding(&app, &card.project, &card.status, &id).await? {
        let data = json!({
            "card": id, "project": card.project, "train": format!("train-{}", card.status), "to": column,
            "stage": title, "why": why,
        });
        let journal = app.studio.collections.journal_of(&card.project);
        journal.emit("card.routed", Source::actor(who.actor()), data).await?;
        return Ok(Json(json!({ "card": id, "to": column, "came": "held", "says": format!(
            "{id} rides the train of {} whose gates are running: it goes to {title} once that train lands", card.status
        ) })));
    }
    if card.status == column {
        return Ok(Json(
            json!({ "card": id, "to": column, "came": "there", "says": format!("{id} is in {title}") }),
        ));
    }
    let moved = app.studio.board.move_through(&id, &column, None, Some(&said), &who, None).await?;
    Ok(Json(json!({ "card": id, "to": moved.status, "came": "moved", "says": said })))
}
