//! One conductor stopped and started while the others run, and what one
//! conductor asks of another.
//!
//! A project whose journal keeps what is run for it has a conductor of
//! its own (`runner::set`). Each can be stopped alone and started
//! again on what it left, and what another asks of it meanwhile waits:
//! here a scenario with three conductors in it is played with one of
//! them stopped just after each place the play passes, the others never
//! stopped, and held to coming to what it comes to with nothing in its
//! way; only what the stopped one had under way may be asked once more.
//!
//! And the conductors of a factory start one after another. What a step
//! that was taken up asks of a conductor that has not started yet waits
//! for it; what a start does itself is asked and not waited for, or the
//! start would wait on what cannot begin until it is over. Each is a
//! play, stopped as the suite stops a factory, and a start that does
//! wait is a failure that says so ([`crate::Rig::stopped_there_told`]).
//!
//! Where the suite is played with every project in the factory's one
//! journal (`PROJECT_JOURNALS=one`) there is one conductor, and nothing
//! of this is played.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use behaviour::{Hears, Shipped, Stop, ValueType, View};
use kernel::Event;
use runner::{ActionError, Registry};
use serde_json::{Map, Value, json};

use crate::anywhere::{Does, Place, Play, STILL, Scenario, Way, anywhere, differs, once, then};
use crate::behaved::{add, meta, staged};
use crate::{Rig, Shared, action};

/// The project whose conductor is stopped alone. It is started after
/// every other: what a start asks of it, it asks of one not yet begun.
const LAST: &str = "zone";
/// Another, which is never stopped alone.
const OTHER: &str = "west";

/// `test.stops`: stops the instance it is handed by its id, as a stop
/// asked from outside would, and waits for that to be over. What an
/// instance does as it stops is an action of the registry, never the
/// runner's own `stop`: this is one that asks another's conductor.
pub fn stand_ins(registry: &mut Registry, shared: &Arc<Shared>) {
    action(
        registry,
        behaviour::ActionSpec::new(
            "test.stops",
            "Stop the instance of this id, and wait for that to be over.",
        )
        .required("instance", ValueType::String, "its id")
        .idempotent(),
        shared,
        |cx, args, _| async move {
            let id = args["instance"].as_str().unwrap_or_default().to_string();
            if !id.is_empty() {
                cx.engine().stop(&id).await.map_err(|err| ActionError::new(err.message))?;
            }
            Ok(json!({ "stopped": id }))
        },
    );
}

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

