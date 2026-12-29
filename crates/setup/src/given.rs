//! `project.set_up`: what `std/project` asks, which gives a project each
//! of its rows that is on, as whoever applied the text.
//!
//! What each row comes to is the block's (`deciding::setups::came`, with
//! its cases): there already, left out for the lack of what it needs, or
//! given. Given is applied here, as `usual` applied each before there was
//! a text for it: by the runner as somebody asking (`Engine::apply`),
//! applied by whoever applied `std/project` and handed what the row says
//! and what it is told of the project, under no environment, and waited
//! for. So what is given is something that person applied, at the top
//! and not under `std/project`, as they could have applied it by hand;
//! what they may not apply they do not get by setting a project up.
//!
//! It is the same done twice: what is alive in the project is there and
//! is not applied again, so a step taken up again after a stop finds
//! given what it had given.
//!
//! Applying is asked by name (decision 0033): whoever runs it may apply
//! some blueprint, and each row that is on is asked of them by the name of
//! what it applies (`run:<name>`, or `blueprints:run`) before anything is
//! given, so a project is not set up by halves for want of one of them.

use std::collections::BTreeMap;

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use deciding::setups::{self, Came, FLEET, FLEET_SHIPS, Reached, Row};
use kernel::{BoxFut, Fields, Principal};
use runner::{ActionCx, ActionError, ActionResult, Apply, Engine, ProcessFilter, Registry, RunStatus};
use serde_json::{Value, json};
use studio::Studio;
use studio::projects::Project;

/// Adds `project.set_up`, and what this crate says, to what a behaviour
/// can do here.
pub fn register(registry: &mut Registry, studio: Studio) {
    registry.emits(crate::events::events());
    crate::begun::register(registry, studio.clone());
    crate::started::register(registry, studio.clone());
    let spec = ActionSpec::new(
        "project.set_up",
        "Set the project up with each of these rows that is on: each a blueprint applied for it as whoever applied this, saying what each came to.",
    )
    .required(
        "rows",
        T::List,
        "what the project is set up with, a row for each thing, given in order: its `name`, the `blueprint` applied for it, whether it is `on`, what it `needs` and `why`, which params are `told` the project and what it is handed (`with`)",
    )
    .arg("later", T::Bool, "whether the project was there before: what it has then counts, and what is alive in it is not applied again")
    .applying()
    .output("given", "each row given, by its name: the instance that is it, and those it had already")
    .output("there", "the rows the project had already, by name")
    .output("left", "what was left out, a sentence for each")
    .idempotent();
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let studio = studio.clone();
        Box::pin(async move { set_up(&cx, &studio, &args).await })
    });
}

async fn set_up(cx: &ActionCx, studio: &Studio, args: &Fields) -> ActionResult {
    let project =
        cx.project().ok_or_else(|| ActionError::new("a project is set up by applying this for it"))?;
    let rows = setups::rows(args.get("rows").unwrap_or(&Value::Null)).map_err(ActionError::new)?;
    let later = args.get("later").and_then(Value::as_bool).unwrap_or(false);
    may_give(cx.principal(), &rows)?;
    let project = studio.projects.get(project).await?;
    let (rows, unfound) = may_begin(cx, &project.id, rows).await?;
    let given = give(
        cx.engine(),
        studio,
        &project,
        cx.principal(),
        &rows,
        later,
        cx.labels().get(Engine::SHIPPED_ONLY).map(String::as_str),
    )
    .await;
    Ok(leaving(given, unfound))
}

/// `rows`, with each off that the step asking may not have begun for
/// `project` (`Engine::may_begin_for`): each is applied as somebody would,
/// who may open what the step's own project does not find. Beside them, a
/// sentence for each of those, in the words a row is left out in whose
/// blueprint nobody has.
///
/// What needs such a row is given where the project has what the row
/// names already, which would tell that it has: a row whose blueprint is
/// not there for the step names none from here on ([`NOBODYS`]). One
/// everybody has, such as the board that ships, is there or not as ever.
pub(crate) async fn may_begin(
    cx: &ActionCx,
    project: &str,
    mut rows: Vec<Row>,
) -> kernel::Result<(Vec<Row>, Vec<String>)> {
    let (engine, nobody) = (cx.engine(), cx.principal().opening_alone(None));
    let mut unfound = Vec::new();
    for row in &mut rows {
        // Of one that is off only the name is asked: nothing is handed to it.
        let with = if row.on { row.with.clone() } else { Fields::new() };
        let named = (given_as(row), Some(project));
        let Err(why) = engine.may_begin_for(cx.process(), named, &with, cx.principal()).await else {
            continue;
        };
        if row.on {
            unfound.push(setups::failed(row, project, &why.message, brand::CLI));
        }
        row.on = false;
        if engine.source_named_by(given_as(row), None, &nobody).await.is_none() {
            row.behaviour = NOBODYS.to_string();
        }
    }
    Ok((rows, unfound))
}

