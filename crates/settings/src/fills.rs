//! A project's pipelines that fill a table: each a row of its `fills`
//! (its name, its contract as TOML, whether it is on), the actions the
//! blueprints that run them decide (`fill.contract`, `fill.contracts`,
//! `fill.shape`), and the door people and scripts go through
//! ([`Fills`]): a contract set, switched on or paused, taken away, and
//! each listed with its steps and what they came to.
//!
//! What runs them is two blueprints that ship (`behaviours/std/`): the
//! project's keeper, `std/fills`, which declares the table and keeps one
//! `std/fill` going for each contract that is on, and that `std/fill`,
//! which hears its contract's event and fills a row by it. A round is one
//! run of a `std/fill`, kept as runs are; what it came to is what that
//! run said as it ended (`added`, `changed`, `removed`, `refused`, and
//! its `diff` where the contract keeps history).

use std::collections::HashSet;

use behaviour::ActionSpec;
use behaviour::ValueType as T;
use journal::EventQuery;
use kernel::{BoxFut, Error, Fields, Principal, Result, Source};
use runner::{ActionError, Apply, Engine, InstanceStatus, ProcessFilter, Registry, RunStatus};
use serde_json::{Map, Value, json};
use studio::{Record, Studio};
use typed::contract::{self, CONTRACT, Contract, ON, TABLE};

pub mod incomplete;
mod rounds;
mod shown;
pub mod telemetried;
pub use rounds::WINDOW;

/// The project's keeper of its pipelines that fill, and what runs each.
pub const KEEPER: &str = "std/fills";
pub const ENGINE: &str = "std/fill";
/// What syncs a file kept in sync by itself, one a pipeline.
pub const SYNCED: &str = "std/synced";
/// What each round's run is called by: the handler of `std/fill`.
pub const ROUND: &str = "on.heard";
/// The longest a write of `fills` waits for the keeper to take it.
const WITHIN: std::time::Duration = std::time::Duration::from_secs(10);
const WRITTEN: &str = "record.created,record.updated,record.removed";
/// What an instance says as it begins to listen, or never will.
const BECOMES: &str = "instance.active,instance.failed,instance.stopped,instance.finished";
/// How many runs of a pipeline are read for what its steps came to.
const MOST_READ: usize = 500;
/// How many failed runs are read whole, for the step each failed at.
const MOST_FAILED: usize = 20;
/// How many of a pipeline's latest rounds are said with it.
const MOST_LATEST: usize = 20;
// The words a row of a table a pipeline fills says it in its history,
// and what people do on it besides (`typed::through`).
pub use typed::through::HISTORY;

fn text(args: &Fields, key: &str) -> String {
    args.get(key).and_then(Value::as_str).unwrap_or_default().trim().to_string()
}

/// What a contract's table is declared as where the project has none:
/// its fields as the contract says them, kept by the pipeline alone. A
/// row is called by the contract's first field where that is text, as a
/// file's table is (`sources::actions::declared`), so that the table's
/// first column is what the contract puts first and not whichever words
/// come first by their letters (card 1183: Spans opened at its Error).
pub fn declared(contract: &Contract) -> Value {
    let mut fields = Map::new();
    for (at, field) in contract.fields.iter().enumerate() {
        let mut about = json!({ "type": field.kind });
        if at == 0 && field.kind == "text" {
            about["calls"] = json!(1);
        }
        match field.kind.as_str() {
            "choice" => (about["of"], about["colours"]) = (json!(field.of), json!(field.colours)),
            "record" | "records" => about["of"] = json!(field.of.first()),
            _ => {}
        }
        if let Value::Object(about) = &mut about {
            about.extend(field.said());
        }
        fields.insert(field.to.clone(), about);
    }
    json!({
        "name": kernel::text::slug(&contract.fills),
        "title": contract.name,
        "description": format!("Filled by the pipeline {} from {}.", contract.name, contract.source.topic),
        "fields": fields,
        "by_hand": false,
        "views": contract::looked::declared(contract),
        "history": typed::through::history(),
    })
}

/// The rows of a project's `fills`, read as `by`; none where it has no such table.
pub(crate) async fn rows(studio: &Studio, project: &str, by: &Principal) -> Result<Vec<Record>> {
    match studio.collections.find(project, TABLE).await? {
        Some(table) if table.model.as_deref() == Some(contract::MODEL) => {
            studio.records.list(project, TABLE, by).await
        }
        _ => Ok(Vec::new()),
    }
}

fn named<'a>(rows: &'a [Record], name: &str) -> Option<&'a Record> {
    rows.iter().find(|row| row.data.get("title").and_then(Value::as_str).map(str::trim) == Some(name.trim()))
}

fn on(row: &Record) -> bool {
    row.data.get(ON).and_then(Value::as_bool) != Some(false)
}

/// What says of a pipeline's rounds which somebody is told the whole of, as
/// far as the event that set each off goes: what the daemon asks of every
/// run it hands out (`api::handed`), given by the route that asks.
///
/// Asked once, of the rounds that are shown and no others: whose the event
/// of a packed round was is read from the archive (card 1909).
pub trait Told: Sync {
    /// Of `rounds`, those told whole, by their run.
    fn whole<'a>(&'a self, rounds: &'a [&'a runner::RunInfo]) -> BoxFut<'a, HashSet<String>>;
}

