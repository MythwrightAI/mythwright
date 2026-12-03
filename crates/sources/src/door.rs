//! The door to smart connect ([`Connects`]): a person asks for a file of
//! a project to be made a table, sees how each asked for is going and
//! what it proposes, and approves the proposal, as it is or changed, or
//! declines it. What is done is `std/connect`'s, applied as whoever asked;
//! the door checks who may and says the decision, which that run waits for.

use std::collections::HashMap;
use std::sync::Arc;

use conductor::{Apply, Engine, InstanceFilter, RunStatus};
use journal::EventQuery;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use serde_json::{Value, json};
use studio::Studio;
use typed::contract;
use typed::guessed::Read;

use crate::actions::{checked, reading, taken};
use crate::events::DECIDED;

/// The blueprint that connects a file.
pub const BLUEPRINT: &str = "std/connect";
/// How long one that ended is listed with those going, in milliseconds.
const LISTED_FOR: i64 = 24 * 60 * 60 * 1000;
/// The most of a project's listed.
const MOST_LISTED: usize = 200;
/// How many of the latest decisions are looked through for one said of a
/// connect that waits: a decision is a person's, one a connect, so one
/// said of a connect still waiting is among the latest by far.
const LATEST_DECISIONS: usize = 10_000;

/// What each step of `std/connect` is a part of, as a person is told it.
fn stage_of(step: &str) -> &'static str {
    match step {
        "read" | "floor" => "reading",
        "asks" | "turn" | "checked" | "asks-2" | "turn-2" | "checked-2" | "shown" | "waits" => "proposing",
        "decided" => "waiting",
        "approved" | "table" => "making",
        _ => "loading",
    }
}

/// Whether `who` may read what connecting a file gave (a run of
/// `std/connect`): what it read of the file, what an agent proposed, the
/// rows it loaded and why it failed. Whoever may read the file, and of
/// them the person who asked, and whoever may read records and the table
/// it made, which is kept as private as the file; nobody else, whoever may
/// read runs: a key of whoever asked that may not read the file neither.
/// Any other run is not a file's connecting.
pub async fn reads_whole(studio: &Studio, one: &conductor::InstanceInfo, who: &Principal) -> bool {
    if one.behaviour.split('@').next() != Some(BLUEPRINT) {
        return true;
    }
    let project = one.project.as_deref().unwrap_or_default();
    let path = one.params.get("path").and_then(Value::as_str).unwrap_or_default();
    if studio.projects.may_read_path(project, path, who).await.is_err() {
        return false;
    }
    if one.principal.actor() == who.actor() {
        return true;
    }
    if !who.can("records:read") {
        return false;
    }
    match made(studio, project, path).await {
        Ok(Some(table)) => table.may_read(who).is_ok(),
        Ok(None) => true,
        Err(_) => false,
    }
}

/// The table the file at `path` of `project` was made, where it was: the
/// one the pipeline kept of it fills, read by the daemon.
async fn made(studio: &Studio, project: &str, path: &str) -> Result<Option<typed::Collection>> {
    let Some(table) = studio.collections.find(project, contract::TABLE).await? else { return Ok(None) };
    if table.model.as_deref() != Some(contract::MODEL) {
        return Ok(None);
    }
    for row in studio.records.list(project, contract::TABLE, &Principal::system()).await? {
        let text = row.data.get(contract::CONTRACT).and_then(Value::as_str).unwrap_or_default();
        if let Ok(one) = contract::read(text)
            && one.source.kind == "file"
            && one.source.path == path
        {
            return studio.collections.find(project, &kernel::text::slug(&one.fills)).await;
        }
    }
    Ok(None)
}

/// What holds each connect while a decision of it is checked and said, so
/// that two sent at once are taken one after the other: the second finds
/// the first said ([`Connects::decide`]) and is refused, where both would
/// have found none and both been said. Kept by the daemon for as long as
/// it runs; a connect's lock is let go of once nobody holds or waits for it.
#[derive(Default)]
pub struct Deciding {
    held: std::sync::Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
}

