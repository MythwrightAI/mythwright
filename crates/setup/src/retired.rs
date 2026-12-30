//! A project's own texts that are no longer run, said once.
//!
//! What a project does is its rows and its settings, and behaviours stand
//! where the texts did: this program runs no text. A project's own fleet
//! text, which only started the fleet that ships, is said only where
//! somebody changed it from what the factory wrote; any other text of the
//! project's own under a name a behaviour has is said, since what it says
//! is no longer done, whatever it says. Each is said once, in a sentence
//! where the project reports (its channel) and as an event; the file is
//! left where it is, for them to read.

use deciding::setups::{FLEET, FLEET_SHIPS};
use journal::Journal;
use kernel::Source;
use runner::{Engine, ProcessFilter, ProcessInfo};
use serde_json::json;
use studio::{Place, Studio};

/// What has been said of, by project and name, in the factory's small
/// durable state: said once.
pub const NAMESPACE: &str = "project.texts.retired";

/// Says, once for each, which of each project's own texts somebody
/// changed are no longer run. Asked as the daemon starts, once what was
/// running has been taken up.
pub async fn take_up(engine: &Engine, studio: &Studio, journal: &Journal) {
    let Ok(projects) = studio.projects.list().await else { return };
    for project in projects {
        let id = project.id.as_str();
        let mut changed = Vec::new();
        for (name, file) in own_texts(&studio.projects.place_of(id)) {
            let said = match name == FLEET {
                true => !studio.projects.fleet_as_written(id).await.unwrap_or(true),
                false => engine.behaviour_meta(&name).is_some(),
            };
            if said {
                changed.push((name, file));
            }
        }
        for (name, file) in changed {
            say(engine, studio, journal, id, &name, &file).await;
        }
    }
}

/// Each text kept in a project's own place (`place`), by the name it was
/// applied under and the file it is, as a path of the project's.
fn own_texts(place: &std::path::Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut folders = vec![place.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let Ok(within) = path.strip_prefix(place) else { continue };
            let within = within.to_string_lossy().replace('\\', "/");
            if let Some(name) = brand::text_stem(&within) {
                found.push((name.to_string(), format!("{}/{within}", projects::own::PLACE)));
            }
        }
    }
    found.sort();
    found
}

async fn say(engine: &Engine, studio: &Studio, journal: &Journal, project: &str, name: &str, file: &str) {
    let key = format!("{project}/{name}");
    if journal.kv_get(NAMESPACE, &key).await.ok().flatten().is_some() {
        return;
    }
    let body = match name == FLEET {
        true => format!(
            "`{project}`'s own `{file}` was changed by hand, and is no longer run: the project's fleet is the \
             one that ships, set by its rows (`agents`, `stages`, `segments`) and its settings \
             (`{cli} apply std/fleet --project {project}`). The file is left where it is.",
            cli = brand::CLI
        ),
        false => format!(
            "`{project}`'s own `{file}` is a text of the language that was removed, and is no longer run: `{name}` is the blueprint \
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
    // Said where the project's fleet reports.
    let live = ProcessFilter {
        live_only: true,
        project: Some(project.to_string()),
        behaviour: Some(FLEET_SHIPS.to_string()),
        limit: 1,
        ..ProcessFilter::default()
    };
    let fleet = engine.processes(live).await.ok().and_then(|found| found.into_iter().next());
    if let (Ok(_), Some(fleet)) = (wrote, fleet) {
        reported(engine, studio, project, &fleet, &body).await;
    }
}

/// Says `body` where `fleet` of `project` reports, by leave of whoever applied it, as they are now. Whether it was
/// said: not where they do not find that channel, or it takes no message.
pub(crate) async fn reported(
    engine: &Engine,
    studio: &Studio,
    project: &str,
    fleet: &ProcessInfo,
    body: &str,
) -> bool {
    let channel = fleet.params.get("channel").and_then(|one| one.as_str()).filter(|one| !one.is_empty());
    let channel = channel.unwrap_or(project).trim_start_matches('#').to_string();
    let Ok(reader) = studio.channels.may_find(&channel, &engine.holder_now(fleet)).await else {
        return false;
    };
    let place = Place { about: Some(project), ..Place::default() };
    studio.channels.post_speaker(&reader, &channel, body, place).await.is_ok()
}