/// Whether `who` may read what the runs of `instance` gave, where it is a
/// pipeline's that fills a table (`std/fill`): a round's diff is rows of
/// that table, and its steps read the row its key names, which whoever may
/// read runs may not read. Whoever may read the table it fills; where its
/// pipeline is gone, whoever applied it alone. Any other is no pipeline's.
pub async fn reads_rounds(studio: &Studio, process: &runner::ProcessInfo, who: &Principal) -> bool {
    // A retention pipeline's rounds say the rows they took away, which are the table's as a fill's are.
    let prefix = match process.behaviour.split('@').next() {
        Some(ENGINE) => "fill-",
        Some(crate::retained::BLUEPRINT) => "retain-",
        _ => return true,
    };
    let row = process.key.strip_prefix(prefix).unwrap_or_default();
    let contract = match studio.collections.record(row).await {
        Ok((table, row)) if table.name == TABLE => contract_of(&row).ok(),
        _ => None,
    };
    match contract {
        Some(contract) => {
            reads_table(studio, process.project.as_deref().unwrap_or_default(), &contract, who).await
        }
        None => process.principal.actor() == who.actor(),
    }
}

/// Whether `who` may read the records of the table `contract` fills, or
/// records at all where it is not made yet.
async fn reads_table(studio: &Studio, project: &str, contract: &Contract, who: &Principal) -> bool {
    match studio.collections.find(project, &kernel::text::slug(&contract.fills)).await {
        Ok(Some(table)) => table.may_read(who).is_ok(),
        Ok(None) => who.can("records:read"),
        Err(_) => false,
    }
}

pub(crate) fn contract_of(row: &Record) -> std::result::Result<Contract, String> {
    let text = row.data.get(CONTRACT).and_then(Value::as_str).unwrap_or_default();
    contract::read(text).map_err(|wrong| wrong.join("; "))
}

/// Why a contract cannot be run as its table is now; nothing where it can.
/// `set`, as it is set: and why a choice of it may be what the table does
/// not offer, and a column the table needs that it writes nothing to.
async fn unfit(studio: &Studio, project: &str, contract: &Contract, set: bool) -> Result<Option<String>> {
    let Some(table) = studio.collections.find(project, &kernel::text::slug(&contract.fills)).await? else {
        return Ok(None);
    };
    let mut wrong = contract::fits_table(contract, &table.fields);
    if set {
        wrong.extend(contract::unoffered(contract, &table.fields));
        wrong.extend(contract::unwritten(contract, &table.fields));
    }
    Ok((!wrong.is_empty()).then(|| wrong.join("; ")))
}

/// A table kept by its pipelines alone (`by_hand: false`) given, as a
/// contract that fills it is set, each column the contract writes and it
/// lacks, and each column of words the contract now says is a date made one
/// where every row's words are a date (card 1093): a sentence for each, and
/// for each that stays words. One people write is left as it is, and the
/// contract is held to it as before; so is any table where `by` may not
/// change its columns.
async fn grown(studio: &Studio, project: &str, contract: &Contract, by: &Principal) -> Result<Vec<String>> {
    let name = kernel::text::slug(&contract.fills);
    let Some(table) = studio.collections.find(project, &name).await? else { return Ok(Vec::new()) };
    if table.shown.written_by_hand() || !by.can(kernel::added::SCOPE) {
        return Ok(Vec::new());
    }
    let grown =
        studio.collections.grow_told(project, &name, &declared(contract)["fields"], &by.actor()).await?;
    let mut told: Vec<String> =
        grown.given.iter().map(|field| format!("`{name}` was given `{field}`.")).collect();
    told.extend(
        grown.retyped.iter().map(|field| format!("`{field}` of `{name}`, once words, is now a date.")),
    );
    told.extend(grown.kept.iter().map(|(field, why)| format!("`{field}` of `{name}`: {why}.")));
    Ok(told)
}

/// Leaves out of `shaped` each value the table it fills would refuse, as
/// its write would ask of that one field (what it holds, and a record it
/// names being there and readable by `by`), said with why: so the rest of
/// the row is written, and a round fails only for what loses a row.
async fn kept_by_table(
    studio: &Studio,
    project: &str,
    contract: &Contract,
    shaped: &mut contract::Shaped,
    by: &Principal,
) -> Result<()> {
    let Some(table) = studio.collections.find(project, &kernel::text::slug(&contract.fills)).await? else {
        return Ok(());
    };
    for (name, value) in shaped.fields.clone() {
        let Some(field) = table.field(&name) else { continue };
        let one = Map::from_iter([(name.clone(), value.clone())]);
        let refused = match typed::fields::fits(&table, field, value) {
            Err(error) => Some(error),
            Ok(_) => match studio.collections.may_name(&table, &one, None, by).await {
                Err(error) => Some(error),
                Ok(()) => studio.collections.pointed(&table, &one, None).await.err(),
            },
        };
        if let Some(error) = refused {
            shaped.refuse(contract, &name, error.message);
        }
    }
    Ok(())
}

