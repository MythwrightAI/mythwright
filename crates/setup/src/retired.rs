//! A project's own texts that are no longer run, said once.
//!
//! What a project does is its rows and its settings, and behaviours that
//! ship stand where the texts did. A project's own text of a name a
//! behaviour has is passed over for the behaviour (`conductor`'s
//! `source_named`), and its own fleet text, which only started the fleet
//! that ships, is no longer applied (`Library::retired`). Where such a
//! file is the text the factory wrote or shipped, word for word, nothing
//! of the project changes and nothing is said. Where somebody changed it,
//! what they changed is no longer done, and that is said once, in a
//! sentence where the project reports (its channel) and as an event; the
//! file is left where it is, for them to read.

use conductor::{Engine, InstanceFilter};
use deciding::setups::{FLEET, FLEET_SHIPS};
use journal::Journal;
use kernel::Source;
use serde_json::json;
use studio::{Place, Studio};
use texts::library::Library;

/// What has been said of, by project and name, in the factory's small
/// durable state: said once.
pub const NAMESPACE: &str = "project.texts.retired";

/// Says, once for each, which of each project's own texts somebody
/// changed are no longer run. Asked as the daemon starts, once what was
/// running has been taken up.
pub async fn take_up(engine: &Engine, studio: &Studio, journal: &Journal) {
    let Ok(projects) = studio.projects.list().await else { return };
    let library = engine.library();
    for project in projects {
        let id = project.id.as_str();
        let mut changed = Vec::new();
        if library.retired(FLEET, Some(id)) && !studio.projects.fleet_as_written(id).await.unwrap_or(true) {
            changed.push(FLEET.to_string());
        }
        for (name, text) in library.own(Some(id)) {
            if engine.behaviour_meta(&name).is_none() {
                continue;
            }
            let ships = texts::library::standard().load(&name, None);
            if ships.is_none_or(|ships| !blueprint::means_the_same(&text, &ships)) {
                changed.push(name);
            }
        }
        for name in changed {
            say(engine, studio, journal, id, &name).await;
        }
    }
}

async fn say(engine: &Engine, studio: &Studio, journal: &Journal, project: &str, name: &str) {
    let key = format!("{project}/{name}");
    if journal.kv_get(NAMESPACE, &key).await.ok().flatten().is_some() {
        return;
    }
    let file = engine.library().called(name, Some(project)).unwrap_or_else(|| brand::blueprint_file(name));
    let body = match name == FLEET {
        true => format!(
            "`{project}`'s own `{file}` was changed by hand, and is no longer run: the project's fleet is the \
             one that ships, set by its rows (`agents`, `stages`, `segments`) and its settings \
             (`{cli} apply std/fleet --project {project}`). The file is left where it is.",
            cli = brand::CLI
        ),
        false => format!(
            "`{project}`'s own `{file}` was changed by hand, and is no longer run: `{name}` is the behaviour \
             that ships in its place. The file is left where it is."
        ),
    };
    let (said, at) =
        (json!({ "project": project, "blueprint": name, "file": file, "says": body }), key.clone());
    let wrote = journal
        .write(move |writing| {
            writing.keep(NAMESPACE, &at, &json!({ "said": true }))?;
            writing.say("project.text_retired", Source::default(), said)?;
            Ok(())
        })
        .await;
    // Said where the project's fleet reports, by leave of whoever applied it.
    let live = InstanceFilter {
        live_only: true,
        project: Some(project.to_string()),
        blueprint: Some(FLEET_SHIPS.to_string()),
        limit: 1,
        ..InstanceFilter::default()
    };
    let fleet = engine.instances(live).await.ok().and_then(|found| found.into_iter().next());
    if let (Ok(_), Some(fleet)) = (wrote, fleet) {
        let channel = fleet.params.get("channel").and_then(|one| one.as_str()).filter(|one| !one.is_empty());
        let channel = channel.unwrap_or(project).trim_start_matches('#').to_string();
        if let Ok(reader) = studio.channels.may_find(&channel, &fleet.principal).await {
            let _ = studio.channels.post_speaker(&reader, &channel, &body, Place::default()).await;
        }
    }
}
