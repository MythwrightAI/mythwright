//! What asks for something while it is being stopped, stopped anywhere
//! and started again: a call and a start of the parent that stopped it,
//! a step of another tree, somebody from outside, and a stop whose asker
//! is cut short. Each waits for the stop to be over and makes it anew,
//! and what is stopped takes nothing of what was asked.

use std::sync::Arc;

use behaviour::{Hears, Shipped, Stop, ValueType, View};
use conductor::{ActionError, Apply, Registry, RunStatus};
use serde_json::{Map, Value, json};

use crate::anywhere::{Does, Found, Place, Scenario, Seen, anywhere, once, then};
use crate::behaved::{add, gave, meta, setting, staged};
use crate::{Shared, action};

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

fn object(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

fn heard(name: &str, on: &str) -> Hears {
    Hears { name: Some(name.into()), on: on.into(), outside: true, ..Hears::default() }
}

/// The stand-ins these plays ask: one that takes a while as something
/// stops, and one that applies something by name and waits for its steps.
pub fn stand_ins(registry: &mut Registry, shared: &Arc<Shared>) {
    action(
        registry,
        behaviour::ActionSpec::new(
            "test.lingers",
            "Wait at the named gate, as `test.gate` does; done again after the conductor was stopped, or as \
             one comes up, go on at once: whatever it waited for went with the conductor.",
        )
        .required("name", ValueType::String, "which gate")
        .idempotent(),
        shared,
        |cx, args, shared| async move {
            if !cx.again() && !shared.starting.load(std::sync::atomic::Ordering::SeqCst) {
                let gate = shared.gate(args["name"].as_str().unwrap());
                cx.emit("test.reached", json!({ "gate": args["name"] })).await?;
                tokio::select! {
                    permit = gate.acquire() => permit.unwrap().forget(),
                    () = cx.cancel().cancelled() => return Err(ActionError::cancelled()),
                }
            }
            Ok(json!({ "passed": args["name"] }))
        },
    );
    action(
        registry,
        behaviour::ActionSpec::new(
            "test.apply",
            "Apply a behaviour by name as an instance of its own, for the instance this step is of, and wait \
             for its steps.",
        )
        .required("behaviour", ValueType::String, "its name")
        .arg("params", ValueType::Object, "its params")
        .idempotent(),
        shared,
        |cx, args, _| async move {
            let engine = cx.engine().clone();
            let request = Apply {
                params: args.get("params").and_then(Value::as_object).cloned().unwrap_or_default(),
                project: cx.project().map(str::to_string),
                ..Apply::new(args["behaviour"].as_str().unwrap(), cx.principal().clone())
            };
            let applied = engine.apply_within(request, cx.instance()).await?;
            if let Some(run) = &applied.run {
                let finished = tokio::select! {
                    finished = engine.wait_run(run) => finished?,
                    () = cx.cancel().cancelled() => return Err(ActionError::cancelled()),
                };
                if finished.status != RunStatus::Ok {
                    let why = finished.error.unwrap_or_else(|| "its steps did not finish".into());
                    return Err(ActionError::new(format!("what was applied came to nothing: {why}")));
                }
            }
            // Nothing of whether it was made: done again where the
            // conductor was stopped, it finds what it made the first time.
            Ok(json!({ "instance": applied.instance }))
        },
    );
}

/// Stays, says it is up, and takes a while to stop; `first` is what it
/// marks as it begins.
fn slow(view: &View, first: &str) -> Value {
    let n = view.about["n"].clone();
    let begun = [
        vec![one(
            first,
            "test.mark",
            json!({ "key": format!("slow-{first}-{}", kernel::text::display(&n)) }),
        )],
        vec![one("tell", "emit", json!({ "topic": "slow.up", "n": n }))],
    ];
    match view.heard.is_null() {
        true => staged(view, &begun, json!({ "end": "done", "said": { "n": n } })),
        false => json!({ "end": "done" }),
    }
}

/// Starts what is slow to stop; stops it when told to, and as it is told
/// asks for it again, `asking` (`call` or `start`).
fn asks_its_own(view: &View, asking: &str) -> Value {
    let kid = json!({ "behaviour": "test/slow-up@1", "as": "the-kid" });
    let back = gave(view, "back").map_or(Value::Null, |back| back["n"].clone());
    match view.by.as_str() {
        "" => staged(view, &[vec![one("kid", "start", kid)]], json!({ "end": "done" })),
        "halt" => staged(
            view,
            &[
                vec![one("stop", "stop", json!({ "instance": "the-kid" }))],
                vec![one("after", "test.mark", json!({ "key": "halted" }))],
            ],
            json!({ "end": "done" }),
        ),
        _ => {
            let again = json!({ "behaviour": "test/slow-up@1", "as": "the-kid", "with": { "n": 2 } });
            let after = format!("back-{}", kernel::text::display(&back));
            let stages =
                [vec![one("back", asking, again)], vec![one("after", "test.mark", json!({ "key": after }))]];
            staged(view, &stages, json!({ "end": "done" }))
        }
    }
}

/// Keeps which instance first said it was up, stops that one when told
/// to, and applies it again when told to.
fn keeper(view: &View) -> Value {
    let who = view.kept.get("who").cloned().unwrap_or(Value::Null);
    match view.by.as_str() {
        "" => json!({ "end": "done" }),
        "up" if !who.is_null() => json!({ "end": "done" }),
        "up" => staged(
            view,
            &[vec![one("keep", "set", json!({ "who": view.heard["source"]["instance"] }))]],
            json!({ "end": "done" }),
        ),
        "halt" => staged(
            view,
            &[
                vec![one("stop", "stop", json!({ "instance": who }))],
                vec![one("after", "test.mark", json!({ "key": "halted" }))],
            ],
            json!({ "end": "done" }),
        ),
        _ => {
            let back =
                one("back", "test.apply", json!({ "behaviour": "test/slow-up@1", "params": { "n": 2 } }));
            staged(
                view,
                &[vec![back], vec![one("after", "test.mark", json!({ "key": "back" }))]],
                json!({ "end": "done" }),
            )
        }
    }
}

/// Starts what is slow to stop, and stops it when told to; at its next
/// version, marks first and starts it with something else.
fn turns(view: &View, next: bool) -> Value {
    match view.by.as_str() {
        "" => {
            let kid = |n: u64| {
                one(
                    "kid",
                    "start",
                    json!({ "behaviour": "test/slow-up@1", "as": "the-kid", "with": { "n": n } }),
                )
            };
            let stages = match next {
                false => vec![vec![kid(1)]],
                true => vec![vec![one("mark", "test.mark", json!({ "key": "turned" }))], vec![kid(2)]],
            };
            staged(view, &stages, json!({ "end": "done" }))
        }
        _ => staged(
            view,
            &[
                vec![one("stop", "stop", json!({ "instance": "the-kid" }))],
                vec![one("after", "test.mark", json!({ "key": "halted" }))],
            ],
            json!({ "end": "done" }),
        ),
    }
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut slowly = meta("test/slow-up", &["test.mark", "test.lingers"], &["done"]);
    slowly.takes = vec![setting("n", "number", json!(1))];
    slowly.hears = vec![heard("poke", "slow.poke")];
    slowly.stops = vec![
        Stop { does: "test.lingers".into(), with: object(json!({ "name": "stopping" })), when: None },
        Stop { does: "test.mark".into(), with: object(json!({ "key": "slow-stopped" })), when: None },
    ];
    add(shipped, slowly.clone(), |view| slow(view, "began"));
    // The same at a version whose steps are others: applied over one at
    // the first, its steps would run again.
    add(shipped, behaviour::Meta { version: "2".into(), ..slowly }, |view| slow(view, "anew"));
    for (name, next) in [
        ("test/meets-calls", (|view: &View| asks_its_own(view, "call")) as fn(&View) -> Value),
        ("test/meets-spawns", |view: &View| asks_its_own(view, "start")),
    ] {
        let mut asking = meta(name, &["test.mark"], &["done"]);
        asking.hears = vec![heard("halt", "play.halt"), heard("again", "play.again")];
        add(shipped, asking, next);
    }
    let mut keeping = meta("test/meets-keeper", &["test.mark", "test.apply"], &["done"]);
    keeping.hears = vec![
        Hears { outside: false, ..heard("up", "slow.up") },
        heard("halt", "play.halt"),
        heard("again", "play.again"),
    ];
    add(shipped, keeping, keeper);
    let mut turning = meta("test/turns", &["test.mark"], &["done"]);
    turning.hears = vec![heard("halt", "play.halt")];
    add(shipped, turning.clone(), |view| turns(view, false));
    add(shipped, behaviour::Meta { version: "2".into(), ..turning }, |view| turns(view, true));
}

fn held(seen: &Seen) -> bool {
    seen.said("test.reached") >= 1 || seen.said("instance.stopped") >= 1
}

/// Something stopped by a decision of what started it, and asked for
/// again by another of that while the stop waits.
fn by_its_parent(name: &'static str, source: &'static str) -> Scenario {
    Scenario::of(name, source)
        .and(once(|seen| seen.said("slow.up") >= 1, Does::Say("play.halt", json!({ "act": 1 }))))
        .and(once(held, Does::Say("play.again", json!({ "act": 2 }))))
}

/// Something of its own stopped by a step of another tree; `asked` is
/// what asks for it again while the stop waits.
fn of_its_own(name: &'static str, asked: Does) -> Scenario {
    Scenario::of(name, "behaviour:test/meets-keeper@1")
        .and(then(Does::Apply("behaviour:test/slow-up@1", json!({}))))
        .and(once(|seen| seen.said("instance.state") >= 1, Does::Say("play.halt", json!({ "act": 1 }))))
        .and(once(held, asked))
}

/// What a play came to, with nothing in its way: the one that was there
/// (`was`) was stopped whole, once, and never took what was applied; and
/// there is one after it under its name (`now`), alive, whose steps ran.
/// `updates` is how many definitions were taken in all: by what was
/// applied over, and never by what was being stopped.
fn stopped_and_made_anew(found: &Found, now: &str, was: Option<&str>, updates: u64) {
    let usual = &found.usual;
    let said = |topic: &str| usual["said"][topic].as_u64().unwrap_or(0);
    let asked = |what: &str| usual["asked"][what].as_u64().unwrap_or(0);
    assert_eq!(usual["instances"][now]["status"], "active", "{usual}");
    assert_eq!(usual["runs"][now]["main"], json!([usual["runs"][now]["main"][0]]), "one run of its steps");
    assert_eq!(usual["runs"][now]["main"][0]["status"], "ok", "{usual}");
    let (status, runs) = match was {
        None => {
            let before = usual["earlier"][now].as_array().cloned().unwrap_or_default();
            assert_eq!(before.len(), 1, "the one that was stopped is there, before it: {usual}");
            (before[0]["instance"]["status"].clone(), before[0]["runs"]["main"].clone())
        }
        Some(was) => (usual["instances"][was]["status"].clone(), usual["runs"][was]["main"].clone()),
    };
    assert_eq!(status, "stopped", "{usual}");
    assert_eq!(runs.as_array().map(Vec::len), Some(1), "it took nothing: {usual}");
    let taken = usual["said"]["instance.updated"].as_u64().unwrap_or(0);
    assert_eq!((said("instance.stopped"), taken, said("instance.update_failed")), (1, updates, 0), "{usual}");
    assert_eq!(said("run.failed"), 0, "nobody was told that anything failed: {usual}");
    assert_eq!(
        (asked(":test.lingers (on_stop 0)"), asked(":test.mark (on_stop 1)")),
        (1, 1),
        "what it does as it stops was done whole, once: {usual}"
    );
    assert_eq!(usual["amiss"], json!([]));
}

#[tokio::test]
async fn a_call_that_comes_to_what_is_being_stopped_waits_and_starts_it_anew_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(by_its_parent("calls", "behaviour:test/meets-calls@1")).await;
    stopped_and_made_anew(&found, "test/meets-calls@1[test/meets-calls] > test/slow-up@1[the-kid]", None, 0);
    let again = &found.usual["runs"]["test/meets-calls@1[test/meets-calls]"]["on.again"][0];
    assert_eq!(again["status"], "ok", "{again}");
    assert_eq!(again["steps"]["back"]["gave"]["n"], 2, "the call is given what the steps it asked for gave");
    found.held();
}

