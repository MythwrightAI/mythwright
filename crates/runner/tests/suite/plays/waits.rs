//! What a behaviour waits for, stopped anywhere and started again: an
//! answer to what it asks, a while, an event that never comes, and what it
//! started, together.

use behaviour::{Shipped, View};
use serde_json::{Value, json};

use super::{asked, said};
use crate::Rig;
use crate::anywhere::{Does, Scenario, Seen, anywhere, once};
use crate::behaved::{add, gave, meta, staged};
use crate::judged::rested;

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

/// Asks, waits for the answer to what it asked, and uses it.
fn asks(view: &View) -> Value {
    let ask = one(
        "ask",
        "wait",
        json!({
            "event": "answer.given",
            "where": "event.data.to == \"colour\"",
            "say": { "topic": "question.asked", "of": "colour" },
        }),
    );
    let colour = gave(view, "ask").map_or(Value::Null, |ask| ask["event"]["data"]["colour"].clone());
    let used = gave(view, "use").map_or(Value::Null, |used| used["got"].clone());
    let stages = [vec![ask], vec![one("use", "test.echo", json!({ "got": colour }))]];
    staged(view, &stages, json!({ "end": "done", "said": { "colour": used } }))
}

/// Waits for what is never said, and gives up when it said it would.
fn gives_up(view: &View) -> Value {
    let ask = one("ask", "wait", json!({ "event": "never.said", "timeout": "2m" }));
    let gave_up = gave(view, "ask").map_or(Value::Null, |ask| ask["timed_out"].clone());
    let stages = [vec![ask], vec![one("after", "test.echo", json!({ "gave_up": gave_up }))]];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Waits a while, and then marks.
fn naps(view: &View) -> Value {
    let stages = [
        vec![one("nap", "wait", json!({ "for": "2m" }))],
        vec![one("after", "test.mark", json!({ "key": "after-nap" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Waits a while, and then marks, reading its wait as over once it is in
/// the view at all, in hand or ended, as a person's own script may: so it
/// is to be asked no view a run never stopped is asked, which a run
/// taken up with its wait in hand would be.
fn naps_heedless(view: &View) -> Value {
    if view.done("nap").is_none() {
        return json!({ "do": [one("nap", "wait", json!({ "for": "2m" }))] });
    }
    if view.done("after").is_none() {
        return json!({ "do": [one("after", "test.mark", json!({ "key": "after-nap" }))] });
    }
    json!({ "end": "done" })
}

/// Starts three side by side, one of them over at once, and waits for
/// them together, with a name nothing was started under.
fn gathers(view: &View) -> Value {
    let start = |key: &str, named: &str| one(key, "start", json!({ "blueprint": named, "as": key }));
    let all = one("all", "wait", json!({ "ended": ["one", "two", "three", "never"] }));
    let stages = [
        vec![start("one", "test/slow"), start("two", "test/slower"), start("three", "test/instant")],
        vec![all],
        vec![one("after", "test.mark", json!({ "key": "after-all" }))],
    ];
    let all = gave(view, "all").cloned().unwrap_or_default();
    staged(view, &stages, json!({ "end": "done", "said": { "ended": all["ended"], "gave": all["gave"] } }))
}

/// Sleeps `nap`, then marks `key`.
fn slept(view: &View, nap: &str, key: &str) -> Value {
    let stages = [
        vec![one("nap", "test.sleep", json!({ "for": nap }))],
        vec![one("done", "test.mark", json!({ "key": key }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Waits for one thing, takes a while, and then waits for another from
/// just after the first: what was said meanwhile is heard.
fn after_it(view: &View) -> Value {
    let first = gave(view, "first").cloned().unwrap_or_default();
    let second = one("second", "wait", json!({ "event": "a.two", "after": first["place"] }));
    let stages = [
        vec![one("first", "wait", json!({ "event": "a.one" }))],
        vec![one("hold", "test.lingers", json!({ "name": "hold" }))],
        vec![second],
    ];
    let heard = gave(view, "second").map_or(Value::Null, |second| second["event"]["data"]["word"].clone());
    staged(view, &stages, json!({ "end": "done", "said": { "heard": heard } }))
}

/// Hears four words in each way a wait is decided: alone, for each of a list, and among the decisions done for an
/// item, which goes on after it to a gate.
fn hears_each_way(view: &View) -> Value {
    let word = |n: u64| json!({ "event": "word.said", "where": format!("event.data.n == {n}") });
    let list =
        json!({ "key": "list", "do": "wait", "with": { "event": "word.said" }, "each": [word(2), word(3)] });
    let item = json!([one("said", "wait", word(4)), one("held", "test.gate", json!({ "name": "held" }))]);
    let items = json!({ "key": "items", "do": "each", "each": [item] });
    staged(view, &[vec![one("alone", "wait", word(1))], vec![list], vec![items]], json!({ "end": "done" }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    add(shipped, meta("test/hears-each-way", &["test.gate"], &["done"]), hears_each_way);
    add(shipped, meta("test/after-it", &["test.lingers"], &["done"]), after_it);
    add(shipped, meta("test/asks", &["test.echo"], &["done"]), asks);
    add(shipped, meta("test/gives-up", &["test.echo"], &["done"]), gives_up);
    add(shipped, meta("test/naps", &["test.mark"], &["done"]), naps);
    add(shipped, meta("test/naps-heedless", &["test.mark"], &["done"]), naps_heedless);
    add(shipped, meta("test/gathers", &["test.mark"], &["done"]), gathers);
    add(shipped, meta("test/slow", &["test.sleep", "test.mark"], &["done"]), |view| {
        slept(view, "1m", "slow-done")
    });
    add(shipped, meta("test/slower", &["test.sleep", "test.mark"], &["done"]), |view| {
        slept(view, "3m", "slower-done")
    });
}

#[tokio::test]
async fn a_wait_asks_once_and_takes_its_answer_wherever_the_conductor_is_stopped() {
    let answer = json!({ "act": "answer", "to": "colour", "colour": "red" });
    let asking = Scenario::of("asks", "behaviour:test/asks@1")
        .and(once(|seen: &Seen| seen.said("question.asked") > 0, Does::Say("answer.given", answer)));
    let found = anywhere(asking).await;
    assert_eq!(said(&found, "question.asked"), 1);
    let run = &found.usual["runs"]["test/asks@1[test/asks]"]["main"][0];
    assert_eq!(run["outputs"], json!({ "colour": "red" }), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_wait_for_a_while_and_one_that_gives_up_end_when_they_would_wherever_the_conductor_is_stopped() {
    let found = anywhere(Scenario::of("gives-up", "behaviour:test/gives-up@1").over("4m", "1m")).await;
    let after = &found.usual["runs"]["test/gives-up@1[test/gives-up]"]["main"][0]["steps"]["after"]["gave"];
    assert_eq!(after, &json!({ "gave_up": true }), "{}", found.usual);
    found.held();
    let found = anywhere(Scenario::of("naps", "behaviour:test/naps@1").over("4m", "1m")).await;
    assert_eq!(asked(&found, "after:test.mark"), 1);
    found.held();
}

#[tokio::test]
async fn a_wait_its_behaviour_reads_as_over_while_in_hand_still_ends_when_it_would_wherever_the_conductor_is_stopped()
 {
    let found =
        anywhere(Scenario::of("naps-heedless", "behaviour:test/naps-heedless@1").over("4m", "1m")).await;
    let run = &found.usual["runs"]["test/naps-heedless@1[test/naps-heedless]"]["main"][0];
    assert_eq!(run["steps"]["nap"]["status"], "ok", "{}", found.usual);
    assert_eq!(asked(&found, "after:test.mark"), 1);
    found.held();
}

#[tokio::test]
async fn what_was_started_side_by_side_is_waited_for_together_once_wherever_the_conductor_is_stopped() {
    let gathering = Scenario::of("gathers", "behaviour:test/gathers@1").over("10m", "1m").judged(rested);
    let found = anywhere(gathering).await;
    let run = &found.usual["runs"]["test/gathers@1[test/gathers]"]["main"][0];
    let ended = json!({ "one": "done", "two": "done", "three": "done", "never": null });
    assert_eq!(run["outputs"]["ended"], ended, "{}", found.usual);
    assert_eq!(run["outputs"]["gave"], json!([{}, {}, { "v": 1 }, null]), "{}", found.usual);
    assert_eq!(asked(&found, "after:test.mark"), 1, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn what_each_wait_of_a_run_heard_is_known_of_it_read_whole_and_listed_while_in_hand_and_once_ended() {
    let rig = Rig::new().await;
    let applied = rig.apply("behaviour:test/hears-each-way@1", json!({})).await;
    let run = applied.run.clone().expect("a run was started");
    let mut waiting = rig.follow("step.waiting");
    for n in 1..=4 {
        rig.soon("a wait to listen", waiting.next()).await.unwrap();
        let by = kernel::Source::actor("user:ada").taking(Some("private:words"));
        rig.journal.emit("word.said", by, json!({ "n": n })).await.unwrap();
    }
    // The last was heard in an item still in hand: what its wait gave is in a row of its own, which says no action.
    rig.reached("held").await;
    let heard = async |what: &str| {
        let whole = rig.engine.run(&run).await.unwrap();
        let listed = rig.engine.runs(&applied.instance, 5).await.unwrap();
        assert!(
            listed.iter().all(|one| one.steps.is_empty()),
            "{what}: a listed run comes without its steps"
        );
        let mut found = Vec::new();
        for of in [vec![whole], listed] {
            let places = rig.engine.places(&of).await.unwrap().remove(&run).expect("the run's places");
            assert!(!places.unread, "{what}: {places:?}");
            assert!(places.heard.iter().all(|event| event.source.takes.as_deref() == Some("private:words")));
            // In the order of their numbers: a list reads a run's steps in no order.
            let mut heard: Vec<u64> =
                places.heard.iter().filter_map(|event| event.data["n"].as_u64()).collect();
            heard.sort_unstable();
            found.push(heard);
        }
        found
    };
    assert_eq!(heard("in hand").await, [[1, 2, 3, 4], [1, 2, 3, 4]]);
    rig.open("held");
    assert_eq!(rig.finished(&applied).await.status, runner::RunStatus::Ok);
    assert_eq!(heard("ended").await, [[1, 2, 3, 4], [1, 2, 3, 4]]);
}

#[tokio::test]
async fn a_wait_begun_just_after_what_an_earlier_one_heard_hears_what_was_said_between_wherever_the_conductor_is_stopped()
 {
    let waiting = |seen: &Seen| seen.said("step.waiting") >= 1;
    let held = |seen: &Seen| seen.of_step("step.started", "hold") >= 1;
    let after = Scenario::of("after-it", "behaviour:test/after-it@1")
        .and(once(waiting, Does::Say("a.one", json!({ "act": 1 }))))
        .and(once(held, Does::Say("a.two", json!({ "act": 2, "word": "between" }))));
    let found = anywhere(after).await;
    let run = &found.usual["runs"]["test/after-it@1[test/after-it]"]["main"][0];
    assert_eq!(run["outputs"], json!({ "heard": "between" }), "{}", found.usual);
    found.held();
}
