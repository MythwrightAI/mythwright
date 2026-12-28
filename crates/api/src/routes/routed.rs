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
//!
//! And a train cancelled while its gates run (`train.cancel`, one write):
//! its gates, a child of the train's own, hear it and are cut off, and the
//! train sends its cards back to gathering, telling each (`train.back`).

use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::{Error, Source};
use runner::ProcessFilter;
use serde_json::{Value, json};

use super::text;
use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/board/items/{id}/route", post(route))
        .route("/board/items/{id}/review", get(review))
        .route("/board/items/{id}/asks", get(asks))
        .route("/board/items/{id}/path", get(path))
        .route("/board/items/{id}/turns/{turn}/log", get(turn_log))
        .route("/board/{project}/trains/{stage}/cancel", post(cancel))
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

/// The train that stands for the stage of `column`, where one does.
async fn keeper(app: &App, project: &str, column: &str) -> Result<Option<runner::ProcessInfo>, Error> {
    let filter = ProcessFilter {
        live_only: true,
        roots_only: true,
        project: Some(project.to_string()),
        limit: 1000,
        ..ProcessFilter::default()
    };
    let train = format!("train-{column}");
    Ok(app.engine.processes(filter).await?.into_iter().find(|one| one.key == train))
}

/// Whether `card` rides a train whose gates are running in its column.
async fn riding(app: &App, project: &str, column: &str, card: &str) -> Result<bool, Error> {
    let Some(keeper) = keeper(app, project, column).await? else { return Ok(false) };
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

/// The train of the stage `stage` (by its title or its column) cancelled
/// while its gates run, with why: its cards go back to gathering.
async fn cancel(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, stage)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    who.require("board:write")?;
    let why = text(&body, "why").unwrap_or_default().to_string();
    let (column, title) = stage_of(&app, &project, &stage, &who).await?;
    let none = || {
        Error::conflict(format!(
            "the train of {title} has no gates running, and nothing is cancelled: a train is cancelled while its \
             gates run, and one gathering is changed by moving its cards"
        ))
    };
    let train = format!("train-{column}");
    // One asking at a time for a train, from the look to the saying: two
    // at once had each found the gates running and each said the cancel.
    let _turn = app.studio.collections.changing(&format!("{project}/{train}")).await;
    let keeper = keeper(&app, &project, &column).await?.ok_or_else(none)?;
    let children = ProcessFilter {
        live_only: true,
        parent: Some(keeper.id.clone()),
        limit: 1000,
        ..ProcessFilter::default()
    };
    let gating = app.engine.processes(children).await?.into_iter().find(|one| one.key.starts_with("gates-"));
    let gating = gating.ok_or_else(none)?;
    // Gates that heard a cancel run on until they have ended: a person
    // asking again meanwhile (whose answer was lost to a stop, the gates
    // ending once the daemon is back) is told so, and it is said once.
    let journal = app.studio.collections.journal_of(&project);
    if journal.said("train.cancel", "gates", &gating.id).await? {
        return Err(Error::conflict(format!(
            "the train of {title} was cancelled already: its gates are being cut off, and its cards go back to \
             gathering"
        ))
        .into());
    }
    let data = json!({
        "project": project, "train": train, "stage": title, "why": why, "by": who.actor(), "gates": gating.id,
    });
    journal.emit("train.cancel", Source::actor(who.actor()), data).await?;
    let riding = keeper.state.get("riding").and_then(Value::as_array).cloned().unwrap_or_default();
    let cards: Vec<&str> = riding.iter().filter_map(|one| one.get("card").and_then(Value::as_str)).collect();
    Ok(Json(json!({ "train": train, "cards": cards, "came": "asked", "says": format!(
        "the train of {title} is cancelled: its gates are cut off, and {} go back to gathering", cards.join(", ")
    ) })))
}