#[tokio::test]
async fn a_start_that_comes_to_what_is_being_stopped_waits_and_starts_it_anew_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(by_its_parent("spawns", "behaviour:test/meets-spawns@1")).await;
    stopped_and_made_anew(
        &found,
        "test/meets-spawns@1[test/meets-spawns] > test/slow-up@1[the-kid]",
        None,
        0,
    );
    let again = &found.usual["runs"]["test/meets-spawns@1[test/meets-spawns]"]["on.again"][0];
    assert_eq!(again["status"], "ok", "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_step_of_another_tree_that_applies_what_is_being_stopped_waits_and_makes_it_anew_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(of_its_own("stepped", Does::Say("play.again", json!({ "act": 2 })))).await;
    stopped_and_made_anew(&found, "test/slow-up@1[test/slow-up]", None, 0);
    let again = &found.usual["runs"]["test/meets-keeper@1[test/meets-keeper]"]["on.again"][0];
    assert_eq!(again["status"], "ok", "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn somebody_who_applies_what_is_being_stopped_is_answered_once_it_is_made_anew_wherever_the_conductor_is_stopped()
 {
    let found =
        anywhere(of_its_own("asked", Does::Asks("behaviour:test/slow-up@2", json!({ "n": 2 })))).await;
    let (now, was) = ("test/slow-up@2[test/slow-up]", "test/slow-up@1[test/slow-up]");
    stopped_and_made_anew(&found, now, Some(was), 0);
    assert_eq!(found.usual["answered"], json!(["made"]), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_stop_whose_asker_is_cut_short_goes_on_to_its_end_and_what_asks_for_the_same_thing_waits_for_it() {
    // Stopped where the step that asked for the stop has been cut short,
    // which is what this is of: from the first thing the steps that run
    // again say. Before that, a conductor that comes back finishes the
    // stop before anybody applies, and nothing is cut.
    let since_cut = |place: &Place| {
        let again = place.nth == 2 && (place.step == "kid" || place.behaviour == "test/slow-up@1");
        place.step == "mark" || again
    };
    let cut_short = Scenario::of("turns", "behaviour:test/turns@1")
        .and(once(|seen| seen.said("slow.up") >= 1, Does::Say("play.halt", json!({ "act": 1 }))))
        .and(once(held, Does::Asks("behaviour:test/turns@2", json!({}))))
        .only(since_cut);
    let found = anywhere(cut_short).await;
    assert!(
        found.tried.len() >= 20,
        "it was stopped where the stop went on by itself: {}",
        found.tried.len()
    );
    stopped_and_made_anew(&found, "test/turns@2[test/turns] > test/slow-up@1[the-kid]", None, 1);
    let halt = &found.usual["runs"]["test/turns@2[test/turns]"]["on.halt"][0];
    assert_eq!(halt["status"], "cancelled", "the step that asked for the stop was cut short: {halt}");
    assert_eq!(found.usual["instances"]["test/turns@2[test/turns]"]["status"], "active", "{}", found.usual);
    found.held();
}
