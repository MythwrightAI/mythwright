//! The same with the runner, which proves that it can happen in this
//! order: a stage that ships is applied on an engine of its own, with
//! stand-ins for the board, and its line is held by a step that waits
//! until the test lets it go. Nothing here waits on time.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use behaviour::{ActionSpec, Failed, Hears, Meta};
use journal::{Journal, Logs, Order};
use kernel::{BoxFut, Event, Fields, ManualClock, Principal, Source};
use runner::{ActionCx, ActionResult, Apply, Engine, Registry};
use tokio::sync::Semaphore;

use super::*;

/// How long something is waited for before the test fails for it.
const PATIENCE: Duration = Duration::from_secs(20);

mod left;

/// What a stage begins for a card here, which ends with what it says.
struct Thing(Meta, Value);

impl Behaviour for Thing {
    fn meta(&self) -> &Meta {
        &self.0
    }

    fn next(&self, _: &Value) -> Result<Value, Failed> {
        Ok(json!({ "end": "done", "said": self.1 }))
    }
}

/// One that stands until it is stopped.
fn thing() -> Arc<dyn Behaviour> {
    let hears = vec![Hears { on: "never.said".into(), ..Hears::default() }];
    Arc::new(Thing(Meta { hears, ..named("test/thing") }, json!({})))
}

/// A merge that something is in the way of.
fn stuck() -> Arc<dyn Behaviour> {
    Arc::new(Thing(named("test/stuck"), json!({ "came": "left", "says": "Something is in the way." })))
}

fn named(name: &str) -> Meta {
    let ends = vec!["done".into()];
    Meta { name: name.into(), version: "1".into(), takes_more: true, ends, ..Meta::default() }
}

/// What the stand-ins share with the test.
#[derive(Default)]
struct Shared {
    /// The cards in the stage's column.
    column: Mutex<Vec<String>>,
    /// The steps that wait until they are let go, by name.
    held: Mutex<HashMap<String, Arc<Semaphore>>>,
    /// Whether the stage is for none of its cards, so that each passes through it.
    passes: AtomicBool,
}

/// One of the board's actions, stood in for.
async fn board(
    name: String,
    cx: ActionCx,
    args: Fields,
    shared: Arc<Shared>,
    column: String,
) -> ActionResult {
    let held = shared.held.lock().unwrap().get(cx.step()).cloned();
    if let Some(held) = held {
        cx.emit("test.reached", json!({ "step": cx.step() })).await?;
        held.acquire().await.unwrap().forget();
    }
    Ok(match name.as_str() {
        "board.get" => {
            json!({ "id": args["id"], "title": "A card", "status": column, "moved": [], "more": {} })
        }
        "board.list" if args.get("status") == Some(&json!(column)) => {
            json!({ "ids": *shared.column.lock().unwrap(), "items": [] })
        }
        "board.list" => json!({ "ids": [], "items": [], "columns": [] }),
        "item.passes" => {
            json!({ "passes": shared.passes.load(Ordering::SeqCst), "to": "done", "why": "it is a bug" })
        }
        _ => json!({}),
    })
}

