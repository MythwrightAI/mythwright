//! A project's work stopped by either choice of the confirmation (decision 0048): terminate cuts what is at work beside
//! the conductor, and safe stop lets it finish. Either way nothing new begins from the first moment: no run is asked
//! what comes next, and no step is tried again, until it is started. Start pressed while it is being stopped cuts
//! nothing, and terminate pressed over a safe stop cuts at once.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use behaviour::{Shipped, View};
use kernel::BoxFut;
use runner::{AroundHold, Hold, How, RunStatus, Stands};
use serde_json::{Value, json};

use crate::Rig;
use crate::behaved::{add, meta, staged};

use super::alone::{in_memory, several};

const HELD: &str = "zone";

/// How often `test/asked-once-more` was asked, whoever played it: it is played by one test.
static ASKED: AtomicUsize = AtomicUsize::new(0);

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

/// What cannot be cut, beside a step that fails once and is tried again ten seconds later; then one thing more.
fn retried(view: &View) -> Value {
    let mut flaky = one("flaky", "test.flaky", json!({ "times": 1 }));
    flaky["retry"] = json!({ "max": 1, "backoff": "10s" });
    let stages = [
        vec![one("push", "test.once", json!({ "name": "retried-push" })), flaky],
        vec![one("after", "test.mark", json!({ "key": "retried-after" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Two things that cannot be cut, and then one thing more; counting each time it is asked.
fn asked_once_more(view: &View) -> Value {
    ASKED.fetch_add(1, Ordering::SeqCst);
    let stages = [
        vec![
            one("push", "test.once", json!({ "name": "asked-push" })),
            one("send", "test.once", json!({ "name": "asked-send" })),
        ],
        vec![one("after", "test.mark", json!({ "key": "asked-after" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Waits an hour, then one thing more.
fn waits_an_hour(view: &View) -> Value {
    let stages = [
        vec![one("wait", "wait", json!({ "for": "1h" }))],
        vec![one("after", "test.mark", json!({ "key": "waited-after" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    add(shipped, meta("test/waits-an-hour", &["test.mark"], &["done"]), waits_an_hour);
    add(shipped, meta("test/retried", &["test.once", "test.flaky", "test.mark"], &["done"]), retried);
    add(shipped, meta("test/asked-once-more", &["test.once", "test.mark"], &["done"]), asked_once_more);
}

/// What is at work for a project beside its conductor, as an agent's turn is: said, finished, or cut.
#[derive(Default)]
struct Busy {
    working: Mutex<Vec<String>>,
    cut: AtomicUsize,
    told: AtomicUsize,
    gone_on: AtomicUsize,
    /// Where set, going on waits until it is let go: a start that is under way for as long as the test says.
    going: Mutex<Option<Arc<tokio::sync::Semaphore>>>,
}

impl Busy {
    fn work(&self, what: &str) {
        self.working.lock().unwrap().push(what.to_string());
    }

    /// Its work comes to its end, and the project's journal says something, as a turn's ending does.
    async fn finish(&self, rig: &Rig) {
        self.working.lock().unwrap().clear();
        let own = rig.journal.of_project(HELD).expect("the project has a journal of its own");
        own.emit("a.thing", kernel::Source::actor("user:ada"), json!({ "project": HELD })).await.unwrap();
    }

    fn counts(&self) -> (usize, usize, usize) {
        let count = |one: &AtomicUsize| one.load(Ordering::SeqCst);
        (count(&self.told), count(&self.cut), count(&self.gone_on))
    }
}

struct Beside(Arc<Busy>);

impl AroundHold for Beside {
    fn stopping(&self, _project: String) {
        self.0.told.fetch_add(1, Ordering::SeqCst);
    }

    fn at_work(&self, _project: String) -> BoxFut<'static, Vec<String>> {
        let now = self.0.working.lock().unwrap().clone();
        Box::pin(async move { now })
    }

    fn ended(&self, _project: String) -> BoxFut<'static, Vec<String>> {
        let cut: Vec<String> = std::mem::take(&mut *self.0.working.lock().unwrap());
        self.0.cut.fetch_add(cut.len(), Ordering::SeqCst);
        Box::pin(async move { cut })
    }

    fn goes_on(&self, _project: String) -> BoxFut<'static, ()> {
        self.0.gone_on.fetch_add(1, Ordering::SeqCst);
        let going = self.0.going.lock().unwrap().clone();
        Box::pin(async move {
            if let Some(going) = going {
                going.acquire().await.unwrap().forget();
            }
        })
    }
}

fn hold(how: How) -> Hold {
    Hold {
        stands: Stands::Holding,
        how,
        since: 0,
        by: "user:ada".into(),
        by_name: "Ada".into(),
        through: None,
        until: None,
        keeps_services: false,
    }
}

async fn rig() -> (Rig, Arc<Busy>) {
    let rig = in_memory().await;
    rig.journal.own(HELD).await.unwrap();
    let busy = Arc::new(Busy::default());
    rig.engine.on_hold(Arc::new(Beside(busy.clone())));
    (rig, busy)
}

async fn until(rig: &Rig, stands: Option<Stands>) {
    let engine = rig.engine.clone();
    let there = tokio::spawn(async move { engine.until_held(HELD, |now| now == stands).await });
    rig.soon("the hold to come so far", there).await.unwrap();
}

/// Lets whatever would go on of itself go on.
async fn settle() {
    for _ in 0..500 {
        tokio::task::yield_now().await;
    }
}

async fn ok(rig: &Rig, run: Option<String>) {
    let (engine, id) = (rig.engine.clone(), run.unwrap());
    let run = rig.soon("its run", tokio::spawn(async move { engine.wait_run(&id).await })).await;
    assert_eq!(run.unwrap().unwrap().status, RunStatus::Ok);
}

#[tokio::test]
async fn a_step_due_to_be_tried_again_while_its_project_is_being_stopped_is_tried_only_once_it_is_started() {
    if !several() {
        return;
    }
    let (rig, _) = rig().await;
    let applied = rig.engine.apply(rig_request(&rig, "behaviour:test/retried@1")).await.unwrap();
    rig.reached("retried-push").await;
    let sleeps = rig.clock.sleep_count();
    rig.event("step.retrying", |_| true).await;
    rig.engine.hold(HELD, hold(How::Terminate)).await.unwrap();
    // The try is due while what may not be cut holds the project at stopping.
    rig.advance_after(sleeps, 1, "10s").await;
    settle().await;
    let tries = || rig.shared.counted("flaky:").iter().map(|(_, n)| n).sum::<u64>();
    assert_eq!(tries(), 1, "it was not tried again");
    rig.open("retried-push");
    until(&rig, Some(Stands::Held)).await;
    assert_eq!((tries(), rig.shared.count("retried-after")), (1, 0));

    // Taken up as a restart takes it up, it waits its time again, and is tried with no try spent.
    rig.engine.start_again(HELD, ("user:ada", "Ada")).await.unwrap();
    let (engine, id) = (rig.engine.clone(), applied.run.unwrap());
    let ended = async {
        loop {
            let run = engine.run(&id).await.unwrap();
            if run.status != RunStatus::Running {
                return run.status;
            }
            rig.clock.advance(std::time::Duration::from_secs(10));
            settle().await;
        }
    };
    assert_eq!(rig.soon("its run", ended).await, RunStatus::Ok);
    assert_eq!((tries(), rig.shared.count("retried-after")), (2, 1), "tried once more, and went on");
}

#[tokio::test]
async fn a_run_whose_step_ends_while_its_project_is_being_stopped_is_asked_nothing_until_it_is_started() {
    if !several() {
        return;
    }
    let (rig, _) = rig().await;
    let applied = rig.engine.apply(rig_request(&rig, "behaviour:test/asked-once-more@1")).await.unwrap();
    rig.reached("asked-push").await;
    rig.reached("asked-send").await;
    rig.engine.hold(HELD, hold(How::Terminate)).await.unwrap();
    let asked = ASKED.load(Ordering::SeqCst);
    // One of the two ends; the other holds the project at stopping.
    rig.open("asked-push");
    rig.event("step.finished", |event| event.source.step.as_deref() == Some("push")).await;
    settle().await;
    assert_eq!(ASKED.load(Ordering::SeqCst), asked, "its run was not asked what comes next");
    rig.open("asked-send");
    until(&rig, Some(Stands::Held)).await;

    rig.engine.start_again(HELD, ("user:ada", "Ada")).await.unwrap();
    ok(&rig, applied.run).await;
    assert!(ASKED.load(Ordering::SeqCst) > asked);
    assert_eq!((rig.shared.count("once"), rig.shared.count("asked-after")), (2, 1), "each once");
}

#[tokio::test]
async fn a_safe_stop_lets_what_is_at_work_finish_and_terminate_pressed_over_it_cuts_it_now() {
    if !several() {
        return;
    }
    let (rig, busy) = rig().await;
    busy.work("an agent is working on zone-1");
    let now = rig.engine.at_work(HELD).await;
    assert_eq!(now.cut, ["an agent is working on zone-1"], "what the confirmation says");
    assert!(now.finishes.is_empty());

    assert!(rig.engine.hold(HELD, hold(How::Safe)).await.unwrap());
    assert_eq!(busy.counts(), (1, 0, 0), "told at once that nothing new begins");
    settle().await;
    assert_eq!(rig.engine.hold_of(HELD).unwrap().stands, Stands::Holding, "it waits for the work in hand");
    busy.finish(&rig).await;
    until(&rig, Some(Stands::Held)).await;
    assert_eq!(busy.counts().1, 0, "nothing was cut");
    rig.engine.start_again(HELD, ("user:ada", "Ada")).await.unwrap();
    until(&rig, None).await;
    assert_eq!(busy.counts().2, 1);

    // Again; and while it waits, terminate is pressed.
    busy.work("an agent is working on zone-2");
    rig.engine.hold(HELD, hold(How::Safe)).await.unwrap();
    settle().await;
    assert_eq!(rig.engine.hold_of(HELD).unwrap().stands, Stands::Holding);
    assert!(rig.engine.hold(HELD, hold(How::Terminate)).await.unwrap(), "pressed over it");
    until(&rig, Some(Stands::Held)).await;
    assert_eq!(rig.engine.hold_of(HELD).unwrap().how, How::Terminate);
    assert_eq!(busy.counts().1, 1, "cut now");
    let held = rig.events("project.held").await;
    let held = &held.last().unwrap().data;
    assert!(held["ended"].to_string().contains("zone-2"), "{held}");
}

#[tokio::test]
async fn start_pressed_while_it_is_being_stopped_cuts_nothing_and_what_waited_goes_on() {
    if !several() {
        return;
    }
    let (rig, busy) = rig().await;
    let slow = rig.engine.apply(rig_request(&rig, "behaviour:test/held-around@1")).await.unwrap();
    rig.reached("slow").await;
    busy.work("an agent is working on zone-3");
    rig.engine.hold(HELD, hold(How::Safe)).await.unwrap();
    rig.open("slow");
    settle().await;
    assert_eq!(rig.shared.count("around-after"), 0, "nothing new began");

    assert!(rig.engine.start_again(HELD, ("user:ada", "Ada")).await.unwrap(), "started while stopping");
    until(&rig, None).await;
    assert_eq!(busy.counts(), (1, 0, 1), "nothing was cut, and it went on");
    assert_eq!(rig.topics("project.going_on,project.back_on").await, ["project.going_on", "project.back_on"]);
    ok(&rig, slow.run).await;
    assert_eq!(rig.shared.count("around-after"), 1);
}

fn rig_request(rig: &Rig, source: &str) -> runner::Apply {
    runner::Apply { project: Some(HELD.into()), ..rig.request(source, json!({})) }
}

#[tokio::test]
async fn a_wait_counts_only_the_time_its_projects_work_went_on() {
    if !several() {
        return;
    }
    let (rig, _) = rig().await;
    let applied = rig.engine.apply(rig_request(&rig, "behaviour:test/waits-an-hour@1")).await.unwrap();
    let waits = rig.event("step.waiting", |event| event.source.step.as_deref() == Some("wait")).await;
    let first = waits.data["until"].as_i64().unwrap();
    // A quarter of an hour goes by, and then the work is held for a night.
    rig.clock.advance(std::time::Duration::from_secs(15 * 60));
    let since = kernel::Clock::now_ms(&rig.clock);
    rig.engine.hold(HELD, Hold { since, ..hold(How::Terminate) }).await.unwrap();
    until(&rig, Some(Stands::Held)).await;
    rig.clock.advance(std::time::Duration::from_secs(10 * 3600));
    let mark = rig.mark();
    rig.engine.start_again(HELD, ("user:ada", "Ada")).await.unwrap();
    let waits = rig.event("step.waiting", |event| event.seq > mark).await;
    let held = waits.data["until"].as_i64().unwrap() - first;
    assert_eq!(
        held,
        10 * 3_600_000,
        "moved on by the night it was held, and three quarters of an hour left of it"
    );
    assert_eq!(rig.shared.count("waited-after"), 0);
    rig.clock.advance(std::time::Duration::from_secs(45 * 60));
    ok(&rig, applied.run).await;
    assert_eq!(rig.shared.count("waited-after"), 1);
}

#[tokio::test]
async fn stop_pressed_while_it_is_being_started_again_waits_for_the_start_and_then_stops_it() {
    if !several() {
        return;
    }
    let (rig, busy) = rig().await;
    rig.engine.hold(HELD, hold(How::Terminate)).await.unwrap();
    until(&rig, Some(Stands::Held)).await;
    // Started again, and its start held under way.
    let going = Arc::new(tokio::sync::Semaphore::new(0));
    *busy.going.lock().unwrap() = Some(going.clone());
    rig.engine.start_again(HELD, ("user:ada", "Ada")).await.unwrap();
    assert_eq!(rig.engine.hold_of(HELD).unwrap().stands, Stands::GoingOn);

    // Stop pressed meanwhile is no error: it waits for the start, and then stops it.
    let (engine, pressed) = (rig.engine.clone(), hold(How::Terminate));
    let stopping = tokio::spawn(async move { engine.hold(HELD, pressed).await });
    settle().await;
    assert!(!stopping.is_finished(), "it waits while the start is under way");
    going.add_permits(1);
    let stopped = rig.soon("the stop", stopping).await.unwrap();
    assert!(stopped.unwrap(), "it was stopped");
    until(&rig, Some(Stands::Held)).await;
    assert_eq!(
        rig.topics("project.holding,project.going_on,project.back_on").await,
        ["project.holding", "project.going_on", "project.back_on", "project.holding"]
    );
}

#[tokio::test]
async fn a_restart_finishes_a_start_once_without_saying_it_began_again() {
    if !several() {
        return;
    }
    let (mut rig, busy) = rig().await;
    rig.engine.hold(HELD, hold(How::Terminate)).await.unwrap();
    until(&rig, Some(Stands::Held)).await;
    *busy.going.lock().unwrap() = Some(Arc::new(tokio::sync::Semaphore::new(0)));
    rig.engine.start_again(HELD, ("user:ben", "Ben")).await.unwrap();
    assert_eq!(rig.topics("project.going_on,project.back_on").await, ["project.going_on"]);
    rig.restart().await;
    rig.engine.finish_holds().await;
    assert!(rig.engine.hold_of(HELD).is_none());
    rig.restart().await;
    rig.engine.finish_holds().await;
    super::held::started_once(&rig).await;
}

/// Listen before pressing, and read memory directly when the journal tells us, without another database turn.
async fn sees(rig: &Rig, topic: &str, stands: Option<Stands>, quiet: bool, press: impl Future<Output = ()>) {
    let mut live = rig.journal.of_project(HELD).unwrap().live();
    let listen = async {
        loop {
            let event = live.recv().await.unwrap();
            if event.topic == topic {
                return (
                    rig.engine.hold_of(HELD).map(|hold| hold.stands),
                    rig.engine.quiet_of(HELD).is_some(),
                );
            }
        }
    };
    let (seen, ()) = tokio::join!(biased; rig.soon(topic, listen), press);
    assert_eq!(seen, (stands, quiet), "{topic}");
}

#[tokio::test]
async fn a_listener_reads_each_change_of_work_as_it_is_said() {
    if !several() {
        return;
    }
    let (rig, busy) = rig().await;
    let by = ("user:ada", "Ada");
    let since = rig.journal.now_ms();
    let quiet = runner::Quieted {
        since,
        until: since + 60000,
        by: by.0.into(),
        by_name: by.1.into(),
        through: None,
        nice: 10,
        heavy_waits: true,
        at_once: None,
    };
    sees(&rig, "project.quiet", None, true, async {
        rig.engine.turn_down(HELD, quiet).await.unwrap();
    })
    .await;
    sees(&rig, "project.quiet_over", None, false, async {
        rig.engine.turn_up(HELD, by).await.unwrap();
    })
    .await;
    busy.work("still working");
    sees(&rig, "project.holding", Some(Stands::Holding), false, async {
        rig.engine.hold(HELD, hold(How::Safe)).await.unwrap();
    })
    .await;
    sees(&rig, "project.held", Some(Stands::Held), false, busy.finish(&rig)).await;
    let going = Arc::new(tokio::sync::Semaphore::new(0));
    *busy.going.lock().unwrap() = Some(going.clone());
    sees(&rig, "project.going_on", Some(Stands::GoingOn), false, async {
        rig.engine.start_again(HELD, by).await.unwrap();
    })
    .await;
    sees(&rig, "project.back_on", None, false, async { going.add_permits(1) }).await;
}
