//! The door to smart connect ([`Connects`]): a person asks for a file of
//! a project to be made a table, sees how each asked for is going and
//! what it proposes, and approves the proposal, as it is or changed, or
//! declines it. What is done is `std/connect`'s, applied as whoever asked;
//! the door checks who may and says the decision, which that run waits for.
//!
//! The project is said in a query, in a body or by an instance's id, none of
//! which the layer before the routes reads (`api::doors`). So each of these
//! asks here, before anything else is said of it, whether whoever asks opens
//! the project (decision 0012): where they do not, they are answered as of a
//! project, or a connect, that is not there.

use std::collections::HashMap;
use std::sync::Arc;

use journal::EventQuery;
use kernel::{Error, Principal, PrincipalKind, Result, Source};
use runner::{Apply, Engine, ProcessFilter, RunStatus};
use serde_json::{Value, json};
use studio::Studio;
use typed::contract;
use typed::guessed::Read;

use crate::actions::{Against, checked, reading, taken};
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
        "read" | "floor" | "contract" | "shape" => "reading",
        "asks" | "turn" | "checked" | "asks-2" | "turn-2" | "checked-2" | "shown" | "waits" => "proposing",
        "decided" | "allowed" | "guarded" => "waiting",
        "approved" | "table" | "reshaped" => "making",
        "plan" | "wrote" | "removed" | "done" | "shown-changes" | "waits-changes" | "shown-removals"
        | "waits-removals" => "syncing",
        _ => "loading",
    }
}

/// The steps a run waits at for whoever asked, and what each asks of them:
/// a contract (a table's, or a round's next version), a round's changes (its
/// pipeline approving every one), or a round's removals (past its guard);
/// each with the step that says it waits, after which an answer is heard,
/// and the one that tells whoever asked in their inbox.
const WAITS: [(&str, &str, &str, &str); 3] = [
    ("decided", "shown", "waits", "contract"),
    ("allowed", "shown-changes", "waits-changes", "changes"),
    ("guarded", "shown-removals", "waits-removals", "removals"),
];

/// Whether `who` may read what connecting a file gave (a run of
/// `std/connect`): what it read of the file, what an agent proposed, the
/// rows it loaded and why it failed. Whoever opens its project and may read
/// the file, and of them the person who asked, and whoever may read records
/// and the table it made, which is kept as private as the file; nobody else,
/// whoever may read runs: a key of whoever asked that may not read the file
/// neither, nor whoever asked once they no longer open the project.
/// Any other run is not a file's connecting.
pub async fn reads_whole(studio: &Studio, one: &runner::ProcessInfo, who: &Principal) -> bool {
    if one.behaviour.split('@').next() != Some(BLUEPRINT) {
        return true;
    }
    let project = one.project.as_deref().unwrap_or_default();
    if !who.opens(project) {
        return false;
    }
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
    pub async fn hold(&self, process: &str) -> tokio::sync::OwnedMutexGuard<()> {
        let one = {
            let mut held = self.held.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            held.retain(|_, one| Arc::strong_count(one) > 1);
            held.entry(process.to_string()).or_default().clone()
        };
        one.lock_owned().await
    }
}

/// What a person decided of a proposal, checked and not yet said.
#[derive(Clone, Debug)]
pub struct Decision {
    pub project: String,
    pub process: String,
    pub approved: bool,
    /// The contract approved, as TOML; nothing where it was declined.
    pub contract: String,
    pub why: String,
    pub by: String,
    /// Which of its waits it answers: `contract`, `changes` or `removals`.
    pub asks: String,
}

/// Why a second answer to a wait is refused, in a sentence: an answer is given once.
fn answered(path: &str, asks: &str, approved: bool) -> String {
    let what = match (asks, approved) {
        ("removals", true) => format!("the rows `{path}` has not got were let go already"),
        ("removals", false) => format!("the rows `{path}` has not got were kept already"),
        ("changes", yes) => {
            format!("the round of `{path}` was {} already", if yes { "approved" } else { "declined" })
        }
        (_, yes) => format!("`{path}` was {} already", if yes { "approved" } else { "declined" }),
    };
    format!("{what}: a decision is made once")
}

