//! What a search finds by what it is called (`search::Named`): the
//! projects, channels, people, agents, blueprints applied and runs, listed
//! as its asker may read them. What the index reads of tables is
//! [`crate::indexed`]. It came out of `api` (`api::searched`) when that
//! crate was at its ceiling: it asks nothing of the routes, only the
//! studio, the runner and the agents it is handed.

use std::collections::HashMap;

use agents::Agents;
use conductor::Engine;
use kernel::{Principal, Result};
use serde_json::json;
use studio::Studio;
use studio::search::Named;

/// What a search by name reads: the studio's projects, channels and
/// people, the runner's instances and runs, and the agents.
#[derive(Clone, Copy)]
pub struct Reading<'a> {
    pub studio: &'a Studio,
    pub engine: &'a Engine,
    pub agents: &'a Agents,
}

/// Everything found by what it is called that `who` may read: the
/// projects (`projects:read`), the channels they may read, the people
/// (`channels:read`, as `/people` is read), the agents (`agents:read`),
/// and the blueprints applied and the runs (`blueprints:read`).
/// Narrowed to some kinds and projects where asked.
pub async fn named(
    app: Reading<'_>,
    who: &Principal,
    kinds: &[String],
    projects: &[String],
    text: &str,
) -> Result<Vec<Named>> {
    let asks = |one: &str| kinds.is_empty() || kinds.iter().any(|kind| kind == one);
    let within =
        |of: Option<&str>| projects.is_empty() || of.is_some_and(|of| projects.iter().any(|one| one == of));
    let project = projects.first().map(String::as_str);
    let mut named = Vec::new();
    if asks("project") && who.can("projects:read") {
        for one in app.studio.projects.list().await? {
            if within(Some(&one.id)) {
                let link = json!({ "id": one.id });
                named.push(Named {
                    reference: format!("project:{}", one.id),
                    kind: "project",
                    project: Some(one.id.clone()),
                    title: one.name,
                    also: vec![one.id],
                    place: None,
                    link,
                });
            }
        }
    }
    if asks("channel") && who.can("channels:read") {
        for one in app.studio.channels.readable(who).await? {
            if one.conversation || !within(one.project.as_deref()) {
                continue;
            }
            // One kept to its members is called by its title; its name is its id.
            let title = one.title.unwrap_or_else(|| format!("#{}", one.name));
            let link = json!({ "channel": one.id });
            named.push(Named {
                reference: format!("channel:{}", one.id),
                kind: "channel",
                project: one.project,
                title,
                also: vec![],
                place: None,
                link,
            });
        }
    }
    if asks("person") && who.can("channels:read") && project.is_none() {
        for one in app.studio.identity.accounts().await? {
            let actor = one.principal().actor();
            let link = json!({ "actor": actor, "name": one.name });
            named.push(Named {
                reference: actor,
                kind: "person",
                project: None,
                title: one.name.clone(),
                also: vec![handle(&one.name)],
                place: None,
                link,
            });
        }
    }
    if asks("agent") && who.can("agents:read") && project.is_none() {
        for slot in app.agents.slots().await? {
            let actor = format!("agent:{}", slot.name);
            let link = json!({ "actor": actor, "name": slot.name });
            named.push(Named {
                reference: actor,
                kind: "agent",
                project: None,
                title: slot.name.clone(),
                also: vec![format!("@{}", slot.name)],
                place: None,
                link,
            });
        }
    }
    if asks("run") && who.can("blueprints:read") {
        named.extend(runs(app, project, text).await?);
    }
    Ok(named)
}

/// What somebody is mentioned as: their name in small letters, joined by dashes.
fn handle(name: &str) -> String {
    let small = name.to_lowercase();
    let words = small.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').filter(|word| !word.is_empty());
    format!("@{}", words.collect::<Vec<_>>().join("-"))
}

/// Behaviours applied (each by its behaviour and the name it was applied
/// under), and runs: by their id, among the most recent and the one it
/// whole names.
async fn runs(app: Reading<'_>, project: Option<&str>, text: &str) -> Result<Vec<Named>> {
    let mut named = Vec::new();
    let mut called: HashMap<String, String> = HashMap::new();
    let filter = conductor::InstanceFilter {
        roots_only: true,
        project: project.map(str::to_string),
        limit: 500,
        ..Default::default()
    };
    for one in app.engine.instances(filter).await? {
        // A behaviour's instance is named with its version, which says
        // nothing to whoever searches: it is found by its name.
        let name = kernel::text::unversioned(&one.behaviour);
        let title = match one.key.is_empty() || one.key == one.behaviour || one.key == name {
            true => name.to_string(),
            false => format!("{name} · {}", one.key),
        };
        let link = json!({ "instance": one.id });
        called.insert(one.id.clone(), title.clone());
        named.push(Named {
            reference: format!("instance:{}", one.id),
            kind: "run",
            project: one.project,
            title,
            also: vec![one.id],
            place: Some("Applied".to_string()),
            link,
        });
    }
    let mut runs = app.engine.recent_runs(200, project.map(str::to_string)).await?;
    // One named whole, by its id, which may be older than those.
    let whole = text.trim();
    let an_id = whole
        .strip_prefix("run_")
        .is_some_and(|rest| rest.len() == 16 && rest.chars().all(char::is_alphanumeric));
    if an_id && !runs.iter().any(|run| run.id == whole) {
        runs.extend(app.engine.run(whole).await.ok());
    }
    for run in runs {
        let link = json!({ "run": run.id });
        let of = called.get(&run.instance).unwrap_or(&run.instance);
        let place = Some(format!("Run of {of}"));
        named.push(Named {
            reference: format!("run:{}", run.id),
            kind: "run",
            project: None,
            title: run.id.clone(),
            also: vec![],
            place,
            link,
        });
    }
    Ok(named)
}
