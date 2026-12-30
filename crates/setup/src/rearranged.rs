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
//! **What is not said.** Why a run failed can say what a private table
//! holds, and what a key lacks says something of the key, while everybody of
//! the project hears both. So neither is said: a failure names its run, which
//! says why to whoever may read it, as a conductor's word of one does.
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
/// project and its id: a fingerprint of the reason, and never its words. Said
/// again only for another reason, and forgotten once the fleet is arranged.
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

    /// Answers at once: until it has, the project is still going on, and a stop pressed meanwhile waits for that.
    fn goes_on(&self, project: String) -> BoxFut<'static, ()> {
        if let Some(engine) = self.engine.upgrade() {
            self.went_on(&engine, project);
        }
        Box::pin(async {})
    }
}

/// Why a fleet stays on what it ran, wholly or in part. `words` go into the fingerprint and are said to nobody.
enum Why {
    /// It was passed over whole, for what `says` says.
    PassedOver { says: String, words: String },
    /// Applying it again was refused, and no run began.
    Refused { words: String },
    /// Its run failed, with the stages carried over before that, and those that were not.
    Failed { run: String, words: String, moved: Vec<String>, left: Vec<String> },
}

impl Left {
    /// `project`'s work goes on: what was passed over of it is arranged, in a task that ends as the daemon does.
    fn went_on(&self, engine: &Engine, project: String) {
        if !self.stopped.lock().expect("fleets lock").remove(&project) {
            return;
        }
        let (left, at) = (self.clone(), engine.clone());
        engine.spawn(async move { left.arrange(&at, Some(project)).await });
    }

    /// Keeps `project`, whose work is stopped, to be arranged as that goes on. Where it went on just before this was
    /// kept, nothing would find it any more, and it is arranged now.
    fn passed_over(&self, engine: &Engine, project: &str) {
        self.stopped.lock().expect("fleets lock").insert(project.to_string());
        if !stopped(engine, project) {
            self.went_on(engine, project.to_string());
        }
    }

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
                self.passed_over(engine, project);
                continue;
            }
            if let Some(why) = wanting(engine, &self.studio, &instances, one, &holder).await {
                self.say(engine, project, fleet, why, said_of(&key)).await;
                continue;
            }
            match engine.apply_again(&one.id, holder, true, false).await {
                Ok(again) => applied.push((project, one, fleet, key, again.run)),
                // Stopped meanwhile: no refusal of its own. Asked here and not once the others are done, by when its
                // work may have gone on and found nothing kept.
                Err(_) if stopped(engine, project) => self.passed_over(engine, project),
                Err(why) => {
                    self.say(engine, project, fleet, Why::Refused { words: why.message }, said_of(&key))
                        .await;
                }
            }
        }
        for (project, one, fleet, key, run) in applied {
            let ended = match &run {
                Some(run) => engine.wait_run(run).await.map(|run| (run.status, run.error)),
                None => Ok((RunStatus::Ok, None)),
            };
            // A daemon that is stopping cut it short: the next start looks again.
            if engine.is_halting() {
                return;
            }
            let words = match ended {
                Ok((RunStatus::Ok, _)) => {
                    if said_of(&key).is_some() {
                        let _ = self.journal.kv_set(NAMESPACE, &key, &Value::Null).await;
                    }
                    continue;
                }
                Ok((status, error)) => error.unwrap_or_else(|| status.as_str().to_string()),
                Err(why) => why.message,
            };
            // Stopped meanwhile: no failure of its own, and looked at again as it goes on.
            if stopped(engine, project) {
                self.passed_over(engine, project);
                continue;
            }
            let run = run.unwrap_or_default();
            let (moved, left) = stages(engine, &instances, one).await;
            // The run is another at every start, which is no other reason.
            let why = Why::Failed { words: words.replace(&run, ""), run, moved, left };
            self.say(engine, project, fleet, why, said_of(&key)).await;
        }
    }

    /// Says that `fleet` stays as it was: in its project's channel where `said`, the reason last said there, is
    /// another, and as an event.
    async fn say(&self, engine: &Engine, project: &str, fleet: &ProcessInfo, why: Why, said: Option<&Value>) {
        // A daemon that is stopping refuses what it would have done: the next start looks again.
        if engine.is_halting() {
            return;
        }
        let apply = format!("`{} apply --process {} --force`", brand::CLI, fleet.id);
        let mut data = json!({ "project": project, "fleet": fleet.id, "moved": [], "left": [] });
        let (says, body, reason) = match why {
            Why::PassedOver { says, words } => {
                let body = format!(
                    "The fleet of `{project}` was not arranged again after an upgrade, and goes on as it was: \
                     {says}. Somebody who may do all of that, which takes `agents:write` of anybody, runs {apply}, \
                     and the fleet then acts for them."
                );
                (says, body, format!("passed over: {words}"))
            }
            Why::Refused { words } => {
                let body = format!(
                    "Arranging the fleet of `{project}` again after an upgrade was refused before it began, and the \
                     fleet goes on as it was. Somebody who holds `agents:write` runs {apply}: refused again, it \
                     says why to them, and otherwise the fleet then acts for them."
                );
                ("arranging it was refused before it began".to_string(), body, format!("refused: {words}"))
            }
            Why::Failed { run, words, moved, left } => {
                let body = format!(
                    "The fleet of `{project}` was being arranged again after an upgrade, and that failed: \
                     `{} run {run}` says why. Stages moved to this version, or moving once what they have in hand \
                     is done: {}. Stages not moved: {}. Once that is put right, somebody who holds `agents:write` \
                     runs {apply}, and the fleet then acts for them.",
                    brand::CLI,
                    listed(&moved),
                    listed(&left)
                );
                data["run"] = json!(run);
                data["moved"] = json!(moved);
                data["left"] = json!(left);
                ("its arranging failed".to_string(), body, format!("failed: {words}"))
            }
        };
        data["why"] = json!(says);
        data["says"] = json!(body);
        let kept = json!({ "why": kernel::text::revision(&reason) });
        // Posted before it is kept, and kept only where it was posted: cut off between the two it is said twice, where
        // the other way round it never would be.
        let posted = said != Some(&kept)
            && crate::retired::reported(engine, &self.studio, project, fleet, &body).await;
        let (key, source) = (format!("{project}/{}", fleet.id), Source::process(&fleet.id));
        let _ = self
            .journal
            .write(move |writing| {
                if posted {
                    writing.keep(NAMESPACE, &key, &kept)?;
                }
                writing.say("project.fleet_left", source, data)?;
                Ok(())
            })
            .await;
    }
}

