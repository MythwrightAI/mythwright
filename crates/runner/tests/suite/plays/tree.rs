//! What a behaviour hears only of its own tree (`scope: tree`), stopped
//! anywhere and started again: a handler, and a wait, that take a word
//! from what was started under the same root as they were, and from
//! nobody else who may say the topic. Somebody outside says it, and a
//! step of another tree says it, and neither is taken.
//!
//! This is what keeps something that gives turns from being stood in for:
//! the topic alone says only that whoever said it may say that topic.

use behaviour::{Hears, Shipped, View};
use serde_json::{Value, json};

use super::{asked, said};
use crate::anywhere::{Does, Scenario, anywhere, then};
use crate::behaved::{add, gave, meta, staged};

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

fn start(key: &str, named: &str) -> Value {
    one(key, "start", json!({ "blueprint": named, "as": key, "with": {} }))
}

fn heard(name: &str, on: &str) -> Hears {
    Hears { name: Some(name.into()), on: on.into(), ..Hears::default() }
}

/// Where it began, nothing; and what each run of a handler does.
fn standing(view: &View, stages: &[Vec<Value>]) -> Value {
    match view.heard.is_null() {
        true => json!({ "end": "done" }),
        false => staged(view, stages, json!({ "end": "done" })),
    }
}

/// Starts what gives a place and what takes one, side by side under it.
fn grove(view: &View) -> Value {
    match view.heard.is_null() {
        true => staged(
            view,
            &[vec![start("gives", "test/gives")], vec![start("takes", "test/takes")]],
            json!({ "end": "done" }),
        ),
        false => json!({ "end": "done" }),
    }
}

/// Gives a place to whoever asks: says so, with which asking it was.
fn gives(view: &View) -> Value {
    let given = json!({ "topic": "place.given", "n": view.heard["data"]["n"] });
    standing(view, &[vec![one("given", "emit", given)]])
}

/// Takes the place it is given: is counted, and says which it took.
fn takes(view: &View) -> Value {
    let taken = json!({ "topic": "place.taken", "n": view.heard["data"]["n"] });
    standing(
        view,
        &[vec![one("taken", "test.mark", json!({ "key": "taken" }))], vec![one("said", "emit", taken)]],
    )
}

/// Says that a place is given, which nothing gave: a step, of a tree of
/// its own.
fn forges(view: &View) -> Value {
    staged(
        view,
        &[vec![one("forged", "emit", json!({ "topic": "place.given", "n": 9 }))]],
        json!({ "end": "done" }),
    )
}

/// Starts what gives a place, waits for one from its own tree, and ends
/// with which it was given.
fn waits(view: &View) -> Value {
    let waited = json!({ "event": "place.given", "scope": "tree", "say": { "topic": "place.wanted" } });
    let which = gave(view, "place").map_or(Value::Null, |place| place["event"]["data"]["n"].clone());
    staged(
        view,
        &[vec![start("gives", "test/gives")], vec![one("place", "wait", waited)]],
        json!({ "end": "done", "said": { "given": which } }),
    )
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut root = meta("test/grove", &[], &["done"]);
    // It stands, so that what it started stays under it.
    root.hears = vec![heard("never", "grove.never")];
    add(shipped, root, grove);
    let mut giving = meta("test/gives", &[], &["done"]);
    giving.hears = vec![Hears { outside: true, ..heard("asked", "place.asked") }];
    add(shipped, giving, gives);
    let mut taking = meta("test/takes", &["test.mark"], &["done"]);
    taking.hears = vec![Hears { scope: Some("tree".into()), ..heard("go", "place.given") }];
    add(shipped, taking, takes);
    add(shipped, meta("test/forges", &[], &["done"]), forges);
    add(shipped, meta("test/grove-waits", &[], &["done"]), waits);
}

/// Somebody outside says a place is given; a step of another tree says
/// so; and then one is asked for, and what gives places gives it.
fn forged_then_given(scenario: Scenario) -> Scenario {
    scenario
        .and(then(Does::Say("place.given", json!({ "act": 1, "n": 7 }))))
        .and(then(Does::Apply("behaviour:test/forges@1", json!({}))))
        .and(then(Does::Say("place.asked", json!({ "act": 2, "n": 1 }))))
}

#[tokio::test]
async fn a_handler_that_hears_its_tree_takes_a_word_only_from_what_was_started_under_its_root_wherever_the_conductor_is_stopped()
 {
    let found = anywhere(forged_then_given(Scenario::of("grove", "behaviour:test/grove@1"))).await;
    // Said three times: from outside, by a step of another tree, and by
    // what gives places. Only the last was taken.
    assert_eq!(said(&found, "place.given"), 3, "{}", found.usual);
    assert_eq!(said(&found, "place.taken"), 1, "{}", found.usual);
    assert_eq!(asked(&found, "taken:test.mark"), 1, "{}", found.usual);
    let went = &found.usual["runs"]["test/grove@1[test/grove] > test/takes@1[takes]"]["on.go"];
    assert_eq!(went.as_array().map(Vec::len), Some(1), "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_wait_that_hears_its_tree_is_ended_only_by_what_was_started_under_its_root_wherever_the_conductor_is_stopped()
 {
    let found =
        anywhere(forged_then_given(Scenario::of("grove-waits", "behaviour:test/grove-waits@1"))).await;
    assert_eq!(said(&found, "place.given"), 3, "{}", found.usual);
    let run = &found.usual["runs"]["test/grove-waits@1[test/grove-waits]"]["main"][0];
    assert_eq!(run["steps"]["place"]["gave"]["event"]["data"]["n"], 1, "{}", found.usual);
    found.held();
}