impl Deciding {
    /// Holds `instance` until what is given back is let go of.
    pub async fn hold(&self, instance: &str) -> tokio::sync::OwnedMutexGuard<()> {
        let one = {
            let mut held = self.held.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            held.retain(|_, one| Arc::strong_count(one) > 1);
            held.entry(instance.to_string()).or_default().clone()
        };
        one.lock_owned().await
    }
}

/// What a person decided of a proposal, checked and not yet said.
#[derive(Clone, Debug)]
pub struct Decision {
    pub project: String,
    pub instance: String,
    pub approved: bool,
    /// The contract approved, as TOML; nothing where it was declined.
    pub contract: String,
    pub why: String,
    pub by: String,
}

#[derive(Clone)]
pub struct Connects {
    studio: Studio,
    engine: Engine,
}

impl Connects {
    pub fn new(studio: &Studio, engine: &Engine) -> Connects {
        Connects { studio: studio.clone(), engine: engine.clone() }
    }

    /// Asks for the file at `path` of `project` to be made a table, as
    /// `by`: read first, so that a file that cannot be is refused now, in
    /// a sentence. `names_only` sends the agent no sample; `agent` names
    /// the agent asked, whichever is free where it names none.
    pub async fn ask(
        &self,
        project: &str,
        path: &str,
        names_only: bool,
        agent: &str,
        by: &Principal,
    ) -> Result<Value> {
        if by.kind != PrincipalKind::User {
            return Err(Error::denied(
                "a file is connected for a person, who approves what it makes: ask as one",
            ));
        }
        for scope in ["blueprints:run", "records:write", "projects:write"] {
            by.require(scope)?;
        }
        self.studio.projects.get(project).await?;
        let path = path.trim().trim_start_matches("./").to_string();
        let read = reading(&self.studio, project, &path, names_only, by).await?;
        if let Some(name) = self.came_from(project, &path, by).await? {
            return Err(Error::conflict(format!(
                "`{path}` is where the pipeline {name} of `{project}` came from already: its table is there; take that \
                 pipeline away first to connect the file again"
            )));
        }
        let key = format!("connect-{}", kernel::text::slug(&path));
        if self.going(project).await?.iter().any(|one| one.key == key && one.status.is_live()) {
            return Err(Error::conflict(format!(
                "`{path}` is being connected already: its proposal waits in the inbox of whoever asked"
            )));
        }
        let mut asked = Apply::new(BLUEPRINT, by.clone());
        asked.project = Some(project.to_string());
        asked.key = Some(key);
        asked.environment = Some(String::new());
        asked.params.insert("project".into(), json!(project));
        asked.params.insert("path".into(), json!(path));
        asked.params.insert("names_only".into(), json!(names_only || read.private));
        asked.params.insert("agent".into(), json!(agent.trim()));
        let applied = self.engine.apply(asked).await?;
        Ok(json!({ "instance": applied.instance, "run": applied.run, "path": path, "rows": read.read.rows }))
    }

    /// [`Connects::ask`] of what a request says: `{ "project", "path", "names_only", "agent" }`.
    pub async fn asked(&self, body: &Value, by: &Principal) -> Result<Value> {
        let said = |key: &str| body.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let names_only = body.get("names_only").and_then(Value::as_bool).unwrap_or(false);
        self.ask(&said("project"), &said("path"), names_only, &said("agent"), by).await
    }

    /// [`Connects::decide`] of what a request says: `{ "approve": true, "contract": "<TOML, as changed>" }`, or
    /// `{ "decline": true, "why": "..." }`.
    pub async fn decided(&self, instance: &str, body: &Value, by: &Principal) -> Result<Decision> {
        let said = |key: &str| body.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let approve = body.get("approve").and_then(Value::as_bool).unwrap_or(false);
        self.decide(instance, approve, &said("contract"), &said("why"), by).await
    }