/// The actions the blueprints that run pipelines that fill decide.
pub fn register(registry: &mut Registry, studio: &Studio) {
    let held = studio.clone();
    let spec = ActionSpec::new(
        "fill.contract",
        "Read a pipeline's contract, checked, and whether its table is made yet.",
    )
    .deciding()
    .idempotent()
    .required("pipeline", T::String, "the pipeline, by its name")
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("records:read")
    .output("contract", "the contract, read")
    .output("on", "whether it is on")
    .output("made", "whether the table it fills is there")
    .output("declare", "what its table is declared as where it is not there");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, runner::ActionResult> {
        let studio = held.clone();
        Box::pin(async move {
            let project = Some(text(&args, "project")).filter(|one| !one.is_empty()).or(cx.project().map(str::to_string));
            let project = project.ok_or_else(|| ActionError::new("which project? give `project`"))?;
            let name = text(&args, "pipeline");
            let rows = rows(&studio, &project, cx.principal()).await?;
            let row = named(&rows, &name).ok_or_else(|| {
                ActionError::new(format!("`{project}` has no pipeline called `{name}` that fills a table"))
            })?;
            let contract = contract_of(row).map_err(|why| ActionError::new(format!("its contract is refused: {why}")))?;
            if let Some(why) = unfit(&studio, &project, &contract, false).await? {
                return Err(ActionError::new(format!("its contract does not fit the table it fills: {why}")));
            }
            let made = studio.collections.find(&project, &kernel::text::slug(&contract.fills)).await?.is_some();
            Ok(json!({ "contract": contract, "on": on(row), "made": made, "declare": declared(&contract), "id": row.id }))
        })
    });
    let held = studio.clone();
    let spec = ActionSpec::new(
        "fill.contracts",
        "Read each of a project's pipelines that fill a table: whether it is on, the topic it hears, and why it cannot run where it cannot.",
    )
    .deciding()
        .idempotent()
    .arg("project", T::String, "which project (default: this instance's)")
    .capability("records:read")
    .output("contracts", "each: its row's id, its name, whether it runs or is paused (`paused`: what hears its event is kept, paused), the topic it hears, why not; a file's, when it is read again by itself (`synced`, empty where it is not); a retention pipeline's, when it keeps its table (`retained`, empty where it is paused)");
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, runner::ActionResult> {
        let studio = held.clone();
        Box::pin(async move {
            let project = Some(text(&args, "project")).filter(|one| !one.is_empty()).or(cx.project().map(str::to_string));
            let project = project.ok_or_else(|| ActionError::new("which project? give `project`"))?;
            let mut said = Vec::new();
            for row in rows(&studio, &project, cx.principal()).await? {
                let title = row.data.get("title").and_then(Value::as_str).unwrap_or_default();
                let (topic, says, once) = match contract_of(&row) {
                    Ok(contract) => (contract.source.topic, String::new(), contract.source.kind == "file"),
                    Err(why) => (String::new(), why, false),
                };
                // A file's: when it is read again by itself, where it is on and is (`std/synced` syncs it).
                let synced = contract_of(&row).ok().filter(|contract| contract.source.kind == "file").map(|contract| {
                    let itself = typed::when::of_file(&contract.sync.when).is_ok_and(|when| when.by_itself());
                    if itself && on(&row) { contract.sync.when } else { String::new() }
                });
                // A file connected once (`std/connect`) is where its table came from, and nothing runs it.
                let says = match behaviour::outside::sayable(&topic) {
                    Err(error) if says.is_empty() && !once => error.message,
                    _ => says,
                };
                // A retention pipeline's: when it keeps its table, where it is on (`std/retain` keeps it); it hears nothing.
                let retained = contract_of(&row).ok().and_then(|contract| contract.retain).map(|retain| {
                    if on(&row) { retain.when } else { String::new() }
                });
                let says = if retained.is_some() { String::new() } else { says };
                let runs = on(&row) && says.is_empty() && !once && retained.is_none();
                // Paused, what hears its event is kept paused where it is, so that turned on it fills what it missed.
                let paused = !on(&row) && says.is_empty() && !once && retained.is_none() && synced.is_none();
                let mut one = json!({ "id": row.id, "pipeline": title, "on": on(&row), "runs": runs, "paused": paused, "topic": topic, "says": says });
                if let Some(synced) = synced {
                    one["synced"] = json!(synced);
                }
                if let Some(retained) = retained {
                    one["retained"] = json!(retained);
                }
                said.push(one);
            }
            Ok(json!({ "contracts": said }))
        })
    });
    let spec =
        ActionSpec::new("fill.shape", "Make what came into a row's fields as a pipeline's contract says.")
            .deciding()
            .idempotent()
            .required("contract", T::Object, "the contract, as `fill.contract` read it")
            .required(
                "data",
                T::Object,
                "what came: the event's data, or what the contract's shape blueprint made of it",
            )
            .output("fields", "the row's fields that say something")
            .output("key", "the value the row is known by, where the contract has a key")
            .output(
                "refused",
                "each value left out, with why: one the contract or the table it fills refuses",
            )
            .output("none", "why nothing is written of it, where nothing is");
    let held_by = studio.clone();
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, runner::ActionResult> {
        let studio = held_by.clone();
        let (project, by) = (cx.project().map(str::to_string), cx.principal().clone());
        Box::pin(async move {
            let contract: Contract =
                serde_json::from_value(args.get("contract").cloned().unwrap_or_default())
                    .map_err(|error| ActionError::new(format!("`contract` is no contract: {error}")))?;
            let data = args.get("data").and_then(Value::as_object).cloned().unwrap_or_default();
            let recorded = match contract.fields.iter().any(|field| !field.event.is_empty()) {
                true => recorded(&cx).await?,
                false => Map::new(),
            };
            let mut shaped = contract::shape_recorded(&contract, &data, &recorded);
            if let Some(project) = project {
                kept_by_table(&studio, &project, &contract, &mut shaped, &by).await?;
            }
            Ok(json!(shaped))
        })
    });
}

