//! What is read of the conductors (`GET /api/conductors`,
//! `/api/conductors/{project}`, `mw conductor`): each conductor and how
//! much it looks after; one conductor, what it looks after, and what of
//! its project nothing live looks after. The routes are thin, and ask here.

use std::collections::HashSet;

use behaviours::conducts::NAME;
use kernel::{Error, Result};
use runner::{Engine, ProcessFilter, ProcessInfo};
use serde_json::{Value, json};

use crate::answer::live;

/// How a place is written in a route: a project's id, or `@` for the
/// factory's, which no project's id can be.
pub fn place(project: &str) -> Option<&str> {
    (!kernel::place::is_factory(project)).then_some(project)
}

fn shown(one: &ProcessInfo) -> Value {
    json!({
        "id": one.id, "blueprint": one.behaviour, "key": one.key, "project": one.project,
        "status": one.status, "supervisor": one.supervisor, "created": one.created, "updated": one.updated,
        "decided": one.decided, "error": one.error, "parent": one.parent,
    })
}

/// What `id` looks after now.
async fn looked_after(engine: &Engine, id: &str) -> Result<Vec<ProcessInfo>> {
    let filter = ProcessFilter {
        live_only: true,
        roots_only: true,
        supervisor: Some(id.to_string()),
        limit: 100_000,
        ..ProcessFilter::default()
    };
    engine.processes(filter).await
}

/// Each live conductor: its project (`@` for the factory's), its process,
/// who it acts as, and how many processes it looks after.
pub async fn conductors(engine: &Engine, who: &kernel::Principal) -> Result<Value> {
    let mut all = live(engine).await?;
    // The factory's first, then each project's by its id.
    all.sort_by(|a, b| (a.project.is_some(), &a.project).cmp(&(b.project.is_some(), &b.project)));
    let mut listed = Vec::new();
    for one in all {
        if one.project.as_deref().is_some_and(|p| !who.opens(p)) {
            continue;
        }
        let count = looked_after(engine, &one.id)
            .await?
            .iter()
            .filter(|child| child.project.as_deref().is_none_or(|p| who.opens(p)))
            .count();
        listed.push(json!({
            "project": one.project.clone().unwrap_or_else(|| kernel::place::FACTORY.to_string()),
            "process": one.id, "actor": one.principal.actor(), "looks_after": count,
        }));
    }
    Ok(json!({ "conductors": listed }))
}

/// The conductor of `project` (`@` for the factory's): its process, what
/// it looks after, what of its project nothing live looks after, and what
/// of it failed: what is not decided yet, what failed on its first run,
/// and what failed before it was looked after (nothing did, before
/// conductors first ran here), which is never decided.
pub async fn conductor(engine: &Engine, journal: &journal::Journal, project: &str) -> Result<Value> {
    let place = place(project);
    let found =
        crate::answer::live_of(engine, place).await?.into_iter().find(|one| one.project.as_deref() == place);
    let id = found.as_ref().map(|one| one.id.clone());
    // A process taken up between reads then appears in both lists instead
    // of neither. Keep only the later row, which names its supervisor.
    let mut unlooked = engine.to_adopt(place).await?;
    unlooked.retain(|one| Some(&one.id) != id.as_ref() && crate::answer::named(&one.behaviour) != NAME);
    let looks_after = match &id {
        Some(id) => looked_after(engine, id).await?,
        None => Vec::new(),
    };
    if !unlooked.is_empty() {
        let supervised: HashSet<_> = looks_after.iter().map(|one| &one.id).collect();
        unlooked.retain(|one| !supervised.contains(&one.id));
    }
    if found.is_none() && place.is_some() && unlooked.is_empty() && looks_after.is_empty() {
        return Err(Error::not_found(format!(
            "`{project}` has no conductor, and nothing of it runs: is it a project? `mw conductor` lists each"
        )));
    }
    let since = crate::take_up::since(journal).await;
    let mut undecided = Vec::new();
    if let Some(id) = &id {
        undecided.extend(engine.undecided_of(id).await?);
    }
    undecided.extend(engine.undecided_left(place).await?);
    undecided.retain(|one| one.project.as_deref() == place);
    undecided.dedup_by(|a, b| a.id == b.id);
    let filter = ProcessFilter {
        project: place.map(str::to_string),
        roots_only: true,
        limit: 500,
        ..ProcessFilter::default()
    };
    let mut first_run = Vec::new();
    let mut before = Vec::new();
    for one in engine.processes(filter).await? {
        if one.status != runner::InstanceStatus::Failed || one.project.as_deref() != place {
            continue;
        }
        if one.decided.as_deref() == Some("nothing") && !engine.ever_stood(&one.id).await? {
            first_run.push(shown(&one));
        }
        if one.supervisor.is_none() && one.decided.is_none() && since.is_none_or(|since| one.updated < since)
        {
            before.push(shown(&one));
        }
    }
    Ok(json!({
        "project": project,
        "undecided": undecided.iter().map(shown).collect::<Vec<_>>(),
        "failed_first": first_run,
        "failed_before": before,
        "process": found.as_ref().map(shown),
        "actor": found.as_ref().map(|one| one.principal.actor()),
        "looks_after": looks_after.iter().map(shown).collect::<Vec<_>>(),
        "unlooked": unlooked.iter().map(shown).collect::<Vec<_>>(),
    }))
}

/// Applies the conductor of `project` (`@` for the factory's) again now,
/// with its settings file as it stands: a project's as itself, looked
/// after by the live factory's conductor ([`crate::actions::ensure`]);
/// the factory's as a start applies it. What it came to.
pub async fn apply(engine: &Engine, conducting: &crate::Conducting, project: &str) -> Result<Value> {
    let applied = match place(project) {
        Some(project) => {
            conducting.projects.get(project).await?;
            let Some(factory) = conducting.answer.said(None) else {
                return Err(Error::conflict(
                    "the factory's conductor is not running, and a project's is looked after by it: start the \
                     daemon again, which applies it",
                ));
            };
            crate::actions::ensure(engine, conducting, project, &factory).await?
        }
        None => crate::take_up::factorys(engine, conducting).await?,
    };
    Ok(json!({ "project": project, "process": applied.instance, "created": applied.created }))
}
