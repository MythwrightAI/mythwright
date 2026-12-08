//! A board's columns a window at a time (`windowed::lane`): what a page
//! that lays a board out in columns reads of it, so that a column of eight
//! hundred cards is not read and drawn whole to show a screen of it.
//!
//! `GET /board/{project}?first=50` answers each column's first `first`
//! cards in the order it is shown in, column by column (`sort`, the whole view's, and
//! `lanes`, each column's own as a JSON object by its name), and beside
//! them for each column how many cards it has, the order it was read in
//! and where to read on (`windows`); of the cards left out, those part of
//! another (`rest`, each `[id, column, part_of]`) and what those named by
//! the cards answered are called (`called`), so that what a card's face
//! says of its parts and its parent is so of the whole board.
//!
//! `GET /board/{project}/columns/{column}/cards` answers the next window
//! of one column (`sort` as `windows` said it, `after`, `limit`), or a
//! page of it by the rank its first card has (`at`: a view read a page at
//! a time), read by the column's index and nothing else of the board.

use std::collections::{BTreeMap, HashMap, HashSet};

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use kernel::Error;
use serde::Deserialize;
use serde_json::{Value, json};
use studio::board::Item;
use windowed::lane::{self, FIRST, Laid, Lane, Window};
use windowed::window::MOST;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new().route("/board/{project}/columns/{column}/cards", get(cards))
}

/// What the board is read with where its columns are read a window at a time.
#[derive(Deserialize, Default)]
pub(crate) struct Firsts {
    first: Option<usize>,
    sort: Option<String>,
    lanes: Option<String>,
}

impl Firsts {
    pub(crate) fn asked(&self) -> bool {
        self.first.is_some()
    }
}

/// The board's priority words, highest first, where it keeps them.
async fn priorities(app: &App, project: &str) -> Vec<String> {
    let board = app.studio.collections.get(project, studio::board::BOARD).await;
    board.ok().and_then(|board| board.field("priority").map(|field| field.of.clone())).unwrap_or_default()
}

fn words(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str).map(str::trim).filter(|said| !said.is_empty())
}

fn laid(item: &Item) -> Laid<'_> {
    Laid {
        number: item.number,
        position: item.position,
        created: item.created,
        priority: words(item.more.get("priority")),
        due: item.due.as_deref(),
    }
}

fn part_of(item: &Item) -> Option<&str> {
    words(item.more.get("part_of"))
}

/// The board's cards as `firsts` asks: each column's first window, how
/// many each has and where to read on, and what is said of the rest.
pub(crate) async fn firsts(
    app: &App,
    project: &str,
    columns: &[String],
    items: Vec<Item>,
    firsts: &Firsts,
) -> ApiResult<Value> {
    let first = firsts.first.unwrap_or(FIRST).clamp(1, MOST);
    let lanes: BTreeMap<String, String> =
        match firsts.lanes.as_deref().map(str::trim).filter(|said| !said.is_empty()) {
            None => BTreeMap::new(),
            Some(said) => serde_json::from_str(said).map_err(|_| {
                Error::invalid(
                    "`lanes` is each column's order by its name, as a JSON object: {\"done\": \"newest\"}",
                )
            })?,
        };
    let whole = firsts.sort.as_deref().unwrap_or_default();
    let priorities = priorities(app, project).await;
    let mut by_column: HashMap<&str, Vec<&Item>> = HashMap::new();
    for item in &items {
        by_column.entry(item.status.as_str()).or_default().push(item);
    }
    // Each column's window in its order, column by column.
    let mut answered: Vec<&Item> = Vec::new();
    let mut windows = serde_json::Map::new();
    // A column a card says it is in that the board no longer has is answered too, as the whole board answers it.
    let mut named: Vec<&str> = columns.iter().map(String::as_str).collect();
    named.extend(by_column.keys().filter(|column| !columns.iter().any(|one| one == *column)));
    for column in named {
        let cards = by_column.get(column).map(Vec::as_slice).unwrap_or_default();
        let shown = Lane::of(lanes.get(column).map_or(whole, String::as_str))?.shown(cards.len(), first);
        let rows: Vec<Laid<'_>> = cards.iter().map(|item| laid(item)).collect();
        let read = lane::window(column, shown, &rows, &priorities, None, first)?;
        answered.extend(read.rows.iter().map(|at| cards[*at]));
        windows.insert(
            column.to_string(),
            json!({ "total": cards.len(), "sort": shown.word(), "after": read.after }),
        );
    }
    let kept: HashSet<&str> = answered.iter().map(|item| item.id.as_str()).collect();
    let left: Vec<&Item> = items.iter().filter(|item| !kept.contains(item.id.as_str())).collect();
    let rest: Vec<Value> = left
        .iter()
        .filter_map(|item| part_of(item).map(|parent| json!([item.id, item.status, parent])))
        .collect();
    let parents: HashSet<&str> = answered.iter().filter_map(|item| part_of(item)).collect();
    // And what the cards answered wait on, where it was left out, with its column: whether each is blocked.
    let waits = |item: &&Item| item.more.get("after").and_then(Value::as_array).cloned().unwrap_or_default();
    let waited: HashSet<String> =
        answered.iter().flat_map(waits).filter_map(|id| id.as_str().map(str::to_string)).collect();
    let named = left.iter().filter(|item| parents.contains(item.id.as_str()) || waited.contains(&item.id));
    let called: serde_json::Map<String, Value> =
        named.clone().map(|item| (item.id.clone(), json!(item.title))).collect();
    let ends: serde_json::Map<String, Value> =
        named.map(|item| (item.id.clone(), json!(item.status))).collect();
    Ok(json!({ "items": answered, "windows": windows, "rest": rest, "called": called, "ends": ends }))
}

/// Where a column is read on from.
#[derive(Deserialize, Default)]
struct Next {
    sort: Option<String>,
    after: Option<String>,
    at: Option<usize>,
    limit: Option<usize>,
}

/// The next window of one column, in the order the board's answer said it is read in.
async fn cards(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, column)): Path<(String, String)>,
    Query(next): Query<Next>,
) -> ApiResult<Json<Value>> {
    who.require("board:read")?;
    let shown = Lane::of(next.sort.as_deref().unwrap_or_default())?;
    let limit = next.limit.unwrap_or(FIRST).clamp(1, MOST);
    let mut cards = app.studio.board.column(&project, &column).await?;
    app.studio.board.seen_by(&project, &mut cards, &who).await?;
    let priorities = priorities(&app, &project).await;
    let rows: Vec<Laid<'_>> = cards.iter().map(laid).collect();
    let read: Window = match (next.after.as_deref(), next.at) {
        (Some(_), Some(_)) => {
            return Err(
                Error::invalid("a column is read on from one place: say `after` or `at`, not both").into()
            );
        }
        (after, None) => lane::window(&column, shown, &rows, &priorities, after, limit)?,
        (None, Some(at)) => lane::window_at(&column, shown, &rows, &priorities, at, limit),
    };
    let answered: Vec<&Item> = read.rows.iter().map(|at| &cards[*at]).collect();
    Ok(Json(json!({ "cards": answered, "after": read.after, "total": cards.len(), "sort": shown.word() })))
}