/// What a row names whose blueprint is not there for whoever asks: no
/// blueprint can be called so.
const NOBODYS: &str = "@";

/// What a project was `given`, with `unfound` first among what was left out.
pub(crate) fn leaving(mut given: Value, mut unfound: Vec<String>) -> Value {
    if !unfound.is_empty()
        && let Some(given) = given.as_object_mut()
    {
        let left = given.remove("left").and_then(|left| serde_json::from_value::<Vec<String>>(left).ok());
        unfound.extend(left.unwrap_or_default());
        given.insert("left".into(), json!(unfound));
    }
    given
}

/// Gives `project` each of `rows` that is on, as `who`, and says what it
/// was given (by the name of each: its instance), what it had already
/// (`there`, only of a project that was there before: `later`) and what it
/// was not, a sentence for each (`left`).
pub async fn give(
    engine: &Engine,
    studio: &Studio,
    project: &Project,
    who: &Principal,
    rows: &[Row],
    later: bool,
    limit: Option<&str>,
) -> Value {
    let id = project.id.as_str();
    let on: Vec<&Row> = rows.iter().filter(|row| row.on).collect();
    // What the project had before, of what something here needs: a project
    // that was only just added has nothing but what it is given here.
    let mut had = Vec::new();
    if later {
        for need in on.iter().flat_map(|row| &row.needs) {
            if had.contains(need) {
                continue;
            }
            if let Some(row) = rows.iter().find(|row| &row.name == need)
                && has(engine, studio, id, row).await
            {
                had.push(need.clone());
            }
        }
    }
    let mut given = BTreeMap::<String, Value>::new();
    let (mut names, mut there, mut left) = (Vec::<String>::new(), Vec::<String>::new(), Vec::<String>::new());
    for row in on {
        let alive = match later {
            true => alive(engine, given_as(row), id).await,
            false => None,
        };
        let reached =
            Reached { project: id, given: &names, had: &had, alive: alive.as_deref(), rows, cli: brand::CLI };
        match setups::came(row, &reached) {
            Came::There(instance) => {
                given.insert(row.name.clone(), json!(instance));
                names.push(row.name.clone());
                there.push(row.name.clone());
            }
            Came::Left(why) => left.push(why),
            Came::Give => {
                let mut caller;
                let (who, limit) = if let Some(extra) = limit.and_then(|v| v.strip_prefix("setup:"))
                    && !engine.ships_for(given_as(row), Some(id))
                {
                    caller = who.clone();
                    caller.scopes.retain(|scope| !extra.split(',').any(|lent| lent == scope));
                    // Only a row the caller could run independently may leave the restriction.
                    if let Err(why) = caller.require_apply(given_as(row)) {
                        left.push(setups::failed(row, id, &why.message, brand::CLI));
                        continue;
                    }
                    (&caller, None)
                } else {
                    (who, limit)
                };
                let applied = match given_as(row) == FLEET_SHIPS {
                    true => fleet(engine, studio, project, who, row, limit).await,
                    false => apply(engine, row, id, who, limit).await.map(Ok),
                };
                match applied {
                    Ok(Ok(instance)) => {
                        given.insert(row.name.clone(), json!(instance));
                        names.push(row.name.clone());
                    }
                    Ok(Err(file)) => left.push(setups::theirs(id, &file, brand::CLI)),
                    Err(why) => left.push(setups::failed(row, id, &why, brand::CLI)),
                }
            }
        }
    }
    json!({ "given": given, "there": there, "left": left })
}

/// Refuses `who` giving a project `rows` unless they may apply what each that is on applies, by its name
/// (`run:<name>`) or any (`blueprints:run`): the refusal is the one applying it would say, said before anything
/// is given.
pub fn may_give(who: &Principal, rows: &[Row]) -> kernel::Result<()> {
    rows.iter().filter(|row| row.on).try_for_each(|row| {
        let name = given_as(row);
        who.require_apply(name)?;
        if kernel::text::unversioned(name) == FLEET_SHIPS {
            who.require("agents:write")?;
        }
        Ok(())
    })
}

/// Whether `project` has what `row` gives: its board where that is the
/// board, its environments where those, and otherwise something of its
/// behaviour running for it.
pub(crate) async fn has(engine: &Engine, studio: &Studio, project: &str, row: &Row) -> bool {
    match row.behaviour.as_str() {
        "std/board" => studio.board.columns(project).await.is_ok(),
        // What makes them ready holds nothing and is over once they are made: the project has them.
        "std/environments" => {
            engine.environments_of(project).await.is_ok_and(|environments| !environments.is_empty())
        }
        _ => alive(engine, given_as(row), project).await.is_some(),
    }
}

