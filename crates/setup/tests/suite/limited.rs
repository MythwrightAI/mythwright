//! A new project's first steps, asked by a step of an instance that runs what ships alone, on rights it was lent
//! (`Engine::SHIPPED_ONLY`): refused before anything is read or written, all but `build.start`. What they begin would
//! run with no limit, on what was lent. Asked by a step under no limit, or at a door, each does what it did.

use std::sync::{Arc, Mutex};

use behaviour::{Behaviour, DoneStatus, Failed, Hears, Meta, View};
use kernel::Principal;
use runner::{Apply, Engine, InstanceStatus, ProcessFilter, RunInfo, RunStatus};
use serde_json::{Value, json};
use studio::collections::Spec;

use crate::begun::Rig;
use crate::plan::hearing;

const LIMIT: &str = Engine::SHIPPED_ONLY;
const TEAM: &str = "kind = \"team\"\nname = \"shop\"\n[[agents]]\ntitle = \"worker\"\n";
/// The interview's stand-in, which stands and asks nothing.
const ASKS: &str = "test/asks";

/// Stands, and as it is started does one action, whose failing it says and goes on from: so it is there to be taken
/// over, as a fleet is.
struct Does {
    meta: Meta,
    with: Value,
}

impl Behaviour for Does {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        let view: View = serde_json::from_value(view.clone()).map_err(|err| Failed(err.to_string()))?;
        Ok(match view.done("go") {
            None => {
                json!({ "do": [{ "key": "go", "do": self.meta.does[0], "with": self.with, "must": false }] })
            }
            Some(done) if done.status == DoneStatus::InHand => json!({ "do": [] }),
            Some(done) => json!({ "end": "ok", "said": { "why": done.why, "out": done.output } }),
        })
    }
}

fn does(action: &str, with: &Value) -> Arc<dyn Behaviour> {
    let meta = Meta {
        name: format!("test/does-{}", action.replace('.', "-")),
        version: "1".into(),
        does: vec![action.into()],
        hears: vec![Hears { on: "test.never".into(), ..Hears::default() }],
        ends: vec!["ok".into()],
        ..Meta::default()
    };
    Arc::new(Does { meta, with: with.clone() })
}

/// How a step came out: what it gave, or why it failed.
fn came(run: &RunInfo) -> Result<Value, String> {
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    match run.outputs["why"].as_str() {
        Some(why) => Err(why.to_string()),
        None => Ok(run.outputs["out"].clone()),
    }
}

/// Who asks: a step under the limit, a step under none, or somebody at a door.
#[derive(Clone, Copy, Debug, PartialEq)]
enum From {
    Limited,
    Step,
    Door,
}

/// Everything a first step could leave behind.
#[derive(Debug, PartialEq)]
struct There {
    projects: usize,
    /// Channels, pages and cards moved, each asked of a part of the rig.
    asked: usize,
    rows: usize,
    draft: Option<String>,
    processes: usize,
    said: i64,
}

struct Shop {
    rig: Rig,
    /// What stands for the shop under the limit, as a fleet on a loan does.
    fleet: String,
    /// What is told to the people of a project, by the project.
    told: Arc<Mutex<Vec<(String, String)>>>,
}

impl Shop {
    /// A project with its team's table and a team proposed for it.
    async fn new() -> Shop {
        let rig = crate::begun::rig().await;
        rig.studio.projects.create("Shop", None, &rig.owner).await.unwrap();
        let agents = Spec::read(&json!({ "title": { "type": "text" } }), &Value::Null, None).unwrap();
        rig.studio.collections.ensure("shop", "agents", agents, None, &rig.owner).await.unwrap();
        rig.ask("team.propose", &rig.owner, json!({ "project": "shop", "team": TEAM })).await.unwrap();
        let told = Arc::new(Mutex::new(Vec::new()));
        let telling = told.clone();
        rig.engine.on_restricted(Arc::new(move |project, message| {
            telling.lock().unwrap().push((project, message));
            Box::pin(async {})
        }));
        let handed = ["project", "channel", "title"].map(|one| (one, Value::Null));
        for (name, takes) in [("asks", &handed[..]), ("fleet", &[])] {
            rig.planned.add(hearing(name, takes, ("heard", "test.never"), Vec::new()));
        }
        let fleet = rig.engine.apply(Self::request(&rig.owner, "test/fleet", true)).await.unwrap();
        rig.engine.wait_run(fleet.run.as_ref().unwrap()).await.unwrap();
        Shop { rig, fleet: fleet.instance, told }
    }