    /// The name of the pipeline of `project` that came from `path`, where one did.
    async fn came_from(&self, project: &str, path: &str, by: &Principal) -> Result<Option<String>> {
        let Some(table) = self.studio.collections.find(project, contract::TABLE).await? else {
            return Ok(None);
        };
        if table.model.as_deref() != Some(contract::MODEL) {
            return Ok(None);
        }
        for row in self.studio.records.list(project, contract::TABLE, by).await? {
            let text = row.data.get(contract::CONTRACT).and_then(Value::as_str).unwrap_or_default();
            if let Ok(one) = contract::read(text)
                && one.source.kind == "file"
                && one.source.path == path
            {
                return Ok(Some(one.name));
            }
        }
        Ok(None)
    }

    async fn going(&self, project: &str) -> Result<Vec<conductor::InstanceInfo>> {
        let filter = InstanceFilter {
            project: Some(project.to_string()),
            behaviour: Some(BLUEPRINT.into()),
            limit: MOST_LISTED,
            ..Default::default()
        };
        self.engine.instances(filter).await
    }

    /// The main run of `instance`, with its steps.
    async fn main_run(&self, instance: &str) -> Result<Option<conductor::RunInfo>> {
        let runs = self.engine.runs(instance, 5).await?;
        match runs.into_iter().find(|run| run.flow == "main") {
            Some(run) => Ok(Some(self.engine.run(&run.id).await?)),
            None => Ok(None),
        }
    }

    /// Each file of `project` being connected, and each that ended in the
    /// last day, the latest first, as `by` may read them: those [`reads_whole`] lets.
    pub async fn list(&self, project: &str, by: &Principal) -> Result<Vec<Value>> {
        by.require("projects:read")?;
        let now = self.engine.journal().now_ms();
        let mut listed = Vec::new();
        let mut going = self.going(project).await?;
        going.sort_by_key(|one| std::cmp::Reverse(one.created));
        for one in going.iter().filter(|one| one.status.is_live() || now - one.updated < LISTED_FOR) {
            if reads_whole(&self.studio, one, by).await {
                listed.push(self.shown(one, false, by).await?);
            }
        }
        Ok(listed)
    }

    /// One, with what it read, what was proposed and what it came to: to
    /// whoever [`reads_whole`] lets, and as not there to anybody else.
    pub async fn show(&self, instance: &str, by: &Principal) -> Result<Value> {
        by.require("projects:read")?;
        let one = self.engine.instance(instance).await?;
        if one.behaviour.split('@').next() != Some(BLUEPRINT) || !reads_whole(&self.studio, &one, by).await {
            return Err(Error::not_found(format!("`{instance}` connects no file")));
        }
        self.shown(&one, true, by).await
    }

