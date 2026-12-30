//! Fleets arranged again as the daemon starts (`setup::rearranged`), played with the fleet, the arrangement, the roles,
//! the pools, the stages and the agents that ship, and their real actions. Its agents' program is never started.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agents::Agents;
use behaviour::{ActionSpec, Among, Behaviour, Behaviours, Failed, Hears, Meta};
use journal::{Db, EventQuery, Journal, Logs};
use kernel::{BoxFut, Event, Fields, ManualClock, Principal};
use runner::{
    Action, ActionCx, ActionError, ActionResult, Apply, Engine, Hold, How, ProcessFilter, ProcessInfo,
    Registry, RunStatus, Stands,
};
use serde_json::{Value, json};
use studio::{CredentialKind, Studio};
use tokio::sync::watch;

use crate::plan::Planned;

/// What each key that holds too little may do beside [`AREAS`], and what it is told it lacks.
const TOO_LITTLE: [(&str, &[&str], &[&str]); 3] = [
    // All that arranging takes, but no event: refused the last, that the fleet is arranged.
    ("no event", &["agents", "blueprints"], &["emit:fleet.arranged"]),
    // Each part by its name, but for the stage that reviews: refused that, after the one that works.
    (
        "one stage",
        &[
            "agents",
            "blueprints:read",
            "run:std/arrangement",
            "run:std/role",
            "run:std/agent",
            "run:std/pool",
            "run:std/working",
        ],
        &["emit:fleet.arranged", "run:std/reviewing"],
    ),
    ("no agents", &["agents:read", "blueprints", "emit"], &["agents:write"]),
];
const AREAS: [&str; 7] = ["board", "channels", "fleet", "projects", "records", "shell", "search"];

/// What a fleet is attached to it by, which this suite has no text of: it stands, and does nothing.
struct Attached(Meta);

impl Behaviour for Attached {
    fn meta(&self) -> &Meta {
        &self.0
    }

    fn next(&self, _: &Value) -> Result<Value, Failed> {
        Ok(json!({ "end": "on", "said": {} }))
    }
}

fn attached() -> Arc<Planned> {
    let planned = Planned::default();
    for name in ["std/told", "std/chain"] {
        planned.add_as(Arc::new(Attached(Meta {
            name: name.into(),
            version: "1".into(),
            takes_more: true,
            hears: vec![Hears { on: "test.never".into(), ..Hears::default() }],
            ends: vec!["on".into()],
            ..Meta::default()
        })));
    }
    Arc::new(planned)
}

/// What there is to begin, where `gone` is none of it any more: what runs already goes on.
struct Without {
    all: Among,
    gone: Option<&'static str>,
}

impl Behaviours for Without {
    fn find(&self, name: &str, version: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        match version.is_none() && self.gone == Some(name) {
            true => Err(format!("`{name}` cannot be read")),
            false => self.all.find(name, version),
        }
    }

    fn ships(&self, name: &str, version: &str) -> bool {
        self.all.ships(name, version)
    }
}

/// What every arranging passes (`agent.outside`, once it has read its rows and before it changes anything): held shut,
/// it says which projects' have come; and it refuses one it is told to.
#[derive(Default)]
struct Gate {
    shut: watch::Sender<bool>,
    came: watch::Sender<Vec<String>>,
    refuses: Mutex<Option<String>>,
}

struct Gated {
    real: Arc<dyn Action>,
    gate: Arc<Gate>,
}

impl Action for Gated {
    fn spec(&self) -> &ActionSpec {
        self.real.spec()
    }

    fn run(&self, cx: ActionCx, args: Fields) -> BoxFut<'static, ActionResult> {
        let (real, gate) = (self.real.clone(), self.gate.clone());
        Box::pin(async move {
            let project = args["project"].as_str().unwrap_or_default().to_string();
            if gate.refuses.lock().unwrap().as_deref() == Some(&project) {
                return Err(ActionError::new("the list of agents outside is away"));
            }
            gate.came.send_modify(|came| came.push(project));
            gate.shut.subscribe().wait_for(|shut| !shut).await.unwrap();
            real.run(cx, args).await
        })
    }
}

struct Rig {
    engine: Engine,
    agents: Agents,
    journal: Journal,
    studio: Studio,
    dir: PathBuf,
    owner: Principal,
    gate: Arc<Gate>,
}