/// The stage row of `project`'s stages whose column is `column`, as it is
/// written, with its column said: none where no stage has the column.
async fn row_of(
    app: &App,
    project: &str,
    column: &str,
    who: &kernel::Principal,
) -> Result<Option<serde_json::Map<String, Value>>, Error> {
    let rows = match app.studio.records.list(project, "stages", who).await {
        Ok(rows) => rows,
        Err(err) if err.kind == kernel::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    Ok(rows.into_iter().map(|row| row.data).find_map(|mut data| {
        let title = data.get("title").and_then(Value::as_str).unwrap_or_default().to_string();
        let said = data.get("column").and_then(Value::as_str).filter(|column| !column.is_empty());
        let own = said.map(str::to_string).unwrap_or_else(|| kernel::rows::slug(&title));
        data.insert("column".into(), json!(own));
        (own == column).then_some(data)
    }))
}

/// How the stages of its project take a card approved by hand (`told::Stage`): the column the stage that looks over
/// cards where it is hands what passes to, none where no such stage has its column or it hands them nowhere; and the
/// columns of every stage that looks cards over, for a card approved where none does.
pub(super) async fn takes_approval(
    app: &App,
    card: &studio::Item,
    who: &kernel::Principal,
) -> Result<told::Stage, Error> {
    let reviews = |row: &serde_json::Map<String, Value>| {
        matches!(row.get("does").and_then(Value::as_str), None | Some("") | Some("review"))
    };
    // Where cards are looked over is the board's own shape, and holds for whoever approves one: read as the factory,
    // so that one who may not read the stages is refused as anybody is. Where a card goes is theirs to have read.
    let rows = match app.studio.records.list(&card.project, "stages", &kernel::Principal::system()).await {
        Ok(rows) => rows,
        Err(err) if err.kind == kernel::ErrorKind::NotFound => Vec::new(),
        Err(err) => return Err(err),
    };
    let column = |row: &serde_json::Map<String, Value>| {
        let said = row.get("column").and_then(Value::as_str).filter(|column| !column.is_empty());
        said.map(str::to_string).unwrap_or_else(|| {
            kernel::rows::slug(row.get("title").and_then(Value::as_str).unwrap_or_default())
        })
    };
    let looks = rows.iter().map(|row| &row.data).filter(|row| reviews(row)).map(column).collect();
    if !who.can("records:read") {
        return Ok(told::Stage { to: None, looks });
    }
    let row = row_of(app, &card.project, &card.status, who).await?;
    let pass =
        row.filter(reviews).and_then(|row| row.get("pass").and_then(Value::as_str).map(str::to_string));
    Ok(told::Stage { to: pass.filter(|pass| !pass.is_empty()), looks })
}

/// The first of `project`'s stages that reviews, with its column said.
async fn first_reviewing(
    app: &App,
    project: &str,
    who: &kernel::Principal,
) -> Result<Option<serde_json::Map<String, Value>>, Error> {
    let rows = match app.studio.records.list(project, "stages", who).await {
        Ok(rows) => rows,
        Err(err) if err.kind == kernel::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    let first = rows
        .into_iter()
        .map(|row| row.data)
        .find(|data| matches!(data.get("does").and_then(Value::as_str), None | Some("") | Some("review")));
    Ok(match first {
        Some(data) => {
            let title = data.get("title").and_then(Value::as_str).unwrap_or_default().to_string();
            let said = data.get("column").and_then(Value::as_str).filter(|column| !column.is_empty());
            let column = said.map(str::to_string).unwrap_or_else(|| kernel::rows::slug(&title));
            row_of(app, project, &column, who).await?
        }
        None => None,
    })
}

/// What a card's review is under, and where each field of it comes from:
/// the card's own, its column's (the stage row that reviews where the
/// card is, or where the stage it is in hands it on to), or the program's
/// default (`deciding::policy::effective`). For whoever may read the board.
async fn review(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("board:read")?;
    let card = app.studio.board.get(&id).await?;
    let mut row = row_of(&app, &card.project, &card.status, &who).await?;
    let reviews = |row: &serde_json::Map<String, Value>| {
        matches!(row.get("does").and_then(Value::as_str), None | Some("") | Some("review"))
    };
    if let Some(working) = row.clone().filter(|row| !reviews(row)) {
        let pass = working.get("pass").and_then(Value::as_str).unwrap_or_default().to_string();
        row = match pass.is_empty() {
            true => None,
            false => row_of(&app, &card.project, &pass, &who).await?.filter(reviews),
        };
    }
    // A card in a column no stage reviews from, nor hands on to one that
    // does (one not yet made ready), is shown the review it would come to:
    // the project's first stage that reviews.
    if row.is_none() {
        row = first_reviewing(&app, &card.project, &who).await?;
    }
    let row = row.unwrap_or_default();
    let role = row.get("role").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| {
        kernel::rows::slug(row.get("title").and_then(Value::as_str).unwrap_or("reviewer"))
    });
    // How many the role has, as the fleet's `agents` counts them.
    let agents = match app.studio.records.list(&card.project, "agents", &who).await {
        Ok(rows) => rows
            .iter()
            .filter(|one| {
                let title = one.data.get("title").and_then(Value::as_str).unwrap_or_default();
                let of = one.data.get("role").and_then(Value::as_str).map(str::to_string);
                of.unwrap_or_else(|| kernel::rows::slug(title)) == role
            })
            .map(|one| one.data.get("count").and_then(Value::as_f64).unwrap_or(1.0) as i64)
            .sum(),
        Err(_) => 0,
    };
    // And each external agent listed with the project that sits in the role, as the fleet counts it for a stage that
    // reviews (card 1345, `agent.outside`).
    let outside = app
        .agents
        .slots()
        .await?
        .iter()
        .filter(|slot| {
            slot.external()
                && slot.active
                && !slot.leaving
                && slot.role == role
                && slot.project.as_deref() == Some(card.project.as_str())
        })
        .count() as i64;
    let agents = agents + outside;
    let fields = card.card.data();
    let cells = deciding::policy::effective(&row, &fields, agents);
    let said = deciding::policy::says(&cells);
    // Where a person who passes it moves it (the row's `pass`), and whether that merges its branch, as
    // `std/reviewing` hears such a move (`by_hand`, filled from `merge` where the row says none); and whether it waits
    // on a person there: in the column the row reviews, with no agent of the role or no seat to look at it.
    let pass = row.get("pass").and_then(Value::as_str).filter(|pass| !pass.is_empty()).map(str::to_string);
    let by_hand = match row.get("by_hand").and_then(Value::as_str).filter(|by| !by.is_empty()) {
        Some(by) => by.to_string(),
        None if row.get("merge") == Some(&json!(true)) => "merge".to_string(),
        None => "leave".to_string(),
    };
    let seats =
        cells.iter().find(|cell| cell.name == "seats").and_then(|cell| cell.value.as_i64()).unwrap_or(0);
    let column = row.get("column").and_then(Value::as_str).unwrap_or_default();
    let person = !column.is_empty() && card.card.status == column && (agents == 0 || seats == 0);
    let cells: Vec<Value> = cells
        .iter()
        .map(|cell| json!({ "name": cell.name, "value": cell.value, "from": cell.from }))
        .collect();
    Ok(Json(json!({
        "card": id,
        "column": row.get("column").cloned().unwrap_or(Value::Null),
        "stage": row.get("title").cloned().unwrap_or(Value::Null),
        "role": role,
        "cells": cells,
        "says": said,
        "pass": pass,
        "by_hand": by_hand,
        "reviewers": agents,
        "person": person,
    })))
}

/// The stage row where a card is worked, for where what its worker asks
/// goes: the row that works cards of the column it is in, else of the
/// column it was taken from (a card in hand, or handed on), else the
/// project's first stage that works cards.
async fn working_row(
    app: &App,
    card: &studio::Item,
    who: &kernel::Principal,
) -> Result<Option<serde_json::Map<String, Value>>, Error> {
    let works =
        |row: &serde_json::Map<String, Value>| row.get("does").and_then(Value::as_str) == Some("work");
    let taken = card.card.more.get("taken").and_then(Value::as_str).unwrap_or_default().to_string();
    for column in [card.card.status.clone(), taken] {
        if column.is_empty() {
            continue;
        }
        if let Some(row) = row_of(app, &card.project, &column, who).await?.filter(works) {
            return Ok(Some(row));
        }
    }
    let rows = match app.studio.records.list(&card.project, "stages", who).await {
        Ok(rows) => rows,
        Err(err) if err.kind == kernel::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err),
    };
    let first = rows.into_iter().map(|row| row.data).find(works);
    Ok(match first {
        Some(data) => {
            let title = data.get("title").and_then(Value::as_str).unwrap_or_default().to_string();
            let said = data.get("column").and_then(Value::as_str).filter(|column| !column.is_empty());
            let column = said.map(str::to_string).unwrap_or_else(|| kernel::rows::slug(&title));
            row_of(app, &card.project, &column, who).await?
        }
        None => None,
    })
}