/// What gives a project what `row` gives: what it names, but that a row
/// of the project's own fleet text (a setup kept from before that text
/// was no longer written) is the fleet that ships, applied for it.
pub(crate) fn given_as(row: &Row) -> &str {
    match row.behaviour.as_str() {
        FLEET => FLEET_SHIPS,
        named => named,
    }
}

/// What is alive in `project` of `behaviour`: an instance of it, the
/// newest where there are several. That is what the project's list of
/// the behaviours it uses goes by, and so what a page goes by that says
/// whether the project has it.
async fn alive(engine: &Engine, behaviour: &str, project: &str) -> Option<String> {
    let filter = ProcessFilter {
        live_only: true,
        project: Some(project.to_string()),
        behaviour: Some(behaviour.to_string()),
        limit: 1,
        ..ProcessFilter::default()
    };
    engine.processes(filter).await.ok()?.into_iter().next().map(|instance| instance.id)
}

/// What became of a fleet: its instance, or the file of one the project
/// came with, which was not applied.
type Fleet = std::result::Result<String, String>;

/// Applies the fleet that ships for the project, told its project and
/// its channel, unless the project came with a fleet text of its own,
/// which is left for whoever added it to read. Nothing is written into the
/// project's folder for it: what a fleet is, is the project's rows and the
/// instance's settings.
async fn fleet(
    engine: &Engine,
    studio: &Studio,
    project: &Project,
    who: &Principal,
    row: &Row,
    limit: Option<&str>,
) -> std::result::Result<Fleet, String> {
    let id = &project.id;
    may_start(studio, id, who).await.map_err(|err| err.message)?;
    // A folder that was already there may have come with a fleet behaviour
    // of its own. Whoever wrote the folder wrote it, and applying ours
    // beside it would be two fleets on one board. One that is word for word
    // what this factory once wrote is nobody's text but ours: a project that
    // was let go of and is taken up again has its fleet back.
    let files = brand::text_files(FLEET);
    let theirs = studio
        .projects
        .tree(id)
        .await
        .ok()
        .and_then(|tree| tree.into_iter().find(|entry| files.contains(&entry.path)));
    if let Some(theirs) = theirs
        && project.brownfield
        && !studio.projects.fleet_as_written(id).await.unwrap_or(false)
    {
        return Ok(Err(theirs.path));
    }
    let mut ships = row.clone();
    ships.behaviour = FLEET_SHIPS.to_string();
    // A channel it was handed is where it reports in the place of the
    // project's own (`channel` of a project made to report elsewhere).
    for told in ["project", "channel"] {
        if !ships.told.iter().any(|one| one == told) && !ships.with.contains_key(told) {
            ships.told.push(told.to_string());
        }
    }
    apply(engine, &ships, id, who, limit).await.map(Ok)
}

/// Applies `row`'s behaviour to the project as `who`, handed what the row
/// says beside what it is told of the project, and waits for its steps:
/// the instance, or why there is none that is as its text says.
async fn apply(
    engine: &Engine,
    row: &Row,
    project: &str,
    who: &Principal,
    limit: Option<&str>,
) -> std::result::Result<String, String> {
    let behaviour = &row.behaviour;
    // What whoever asked set of it, and what it is told of the project:
    // which it is for, and to report where the project's fleet does.
    let mut params = row.with.clone();
    for param in &row.told {
        params.insert(param.clone(), json!(project));
    }
    let request = Apply {
        supervisor: None,
        behaviour: behaviour.clone(),
        source: None,
        params,
        key: None,
        parent: None,
        target: None,
        project: Some(project.to_string()),
        principal: who.clone(),
        force: false,
        labels: crate::usual::labels(limit),
        // What a project starts with looks after its tables, which are
        // the project's whatever it deploys to: under no environment, said
        // so, in a project that has some too (`environments::held::chosen`).
        environment: Some(String::new()),
    };
    let applied = engine.apply(request).await.map_err(|err| err.message)?;
    if let Some(run) = &applied.run {
        let finished = engine.wait_run(run).await.map_err(|err| err.message)?;
        if finished.status != RunStatus::Ok {
            return Err(finished
                .error
                .unwrap_or_else(|| format!("applying `{behaviour}` did not finish well")));
        }
    }
    Ok(applied.instance)
}

