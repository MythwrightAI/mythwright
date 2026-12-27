//! Who has each card of a board just now, for whoever may read the board:
//! the agents with a turn on one that is not over, waiting in their queue
//! or in hand (`agents::holding`), and, for whoever may also read
//! behaviours, the work done for a card that is no agent's turn (its
//! command, its merge, its train). A card's face and form say it
//! (the classic client's `src/holding.ts`), and follow it from `agent.turn.*` and
//! `instance.*`.
//!
//! The work that is no agent's is read from the instances under way that
//! do it, by the behaviour each runs and the param that names its card:
//! the stage's own record of it, which a daemon started again takes up as
//! it was. Nothing is kept for any of it.

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use runner::ProcessFilter;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/board/{project}/holding", get(holding))
        .route("/board/{project}/rules", get(rules))
        .route("/board/{project}/times", get(times))
}

/// How long each card of the board took, a window of its cards at a time
/// from `after` (`agents::timeline`): the view of every card's times.
async fn times(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Query(asked): Query<BTreeMap<String, String>>,
) -> ApiResult<Json<Value>> {
    let limit = asked.get("limit").and_then(|limit| limit.parse().ok()).unwrap_or(agents::timeline::MOST);
    Ok(Json(app.agents.board_times(&project, asked.get("after").cloned(), limit, &who).await?))
}

/// The board's rules, as the column menu and `mw board rules` say them (`served::rules`).
async fn rules(State(app): State<App>, Auth(who): Auth, Path(at): Path<String>) -> ApiResult<Json<Value>> {
    Ok(Json(served::rules::rules(&app.agents, &app.studio, &at, &who).await?))
}

/// What is done for a card that is no agent's turn: the behaviour that
/// does it, what it is called here, and the param that names the card or
/// cards (several, with a space between, where a train's gates run).
const WORK: &[(&str, &str, &str)] = &[
    (behaviours::run::NAME, "command", "item"),
    ("std/merge", "merge", "item"),
    (behaviours::merge_each::NAME, "merge", "item"),
    ("std/pass-by-hand", "merge", "item"),
    (behaviours::merge_train::NAME, "train", "item"),
    (behaviours::gating::NAME, "gates", "cards"),
];

async fn holding(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
) -> ApiResult<Json<Value>> {
    who.require("board:read")?;
    app.studio.collections.get(&project, studio::board::BOARD).await?.may_read(&who)?;
    // Which project each card named is of, asked once a card: the turns
    // are of every agent, and only this board's cards are said.
    let mut whose: BTreeMap<String, bool> = BTreeMap::new();
    let mut turns = Vec::new();
    for held in app.agents.on_cards(&who).await? {
        if !whose.contains_key(&held.card) {
            let ours = app.studio.board.get(&held.card).await.is_ok_and(|card| card.project == project);
            whose.insert(held.card.clone(), ours);
        }
        if whose[&held.card] {
            turns.push(held);
        }
    }
    let mut work = Vec::new();
    if who.require("blueprints:read").is_ok() {
        for (name, what, param) in WORK {
            let filter = ProcessFilter {
                live_only: true,
                project: Some(project.clone()),
                nobodys: false,
                opened: None,
                parent: None,
                roots_only: false,
                behaviour: Some(name.to_string()),
                environment: None,
                supervisor: None,
                limit: 500,
            };
            for process in app.engine.processes(filter).await? {
                let named = process.params.get(*param).and_then(Value::as_str).unwrap_or_default();
                let cards: Vec<&str> = named.split_whitespace().collect();
                if !cards.is_empty() {
                    work.push(
                        json!({ "instance": process.id, "key": process.key, "what": what, "cards": cards }),
                    );
                }
            }
        }
    }
    // What a page reads again when an instance of one begins: those whose work is said here.
    let behaviours: Vec<&str> = WORK.iter().map(|(name, _, _)| *name).collect();
    Ok(Json(json!({ "project": project, "turns": turns, "work": work, "behaviours": behaviours })))
}
