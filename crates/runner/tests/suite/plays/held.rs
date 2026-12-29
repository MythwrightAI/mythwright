//! One project's work held and gone on with, at every place (decision 0048).
//!
//! The scenario of a conductor stopped alone (`alone.rs`) is played again with
//! the project held just after each place it passed, until nothing of it is at
//! work, and started again: it comes to what it comes to with nothing in its
//! way, the other projects going on meanwhile. Then what a hold promises: an
//! apply refused, what its behaviours do around it, a step let finish and one
//! cut, and a daemon stopped while it is
//! held, as it is being held, and as it goes on.

use std::sync::Arc;

use behaviour::{Hears, Shipped, Stop, ValueType, View};
use runner::{ActionError, Apply, Hold, Registry, RunStatus, Stands};
use serde_json::{Value, json};

use crate::anywhere::Place;
use crate::behaved::{add, meta, staged};

use crate::{Rig, Shared, action};

use super::alone::{How, in_memory, of_the_stop, several, stopped_alone, stopped_by_another};

const HELD: &str = "zone";

/// `test.once`: what cannot be done twice, and keeps no place to be taken up from; done once its gate is opened.
pub fn stand_ins(registry: &mut Registry, shared: &Arc<Shared>) {
    action(
        registry,
        behaviour::ActionSpec::new("test.once", "Wait at a gate, and be done once.").required(
            "name",
            ValueType::String,
            "which gate",
        ),
        shared,
        |cx, args, shared| async move {
            let name = args["name"].as_str().unwrap_or_default().to_string();
            cx.emit("test.reached", json!({ "gate": name }))
                .await
                .map_err(|err| ActionError::new(err.message))?;
            let gate = shared.gate(&name);
            gate.acquire().await.unwrap().forget();
            shared.bump("once");
            Ok(json!({}))
        },
    );
}

fn hold(stands: Stands) -> Hold {
    let (by, by_name) = ("user:ada".into(), "Ada".into());
    Hold {
        stands,
        how: runner::How::Terminate,
        since: 0,
        by,
        by_name,
        through: None,
        until: None,
        keeps_services: false,
    }
}

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