/// What `fleet` names where somebody applies it for a project: the fleet
/// that ships, told the project and to report in its channel where nobody
/// said otherwise. A project's own fleet text from before only started
/// that, and is no longer run (`Library::retired`); its file is left.
pub fn named(name: String, project: Option<&str>, params: &mut Fields) -> String {
    let Some(project) = project.filter(|_| name == FLEET) else { return name };
    for told in ["project", "channel"] {
        params.entry(told.to_string()).or_insert_with(|| json!(project));
    }
    // And handed what setting a project up hands its fleet, so that applied again it is as it is.
    let usual = setups::rows(&behaviours::project::rows()).unwrap_or_default();
    for (name, value) in usual.into_iter().filter(|row| row.name == FLEET).flat_map(|row| row.with) {
        params.entry(name).or_insert(value);
    }
    FLEET_SHIPS.to_string()
}

/// Ask for the same scopes the shipped fleet requires on a direct apply,
/// including the individual topics its stages say.
pub fn fleet_lacks(engine: &Engine, who: &Principal) -> Vec<String> {
    let requires = engine.behaviour_meta(FLEET_SHIPS).map(|meta| meta.requires).unwrap_or_default();
    let takes = std::iter::once("blueprints:run".to_string()).chain(requires);
    takes.filter(|scope| !who.can(scope)).collect()
}

/// What the built-in assistant gives a project its fleet by: the fleet
/// that ships, as [`fleet_for`] gives it, where whoever asks holds what
/// starting it takes ([`fleet_lacks`]), and otherwise what they lack and
/// what to do instead, in a sentence.
pub fn fleet_up(engine: &Engine, studio: &Studio) -> agents::FleetUp {
    let (weak, studio) = (engine.downgrade(), studio.clone());
    std::sync::Arc::new(move |project: String, who: Principal| {
        let (weak, studio) = (weak.clone(), studio.clone());
        Box::pin(async move {
            let engine = weak.upgrade().ok_or("the daemon is stopping")?;
            // What starting it takes, said whole, where one scope at a
            // time would be found by asking again and again.
            let lacks: Vec<String> =
                fleet_lacks(&engine, &who).iter().map(|scope| format!("`{scope}`")).collect();
            if !lacks.is_empty() {
                return Err(format!(
                    "starting a fleet takes {}, which {name} does not hold, and an agent holds only what \
                     somebody gives it. Set it up yourself with `{cli} fleet init {project}`, or give {name} \
                     those and ask again",
                    lacks.join(", "),
                    name = who.name,
                    cli = brand::CLI,
                ));
            }
            let project = studio.projects.get(&project).await.map_err(|err| err.message)?;
            let given = fleet_for(&engine, &studio, &project, &who).await.map_err(|err| err.message)?;
            Ok(given["there"] == true)
        })
    })
}

/// Refuse before installing a fleet. Its declarations check again so a
/// table supplied between this check and the first run cannot slip in.
pub async fn may_start(studio: &Studio, project: &str, who: &Principal) -> kernel::Result<()> {
    // The team can be named separately in the fleet's parameters.
    if !who.opens(project) {
        return Err(kernel::Error::not_found(format!("there is no project `{project}`")));
    }
    who.require("agents:write")?;
    for name in ["agents", "stages", "segments", "actions"] {
        if let Some(table) = studio.collections.find(project, name).await? {
            if name == "agents" {
                let rows = studio.records.list(project, name, who).await?;
                studio.check_writers(&table, &rows, "agents:write", who).await?;
            } else {
                studio::guarded_rows(&table, "agents:write")?;
            }
        }
    }
    Ok(())
}

/// Gives a project the fleet that ships, as whoever asks (`mw fleet init`):
/// as setting the project up gives it, told its project and its channel,
/// and nothing written into its folder. One it has already is what it has.
pub async fn fleet_for(
    engine: &Engine,
    studio: &Studio,
    project: &Project,
    who: &Principal,
) -> kernel::Result<Value> {
    may_start(studio, &project.id, who).await?;
    if let Some(instance) = alive(engine, FLEET_SHIPS, &project.id).await {
        return Ok(json!({ "instance": instance, "there": true }));
    }
    let rows = setups::rows(&behaviours::project::rows()).unwrap_or_default();
    let mut row = rows.into_iter().find(|row| row.name == FLEET).ok_or_else(|| {
        kernel::Error::internal("the rows a project is set up with have no fleet".to_string())
    })?;
    row.behaviour = FLEET_SHIPS.to_string();
    for told in ["project", "channel"] {
        if !row.told.iter().any(|one| one == told) {
            row.told.push(told.to_string());
        }
    }
    let instance = apply(engine, &row, &project.id, who, None).await.map_err(kernel::Error::conflict)?;
    Ok(json!({ "instance": instance, "there": false }))
}
