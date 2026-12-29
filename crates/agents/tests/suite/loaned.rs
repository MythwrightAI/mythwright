//! What an agent activates where the instance that brings it up holds
//! rights it was lent for what ships alone (`Engine::SHIPPED_ONLY`): the
//! limit goes down to each, however it is started, and goes with a
//! takeover by somebody who holds the right.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use behaviour::{Behaviour, Behaviours, Failed, Hears, Meta, Setting};
use runner::{Applied, Apply, Engine, InstanceStatus, ProcessFilter, ProcessInfo, RunInfo, RunStatus};
use serde_json::{Value, json};

use crate::plan::{Planned, plan_taking, step as step_of};
use crate::{Rig, ada, soon};

/// What the suite's plans are found by, and before them every version of
/// what a test says there is, the newest first: each with whether somebody
/// loaded it, which the limit refuses.
#[derive(Default)]
pub struct Found {
    pub planned: Arc<Planned>,
    versions: Mutex<Vec<(bool, Arc<dyn Behaviour>)>>,
}

impl Found {
    fn version(&self, name: &str, version: Option<&str>) -> Option<(bool, Arc<dyn Behaviour>)> {
        let versions = self.versions.lock().unwrap();
        versions.iter().rev().find(|(_, one)| is(one.meta(), name, version)).cloned()
    }
}

impl Behaviours for Found {
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        self.version(name, version).map_or_else(|| self.planned.find(name, version), |(_, one)| Ok(one))
    }

    fn loaded(&self, name: &str, version: &str) -> bool {
        self.version(name, Some(version)).is_some_and(|(loaded, _)| loaded)
    }
}

fn is(meta: &Meta, name: &str, version: Option<&str>) -> bool {
    meta.name == name && version.is_none_or(|version| meta.version == version)
}

/// A blueprint an agent may activate: it is handed `slot`, and stands.
struct Noted(Meta);

impl Behaviour for Noted {
    fn meta(&self) -> &Meta {
        &self.0
    }

    fn next(&self, _: &Value) -> Result<Value, Failed> {
        Ok(json!({ "end": "ok", "said": {} }))
    }
}

fn noted(name: &str, version: &str) -> Arc<dyn Behaviour> {
    let slot = Setting {
        name: "slot".into(),
        kind: "text".into(),
        default: Some(json!("")),
        sentence: String::new(),
        label: String::new(),
        choices: Vec::new(),
        optional: false,
        offers: None,
        offers_in: Vec::new(),
        words: Default::default(),
    };
    Arc::new(Noted(Meta {
        name: name.into(),
        version: version.into(),
        takes: vec![slot],
        hears: vec![Hears { on: "test.noted".into(), ..Hears::default() }],
        ends: vec!["ok".into()],
        ..Meta::default()
    }))
}

const SHIPS: &str = "test/noted";
const MINE: &str = "test/mine";
const LIMIT: &str = Engine::SHIPPED_ONLY;

/// A project, and `test/noted`, which ships.
async fn shop() -> Rig {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    rig.studio.channels.create("shop", Some("shop"), "", &ada()).await.unwrap();
    ships(&rig, "1");
    rig
}

/// `version` of `test/noted` comes with the program.
fn ships(rig: &Rig, version: &str) {
    rig.found.versions.lock().unwrap().push((false, noted(SHIPS, version)));
}

/// Somebody loads `version` of `name`.
fn loads(rig: &Rig, name: &str, version: &str) {
    rig.found.versions.lock().unwrap().push((true, noted(name, version)));
}