fn object(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

fn heard(name: &str, on: &str) -> Hears {
    Hears { name: Some(name.into()), on: on.into(), outside: true, ..Hears::default() }
}

/// Says that it is done with each thing it is given; and as it is
/// stopped marks and says that it is gone.
fn hand(view: &View) -> Value {
    if view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let n = &view.heard["data"]["n"];
    let stages = [
        vec![one("mark", "test.mark", json!({ "key": format!("hand-{}", kernel::text::display(n)) }))],
        vec![one("tell", "emit", json!({ "topic": "a.done", "n": n }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Waits for what another project's instance says as it is stopped.
fn watcher(view: &View) -> Value {
    let stages = [
        vec![one("gone", "wait", json!({ "event": "a.gone", "scope": "fleet" }))],
        vec![one("seen", "emit", json!({ "topic": "a.seen" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Hears every project, keeps who said it was done, and stops that one
/// when it is told to.
fn boss(view: &View) -> Value {
    let who = view.kept.get("who").cloned().unwrap_or(Value::Null);
    let stages = match view.by.as_str() {
        "" => return json!({ "end": "done" }),
        "done" => vec![vec![one("keep", "set", json!({ "who": view.heard["source"]["instance"] }))]],
        _ => vec![
            vec![one("stop", "stop", json!({ "instance": who }))],
            vec![one("after", "test.mark", json!({ "key": "boss-after" }))],
        ],
    };
    staged(view, &stages, json!({ "end": "done" }))
}

/// Keeps who said it was done, and stops that one as it is stopped
/// itself.
fn ender(view: &View) -> Value {
    match view.by.as_str() {
        "done" => staged(
            view,
            &[vec![one("keep", "set", json!({ "who": view.heard["source"]["instance"] }))]],
            json!({ "end": "done" }),
        ),
        _ => json!({ "end": "done" }),
    }
}

/// Waits where it can be taken up again, and then goes on.
fn held_slow(view: &View) -> Value {
    let stages = [
        vec![one("held", "test.durable", json!({ "name": "held" }))],
        vec![one("after", "test.mark", json!({ "key": "slow-after" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    add(shipped, meta("test/held-slow", &["test.durable", "test.mark"], &["done"]), held_slow);
    let mut handing = meta("test/hand", &["test.mark", "test.leaves"], &["done"]);
    handing.hears = vec![heard("asked", "a.work")];
    handing.stops = vec![
        Stop { does: "test.mark".into(), with: object(json!({ "key": "hand-stopping" })), when: None },
        Stop {
            does: "test.leaves".into(),
            with: object(json!({ "what": "gone", "topic": "a.gone" })),
            when: None,
        },
    ];
    add(shipped, handing, hand);
    add(shipped, meta("test/watches-hand", &[], &["done"]), watcher);
    let mut bossing = meta("test/boss", &["test.mark"], &["done"]);
    bossing.hears = vec![
        Hears { outside: false, scope: Some("fleet".into()), ..heard("done", "a.done") },
        heard("end", "a.end"),
    ];
    add(shipped, bossing, boss);
    let mut ending = meta("test/ends-hand", &["test.leaves", "test.stops"], &["done"]);
    ending.hears = vec![Hears { outside: false, scope: Some("fleet".into()), ..heard("done", "a.done") }];
    ending.stops = vec![
        Stop {
            does: "test.leaves".into(),
            with: object(json!({ "what": "going", "topic": "ender.going" })),
            when: None,
        },
        Stop { does: "test.stops".into(), with: object(json!({ "instance": "${state.who}" })), when: None },
        Stop {
            does: "test.leaves".into(),
            with: object(json!({ "what": "gone", "topic": "ender.gone" })),
            when: None,
        },
    ];
    add(shipped, ending, ender);
}

/// Three conductors: one project's instance works and is stopped by
/// something that is not its own, and another project's waits for what
/// it says as it stops. It is stopped when nothing of its own is under
/// way, so that which of two things came first is not what a play holds.
pub(super) fn stopped_by_another() -> Scenario {
    Scenario::of("boss", "behaviour:test/boss@1")
        .apart()
        .and(then(Does::ApplyFor(LAST, "behaviour:test/hand@1", json!({}))))
        .and(then(Does::ApplyFor(OTHER, "behaviour:test/watches-hand@1", json!({}))))
        .and(once(
            |seen| seen.said("instance.active") >= 2,
            Does::Say("a.work", json!({ "act": 1, "n": "1", "project": LAST })),
        ))
        .and(once(|seen| seen.said("a.done") >= 1, Does::Say("a.end", json!({ "act": 2 }))))
}

/// The places of the stop itself: where the step that asked for it is
/// under way, and what the instance says as it is stopped.
pub(super) fn of_the_stop(place: &Place) -> bool {
    (place.behaviour == "test/boss@1" && place.step == "stop")
        || (place.behaviour == "test/hand@1" && place.topic.starts_with("instance."))
        || place.topic == "a.gone"
}

/// Where the step that asks for the stop has begun, and nothing has
/// been asked yet.
fn as_the_stop_is_asked(place: &Place) -> bool {
    place.behaviour == "test/boss@1" && place.step == "stop" && place.topic == "step.started"
}

fn said(usual: &Value, topic: &str) -> u64 {
    usual["said"][topic].as_u64().unwrap_or(0)
}

/// Whether there is more than one conductor to play this with: where
/// there is not, whoever asks is not played, and that is said.
pub(crate) fn several() -> bool {
    !crate::one_journal()
}

#[tokio::test]
async fn what_a_step_asks_of_another_conductor_waits_for_that_one_to_have_taken_up_what_it_keeps() {
    if !several() {
        return;
    }
    // Stopped, the whole factory, where the stop of another conductor's
    // instance is under way: started again, the step that asked is taken
    // up beside a conductor that has not started yet. Asked of that one
    // as it was written, the instance was stopped out of hand, and said
    // and did nothing as it stopped.
    let found = anywhere(stopped_by_another().only(as_the_stop_is_asked)).await;
    assert_eq!((said(&found.usual, "a.gone"), said(&found.usual, "a.seen")), (1, 1), "{}", found.usual);
    assert_eq!(found.usual["asked"][":test.mark (on_stop 0)"], 1, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn what_a_start_itself_asks_of_a_conductor_that_starts_after_it_is_asked_and_not_waited_for() {
    if !several() {
        return;
    }
    // Something that was being stopped when the factory went down is
    // finished by its conductor's start, before anything is taken up:
    // and what it does as it stops is to stop an instance of a project
    // whose conductor starts later. A start that waited for that one
    // would wait for ever, which the rig says of a start that does.
    let ender = Scenario::of("ender", "behaviour:test/ends-hand@1")
        .apart()
        .and(then(Does::ApplyFor(LAST, "behaviour:test/hand@1", json!({}))))
        .and(once(
            |seen| seen.said("instance.active") >= 2,
            Does::Say("a.work", json!({ "act": 1, "n": "1", "project": LAST })),
        ))
        .and(once(|seen| seen.said("a.done") >= 1, Does::Stop("test/ends-hand@1")))
        .only(|place| place.topic == "ender.going");
    let found = anywhere(ender).await;
    let usual = &found.usual;
    assert_eq!((said(usual, "ender.gone"), said(usual, "a.gone")), (1, 1), "{usual}");
    found.held();
}

/// A rig in memory whose projects have journals of their own: no journal
/// is shut where one conductor is stopped alone, so none has to be a
/// file that can be opened again.
pub(super) async fn in_memory() -> Rig {
    let rig = Rig::new().await;
    rig.keeps_projects().await;
    rig
}

/// How the work of one project is stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum How {
    /// Its conductor, halted between two turns.
    Alone,
    /// Held, as a person does (`runner::holding`): pressed at the place, and what is in hand ended after.
    Held,
}

fn hold() -> runner::Hold {
    let (by, by_name) = ("user:ada".to_string(), "Ada".to_string());
    let how = runner::How::Terminate;
    runner::Hold {
        stands: runner::Stands::Holding,
        how,
        since: 0,
        by,
        by_name,
        through: None,
        until: None,
        keeps_services: false,
    }
}

/// A turn after which the one conductor is stopped: the one that kept
/// the place.
async fn rest(play: &mut Play, at_the_place: &AtomicBool, project: &'static str, how: How) -> bool {
    let (mut still, mut last, mut stopped) = (0, play.mark(), false);
    while still < STILL {
        let answered = play.stepped.turn(false).await.unwrap_or(0);
        // As the turn that kept the place ends, and before anything its
        // answers woke goes on: what the conductor had asked of its
        // database in that turn is written, as it is when a conductor
        // is halted, and nothing of it is done from here.
        if at_the_place.swap(false, Ordering::SeqCst) {
            stopped = match how {
                How::Alone => play.rig.engine.halt_one(project),
                How::Held => {
                    let engine = play.rig.engine.clone();
                    tokio::spawn(async move { engine.hold(project, hold()).await });
                    true
                }
            };
        }
        let now = play.mark();
        (still, last) = if now == last && answered == 0 { (still + 1, last) } else { (0, now) };
    }
    stopped
}

/// Starts the conductor that was stopped alone on what it left, the
/// databases answered a turn at a time as they are for any start.
async fn start_again(play: &mut Play, project: &'static str, how: How) {
    let engine = play.rig.engine.clone();
    if how == How::Held {
        // Nothing of it is at work, and then it goes on.
        driven(play, {
            let engine = engine.clone();
            async move { engine.until_held(project, |stands| stands == Some(runner::Stands::Held)).await }
        })
        .await;
    }
    engine.halted_one(project).await;
    let db = play.rig.journal.of_project(project).expect("the project has a journal of its own").db().clone();
    let owed = db.call(|connection| connection.query_row(crate::STOPPING, [], |row| row.get(0)));
    let stopping: i64 = play.stepped.through(false, owed).await.and_then(Result::ok).unwrap_or(0);
    {
        let mut passed = play.passed.lock().unwrap();
        passed.started_again();
        passed.stopping(stopping as usize);
    }
    let started = driven(play, async move {
        match how {
            How::Alone => engine.start_one(project).await.map(|_| ()),
            How::Held => engine.start_again(project, ("user:ada", "Ada")).await.map(|_| ()),
        }
    })
    .await;
    started.unwrap_or_else(|err| panic!("it was not started again: {}", err.message));
}

/// Does `work`, the databases answered a turn at a time until it is done.
async fn driven<T: Send + 'static>(play: &mut Play, work: impl Future<Output = T> + Send + 'static) -> T {
    let work = tokio::spawn(work);
    let mut idle = 0;
    while !work.is_finished() {
        idle = if play.stepped.turn(false).await == Some(0) { idle + 1 } else { 0 };
        assert!(idle < crate::STALLED, "the conductor started alone did not come to the end of its start");
    }
    work.await.unwrap()
}

/// Plays `scenario` with the conductor of `project` stopped alone just
/// after `place` and started again when the play is next at rest: where
/// what it came to is not what it comes to with nothing in its way.
async fn stopped_alone_at(
    scenario: &Scenario,
    project: &'static str,
    place: &Place,
    usual: &Value,
    how: How,
) -> Result<(), Vec<String>> {
    let mut play = Play::on(in_memory().await, scenario, Some(place), Way::Shut, None).await;
    play.passed.lock().unwrap().alone = Some(project);
    // The journal is told no place to shut at: the place is where the
    // one conductor is stopped, and every journal goes on.
    let at_the_place = Arc::new(AtomicBool::new(false));
    let (watching, there) = (play.passed.clone(), at_the_place.clone());
    play.rig.journal.shut_after(move |event: &Event| {
        if watching.lock().unwrap().take(event) {
            there.store(true, Ordering::SeqCst);
        }
        false
    });
    let mut stopped = false;
    for _ in 0..4_000 {
        if rest(&mut play, &at_the_place, project, how).await {
            start_again(&mut play, project, how).await;
            stopped = true;
            continue;
        }
        match play.next(scenario).await {
            None => continue,
            Some(Err(why)) => {
                return Err(vec![why, play.written_down(scenario.name, place).await]);
            }
            Some(Ok(())) => break,
        }
    }
    if !stopped {
        return Err(vec!["it came to rest without ever being where it was to be stopped".to_string()]);
    }
    let mut again: BTreeMap<String, usize> = play.passed.lock().unwrap().under_way.clone();
    let mut came = play.came().await;
    if how == How::Held {
        // What is said of the hold itself is no part of what the scenario came to. And what was in hand is what was as
        // the work was ended, a moment after the press: any one step of it, once more.
        if let Some(said) = came["said"].as_object_mut() {
            said.retain(|topic, _| !topic.starts_with("project."));
        }
        let asked = usual["asked"].as_object().into_iter().flat_map(|asked| asked.keys());
        for step in asked.map(|key| key.split(':').next().unwrap_or_default().to_string()) {
            again.insert(step, 1);
        }
    }
    let mut apart = differs(usual, &came, &again);
    if apart.is_empty() {
        return Ok(());
    }
    apart.push(format!(
        "everything kept in that play is in {}",
        play.written_down(scenario.name, place).await
    ));
    Err(apart)
}

/// Plays `scenario` with nothing in its way, on journals in memory, and
/// then once for each place it passed that `at` says, with the
/// conductor of `project` stopped alone just after it and started
/// again: each held to coming to the same, with only what that
/// conductor had under way let be asked once more. What it comes to
/// with nothing in its way, and how many places were played.
pub(crate) async fn stopped_alone(
    scenario: &Scenario,
    project: &'static str,
    at: impl Fn(&Place) -> bool,
    how: How,
) -> (Value, usize) {
    let mut play = Play::on(in_memory().await, scenario, None, Way::Shut, None).await;
    let usual = loop {
        play.rest().await;
        match play.next(scenario).await {
            None => continue,
            Some(Err(why)) => panic!("with nothing in its way, {why}"),
            Some(Ok(())) => break play.came().await,
        }
    };
    let mut places = play.passed.lock().unwrap().places.clone();
    places.dedup();
    places.retain(at);
    drop(play);
    let mut faults = Vec::new();
    for place in &places {
        if let Err(why) = stopped_alone_at(scenario, project, place, &usual, how).await {
            faults.push(format!("  stopped alone after {place}:\n      {}", why.join("\n      ")));
        }
    }
    assert!(
        faults.is_empty(),
        "{}: with the conductor of `{project}` stopped alone and started again, it did not come to what it \
         comes to with nothing in its way, at {} of {} places:\n{}\nwith nothing in its way: {usual}",
        scenario.name,
        faults.len(),
        places.len(),
        faults.join("\n")
    );
    (usual, places.len())
}

#[tokio::test]
async fn a_conductor_stopped_alone_anywhere_and_started_again_comes_to_the_same_and_the_others_go_on() {
    if !several() {
        return;
    }
    // Stopped just after each thing its own journal kept, and each
    // place of the stop another conductor asked it for.
    let at = |place: &Place| place.behaviour == "test/hand@1" || of_the_stop(place);
    let (usual, places) = stopped_alone(&stopped_by_another(), LAST, at, How::Alone).await;
    assert_eq!(
        (said(&usual, "a.done"), said(&usual, "a.gone"), said(&usual, "a.seen")),
        (1, 1, 1),
        "{usual}"
    );
    assert!(places >= 12, "{places} places were played");
}

#[tokio::test]
async fn what_is_asked_of_a_conductor_stopped_alone_is_answered_once_it_has_been_started_again() {
    if !several() {
        return;
    }
    let rig = in_memory().await;
    rig.journal.own(LAST).await.unwrap();
    let of_it = |source: &str| runner::Apply { project: Some(LAST.into()), ..rig.request(source, json!({})) };
    let slow = rig.engine.apply(of_it("behaviour:test/held-slow@1")).await.unwrap();
    rig.reached("held").await;
    // Somebody waits for its run, through the factory's conductor.
    let (engine, run) = (rig.engine.clone(), slow.run.clone().unwrap());
    let waited = tokio::spawn(async move { engine.wait_run(&run).await });

    assert!(rig.engine.halt_one(LAST), "it has a conductor of its own");
    assert!(!rig.engine.halt_one(LAST), "which is stopped once");
    assert!(!rig.engine.halt_one("nowhere"), "and a project with none has none to stop");
    rig.engine.halted_one(LAST).await;
    // What it keeps is still there, as it is written: nothing of it is in hand.
    assert!(rig.engine.is_there(&slow.instance).await);
    // An apply for the project and a list of what it runs wait for it,
    // as whoever waits for its run does.
    let engine = rig.engine.clone();
    let applied = tokio::spawn({
        let asked = of_it("behaviour:test/hand@1");
        async move { engine.apply(asked).await }
    });
    let engine = rig.engine.clone();
    let listed = tokio::spawn(async move {
        let its = runner::ProcessFilter { project: Some(LAST.into()), live_only: true, ..Default::default() };
        engine.processes(its).await
    });
    for _ in 0..500 {
        tokio::task::yield_now().await;
    }
    assert!(!waited.is_finished() && !applied.is_finished() && !listed.is_finished());

    // Started again, it takes up what was under way, and each is answered.
    assert_eq!(rig.engine.start_one(LAST).await.unwrap(), 1);
    let hand = rig.soon("the apply that waited", applied).await.unwrap().unwrap();
    let listed = rig.soon("the list that waited", listed).await.unwrap().unwrap();
    assert!(listed.iter().any(|one| one.id == slow.instance), "{listed:?}");
    assert!(rig.engine.is_there(&hand.instance).await);
    rig.open("held");
    let run = rig.soon("the run that was waited for", waited).await.unwrap().unwrap();
    assert_eq!(run.status, runner::RunStatus::Ok, "{:?}", run.error);
    assert_eq!(rig.shared.count("slow-after"), 1);

    // One that is running is not started a second time, and is told why.
    let refused = rig.engine.start_one(LAST).await.unwrap_err();
    assert!(
        refused.message.contains("only one that was stopped by itself is started by itself"),
        "{refused}"
    );
}

#[tokio::test]
async fn a_failed_read_of_a_stopped_conductor_is_reported_and_does_not_count_its_instance_as_gone() {
    if !several() {
        return;
    }
    let rig = in_memory().await;
    rig.journal.own(LAST).await.unwrap();
    let asked =
        runner::Apply { project: Some(LAST.into()), ..rig.request("behaviour:test/hand@1", json!({})) };
    let hand = rig.engine.apply(asked).await.unwrap();
    assert!(rig.engine.halt_one(LAST));
    rig.engine.halted_one(LAST).await;
    assert!(rig.engine.is_there(&hand.instance).await);
    assert!(!rig.engine.is_there("absent").await);
    // Hide the table on this connection only, leaving the instance intact.
    let own = rig.journal.of_project(LAST).unwrap();
    own.db().call(|db| db.execute_batch("CREATE TEMP TABLE instances (id TEXT)")).await.unwrap();
    assert!(rig.engine.is_there(&hand.instance).await);
    let failures = rig.events("instance.read_failed").await;
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].data["id"], hand.instance);
    assert!(failures[0].data["error"].as_str().unwrap().contains("no such column"));
    own.db().call(|db| db.execute_batch("DROP TABLE temp.instances")).await.unwrap();
    assert!(!rig.engine.is_there("absent").await);
}