struct Rig {
    engine: Engine,
    journal: Journal,
    order: Arc<Order>,
    shared: Arc<Shared>,
    dir: std::path::PathBuf,
    stage: String,
    row: Value,
    segments: Value,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.engine.halt();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Rig {
    async fn new(name: &str, version: &str) -> Rig {
        let journal = Journal::memory(Arc::new(ManualClock::new())).await.unwrap();
        let order = Arc::new(Order::default());
        journal.orders_by(order.clone());
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("emptied-{}", kernel::id::secret()));
        let shared = Arc::new(Shared::default());
        let mut row = row(does(name));
        // Where a review is begun, or something is for each card, it is the thing of this suite.
        for (cell, value) in
            [("review", "test/thing"), ("begins", "test/thing"), ("does", "look-in"), ("pass", "done")]
        {
            row[cell] = json!(value);
        }
        let column = row["column"].as_str().unwrap().to_string();

        let mut shipped = behaviours::shipped();
        shipped.add(thing());
        shipped.add(stuck());
        // What decides is what ships; what reads or writes the board, and
        // everything else a stage or what ships may do, is stood in for.
        let mut registry = Registry::new();
        deciding::work::register(&mut registry);
        deciding::reviews::register(&mut registry);
        deciding::decided::register(&mut registry);
        deciding::segments::register(&mut registry);
        let mut names: Vec<String> = shipped.all().flat_map(|one| one.meta().does.clone()).collect();
        names.sort();
        names.dedup();
        for name in names {
            if registry.get(&name).is_some() {
                continue;
            }
            let (shared, column) = (shared.clone(), column.clone());
            let spec = ActionSpec::new(&name, "Stood in for.").open().idempotent();
            registry.add_fn(spec, move |cx, args| -> BoxFut<'static, ActionResult> {
                Box::pin(board(name.clone(), cx, args, shared.clone(), column.clone()))
            });
        }
        let engine = Engine::new(journal.clone(), Logs::new(dir.clone()), registry).await.unwrap();
        engine.set_behaviours(Arc::new(shipped));
        let stage = format!("{name}@{version}");
        Rig { engine, journal, order, shared, dir, stage, row, segments: json!([]) }
    }

    /// Applies the stage with `cells` of its row changed, as its fleet
    /// does: the run that takes it in, which may not have begun.
    async fn apply(&mut self, cells: Value) -> String {
        self.row.as_object_mut().unwrap().extend(cells.as_object().cloned().unwrap());
        let params = json!({
            "project": "shop", "channel": "shop", "pool": "shop/ready", "row": self.row, "segments": self.segments,
        });
        let request = Apply {
            params: kernel::fields(params),
            key: Some("stage".into()),
            project: Some("shop".into()),
            ..Apply::new(self.stage.clone(), Principal::system())
        };
        self.engine.apply(request).await.unwrap().run.expect("a run was begun")
    }

    async fn taken(&self, run: &str) {
        let ended = self.soon("the stage to take its row", self.engine.wait_run(run)).await.unwrap();
        assert_eq!(ended.error, None);
    }

    fn hold(&self, step: &str) {
        self.shared.held.lock().unwrap().insert(step.into(), Arc::new(Semaphore::new(0)));
    }

    /// Lets go the one that waits at `step`, and whatever comes to it after.
    fn let_go(&self, step: &str) {
        self.shared.held.lock().unwrap().remove(step).unwrap().add_permits(1);
    }

    async fn reached(&self, step: &str) {
        self.event("test.reached", 1, |event| event.data["step"] == step).await;
    }

    /// Waits until `times` events of `topic` that are `wanted` were said.
    async fn event(&self, topic: &str, times: usize, wanted: impl Fn(&Event) -> bool) {
        let mut follow = self.order.follow_every(&self.journal, topic);
        self.soon(&format!("{times} of `{topic}`"), async {
            let mut found = 0;
            while found < times {
                found += usize::from(wanted(&follow.next().await.unwrap()));
            }
        })
        .await
    }

    /// How many events of `topic` are `wanted`, so far.
    async fn count(&self, topic: &str, wanted: impl Fn(&Event) -> bool) -> usize {
        let query = journal::EventQuery { topics: topic.into(), limit: 1000, ..Default::default() };
        self.journal.read(query).await.unwrap().iter().filter(|event| wanted(event)).count()
    }

    /// How many events of `topic` name `card`, so far.
    async fn said(&self, topic: &str, card: &str) -> usize {
        self.count(topic, |event| event.data["card"] == card || event.data["about"] == card).await
    }

    /// How often the card was begun: a turn asked for, where it is worked;
    /// elsewhere something started that is called by its name.
    async fn begun(&self, card: &str) -> usize {
        let started = |event: &Event| {
            event.data["blueprint"] == "test/thing@1" && event.data["key"].as_str().unwrap().contains(card)
        };
        match self.stage.starts_with("std/working") {
            true => self.said("pool.asked", card).await,
            false => self.count("instance.started", started).await,
        }
    }

    async fn emit(&self, topic: &str, data: Value) {
        self.journal.emit(topic, Source::default(), data).await.unwrap();
    }

    /// Lets the journal go on until the stage's `updated` has its place written past the stage's beginning. An
    /// event a handler of the line passes by is written as heard only once 256 numbers have gone by: a stage just
    /// begun hears its beginning again as it is carried over, ahead of all else, and takes its row in there. One
    /// that has stood for a card or two does not.
    async fn stood_a_while(&self) {
        let began = self.journal.last_seq();
        for _ in 0..300 {
            self.emit("noise.said", json!({})).await;
        }
        self.emit("instance.active", json!({ "outputs": {} })).await;
        let place = || {
            self.journal.db().call(|db| {
                let place = "SELECT p.seq FROM places p JOIN instances i ON i.id = p.instance
                             WHERE p.handler = 'updated' AND i.key = 'stage'";
                db.query_row(place, [], |row| row.get::<_, i64>(0))
            })
        };
        self.soon("the stage's place to be written", async {
            while place().await.unwrap() < began as i64 {
                tokio::task::yield_now().await;
            }
        })
        .await
    }

    async fn soon<T>(&self, what: &str, work: impl Future<Output = T>) -> T {
        if let Ok(value) = tokio::time::timeout(PATIENCE, work).await {
            return value;
        }
        // With what was passed on and not kept: which runs began and ended.
        let query = journal::EventQuery { limit: 200, newest_first: true, ..Default::default() };
        let events = self.order.read_every(&self.journal, query).await.unwrap_or_default();
        let last: Vec<String> =
            events.iter().map(|one| format!("{} {} {}", one.seq, one.topic, one.data)).collect();
        panic!("timed out waiting for: {what}\n{}", last.join("\n"))
    }
}

