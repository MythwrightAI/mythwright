//! What a search finds by what it is called (`search::Named`): the
//! projects, channels, people, agents, blueprints applied and runs, listed
//! as its asker may read them. What the index reads of tables is
//! [`crate::indexed`]. It came out of `api` (`api::searched`) when that
//! crate was at its ceiling: it asks nothing of the routes, only the
//! studio, the runner and the agents it is handed.

use std::collections::HashMap;

use agents::Agents;
use kernel::{Principal, Result};
use runner::Engine;
use runs::called::RunCalled;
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
    // Each kind is read at once beside the others (a keystroke waits for
    // the slowest, not for them all one after the other: card 1344), and
    // they are put together in this order.
    let projects = async {
        let mut named = Vec::new();
        if !(asks("project") && who.can("projects:read")) {
            return Ok(named);
        }
        for one in app.studio.projects.list().await? {
            if who.opens(&one.id) && within(Some(&one.id)) {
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
        Result::<Vec<Named>>::Ok(named)
    };
    let channels = async {
        let mut named = Vec::new();
        if !(asks("channel") && who.can("channels:read")) {
            return Ok(named);
        }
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
        Result::<Vec<Named>>::Ok(named)
    };
    let people = async {
        let mut named = Vec::new();
        if !(asks("person") && who.can("channels:read") && project.is_none()) {
            return Ok(named);
        }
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
        Result::<Vec<Named>>::Ok(named)
    };
    let agents = async {
        let mut named = Vec::new();
        if !(asks("agent") && who.can("agents:read") && project.is_none()) {
            return Ok(named);
        }
        for slot in app.agents.slots().await? {
            if !slot.shown_to(who) {
                continue;
            }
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
        Result::<Vec<Named>>::Ok(named)
    };
    let runs = async {
        match asks("run") && who.can("blueprints:read") {
            true => runs(app, who, project, text).await,
            false => Ok(Vec::new()),
        }
    };
    let (projects, channels, people, agents, runs) =
        tokio::try_join!(projects, channels, people, agents, runs)?;
    Ok([projects, channels, people, agents, runs].concat())
}

/// What somebody is mentioned as: their name in small letters, joined by dashes.
fn handle(name: &str) -> String {
    let small = name.to_lowercase();
    let words = small.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').filter(|word| !word.is_empty());
    format!("@{}", words.collect::<Vec<_>>().join("-"))
}

/// Behaviours applied (each by its behaviour and the name it was applied
/// under), and runs: by their id, among the most recent and the one it
/// whole names. Only what each is called is read of them (card 1344).
async fn runs(app: Reading<'_>, who: &Principal, project: Option<&str>, text: &str) -> Result<Vec<Named>> {
    let mut named = Vec::new();
    let mut called: HashMap<String, String> = HashMap::new();
    for one in app.engine.called(project.map(str::to_string), 500, who).await? {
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
    // A run is called by its id alone, which is one word that begins
    // `run_`: where a word typed begins no such word, no run answers, and
    // none is read.
    if !kernel::sought::words(text).iter().all(|word| begins_a_run(word)) {
        return Ok(named);
    }
    let mut runs = app.engine.runs_called(project.map(str::to_string), 200, who).await?;
    // One named whole, by its id, which may be older than those.
    let whole = text.trim();
    let an_id = whole
        .strip_prefix("run_")
        .is_some_and(|rest| rest.len() == 16 && rest.chars().all(char::is_alphanumeric));
    if an_id && !runs.iter().any(|run| run.id == whole) {
        let older = app.engine.run_for(whole, who).await.ok();
        if let Some(project) = project
            && let Some(run) = &older
            && app.engine.process_for(&run.instance, who).await?.project.as_deref() != Some(project)
        {
            return Ok(named);
        }
        runs.extend(older.map(|run| RunCalled { id: run.id, instance: run.instance, started: run.started }));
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

/// Whether `word`, as typed and read in small letters, may begin a run's
/// id (`run_` and what follows it), as finding by name asks
/// (`kernel::sought::answers`).
fn begins_a_run(word: &str) -> bool {
    "run_".starts_with(word) || word.starts_with("run_")
}
