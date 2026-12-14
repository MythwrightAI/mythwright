//! The factories on this device, for a page that offers the way to another.
//!
//! A page is in one factory, and is told of the others by name and by an
//! address it can open. The address has to be one that works from where
//! the page is, and that is not always knowable: another factory listening
//! on this device only cannot be opened from a phone, and a page that came
//! through a proxy came through one that leads here and nowhere else. Where
//! no address can honestly be given, none is: the factory is listed with
//! the reason instead, and nothing is guessed (`folders::reached`).

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::http::header::HOST;
use axum::routing::{get, post};
use axum::{Json, Router};
use folders::reached::{FORWARDING, Reached, way_to};
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::state::{App, Auth};

pub fn routes() -> Router<App> {
    // `/environments` is what a page from before 0.1.0, left open as the
    // daemon is replaced, asks: it is answered the same.
    Router::new()
        .route("/profiles", get(profiles))
        .route("/environments", get(profiles))
        .route("/profiles/{name}/reset", post(reset))
        .route("/profile/vars", get(vars))
}

/// The variables of this factory's profile, as they are now, for whoever may read blueprints, whom they are shown
/// to: changed through `std/profile` (`POST /api/apply`, `mw profile set`).
async fn vars(State(app): State<App>, Auth(who): Auth) -> ApiResult<Json<Value>> {
    who.require("blueprints:read")?;
    Ok(Json(json!({ "profile": app.engine.profile(), "vars": app.engine.variables() })))
}

/// Another profile on this device started over (`folders::startover`):
/// its daemon stopped, and its data folder put aside, dated. Never this
/// factory's own, nor the factory's own folder. It takes managing this
/// factory, and is what its owner could do from a terminal on this machine.
async fn reset(State(app): State<App>, Auth(who): Auth, Path(name): Path<String>) -> ApiResult<Json<Value>> {
    who.require("admin")?;
    // What it had cannot be put back from here: done elevated.
    who.require("elevated:erase")?;
    let registry = app.place.registry.clone();
    let named = name.clone();
    let listed = match registry {
        Some(registry) => {
            tokio::task::spawn_blocking(move || registry.named(&named)).await.map_err(|err| {
                kernel::Error::internal(format!("reading the factories on this device crashed: {err}"))
            })??
        }
        None => Vec::new(),
    };
    let data = match listed.as_slice() {
        [one] => one.data.clone(),
        [] => {
            return Err(
                kernel::Error::not_found(format!("there is no profile `{name}` on this device")).into()
            );
        }
        _ => {
            return Err(kernel::Error::conflict(format!(
                "more than one factory on this device is called `{name}`: start the one meant over from a terminal"
            ))
            .into());
        }
    };
    let usual = folders::profile::usual_data();
    let now = app.journal.now_ms();
    let aside = folders::startover::start_over(&name, &data, &usual, Some(&app.place.data), now).await?;
    Ok(Json(json!({ "profile": name, "data": data, "aside": aside })))
}

/// The named factories on this device: what each is called, whether it is
/// this one, and where the page that asked can open it, or why it cannot.
async fn profiles(State(app): State<App>, Auth(who): Auth, headers: HeaderMap) -> ApiResult<Json<Value>> {
    // Which other factories are on this device, and where, is the fleet's to tell.
    who.require("fleet:read")?;
    let reached = Reached {
        host: headers.get(HOST).and_then(|host| host.to_str().ok()),
        forwarded: FORWARDING.iter().any(|name| headers.contains_key(*name)),
    };
    let registry = app.place.registry.clone();
    let mut factories = match registry {
        Some(registry) => {
            tokio::task::spawn_blocking(move || registry.factories()).await.map_err(|err| {
                kernel::Error::internal(format!("reading the factories on this device crashed: {err}"))
            })??
        }
        None => Vec::new(),
    };
    // This one is listed whether or not the list could be written to.
    if let Some(name) = &app.place.profile
        && !factories.iter().any(|factory| factory.data == app.place.data)
    {
        factories.push(crate::registry::Factory {
            name: name.clone(),
            data: app.place.data.clone(),
            address: app.addr,
        });
        factories.sort_by(|a, b| a.name.cmp(&b.name));
    }
    let listed: Vec<Value> = factories
        .iter()
        .map(|factory| {
            if factory.data == app.place.data {
                return json!({ "name": factory.name, "this": true, "url": null, "why": null });
            }
            match way_to(app.addr, &reached, &factory.name, factory.address) {
                Ok(url) => json!({ "name": factory.name, "this": false, "url": url, "why": null }),
                Err(why) => json!({ "name": factory.name, "this": false, "url": null, "why": why }),
            }
        })
        .collect();
    // And said under the names it had before 0.1.0, for a page from then.
    Ok(Json(json!({
        "profile": app.place.profile, "profiles": listed.clone(),
        "environment": app.place.profile, "environments": listed,
    })))
}