/// What brings `builder` up, telling it `told` and activating `activates`,
/// under the limit where it is `limited`: how its steps came out.
async fn brought(rig: &Rig, limited: bool, told: &str, activates: &[&str]) -> (Applied, RunInfo) {
    let with = json!({
        "name": "builder", "adapter": "fake", "instructions": "${params.told}", "activates": "${params.activates}",
    });
    let takes = [("told", json!("")), ("activates", json!([]))];
    let crew = plan_taking("crew", &takes, vec![step_of("hire", "agent.ensure", with)], json!({}));
    let name = crew.named();
    rig.found.planned.add(crew);
    let mut request = Apply {
        params: kernel::fields(json!({ "told": told, "activates": activates })),
        project: Some("shop".into()),
        ..Apply::new(name, ada())
    };
    if limited {
        request.labels.insert(LIMIT.into(), "true".into());
    }
    let applied = rig.engine.apply(request).await.unwrap();
    let run = soon("the crew's steps", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    (applied, run)
}

/// What runs under `parent`, by its blueprint's name.
async fn under(rig: &Rig, parent: &str) -> BTreeMap<String, ProcessInfo> {
    let filter = ProcessFilter {
        live_only: true,
        parent: Some(parent.into()),
        limit: 100,
        ..ProcessFilter::default()
    };
    let all = rig.engine.processes(filter).await.unwrap();
    all.into_iter().map(|one| (kernel::text::unversioned(&one.behaviour).to_string(), one)).collect()
}

fn limited(one: &ProcessInfo) -> bool {
    one.labels.contains_key(LIMIT)
}

/// Takes the limit off `id` as a factory from before left it, with nothing said.
async fn unlimit(rig: &Rig, id: &str) {
    let mut changed = 0;
    for journal in rig.journal.every_keeping(journal::keeps::RUNS) {
        let id = id.to_string();
        changed += (journal.db())
            .call(move |db| db.execute("UPDATE instances SET labels = '{}' WHERE id = ?1", [id]))
            .await
            .unwrap();
    }
    assert_eq!(changed, 1);
}

#[tokio::test]
async fn what_an_agent_activates_is_limited_as_what_brings_it_up_is_and_stays_so_activated_again() {
    let rig = shop().await;
    let (crew, run) = brought(&rig, true, "Build.", &[SHIPS]).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    let first = under(&rig, &crew.instance).await.remove(SHIPS).unwrap();
    assert!(limited(&first), "{first:?}");
    assert_eq!(first.params["slot"], "builder");

    let (again, run) = brought(&rig, true, "Build well.", &[SHIPS]).await;
    assert_eq!((run.status, &again.instance), (RunStatus::Ok, &crew.instance), "{:?}", run.error);
    let now = under(&rig, &crew.instance).await.remove(SHIPS).unwrap();
    assert_eq!(now.id, first.id);
    assert!(limited(&now), "{now:?}");
}

#[tokio::test]
async fn what_an_agent_is_owed_at_a_start_is_limited_as_what_brings_it_up_is() {
    let rig = shop().await;
    let (crew, _) = brought(&rig, true, "Build.", &[SHIPS]).await;
    let first = under(&rig, &crew.instance).await.remove(SHIPS).unwrap();
    rig.engine.stop(&first.id).await.unwrap();
    rig.agents.activate_owed(&rig.engine).await;
    let given = under(&rig, &crew.instance).await.remove(SHIPS).unwrap();
    assert_ne!(given.id, first.id);
    assert!(limited(&given), "{given:?}");

    // Carried to a later version that ships, it stays limited.
    ships(&rig, "2");
    rig.agents.activate_owed(&rig.engine).await;
    let carried = under(&rig, &crew.instance).await.remove(SHIPS).unwrap();
    assert_eq!((&carried.id, carried.behaviour.as_str()), (&given.id, "test/noted@2"));
    assert!(limited(&carried), "{carried:?}");
}

#[tokio::test]
async fn a_loaded_blueprint_an_agent_would_activate_under_the_limit_is_refused_and_no_agent_is_set_up() {
    let rig = shop().await;
    loads(&rig, MINE, "1");
    let (crew, run) = brought(&rig, true, "Build.", &[SHIPS, MINE]).await;
    assert_eq!(run.status, RunStatus::Failed);
    let why = run.error.unwrap();
    assert!(why.contains(MINE) && why.contains("borrowed rights"), "{why}");
    assert!(rig.agents.find("builder").await.unwrap().is_none());
    assert!(under(&rig, &crew.instance).await.is_empty());
}

#[tokio::test]
async fn an_agent_at_work_is_left_as_it_was_by_a_loaded_blueprint_the_limit_refuses() {
    let rig = shop().await;
    loads(&rig, MINE, "1");
    let (crew, _) = brought(&rig, true, "Build.", &[SHIPS]).await;
    let first = under(&rig, &crew.instance).await.remove(SHIPS).unwrap();
    let (_, run) = brought(&rig, true, "Build mine.", &[MINE]).await;
    assert_eq!(run.status, RunStatus::Failed);
    let why = run.error.unwrap();
    assert!(why.contains(MINE) && why.contains("borrowed rights"), "{why}");
    let slot = rig.agents.slot("builder").await.unwrap();
    assert_eq!((slot.active, slot.instructions.as_str()), (true, "Build."));
    let now = under(&rig, &crew.instance).await;
    assert_eq!(now.keys().collect::<Vec<_>>(), [SHIPS]);
    assert_eq!(now[SHIPS].id, first.id);
    assert_eq!(rig.engine.process(&crew.instance).await.unwrap().status, InstanceStatus::Active);
}

#[tokio::test]
async fn what_runs_under_the_limit_keeps_its_version_where_somebody_loads_their_own_of_its_name() {
    let rig = shop().await;
    let (crew, _) = brought(&rig, true, "Build.", &[SHIPS]).await;
    let first = under(&rig, &crew.instance).await.remove(SHIPS).unwrap();
    loads(&rig, SHIPS, "mine");

    // Its row changes, and the daemon starts: the agent is as its row says, and what it activated goes on.
    let (_, run) = brought(&rig, true, "Build well.", &[SHIPS]).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    assert_eq!(rig.agents.slot("builder").await.unwrap().instructions, "Build well.");
    let mark = rig.engine.process(&first.id).await.unwrap().updated;
    rig.agents.activate_owed(&rig.engine).await;
    let now = under(&rig, &crew.instance).await.remove(SHIPS).unwrap();
    assert_eq!((&now.id, &now.source, now.updated), (&first.id, &first.source, mark));
    assert!(limited(&now), "{now:?}");

    // Stopped, there is nothing to go on with, and the loaded one is not begun in its place.
    rig.engine.stop(&first.id).await.unwrap();
    rig.agents.activate_owed(&rig.engine).await;
    assert!(under(&rig, &crew.instance).await.is_empty());
}

#[tokio::test]
async fn with_no_limit_an_agent_activates_what_somebody_loaded_and_is_carried_to_it() {
    let rig = shop().await;
    loads(&rig, MINE, "1");
    let (crew, run) = brought(&rig, false, "Build.", &[SHIPS, MINE]).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    let first = under(&rig, &crew.instance).await;
    assert_eq!(first.keys().collect::<Vec<_>>(), [MINE, SHIPS]);
    loads(&rig, SHIPS, "mine");
    rig.agents.activate_owed(&rig.engine).await;
    let now = under(&rig, &crew.instance).await;
    assert_eq!((&now[SHIPS].id, now[SHIPS].behaviour.as_str()), (&first[SHIPS].id, "test/noted@mine"));
    assert!(now.values().all(|one| one.labels.is_empty()), "{now:?}");
}

#[tokio::test]
async fn taken_over_by_force_with_the_right_what_an_agent_activates_is_free_of_the_limit_too() {
    let rig = shop().await;
    let (crew, _) = brought(&rig, true, "Build.", &[SHIPS]).await;
    let force = async |by: kernel::Principal| {
        let again = rig.engine.apply_again_by_caller(&crew.instance, by, (true, false), Default::default());
        let run = again.await.unwrap().run.unwrap();
        let run = soon("the crew's steps", rig.engine.wait_run(&run)).await.unwrap();
        assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
        under(&rig, &crew.instance).await.remove(SHIPS).unwrap()
    };
    // By the right to apply this one alone, it stays.
    let mut narrow = ada();
    narrow.scopes = kernel::principal::AGENT_SCOPES.iter().map(|scope| scope.to_string()).collect();
    narrow.scopes.extend(["agents".into(), "run:test/crew".into(), format!("run:{SHIPS}")]);
    assert!(limited(&force(narrow).await));
    assert!(!limited(&force(ada()).await));
    assert!(!limited(&rig.engine.process(&crew.instance).await.unwrap()));
    // And what was somebody's own is theirs to activate now.
    loads(&rig, MINE, "1");
    let (_, run) = brought(&rig, false, "Build mine.", &[SHIPS, MINE]).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    assert!(under(&rig, &crew.instance).await.values().all(|one| !limited(one)));
}

#[tokio::test]
async fn one_that_lost_its_limit_is_given_it_again_with_what_brings_it_up_and_at_a_start() {
    let rig = shop().await;
    let (crew, _) = brought(&rig, true, "Build.", &[SHIPS]).await;
    let first = under(&rig, &crew.instance).await.remove(SHIPS).unwrap();
    for start in [false, true] {
        unlimit(&rig, &first.id).await;
        match start {
            true => rig.agents.activate_owed(&rig.engine).await,
            false => {
                let (_, run) = brought(&rig, true, "Build well.", &[SHIPS]).await;
                assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
            }
        }
        let now = under(&rig, &crew.instance).await.remove(SHIPS).unwrap();
        assert!(now.id == first.id && limited(&now), "at a start: {start}: {now:?}");
    }
}