/// What the daemon recorded of the event the round's run began with, by the parts a field may read of it
/// (`contract::EVENT_PARTS`): read from the run, never from what the round was handed, so what an event carries cannot
/// say who said it. Nothing where the step is asked outside a round.
async fn recorded(cx: &runner::ActionCx) -> std::result::Result<Map<String, Value>, ActionError> {
    let mut recorded = Map::new();
    if cx.run().is_empty() {
        return Ok(recorded);
    }
    let run = cx.engine().run(cx.run()).await?;
    if let Some(actor) = run.event.pointer("/source/actor").filter(|actor| actor.is_string()) {
        recorded.insert("actor".into(), actor.clone());
    }
    Ok(recorded)
}

/// The door to a project's pipelines that fill a table.
#[derive(Clone)]
pub struct Fills {
    studio: Studio,
    engine: Engine,
}

impl Fills {
    pub fn new(studio: &Studio, engine: &Engine) -> Fills {
        Fills { studio: studio.clone(), engine: engine.clone() }
    }

    /// Sets a pipeline's contract (`text`, as TOML): added where the project
    /// has none of its name, its next version where it has.
    pub async fn set(&self, project: &str, text: &str, by: &Principal) -> Result<Record> {
        Ok(self.set_told(project, text, by).await?.0)
    }

    /// The same, with a sentence for each column its table was given or
    /// made a date as it was set, and each it could not make one ([`grown`]).
    pub async fn set_told(&self, project: &str, text: &str, by: &Principal) -> Result<(Record, Vec<String>)> {
        by.require("blueprints:run")?;
        by.require("records:write")?;
        self.studio.projects.get(project).await?;
        let contract = contract::read(text).map_err(|wrong| Error::invalid(wrong.join("; ")))?;
        // A file's contract is changed only where smart connect made it: of the same file, filling the same table.
        let rows = rows(&self.studio, project, by).await?;
        let was = named(&rows, &contract.name).and_then(|row| contract_of(row).ok());
        // One that fills a table and one that keeps a table to its last days are two pipelines, never one become the other.
        if let Some(was) = was.as_ref().filter(|was| was.retain.is_some() != contract.retain.is_some()) {
            return Err(Error::invalid(format!(
                "{} {}, and this contract {}: call this one something else, or remove that one first",
                was.name,
                if was.retain.is_some() { "keeps a table to its last days" } else { "fills a table" },
                if contract.retain.is_some() { "keeps a table to its last days" } else { "fills one" },
            )));
        }
        if contract.retain.is_some() {
            crate::retained::allowed(&self.studio, project, &contract, by).await?;
            return self.write_row(project, &rows, &contract, text, by).await.map(|row| (row, Vec::new()));
        }
        let made = was.as_ref().is_some_and(|was| {
            was.source.kind == "file"
                && was.source.path == contract.source.path
                && was.fills == contract.fills
        });
        if contract.source.kind == "file" && !made {
            return Err(Error::invalid(format!(
                "a pipeline from a file is made by smart connect, which reads the file and asks you to approve what \
                 it makes: `{} connect {project} {}`",
                brand::CLI,
                contract.source.path
            )));
        }
        // Kept in sync, its table is the file's, and connected once the person's: which it is, is not changed here.
        let once = |contract: &Contract| contract.sync.when == "once";
        if let Some(was) =
            was.as_ref().filter(|was| was.source.kind == "file" && once(was) != once(&contract))
        {
            let cli = brand::CLI;
            return Err(Error::invalid(match once(was) {
                true => format!(
                    "{} was connected once, and its table is yours: keep it in sync first, each row known by a field \
                     no two rows share (`{cli} pipeline keep {project} \"{}\" <field>`), then say when",
                    was.name, was.name
                ),
                false => format!(
                    "{} is kept in sync with {}, and stays so: say when it is read again (`asked`, `every 1h`, `at \
                     02:00 Europe/Zagreb` or `watch`), or remove it",
                    was.name, was.source.path
                ),
            }));
        }
        // What fills from telemetry is held to what the project lets fill from it (card 1206).
        telemetried::held(self, project, &contract, was.as_ref(), by).await?;
        // What its views draw and go by is held to its fields before anything is changed for it.
        shown::declared(&contract)?;
        let mut told = grown(&self.studio, project, &contract, by).await?;
        if let Some(why) = unfit(&self.studio, project, &contract, true).await? {
            return Err(Error::invalid(format!("it does not fit the table it fills: {why}")));
        }
        told.extend(shown::shown(&self.studio, project, &contract, by).await?);
        told.extend(telemetried::told(self, project, &contract).await?);
        let written = self.write_row(project, &rows, &contract, text, by).await?;
        Ok((written, told))
    }

    /// The row of `contract` written as `text`, added where `rows` has none of its name, once the keeper is at work;
    /// answered once what runs it listens.
    async fn write_row(
        &self,
        project: &str,
        rows: &[Record],
        contract: &Contract,
        text: &str,
        by: &Principal,
    ) -> Result<Record> {
        self.ready(project, by).await?;
        let mut fields = Map::new();
        fields.insert(CONTRACT.into(), json!(text));
        let before = self.mark(project);
        let written = match named(rows, &contract.name) {
            Some(row) => self.studio.records.update(&row.id, fields, by, None).await?,
            None => {
                fields.insert("title".into(), json!(contract.name));
                fields.insert(ON.into(), json!(true));
                self.studio.records.add(project, TABLE, fields, by, None).await?
            }
        };
        self.taken(project, before).await;
        Ok(written)
    }