#[derive(Clone)]
pub struct Connects {
    pub(crate) studio: Studio,
    pub(crate) engine: Engine,
}

impl Connects {
    pub fn new(studio: &Studio, engine: &Engine) -> Connects {
        Connects { studio: studio.clone(), engine: engine.clone() }
    }

    /// Asks for the file at `path` of `project` to be made a table, as
    /// `by`: read first, so that a file that cannot be is refused now, in
    /// a sentence. `names_only` sends the agent no sample; `when` is when
    /// it is read again to keep it in sync (`asked`, `every 1h`, `at 02:00
    /// Europe/Zagreb`, `watch`), nothing to connect it once; `agent` names
    /// the agent asked, whichever is free where it names none.
    pub async fn ask(
        &self,
        project: &str,
        path: &str,
        (names_only, when): (bool, &str),
        agent: &str,
        by: &Principal,
    ) -> Result<Value> {
        let when = when.trim();
        let sync = !when.is_empty() && when != "once";
        if sync {
            typed::when::of_file(when).map_err(Error::invalid)?;
        }
        Connects::may_ask(by)?;
        // Before the file is looked for: which files a project has is its own to say.
        if !by.opens(project) {
            return Err(Error::not_found(format!("there is no project `{project}`")));
        }
        self.studio.projects.get(project).await?;
        let path = path.trim().trim_start_matches("./").to_string();
        let read = reading(&self.studio, project, &path, (names_only, false), by).await?;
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
        asked.params.insert("sync".into(), json!(sync));
        if sync {
            asked.params.insert("when".into(), json!(when));
        }
        let applied = self.engine.apply(asked).await?;
        Ok(json!({ "instance": applied.instance, "run": applied.run, "path": path, "rows": read.read.rows }))
    }

    /// Whether `by` may ask for a file to be connected at all, whatever file it is: asked first, by a door that has
    /// something else to refuse as well (the agent named, which nothing here can see).
    pub fn may_ask(by: &Principal) -> Result<()> {
        if by.kind != PrincipalKind::User {
            return Err(Error::denied(
                "a file is connected for a person, who approves what it makes: ask as one",
            ));
        }
        ["blueprints:run", "records:write", "projects:write"].iter().try_for_each(|scope| by.require(scope))
    }

    /// [`Connects::ask`] of what a request says: `{ "project", "path", "names_only", "agent", "sync", "when" }`
    /// (`sync` with no `when` is synced each time somebody asks).
    pub async fn asked(&self, body: &Value, by: &Principal) -> Result<Value> {
        let said = |key: &str| body.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let flag = |key: &str| body.get(key).and_then(Value::as_bool).unwrap_or(false);
        let when = match (flag("sync"), said("when").trim()) {
            (false, _) => String::new(),
            (true, "") => "asked".into(),
            (true, when) => when.to_string(),
        };
        self.ask(&said("project"), &said("path"), (flag("names_only"), &when), &said("agent"), by).await
    }

