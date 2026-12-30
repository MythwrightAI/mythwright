//! The fleets an upgrade left on what an earlier program ran, arranged again
//! as the daemon starts.
//!
//! A fleet whose stages are older than what this program needs of them, or
//! whose rows were saved and never reached its roles
//! ([`crate::followed::needs_refresh`]), has its arrangement applied again,
//! as whoever applied it and with no more than they hold. All are applied
//! before any is waited for, so a start waits for the slowest and not for
//! one after another (card 1841).
//!
//! **Asked first.** A run that fails half way does not put back the stages it
//! carried over before it failed. So what arranging takes of whoever holds
//! the fleet is asked before anything is applied ([`wanting`]): where they
//! hold too little, the fleet is passed over whole and stays on what it runs.
//!
//! **Said.** A fleet left so, or whose arranging failed, is said as an event
//! at every start it is so (`project.fleet_left`), and in its project's
//! channel once for each reason ([`NAMESPACE`]).
//!
//! A fleet whose project's work is stopped is passed over with nothing said,
//! and arranged once as that goes on ([`Left`]).

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use journal::Journal;
use kernel::{BoxFut, Principal, Source};
use runner::{AroundHold, Downgraded, Engine, ProcessFilter, ProcessInfo, RunStatus, Stands};
use serde_json::{Value, json};
use studio::Studio;

use crate::followed::{is, needs_refresh, older};

/// Why a fleet was last said in its channel to be left as it was, by its
/// project and its id: said again only for another reason, and forgotten
/// once the fleet is arranged.
pub const NAMESPACE: &str = "project.fleets.left";

/// What an arrangement says once it has arranged, which its holder has to be let say.
const ARRANGED: &str = "emit:fleet.arranged";

/// Arranges again every fleet that needs it, and waits for them all. Asked
/// as the daemon starts, once what was running has been taken up.
pub async fn take_up(engine: &Engine, journal: &Journal, studio: &Studio) {
    let left = Left {
        engine: engine.downgrade(),
        journal: journal.clone(),
        studio: studio.clone(),
        stopped: Arc::default(),
    };
    engine.on_hold(Arc::new(left.clone()));
    left.arrange(engine, None).await;
}

/// What a start passed over since its project's work is stopped, arranged as that goes on.
#[derive(Clone)]
struct Left {
    engine: Downgraded,
    journal: Journal,
    studio: Studio,
    /// The projects of those fleets.
    stopped: Arc<Mutex<BTreeSet<String>>>,
}

impl AroundHold for Left {
    fn ended(&self, _project: String) -> BoxFut<'static, Vec<String>> {
        Box::pin(async { Vec::new() })
    }

    fn goes_on(&self, project: String) -> BoxFut<'static, ()> {
        let left = self.clone();
        Box::pin(async move {
            let passed_over = left.stopped.lock().expect("fleets lock").remove(&project);
            if let Some(engine) = left.engine.upgrade().filter(|_| passed_over) {
                left.arrange(&engine, Some(project)).await;
            }
        })
    }
}

/// Why a fleet stays on what it ran, wholly or in part.
struct Why {
    /// In a sentence with no full stop, as it is kept and compared.
    says: String,
    /// The stages carried over before it failed, and those that were not. Nothing where it was passed over whole.
    stages: Option<(Vec<String>, Vec<String>)>,
}