    fn mark(&self, project: &str) -> u64 {
        self.engine.journal().of(Some(project)).last_seq()
    }

    /// Waits, for [`WITHIN`] at most, until what fills for each pipeline
    /// written of `fills` since `before` listens: the keeper has taken the
    /// write and its run for it has ended, so what fills for it is started
    /// or stopped, and what was started is active, which is when it hears
    /// (the runner fixes where its handlers begin before it says so). So
    /// an event said the moment a pipeline is set is filled (card 937): a
    /// handler of the keeper's is done with the write once its run for it
    /// is begun, and what it starts is active only once its first run has
    /// made the table, and the answer came between.
    async fn taken(&self, project: &str, before: u64) {
        let journal = self.engine.journal().of(Some(project));
        // Followed from before the write, so that one active before it is looked for is not missed.
        let mut said = journal.follow(before, BECOMES);
        let query = EventQuery { after: before, topics: WRITTEN.into(), limit: 100, ..EventQuery::default() };
        let Ok(written) = journal.read(query).await else { return };
        let over = journal.clock().sleep(WITHIN);
        tokio::pin!(over);
        for event in written.iter().filter(|event| event.data["collection"] == TABLE) {
            tokio::select! {
                () = self.engine.handled(&journal, event) => {}
                () = &mut over => return,
            }
            if let Ok(Some(keeper)) = self.keeper(project).await {
                let runs = self.engine.runs(&keeper.id, 5).await.unwrap_or_default();
                for run in runs.iter().filter(|run| run.status == RunStatus::Running) {
                    tokio::select! {
                        _ = self.engine.wait_run(&run.id) => {}
                        () = &mut over => return,
                    }
                }
            }
            let Some(id) = event.data["id"].as_str() else { continue };
            for (behaviour, kind) in
                [(ENGINE, "fill"), (SYNCED, "synced"), (crate::retained::BLUEPRINT, "retain")]
            {
                let key = format!("{kind}-{id}");
                let engines = self.engines(project, behaviour).await.unwrap_or_default();
                let Some(filling) = engines.iter().find(|one| one.key == key && one.status.is_live()) else {
                    continue;
                };
                if filling.status != InstanceStatus::Starting {
                    continue;
                }
                let listens = async {
                    while let Ok(one) = said.next().await {
                        if one.source.instance.as_deref() == Some(filling.id.as_str()) {
                            return;
                        }
                    }
                };
                tokio::select! {
                    () = listens => {}
                    () = &mut over => return,
                }
            }
        }
    }

    /// Switches a pipeline on, or pauses it: nothing is filled by it while
    /// it is paused, and what is said meanwhile is filled once it is on
    /// again, in order, so far as the journal still keeps it (card 1637).
    pub async fn switch(&self, project: &str, name: &str, now: bool, by: &Principal) -> Result<Record> {
        Ok(self.switched(project, name, now, by).await?.0)
    }

    /// [`Fills::switch`], and where it is turned on after a pause longer than the journal keeps what was said, the
    /// sentence that says its rows of that time are possibly incomplete ([`incomplete`]).
    pub async fn switched(
        &self,
        project: &str,
        name: &str,
        now: bool,
        by: &Principal,
    ) -> Result<(Record, Option<String>)> {
        by.require("blueprints:run")?;
        let row = self.row(project, name, by).await?;
        if now && !on(&row) {
            self.may_fill_again(project, &row, by).await?;
        }
        // Worked out before it is on, as its place moves once it is; kept on its row in the write that turns it
        // on, so it is said with the switch or not at all.
        let told = match now && !on(&row) {
            true => {
                let of_events =
                    contract_of(&row).is_ok_and(|one| one.source.kind == "event" && one.retain.is_none());
                incomplete::missed(&self.engine, project, (&row.id, name), of_events).await
            }
            false => None,
        };
        by.require("records:write")?;
        let before = self.mark(project);
        let fields = Map::from_iter([(ON.to_string(), json!(now))]);
        let records = &self.studio.records;
        let turn = self.studio.collections.changing(&row.id).await;
        let written = match records.checked(&row.id, fields, by).await? {
            studio::Checking::Same(record) => *record,
            studio::Checking::Change(checked) => {
                let more = told.as_ref().map_or(Value::Null, |said| json!({ incomplete::SAID: said }));
                records.write_also(*checked, by, None, (more, None)).await?
            }
        };
        drop(turn);
        self.taken(project, before).await;
        Ok((written, told))
    }

    /// Refuses to turn on the pipeline of `row` while the table it fills was removed and is in the Trash: it could
    /// not be made again under that name, and each round would fail and its event be filled by nothing. So it
    /// stays paused, keeping its place, until the table is given back (it fills that one) or deleted for good (it
    /// makes it again), and then fills what was said meanwhile.
    async fn may_fill_again(&self, project: &str, row: &Record, by: &Principal) -> Result<()> {
        let Ok(contract) = contract_of(row) else { return Ok(()) };
        let table = kernel::text::slug(&contract.fills);
        if self.studio.collections.find(project, &table).await?.is_some() {
            return Ok(());
        }
        let journal = self.studio.collections.journal_of(project);
        projects::trashed::not_trashed(&journal, project, &table, by).await.map_err(|why| {
            Error::conflict(format!(
                "\"{}\" stays paused, keeping its place, until the table it fills can be made again: {why}",
                contract.name
            ))
        })
    }

