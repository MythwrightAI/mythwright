//! A fleet arranged again as the daemon starts (`setup::followed`), played with the fleet, the arrangement, the roles,
//! the pools, the stages and the agents that ship, and their real actions. Its agents' program is never started.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use agents::Agents;
use behaviour::{Among, Behaviour, Failed, Hears, Meta};
use journal::{Db, Journal, Logs};
use kernel::{ManualClock, Principal};
use runner::{Apply, Engine, ProcessFilter, ProcessInfo, Registry, RunStatus};
use serde_json::{Value, json};
use studio::{CredentialKind, Studio};

use crate::plan::Planned;

/// The key a fleet is held by, and so where its arranging fails.
#[derive(Clone, Copy, Debug)]
enum Fails {
    /// It holds all that arranging takes, and may say no event: refused the last, that the fleet is arranged.
    AtItsEnd,
    /// It may begin each part by its name, but for the stage that reviews: refused that, after the one that works.
    BetweenItsStages,
}

impl Fails {
    fn scopes(self) -> Vec<String> {
        let areas = ["agents", "board", "channels", "fleet", "projects", "records", "shell", "search"];
        let more: &[&str] = match self {
            Fails::AtItsEnd => &["blueprints"],
            Fails::BetweenItsStages => &[
                "blueprints:read",
                "run:std/arrangement",
                "run:std/role",
                "run:std/agent",
                "run:std/pool",
                "run:std/working",
            ],
        };
        areas.iter().chain(more).map(|scope| scope.to_string()).collect()
    }
}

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

struct Rig {
    engine: Engine,
    agents: Agents,
    journal: Journal,
    studio: Studio,
    dir: PathBuf,
    owner: Principal,
    /// The key a fleet begun by an app is held by.
    small: Principal,
}

async fn build(journal: &Journal, studio: &Studio, dir: &std::path::Path) -> (Engine, Agents) {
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
    registry.emits(behaviours::events::events());
    let engine = Engine::new(journal.clone(), logs, registry).await.unwrap();
    engine.set_behaviours(Arc::new(Among(vec![attached(), Arc::new(behaviours::shipped())])));
    studio.attach(&engine);
    agents.attach(&engine);
    (engine, agents)
}

async fn rig(fails: Fails) -> Rig {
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
    let people = &studio.identity;
    let owner = people.register("owner@example.org", "Owner", "correct horse", None, true).await.unwrap();
    let scopes = Some(fails.scopes());
    let key = people.issue(CredentialKind::Key, &owner.account.id, "cf", scopes).await.unwrap();
    let small = people.authenticate(&key).await.unwrap();
    let owner = Principal { scopes: vec!["*".into()], held_back: Vec::new(), ..owner.account.principal() };
    let (engine, agents) = build(&journal, &studio, &dir).await;
    Rig { engine, agents, journal, studio, dir, owner, small }
}

impl Rig {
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
        self.all(&project).await.into_iter().find(|one| one.key == "arrangement").unwrap().id
    }

    /// Stops as a daemon does, does `edits` to the rows of the instances, and starts again on what is there.
    async fn started_again(&mut self, edits: &[String]) {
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
        (self.engine, self.agents) = build(&self.journal, &self.studio, &self.dir).await;
        self.engine.resume().await.unwrap();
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

    /// What a daemon's start does with its fleets, waited for whole.
    async fn taken_up(&self, project: &str) {
        setup::followed::take_up(&self.engine, &self.agents, &self.journal, &self.studio).await;
        self.settled(project).await;
    }

    /// Waits for every run there is of `project`: a stage is begun, and carried over, in a run of its own, which the
    /// arrangement does not wait for.
    async fn settled(&self, project: &str) {
        for one in self.all(project).await {
            for run in self.engine.runs(&one.id, 50).await.unwrap() {
                self.engine.wait_run(&run.id).await.unwrap();
            }
        }
    }

    /// Why each arranging of the fleet failed, the latest first.
    async fn failed(&self, arrangement: &str) -> Vec<String> {
        let runs = self.engine.runs(arrangement, 50).await.unwrap();
        runs.into_iter().filter(|run| run.status == RunStatus::Failed).filter_map(|run| run.error).collect()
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
    let mut rig = rig(Fails::AtItsEnd).await;
    // Held by its owner, who may do all of it.
    let arrangement = rig.fleet("Shop").await;
    let now = rig.stands("shop").await;
    rig.started_again(&older()).await;
    assert_ne!(rig.stands("shop").await, now);
    rig.taken_up("shop").await;
    assert_eq!(rig.failed(&arrangement).await, Vec::<String>::new());
    assert_eq!(rig.stands("shop").await, now);
    rig.end().await;
}

/// What card 1841 is to rest on, and what is not so yet: what a failed update's steps carried over stays carried over
/// (`Engine::give_back`).
#[tokio::test]
async fn a_fleet_whose_arranging_fails_goes_on_as_what_it_ran() {
    let mut moved = Vec::new();
    for fails in [Fails::AtItsEnd, Fails::BetweenItsStages] {
        let mut rig = rig(fails).await;
        let arrangement = rig.fleet("Shop").await;
        let mut edits = older();
        edits.push(held_by(&rig.small));
        rig.started_again(&edits).await;
        let before = rig.stands("shop").await;
        rig.taken_up("shop").await;
        let (now, failed) = (rig.stands("shop").await, rig.failed(&arrangement).await);
        assert_eq!(failed.len(), 1, "{fails:?}: its arranging was to fail once: {failed:?}");
        for (key, was) in &before {
            let is = now.get(key).map_or("gone", String::as_str);
            if is != was {
                moved.push(format!("{fails:?}: {key} was {was}, is {is}"));
            }
        }
        // Whether the next start tries it again.
        rig.started_again(&[]).await;
        rig.taken_up("shop").await;
        let tried = rig.failed(&arrangement).await.len();
        println!("{fails:?}: failed {tried} times in two starts, first with: {}", failed[0]);
        rig.end().await;
    }
    assert!(moved.is_empty(), "its arranging failed, and yet:\n{}", moved.join("\n"));
}