async fn build(
    journal: &Journal,
    studio: &Studio,
    dir: &std::path::Path,
    gate: &Arc<Gate>,
    gone: Option<&'static str>,
) -> (Engine, Agents) {
    let logs = Logs::new(dir.join("logs"));
    let hosting = hosting::Hosting::new(journal.clone(), logs.clone(), dir.join("run")).await.unwrap();
    let config = agents::Config {
        api_url: "http://127.0.0.1:7700".into(),
        home: dir.join("slots"),
        bin: dir.join("bin"),
        program: None,
        default_adapter: Some("fake".into()),
        extensions: dir.join("extensions"),
        offered: None,
        signins: dir.join("signins"),
        seal: link::own::Own::open(dir).unwrap().at_rest(),
        data: dir.to_path_buf(),
        user_home: Some(dir.join("home")),
    };
    let agents = Agents::open(journal.clone(), studio.clone(), hosting.clone(), config).await.unwrap();
    agents.add_adapter("fake", Arc::new(agents::adapter::Command { argv: vec!["never-started".into()] }));
    let mut registry = Registry::new();
    hosting.register(&mut registry);
    acting::register(&mut registry, studio);
    agents.register(&mut registry);
    blocks::register(&mut registry);
    let real = registry.get("agent.outside").unwrap();
    registry.add(Gated { real, gate: gate.clone() });
    registry.emits(behaviours::events::events());
    let engine = Engine::new(journal.clone(), logs, registry).await.unwrap();
    let all = Among(vec![attached(), Arc::new(behaviours::shipped())]);
    engine.set_behaviours(Arc::new(Without { all, gone }));
    studio.attach(&engine);
    agents.attach(&engine);
    (engine, agents)
}

async fn rig() -> Rig {
    let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
    journal.keeps_projects_in_memory().await.unwrap();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(kernel::id::secret());
    std::fs::create_dir_all(&dir).unwrap();
    let studio =
        Studio::open(journal.clone(), Db::memory().unwrap(), dir.join("projects"), dir.join("files"))
            .await
            .unwrap();
    let opener = studio.identity.opener();
    journal.opened_with(journal::Opened {
        actor: Arc::new(move |actor| opener.opens_of_actor(actor)),
        process: Arc::new(|_| None),
    });
    let owner =
        studio.identity.register("owner@example.org", "Owner", "correct horse", None, true).await.unwrap();
    let owner = Principal { scopes: vec!["*".into()], held_back: Vec::new(), ..owner.account.principal() };
    let gate = Arc::new(Gate::default());
    let (engine, agents) = build(&journal, &studio, &dir, &gate, None).await;
    Rig { engine, agents, journal, studio, dir, owner, gate }
}

/// `work`, which is to come to its end: one that never does fails here, and not by never ending.
async fn soon<T>(what: &str, work: impl Future<Output = T>) -> T {
    match tokio::time::timeout(Duration::from_secs(30), work).await {
        Ok(done) => done,
        Err(_) => panic!("waited too long for {what}"),
    }
}

impl Rig {
    /// A key called `cf` holding [`AREAS`] and `more`.
    async fn key(&self, more: &[&str]) -> Principal {
        let scopes = AREAS.iter().chain(more).map(|scope| scope.to_string()).collect();
        let (people, owner) = (&self.studio.identity, &self.owner.id);
        let key = people.issue(CredentialKind::Key, owner, "cf", Some(scopes)).await.unwrap();
        people.authenticate(&key).await.unwrap()
    }

    /// A project with a board and a fleet of one worker and one reviewer, begun by its owner: its arrangement.
    async fn fleet(&self, name: &str) -> String {
        self.studio.projects.create(name, None, &self.owner).await.unwrap();
        let project = name.to_lowercase();
        let columns = studio::board::DEFAULT_COLUMNS.iter().map(|column| column.to_string()).collect();
        self.studio.board.make(&project, columns, studio::Store::Local, None, &self.owner).await.unwrap();
        let agents = json!([
            { "title": "worker", "role": "worker", "count": 1, "activates": ["none"] },
            { "title": "reviewer", "role": "reviewer", "count": 1, "activates": ["none"] },
        ]);
        let request = Apply {
            project: Some(project.clone()),
            params: kernel::fields(json!({ "project": project, "agents": agents })),
            ..Apply::new(behaviours::fleet::NAME, self.owner.clone())
        };
        let applied = self.engine.apply(request).await.unwrap();
        let run = self.engine.wait_run(applied.run.as_ref().unwrap()).await.unwrap();
        assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
        self.settled(&project).await;
        self.arrangement(&project).await.id
    }