    async fn shown(&self, one: &conductor::InstanceInfo, whole: bool, by: &Principal) -> Result<Value> {
        let param = |name: &str| one.params.get(name).cloned().unwrap_or(Value::Null);
        let path = param("path").as_str().unwrap_or_default().to_string();
        let project = one.project.clone().unwrap_or_default();
        let run = self.main_run(&one.id).await?;
        let output = |key: &str| -> Option<Value> {
            let run = run.as_ref()?;
            run.steps
                .iter()
                .find(|step| step.step == key && step.status == conductor::StepStatus::Ok)
                .map(|step| step.output.clone())
        };
        let last = run.as_ref().and_then(|run| run.steps.last());
        // At its decision while the run's last step is `decided`: waiting in
        // it, being taken up again after a start, or having just heard a
        // decision that the next step has not begun on.
        let at_decision = run.as_ref().is_some_and(|run| run.status == RunStatus::Running)
            && last.is_some_and(|step| step.step == "decided");
        // A decision said is decided, whether or not the run has heard it
        // (said as the daemon stopped, and heard as it comes up again): it
        // waits for no second one, which its run would never hear.
        let said = match at_decision {
            true => self.said_of(&one.id).await?,
            false => None,
        };
        let heard = last.map(|step| step.status);
        let waits = at_decision
            && said.is_none()
            && !matches!(heard, Some(conductor::StepStatus::Ok | conductor::StepStatus::Failed));
        let stage = match run.as_ref().map(|run| run.status) {
            Some(RunStatus::Ok) => run
                .as_ref()
                .and_then(|run| run.outputs["came"].as_str().map(str::to_string))
                .unwrap_or_else(|| "loaded".into()),
            Some(RunStatus::Failed) => "failed".into(),
            Some(RunStatus::Cancelled) => "stopped".into(),
            _ if waits => "waiting".into(),
            _ if said.as_ref().is_some_and(|said| said["approved"] == json!(true)) => {
                stage_of("approved").into()
            }
            _ if said.is_some() => "declined".into(),
            // Its wait over with nothing said: past the time it waits.
            _ if at_decision && heard == Some(conductor::StepStatus::Ok) => "expired".into(),
            _ if at_decision => "failed".into(),
            _ => stage_of(last.map(|step| step.step.as_str()).unwrap_or("read")).into(),
        };
        let proposal = output("checked-2")
            .filter(|out| out["wrong"].as_array().is_some_and(Vec::is_empty))
            .or_else(|| output("checked").filter(|out| out["wrong"].as_array().is_some_and(Vec::is_empty)));
        let floor = output("floor");
        let turn = output("turn-2").or_else(|| output("turn"));
        let agent = turn
            .as_ref()
            .filter(|turn| turn["available"] == json!(true))
            .and_then(|turn| turn["slot"].as_str().map(str::to_string));
        let contract =
            proposal.as_ref().or(floor.as_ref()).map(|one| one["contract"].clone()).unwrap_or(Value::Null);
        let mut shown = json!({
            "instance": one.id,
            "project": project,
            "path": path,
            "stage": stage,
            "waits": waits,
            "by": one.principal.actor(),
            "asked": one.created,
            "updated": one.updated,
            "error": run.as_ref().and_then(|run| run.error.clone()),
            "pipeline": contract["name"],
            "table": contract["fills"],
            "agent": agent,
            "floor": proposal.is_none(),
            "came": run.as_ref().filter(|run| run.status == RunStatus::Ok).map(|run| run.outputs.clone()),
        });
        if whole {
            let mut read = output("read").unwrap_or(Value::Null);
            // The sample is the file's: shown only to whoever may read the file.
            if self.studio.projects.may_read_path(&project, &path, by).await.is_err() {
                read["sample"] = json!([]);
            }
            shown["read"] = read;
            shown["floor_text"] = floor.as_ref().map(|one| one["text"].clone()).unwrap_or(Value::Null);
            shown["text"] =
                proposal.as_ref().or(floor.as_ref()).map(|one| one["text"].clone()).unwrap_or(Value::Null);
            shown["changed"] = proposal.as_ref().map(|one| one["changed"].clone()).unwrap_or(json!([]));
            let mut wrong: Vec<Value> = ["checked", "checked-2"]
                .iter()
                .filter_map(|key| output(key))
                .flat_map(|out| out["wrong"].as_array().cloned().unwrap_or_default())
                .collect();
            // An agent that could not answer, which leaves the floor offered, said with why.
            let failed = run.iter().flat_map(|run| &run.steps).filter(|step| {
                (step.step == "turn" || step.step == "turn-2") && step.status == conductor::StepStatus::Failed
            });
            wrong.extend(failed.map(|step| {
                json!(format!("the agent could not answer: {}", step.error.as_deref().unwrap_or("it failed")))
            }));
            shown["wrong"] = json!(wrong);
        }
        Ok(shown)
    }

