//! A handler paused by its instance's settings (`hears[].paused`, card 1637), stopped anywhere and started again:
//! applied paused by what keeps it, as a round of it is under way, it ends that round first (it is carried over),
//! takes nothing while paused, and turned on again takes what was said meanwhile, in order, once each. A handler
//! beside it that takes turns with it is not held by it; and whoever waits for an event's hearers is not kept
//! waiting by one that is paused.

use behaviour::{Hears, Shipped, View};
use serde_json::{Value, json};

use super::asked;
use crate::Rig;
use crate::anywhere::{Does, Scenario, Seen, anywhere, once, then};
use crate::behaved::{add, meta, setting, source, staged};

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

fn heard(name: &str, on: &str) -> Hears {
    Hears { name: Some(name.into()), on: on.into(), outside: true, ..Hears::default() }
}

/// What keeps the paused one going, as a pipeline's keeper does: as it begins, and each time it is told, it starts
/// its child again, paused where it is told so.
fn keeper(view: &View) -> Value {
    let paused = view.heard["data"]["paused"].as_bool().unwrap_or(false);
    let with = if paused { json!({ "paused": true }) } else { json!({}) };
    let start = one("kid", "start", json!({ "blueprint": "test/paused", "as": "kid", "with": with }));
    staged(view, &[vec![start]], json!({ "end": "done" }))
}

/// Each event its `heard` takes, after a while, kept in the order taken; each its `beside` takes, kept at once.
fn kid(view: &View) -> Value {
    if view.heard.is_null() {
        return json!({ "end": "done" });
    }
    let act = view.heard["data"]["act"].clone();
    let stages = match view.by.as_str() {
        "heard" => vec![
            vec![one("slow", "test.sleep", json!({ "for": "1m" }))],
            vec![one("keep", "keep", json!({ "in": "heard", "what": act }))],
        ],
        _ => vec![vec![one("keep", "keep", json!({ "in": "beside", "what": act }))]],
    };
    staged(view, &stages, json!({ "end": "done" }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let mut keeping = meta("test/pauser", &[], &["done"]);
    keeping.hears = vec![heard("set", "pauser.set")];
    add(shipped, keeping, keeper);
    let mut paused = meta("test/paused", &["test.sleep"], &["done"]);
    paused.takes = vec![setting("paused", "flag", json!(false))];
    paused.one_at_a_time = true;
    paused.carried = true;
    paused.hears = vec![
        Hears { paused: Some("params.paused".into()), ..heard("heard", "paused.go") },
        heard("beside", "paused.go"),
    ];
    add(shipped, paused, kid);
    let mut unread = meta("test/paused-unread", &[], &["done"]);
    unread.takes = vec![setting("paused", "flag", json!(true))];
    unread.hears = vec![Hears { paused: Some("params.paused &&".into()), ..heard("heard", "paused.go") }];
    add(shipped, unread, kid);
}

const KID: &str = "test/pauser@1[test/pauser] > test/paused@1[kid]";

fn go(act: u64) -> Does {
    Does::Say("paused.go", json!({ "act": act }))
}

#[tokio::test]
async fn a_handler_paused_as_its_round_is_under_way_ends_it_and_turned_on_takes_what_it_missed_once_each_wherever_the_conductor_is_stopped()
 {
    let pausing = Scenario::of("pauser", "behaviour:test/pauser@1")
        .and(then(go(1)))
        .and(then(go(2)))
        .and(once(
            |seen: &Seen| seen.of_step("step.started", "slow") > 0,
            Does::Say("pauser.set", json!({ "act": 3, "paused": true })),
        ))
        .and(then(go(4)))
        .and(then(Does::Say("pauser.set", json!({ "act": 5, "paused": false }))))
        .and(then(go(6)))
        .over("10m", "1m");
    let found = anywhere(pausing).await;
    let state = &found.usual["instances"][KID]["state"];
    assert_eq!(state["heard"], json!([1, 2, 4, 6]), "each once, in the order said: {}", found.usual);
    assert_eq!(state["beside"], json!([1, 2, 4, 6]), "what is beside it is not held by it: {}", found.usual);
    assert_eq!(asked(&found, "slow:test.sleep"), 4, "no round of it was cut short: {}", found.usual);
    found.held();
}

#[tokio::test]
async fn whoever_waits_for_an_events_hearers_is_not_kept_waiting_by_one_paused() {
    let rig = Rig::new().await;
    let applied = rig.apply(&source("test/pauser"), json!({})).await;
    rig.finished(&applied).await;
    let all = rig.engine.processes(runner::ProcessFilter::default()).await.unwrap();
    let kid = all.iter().find(|one| one.key == "kid").expect("the child it keeps").id.clone();
    rig.event("instance.active", |event| event.source.instance.as_deref() == Some(kid.as_str())).await;
    let mark = rig.mark();
    let set = json!({ "act": 1, "paused": true });
    rig.journal.emit("pauser.set", kernel::Source::default(), set).await.unwrap();
    // Carried over to its settings paused: from there its `heard` takes nothing.
    rig.event("instance.updated", |event| {
        event.seq > mark && event.source.instance.as_deref() == Some(kid.as_str())
    })
    .await;
    let heard = rig.mark();
    let said = rig.journal.emit("paused.go", kernel::Source::default(), json!({ "act": 2 })).await.unwrap();
    rig.soon("whoever waits for what hears it", rig.engine.handled(&rig.journal, &said)).await;
    rig.event("run.finished", |event| event.seq > heard && event.data["flow"] == "on.beside").await;
    assert_eq!(rig.instance(&kid).await.state["beside"], json!([2]), "what is beside it heard it");
    assert!(rig.instance(&kid).await.state.get("heard").is_none(), "the paused one took nothing");
    // Paused is every handler paused: one beside it that is not leaves it at work.
    assert!(!rig.engine.is_paused(&kid).await);
}

#[tokio::test]
async fn a_handler_whose_pause_cannot_be_worked_out_hears_nothing_says_why_and_is_never_taken_for_paused() {
    let rig = Rig::new().await;
    let mark = rig.mark();
    let id = rig.apply(&source("test/paused-unread"), json!({})).await.instance;
    let failed = rig.event("handler.failed", |event| event.seq > mark).await;
    let why = failed.data["error"].as_str().unwrap_or_default();
    assert!(why.contains("whether it is paused (`params.paused &&`) could not be worked out"), "{why}");
    assert!(!rig.engine.is_paused(&id).await, "only a pause that is positively so lets what it writes go");
}