    async fn arrangement(&self, project: &str) -> ProcessInfo {
        self.all(project).await.into_iter().find(|one| one.key == "arrangement").unwrap()
    }

    /// Stops as a daemon does, does `edits` to the rows of the instances, and starts again on what is there.
    async fn started_again(&mut self, edits: &[String]) {
        self.started_without(edits, None).await;
    }

    async fn started_without(&mut self, edits: &[String], gone: Option<&'static str>) {
        self.engine.halt();
        self.agents.halt();
        self.engine.halted().await;
        for journal in self.journal.every() {
            let edits = edits.to_vec();
            journal
                .db()
                .call(move |db| edits.iter().try_for_each(|edit| db.execute(edit, []).map(drop)))
                .await
                .unwrap();
        }
        (self.engine, self.agents) = build(&self.journal, &self.studio, &self.dir, &self.gate, gone).await;
        self.engine.resume().await.unwrap();
        self.engine.finish_holds().await;
    }

    async fn all(&self, project: &str) -> Vec<ProcessInfo> {
        let of = ProcessFilter {
            project: Some(project.into()),
            live_only: true,
            limit: 100,
            ..Default::default()
        };
        self.engine.processes(of).await.unwrap()
    }

    /// What each instance of `project` runs and how it stands, by its key.
    async fn stands(&self, project: &str) -> BTreeMap<String, String> {
        let all = self.all(project).await;
        all.into_iter().map(|one| (one.key, format!("{} {}", one.behaviour, one.status.as_str()))).collect()
    }

    /// What a daemon's start does with its fleets and its slots.
    async fn start(&self) {
        setup::rearranged::take_up(&self.engine, &self.journal, &self.studio).await;
        setup::followed::take_up(&self.engine, &self.agents, &self.journal).await;
    }

    /// The same, and what it began in each of `projects` waited for.
    async fn taken_up(&self, projects: &[&str]) {
        soon("the start", self.start()).await;
        for project in projects {
            self.settled(project).await;
        }
    }

    /// Waits for every run there is of `project`: a stage is begun, and carried over, in a run of its own, which the
    /// arrangement does not wait for.
    async fn settled(&self, project: &str) {
        for one in self.all(project).await {
            for run in self.engine.runs(&one.id, 50).await.unwrap() {
                soon("a run", self.engine.wait_run(&run.id)).await.unwrap();
            }
        }
    }

    /// How each run of the arrangement ended.
    async fn runs(&self, arrangement: &str) -> Vec<RunStatus> {
        self.engine.runs(arrangement, 50).await.unwrap().into_iter().map(|run| run.status).collect()
    }

    /// Every time a fleet of `project` was said to be left as it was.
    async fn left(&self, project: &str) -> Vec<Event> {
        let mut said = Vec::new();
        for journal in self.journal.every() {
            let query = EventQuery { topics: "project.fleet_left".into(), limit: 100, ..Default::default() };
            said.extend(journal.read(query).await.unwrap());
        }
        said.retain(|event| event.data["project"] == project);
        said
    }

    /// What was said in the channel of `project` of its fleet left so.
    async fn told(&self, project: &str) -> Vec<String> {
        let channels = &self.studio.channels;
        let reader = channels.may_read(project, &self.owner).await.unwrap();
        let said = channels.messages(&reader, project, None, 100).await.unwrap();
        said.into_iter().map(|one| one.body).filter(|body| body.contains("arranged again")).collect()
    }

