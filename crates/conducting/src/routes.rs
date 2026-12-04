//! What is read of the conductors (`GET /api/conductors`,
//! `/api/conductors/{project}`, `mw conductor`): each conductor and how
//! much it looks after; one conductor, what it looks after, and what of
//! its project nothing live looks after. The routes are thin, and ask here.

use behaviours::conducts::NAME;
use conductor::{Engine, InstanceFilter, InstanceInfo};
use kernel::{Error, Result};
use serde_json::{Value, json};

use crate::answer::live;

/// How a place is written in a route: a project's id, or `@` for the
/// factory's, which no project's id can be.
pub fn place(project: &str) -> Option<&str> {
    (!kernel::place::is_factory(project)).then_some(project)
}

fn shown(one: &InstanceInfo) -> Value {
    json!({
        "id": one.id, "blueprint": one.behaviour, "key": one.key, "project": one.project,
        "status": one.status, "supervisor": one.supervisor, "created": one.created, "updated": one.updated,
    })
}

/// What `id` looks after now.
async fn looked_after(engine: &Engine, id: &str) -> Result<Vec<InstanceInfo>> {
    let filter = InstanceFilter {
        live_only: true,
        roots_only: true,
        supervisor: Some(id.to_string()),
        limit: 100_000,
        ..InstanceFilter::default()
    };
    engine.instances(filter).await
}

/// Each live conductor: its project (`@` for the factory's), its process,
/// who it acts as, and how many processes it looks after.
pub async fn conductors(engine: &Engine) -> Result<Value> {
    let mut all = live(engine).await?;
    // The factory's first, then each project's by its id.
    all.sort_by(|a, b| (a.project.is_some(), &a.project).cmp(&(b.project.is_some(), &b.project)));
    let mut listed = Vec::new();
    for one in all {
        let count = looked_after(engine, &one.id).await?.len();
        listed.push(json!({
            "project": one.project.clone().unwrap_or_else(|| kernel::place::FACTORY.to_string()),
            "process": one.id, "actor": one.principal.actor(), "looks_after": count,
        }));
    }
    Ok(json!({ "conductors": listed }))
}

/// The conductor of `project` (`@` for the factory's): its process, what
/// it looks after, and what of its project nothing live looks after.
pub async fn conductor(engine: &Engine, project: &str) -> Result<Value> {
    let place = place(project);
    let found = live(engine).await?.into_iter().find(|one| one.project.as_deref() == place);
    let id = found.as_ref().map(|one| one.id.clone());
    let looks_after = match &id {
        Some(id) => looked_after(engine, id).await?.iter().map(shown).collect(),
        None => Vec::new(),
    };
    let mut unlooked = Vec::new();
    for one in engine.to_adopt(place).await? {
        if Some(&one.id) != id.as_ref() && crate::answer::named(&one.behaviour) != NAME {
            unlooked.push(shown(&one));
        }
    }
    if found.is_none() && place.is_some() && unlooked.is_empty() && looks_after.is_empty() {
        return Err(Error::not_found(format!(
            "`{project}` has no conductor, and nothing of it runs: is it a project? `mw conductor` lists each"
        )));
    }
    Ok(json!({
        "project": project,
        "process": found.as_ref().map(shown),
        "actor": found.as_ref().map(|one| one.principal.actor()),
        "looks_after": looks_after,
        "unlooked": unlooked,
    }))
}