    /// Takes a pipeline away, into the Trash: its table and rows stay.
    pub async fn remove(&self, project: &str, name: &str, by: &Principal) -> Result<Option<String>> {
        by.require("blueprints:run")?;
        let row = self.row(project, name, by).await?;
        let before = self.mark(project);
        let trash = self.studio.records.remove(&row.id, by, None).await?;
        self.taken(project, before).await;
        Ok(trash)
    }

    /// Whether the pipeline `name` of `project` is on, as `by` may read it: nothing where there is none.
    pub async fn is_on(&self, project: &str, name: &str, by: &Principal) -> Result<Option<bool>> {
        Ok(named(&rows(&self.studio, project, by).await?, name).map(on))
    }

    async fn row(&self, project: &str, name: &str, by: &Principal) -> Result<Record> {
        let rows = rows(&self.studio, project, by).await?;
        named(&rows, name).cloned().ok_or_else(|| {
            Error::not_found(format!(
                "`{project}` has no pipeline called `{name}` that fills a table; `{} pipeline list {project}` lists them",
                brand::CLI
            ))
        })
    }

    /// The keeper is at work for the project: applied as `by` where it is not.
    pub async fn ready(&self, project: &str, by: &Principal) -> Result<()> {
        if let Some(table) = self.studio.collections.find(project, TABLE).await? {
            if table.model.as_deref() != Some(contract::MODEL) {
                return Err(Error::conflict(format!(
                    "`{project}` has a table called `{TABLE}` that something else made, and the pipelines that fill \
                     tables are kept in a table of that name: call that one something else first"
                )));
            }
            if self.keeper(project).await?.is_some() {
                return Ok(());
            }
        }
        let mut asked = Apply::new(KEEPER, by.clone());
        asked.project = Some(project.to_string());
        asked.params.insert("project".into(), json!(project));
        asked.environment = Some(String::new());
        let applied = self.engine.apply(asked).await?;
        if let Some(run) = &applied.run {
            let finished = self.engine.wait_run(run).await?;
            if finished.status != RunStatus::Ok {
                let why = format!("applying `{KEEPER}` did not finish well");
                return Err(Error::internal(finished.error.unwrap_or(why)));
            }
        }
        Ok(())
    }

    async fn keeper(&self, project: &str) -> Result<Option<runner::ProcessInfo>> {
        let filter = ProcessFilter {
            live_only: true,
            project: Some(project.to_string()),
            behaviour: Some(KEEPER.into()),
            ..Default::default()
        };
        Ok(self.engine.processes(filter).await?.into_iter().next())
    }

    /// What runs each pipeline, by its row's id: the latest instances of `behaviour` (`std/fill`) under the keeper.
    async fn engines(&self, project: &str, behaviour: &str) -> Result<Vec<runner::ProcessInfo>> {
        let filter = ProcessFilter {
            project: Some(project.to_string()),
            behaviour: Some(behaviour.into()),
            limit: 1000,
            ..Default::default()
        };
        let mut found = self.engine.processes(filter).await?;
        found.sort_by_key(|one| std::cmp::Reverse(one.created));
        Ok(found)
    }

    /// What ran for the pipeline of `row`: its `std/fill`, or, where it is
    /// a file's, what connected it and each round of it since, the latest first.
    async fn ran_for(
        &self,
        project: &str,
        row: &Record,
        engines: &[runner::ProcessInfo],
    ) -> Result<Vec<runner::ProcessInfo>> {
        if let Some(path) = crate::connected::file_of(row) {
            return crate::connected::rounds_of(&self.engine, project, &row.id, &path).await;
        }
        // A retention pipeline is run by its `std/retain`, whose runs are its rounds.
        if contract_of(row).is_ok_and(|contract| contract.retain.is_some()) {
            let key = format!("retain-{}", row.id);
            let ran = self.engines(project, crate::retained::BLUEPRINT).await?;
            return Ok(ran.into_iter().filter(|one| one.key == key).collect());
        }
        let key = format!("fill-{}", row.id);
        Ok(engines.iter().filter(|one| one.key == key).cloned().collect())
    }

    /// Each pipeline of `project` that fills a table, as its page shows it:
    /// its contract, and its steps with what each came to since `since`.
    /// What a round gave is said where `by` may read the table and `told` says so.
    pub async fn list(
        &self,
        project: &str,
        since: i64,
        by: &Principal,
        told: &dyn Told,
    ) -> Result<Vec<Value>> {
        let rows = rows(&self.studio, project, by).await?;
        let engines = self.engines(project, ENGINE).await?;
        let mut listed = Vec::new();
        for row in &rows {
            let ran = self.ran_for(project, row, &engines).await?;
            let ran: Vec<&runner::ProcessInfo> = ran.iter().collect();
            listed.push(self.shown(project, row, &ran, since, (by, told)).await?);
        }
        Ok(listed)
    }