/// Whether nothing begins for `project` now, its work being stopped.
fn stopped(engine: &Engine, project: &str) -> bool {
    engine.hold_of(project).is_some_and(|hold| hold.stands != Stands::GoingOn)
}

/// Whether `holder` lacks something of what arranging `arrangement` takes: to open its project and read its rows, to
/// begin each part the rows come to with what that part requires, and to say that it is arranged. Nothing where they
/// hold it all; what they lack is in the words, which are not said.
async fn wanting(
    engine: &Engine,
    studio: &Studio,
    instances: &[ProcessInfo],
    arrangement: &ProcessInfo,
    holder: &Principal,
) -> Option<Why> {
    let project = arrangement.project.as_deref()?;
    let who = &holder.name;
    let may_not = |words: String| Why::PassedOver {
        says: format!("it acts for `{who}`, who may not do all that arranging takes now"),
        words,
    };
    if !holder.opens(project) {
        return Some(may_not("the project is not opened".to_string()));
    }
    let mut parts = vec![behaviours::arrangement::NAME];
    let roles = instances
        .iter()
        .any(|one| one.parent.as_ref() == Some(&arrangement.id) && is(one, behaviours::role::NAME));
    for table in ["agents", "stages"] {
        let rows = match studio.records.list(project, table, holder).await {
            Ok(rows) => rows,
            Err(why) => {
                return Some(Why::PassedOver {
                    says: format!("it acts for `{who}`, and its rows in `{table}` could not be read"),
                    words: format!("{table}: {}", why.message),
                });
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
    (!lacks.is_empty()).then(|| may_not(listed(&lacks)))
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