    async fn end(self) {
        self.engine.halt();
        self.agents.halt();
        self.engine.halted().await;
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The stages as the program before this one ran them.
fn older() -> Vec<String> {
    [("std/working@27", "std/working@26"), ("std/reviewing@24", "std/reviewing@23")]
        .iter()
        .map(|(now, was)| {
            // With the revision of that text: left as the later one's, an apply finds nothing to bring it to.
            let revision = kernel::text::revision(&format!("behaviour:{was}"));
            format!(
                "UPDATE instances SET behaviour = '{was}', source = 'behaviour:{was}', revision = '{revision}' \
                 WHERE behaviour = '{now}'"
            )
        })
        .collect()
}

/// Everything held by a small key, as where an app began the fleet with one.
fn held_by(who: &Principal) -> String {
    format!("UPDATE instances SET principal = '{}'", serde_json::to_string(who).unwrap())
}

#[tokio::test]
async fn a_fleet_on_older_stages_is_arranged_again_as_the_daemon_starts() {
    let mut rig = rig().await;
    let arrangement = rig.fleet("Shop").await;
    let now = rig.stands("shop").await;
    rig.started_again(&older()).await;
    assert_ne!(rig.stands("shop").await, now);
    rig.taken_up(&["shop"]).await;
    assert_eq!(rig.stands("shop").await, now);
    assert_eq!(rig.runs(&arrangement).await, [RunStatus::Ok, RunStatus::Ok]);
    // Nothing is said of one that was, and the next start leaves it.
    rig.started_again(&[]).await;
    rig.taken_up(&["shop"]).await;
    assert_eq!(rig.runs(&arrangement).await.len(), 2);
    assert_eq!((rig.left("shop").await.len(), rig.told("shop").await), (0, Vec::new()));
    rig.end().await;
}

#[tokio::test]
async fn every_fleet_of_an_upgrade_is_applied_before_the_first_has_ended() {
    let mut rig = rig().await;
    let projects = ["one", "two", "three"];
    for name in ["One", "Two", "Three"] {
        rig.fleet(name).await;
    }
    let now = rig.stands("three").await;
    rig.started_again(&older()).await;
    rig.gate.came.send_replace(Vec::new());
    rig.gate.shut.send_replace(true);
    let started = rig.taken_up(&projects);
    let all_came = async {
        // None gets by the gate until each has come to it.
        let mut came = rig.gate.came.subscribe();
        soon("all three to be arranged at once", came.wait_for(|came| came.len() == 3)).await.unwrap();
        rig.gate.shut.send_replace(false);
    };
    tokio::join!(started, all_came);
    assert_eq!(rig.stands("three").await, now);
    rig.end().await;
}

#[tokio::test]
async fn a_fleet_whose_holder_may_not_do_all_that_arranging_takes_is_left_whole_and_says_what_to_do() {
    for (called, holds, lacks) in TOO_LITTLE {
        let mut rig = rig().await;
        let arrangement = rig.fleet("Shop").await;
        let now = rig.stands("shop").await;
        let mut edits = older();
        edits.push(held_by(&rig.key(holds).await));
        rig.started_again(&edits).await;
        let before = rig.stands("shop").await;
        let fleet = rig.arrangement("shop").await.parent.unwrap();

        rig.taken_up(&["shop"]).await;
        assert_eq!(rig.stands("shop").await, before, "{called}: something of it changed");
        assert_eq!(rig.runs(&arrangement).await, [RunStatus::Ok], "{called}: it was applied");
        let told = rig.told("shop").await;
        assert_eq!(told.len(), 1, "{called}: {told:?}");
        let lacking = lacks.iter().map(|one| format!("`{one}`")).collect::<Vec<_>>().join(", ");
        assert!(
            told[0].contains(&format!("cf, who does not hold all that takes ({lacking})")),
            "{}",
            told[0]
        );
        let apply = format!("`{} apply --process {fleet} --force`", brand::CLI);
        assert!(told[0].contains(&apply), "{}", told[0]);
        let left = rig.left("shop").await;
        assert_eq!(left.len(), 1, "{called}: {left:?}");
        assert_eq!((&left[0].data["fleet"], &left[0].data["says"]), (&json!(fleet), &json!(told[0])));

        // The next start asks again and says so again, as an event; its channel has been told.
        rig.started_again(&[]).await;
        rig.taken_up(&["shop"]).await;
        assert_eq!(rig.stands("shop").await, before, "{called}: something of it changed at the second start");
        assert_eq!((rig.left("shop").await.len(), rig.told("shop").await.len()), (2, 1), "{called}");

        // What it says to do does it, and nothing more is said of it then.
        let again = rig.engine.apply_again_by_caller(&fleet, rig.owner.clone(), (true, false), Fields::new());
        let run = again.await.unwrap().run.unwrap();
        assert_eq!(rig.engine.wait_run(&run).await.unwrap().status, RunStatus::Ok);
        rig.settled("shop").await;
        assert_eq!(rig.stands("shop").await, now, "{called}: applied again as it says, it is not arranged");
        rig.started_again(&[]).await;
        rig.taken_up(&["shop"]).await;
        assert_eq!((rig.left("shop").await.len(), rig.told("shop").await.len()), (2, 1), "{called}");
        let kept = rig.journal.kv_list(setup::rearranged::NAMESPACE).await.unwrap();
        assert!(kept.is_empty(), "{called}: said again if a later upgrade leaves it: {kept:?}");
        rig.end().await;
    }
}

#[tokio::test]
async fn a_fleet_whose_arranging_fails_half_way_says_which_stages_were_moved_and_which_were_not() {
    let mut rig = rig().await;
    rig.fleet("Shop").await;
    let titles = |rig: &Vec<ProcessInfo>, of: &str| -> Value {
        let stage = rig.iter().find(|one| one.key.starts_with(of)).unwrap();
        stage.params["row"]["title"].clone()
    };
    let all = rig.all("shop").await;
    let (working, reviewing) = (titles(&all, "working-"), titles(&all, "reviewing-"));
    rig.started_without(&older(), Some("std/reviewing")).await;
    rig.taken_up(&["shop"]).await;
    let runs = rig.stands("shop").await;
    let on = |version: &str| runs.values().any(|one| one.starts_with(version));
    assert!(on("std/working@27 ") && on("std/reviewing@23 "), "{runs:?}");
    let left = rig.left("shop").await;
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!((&left[0].data["moved"], &left[0].data["left"]), (&json!([working]), &json!([reviewing])));
    let told = rig.told("shop").await;
    assert_eq!(told.len(), 1, "{told:?}");
    for says in [
        "that failed: ".to_string(),
        "`std/reviewing` cannot be read".to_string(),
        format!("what they have in hand is done: `{}`.", working.as_str().unwrap()),
        format!("Stages not moved: `{}`.", reviewing.as_str().unwrap()),
    ] {
        assert!(told[0].contains(&says), "{says}: {}", told[0]);
    }
    assert!(!told[0].contains("goes on as it was"), "{}", told[0]);
    rig.end().await;
}

#[tokio::test]
async fn one_fleet_that_cannot_be_arranged_keeps_none_of_the_others_from_it() {
    let mut rig = rig().await;
    for name in ["One", "Two", "Three"] {
        rig.fleet(name).await;
    }
    let mut now = BTreeMap::new();
    for project in ["one", "three"] {
        now.insert(project, rig.stands(project).await);
    }
    rig.started_again(&older()).await;
    let before = rig.stands("two").await;
    *rig.gate.refuses.lock().unwrap() = Some("two".into());
    rig.taken_up(&["one", "two", "three"]).await;
    for (project, now) in now {
        assert_eq!(rig.stands(project).await, now);
        assert!(rig.left(project).await.is_empty() && rig.told(project).await.is_empty());
    }
    assert_eq!(rig.stands("two").await, before);
    let told = rig.told("two").await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].contains("the list of agents outside is away"), "{}", told[0]);
    assert!(told[0].contains("what they have in hand is done: none."), "{}", told[0]);
    rig.end().await;
}