    /// One pipeline of `project`, as [`Fills::list`] shows it, with its
    /// contract as text, each version of it and its latest rounds.
    pub async fn show(&self, project: &str, name: &str, by: &Principal, told: &dyn Told) -> Result<Value> {
        let row = self.row(project, name, by).await?;
        let engines = self.engines(project, ENGINE).await?;
        let ran = self.ran_for(project, &row, &engines).await?;
        let ran: Vec<&runner::ProcessInfo> = ran.iter().collect();
        let mut shown = self.shown(project, &row, &ran, 0, (by, told)).await?;
        shown["text"] = row.data.get(CONTRACT).cloned().unwrap_or(Value::Null);
        shown["versions"] = json!(self.versions(&row).await?);
        Ok(shown)
    }

    /// Each version of a contract, the first first: who made it and when,
    /// and the line of the row's history its text before was kept under.
    async fn versions(&self, row: &Record) -> Result<Vec<Value>> {
        let lines = self.studio.collections.history(&row.id).await?;
        let made = lines.iter().filter(|line| {
            line.topic == "record.created"
                || (line.topic == "record.updated"
                    && line
                        .data
                        .get("changed")
                        .and_then(Value::as_array)
                        .is_some_and(|changed| changed.iter().any(|one| one == CONTRACT)))
        });
        Ok(made
            .enumerate()
            .map(|(at, line)| json!({ "version": at + 1, "by": line.who, "at": line.ts, "seq": line.seq }))
            .collect())
    }

    async fn shown(
        &self,
        project: &str,
        row: &Record,
        ran: &[&runner::ProcessInfo],
        since: i64,
        (by, told): (&Principal, &dyn Told),
    ) -> Result<Value> {
        // What filled for it, the latest first: one paused and resumed, or
        // stopped by a daemon, is started again as another instance.
        let engine = ran.first().copied();
        let title = row.data.get("title").and_then(Value::as_str).unwrap_or_default();
        let (contract, says) = match contract_of(row) {
            Ok(contract) => {
                let unfit = unfit(&self.studio, project, &contract, false).await?.unwrap_or_default();
                (Some(contract), unfit)
            }
            Err(why) => (None, why),
        };
        let version = self.versions(row).await?.len().max(1);
        let mut runs = Vec::new();
        for one in ran {
            if runs.len() < MOST_READ {
                runs.extend(self.engine.runs(&one.id, MOST_READ - runs.len()).await?);
            }
        }
        runs.sort_by_key(|run| std::cmp::Reverse(run.started));
        let file = contract.as_ref().is_some_and(|contract| contract.source.kind == "file");
        let once = file && contract.as_ref().is_some_and(|contract| contract.sync.when == "once");
        let retained = contract.as_ref().and_then(|contract| contract.retain.clone());
        // A file's rounds are the runs that connected it and synced it since; a retention pipeline's, its timer's and
        // its time of day's that kept the table (a run of either that came to no round says nothing it removed).
        let is_round = |run: &runner::RunInfo| match &retained {
            Some(_) => {
                crate::retained::ROUNDS.contains(&run.flow.as_str())
                    && (run.outputs.get("removed").is_some() || run.status == RunStatus::Failed)
            }
            None => run.flow == if file { crate::connected::ROUND } else { ROUND },
        };
        // What a round gave (what it wrote, left out and why it failed) is
        // the table's rows and what set it off: said to whoever may read
        // both, and to anybody else only when it was and how it went.
        let reads = match &contract {
            Some(contract) => reads_table(&self.studio, project, contract, by).await,
            None => false,
        };
        let rounds: Vec<_> = runs.iter().filter(|run| is_round(run)).collect();
        let today: Vec<_> = rounds.iter().copied().filter(|run| once || run.started >= since).collect();
        // What set each off is asked of those shown alone, the latest and the failed ones named, once for all of them:
        // of a packed one it is read from the archive.
        let latest = &rounds[..rounds.len().min(MOST_LATEST)];
        let failures = today.iter().copied().filter(|run| run.status == RunStatus::Failed);
        let failures: Vec<_> = failures.take(MOST_FAILED).collect();
        let mut asked = latest.to_vec();
        asked.extend(failures.iter().filter(|one| !latest.iter().any(|run| run.id == one.id)));
        let whole = if reads { told.whole(&asked).await } else { HashSet::new() };
        // How many rows each round wrote and how many of its values were left out are counted to whoever may
        // read the table those rows are in, though what set it off is not theirs to hear: a count says nothing
        // of an event that the rows do not (card 1000: a key that reads the table read 0 written of 10).
        let counted = || today.iter().filter(|_| reads);
        let count = |name: &str| -> u64 {
            counted().map(|run| run.outputs.get(name).and_then(Value::as_u64).unwrap_or(0)).sum()
        };
        let refused: usize = counted().map(|run| crate::connected::refused(&run.outputs)).sum();
        let none = counted()
            .filter(|run| {
                run.outputs.get("none").and_then(Value::as_str).is_some_and(|none| !none.is_empty())
            })
            .count();
        let mut writes =
            json!({ "added": count("added"), "changed": count("changed"), "removed": count("removed") });
        // Those of a table that is not theirs to read are said as kept from them, never as nothing written.
        if !reads && !today.is_empty() {
            writes["kept"] = json!(today.len());
        }
        let mut failed = Map::new();
        for run in failures {
            let step = self.failed_at(&run.id).await;
            let why = if whole.contains(&run.id) { json!(run.error) } else { Value::Null };
            let at = failed.entry(step).or_insert(json!({ "count": 0, "why": why, "run": run.id }));
            at["count"] = json!(at["count"].as_u64().unwrap_or(0) + 1);
        }
        let came = rounds.first().map(|run| &run.event);
        // Who said what set the latest off is that round's own, so it is said with the round whole and never beside
        // one that is kept: when it was (`last`) is what any round says.
        let said_whole = rounds.first().is_some_and(|run| whole.contains(&run.id));
        let source: Option<Source> = came
            .filter(|_| said_whole)
            .and_then(|event| serde_json::from_value(event["source"].clone()).ok());
        let from = match &source {
            Some(source) => self.said_by(source).await,
            None => Value::Null,
        };
        let latest: Vec<Value> = latest.iter().map(|run| round(run, whole.contains(&run.id))).collect();
        // A file kept in sync by itself: when its next round begins, where that can be said.
        let when = match (&retained, contract.as_ref().filter(|_| file)) {
            (Some(retain), _) => Some(retain.when.clone()),
            (None, Some(kept)) => Some(kept.sync.when.clone()),
            (None, None) => None,
        };
        let next = match when {
            Some(when) => crate::connected::next_round(&self.engine, project, &row.id, &when, on(row)).await,
            None => None,
        };
        // A file was read as its round began, and a table kept as its round began.
        let last = match file || retained.is_some() {
            true => rounds.first().map(|run| run.started),
            false => came.and_then(|event| event["ts"].as_i64()),
        };
        // An off switch can precede the end of the round holding the table.
        let at_rest = match engine {
            Some(one) if !on(row) && !file && retained.is_none() => self.engine.is_paused(&one.id).await,
            _ => false,
        };
        Ok(json!({
            "id": row.id,
            "name": title,
            "at_rest": at_rest,
            "on": on(row),
            "runs": engine.is_some_and(|one| one.status.is_live()) && on(row),
            "instance": engine.map(|one| one.id.clone()),
            "says": says,
            // Where it came from: `event` (filled as each is said) or `connect` (a file made a table once,
            // `std/connect`), so a list of pipelines can say which.
            // Or `retain`: a table kept to its last days.
            "origin": if retained.is_some() { "retain" } else if file { "connect" } else { "event" },
            "version": version,
            "contract": contract,
            "steps": {
                "source": { "last": last, "today": today.len(), "from": from },
                "reads": { "today": today.len(), "refused": refused, "none": none },
                "shapes": { "version": version },
                "writes": writes,
            },
            "failed": failed,
            "rounds": latest,
            "next": next,
            // The last time it came on after a pause longer than the journal keeps what was said.
            "incomplete": incomplete::shown(&self.studio, &row.id).await,
        }))
    }

