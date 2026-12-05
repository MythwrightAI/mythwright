//! The routes of the resource types (card 865, G4), under `/api/types`, which `api` hands to this router as they
//! come, behind the layer that says who is asking:
//!
//! - `GET /api/types`, and `GET`, `PUT` and `DELETE /api/types/{type}`: the kept types. A `PUT` is a whole type, or
//!   `{ "from": { "group", "table" }, "says" }` to save a group's table as it is declared now (Save as type), at the
//!   kept type's next version where there is one;
//! - `GET /api/types/{type}/plan?group=`: what using or updating it there comes to, with nothing written;
//! - `POST /api/types/{type}/use` and `/update` with `{ "group" }`: the one door ([`crate::used`]).

use axum::extract::{Extension, Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use kernel::Error;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::{Caller, Handles, Refused};
use crate::types::{Type, owner_of};

/// The routes, under `/api/types`.
pub fn types() -> Router<Handles> {
    Router::new()
        .route("/", get(listed))
        .route("/{name}", get(shown).put(saved).delete(removed))
        .route("/{name}/plan", get(planned))
        .route("/{name}/use", post(used))
        .route("/{name}/update", post(updated))
}

async fn listed(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
) -> Result<Json<Value>, Refused> {
    let types = handles.types(&caller.who).await?;
    Ok(Json(json!({ "types": types })))
}

async fn shown(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(name): Path<String>,
) -> Result<Json<Value>, Refused> {
    Ok(Json(json!({ "type": handles.type_named(&name, &caller.who).await? })))
}

/// A table of a group, to be saved as a type as it is declared now.
#[derive(Deserialize)]
struct From {
    group: String,
    table: String,
}

#[derive(Deserialize)]
struct Saving {
    from: From,
    #[serde(default)]
    says: String,
}

async fn saved(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(name): Path<String>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Refused> {
    let (one, notices) = match body.get("from") {
        Some(_) => of_table(&handles, &name, &body, &caller).await?,
        None => (Type::read(&body)?, Vec::new()),
    };
    if one.name != name {
        return Err(Error::invalid(format!(
            "this is put at the type `{name}` and says `name = \"{}\"`: a type is put at its own name",
            one.name
        ))
        .into());
    }
    let changed = handles.save_type(one, &caller.who).await?;
    let kept = handles.type_named(&name, &caller.who).await?;
    Ok(Json(json!({ "type": kept, "changed": changed, "notices": notices })))
}

/// The type `name` of a group's table as it is declared now, at the kept type's next version, or 1, with what is said
/// of what it does not keep.
async fn of_table(
    handles: &Handles,
    name: &str,
    body: &Value,
    caller: &Caller,
) -> kernel::Result<(Type, Vec<String>)> {
    let saving: Saving = serde_json::from_value(body.clone()).map_err(|err| {
        Error::invalid(format!(
            "saving a table as a type says `from: {{ group, table }}` and may say `says`: {err}"
        ))
    })?;
    let table = handles.studio.collections.get(&saving.from.group, &saving.from.table).await?;
    table.open_to(&caller.who)?;
    let version = handles.kept_type(name).await?.map_or(1, |kept| kept.version + 1);
    let mut one = Type::of_table(name, version, &saving.says, &table);
    // Saved from a table of the type itself, it keeps what keeps it.
    if table.owner.as_deref() == Some(owner_of(name).as_str()) {
        one.blueprint = handles.kept_type(name).await?.and_then(|kept| kept.blueprint);
        one.icon = handles.kept_type(name).await?.and_then(|kept| kept.icon);
    }
    // What its records steer is kept only by a type with a blueprint, the one thing that reads both tables (card 907,
    // K1): decided once what keeps it is put back, and said where it is dropped.
    let mut notices = Vec::new();
    if one.blueprint.is_none()
        && let Some(steered) = one.steers.take()
    {
        notices.push(format!(
            "the records of `{}` steer those of `{steered}`, and the type `{name}` has no blueprint to read both, so it \
             keeps no `steers`: a table of it steers nothing",
            saving.from.table
        ));
    }
    Ok((one, notices))
}

async fn removed(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(name): Path<String>,
) -> Result<Json<Value>, Refused> {
    handles.remove_type(&name, &caller.who).await?;
    Ok(Json(json!({ "removed": name })))
}

#[derive(Deserialize)]
struct Group {
    group: String,
}

async fn planned(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(name): Path<String>,
    Query(asked): Query<Group>,
) -> Result<Json<Value>, Refused> {
    Ok(Json(handles.type_plan(&asked.group, &name, &caller.who).await?))
}

async fn used(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(name): Path<String>,
    Json(asked): Json<Group>,
) -> Result<Json<Value>, Refused> {
    Ok(Json(handles.use_type(&asked.group, &name, &caller.who).await?))
}

/// Update is Use again, of a group that has the type's table.
async fn updated(
    State(handles): State<Handles>,
    Extension(caller): Extension<Caller>,
    Path(name): Path<String>,
    Json(asked): Json<Group>,
) -> Result<Json<Value>, Refused> {
    let table = handles.studio.collections.find(&asked.group, &name).await?;
    // One kept from whoever asks is not there for them, in the same words.
    let ours = table.as_ref().filter(|table| table.open_to(&caller.who).is_ok());
    if ours.and_then(|table| table.owner.as_deref()) != Some(owner_of(&name).as_str()) {
        return Err(Error::not_found(crate::used::not_yours(&asked.group, &name)).into());
    }
    Ok(Json(handles.use_type(&asked.group, &name, &caller.who).await?))
}
