//! Smart connect's door (`sources::Connects`) to somebody who does not open the project it names, or a connect is of
//! (card 1888; decision 0012): it lists, shows, begins and decides nothing there, and answers word for word as of a
//! project, or a connect, nobody has. The layer before the routes sees neither, since one is said in a query or a body
//! and the other by an instance's id. Grace opens `yard` and not `shop`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use behaviour::{Behaviour, Behaviours, DoneStatus, Failed, Meta, Setting, View};
use journal::{Db, EventQuery, Journal, Logs, Places};
use kernel::{Error, ErrorKind, ManualClock, Principal};
use runner::{Engine, ProcessFilter, Registry};
use serde_json::{Value, json};
use sources::{BLUEPRINT, Connects, reads_whole};
use studio::Studio;

/// What only the file of a project Grace does not open says.
const WORD: &str = "Zanzibar";
const PATH: &str = "data/customers.csv";
/// An instance nobody has.
const NOBODYS: &str = "in_nobodys";

/// A setting of a stand-in's: whatever it is handed, and nothing where it is handed none.
pub(crate) fn setting(name: &str) -> Setting {
    Setting {
        name: name.into(),
        kind: "any".into(),
        default: Some(Value::Null),
        sentence: String::new(),
        label: String::new(),
        choices: Vec::new(),
        optional: false,
        offers: None,
        offers_in: Vec::new(),
        words: Default::default(),
    }
}

/// As far as `std/connect` comes with no agent: the file read, the floor guessed, and the wait for whoever asked. What
/// ships is JavaScript, which the API suite plays.
struct Connecting(Meta);

impl Connecting {
    fn new() -> Connecting {
        let takes = ["project", "path", "names_only", "agent", "sync", "when", "pipeline"];
        Connecting(Meta {
            name: BLUEPRINT.into(),
            version: "1".into(),
            takes: takes.iter().map(|name| setting(name)).collect(),
            does: vec!["source.read".into(), "connect.floor".into()],
            ends: vec!["ok".into()],
            ..Meta::default()
        })
    }
}

impl Behaviour for Connecting {
    fn meta(&self) -> &Meta {
        &self.0
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        let view: View = serde_json::from_value(view.clone()).map_err(|err| Failed(err.to_string()))?;
        let read = view.done("read").map(|done| done.output.clone()).unwrap_or_default();
        let steps = [
            ("read", "source.read", json!({ "path": view.about["path"] })),
            ("floor", "connect.floor", json!({ "read": read })),
            ("decided", "wait", json!({ "event": "project.connect.decided", "timeout": "7d" })),
        ];
        for (key, does, with) in steps {
            match view.done(key) {
                None => return Ok(json!({ "do": [{ "key": key, "do": does, "with": with, "must": true }] })),
                Some(done) if done.status == DoneStatus::InHand => return Ok(json!({ "do": [] })),
                Some(_) => {}
            }
        }
        Ok(json!({ "end": "ok", "said": {} }))
    }
}

/// What finds it, and nothing else.
struct Found(Arc<Connecting>);

impl Behaviours for Found {
    fn find(&self, name: &str, _: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        match name == BLUEPRINT {
            true => Ok(self.0.clone()),
            false => Err(format!("there is no blueprint called `{name}`")),
        }
    }
}

