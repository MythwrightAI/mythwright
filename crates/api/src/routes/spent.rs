//! System resources, under each Measurements page (card 852): what the
//! daemon's parts, each project, each agent's turn, hosted service and step
//! spend of the machine (`hosting::spent`, `kernel::spent`), at once and
//! followed. A project's rows go only to whoever opens that project
//! (decision 0012); the daemon's own, the machine's and what is nobody's
//! only to the factory's page, with nothing narrowed.
//!
//! Following them is what keeps them sampled: every five seconds while a
//! page follows, and not at all while none does (`[rest]`).

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::time::Duration;

use axum::extract::{Query, State};
use axum::http::request::Parts;
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::routing::get;
use axum::{Json, Router};
use futures_util::Stream;
use hosting::spent::{GIVEN, NOT_GIVEN, SAMPLE_EVERY};
use kernel::Principal;
use kernel::spent::{Part, Table};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth, Bearing};

pub fn routes() -> Router<App> {
    Router::new().route("/metrics/resources", get(now)).route("/metrics/resources/follow", get(follow))
}

/// Whose resources: `projects`, a comma-separated list of the projects a
/// workspace's or a project's page is of; everything, where it is left out.
#[derive(Clone, Deserialize)]
struct Of {
    projects: Option<String>,
}

impl Of {
    fn projects(&self) -> Option<Vec<String>> {
        self.projects.as_ref().map(|list| {
            list.split(',').map(str::trim).filter(|one| !one.is_empty()).map(str::to_string).collect()
        })
    }
}

/// What the factory spends now, as `who` may read it.
async fn now(State(app): State<App>, Auth(who): Auth, Query(of): Query<Of>) -> ApiResult<Json<Value>> {
    who.require("fleet:read")?;
    let table = app.hosting.spent_now().await;
    Ok(Json(told(&app, &who, table.as_deref().map_err(String::as_str), &of).await))
}

/// The same at once and again each time it is sampled, for as long as
/// whoever asked still may: sampling goes on while anybody follows.
async fn follow(
    State(app): State<App>,
    Query(of): Query<Of>,
    parts: Parts,
) -> ApiResult<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>> {
    // Listened for before asking who this is, as the event stream does.
    let withdrawn = app.studio.identity.withdrawn();
    let bearing = Bearing::of(&parts, &app);
    let who = crate::state::who(&parts, &app).await?;
    who.require("fleet:read")?;
    let following = (GIVEN).then(|| app.hosting.follow_spent());
    let held = (following, app, who, bearing, withdrawn, of, true);
    let stream = futures_util::stream::unfold(
        held,
        |(mut following, app, mut who, bearing, mut withdrawn, of, first)| async move {
            loop {
                // Where the system gives no figures, that is said once, and nothing follows.
                let Some(tables) = following.as_mut().map(|following| &mut following.tables) else {
                    if !first {
                        withdrawn.changed().await.ok()?;
                        continue;
                    }
                    let said = told(&app, &who, Err(NOT_GIVEN), &of).await;
                    let frame = SseEvent::default().json_data(said).ok()?;
                    return Some((Ok(frame), (following, app, who, bearing, withdrawn, of, false)));
                };
                let table = match first {
                    // One sampled for an earlier page or asked once, long ago, waits for the sample begun now.
                    true => {
                        let recent = app.journal.now_ms() - SAMPLE_EVERY.as_millis() as i64;
                        tables.borrow_and_update().clone().filter(|table| table.at >= recent)
                    }
                    false => None,
                };
                let table = match table {
                    Some(table) => table,
                    None => tokio::select! {
                        biased;
                        changed = withdrawn.changed() => {
                            changed.ok()?;
                            who = bearing.as_ref()?.who(&app).await.ok()?;
                            who.require("fleet:read").ok()?;
                            continue;
                        }
                        changed = tables.changed() => {
                            changed.ok()?;
                            let Some(table) = tables.borrow_and_update().clone() else { continue };
                            table
                        }
                    },
                };
                let said = told(&app, &who, Ok(&table), &of).await;
                let frame = SseEvent::default().json_data(said).ok()?;
                return Some((Ok(frame), (following, app, who, bearing, withdrawn, of, false)));
            }
        },
    );
    Ok(Sse::new(stream).keep_alive(KeepAlive::new().interval(Duration::from_secs(20)).text("still here")))
}

/// What of a table `who` is handed for the page `of` is of: a project's
/// rows where they open it and the page is of it; the rest, the daemon as
/// a whole and the machine only on the factory's page. A turn is its
/// agent's project's.
async fn told(app: &App, who: &Principal, table: Result<&Table, &str>, of: &Of) -> Value {
    let only = of.projects();
    let whole = only.is_none();
    let machine = match whole {
        true => {
            let data = app.place.data.clone();
            tokio::task::spawn_blocking(move || hosting::resources(&data).ok()).await.ok().flatten()
        }
        false => None,
    };
    let table = match table {
        Ok(table) => table,
        Err(said) => return json!({ "given": false, "said": said, "machine": machine, "rows": [] }),
    };
    let agents: BTreeMap<String, Option<String>> = match table.rows.iter().any(|row| row.part == Part::Turn) {
        true => app
            .agents
            .slots()
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|slot| (slot.name, slot.project))
            .collect(),
        false => BTreeMap::new(),
    };
    let rows: Vec<Value> = table
        .rows
        .iter()
        .cloned()
        .map(|mut row| {
            if row.part == Part::Turn && row.project.is_none() {
                row.project = agents.get(&row.what).cloned().flatten();
            }
            row
        })
        .filter(|row| match &row.project {
            Some(project) => who.opens(project) && only.as_ref().is_none_or(|only| only.contains(project)),
            None => whole,
        })
        .map(|row| {
            let mut said = json!(row);
            said["part_said"] = json!(row.part.said());
            said
        })
        .collect();
    json!({
        "given": true,
        "at": table.at,
        "over_ms": table.over_ms,
        "every_ms": SAMPLE_EVERY.as_millis() as u64,
        "daemon": whole.then_some(&table.daemon),
        "machine": machine,
        "rows": rows,
    })
}
