//! A board's hierarchy of card kinds (card 1032): which kinds a card of
//! each kind may be part of, each kind's `parents` (`std/board`, rows of
//! the table of kinds beside the board, changed as any rows are too).
//! `GET` says each kind with the kinds it may be part of, by title, and the
//! hierarchies offered as one press; `POST` sets them, by name, or as one
//! of those offered, all in one write.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use behaviours::board::KINDS;
use kernel::nested::PRESETS;
use kernel::{Error, Principal};
use serde_json::{Map, Value, json};
use studio::Record;
use studio::board::PARENTS;
use studio::defaults::BY;
use studio::laid::Wanted;

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    Router::new().route("/board/{project}/hierarchy", get(listed).post(changed))
}

/// What a kind is called.
fn title_of(row: &Record) -> &str {
    row.data.get("title").and_then(Value::as_str).unwrap_or(row.id.as_str())
}

/// The kinds, by id, a kind may be part of.
fn parents_of(row: &Record) -> Vec<String> {
    row.data
        .get(PARENTS)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

/// The kind of `rows` that `name` says: by its id, its title, or the word it ships as.
fn kind_named<'a>(rows: &'a [Record], name: &str) -> Option<&'a Record> {
    let slug = kernel::text::slug(name);
    rows.iter().find(|row| row.id == name.trim()).or_else(|| {
        rows.iter().find(|row| kernel::text::slug(title_of(row)) == slug).or_else(|| {
            rows.iter().find(|row| row.data.get(BY).and_then(Value::as_str) == Some(slug.as_str()))
        })
    })
}

/// The board's hierarchy as the API says it: each kind in the table's
/// order, with the kinds it may be part of by id and by title (none, any).
fn said(rows: &[Record]) -> Value {
    let kinds: Vec<Value> = rows
        .iter()
        .map(|row| {
            let parents: Vec<&Record> =
                parents_of(row).iter().filter_map(|id| rows.iter().find(|one| one.id == *id)).collect();
            json!({
                "id": row.id,
                "title": title_of(row),
                "parents": parents.iter().map(|one| one.id.clone()).collect::<Vec<_>>(),
                "titles": parents.iter().map(|one| title_of(one)).collect::<Vec<_>>(),
            })
        })
        .collect();
    let presets: Vec<Value> = PRESETS
        .iter()
        .map(|(name, title, rules)| json!({ "name": name, "title": title, "chosen": chosen(rows, rules) }))
        .collect();
    json!({ "kinds": kinds, "presets": presets })
}

/// What a hierarchy offered asks of `rows`: each kind it names that the
/// board has, with the kinds of those it names the board has that it may
/// be part of; every other kind is held to no rule.
fn preset_of(rows: &[Record], rules: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
    rows.iter()
        .map(|row| {
            let rule = rules.iter().find(|(kind, _)| kind_named(std::slice::from_ref(row), kind).is_some());
            let parents = rule
                .map(|(_, parents)| {
                    parents.iter().filter_map(|one| kind_named(rows, one)).map(|one| one.id.clone()).collect()
                })
                .unwrap_or_default();
            (row.id.clone(), parents)
        })
        .collect()
}

/// Whether the board's kinds say what a hierarchy offered asks.
fn chosen(rows: &[Record], rules: &[(&str, &[&str])]) -> bool {
    let wanted = preset_of(rows, rules);
    wanted.iter().any(|(_, parents)| !parents.is_empty())
        && wanted.iter().all(|(id, parents)| {
            let now = rows.iter().find(|row| row.id == *id).map(parents_of).unwrap_or_default();
            now.len() == parents.len() && parents.iter().all(|one| now.contains(one))
        })
}

async fn listed(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
) -> ApiResult<Json<Value>> {
    let rows = app.studio.records.list(&project, KINDS, &who).await?;
    Ok(Json(said(&rows)))
}