    fn request(by: &Principal, name: &str, limited: bool) -> Apply {
        let mut request = Apply { project: Some("shop".into()), ..Apply::new(name, by.clone()) };
        if limited {
            request.labels.insert(LIMIT.into(), "true".into());
        }
        request
    }

    /// `action` done by a step of an instance of its own, under the fleet where it is `limited`: that instance, and
    /// how it came out.
    async fn step(&self, limited: bool, action: &str, with: &Value) -> (String, Result<Value, String>) {
        let does = does(action, with);
        let name = does.meta().name.clone();
        self.rig.planned.add_as(does);
        // Forced, so that one asked a second time does its step again.
        let mut request = Apply { force: true, ..Self::request(&self.rig.owner, &name, limited) };
        request.parent = limited.then(|| self.fleet.clone());
        let applied = self.rig.engine.apply(request).await.unwrap();
        let run = self.rig.engine.wait_run(applied.run.as_ref().unwrap()).await.unwrap();
        (applied.instance, came(&run))
    }

    async fn asked(&self, from: From, action: &str, with: Value) -> Result<Value, String> {
        match from {
            From::Door => self.rig.ask(action, &self.rig.owner, with).await,
            _ => self.step(from == From::Limited, action, &with).await.1,
        }
    }

    async fn there(&self) -> There {
        let (studio, engine) = (&self.rig.studio, &self.rig.engine);
        let asked = self.rig.asked.lock().unwrap().len();
        let agents = studio.collections.get("shop", "agents").await.unwrap();
        let filter = ProcessFilter { limit: 1000, ..ProcessFilter::default() };
        let processes = engine.processes(filter).await.unwrap();
        let said = engine.journal().db().call(|db| {
            db.query_row("SELECT count(*) FROM events WHERE topic = ?1", [setup::started::STEPPED], |row| {
                row.get(0)
            })
        });
        let draft = setup::started::draft_of(settings::file::kind("team").unwrap(), "shop");
        There {
            projects: studio.projects.list().await.unwrap().len(),
            asked,
            rows: studio.collections.records(&agents).await.unwrap().len(),
            draft: studio.projects.read("shop", &draft).await.ok(),
            processes: processes.iter().filter(|one| !one.behaviour.starts_with("test/does-")).count(),
            said: said.await.unwrap(),
        }
    }
}

