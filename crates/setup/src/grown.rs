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
//! where the project reports. A list of words a table keeps that is now
//! declared to name records (a card's `after` and `fixes`) is made to
//! name them in the same write, where every word is an id; where one is
//! not, that too is said once. Which tables are whose is the behaviours'
//! (`behaviours::tables::declared`): a table is grown only where the
//! instance that declared it runs the behaviour that ships under that
//! name. A table a pipeline made, or one made from the side panel, is
//! given the rules of its history such a table now keeps
//! (`typed::through::HISTORY`), the same way.

use deciding::setups::FLEET_SHIPS;
use journal::Journal;
use runner::{Engine, ProcessFilter};
use serde_json::{Value, json};
use studio::{Place, Studio};

/// What has been said of a table that could not be grown, by project
/// and table, in the factory's small durable state: said once.
pub const REFUSED: &str = "collection.grown.refused";

/// What has been said of a list of words left a list where it is now
/// declared to name records, by project, table and field
/// (`<project>/<table>/<field>`): said once.
pub const LEFT: &str = "collection.grown.left";

/// Gives every project's fleet and board tables the fields they lack,
/// and says what each was given where the project reports. Asked as the
/// daemon starts, once what was running has been taken up, so that each
/// table's instance runs the behaviour it is carried to.
pub async fn take_up(engine: &Engine, studio: &Studio, journal: &Journal) {
    let Ok(projects) = studio.projects.list().await else { return };
    let declared = behaviours::tables::declared();
    for project in projects {
        let id = project.id.as_str();
        for behaviours::tables::Declared { behaviour, name, fields, history } in &declared {
            let Ok(Some(table)) = studio.collections.find(id, name).await else { continue };
            let Some(owner) = table.owner.as_deref() else { continue };
            let Ok(instance) = engine.process(owner).await else { continue };
            if instance.behaviour.split('@').next() != Some(behaviour) {
                continue;
            }
            match studio.collections.grow(id, name, (fields, history), behaviour).await {
                Ok(grown) => {
                    for (field, why) in &grown.kept {
                        left(engine, studio, journal, id, name, field, why).await;
                    }
                }
                Err(why) => refused(engine, studio, journal, id, name, &why.to_string()).await,
            }
        }
        kept_talked(engine, studio, journal, id).await;
        // What is owed is said even where this start grew nothing: a
        // start stopped after the write and before the saying owes it.
        say_owed(engine, studio, id).await;
    }
}

/// Gives each table of `project` a pipeline made, or made from the side
/// panel (`typed::through::KEEPING`), the rules of its history it lacks:
/// one made before kept nothing of what people do on a row (one from the
/// side panel kept no history at all), and refused something said on
/// one. Only a table with no rule for `record.commented`, whose declaring
/// instance runs such a behaviour, is asked; nothing it has, and no row,
/// is changed.
async fn kept_talked(engine: &Engine, studio: &Studio, journal: &Journal, project: &str) {
    let Ok(tables) = studio.collections.list(Some(project)).await else { return };
    let history = typed::through::history();
    for table in tables {
        let said = kernel::worded::rule_for(&table.history, "record.commented").is_some();
        let Some(owner) = table.owner.as_deref().filter(|_| !said) else {
            continue;
        };
        let Ok(instance) = engine.process(owner).await else { continue };
        let Some(behaviour) =
            instance.behaviour.split('@').next().filter(|one| typed::through::KEEPING.contains(one))
        else {
            continue;
        };
        // No field: only the rules of its history it lacks.
        let grown = studio.collections.grow(project, &table.name, (&Value::Null, &history), behaviour);
        if let Err(why) = grown.await {
            refused(engine, studio, journal, project, &table.name, &why.to_string()).await;
        }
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
        let named = |key: &str| -> Vec<String> {
            said[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|one| format!("`{one}`"))
                .collect()
        };
        let (fields, retyped, worded) = (named("fields"), named("retyped"), named("worded"));
        let given = match fields.is_empty() {
            true => String::new(),
            false => format!(
                ", and was given what its blueprint now declares of it: {}, with nothing in them",
                listed(&fields)
            ),
        };
        let retyped = match retyped.as_slice() {
            [] => String::new(),
            [one] => format!(
                "{}{one}, once words, now names the records whose ids it holds, as its blueprint declares",
                if given.is_empty() { ": " } else { "; and " }
            ),
            _ => format!(
                "{}{}, once words, now name the records whose ids they hold, as its blueprint declares",
                if given.is_empty() { ": " } else { "; and " },
                listed(&retyped)
            ),
        };
        let worded = match worded.is_empty() {
            true => String::new(),
            false => format!(
                "{}the words its blueprint now says some of what happens to a row in, for its history from now \
                 on: {}",
                if given.is_empty() && retyped.is_empty() {
                    ", and was given "
                } else {
                    "; and it was given "
                },
                listed(&worded)
            ),
        };
        // A relation now named back: the field given for it is filled, not empty.
        let paired = match named("paired").as_slice() {
            [] => String::new(),
            said => format!(
                "; and {} {} now named back, each row naming back the rows that name it",
                listed(said),
                if said.len() == 1 { "is" } else { "are" }
            ),
        };
        let given = match paired.is_empty() {
            true => given,
            false => given.replace(", with nothing in them", ""),
        };
        let body = format!(
            "`{project}`'s `{name}` was made by an earlier version{given}{retyped}{worded}{paired}. Every row, value and \
             view, every column somebody added and the words of its history somebody wrote, are as they were."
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

/// Says once that `project`'s `name` keeps `field` a list of words where
/// it is now declared to name records, and why.
async fn left(
    engine: &Engine,
    studio: &Studio,
    journal: &Journal,
    project: &str,
    name: &str,
    field: &str,
    why: &str,
) {
    let key = format!("{}/{field}", studio::grown::owed_key(project, name));
    if journal.kv_get(LEFT, &key).await.ok().flatten().is_some() {
        return;
    }
    let body = format!(
        "`{project}`'s `{name}` was made by an earlier version, when its `{field}` held words, and its \
         blueprint now declares that it names records. It is left words for now, since {why}. Give those the \
         ids of what they name, or empty them, and it is made to name them the next time the daemon starts."
    );
    if journal.kv_set(LEFT, &key, &json!({ "why": why })).await.is_ok() {
        post(engine, studio, project, &body).await;
    }
}

/// Said where the project's fleet reports, by leave of whoever applied it,
/// as they are now: what was recorded of them can lack a project they open.
pub(crate) async fn post(engine: &Engine, studio: &Studio, project: &str, body: &str) {
    let live = ProcessFilter {
        live_only: true,
        project: Some(project.to_string()),
        behaviour: Some(FLEET_SHIPS.to_string()),
        limit: 1,
        ..ProcessFilter::default()
    };
    let Some(fleet) = engine.processes(live).await.ok().and_then(|found| found.into_iter().next()) else {
        return;
    };
    let channel = fleet.params.get("channel").and_then(|one| one.as_str()).filter(|one| !one.is_empty());
    let channel = channel.unwrap_or(project).trim_start_matches('#').to_string();
    if let Ok(reader) = studio.channels.may_find(&channel, &engine.holder_now(&fleet)).await {
        let place = Place { about: Some(project), ..Place::default() };
        let _ = studio.channels.post_speaker(&reader, &channel, body, place).await;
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