/// What came of the card that was due as the role emptied.
struct Came {
    /// How often it was begun, or its turn asked for, once somebody was back.
    begun: usize,
    /// How often it was said to wait for a person.
    waits: usize,
    /// How many looks at the column found it, after the one that said it due as the role emptied.
    looks: usize,
}

/// A stage at work, whose column is being looked at as its role empties: the card in it is said to be due, and is
/// asked about with nobody there, while the stage's line is still held by what it heard before. Then the role is
/// filled again.
async fn emptied_and_filled(name: &'static str, version: &'static str) -> Came {
    let hears = BEFORE.iter().find(|(one, ..)| *one == name).unwrap().2;
    let (flow, begins) = (format!("on.{hears}"), name != "std/working");
    let topic = if name == "std/reviewing" { "review.due" } else { "stage.due" };
    let mut rig = Rig::new(name, version).await;
    let run = rig.apply(json!({ "agents": 1 })).await;
    rig.taken(&run).await;
    rig.event("run.finished", 1, |event| event.data["flow"] == "on.first").await;

    rig.stood_a_while().await;

    // A person changes which cards it is for, and the stage looks at its column.
    *rig.shared.column.lock().unwrap() = vec!["shop-1".into()];
    rig.hold("look-waiting");
    rig.hold("board");
    let run = rig.apply(json!({ "only": [] })).await;
    rig.taken(&run).await;
    rig.reached("look-waiting").await;

    // The team is stopped. Its stage takes no more from here, and takes the row in once that look has ended.
    let emptied = rig.apply(json!({ "agents": 0 })).await;
    rig.let_go("look-waiting");
    rig.taken(&emptied).await;
    assert_eq!(rig.said(topic, "shop-1").await, 1);
    // The line is held by what the stage had heard before: `updated` waits behind it with the row at 0.
    rig.reached("board").await;
    let filled = match begins {
        // The card takes its own turn, beside the line: it finds nobody, and is over.
        true => {
            rig.event("run.finished", 1, |event| event.data["flow"] == flow).await;
            let filled = rig.apply(json!({ "agents": 1 })).await;
            rig.let_go("board");
            filled
        }
        // Where cards are worked it is of the line, and ahead of `updated`.
        false => {
            rig.hold("card");
            rig.let_go("board");
            rig.reached("card").await;
            let filled = rig.apply(json!({ "agents": 1 })).await;
            rig.let_go("card");
            filled
        }
    };
    rig.taken(&filled).await;

    // What held another card is pressed. That is heard in the stage's line, after everything it had heard before.
    let column = rig.row["column"].clone();
    let pressed = json!({ "id": "shop-2", "project": "shop", "status": column, "released": true });
    rig.emit("board.item.pressed", pressed).await;
    rig.event(topic, 1, |event| event.data["card"] == "shop-2").await;
    let due = rig.said(topic, "shop-1").await + 1;
    rig.event("run.finished", due, |event| event.data["flow"] == flow).await;
    assert_eq!(rig.begun("shop-2").await, 1, "the one that came after is begun as any is");
    Came {
        begun: rig.begun("shop-1").await,
        waits: rig.said("card.waits", "shop-1").await,
        looks: rig.count(topic, |event| event.data["card"] == "shop-1").await - 1,
    }
}