/// Where what a card's worker asks or reports for a person goes, and where
/// each field of that comes from: the card's own, its column's (the stage
/// row where it is worked), or the default (`deciding::asks::effective`);
/// and who leads it now, who would be named. For whoever may read the board.
async fn asks(State(app): State<App>, Auth(who): Auth, Path(id): Path<String>) -> ApiResult<Json<Value>> {
    who.require("board:read")?;
    let card = app.studio.board.get(&id).await?;
    let row = working_row(&app, &card, &who).await?.unwrap_or_default();
    let cells = deciding::asks::effective(&row, &card.card.data());
    let said = deciding::asks::says(&cells);
    let (talk, _) = app.agents.following(&card).await;
    let slots = app.agents.slots().await.unwrap_or_default();
    let up: Vec<String> = slots
        .iter()
        .filter(|slot| slot.active && !slot.leaving && !slot.external())
        .map(|slot| slot.name.clone())
        .collect();
    let (lead, why) = agents::lead::lead(&talk.following, card.card.assignee.as_deref(), &up, "");
    let cells: Vec<Value> = cells
        .iter()
        .map(|cell| json!({ "name": cell.name, "value": cell.value, "from": cell.from, "wrong": cell.wrong }))
        .collect();
    Ok(Json(json!({
        "card": id,
        "column": row.get("column").cloned().unwrap_or(Value::Null),
        "stage": row.get("title").cloned().unwrap_or(Value::Null),
        "cells": cells,
        "lead": if lead.is_empty() { Value::Null } else { json!(lead) },
        "lead_is": why,
        "says": said,
    })))
}

/// Where a card has been and is expected to go (`agents::path`), with
/// what the query gives of its review policy and its asks tried over it.
async fn path(
    State(app): State<App>,
    Auth(who): Auth,
    Path(id): Path<String>,
    Query(over): Query<std::collections::BTreeMap<String, String>>,
) -> ApiResult<Json<Value>> {
    let over = over.into_iter().map(|(name, value)| (name, Value::String(value))).collect();
    Ok(Json(app.agents.path(&id, &over, &app.engine, &who).await?))
}

/// What the program of one of a card's turns printed as it worked, from
/// the line after `after` (`agents::doing`): what its Stages tab opens.
async fn turn_log(
    State(app): State<App>,
    Auth(who): Auth,
    Path((id, turn)): Path<(String, String)>,
    Query(asked): Query<std::collections::BTreeMap<String, String>>,
) -> ApiResult<Json<Value>> {
    let after = asked.get("after").and_then(|after| after.parse().ok()).unwrap_or(0);
    Ok(Json(json!({ "lines": app.agents.turn_log(&id, &turn, after, &who).await? })))
}
