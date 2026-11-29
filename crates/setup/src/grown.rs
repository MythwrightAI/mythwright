//! A project's fleet and board tables brought up to what they now
//! declare, as the daemon starts.
//!
//! A project keeps its fleet's tables (`agents`, `stages`, `segments`,
//! `actions`) and its board with the fields they were made with. Fields
//! the behaviours that ship have declared since, such as how a stage
//! merges (`merges`, `size`, `gates`, …), are not there in a project an
//! earlier version made, and a row or a settings file naming one would be
//! refused. (A card's own review policy, `seats`, `needed`, …, is read
//! with the board all the same, being the card model's, but without what
//! the board says of each beside its kind.) So each start gives each such
//! table the fields its row lacks
//! (`Collections::grow`), changing nothing it has, and says so once
//! where the project reports. Which tables are whose is the behaviours'
//! (`behaviours::tables::declared`): a table is grown only where the
//! instance that declared it runs the behaviour that ships under that
//! name.

use conductor::{Engine, InstanceFilter};
use deciding::setups::FLEET_SHIPS;
use journal::Journal;
use serde_json::{Value, json};
use studio::{Place, Studio};

/// What has been said of a table that could not be grown, by project
/// and table, in the factory's small durable state: said once.
pub const REFUSED: &str = "collection.grown.refused";

/// Gives every project's fleet and board tables the fields they lack,
/// and says what each was given where the project reports. Asked as the
/// daemon starts, once what was running has been taken up, so that each
/// table's instance runs the behaviour it is carried to.
pub async fn take_up(engine: &Engine, studio: &Studio, journal: &Journal) {
    let Ok(projects) = studio.projects.list().await else { return };
    let declared = behaviours::tables::declared();
    for project in projects {
        let id = project.id.as_str();
        for (behaviour, name, fields) in &declared {
            let Ok(Some(table)) = studio.collections.find(id, name).await else { continue };
            let Some(owner) = table.owner.as_deref() else { continue };
            let Ok(instance) = engine.instance(owner).await else { continue };
            if instance.behaviour.split('@').next() != Some(behaviour) {
                continue;
            }
            if let Err(why) = studio.collections.grow(id, name, fields, behaviour).await {
                refused(engine, studio, journal, id, name, &why.to_string()).await;
            }
        }
        // What is owed is said even where this start grew nothing: a
        // start stopped after the write and before the saying owes it.
        say_owed(engine, studio, id).await;
    }
}

/// Says each table of `project` that was grown and not yet said, and
/// takes it from what is owed.
async fn say_owed(engine: &Engine, studio: &Studio, project: &str) {
    let kept = studio.collections.journal_of(project);
    let Ok(owed) = kept.kv_list(studio::grown::OWED).await else { return };
    let prefix = format!("{project}/");
    for (key, said) in owed.into_iter().filter(|(key, _)| key.starts_with(&prefix)) {
        let name = said["name"].as_str().unwrap_or_default();
        let fields: Vec<String> = said["fields"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|one| format!("`{one}`"))
            .collect();
        let body = format!(
            "`{project}`'s `{name}` was made by an earlier version, and was given what its behaviour now declares \
             of it: {}, with nothing in them. Every row, value and view, and every column somebody added, is as \
             it was.",
            listed(&fields)
        );
        post(engine, studio, project, &body).await;
        let _ = kept.kv_set(studio::grown::OWED, &key, &Value::Null).await;
    }
}

/// Says once that `project`'s `name` could not be given what it lacks,
/// and why.
async fn refused(engine: &Engine, studio: &Studio, journal: &Journal, project: &str, name: &str, why: &str) {
    let key = studio::grown::owed_key(project, name);
    if journal.kv_get(REFUSED, &key).await.ok().flatten().is_some() {
        return;
    }
    let body = format!(
        "`{project}`'s `{name}` was made by an earlier version and lacks fields it now declares, and could not \
         be given them: {why}. Until it is, a row or a settings file naming one of them is refused; once that \
         is put right, `{cli} apply std/fleet --project {project} --force` declares the fleet's tables again.",
        cli = brand::CLI
    );
    if journal.kv_set(REFUSED, &key, &json!({ "why": why })).await.is_ok() {
        post(engine, studio, project, &body).await;
    }
}

/// Said where the project's fleet reports, by leave of whoever applied it.
async fn post(engine: &Engine, studio: &Studio, project: &str, body: &str) {
    let live = InstanceFilter {
        live_only: true,
        project: Some(project.to_string()),
        behaviour: Some(FLEET_SHIPS.to_string()),
        limit: 1,
        ..InstanceFilter::default()
    };
    let Some(fleet) = engine.instances(live).await.ok().and_then(|found| found.into_iter().next()) else {
        return;
    };
    let channel = fleet.params.get("channel").and_then(|one| one.as_str()).filter(|one| !one.is_empty());
    let channel = channel.unwrap_or(project).trim_start_matches('#').to_string();
    if let Ok(reader) = studio.channels.may_find(&channel, &fleet.principal).await {
        let _ = studio.channels.post_speaker(&reader, &channel, body, Place::default()).await;
    }
}

/// `a`, `a and b`, `a, b and c`.
fn listed(all: &[String]) -> String {
    match all {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
