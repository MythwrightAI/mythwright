//! A file kept in sync begins no round while what connects it is still going on (card 1282): its pipeline's row, which
//! has its rounds asked for (`sync.begin`), is there before the connecting has ended, and only once it has ended is the
//! file known to have been read. The connecting is a stand-in for `std/connect`, held by the test as its row is written
//! (`kept` begun and not ended) or after that; the real one is played in the API suite (`synced.rs`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use behaviour::{ActionSpec, Behaviour, Behaviours, DoneStatus, Failed, Meta, ValueType, View};
use journal::{Db, Journal, Logs, Places};
use kernel::{BoxFut, ErrorKind, Event, Fields, ManualClock, Principal};
use runner::{ActionResult, Applied, Apply, Engine, ProcessFilter, Registry, RunInfo, RunStatus};
use serde_json::{Map, Value, json};
use sources::{BLUEPRINT, Connects};
use studio::Studio;
use tokio::sync::watch;
use typed::contract::{self, CONTRACT, ON, TABLE};

use crate::outside::setting;

const PATH: &str = "data/customers.csv";
const CUSTOMERS: &str = "name,age\nAda,36\nAlan,41\n";
/// Alan a year older.
const CHANGED: &str = "name,age\nAda,36\nAlan,42\n";
/// What asks for a round as `std/synced` does, and ends as `sync.begin` answers it.
const LOOKS: &str = "test/looks";
/// What is said where a round is not needed.
const AS_IT_WAS: &str = "data/customers.csv is as it was when it was last synced";

/// A step: its key, its action and what that is handed.
type Step = (&'static str, &'static str, Value);

/// A blueprint as a list of steps, one after another, and what it says as it ends.
struct Steps {
    meta: Meta,
    steps: fn(&View) -> Vec<Step>,
    said: fn(&View) -> Value,
}

impl Behaviour for Steps {
    fn meta(&self) -> &Meta {
        &self.meta
    }

    fn next(&self, view: &Value) -> Result<Value, Failed> {
        let view: View = serde_json::from_value(view.clone()).map_err(|err| Failed(err.to_string()))?;
        for (key, does, with) in (self.steps)(&view) {
            match view.done(key) {
                None => return Ok(json!({ "do": [{ "key": key, "do": does, "with": with, "must": true }] })),
                Some(done) if done.status == DoneStatus::InHand => return Ok(json!({ "do": [] })),
                Some(_) => {}
            }
        }
        Ok(json!({ "end": "ok", "said": (self.said)(&view) }))
    }
}

/// What the step `key` gave, once it has ended.
fn gave(view: &View, key: &str) -> Value {
    view.done(key).map(|done| done.output.clone()).unwrap_or_default()
}

fn meta(name: &str, takes: &[&str], does: &[&str]) -> Meta {
    Meta {
        name: name.into(),
        version: "1".into(),
        takes: takes.iter().map(|name| setting(name)).collect(),
        does: does.iter().map(|name| name.to_string()).collect(),
        ends: vec!["ok".into()],
        ..Meta::default()
    }
}

fn is_round(view: &View) -> bool {
    view.about["pipeline"].as_str().is_some_and(|row| !row.is_empty())
}

/// `std/connect` as far as what begins a round reads it, its steps and what it says named as there: a file connected,
/// with no agent and no rows; and a round, which reads the contract in force and the file.
fn connects() -> Steps {
    let takes = ["project", "path", "names_only", "agent", "sync", "when", "pipeline", "began", "late"];
    let does = ["source.read", "connect.floor", "connect.shown", "test.keep", "test.tell", "sync.contract"];
    Steps {
        meta: meta(BLUEPRINT, &takes, &does),
        steps: |view| {
            let read = ("read", "source.read", json!({ "path": view.about["path"] }));
            if is_round(view) {
                let row = json!({ "pipeline": view.about["pipeline"] });
                return vec![("contract", "sync.contract", row), read];
            }
            let (floor, me) = (gave(view, "floor"), view.instance["id"].as_str().unwrap_or_default());
            let (name, table) = (&floor["contract"]["name"], &floor["contract"]["fills"]);
            let answer = json!({
                "event": "project.connect.decided", "where": format!("event.data.instance == '{me}'"),
                "after": gave(view, "shown")["place"], "timeout": "7d",
            });
            let guess = json!({ "read": gave(view, "read"), "when": view.about["when"] });
            vec![
                read,
                ("floor", "connect.floor", guess),
                ("shown", "connect.shown", json!({ "path": PATH, "pipeline": name, "table": table })),
                ("decided", "wait", answer),
                ("kept", "test.keep", json!({ "title": name, "contract": floor["text"] })),
                ("told", "test.tell", json!({})),
            ]
        },
        said: |view| {
            json!({
                "came": if is_round(view) { "synced" } else { "loaded" }, "complete": true,
                "fingerprint": gave(view, "read")["fingerprint"], "columns": gave(view, "contract")["columns"],
            })
        },
    }
}