#[tokio::test]
async fn before_a_card_to_be_planned_was_never_begun_though_somebody_was_back() {
    assert_eq!(emptied_and_filled("std/planning", "9").await.begun, 0);
}

#[tokio::test]
async fn before_a_card_to_be_worked_never_asked_for_its_turn_though_somebody_was_back() {
    assert_eq!(emptied_and_filled("std/working", "26").await.begun, 0);
}

#[tokio::test]
async fn before_a_card_to_be_reviewed_waited_for_a_person_though_a_reviewer_was_back() {
    let came = emptied_and_filled("std/reviewing", "23").await;
    assert_eq!((came.begun, came.waits), (0, 1));
}

#[tokio::test]
async fn a_card_to_be_planned_that_came_as_the_role_emptied_is_begun_once_when_somebody_is_back() {
    let came = emptied_and_filled("std/planning", "10").await;
    assert_eq!((came.begun, came.looks), (1, 1));
}

#[tokio::test]
async fn a_card_to_be_worked_that_came_as_the_role_emptied_asks_for_its_turn_when_somebody_is_back() {
    let came = emptied_and_filled("std/working", "27").await;
    assert_eq!((came.begun, came.looks), (1, 1));
}

#[tokio::test]
async fn a_card_to_be_reviewed_that_came_as_the_role_emptied_is_reviewed_once_when_a_reviewer_is_back() {
    let came = emptied_and_filled("std/reviewing", "24").await;
    assert_eq!((came.begun, came.waits, came.looks), (1, 1, 1));
}

#[tokio::test]
async fn a_row_changed_once_is_looked_at_once_by_a_stage_that_hears_its_beginning_again() {
    // A stage just begun is told twice that it is active as it is carried over: of its beginning, which it had
    // passed by, and of the change.
    for (name, version) in [("std/planning", "10"), ("std/working", "27"), ("std/reviewing", "24")] {
        let topic = if name == "std/reviewing" { "review.due" } else { "stage.due" };
        let mut rig = Rig::new(name, version).await;
        let run = rig.apply(json!({ "agents": 1 })).await;
        rig.taken(&run).await;
        rig.event("run.finished", 1, |event| event.data["flow"] == "on.first").await;
        *rig.shared.column.lock().unwrap() = vec!["shop-1".into()];
        let run = rig.apply(json!({ "restarts": 9 })).await;
        rig.taken(&run).await;
        // Heard in the stage's line, after everything it had heard before.
        let column = rig.row["column"].clone();
        let pressed = json!({ "id": "shop-2", "project": "shop", "status": column, "released": true });
        rig.emit("board.item.pressed", pressed).await;
        rig.event(topic, 1, |event| event.data["card"] == "shop-2").await;
        assert_eq!(rig.said(topic, "shop-1").await, 1, "{name}");
    }
}