    /// The step of `run` that failed, as the page names it: `source`,
    /// `shapes` or `writes`.
    async fn failed_at(&self, run: &str) -> String {
        let Ok(run) = self.engine.run(run).await else { return "writes".into() };
        let failed = run.steps.iter().rev().find(|step| step.status == runner::StepStatus::Failed);
        match failed.map(|step| step.step.as_str()) {
            Some("contract" | "shaped" | "shaped-by") => "shapes".into(),
            _ => "writes".into(),
        }
    }

    /// Who said what a round was begun for, as its first step shows it:
    /// who (a key by its name), what it called itself, and the device.
    async fn said_by(&self, source: &Source) -> Value {
        let who = studio::history::who(&self.studio.identity, source).await;
        json!({ "who": who, "actor": source.actor, "from": source.from, "device": source.device })
    }
}

/// One round as a page lists it: when, how it went, and what it came to,
/// where it is said `whole` to whoever reads it (else `kept_from`, as a run is).
pub fn round(run: &runner::RunInfo, whole: bool) -> Value {
    if !whole {
        let seq = run.event.get("seq").cloned().unwrap_or(Value::Null);
        return json!({
            "run": run.id, "instance": run.instance, "at": run.started, "status": run.status, "seq": seq,
            "kept_from": true,
        });
    }
    let said = &run.outputs;
    json!({
        "run": run.id,
        // Whose run it is: a file's rounds are each a process of its own (card 904 gathers them on its page).
        "instance": run.instance,
        "at": run.started,
        "status": run.status,
        "error": run.error,
        "added": said.get("added").cloned().unwrap_or(json!(0)),
        "changed": said.get("changed").cloned().unwrap_or(json!(0)),
        "removed": said.get("removed").cloned().unwrap_or(json!(0)),
        "refused": crate::connected::refused(said),
        "none": said.get("none").cloned().unwrap_or(json!("")),
        // A file's round: how many rows the file had, what it came to, how many it wrote and kept, and how long it took.
        "rows": said.get("rows").cloned().unwrap_or(Value::Null),
        "came": said.get("came").cloned().unwrap_or(Value::Null),
        "written": said.get("written").cloned().unwrap_or(Value::Null),
        "kept": said.get("kept").cloned().unwrap_or(Value::Null),
        "took": said.get("took").cloned().unwrap_or(Value::Null),
        // A retention pipeline's round: in how many windows its rows went.
        "windows": said.get("windows").cloned().unwrap_or(Value::Null),
        "overwritten": said.get("overwritten").and_then(Value::as_array).map_or(0, Vec::len),
        // A file's round begun by itself: what began it, and why late where it was.
        "began": said.get("began").cloned().unwrap_or(Value::Null),
        "late": said.get("late").cloned().unwrap_or(Value::Null),
        "seq": run.event.get("seq").cloned().unwrap_or(Value::Null),
    })
}