/// The six that begin something, in the order a project comes to them, each with what it is handed.
fn six() -> [(&'static str, Value); 6] {
    let pages = json!([{ "title": "Guide", "body": "How it is run." }]);
    [
        ("project.begin", json!({ "name": "Annex", "set_up": ["board"] })),
        ("project.brief", json!({ "name": "Kiosk", "brief": "# What it is" })),
        ("interview.start", json!({ "project": "shop", "blueprint": ASKS })),
        (
            "team.propose",
            json!({ "project": "shop", "team": format!("{TEAM}[[agents]]\ntitle = \"tester\"\n") }),
        ),
        ("team.apply", json!({ "project": "shop" })),
        ("workspace.set_up", json!({ "project": "shop", "pages": pages })),
    ]
}

#[tokio::test]
async fn no_step_on_borrowed_rights_begins_a_project_a_team_or_an_interview_and_nothing_is_left_of_the_asking()
 {
    let shop = Shop::new().await;
    let before = shop.there().await;
    let command = format!("{} apply --process {} --force", brand::CLI, shop.fleet);
    let mut let_through = Vec::new();
    for (action, with) in six() {
        let Err(why) = shop.asked(From::Limited, action, with).await else {
            let_through.push(action);
            continue;
        };
        for said in [action, "borrowed rights", &command] {
            assert!(why.contains(said), "{action}: no `{said}` in: {why}");
        }
        assert_eq!(shop.there().await, before, "{action}");
        assert_eq!(shop.told.lock().unwrap().pop(), Some(("shop".to_string(), why)), "{action}");
    }
    assert!(let_through.is_empty(), "not refused: {let_through:?}");
    // Before anything is read of a project: one that is not there is refused no otherwise.
    let nowhere = json!({ "project": "nowhere" });
    let why = shop.asked(From::Limited, "team.apply", nowhere).await.unwrap_err();
    assert!(why.contains("borrowed rights") && !why.contains("nowhere"), "{why}");
    shop.rig.end().await;
}

#[tokio::test]
async fn a_step_under_no_limit_and_a_door_begin_all_they_did() {
    for from in [From::Step, From::Door] {
        let shop = Shop::new().await;
        let before = shop.there().await;
        for (action, with) in six() {
            let came = shop.asked(from, action, with).await;
            assert!(came.is_ok(), "{from:?}: {action}: {came:?}");
        }
        let now = shop.there().await;
        assert_eq!(now.projects, before.projects + 2, "{from:?}");
        // The brief's channel and its page, and the workspace's page.
        assert_eq!(now.asked, before.asked + 3, "{from:?}");
        assert_eq!((before.rows, now.rows), (0, 2), "{from:?}");
        assert_ne!(now.draft, before.draft, "{from:?}");
        // `project.begin` says nothing of its own.
        assert_eq!(now.said, before.said + 5, "{from:?}");
        let asks = ProcessFilter { behaviour: Some(ASKS.into()), limit: 10, ..ProcessFilter::default() };
        assert_eq!(shop.rig.engine.processes(asks).await.unwrap().len(), 1, "{from:?}");
        assert!(shop.told.lock().unwrap().is_empty(), "{from:?}");
        shop.rig.end().await;
    }
}

#[tokio::test]
async fn building_starts_from_a_step_on_borrowed_rights_as_from_any_other() {
    for from in [From::Limited, From::Step, From::Door] {
        let shop = Shop::new().await;
        let started = shop.asked(from, "build.start", json!({ "project": "shop" })).await.unwrap();
        assert_eq!(started["moved"], json!(["shop-1"]), "{from:?}: {started}");
        assert_eq!(started["waiting"][0]["id"], "shop-2", "{from:?}: {started}");
        let asked = shop.rig.asked.lock().unwrap().clone();
        assert_eq!(asked.iter().filter(|(part, ..)| *part == "board.move").count(), 1, "{from:?}");
        shop.rig.end().await;
    }
}

#[tokio::test]
async fn taken_over_by_somebody_with_the_right_the_same_process_begins_a_project() {
    let shop = Shop::new().await;
    let (process, came_first) =
        shop.step(true, "project.begin", &json!({ "name": "Annex", "set_up": ["board"] })).await;
    assert!(came_first.unwrap_err().contains("borrowed rights"));
    let engine = &shop.rig.engine;
    assert_eq!(engine.process(&process).await.unwrap().status, InstanceStatus::Active);
    let over = async |id: &str| {
        let again =
            engine.apply_again_by_caller(id, shop.rig.owner.clone(), (true, false), Default::default());
        engine.wait_run(again.await.unwrap().run.as_ref().unwrap()).await.unwrap()
    };
    over(&shop.fleet).await;
    let begun = came(&over(&process).await).unwrap();
    assert_eq!(begun["id"], "annex", "{begun}");
    assert!(!engine.process(&process).await.unwrap().labels.contains_key(LIMIT));
    assert!(shop.rig.studio.projects.get("annex").await.is_ok());
    shop.rig.end().await;
}