impl Left {
    /// Arranges again the fleets of `project`, or of every project, that need it.
    async fn arrange(&self, engine: &Engine, project: Option<String>) {
        let live = ProcessFilter { project, live_only: true, limit: 100_000, ..ProcessFilter::default() };
        let Ok(instances) = engine.processes(live).await else { return };
        let said = self.journal.kv_list(NAMESPACE).await.unwrap_or_default();
        let said_of = |key: &str| said.iter().find(|(at, _)| at == key).map(|(_, why)| why);
        let mut applied = Vec::new();
        for one in instances.iter().filter(|one| is(one, behaviours::arrangement::NAME)) {
            let Some(project) = one.project.as_deref() else { continue };
            // Its fleet, which is what somebody applies again to have it act for them.
            let fleet = instances.iter().find(|above| Some(&above.id) == one.parent.as_ref()).unwrap_or(one);
            let key = format!("{project}/{}", fleet.id);
            let holder = engine.holder_now(one);
            if !needs_refresh(&self.studio, &instances, one, &holder).await {
                if said_of(&key).is_some() {
                    let _ = self.journal.kv_set(NAMESPACE, &key, &Value::Null).await;
                }
                continue;
            }
            if stopped(engine, project) {
                self.stopped.lock().expect("fleets lock").insert(project.to_string());
                continue;
            }
            if let Some(says) = wanting(engine, &self.studio, &instances, one, &holder).await {
                let why = Why { says, stages: None };
                self.say(engine, project, fleet, why, said_of(&key)).await;
                continue;
            }
            let again = engine.apply_again(&one.id, holder, true, false).await;
            applied.push((project, one, fleet, key, again));
        }
        for (project, one, fleet, key, again) in applied {
            let ended = match again {
                Ok(again) => match again.run {
                    Some(run) => engine.wait_run(&run).await.map(|run| (run.status, run.error)),
                    None => Ok((RunStatus::Ok, None)),
                },
                Err(why) => Err(why),
            };
            // A daemon that is stopping cut it short: the next start looks again.
            if engine.is_halting() {
                return;
            }
            let says = match ended {
                Ok((RunStatus::Ok, _)) => {
                    if said_of(&key).is_some() {
                        let _ = self.journal.kv_set(NAMESPACE, &key, &Value::Null).await;
                    }
                    continue;
                }
                Ok((status, error)) => error.unwrap_or_else(|| format!("its run ended {}", status.as_str())),
                Err(why) => why.message,
            };
            // Stopped meanwhile: no failure of its own, and looked at again as it goes on.
            if stopped(engine, project) {
                self.stopped.lock().expect("fleets lock").insert(project.to_string());
                continue;
            }
            let stages = stages(engine, &instances, one).await;
            let why = Why { says, stages: Some(stages) };
            self.say(engine, project, fleet, why, said_of(&key)).await;
        }
    }

    /// Says that `fleet` stays as it was: as an event, and in its project's channel where `said`, the reason last said
    /// there, is another.
    async fn say(&self, engine: &Engine, project: &str, fleet: &ProcessInfo, why: Why, said: Option<&Value>) {
        let cause = why.says.trim_end_matches('.').to_string();
        let apply = format!("`{} apply --process {} --force`", brand::CLI, fleet.id);
        let (body, moved, left) = match why.stages {
            None => (
                format!(
                    "The fleet of `{project}` was not arranged again after an upgrade, and goes on as it was: \
                     {cause}. Somebody who may do all of that, and holds `agents:write`, runs {apply}, and the \
                     fleet then acts for them."
                ),
                Vec::new(),
                Vec::new(),
            ),
            Some((moved, left)) => (
                format!(
                    "The fleet of `{project}` was being arranged again after an upgrade, and that failed: {cause}. \
                     Stages moved to this version, or moving once what they have in hand is done: {}. Stages not \
                     moved: {}. Once that is put right, somebody who \
                     holds `agents:write` runs {apply}, and the fleet then acts for them.",
                    listed(&moved),
                    listed(&left)
                ),
                moved,
                left,
            ),
        };
        let kept = json!({ "why": cause });
        let new = said != Some(&kept);
        let key = format!("{project}/{}", fleet.id);
        let data = json!({
            "project": project, "fleet": fleet.id, "why": cause, "moved": moved, "left": left, "says": body,
        });
        let source = Source::process(&fleet.id);
        let wrote = self
            .journal
            .write(move |writing| {
                if new {
                    writing.keep(NAMESPACE, &key, &kept)?;
                }
                writing.say("project.fleet_left", source, data)?;
                Ok(())
            })
            .await;
        if new && wrote.is_ok() {
            crate::retired::reported(engine, &self.studio, project, fleet, &body).await;
        }
    }
}

