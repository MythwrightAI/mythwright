//! A pool with three hundred waiting tells each of them once, however many
//! it tells at a time: paused, every one that waits is told why; given
//! more places, every one given a place is told so.
//!
//! A run of a behaviour decides at most `behaviour::MOST_DECIDED` things,
//! and a pool that told each in a decision of its own stopped a little
//! past two hundred and fifty. Told as one decision over the list, the
//! telling is one step whatever the list holds.
//!
//! And the same with four that ask, played with the daemon stopped at each
//! place: each is told once all the same.

use std::collections::BTreeSet;

use kernel::Event;
use serde_json::{Value, json};

use crate::Rig;
use crate::found::Grain;
use crate::observed::node_with_stand_ins;
use crate::simulation::{Came, Place, Play, Scenario, simulate};

/// How many wait, beside the one that holds the pool's one place.
const WAITING: usize = 300;

/// The pool.
const POOL: &str = "shop/many";

/// What asks the pool for a place, once for each of so many names, each as
/// a name of its own, and stands: a place asked as a name is held until it
/// is given back, or until what asked for it is gone (card 1645).
const ASKERS: &str = "\
blueprint: askers
params:
  count: { type: int, default: 301 }
steps:
  ask:
    for_each: ${params.count}
    do: emit
    with: { topic: pool.asked, pool: shop/many, as: \"w-${item}\", about: \"w-${item}\" }
on:
  never:
    event: askers.never
    steps:
      heard: { do: emit, with: { topic: askers.heard } }
";

async fn the_pool(rig: &Rig, limit: u64) {
    let pool = json!({
        "blueprint": "std/pool", "project": "shop", "wait": true,
        "params": { "name": POOL, "project": "shop", "limit": limit },
    });
    let applied = rig.send("/api/apply", pool).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

/// The run of the pool's `flow` that finished after `mark`, which ended well.
async fn over(rig: &Rig, flow: &'static str, mark: u64) {
    let finished = rig
        .event("run.finished", move |event| {
            event.seq > mark
                && event.data["flow"] == flow
                && event.data["blueprint"].as_str().is_some_and(|named| named.starts_with("std/pool"))
        })
        .await;
    assert_eq!(finished.data["status"], "ok", "{:?}", finished.data);
}

/// What was said on `topic` after `mark`, each by `by`, and how many times.
async fn said(rig: &Rig, topic: &str, mark: u64, by: &str) -> (BTreeSet<String>, usize) {
    let query =
        journal::EventQuery { topics: topic.to_string(), after: mark, limit: 10_000, ..Default::default() };
    let all = rig.said(query).await;
    let each: BTreeSet<String> =
        all.iter().map(|event| event.data[by].as_str().unwrap_or_default().to_string()).collect();
    (each, all.len())
}

fn every(from: usize) -> BTreeSet<String> {
    (from..=WAITING + 1).map(|n| format!("key:w-{n}")).collect()
}

#[tokio::test]
async fn a_pool_with_three_hundred_waiting_tells_each_once_when_it_is_paused_and_when_it_gives_them_places() {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    the_pool(&rig, 1).await;
    rig.event("pool.listening", |event| event.data["pool"] == POOL).await;

    // Three hundred and one ask, one after another: the first is given
    // the place, and each of the rest is told that it waits.
    let mark = rig.mark();
    let applied = rig.send("/api/apply", json!({ "source": ASKERS, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let mut follow = rig.follow_after(mark, "pool.waiting");
    let mut told = 0;
    while told < WAITING {
        let next = tokio::time::timeout(crate::PATIENCE, follow.next()).await;
        assert!(next.is_ok(), "{told} of {WAITING} were told that they wait");
        told += 1;
    }
    assert_eq!(said(&rig, "pool.waiting", mark, "to").await, (every(2), WAITING));

    // Paused, it tells each that waits why, once.
    let mark = rig.mark();
    rig.send("/api/emit/pool.pause", json!({ "pool": POOL, "why": "the bill" })).await;
    over(&rig, "on.pause", mark).await;
    let (to, times) = said(&rig, "pool.waiting", mark, "to").await;
    assert_eq!((to, times), (every(2), WAITING));
    let query =
        journal::EventQuery { topics: "pool.waiting".into(), after: mark, limit: 1, ..Default::default() };
    assert_eq!(rig.said(query).await[0].data["why"], "the bill");

    // Going on, and given as many places as ask, it gives each a place and
    // tells it so, once.
    let mark = rig.mark();
    rig.send("/api/emit/pool.resume", json!({ "pool": POOL })).await;
    over(&rig, "on.fill", mark).await;
    let mark = rig.mark();
    the_pool(&rig, 0).await;
    over(&rig, "on.fill", mark).await;
    let (to, times) = said(&rig, "pool.granted", mark, "as").await;
    let names: BTreeSet<String> = to.iter().map(|name| format!("key:{name}")).collect();
    assert_eq!((names, times), (every(2), WAITING));
    let all = rig.read("/api/processes?live=true&project=shop").await;
    let pool = all["instances"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["blueprint"].as_str().is_some_and(|named| named.starts_with("std/pool")))
        .cloned()
        .unwrap_or(Value::Null);
    let state = rig.read(&format!("/api/processes/{}", pool["id"].as_str().unwrap())).await;
    assert_eq!(state["instance"]["state"]["held"].as_array().map(Vec::len), Some(WAITING + 1));
}

/// A pool of one place that four ask, one at a time: paused, given more
/// places, and given as many as ask.
#[derive(Clone)]
struct Told;

/// What the pool is in a play: who holds a place and who waits.
async fn held(rig: &Rig) -> Value {
    let all = rig.read("/api/processes?live=true&project=shop").await;
    for one in all["instances"].as_array().unwrap() {
        if one["blueprint"].as_str().is_some_and(|named| named.starts_with("std/pool")) {
            let one = rig.read(&format!("/api/processes/{}", one["id"].as_str().unwrap())).await;
            let state = &one["instance"]["state"];
            return json!([state["held"], state["waiting"], one["instance"]["params"]["limit"]]);
        }
    }
    Value::Null
}

/// Whether what asks has been applied. An instance is listed with the
/// version of what it runs (`askers@…`): where the daemon was stopped
/// before the apply was answered, the person applies it again only where
/// it is not there, or the four would ask twice.
async fn asked(rig: &Rig) -> bool {
    let all = rig.read("/api/processes?project=shop").await;
    let named =
        |one: &Value| one["blueprint"].as_str().and_then(|named| named.split('@').next()) == Some("askers");
    all["instances"].as_array().unwrap().iter().any(named)
}

impl Scenario for Told {
    const ACTS: usize = 4;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-queued").await;
        rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
        the_pool(&rig, 1).await;
        rig.event("pool.listening", |event| event.data["pool"] == POOL).await;
        Play::on(rig, &at).await
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        let rig = &play.rig;
        // Each done once: not again where it was done already.
        match nth {
            0 if !asked(rig).await => {
                let asked = json!({ "source": ASKERS, "project": "shop", "params": { "count": 4 } });
                rig.send("/api/apply", asked).await;
            }
            1 if rig.count_of("pool.pause").await == 0 => {
                rig.send("/api/emit/pool.pause", json!({ "pool": POOL, "why": "the bill" })).await;
            }
            // Going on: each that waits is told it still does.
            2 if rig.count_of("pool.resume").await == 0 => {
                rig.send("/api/emit/pool.resume", json!({ "pool": POOL })).await;
            }
            // Given as many places as ask, once that is over: each that
            // waits is told it has one.
            3 if held(rig).await[2] != 0 => the_pool(rig, 0).await,
            _ => {}
        }
    }

    fn heard(&self, nth: usize, play: &Play, _: &Event) -> bool {
        let over = |flow: &str| {
            play.times(|place| {
                place.topic == "run.finished" && place.within("std/pool") && place.flow == flow
            })
        };
        match nth {
            0 => over("on.asked") >= 4 && play.times(|place| place.topic == "pool.waiting") >= 3,
            1 => over("on.pause") >= 1,
            2 => over("on.resume") >= 1 && over("on.fill") >= 1,
            _ => play.times(|place| place.topic == "pool.granted") >= 4 && over("on.fill") >= 2,
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let mut counted = serde_json::Map::new();
        for topic in ["pool.asked", "pool.waiting", "pool.granted", "pool.paused", "pool.open"] {
            counted.insert(topic.to_string(), json!(play.rig.count_of(topic).await));
        }
        Came::default().with("said", Value::Object(counted)).with("pool", held(&play.rig).await)
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn four_that_wait_for_a_pool_are_each_told_once_wherever_the_daemon_is_stopped() {
    // The gate stops it inside each telling over a list; `SIMULATE=everything`
    // anywhere.
    let telling = |place: &Place| {
        place.within("std/pool") && ["granted", "say", "still"].contains(&place.step.as_str())
    };
    let found = simulate("a pool that tells each", Told, Grain::asked_or(Grain::Where(telling))).await;
    found.holds();
}