/// Waits where its place is kept, then does one thing more; and lets go of something as it is held, and takes it again.
fn held_around(view: &View) -> Value {
    let stages = [
        vec![one("slow", "test.durable", json!({ "name": "slow" }))],
        vec![one("after", "test.mark", json!({ "key": "around-after" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Does what cannot be done twice and keeps no place, and then one thing more.
fn not_cut(view: &View) -> Value {
    let stages = [
        vec![one("push", "test.once", json!({ "name": "push" }))],
        vec![one("after", "test.mark", json!({ "key": "push-after" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Says itself that its step is let finish, though its action keeps its place.
fn says_finish(view: &View) -> Value {
    let mut push = one("push", "test.durable", json!({ "name": "said" }));
    push["finish"] = json!(true);
    let stages = [vec![push], vec![one("after", "test.mark", json!({ "key": "said-after" }))]];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Marks each thing it is given.
fn marks(view: &View) -> Value {
    match view.heard.is_null() {
        true => json!({ "end": "done" }),
        false => staged(
            view,
            &[vec![one("mark", "test.mark", json!({ "key": "marked" }))]],
            json!({ "end": "done" }),
        ),
    }
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut around = meta("test/held-around", &["test.durable", "test.mark"], &["done"]);
    let mark = |key: &str| Stop {
        does: "test.mark".into(),
        with: json!({ "key": key }).as_object().cloned().unwrap_or_default(),
        when: None,
    };
    around.held = vec![mark("let-go")];
    around.goes_on = vec![mark("taken-again")];
    add(shipped, around, held_around);
    let mut waiting = meta("test/starting", &["test.once", "test.mark"], &["done"]);
    waiting.hears =
        vec![Hears { name: Some("asked".into()), on: "a.thing".into(), outside: true, ..Hears::default() }];
    waiting.goes_on = vec![Stop {
        does: "test.once".into(),
        with: json!({ "name": "starting" }).as_object().unwrap().clone(),
        when: None,
    }];
    add(shipped, waiting, marks);
    add(shipped, meta("test/not-cut", &["test.once", "test.mark"], &["done"]), not_cut);
    add(shipped, meta("test/says-finish", &["test.durable", "test.mark"], &["done"]), says_finish);
    let mut marking = meta("test/held-marks", &["test.mark"], &["done"]);
    marking.hears =
        vec![Hears { name: Some("asked".into()), on: "a.thing".into(), outside: true, ..Hears::default() }];
    add(shipped, marking, marks);
}

async fn rig() -> Rig {
    let rig = in_memory().await;
    rig.journal.own(HELD).await.unwrap();
    rig
}

fn of_it(rig: &Rig, source: &str) -> Apply {
    Apply { project: Some(HELD.into()), ..rig.request(source, json!({})) }
}

async fn until(rig: &Rig, stands: Option<Stands>) {
    let engine = rig.engine.clone();
    let there = tokio::spawn(async move { engine.until_held(HELD, |now| now == stands).await });
    rig.soon("the hold to come so far", there).await.unwrap();
}

#[tokio::test]
async fn a_projects_work_held_anywhere_and_started_again_comes_to_the_same_and_the_others_go_on() {
    if !several() {
        return;
    }
    let at = |place: &Place| place.behaviour == "test/hand@1" || of_the_stop(place);
    let (usual, places) = stopped_alone(&stopped_by_another(), HELD, at, How::Held).await;
    assert_eq!(usual["said"]["a.done"], 1, "{usual}");
    assert!(places >= 12, "{places} places were played");
}

#[tokio::test]
async fn what_is_held_begins_nothing_keeps_what_it_had_in_hand_and_takes_it_up_once() {
    if !several() {
        return;
    }
    let rig = rig().await;
    let slow = rig.engine.apply(of_it(&rig, "behaviour:test/held-around@1")).await.unwrap();
    let marks = rig.engine.apply(of_it(&rig, "behaviour:test/held-marks@1")).await.unwrap();
    rig.finished(&marks).await;
    rig.reached("slow").await;

    assert!(rig.engine.hold(HELD, hold(Stands::Holding)).await.unwrap());
    assert!(!rig.engine.hold(HELD, hold(Stands::Holding)).await.unwrap(), "it is held once");
    until(&rig, Some(Stands::Held)).await;
    assert_eq!(rig.shared.count("let-go"), 1, "what it does as it is held was done");

    // Somebody who applies something is told why not; and what happens meanwhile is heard later.
    let refused = rig.engine.apply(of_it(&rig, "behaviour:test/held-marks@1")).await.unwrap_err();
    assert!(refused.message.contains("the work of `zone` is stopped (Ada stopped it)"), "{refused}");
    let refused = rig.engine.stop(&slow.instance).await.unwrap_err();
    assert!(refused.message.contains("Start it again first"), "{refused}");
    rig.journal.emit("a.thing", kernel::Source::actor("user:ada"), json!({ "project": HELD })).await.unwrap();
    // What it keeps is read as it is written.
    let run = rig.engine.run(slow.run.as_deref().unwrap()).await.unwrap();
    assert_eq!(run.status, RunStatus::Running);
    rig.open("slow");
    for _ in 0..500 {
        tokio::task::yield_now().await;
    }
    assert_eq!((rig.shared.count("around-after"), rig.shared.count("marked")), (0, 0), "nothing went on");

    assert!(rig.engine.start_again(HELD, ("user:ada", "Ada")).await.unwrap());
    let (engine, id) = (rig.engine.clone(), slow.run.clone().unwrap());
    let run = rig.soon("its run", tokio::spawn(async move { engine.wait_run(&id).await })).await;
    assert_eq!(run.unwrap().unwrap().status, RunStatus::Ok);
    rig.event("run.finished", {
        let marks = marks.instance.clone();
        move |event| event.source.instance.as_deref() == Some(&marks) && event.data["flow"] != "main"
    })
    .await;
    until(&rig, None).await;
    assert_eq!((rig.shared.count("around-after"), rig.shared.count("marked")), (1, 1), "each once");
    assert_eq!(rig.shared.count("taken-again"), 1);
    assert!(!rig.engine.start_again(HELD, ("user:ada", "Ada")).await.unwrap(), "it goes on already");
}

#[tokio::test]
async fn what_would_be_left_half_done_is_let_finish_and_what_comes_after_it_waits() {
    if !several() {
        return;
    }
    for (behaviour, gate, after, done) in [
        ("behaviour:test/not-cut@1", "push", "push-after", "once"),
        ("behaviour:test/says-finish@1", "said", "said-after", "durable:run"),
    ] {
        let rig = rig().await;
        let pushed = rig.engine.apply(of_it(&rig, behaviour)).await.unwrap();
        rig.reached(gate).await;
        rig.engine.hold(HELD, hold(Stands::Holding)).await.unwrap();
        // It waits for the one step, and says for which; nobody starts it again meanwhile.
        let engine = rig.engine.clone();
        rig.soon("the step it waits for", async move {
            while engine.finishing_of(HELD).is_empty() {
                tokio::task::yield_now().await;
            }
        })
        .await;
        assert_eq!(rig.engine.hold_of(HELD).unwrap().stands, Stands::Holding);
        assert_eq!(
            rig.engine.at_work(HELD).await.finishes,
            ["the step `push`"],
            "{behaviour}: said to finish first"
        );
        rig.open(gate);
        until(&rig, Some(Stands::Held)).await;
        assert_eq!(rig.shared.count(after), 0, "{behaviour}: nothing after it was begun");
        rig.engine.start_again(HELD, ("user:ada", "Ada")).await.unwrap();
        let (engine, id) = (rig.engine.clone(), pushed.run.clone().unwrap());
        let run = rig.soon("its run", tokio::spawn(async move { engine.wait_run(&id).await })).await;
        assert_eq!(run.unwrap().unwrap().status, RunStatus::Ok, "{behaviour}");
        assert_eq!((rig.shared.count(done), rig.shared.count(after)), (1, 1), "{behaviour}: done once");
        assert_eq!(rig.shared.count("durable:resume"), 0, "{behaviour}: and not taken up");
    }
}

#[tokio::test]
async fn a_project_held_stays_held_over_a_restart_and_one_stopped_half_way_is_brought_to_where_it_was_going()
{
    if !several() {
        return;
    }
    let mut rig = rig().await;
    let slow = rig.engine.apply(of_it(&rig, "behaviour:test/held-around@1")).await.unwrap();
    rig.reached("slow").await;
    // Stopped while it is being held: before anything of it was halted.
    rig.engine.hold(HELD, hold(Stands::Holding)).await.unwrap();
    rig.restart().await;
    assert_eq!(rig.engine.hold_of(HELD).unwrap().stands, Stands::Holding);
    rig.engine.finish_holds().await;
    assert_eq!(rig.engine.hold_of(HELD).unwrap().stands, Stands::Held);
    // And again once it is held: nothing of it is taken up.
    rig.restart().await;
    rig.engine.finish_holds().await;
    assert_eq!(rig.engine.hold_of(HELD).unwrap().stands, Stands::Held);
    rig.open("slow");
    for _ in 0..500 {
        tokio::task::yield_now().await;
    }
    assert_eq!(rig.shared.count("around-after"), 0);
    rig.engine.start_again(HELD, ("user:ada", "Ada")).await.unwrap();
    let (engine, id) = (rig.engine.clone(), slow.run.clone().unwrap());
    let run = rig.soon("its run", tokio::spawn(async move { engine.wait_run(&id).await })).await;
    assert_eq!(run.unwrap().unwrap().status, RunStatus::Ok);
    assert_eq!(rig.shared.count("around-after"), 1);
}

pub(super) async fn started_once(rig: &Rig) {
    let events = rig.events("project.going_on,project.back_on").await;
    assert_eq!(
        events.iter().map(|e| e.topic.as_str()).collect::<Vec<_>>(),
        ["project.going_on", "project.back_on"]
    );
    for event in events {
        assert_eq!(event.data["project"], HELD);
        assert_eq!(event.data["by"], "user:ben");
        assert_eq!(event.data["by_name"], "Ben");
        assert_eq!(event.source.actor.as_deref(), Some("user:ben"));
    }
}

#[tokio::test]
async fn a_start_says_twice_who_started_it_once_as_it_begins_and_once_as_it_ends() {
    if !several() {
        return;
    }
    let rig = rig().await;
    rig.engine.hold(HELD, hold(Stands::Holding)).await.unwrap();
    until(&rig, Some(Stands::Held)).await;
    assert!(rig.engine.start_again(HELD, ("user:ben", "Ben")).await.unwrap());
    until(&rig, None).await;
    started_once(&rig).await;
}

#[tokio::test]
async fn work_is_back_on_only_once_its_behaviour_has_finished_going_on() {
    if !several() {
        return;
    }
    let rig = rig().await;
    let applied = rig.engine.apply(of_it(&rig, "behaviour:test/starting@1")).await.unwrap();
    rig.finished(&applied).await;
    rig.engine.hold(HELD, hold(Stands::Holding)).await.unwrap();
    until(&rig, Some(Stands::Held)).await;
    rig.engine.start_again(HELD, ("user:ben", "Ben")).await.unwrap();
    rig.reached("starting").await;
    assert!(rig.events("project.back_on").await.is_empty());
    rig.open("starting");
    until(&rig, None).await;
    assert_eq!(rig.shared.count("once"), 1);
    started_once(&rig).await;
}

async fn failed_start(refuse_write: bool) -> (Rig, runner::Applied, String) {
    let rig = rig().await;
    rig.engine.resume().await.unwrap();
    let slow = rig.engine.apply(of_it(&rig, "behaviour:test/held-around@1")).await.unwrap();
    rig.reached("slow").await;
    rig.engine.hold(HELD, hold(Stands::Holding)).await.unwrap();
    until(&rig, Some(Stands::Held)).await;
    // Hide the instances only for the conductor's first attempt to read them.
    let own = rig.journal.of_project(HELD).unwrap();
    own.db().call(|db| db.execute_batch("CREATE TEMP TABLE instances (id TEXT)")).await.unwrap();
    if refuse_write {
        own.db()
            .call(|db| {
                db.execute_batch(
                    "CREATE TEMP TRIGGER full BEFORE INSERT ON events
                     WHEN NEW.topic = 'project.start_failed' BEGIN SELECT RAISE(ABORT, 'full'); END;",
                )
            })
            .await
            .unwrap();
    }
    let error = rig.engine.start_again(HELD, ("user:ben", "Ben")).await.unwrap_err();
    own.db().call(|db| db.execute_batch("DROP TABLE temp.instances")).await.unwrap();
    assert!(error.message.contains("no such column"), "{error}");
    (rig, slow, error.message)
}

#[tokio::test]
async fn a_failed_start_restores_the_hold_and_tells_who_pressed_why() {
    if !several() {
        return;
    }
    let (rig, _, why) = failed_start(false).await;
    assert_eq!(rig.engine.hold_of(HELD), Some(hold(Stands::Held)));
    let events = rig.events("project.start_failed,project.back_on").await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].topic, "project.start_failed");
    assert_eq!(events[0].data["error"], why);
    assert!(why.contains("press Start again"));
    assert_eq!(events[0].source.actor.as_deref(), Some("user:ben"));
    assert_eq!(events[0].data["by_name"], "Ben");
}

#[tokio::test]
async fn a_failed_start_can_be_retried_and_takes_up_what_was_held_once() {
    if !several() {
        return;
    }
    let (rig, slow, _) = failed_start(false).await;
    assert_eq!(rig.shared.count("taken-again"), 0);
    rig.open("slow");
    assert!(rig.engine.start_again(HELD, ("user:ben", "Ben")).await.unwrap());
    until(&rig, None).await;
    assert_eq!(rig.finished(&slow).await.status, RunStatus::Ok);
    assert_eq!(rig.shared.count("around-after"), 1);
    assert_eq!(rig.shared.count("taken-again"), 1);
    assert_eq!(rig.engine.how_far().up, 2);
    assert_eq!(
        rig.topics("project.going_on,project.start_failed,project.back_on").await,
        ["project.going_on", "project.start_failed", "project.going_on", "project.back_on"]
    );
    let own = rig.journal.of_project(HELD).unwrap();
    let spans = own.kv_get("project", "held_spans").await.unwrap().unwrap();
    assert_eq!(spans.as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn a_failed_start_leaves_stop_free_to_answer() {
    if !several() {
        return;
    }
    let (rig, _, _) = failed_start(false).await;
    let stop = rig.engine.hold(HELD, hold(Stands::Holding));
    assert!(!rig.soon("Stop to answer", stop).await.unwrap());
}

#[tokio::test]
async fn a_failed_start_stays_stopped_over_a_restart() {
    if !several() {
        return;
    }
    let (mut rig, _, _) = failed_start(false).await;
    rig.restart().await;
    rig.engine.finish_holds().await;
    assert_eq!(rig.engine.hold_of(HELD), Some(hold(Stands::Held)));
    assert!(rig.events("project.back_on").await.is_empty());
}

#[tokio::test]
async fn a_failed_start_can_be_retried_even_if_the_hold_could_not_be_written_back() {
    if !several() {
        return;
    }
    let (rig, _, _) = failed_start(true).await;
    assert!(rig.events("project.start_failed").await.is_empty());
    assert!(rig.engine.start_again(HELD, ("user:ben", "Ben")).await.unwrap());
    until(&rig, None).await;
}