/// Whether nothing begins for `project` now, its work being stopped.
fn stopped(engine: &Engine, project: &str) -> bool {
    engine.hold_of(project).is_some_and(|hold| hold.stands != Stands::GoingOn)
}

/// What `holder` lacks of what arranging `arrangement` takes, in a sentence: to open its project and read its rows, to
/// begin each part the rows come to with what that part requires, and to say that it is arranged. Nothing where they
/// hold it all.
async fn wanting(
    engine: &Engine,
    studio: &Studio,
    instances: &[ProcessInfo],
    arrangement: &ProcessInfo,
    holder: &Principal,
) -> Option<String> {
    let project = arrangement.project.as_deref()?;
    let who = &holder.name;
    if !holder.opens(project) {
        return Some(format!("it acts for {who}, who no longer opens this project"));
    }
    let mut parts = vec![behaviours::arrangement::NAME];
    let roles = instances
        .iter()
        .any(|one| one.parent.as_ref() == Some(&arrangement.id) && is(one, behaviours::role::NAME));
    for table in ["agents", "stages"] {
        let rows = match studio.records.list(project, table, holder).await {
            Ok(rows) => rows,
            Err(why) => {
                return Some(format!("it acts for {who}, who could not read `{table}`: {}", why.message));
            }
        };
        if table == "agents" {
            if roles || !rows.is_empty() {
                parts.extend([behaviours::role::NAME, crate::byhand::TEXT]);
            }
            continue;
        }
        for row in rows {
            parts.push(behaviours::pool::NAME);
            // As the arrangement reads the cell (`stages_asked`).
            parts.push(match row.data.get("does").and_then(Value::as_str).unwrap_or_default() {
                "work" => behaviours::working::NAME,
                "" | "review" => behaviours::reviewing::NAME,
                _ => behaviours::planning::NAME,
            });
        }
    }
    let mut lacks = Vec::new();
    for part in parts {
        if !holder.may_apply(part) {
            lacks.push(kernel::principal::run_scope(part));
        }
        let requires = engine.behaviour_meta(part).map(|meta| meta.requires).unwrap_or_default();
        lacks.extend(requires.into_iter().filter(|scope| !holder.can(scope)));
    }
    if !holder.can(ARRANGED) {
        lacks.push(ARRANGED.to_string());
    }
    let lacks: BTreeSet<String> = lacks.into_iter().collect();
    let lacks: Vec<String> = lacks.into_iter().collect();
    (!lacks.is_empty())
        .then(|| format!("it acts for {who}, who does not hold all that takes ({})", listed(&lacks)))
}

/// How many of a stage's latest runs are looked through for the one that carries it over.
const LATEST: usize = 50;

/// Which of the older stages `arrangement` had among `instances` run another version now, or are being carried over to
/// it, and which are neither, each by what its row is called. One being carried over takes the text once what its
/// handlers have in hand is done, which a start does not wait for.
async fn stages(
    engine: &Engine,
    instances: &[ProcessInfo],
    arrangement: &ProcessInfo,
) -> (Vec<String>, Vec<String>) {
    let (mut moved, mut left) = (Vec::new(), Vec::new());
    for was in instances.iter().filter(|one| one.parent.as_ref() == Some(&arrangement.id) && older(one)) {
        // The run that carries it over is there from when it was asked for, and ends once the text is taken: asked
        // first, so that one ending in between is found moved.
        let runs = engine.runs(&was.id, LATEST).await.unwrap_or_default();
        let moving = runs.iter().any(|run| run.flow == "on_update" && run.status == RunStatus::Running);
        let Ok(is) = engine.process(&was.id).await else { continue };
        let row = was.params.get("row");
        let title = row.and_then(|row| row["title"].as_str()).unwrap_or(&was.key).to_string();
        match moving || is.behaviour != was.behaviour {
            true => moved.push(title),
            false => left.push(title),
        }
    }
    (moved, left)
}

fn listed(names: &[String]) -> String {
    match names.is_empty() {
        true => "none".to_string(),
        false => names.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", "),
    }
}
