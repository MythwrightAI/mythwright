//! The work of a project, or of every project, stopped for a while and started again (decision 0048): how it stands,
//! with what is at work as a confirmation says it, and the press. One route for all of it: `project` names one, and
//! nothing named is every project whoever asks opens.

use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use conducting::quieting;
use conducting::stopping::{self, By};
use kernel::{Error, Principal};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::ApiResult;
use crate::routes::text;
use crate::state::{App, Auth};

pub(super) fn routes() -> Router<App> {
    Router::new().route("/work", get(read).post(press))
}

#[derive(Deserialize)]
struct Which {
    project: Option<String>,
}

/// The projects asked of: the one named, by its id or a name it answers to; or every project whoever asks opens.
async fn which(app: &App, who: &Principal, project: Option<&str>) -> ApiResult<Vec<String>> {
    match project.filter(|project| !project.is_empty()) {
        Some(named) => {
            let project = app.studio.projects.get(named).await?.id;
            if !who.opens.project_opened(&project) {
                return Err(Error::not_found(format!("there is no project `{named}`")).into());
            }
            Ok(vec![project])
        }
        None => {
            let listed = app.studio.projects.list().await?;
            Ok(listed.into_iter().map(|project| project.id).filter(|id| who.opens(id)).collect())
        }
    }
}

async fn read(State(app): State<App>, Auth(who): Auth, Query(asked): Query<Which>) -> ApiResult<Json<Value>> {
    // Whoever stops, starts or turns it down reads how it stands, though its key holds nothing more.
    if !(who.can(stopping::STOP) || who.can(stopping::START) || who.can(quieting::QUIET)) {
        who.require("projects:read")?;
    }
    let named = asked.project.is_some();
    let mut each = Vec::new();
    for project in which(&app, &who, asked.project.as_deref()).await? {
        each.push(stopping::standing(&app.engine, &project).await);
    }
    Ok(Json(match named {
        true => each.pop().unwrap_or(Value::Null),
        false => json!({ "projects": each }),
    }))
}

/// `{ "to": "stopped", "how": "terminate" | "safe", "for": "1h", "wait": true, "project": "shop" }`; `{ "to": "quiet",
/// "for": "10m" }`, asked again while an application is in use; or `{ "to": "on" }`, which starts a stopped project
/// and has a quiet one back on. With no `project`, every project whoever asks opens.
async fn press(State(app): State<App>, Auth(who): Auth, Json(body): Json<Value>) -> ApiResult<Json<Value>> {
    let to = match text(&body, "to") {
        Some(to @ ("stopped" | "quiet" | "on")) => to,
        _ => {
            return Err(Error::invalid(
                "say `to`: `stopped` to stop the work, `quiet` to turn it down while an application is in use, or \
                 `on` to have it go on as it was",
            )
            .into());
        }
    };
    let how = stopping::how(text(&body, "how"))?;
    let projects = which(&app, &who, text(&body, "project")).await?;
    // Through a key, the person whose it is.
    let called = match &who.key {
        Some(_) => app.studio.identity.account(&who.id).await?.name,
        None => who.name.clone(),
    };
    let by = By::of(&who, &called);
    let wait = body["wait"] == true;
    let lasts = text(&body, "for");
    let press = async |project: &str| match to {
        "stopped" => stopping::stop(&app.engine, project, (&who, &by), (lasts, how), wait).await,
        "quiet" => quieting::quiet(&app.engine, project, (&who, &by), lasts, true).await,
        // On: a stopped project is started; one only turned down is back on.
        _ => match app.engine.hold_of(project).is_none() && app.engine.quiet_of(project).is_some() {
            true => quieting::quiet(&app.engine, project, (&who, &by), None, false).await,
            false => stopping::start(&app.engine, project, (&who, &by)).await,
        },
    };
    if text(&body, "project").is_some() {
        let project = projects.first().map(String::as_str).unwrap_or_default();
        return Ok(Json(press(project).await?));
    }
    let scope = match to {
        "stopped" => stopping::STOP,
        "quiet" => quieting::QUIET,
        _ => stopping::START,
    };
    who.require(scope)?;
    // Every project: those that cannot be stopped by themselves are said, and the rest done. Asked first where any of
    // them has something at work and no choice was said.
    let (each, not) = stopping::every(&app.engine, &who, projects).await;
    if to == "stopped" && how.is_none() {
        let mut asked = Vec::new();
        for project in &each {
            if app.engine.hold_of(project).is_none()
                && let Some(said) = stopping::asked(project, &app.engine.at_work(project).await)
            {
                asked.push(said);
            }
        }
        if !asked.is_empty() {
            return Err(Error::conflict(asked.join("\n")).into());
        }
    }
    let mut done = Vec::new();
    for project in &each {
        // Every project on: each as it stands, those that go on already left as they are.
        let stands = app.engine.hold_of(project).is_some() || app.engine.quiet_of(project).is_some();
        if to == "on" && !stands {
            continue;
        }
        done.push(press(project).await?);
    }
    let not: Vec<Value> =
        not.into_iter().map(|(project, why)| json!({ "project": project, "why": why })).collect();
    Ok(Json(json!({ "projects": done, "not": not })))
}
