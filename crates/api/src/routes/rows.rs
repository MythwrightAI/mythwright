//! A table's rows a window at a time (`studio::window`), and what is
//! counted of a view of it: how a page reads a table of a million rows.
//!
//! `GET /collections/{project}/{table}/rows` answers one window: the rows
//! of a view (`view`) as the reader sorts it (`sort`, `down`; several by
//! commas, each greatest first written after `-`: `due,-points`), with a
//! filter's days worked out in the reader's time zone (`zone`), of one band
//! (`band`), from where they got to (`after` or `before`, a place handed
//! out and handed back unread; `at`, a rank; or `around` a row, by its id
//! or its number, which says whether the view shows it and where it
//! stands, `around`), searched for words (`find`), so many (`limit`, a
//! hundred where nobody says, two hundred at most), with the fields asked
//! (`fields`, by name and commas). With `ids` it answers instead each of
//! those rows as the view shows it, whether it shows it and where it
//! stands. `at` beside the answer is where the factory's events had got
//! to as it was read, so that what is said meanwhile is not missed.
//!
//! `GET …/rows/counted` answers how many rows the view shows and the
//! table has, the bands of the column it is gathered by and the figures
//! asked (`figures`, `points:sum,due:filled`), or the view's own; `whole`
//! is false where that is so far, and each count at least so many, with
//! how many of the table's rows were `looked` through. A view whoever
//! asks changed and has not saved is read as they changed it.

use std::collections::BTreeMap;

use axum::extract::{Path, Query, State};
use axum::routing::get;
use axum::{Json, Router};
use kernel::{Error, Principal};
use serde::Deserialize;
use serde_json::Value;
use studio::window::{Asked, Reading};
use windowed::window::{Sort, USUAL};
use windowed::{listed, said};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new()
        .route("/collections/{project}/{name}/rows", get(rows))
        .route("/collections/{project}/{name}/rows/counted", get(counted))
}

/// What a window is asked, as an address says it.
#[derive(Deserialize, Default)]
struct Window {
    view: Option<String>,
    sort: Option<String>,
    down: Option<String>,
    zone: Option<String>,
    band: Option<String>,
    after: Option<String>,
    before: Option<String>,
    at: Option<u64>,
    around: Option<String>,
    find: Option<String>,
    limit: Option<usize>,
    fields: Option<String>,
    ids: Option<String>,
    figures: Option<String>,
    /// A line in the syntax of issue trackers' search, held at once with the view and said back (`acting::queried`).
    q: Option<String>,
}

fn asked(query: &Window) -> Result<Asked, Error> {
    let reading = match (said(&query.after), said(&query.before), query.at, said(&query.around)) {
        (None, None, None, None) => Reading::Start,
        (Some(after), None, None, None) => Reading::After(after.to_string()),
        (None, Some(before), None, None) => Reading::Before(before.to_string()),
        (None, None, Some(at), None) => Reading::At(at),
        (None, None, None, Some(around)) => Reading::Around(around.to_string()),
        _ => {
            return Err(Error::invalid(
                "a window is read from one place: say one of `after`, `before`, `at` and `around`",
            ));
        }
    };
    let down = matches!(said(&query.down), Some("1" | "true" | "yes"));
    let mut sorts = listed(said(&query.sort)).unwrap_or_default().into_iter().map(|field| {
        match field.strip_prefix('-') {
            Some(field) => Sort { field: field.trim().to_string(), down: true },
            None => Sort { field, down: false },
        }
    });
    Ok(Asked {
        view: said(&query.view).map(str::to_string),
        sort: sorts.next().map(|first| Sort { down: first.down || down, ..first }),
        then: sorts.collect(),
        zone: said(&query.zone).map(str::to_string),
        // A band of rows that name nothing is said as nothing: kept as it is.
        band: query.band.clone(),
        find: said(&query.find).map(str::to_string),
        reading,
        limit: query.limit.unwrap_or(USUAL),
        fields: listed(said(&query.fields)),
        drafted: None,
    })
}

/// What is asked, with the asker's own unsaved changes to the view in its place (`people::drafted`).
async fn drafted(
    app: &App,
    query: &Window,
    (project, name): (&str, &str),
    who: &Principal,
) -> Result<Asked, Error> {
    let mut asked = asked(query)?;
    if let Some(view) = asked.view.as_deref() {
        asked.drafted = app.studio.drafted.one(who, project, name, view).await?;
    }
    Ok(asked)
}

async fn rows(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
    Query(query): Query<Window>,
) -> ApiResult<Json<Value>> {
    let mut asked = drafted(&app, &query, (&project, &name), &who).await?;
    let line = if let Some(line) = said(&query.q) {
        acting::queried::queried(&app.studio, (&project, &name), line, &mut asked, &who).await?
    } else {
        Value::Null
    };
    // Where the events had got to before the rows were read: what is said
    // after it may not be in them.
    let at = journal::cursor::for_reader(&app.journal, &app.journal.now(), &who);
    let records = &app.studio.records;
    if let Some(ids) = listed(query.ids.as_deref()) {
        let rows = records.window_ids(&project, &name, &asked, &ids, &who).await?;
        return Ok(Json(serde_json::json!({ "rows": rows, "at": at })));
    }
    let mut answer = records.window(&project, &name, &asked, &who).await?.json();
    (answer["at"], answer["query"]) = (Value::String(at), line);
    Ok(Json(answer))
}

async fn counted(
    State(app): State<App>,
    Auth(who): Auth,
    Path((project, name)): Path<(String, String)>,
    Query(query): Query<Window>,
) -> ApiResult<Json<Value>> {
    let mut asked = drafted(&app, &query, (&project, &name), &who).await?;
    // Held to a line as a window is (`?q=`), so that what is counted is what the rows are (card 1461).
    if let Some(line) = said(&query.q) {
        acting::queried::queried(&app.studio, (&project, &name), line, &mut asked, &who).await?;
    }
    let figures = match listed(query.figures.as_deref()) {
        None => None,
        Some(said) => {
            let mut figures = BTreeMap::new();
            for one in said {
                let Some((field, which)) = one.split_once(':') else {
                    return Err(Error::invalid(format!(
                        "`{one}` is no figure: say each as a column and what is counted of it, as in `points:sum`"
                    ))
                    .into());
                };
                figures.insert(field.trim().to_string(), which.trim().to_string());
            }
            Some(figures)
        }
    };
    Ok(Json(app.studio.records.counted_rows(&project, &name, &asked, figures, &who).await?))
}