#[tokio::test]
async fn a_fleet_whose_projects_work_is_stopped_is_arranged_once_as_the_work_goes_on() {
    let mut rig = rig().await;
    let arrangement = rig.fleet("Shop").await;
    let now = rig.stands("shop").await;
    let hold = || Hold {
        stands: Stands::Holding,
        how: How::Terminate,
        since: 0,
        by: rig.owner.actor(),
        by_name: "Owner".into(),
        through: None,
        until: None,
        keeps_services: false,
    };
    let stopped = hold();
    rig.engine.hold("shop", stopped.clone()).await.unwrap();
    soon("the stop", rig.engine.until_held("shop", |stands| stands == Some(Stands::Held))).await;
    rig.started_again(&older()).await;
    let before = rig.stands("shop").await;
    rig.taken_up(&[]).await;
    assert_eq!(rig.stands("shop").await, before);
    assert_eq!((rig.left("shop").await.len(), rig.told("shop").await.len()), (0, 0));

    let by = (rig.owner.actor(), "Owner");
    for _ in 0..2 {
        rig.engine.start_again("shop", (&by.0, by.1)).await.unwrap();
        soon("the work to go on", rig.engine.until_held("shop", |stands| stands.is_none())).await;
        rig.settled("shop").await;
        assert_eq!(rig.stands("shop").await, now);
        assert_eq!(rig.runs(&arrangement).await, [RunStatus::Ok, RunStatus::Ok]);
        // Stopped and started again, it is left as it is.
        rig.engine.hold("shop", stopped.clone()).await.unwrap();
        soon("the stop", rig.engine.until_held("shop", |stands| stands == Some(Stands::Held))).await;
    }
    rig.end().await;
}