struct Rig {
    studio: Studio,
    engine: Engine,
    journal: Journal,
    door: Connects,
    ada: Principal,
    dir: PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.engine.halt();
        self.studio.halt();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Rig {
    /// Two projects, each with a file of customers, and Grace, who opens `yard` alone.
    async fn new() -> (Rig, Principal) {
        let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("sources-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        let (projects, attached) = (dir.join("projects"), dir.join("attached"));
        let studio = Studio::open(journal.clone(), Db::memory().unwrap(), projects, attached).await.unwrap();
        let identity = &studio.identity;
        let ada = identity.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
        let ada = ada.account.principal();
        let code = identity.invite(&ada, Some("grace@example.com")).await.unwrap();
        let grace =
            identity.register("grace@example.com", "Grace", "correct horse", Some(&code), false).await;
        let grace = grace.unwrap().account;
        for project in ["Shop", "Yard"] {
            studio.projects.create(project, None, &ada).await.unwrap();
            let data = studio.projects.dir_of(&kernel::text::slug(project)).unwrap().join("data");
            std::fs::create_dir_all(&data).unwrap();
            std::fs::write(data.join("customers.csv"), format!("name,age\n{WORD},36\nAlan,41\n")).unwrap();
        }
        identity.name_member("yard", &grace.principal().actor(), &ada).await.unwrap();
        let grace = identity.principal_of(&grace);
        assert!(grace.opens("yard") && !grace.opens("shop"));

        let mut registry = Registry::new();
        registry.emits(sources::events::events());
        sources::actions::register(&mut registry, &studio);
        let engine = Engine::new(journal.clone(), Logs::new(dir.join("logs")), registry).await.unwrap();
        engine.set_behaviours(Arc::new(Found(Arc::new(Connecting::new()))));
        let door = Connects::new(&studio, &engine);
        (Rig { studio, engine, journal, door, ada, dir }, grace)
    }

    /// Has `by` ask for the file of `project`, and waits until its proposal waits for them: its instance.
    async fn waiting(&self, project: &str, by: &Principal) -> String {
        let asked = self.door.ask(project, PATH, (false, ""), "", by).await.unwrap();
        let id = asked["instance"].as_str().unwrap().to_string();
        let mut said = self.journal.follow_every(Places::default(), "**");
        let waits = async {
            while self.door.show(&id, by).await.unwrap()["waits"] != json!(true) {
                said.next().await.unwrap();
            }
        };
        tokio::time::timeout(Duration::from_secs(30), waits).await.expect("it waits for whoever asked");
        id
    }

    /// How many connects there are, and how many decisions were said.
    async fn kept(&self) -> (usize, usize) {
        let filter = ProcessFilter { limit: 100, ..Default::default() };
        let query = EventQuery { topics: "project.connect.decided".into(), limit: 100, ..Default::default() };
        let decided = self.journal.read_every(query).await.unwrap().len();
        (self.engine.processes(filter).await.unwrap().len(), decided)
    }
}

/// That `hidden` and `missing` are refused alike: as not there, and in the same words but for what was `asked`.
fn alike(hidden: Error, missing: Error, asked: (&str, &str)) {
    assert_eq!(hidden.kind, ErrorKind::NotFound, "{}", hidden.message);
    let said = hidden.message.replace(asked.0, asked.1);
    assert_eq!((hidden.kind, said), (missing.kind, missing.message));
    assert!(!hidden.message.contains(WORD), "{}", hidden.message);
}

#[tokio::test]
async fn a_file_being_connected_is_neither_listed_nor_shown_to_somebody_who_does_not_open_its_project() {
    let (rig, grace) = Rig::new().await;
    let hidden = rig.waiting("shop", &rig.ada).await;
    let none: Vec<Value> = Vec::new();
    assert_eq!(rig.door.list("shop", &grace).await.unwrap(), none);
    assert_eq!(rig.door.list("nowhere", &grace).await.unwrap(), none);
    let shown = rig.door.show(&hidden, &grace).await.unwrap_err();
    alike(shown, rig.door.show(NOBODYS, &grace).await.unwrap_err(), (&hidden, NOBODYS));
    // Nor is what a run of it kept, wherever else that is asked.
    let one = rig.engine.process(&hidden).await.unwrap();
    assert!(!reads_whole(&rig.studio, &one, &grace).await);
    assert!(reads_whole(&rig.studio, &one, &rig.ada).await);

    // Of a project she opens she is shown what others connect as before, the first rows of the file among it.
    let hers = rig.waiting("yard", &rig.ada).await;
    let listed = rig.door.list("yard", &grace).await.unwrap();
    assert_eq!(listed.iter().map(|one| &one["instance"]).collect::<Vec<_>>(), [&json!(hers)]);
    let shown = rig.door.show(&hers, &grace).await.unwrap();
    assert_eq!(shown["read"]["sample"][0]["name"], WORD, "{shown}");
    let owners = rig.door.show(&hidden, &rig.ada).await.unwrap();
    assert_eq!(owners["read"]["sample"][0]["name"], WORD, "{owners}");
}

#[tokio::test]
async fn nobody_begins_connecting_a_file_of_a_project_they_do_not_open_or_learns_which_files_it_has() {
    let (rig, grace) = Rig::new().await;
    rig.waiting("shop", &rig.ada).await;
    let was = rig.kept().await;
    // One being connected already, one that is not there, a folder, and none.
    for path in [PATH, "data/missing.csv", "data", ""] {
        let hidden = rig.door.ask("shop", path, (false, ""), "", &grace).await.unwrap_err();
        let missing = rig.door.ask("nowhere", path, (false, ""), "", &grace).await.unwrap_err();
        alike(hidden, missing, ("shop", "nowhere"));
    }
    assert_eq!(rig.kept().await, was, "nothing is begun");
    rig.waiting("yard", &grace).await;
}

#[tokio::test]
async fn whoever_asked_for_a_file_decides_it_only_while_they_open_its_project() {
    let (rig, outside) = Rig::new().await;
    let identity = &rig.studio.identity;
    let account = identity.account(&outside.id).await.unwrap();
    identity.name_member("shop", &outside.actor(), &rig.ada).await.unwrap();
    let hers = rig.waiting("shop", &identity.principal_of(&account)).await;

    identity.unname_member("shop", &outside.actor(), &rig.ada).await.unwrap();
    let outside = identity.principal_of(&account);
    assert!(!outside.opens("shop"));
    let was = rig.kept().await;
    // Approved as it was, approved as something that is no contract, and declined.
    for (approve, text) in [(true, ""), (true, "not a contract"), (false, "")] {
        let hidden = rig.door.decide(&hers, approve, text, "", &outside).await.unwrap_err();
        let missing = rig.door.decide(NOBODYS, approve, text, "", &outside).await.unwrap_err();
        alike(hidden, missing, (&hers, NOBODYS));
    }
    assert_eq!(rig.kept().await, was, "nothing is decided");

    // Named on it again, it is hers to decide as it was.
    identity.name_member("shop", &outside.actor(), &rig.ada).await.unwrap();
    let decision = rig.door.decide(&hers, true, "", "", &identity.principal_of(&account)).await.unwrap();
    assert!(decision.approved && decision.project == "shop", "{decision:?}");
}