fn looks() -> Steps {
    Steps {
        meta: meta(LOOKS, &["pipeline", "why", "first", "check", "since"], &["sync.begin"]),
        steps: |view| {
            let asked: Map<String, Value> =
                view.about.clone().into_iter().filter(|(_, value)| !value.is_null()).collect();
            vec![("begin", "sync.begin", Value::Object(asked))]
        },
        said: |view| gave(view, "begin"),
    }
}

struct Found(Vec<Arc<Steps>>);

impl Behaviours for Found {
    fn find(&self, name: &str, _: Option<&str>) -> Result<Arc<dyn Behaviour>, String> {
        match self.0.iter().find(|one| one.meta.name == name) {
            Some(one) => Ok(one.clone()),
            None => Err(format!("there is no blueprint called `{name}`")),
        }
    }
}

/// Where a connecting is held: at the end of `kept`, its row written, and then at `told`, until each is let go.
#[derive(Default)]
struct Held {
    /// The row it wrote, once it has.
    row: watch::Sender<Option<String>>,
    kept: watch::Sender<bool>,
    telling: watch::Sender<bool>,
    told: watch::Sender<bool>,
}

/// The pipeline `title` of the shop, on, written as `by` unless it is there: its row.
async fn keep(studio: &Studio, title: &str, contract: &str, by: &Principal) -> kernel::Result<String> {
    let rows = studio.records.list("shop", TABLE, by).await?;
    if let Some(row) = rows.into_iter().find(|row| row.data["title"] == title) {
        return Ok(row.id);
    }
    let cells = json!({ "title": title, CONTRACT: contract, ON: true });
    let cells = cells.as_object().cloned().unwrap_or_default();
    Ok(studio.records.add("shop", TABLE, cells, by, None).await?.id)
}

async fn engine(journal: &Journal, studio: &Studio, dir: &Path, held: &Arc<Held>) -> Engine {
    let mut registry = Registry::new();
    registry.emits(sources::events::events());
    sources::actions::register(&mut registry, studio);
    sources::sync::register(&mut registry, studio);
    sources::timed::register(&mut registry, studio, (&hosting::Watch::new(), 0));
    let spec = ActionSpec::new("test.keep", "Write a pipeline's row, and end once let go.")
        .idempotent()
        .required("title", ValueType::String, "its name")
        .required("contract", ValueType::String, "its contract");
    let given = (studio.clone(), held.clone());
    registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
        let (studio, held) = given.clone();
        Box::pin(async move {
            let said = |key: &str| args[key].as_str().unwrap_or_default().to_string();
            let row = keep(&studio, &said("title"), &said("contract"), cx.principal()).await?;
            held.row.send_replace(Some(row.clone()));
            let _ = held.kept.subscribe().wait_for(|go| *go).await;
            Ok(json!({ "id": row }))
        })
    });
    let shared = held.clone();
    let spec = ActionSpec::new("test.tell", "End once let go.").idempotent();
    registry.add_fn(spec, move |_, _| -> BoxFut<'static, ActionResult> {
        let held = shared.clone();
        Box::pin(async move {
            held.telling.send_replace(true);
            let _ = held.told.subscribe().wait_for(|go| *go).await;
            Ok(json!({}))
        })
    });
    let engine = Engine::new(journal.clone(), Logs::new(dir.join("logs")), registry).await.unwrap();
    engine.set_behaviours(Arc::new(Found(vec![Arc::new(connects()), Arc::new(looks())])));
    engine
}