/// `{ "preset": "tasks" }` (or `"none"`, every kind held to no rule), or
/// `{ "parents": { "<kind>": ["<kind>", …] } }`, each kind by its title, its
/// word or its id, an empty list for no rule; kinds not named are left.
async fn changed(
    State(app): State<App>,
    Auth(who): Auth,
    Path(project): Path<String>,
    Json(body): Json<Value>,
) -> ApiResult<Json<Value>> {
    let rows = app.studio.records.list(&project, KINDS, &who).await?;
    if rows.is_empty() {
        return Err(Error::invalid(format!(
            "`{project}`'s board has no card types yet: add some first (`{} board kinds add {project} Task`)",
            brand::CLI
        ))
        .into());
    }
    let wanted = match (
        body.get("preset").and_then(Value::as_str),
        body.get("parents").and_then(Value::as_object),
    ) {
        (Some("none"), _) => rows.iter().map(|row| (row.id.clone(), Vec::new())).collect(),
        (Some(name), _) => preset(&rows, name, &project)?,
        (None, Some(parents)) => named(&rows, parents, &project)?,
        (None, None) => {
            return Err(Error::invalid(
                "say the hierarchy: `preset`, one of those offered (`tasks`) or `none`, or `parents`, the kinds each \
                 kind may be part of (`{\"Task\": [\"Feature\", \"Bug\"]}`)",
            )
            .into());
        }
    };
    write(&app, &project, &rows, wanted, &who).await?;
    let rows = app.studio.records.list(&project, KINDS, &who).await?;
    Ok(Json(said(&rows)))
}

/// What the hierarchy offered as `name` asks of the board's kinds.
fn preset(rows: &[Record], name: &str, project: &str) -> Result<Vec<(String, Vec<String>)>, Error> {
    let Some((_, _, rules)) = PRESETS.iter().find(|(called, ..)| *called == name) else {
        let offered: Vec<&str> = PRESETS.iter().map(|(called, ..)| *called).collect();
        return Err(Error::invalid(format!(
            "no hierarchy is offered as `{name}`: say `{}` or `none`",
            offered.join("`, `")
        )));
    };
    let wanted = preset_of(rows, rules);
    if wanted.iter().all(|(_, parents)| parents.is_empty()) {
        let missing: Vec<&str> = rules.iter().map(|(kind, _)| *kind).collect();
        return Err(Error::invalid(format!(
            "`{project}`'s board lacks the card types this hierarchy names ({}): take them first (`{} board kinds \
             take {project} {}`)",
            missing.join(", "),
            brand::CLI,
            missing.first().copied().unwrap_or_default()
        )));
    }
    Ok(wanted)
}

/// What `parents` asks of the board's kinds, each named.
fn named(
    rows: &[Record],
    parents: &Map<String, Value>,
    project: &str,
) -> Result<Vec<(String, Vec<String>)>, Error> {
    let found = |name: &str| {
        kind_named(rows, name).map(|row| row.id.clone()).ok_or_else(|| {
            Error::invalid(format!(
                "`{project}`'s board has no card type called {name}: add it first (`{} board kinds add {project} {name}`)",
                brand::CLI
            ))
        })
    };
    let mut wanted = Vec::new();
    for (kind, said) in parents {
        let names: Vec<&str> = match said {
            Value::Array(all) => all.iter().filter_map(Value::as_str).collect(),
            Value::String(one) => one.split(',').map(str::trim).filter(|one| !one.is_empty()).collect(),
            Value::Null => Vec::new(),
            _ => {
                return Err(Error::invalid(format!(
                    "say the kinds {kind} may be part of as a list of their names"
                )));
            }
        };
        let ids = names.into_iter().map(found).collect::<Result<Vec<_>, _>>()?;
        wanted.push((found(kind)?, ids));
    }
    Ok(wanted)
}

/// Each kind given the parents asked, those that change, in one write.
async fn write(
    app: &App,
    project: &str,
    rows: &[Record],
    wanted: Vec<(String, Vec<String>)>,
    who: &Principal,
) -> Result<(), Error> {
    let changes: Vec<Wanted> = wanted
        .into_iter()
        .filter(|(id, parents)| {
            rows.iter().find(|row| row.id == *id).map(parents_of).as_ref() != Some(parents)
        })
        .map(|(id, parents)| {
            let mut cells = Map::new();
            cells.insert(PARENTS.into(), json!(parents));
            Wanted::Change { id, cells }
        })
        .collect();
    if changes.is_empty() {
        return Ok(());
    }
    app.studio.records.lay(project, changes, (who, None), None).await.map_err(|refused| refused.error)?;
    Ok(())
}