    /// Approves what `instance` proposed (`text`, as the person changed it,
    /// or as it was where it says nothing), or declines it with `why`: only
    /// the person who asked (or one who holds `admin`), and only while it
    /// waits, which it does not once a decision of it has been said. The
    /// text is checked as a proposal is, and refused in a sentence. Nothing
    /// is said until it is ([`Connects::say`]); whoever decides holds the
    /// connect ([`Deciding::hold`]) from here until it is said.
    pub async fn decide(
        &self,
        instance: &str,
        approve: bool,
        text: &str,
        why: &str,
        by: &Principal,
    ) -> Result<Decision> {
        if by.kind != PrincipalKind::User {
            return Err(Error::denied("what a file is made into is approved by a person, never by an agent"));
        }
        let one = self.engine.instance(instance).await?;
        if one.behaviour.split('@').next() != Some(BLUEPRINT) {
            return Err(Error::not_found(format!("`{instance}` connects no file")));
        }
        if one.principal.actor() != by.actor() && !by.can("admin") {
            return Err(Error::denied(format!(
                "it waits for {}, who asked for it: only they decide it",
                one.principal.name
            )));
        }
        let project = one.project.clone().unwrap_or_default();
        let shown = self.shown(&one, true, by).await?;
        if shown["waits"] != json!(true) {
            if let Some(said) = self.said_of(&one.id).await? {
                return Err(Error::conflict(format!(
                    "`{}` was {} already: a decision is made once",
                    shown["path"].as_str().unwrap_or_default(),
                    if said["approved"] == json!(true) { "approved" } else { "declined" }
                )));
            }
            return Err(Error::conflict(format!(
                "`{}` does not wait for a decision now: it is {}",
                shown["path"].as_str().unwrap_or_default(),
                shown["stage"].as_str().unwrap_or_default()
            )));
        }
        let mut contract = String::new();
        if approve {
            contract = match text.trim() {
                "" => shown["text"].as_str().unwrap_or_default().to_string(),
                said => said.to_string(),
            };
            let read: Read = serde_json::from_value(shown["read"].clone())
                .map_err(|error| Error::internal(error.to_string()))?;
            let floor = serde_json::from_value(self.floor_of(&one.id).await?)
                .map_err(|error| Error::internal(error.to_string()))?;
            let (tables, pipelines) = taken(&self.studio, &project, Some(&one.id), by).await?;
            let args = kernel::Fields::from_iter([("text".to_string(), json!(contract))]);
            let came = checked(&args, &read, &floor, &tables, &pipelines);
            if let Some(wrong) = came["wrong"].as_array().filter(|wrong| !wrong.is_empty()) {
                let said: Vec<String> = wrong.iter().filter_map(Value::as_str).map(str::to_string).collect();
                return Err(Error::invalid(format!("it is not approved: {}", said.join("; "))));
            }
            contract = came["text"].as_str().unwrap_or_default().to_string();
        }
        Ok(Decision {
            project,
            instance: one.id,
            approved: approve,
            contract,
            why: why.trim().to_string(),
            by: by.actor(),
        })
    }

    /// Says a decision [`Connects::decide`] checked, which the run that waits for it hears.
    pub async fn say(&self, decision: Decision) -> Result<Value> {
        let data = json!({
            "project": decision.project, "instance": decision.instance, "approved": decision.approved,
            "contract": decision.contract, "why": decision.why, "by": decision.by,
        });
        self.engine.journal().emit(DECIDED, Source::actor(decision.by.clone()), data).await?;
        Ok(
            json!({ "instance": decision.instance, "approved": decision.approved, "contract": decision.contract }),
        )
    }

    /// What was decided of `instance`, where a decision of it has been said:
    /// the first, which is what its run hears.
    async fn said_of(&self, instance: &str) -> Result<Option<Value>> {
        let query = EventQuery {
            topics: DECIDED.to_string(),
            newest_first: true,
            limit: LATEST_DECISIONS,
            ..Default::default()
        };
        let said = self.engine.journal().read_every(query).await?;
        Ok(said
            .iter()
            .rev()
            .find(|event| event.data["instance"] == json!(instance))
            .map(|event| event.data.clone()))
    }

    async fn floor_of(&self, instance: &str) -> Result<Value> {
        let run = self.main_run(instance).await?;
        let floor = run
            .and_then(|run| run.steps.into_iter().find(|step| step.step == "floor").map(|step| step.output));
        floor
            .map(|floor| floor["contract"].clone())
            .ok_or_else(|| Error::internal("it has no floor contract yet"))
    }
}