async fn soon<T>(what: &str, work: impl Future<Output = T>) -> T {
    match tokio::time::timeout(Duration::from_secs(30), work).await {
        Ok(done) => done,
        Err(_) => panic!("waited too long for {what}"),
    }
}

struct Rig {
    studio: Studio,
    engine: Engine,
    journal: Journal,
    ada: Principal,
    held: Arc<Held>,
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
    /// A shop with a file of customers, a table of its pipelines, and Ada, who owns it all.
    async fn new() -> Rig {
        let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("connecting-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        let (projects, attached) = (dir.join("projects"), dir.join("attached"));
        let studio = Studio::open(journal.clone(), Db::memory().unwrap(), projects, attached).await.unwrap();
        let people = &studio.identity;
        let ada = people.register("ada@example.com", "Ada", "correct horse", None, true).await.unwrap();
        let ada = ada.account.principal();
        studio.projects.create("Shop", None, &ada).await.unwrap();
        let declared = json!({
            "name": TABLE, "model": contract::MODEL,
            "fields": {
                "title": { "type": "text", "required": true },
                CONTRACT: { "type": "text", "required": true },
                ON: { "type": "flag" },
            },
        });
        let fields: Fields = serde_json::from_value(declared).unwrap();
        let spec = studio::declared(&fields, "test").unwrap();
        studio.collections.ensure("shop", TABLE, spec, None, &ada).await.unwrap();
        let held = Arc::new(Held::default());
        let engine = engine(&journal, &studio, &dir, &held).await;
        let rig = Rig { studio, engine, journal, ada, held, dir };
        std::fs::create_dir_all(rig.file().parent().unwrap()).unwrap();
        rig.write(CUSTOMERS);
        rig
    }

    /// A shop whose file is connected, approved, and held at `held_at` (`kept` or `told`): the connecting, and its row.
    async fn held(held_at: &str) -> (Rig, String, String) {
        let rig = Rig::new().await;
        let connecting = rig.waiting().await;
        let row = rig.approved(&connecting).await;
        if held_at == "told" {
            rig.past_kept().await;
        }
        (rig, connecting, row)
    }

    fn file(&self) -> PathBuf {
        self.studio.projects.dir_of("shop").unwrap().join(PATH)
    }

    fn write(&self, text: &str) {
        std::fs::write(self.file(), text).unwrap();
    }

    fn door(&self) -> Connects {
        Connects::new(&self.studio, &self.engine)
    }

    /// The daemon gone in the middle of what it does, and another on what it left.
    async fn restart(&mut self) {
        self.engine.halt();
        self.engine.halted().await;
        self.engine = engine(&self.journal, &self.studio, &self.dir, &self.held).await;
        self.engine.resume().await.unwrap();
    }

    /// The first `topic` said of `instance`, whenever it was.
    async fn said_of(&self, topic: &str, instance: &str) -> Arc<Event> {
        let mut said = self.journal.follow_every(Places::default(), topic);
        let first = async {
            loop {
                let event = said.next().await.unwrap();
                if event.source.instance.as_deref() == Some(instance) {
                    return event;
                }
            }
        };
        soon(&format!("{topic} of {instance}"), first).await
    }

    /// The file asked to be connected and kept in sync as it changes, once its proposal waits for Ada: its instance.
    async fn waiting(&self) -> String {
        let asked = self.door().ask("shop", PATH, (false, "watch"), "", &self.ada).await.unwrap();
        let id = asked["instance"].as_str().unwrap().to_string();
        self.said_of("project.connect.proposed", &id).await;
        id
    }

    /// What `connecting` proposed approved, and its pipeline's row, once that is written and `kept` has not ended.
    async fn approved(&self, connecting: &str) -> String {
        let door = self.door();
        let decision = door.decide(connecting, true, "", "", &self.ada).await.unwrap();
        door.say(decision).await.unwrap();
        let mut row = self.held.row.subscribe();
        let written = soon("the row to be written", row.wait_for(Option::is_some)).await.unwrap().clone();
        written.unwrap()
    }

    /// Has the connecting go on past `kept`, and waits until it is held at what comes after.
    async fn past_kept(&self) {
        self.held.kept.send_replace(true);
        let mut telling = self.held.telling.subscribe();
        soon("the connecting to come past its row", telling.wait_for(|telling| *telling)).await.unwrap();
    }

    fn let_go(&self) {
        self.held.kept.send_replace(true);
        self.held.told.send_replace(true);
    }

    /// A round of `row` asked for as `std/synced` asks (`why`, and what it says beside), once the asking has begun.
    async fn looks(&self, row: &str, with: Value) -> Applied {
        let mut asked = Apply::new(LOOKS, self.ada.clone());
        asked.project = Some("shop".into());
        // Each asking one of its own.
        asked.key = Some(format!("looks-{}", &kernel::id::secret()[..12]));
        asked.params = kernel::fields(with);
        asked.params.insert("pipeline".into(), json!(row));
        let applied = self.engine.apply(asked).await.unwrap();
        self.said_of("step.started", &applied.instance).await;
        applied
    }

    /// The run whole, once it is over.
    async fn over(&self, run: &str) -> RunInfo {
        let run = soon("a run to end", self.engine.wait_run(run)).await.unwrap();
        assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
        run
    }

    /// What asking for a round came to: whether one was begun, which, and what was said of it.
    async fn came(&self, asked: &Applied) -> (bool, String, String) {
        let came = self.over(asked.run.as_ref().unwrap()).await.outputs;
        let text = |key: &str| came[key].as_str().unwrap_or_default().to_string();
        (came["begun"] == json!(true), text("instance"), text("says"))
    }

    /// What the connecting or the round `instance` said as it ended.
    async fn outputs(&self, instance: &str) -> Value {
        let runs = self.engine.runs(instance, 5).await.unwrap();
        let main = runs.into_iter().find(|run| run.flow == "main").unwrap();
        self.over(&main.id).await.outputs
    }

    /// The key of each round there has been of the pipeline of `row`.
    async fn rounds(&self, row: &str) -> Vec<String> {
        let filter = ProcessFilter { behaviour: Some(BLUEPRINT.into()), limit: 100, ..Default::default() };
        let all = self.engine.processes(filter).await.unwrap();
        all.into_iter().map(|one| one.key).filter(|key| key.starts_with(&format!("sync-{row}-"))).collect()
    }

    /// That a round of `row` asked for on its timer, which waits for nothing and is over at once, begins none, and that
    /// none was begun before it.
    async fn none_begins(&self, row: &str, held_at: &str) {
        let asked = self.looks(row, json!({ "why": "every" })).await;
        let (begun, _, says) = self.came(&asked).await;
        let rounds = self.rounds(row).await;
        assert_eq!((begun, rounds), (false, Vec::new()), "the connecting held at `{held_at}`: {says}");
        assert!(
            says.starts_with("connect-data-customers-csv of ") && says.contains("was under way"),
            "{says}"
        );
    }

    async fn still_waits(&self, asked: &Applied) {
        let run = self.engine.run(asked.run.as_ref().unwrap()).await.unwrap();
        assert_eq!(run.status, RunStatus::Running, "it waits for the connecting: {}", run.outputs);
    }
}

#[tokio::test]
async fn a_file_just_connected_begins_no_round_before_its_connecting_has_ended_and_none_after_where_it_is_as_it_was()
 {
    for held_at in ["kept", "told"] {
        let (rig, connecting, row) = Rig::held(held_at).await;
        let first = rig.looks(&row, json!({ "why": "watch", "first": true })).await;
        rig.none_begins(&row, held_at).await;
        rig.still_waits(&first).await;

        rig.let_go();
        assert_eq!(rig.came(&first).await, (false, String::new(), AS_IT_WAS.into()));
        assert_eq!(rig.outputs(&connecting).await["came"], "loaded");
        assert_eq!(rig.rounds(&row).await.len(), 0);
    }
}

#[tokio::test]
async fn a_file_changed_while_it_was_being_connected_is_read_by_one_round_once_that_has_ended() {
    let (rig, _, row) = Rig::held("told").await;
    let first = rig.looks(&row, json!({ "why": "watch", "first": true })).await;
    rig.write(CHANGED);
    let changed = rig.journal.now_ms();
    rig.none_begins(&row, "told").await;

    rig.let_go();
    let (begun, round, says) = rig.came(&first).await;
    assert!(begun, "{says}");
    let read = rig.outputs(&round).await;
    assert_eq!(read["fingerprint"], json!(sources::read::fingerprint(CHANGED.as_bytes())));
    // It knows the columns the contract was approved with, so nobody is asked of them again.
    let columns: Vec<&Value> = read["columns"].as_array().unwrap().iter().map(|one| &one["name"]).collect();
    assert_eq!(columns, ["name", "age"], "{read}");
    // The change, heard once the look is over, was read by that round.
    let heard = rig.looks(&row, json!({ "why": "watch", "since": changed })).await;
    let (begun, _, says) = rig.came(&heard).await;
    assert_eq!((begun, says.as_str()), (false, "a round begun after the file changed read it as it is"));
    assert_eq!(rig.rounds(&row).await, [format!("sync-{row}-1")], "one round, numbered as the first");
}

#[tokio::test]
async fn sync_now_is_refused_while_the_file_is_still_being_connected_as_while_a_round_is_under_way() {
    for held_at in ["kept", "told"] {
        let (rig, connecting, row) = Rig::held(held_at).await;
        let rows = rig.studio.records.list("shop", TABLE, &rig.ada).await.unwrap();
        let name = rows[0].data["title"].as_str().unwrap();
        let refused = match rig.door().sync("shop", name, &rig.ada).await {
            Ok(round) => panic!("held at `{held_at}`, a round is begun: {round}"),
            Err(refused) => refused,
        };
        let says = format!("a round of {name} is under way already: it ends first");
        assert!(refused.kind == ErrorKind::Conflict && refused.message.starts_with(&says), "{refused}");

        rig.let_go();
        rig.said_of("instance.finished", &connecting).await;
        rig.door().sync("shop", name, &rig.ada).await.unwrap();
        assert_eq!(rig.rounds(&row).await, [format!("sync-{row}-1")]);
    }
}

#[tokio::test]
async fn another_pipeline_of_the_same_file_waits_for_no_connecting_that_is_not_its_own() {
    let rig = Rig::new().await;
    let connecting = rig.waiting().await;
    // Set up by hand while the proposal waits for Ada, which it may do for seven days.
    let shown = rig.door().show(&connecting, &rig.ada).await.unwrap();
    let mut by_hand = contract::read(shown["text"].as_str().unwrap()).unwrap();
    (by_hand.name, by_hand.fills) = ("By hand".into(), "by hand".into());
    let other = keep(&rig.studio, "By hand", &contract::render(&by_hand), &rig.ada).await.unwrap();
    let first = rig.looks(&other, json!({ "why": "watch", "first": true })).await;
    let (begun, round, says) = rig.came(&first).await;
    assert!(begun, "while the connecting waits for a person: {says}");
    rig.said_of("instance.finished", &round).await;

    // Nor once the connecting has kept a row, which is another.
    assert_ne!(rig.approved(&connecting).await, other);
    rig.past_kept().await;
    rig.write(CHANGED);
    let again = rig.looks(&other, json!({ "why": "watch", "check": true })).await;
    let (begun, _, says) = rig.came(&again).await;
    assert!(begun, "while the connecting has still to end: {says}");
    assert_eq!(rig.rounds(&other).await.len(), 2);
}

#[tokio::test]
async fn a_daemon_stopped_while_the_first_look_waits_for_the_connecting_begins_no_round_as_it_starts_again() {
    for held_at in ["kept", "told"] {
        let (mut rig, connecting, row) = Rig::held(held_at).await;
        let first = rig.looks(&row, json!({ "why": "watch", "first": true })).await;
        rig.none_begins(&row, held_at).await;
        rig.restart().await;
        // As `std/synced` asks as the daemon starts.
        let started = rig.looks(&row, json!({ "why": "watch", "check": true })).await;
        rig.none_begins(&row, held_at).await;

        rig.let_go();
        for asked in [&first, &started] {
            assert_eq!(rig.came(asked).await, (false, String::new(), AS_IT_WAS.into()));
        }
        assert_eq!(rig.outputs(&connecting).await["came"], "loaded");
        assert_eq!(rig.rounds(&row).await.len(), 0);
    }
}