    /// [`Connects::decide`] of what a request says: `{ "approve": true, "contract": "<TOML, as changed>" }`, or
    /// `{ "decline": true, "why": "..." }`.
    pub async fn decided(&self, process: &str, body: &Value, by: &Principal) -> Result<Decision> {
        let said = |key: &str| body.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let approve = body.get("approve").and_then(Value::as_bool).unwrap_or(false);
        self.decide(process, approve, &said("contract"), &said("why"), by).await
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

    pub(crate) async fn going(&self, project: &str) -> Result<Vec<runner::ProcessInfo>> {
        let filter = ProcessFilter {
            project: Some(project.to_string()),
            behaviour: Some(BLUEPRINT.into()),
            limit: MOST_LISTED,
            ..Default::default()
        };
        self.engine.processes(filter).await
    }

    /// The main run of `instance`, with its steps.
    async fn main_run(&self, process: &str) -> Result<Option<runner::RunInfo>> {
        let runs = self.engine.runs(process, 5).await?;
        match runs.into_iter().find(|run| run.flow == "main") {
            Some(run) => Ok(Some(self.engine.run(&run.id).await?)),
            None => Ok(None),
        }
    }

    /// Whether `one`, which has not ended, connects the file at `path` and is keeping the pipeline of row `id` of it.
    /// Known by its step `kept`, and not by the file alone: it may wait days for a person before that, and a pipeline
    /// set up by hand on the same file meanwhile waits for none of it. From the step's beginning, since the row it
    /// writes is heard before the step is written as done; once it is done, by the row it gave. And only while its run
    /// goes on: that over, what it read is known, whether or not it is said yet that it has ended.
    pub(crate) async fn keeps(&self, one: &runner::ProcessInfo, id: &str, path: &str) -> Result<bool> {
        let said = |key: &str| one.params.get(key).and_then(Value::as_str).unwrap_or_default();
        if !said("pipeline").is_empty() || said("path") != path {
            return Ok(false);
        }
        let run = self.main_run(&one.id).await?.filter(|run| run.status == RunStatus::Running);
        let kept = run.as_ref().and_then(|run| run.steps.iter().find(|step| step.step == "kept"));
        Ok(kept.is_some_and(|kept| match kept.status {
            runner::StepStatus::Running => true,
            runner::StepStatus::Ok => kept.output["id"] == json!(id),
            _ => false,
        }))
    }

    /// Each file of `project` being connected, and each that ended in the
    /// last day, the latest first, as `by` may read them: those [`reads_whole`] lets. Of a project they do not open
    /// there is none, as of one nobody has, and none is looked for.
    pub async fn list(&self, project: &str, by: &Principal) -> Result<Vec<Value>> {
        by.require("projects:read")?;
        if !by.opens(project) {
            return Ok(Vec::new());
        }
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
    /// whoever [`reads_whole`] lets, and as not there to anybody else: to
    /// whoever does not open its project, as an instance nobody has.
    pub async fn show(&self, instance: &str, by: &Principal) -> Result<Value> {
        by.require("projects:read")?;
        let one = self.engine.process_for(instance, by).await?;
        if one.behaviour.split('@').next() != Some(BLUEPRINT) || !reads_whole(&self.studio, &one, by).await {
            return Err(Error::not_found(format!("`{instance}` connects no file")));
        }
        self.shown(&one, true, by).await
    }

    async fn shown(&self, one: &runner::ProcessInfo, whole: bool, by: &Principal) -> Result<Value> {
        let param = |name: &str| one.params.get(name).cloned().unwrap_or(Value::Null);
        let path = param("path").as_str().unwrap_or_default().to_string();
        let project = one.project.clone().unwrap_or_default();
        let run = self.main_run(&one.id).await?;
        let output = |key: &str| -> Option<Value> {
            let run = run.as_ref()?;
            run.steps
                .iter()
                .find(|step| step.step == key && step.status == runner::StepStatus::Ok)
                .map(|step| step.output.clone())
        };
        let last = run.as_ref().and_then(|run| run.steps.last());
        // At a wait while the run's last step is the one that says it waits, the line in the inbox, or the
        // wait itself: from where it says so the wait hears an answer (what is said after it), so one given
        // before the wait begins, while it is taken up after a start, or just heard before the next step
        // begins on it, is its answer.
        let at = run.as_ref().filter(|run| run.status == RunStatus::Running).and_then(|_| {
            let last = last?;
            WAITS.iter().find(|(key, shown, told, _)| [*key, *shown, *told].contains(&last.step.as_str()))
        });
        // An answer said is the answer, whether or not the run has heard it (said as the daemon stopped, and
        // heard as it comes up again): it waits for no second one, which its run would never hear.
        let said = match at {
            Some((_, _, _, asks)) => self.said_of(&one.id, asks).await?,
            None => None,
        };
        let heard =
            at.and(last).filter(|step| at.is_some_and(|(key, ..)| step.step == *key)).map(|step| step.status);
        let waits = at.is_some()
            && said.is_none()
            && !matches!(heard, Some(runner::StepStatus::Ok | runner::StepStatus::Failed));
        let asks = at.filter(|_| waits).map(|(_, _, _, asks)| *asks);
        let stage = match run.as_ref().map(|run| run.status) {
            Some(RunStatus::Ok) => run
                .as_ref()
                .and_then(|run| run.outputs["came"].as_str().map(str::to_string))
                .unwrap_or_else(|| "loaded".into()),
            Some(RunStatus::Failed) => "failed".into(),
            Some(RunStatus::Cancelled) => "stopped".into(),
            _ if waits => "waiting".into(),
            // Answered: a contract approved is made, and declined is the end of it; a round's changes and
            // removals approved are written, its changes declined are the end of it, its removals declined
            // leave them, and it goes on.
            _ if said.is_some() => match (
                at.map(|(.., asks)| *asks),
                said.as_ref().is_some_and(|said| said["approved"] == json!(true)),
            ) {
                (Some("contract"), true) => stage_of("approved").into(),
                (Some("removals"), _) | (Some("changes"), true) => "syncing".into(),
                _ => "declined".into(),
            },
            // Its wait over with nothing said: past the time it waits.
            _ if heard == Some(runner::StepStatus::Ok) => "expired".into(),
            _ if heard.is_some() => "failed".into(),
            _ => stage_of(last.map(|step| step.step.as_str()).unwrap_or("read")).into(),
        };
        let proposal = output("checked-2")
            .filter(|out| out["wrong"].as_array().is_some_and(Vec::is_empty))
            .or_else(|| output("checked").filter(|out| out["wrong"].as_array().is_some_and(Vec::is_empty)));
        // A round's floor is the next version its file's shape changing came to.
        let floor = output("floor").or_else(|| output("shape").filter(|shape| !shape["contract"].is_null()));
        let round = param("pipeline").as_str().is_some_and(|pipeline| !pipeline.is_empty());
        let turn = output("turn-2").or_else(|| output("turn"));
        let agent = turn
            .as_ref()
            .filter(|turn| turn["available"] == json!(true))
            .and_then(|turn| turn["slot"].as_str().map(str::to_string));
        // A round's pipeline and table are its contract in force's, until it proposes another version.
        let contract = proposal
            .as_ref()
            .or(floor.as_ref())
            .or(output("contract").as_ref())
            .map(|one| one["contract"].clone())
            .unwrap_or(Value::Null);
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
            "asks": asks,
            "answering": at.map(|(.., asks)| *asks),
            "round": round,
            "pipeline_id": param("pipeline"),
            "sync": param("sync").as_bool().unwrap_or(round),
            // Kept in sync, when it is read again; a round, what began it and why late where it was.
            "when": param("when"),
            "began": param("began"),
            "late": param("late"),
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
                (step.step == "turn" || step.step == "turn-2") && step.status == runner::StepStatus::Failed
            });
            wrong.extend(failed.map(|step| {
                json!(format!("the agent could not answer: {}", step.error.as_deref().unwrap_or("it failed")))
            }));
            shown["wrong"] = json!(wrong);
            // A round: what changed of the file's shape, the version in force, and what it is to write.
            if round {
                shown["reshaped"] =
                    output("shape").map(|shape| shape["changed"].clone()).unwrap_or(json!([]));
                let was = output("contract").map(|got| got["contract"].clone()).unwrap_or(Value::Null);
                shown["was_text"] = output("contract").map(|got| got["text"].clone()).unwrap_or(Value::Null);
                if let (Some(proposal), Ok(was)) = (proposal.as_ref(), serde_json::from_value(was)) {
                    let now = serde_json::from_value(proposal["contract"].clone()).unwrap_or_default();
                    shown["changed"] = json!(typed::guessed::changed(&was, &now));
                }
                shown["plan"] = output("plan").unwrap_or(Value::Null);
            }
        }
        Ok(shown)
    }

    /// Approves what `instance` proposed (`text`, as the person changed it,
    /// or as it was where it says nothing), or declines it with `why`: only
    /// the person who asked (or one who holds `admin`), while they open its
    /// project (to anybody else there is no such instance), and only while it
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
        let one = self.engine.process_for(instance, by).await?;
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
            // What it answered last: at the wait it is at, else the latest of its waits answered.
            let path = shown["path"].as_str().unwrap_or_default();
            let at: Vec<&str> = match shown["answering"].as_str() {
                Some(asks) => vec![asks],
                None => WAITS.iter().rev().map(|(.., asks)| *asks).collect(),
            };
            for asks in at {
                if let Some(said) = self.said_of(&one.id, asks).await? {
                    return Err(Error::conflict(answered(path, asks, said["approved"] == json!(true))));
                }
            }
            return Err(Error::conflict(format!(
                "`{}` does not wait for a decision now: it is {}",
                shown["path"].as_str().unwrap_or_default(),
                shown["stage"].as_str().unwrap_or_default()
            )));
        }
        let mut contract = String::new();
        // A round's changes and removals are approved or declined as they are: there is no contract to them.
        if approve && shown["asks"] == json!("contract") {
            contract = match text.trim() {
                "" => shown["text"].as_str().unwrap_or_default().to_string(),
                said => said.to_string(),
            };
            let read: Read = serde_json::from_value(shown["read"].clone())
                .map_err(|error| Error::internal(error.to_string()))?;
            let floor = serde_json::from_value(self.floor_of(&one.id).await?)
                .map_err(|error| Error::internal(error.to_string()))?;
            let args = kernel::Fields::from_iter([("text".to_string(), json!(contract))]);
            let was: Option<contract::Contract> = self
                .step_of(&one.id, "contract")
                .await?
                .and_then(|got| serde_json::from_value(got["contract"].clone()).ok());
            let came = match &was {
                Some(was) => {
                    let table =
                        self.studio.collections.get(&project, &kernel::text::slug(&was.fills)).await?;
                    checked(&args, &read, &floor, Against::Next(was, &table.fields))
                }
                None => {
                    let (tables, pipelines) = taken(&self.studio, &project, Some(&one.id), by).await?;
                    checked(&args, &read, &floor, Against::New(&tables, &pipelines))
                }
            };
            if let Some(wrong) = came["wrong"].as_array().filter(|wrong| !wrong.is_empty()) {
                let said: Vec<String> = wrong.iter().filter_map(Value::as_str).map(str::to_string).collect();
                return Err(Error::invalid(format!("it is not approved: {}", said.join("; "))));
            }
            contract = came["text"].as_str().unwrap_or_default().to_string();
        }
        Ok(Decision {
            project,
            process: one.id,
            approved: approve,
            contract,
            why: why.trim().to_string(),
            by: by.actor(),
            asks: shown["asks"].as_str().unwrap_or("contract").to_string(),
        })
    }

    /// Says a decision [`Connects::decide`] checked, which the run that waits for it hears.
    pub async fn say(&self, decision: Decision) -> Result<Value> {
        let data = json!({
            "project": decision.project, "instance": decision.process, "approved": decision.approved,
            "contract": decision.contract, "why": decision.why, "by": decision.by, "asks": decision.asks,
        });
        self.engine.journal().emit(DECIDED, Source::actor(decision.by.clone()), data).await?;
        Ok(
            json!({ "instance": decision.process, "approved": decision.approved, "contract": decision.contract }),
        )
    }

    /// What was answered of `instance` at its wait that `asks` (a contract, a
    /// round's changes or its removals), where an answer has been said: the
    /// first, which is what its run hears. An answer from before waits were
    /// told apart says nothing of what it answers, and answers a contract.
    async fn said_of(&self, process: &str, asks: &str) -> Result<Option<Value>> {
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
            .find(|event| {
                event.data["instance"] == json!(process)
                    && event.data["asks"].as_str().unwrap_or("contract") == asks
            })
            .map(|event| event.data.clone()))
    }

    /// What the step `key` of the main run of `instance` gave, where it ended.
    async fn step_of(&self, process: &str, key: &str) -> Result<Option<Value>> {
        let run = self.main_run(process).await?;
        Ok(run.and_then(|run| {
            run.steps
                .into_iter()
                .find(|step| step.step == key && step.status == runner::StepStatus::Ok)
                .map(|step| step.output)
        }))
    }

    /// The floor a proposal was made beside: a table's, or a round's next version.
    async fn floor_of(&self, process: &str) -> Result<Value> {
        let floor = match self.step_of(process, "floor").await? {
            Some(floor) => Some(floor),
            None => self.step_of(process, "shape").await?,
        };
        floor
            .map(|floor| floor["contract"].clone())
            .filter(|floor| !floor.is_null())
            .ok_or_else(|| Error::internal("it has no floor contract yet"))
    }
}
