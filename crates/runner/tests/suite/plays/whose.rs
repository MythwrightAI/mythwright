//! Whose events a behaviour hears and says, stopped anywhere and started
//! again: a handler that says no scope hears its own project's and what is
//! nobody's, one that says `fleet` every project's, one in no project only
//! what is nobody's, and a wait hears as a handler does; and what is said
//! of another project, by a decision, by one for each of a list and by a
//! rule that watches a decision, is said once, whether the factory is
//! stopped or the conductor that said it alone.

use behaviour::{Hears, Shipped, View};
use serde_json::{Value, json};

use super::alone::{How, several, stopped_alone};
use crate::anywhere::{Does, Place, Scenario, anywhere, once, then};
use crate::behaved::{add, gave, meta, staged};

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

/// For each `w.thing` it hears, says it heard it.
fn hearer(view: &View) -> Value {
    if view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let told = one("told", "emit", json!({ "topic": "w.heard", "n": view.heard["data"]["n"] }));
    staged(view, &[vec![told]], json!({ "end": "done" }))
}

/// Waits for a thing, saying it waits, and then for one of any project.
fn waiter(view: &View) -> Value {
    let n = |key: &str| gave(view, key).map_or(Value::Null, |out| out["event"]["data"]["n"].clone());
    let stages = [
        vec![one("own", "wait", json!({ "event": "w.thing", "say": { "topic": "w.waiting", "n": 1 } }))],
        vec![one("first", "emit", json!({ "topic": "w.given", "to": "own", "n": n("own") }))],
        vec![one(
            "any",
            "wait",
            json!({ "event": "w.thing", "scope": "fleet", "say": { "topic": "w.waiting", "n": 2 } }),
        )],
        vec![one("second", "emit", json!({ "topic": "w.given", "to": "any", "n": n("any") }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Says things of another project: for each of a list, and by a decision;
/// and stays.
fn says_far(view: &View) -> Value {
    if !view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let each = json!({
        "key": "each", "do": "emit", "with": { "topic": "far.each", "project": "far" },
        "each": [{ "n": 1 }, { "n": 2 }],
    });
    let told = one("told", "emit", json!({ "topic": "far.told", "project": "far", "by": "step" }));
    staged(view, &[vec![each], vec![told]], json!({ "end": "done" }))
}

/// The other project's, which marks each thing said of it.
fn hears_far(view: &View) -> Value {
    if view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let key = format!("heard-{}", kernel::text::display(&view.heard["topic"]));
    staged(view, &[vec![one("heard", "test.mark", json!({ "key": key }))]], json!({ "end": "done" }))
}

/// Says something of another project by a rule that watches its decision
/// once it has run a while.
fn watches_far(view: &View) -> Value {
    let mut work = one("work", "test.sleep", json!({ "for": "90s" }));
    work["watch"] = json!([{ "after": "1m", "emit": { "topic": "far.late", "project": "far" } }]);
    staged(view, &[vec![work]], json!({ "end": "done" }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut hearing = meta("test/hearer", &[], &["done"]);
    hearing.hears = vec![Hears { name: Some("heard".into()), on: "w.thing".into(), ..Hears::default() }];
    add(shipped, hearing.clone(), hearer);
    hearing.name = "test/everywhere".into();
    hearing.hears[0].scope = Some("fleet".into());
    add(shipped, hearing, hearer);
    add(shipped, meta("test/waiter", &[], &["done"]), waiter);
    let mut saying = meta("test/says-far", &[], &["done"]);
    saying.hears = vec![Hears { on: "says.poke".into(), outside: true, ..Hears::default() }];
    add(shipped, saying, says_far);
    let mut far = meta("test/hears-far", &["test.mark"], &["done"]);
    far.hears = vec![Hears { name: Some("said".into()), on: "far.*".into(), ..Hears::default() }];
    add(shipped, far, hears_far);
    add(shipped, meta("test/watches-far", &["test.sleep"], &["done"]), watches_far);
}

fn things(scenario: Scenario) -> Scenario {
    scenario
        .and(once(
            |seen| seen.said("instance.active") >= 1,
            Does::Say("w.thing", json!({ "act": 1, "n": 1, "project": "blog" })),
        ))
        .and(once(
            |seen| seen.said("w.thing") >= 1,
            Does::Say("w.thing", json!({ "act": 2, "n": 2, "project": "shop" })),
        ))
        .and(once(|seen| seen.said("w.thing") >= 2, Does::Say("w.thing", json!({ "act": 3, "n": 3 }))))
}

fn said(usual: &Value, topic: &str) -> u64 {
    usual["said"][topic].as_u64().unwrap_or(0)
}

#[tokio::test]
async fn a_handler_that_says_no_scope_hears_its_own_projects_and_what_is_nobodys_wherever_the_conductor_is_stopped()
 {
    let mut hearer = Scenario::of("hearer", "behaviour:test/hearer@1");
    hearer.acts = vec![then(Does::ApplyFor("shop", "behaviour:test/hearer@1", json!({})))];
    let found = anywhere(things(hearer)).await;
    // Another project's thing was said and not heard: its own and
    // nobody's were.
    assert_eq!(said(&found.usual, "w.thing"), 3, "{}", found.usual);
    assert_eq!(said(&found.usual, "w.heard"), 2, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_handler_hears_another_projects_event_only_because_it_says_fleet_wherever_the_conductor_is_stopped()
{
    let mut everywhere = Scenario::of("everywhere", "behaviour:test/everywhere@1");
    everywhere.acts = vec![then(Does::ApplyFor("shop", "behaviour:test/everywhere@1", json!({})))];
    let found = anywhere(things(everywhere)).await;
    assert_eq!(said(&found.usual, "w.heard"), 3, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn something_in_no_project_hears_what_is_nobodys_and_no_projects_wherever_the_conductor_is_stopped() {
    let found = anywhere(things(Scenario::of("hearer", "behaviour:test/hearer@1"))).await;
    assert_eq!(said(&found.usual, "w.heard"), 1, "{}", found.usual);
    found.held();
}

#[tokio::test]
async fn a_wait_hears_as_a_handler_does_and_another_projects_only_saying_fleet_wherever_the_conductor_is_stopped()
 {
    let mut waiter = Scenario::of("waiter", "behaviour:test/waiter@1");
    waiter.acts = vec![
        then(Does::ApplyFor("shop", "behaviour:test/waiter@1", json!({}))),
        // Another project's is not given to the wait that says nothing:
        // its own project's is.
        once(
            |seen| seen.said("w.waiting") >= 1,
            Does::Say("w.thing", json!({ "act": 1, "n": 1, "project": "blog" })),
        ),
        once(
            |seen| seen.said("w.thing") >= 1,
            Does::Say("w.thing", json!({ "act": 2, "n": 2, "project": "shop" })),
        ),
        // And the one that says the whole factory is given another's.
        once(
            |seen| seen.said("w.waiting") >= 2,
            Does::Say("w.thing", json!({ "act": 3, "n": 3, "project": "blog" })),
        ),
    ];
    let found = anywhere(waiter).await;
    assert_eq!(said(&found.usual, "w.given"), 2, "{}", found.usual);
    let run = &found.usual["runs"]["test/waiter@1[test/waiter]"]["main"][0]["steps"];
    assert_eq!(run["first"]["status"], "ok", "{}", found.usual);
    let given: Vec<&Value> =
        ["own", "any"].iter().map(|key| &run[*key]["gave"]["event"]["data"]["n"]).collect();
    assert_eq!(given, [&json!(2), &json!(3)], "{}", found.usual);
    found.held();
}

/// What says things of another project, and the other project's, which
/// hears them.
fn far(says: Does) -> Scenario {
    let mut scenario = Scenario::of("says", "behaviour:test/says-far@1").apart();
    scenario.acts = vec![
        then(Does::ApplyFor("far", "behaviour:test/hears-far@1", json!({}))),
        once(|seen| seen.said("instance.active") >= 1, says),
    ];
    scenario
}

#[tokio::test]
async fn an_event_said_of_another_project_is_said_once_where_the_conductor_that_said_it_is_stopped() {
    if !several() {
        return;
    }
    // What says it is a project's too, and it is that project's conductor
    // that is stopped, just after the event is kept in the other's
    // journal: for each of a list, and by a decision.
    let scenario = far(Does::ApplyFor("near", "behaviour:test/says-far@1", json!({})));
    let at = |place: &Place| ["far.each", "far.told"].contains(&place.topic.as_str());
    let (usual, places) = stopped_alone(&scenario, "near", at, How::Alone).await;
    assert_eq!((said(&usual, "far.each"), said(&usual, "far.told")), (2, 1), "{usual}");
    assert_eq!((usual["asked"]["heard:test.mark"].as_u64(), places), (Some(3), 3), "{usual}");
}

#[tokio::test]
async fn an_event_said_of_another_project_is_said_once_wherever_the_factory_is_stopped() {
    let at = |place: &Place| ["far.each", "far.told"].contains(&place.topic.as_str());
    let found = anywhere(far(Does::Apply("behaviour:test/says-far@1", json!({}))).only(at)).await;
    assert_eq!((said(&found.usual, "far.each"), said(&found.usual, "far.told")), (2, 1), "{}", found.usual);
    found.held();
}

/// Whoever hears is listening before the decision that is watched begins.
fn watching(watches: Does) -> Scenario {
    let mut scenario = Scenario::of("watches", "behaviour:test/watches-far@1").apart().over("3m", "10s");
    scenario.acts = vec![
        then(Does::ApplyFor("far", "behaviour:test/hears-far@1", json!({}))),
        once(|seen| seen.said("instance.active") >= 1, watches),
    ];
    scenario
}

#[tokio::test]
async fn what_a_rule_says_of_another_project_is_said_once_where_the_conductor_that_said_it_is_stopped() {
    if !several() {
        return;
    }
    // Stopped just after the rule's event is kept in the other's journal,
    // while the decision it watches is under way: started again, it is
    // done again and its rule fires again, and says nothing twice.
    let scenario = watching(Does::ApplyFor("near", "behaviour:test/watches-far@1", json!({})));
    let at = |place: &Place| place.topic == "far.late";
    let (usual, places) = stopped_alone(&scenario, "near", at, How::Alone).await;
    assert_eq!((said(&usual, "far.late"), places), (1, 1), "{usual}");
}

#[tokio::test]
async fn what_a_rule_says_of_another_project_is_said_once_wherever_the_factory_is_stopped() {
    let at = |place: &Place| place.topic == "far.late";
    let found = anywhere(watching(Does::Apply("behaviour:test/watches-far@1", json!({}))).only(at)).await;
    assert_eq!(said(&found.usual, "far.late"), 1, "{}", found.usual);
    found.held();
}
