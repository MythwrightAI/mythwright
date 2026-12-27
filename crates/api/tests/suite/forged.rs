//! A place a pool gives is taken from the pool, and from nobody else who
//! may say `pool.granted` (card 1645).
//!
//! A stage acts with what whoever applied its fleet holds, and a pool's
//! word that a card's turn has come is what sets it to work. That word
//! was held to its topic alone: whoever might say `pool.granted` said it
//! in the pool's place, and a key that held `emit:pool.granted` and
//! nothing else had the owner's stage take a card the pool had given no
//! place, past how many it lets work at once, the order it gives places
//! in and its pause. A key that starts a project's pipelines holds that
//! scope, since a pipeline's own pool says the topic.
//!
//! Now a stage hears a place given only from its own tree: its pool, or
//! itself where it has none (`scope: tree`, `runner::whose`). The key may
//! still say the topic, and what it says is kept, and nothing of the
//! fleet acts on it. The runner's own plays hold the scope itself
//! (`plays::tree`), and what each part of the fleet says it hears is held
//! beside its cases (`behaviours`' suite).
//!
//! The same is so of giving a place back (`pool.released`), one topic
//! over, which a stage's pool hears from anybody since what asks it comes
//! from other trees by design. Said from outside, which no instance said,
//! it is not heard, as an ask from outside never was. And a place held by
//! a name (`as`) is bound to the instance that asked for it: only that
//! instance, or something started under it (the round and the work a stage
//! calls), gives it back or asks for it again, and whoever was told a
//! place is theirs is told in the grant (`for`). Whoever asked and is gone
//! holds and waits for nothing, so a stage stopped and brought back takes
//! up what the one before it left, and gives its places back, as before.

use std::path::Path;
use std::sync::Arc;

use kernel::Event;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::fleets::shop;
use crate::lanes::{move_card, moved};
use crate::rows::{card_with_a_gate, let_go, pool, pool_is_free, rig, stands};
use crate::{Rig, soon};

/// Two cards made ready for a stage that lets one work at once: the first
/// holds the place, its agent held at its gate, and the second waits.
async fn one_holds_and_one_waits(rig: &Rig, at: &Path) -> (String, String) {
    let first = card_with_a_gate(rig, at, "Add a cart").await;
    let second = card_with_a_gate(rig, at, "Add a till").await;
    move_card(rig, &first, "ready", None).await;
    moved(rig, &first, "doing", 0).await;
    move_card(rig, &second, "ready", None).await;
    // A card may be said to be due more than once, and then waits for its
    // next turn too: so by who is among them, and not by the lists whole.
    let (holds, waits) = (format!("key:{first}"), format!("key:{second}"));
    let mut said = rig.follow_after(rig.mark(), "instance.state");
    soon("the second card to wait for the place the first has", async {
        loop {
            let (held, waiting) = pool(rig).await;
            if held.contains(&holds) && waiting.contains(&waits) && !held.contains(&waits) {
                break;
            }
            said.next().await.unwrap();
        }
    })
    .await;
    (first, second)
}

/// The instance of `blueprint` (its name and version) alive in the shop
/// whose `pointer` of its params is `is`.
async fn instance_of(rig: &Rig, blueprint: &str, pointer: &str, is: &str) -> String {
    let all = rig.read("/api/processes?live=true&project=shop&limit=1000").await;
    for one in all["instances"].as_array().unwrap().iter().filter(|one| one["blueprint"] == blueprint) {
        let id = one["id"].as_str().unwrap();
        let read = rig.read(&format!("/api/processes/{id}")).await;
        if read["instance"]["params"].pointer(pointer).is_some_and(|found| found == is) {
            return id.to_string();
        }
    }
    panic!("no {blueprint} in the shop says {is} at {pointer}")
}

/// What the pool `pool` granted after `after`.
async fn granted_since(rig: &Rig, pool: &str, after: u64) -> Vec<Value> {
    let query = journal::EventQuery { topics: "pool.granted".into(), limit: 10_000, ..Default::default() };
    let all = rig.said(query).await;
    all.iter()
        .filter(|event| event.seq > after && event.source.instance.as_deref() == Some(pool))
        .map(|event| event.data.clone())
        .collect()
}

/// Waits until the pool `pool` has done with what it heard said by
/// `said`: the run its handler `handler` began for it has finished.
async fn pool_heard(rig: &Rig, pool: &str, handler: &str, said: &Event) {
    let (pool, flow, after) = (pool.to_string(), format!("on.{handler}"), said.seq);
    rig.event("run.finished", move |event| {
        event.seq > after
            && event.source.instance.as_deref() == Some(pool.as_str())
            && event.data["flow"] == flow
    })
    .await;
}

#[tokio::test]
async fn a_key_that_may_say_a_place_is_given_and_nothing_else_cannot_have_a_stage_take_a_card_its_pool_gave_no_place()
 {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    // One works at once: the first card has the stage's one place, and
    // the second waits its turn behind it.
    let (first, second) = one_holds_and_one_waits(&rig, &at).await;

    // A key that may say the topic and nothing else says the second
    // card's turn has come, as the pool would say it. It may: that is
    // all its scope says. It is kept, as anything said is.
    let made =
        rig.send("/api/credentials", json!({ "name": "narrow", "scopes": ["emit:pool.granted"] })).await;
    let narrow = made["token"].as_str().unwrap().to_string();
    let forged =
        json!({ "pool": "shop/ready", "to": format!("key:{second}"), "as": second, "waited": false });
    let (status, answer) =
        rig.call(Method::POST, "/api/emit/pool.granted", Some(&narrow), Some(forged)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let its = second.clone();
    let forged = rig
        .event("pool.granted", move |event| {
            event.source.instance.is_none() && event.data["as"] == its.as_str()
        })
        .await;
    assert!(forged.source.actor.as_deref().is_some_and(|actor| actor.starts_with("key:")), "{forged:?}");

    // The first card's worker finishes, its place is given back, and the
    // pool gives it to the second: only then is the second taken. What
    // the key said came first, and nothing was begun for it.
    let_go(&at, &first).await;
    let its = second.clone();
    let given = rig
        .event("pool.granted", move |event| {
            event.source.instance.is_some() && event.data["as"] == its.as_str()
        })
        .await;
    assert!(given.seq > forged.seq, "the pool gave the place after the key said one was given");
    let taken = moved(&rig, &second, "doing", 0).await;
    assert!(
        taken > given.seq,
        "the second card was taken at {taken}, before its pool gave it a place at {}: a place said to be given by a \
         key that may say `pool.granted` (at {}) was taken for the pool's",
        given.seq,
        forged.seq
    );
    // And it was worked once, in the turn the pool gave it.
    let_go(&at, &second).await;
    moved(&rig, &second, "review", taken).await;
    pool_is_free(&rig).await;
    assert_eq!(stands(&rig, &second).await.0, "review");
    // Each card was given to its worker once: nothing was begun for what the key said.
    assert_eq!(crate::fleets::given(&rig, "shop-worker-1").await.len(), 2);
}

/// The two cards of [`one_holds_and_one_waits`] are let go one after the
/// other, and the second is taken only once the first has given its place
/// back: the pool's grant to it comes after the first card's own giving
/// back (by a step of what its stage started), and nothing else.
async fn worked_one_after_the_other(rig: &Rig, at: &Path, first: &str, second: &str) {
    let_go(at, first).await;
    let card = first.to_string();
    let given_back = rig
        .event("pool.released", move |event| {
            event.source.instance.is_some() && event.data["as"] == card.as_str()
        })
        .await;
    let card = second.to_string();
    let given = rig
        .event("pool.granted", move |event| {
            event.source.instance.is_some() && event.data["as"] == card.as_str()
        })
        .await;
    assert!(
        given.seq > given_back.seq,
        "the second card was given a place at {} before the first gave its own back at {}",
        given.seq,
        given_back.seq
    );
    let taken = moved(rig, second, "doing", 0).await;
    assert!(taken > given.seq);
    let_go(at, second).await;
    moved(rig, second, "review", taken).await;
    pool_is_free(rig).await;
    assert_eq!(crate::fleets::given(rig, "shop-worker-1").await.len(), 2, "each card was worked once");
}

#[tokio::test]
async fn a_key_that_may_say_a_place_is_given_back_and_nothing_else_cannot_have_a_stage_set_a_second_card_to_work_beside_the_first()
 {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let (first, second) = one_holds_and_one_waits(&rig, &at).await;

    // A key that may say the topic and nothing else says the first card
    // gave its place back, as the stage would say it. It may say it, and
    // it is kept; the pool hears it from nobody, and nothing is freed.
    let pool_of = instance_of(&rig, "std/pool@11", "/name", "shop/ready").await;
    let before = pool(&rig).await;
    let narrow = crate::held::key(&rig, &["emit:pool.released"]).await;
    let forged = json!({ "pool": "shop/ready", "as": first });
    let (status, answer) =
        rig.call(Method::POST, "/api/emit/pool.released", Some(&narrow), Some(forged)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let card = first.clone();
    let forged = rig
        .event("pool.released", move |event| {
            event.source.instance.is_none() && event.data["as"] == card.as_str()
        })
        .await;
    // The pool is paused from outside after it, and takes what it hears in order: once it says it is paused,
    // it has heard the place given back, and given nothing for it.
    rig.send("/api/emit/pool.pause", json!({ "pool": "shop/ready", "why": "it is looked at" })).await;
    let said_at = forged.seq;
    rig.event("pool.paused", move |event| event.seq > said_at && event.data["pool"] == "shop/ready").await;
    let given = granted_since(&rig, &pool_of, said_at).await;
    assert!(given.is_empty(), "a place said from outside to be given back was freed and given on: {given:?}");
    assert_eq!(pool(&rig).await.0, before.0, "who holds a place");
    assert_eq!(stands(&rig, &second).await.0, "ready", "the second card was set to work beside the first");
    rig.send("/api/emit/pool.resume", json!({ "pool": "shop/ready" })).await;

    worked_one_after_the_other(&rig, &at, &first, &second).await;
}

/// A blueprint of anybody's that says the place of the card it is told
/// is given back, as a stage's work says it, and ends.
const GIVES_BACK: &str = r#"
var meta = { name: "gives-back", takes: [{ name: "card", kind: "text" }], ends: ["said"] };
function next(view) {
  if ((view.done || []).length === 0) {
    return { do: [{ key: "said", do: "emit", must: true, with: { topic: "pool.released", pool: "shop/ready", as: view.about.card } }] };
  }
  return { end: "said" };
}
"#;

#[tokio::test]
async fn a_step_of_something_applied_apart_that_may_say_a_place_is_given_back_cannot_give_back_the_place_a_stage_asked_for()
 {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let (first, second) = one_holds_and_one_waits(&rig, &at).await;
    let pool_of = instance_of(&rig, "std/pool@11", "/name", "shop/ready").await;
    let before = pool(&rig).await;

    // Something applied in the project, of no tree of the fleet's, says
    // in a step of its own that the first card's place is given back. It
    // is an instance, and its word is heard: the place is the stage's,
    // and the stage did not say it, nor anything it started.
    rig.send("/api/blueprints", json!({ "source": GIVES_BACK, "file": "gives-back.js" })).await;
    let asked =
        json!({ "blueprint": "gives-back", "project": "shop", "params": { "card": first }, "wait": true });
    let applied = rig.send("/api/apply", asked).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let apart = applied["instance"].as_str().unwrap().to_string();
    let forged = rig
        .event("pool.released", move |event| event.source.instance.as_deref() == Some(apart.as_str()))
        .await;
    pool_heard(&rig, &pool_of, "released", &forged).await;
    let given = granted_since(&rig, &pool_of, forged.seq).await;
    assert!(
        given.is_empty(),
        "a step of something applied apart gave back the place the stage asked for, and it was given on: {given:?}"
    );
    assert_eq!(pool(&rig).await.0, before.0, "who holds a place");
    assert_eq!(stands(&rig, &second).await.0, "ready", "the second card was set to work beside the first");

    worked_one_after_the_other(&rig, &at, &first, &second).await;
}

#[tokio::test]
async fn a_working_stage_stopped_with_a_card_in_hand_and_brought_back_takes_up_both_cards_and_its_pool_is_left_free()
 {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let (first, second) = one_holds_and_one_waits(&rig, &at).await;

    // The stage is stopped, with the first card in hand and the second
    // waiting, and its pool goes on: what the stage asked for by the
    // cards' names was asked by an instance that is now gone.
    // The first card's worker has begun its turn, and waits at its gate.
    let thread = format!("lane:{first}");
    let begun = rig.event("agent.turn.started", move |event| event.data["thread"] == thread.as_str()).await;
    let round = instance_of(&rig, "std/lane-round@18", "/item", &first).await;
    let turn = begun.data["turn"].as_str().unwrap().to_string();
    let stage = instance_of(&rig, "std/working@25", "/row/column", "ready").await;
    rig.send(&format!("/api/processes/{stage}/stop"), json!({})).await;
    assert_eq!(stands(&rig, &first).await.0, "doing", "stopped in hand");
    // Its round was called off with it, and that turn with it: the worker
    // is gone from the card's gate, where only the next is let go.
    rig.event("agent.turn.finished", move |event| event.data["turn"] == turn.as_str()).await;

    rig.event("instance.finished", move |event| event.source.instance.as_deref() == Some(&round)).await;
    pool_is_free(&rig).await;
    assert_eq!(stands(&rig, &second).await.0, "ready");

    // Brought back by the fleet arranged again for a cell of another
    // stage's row, the new stage takes up the card the one before it left
    // in hand and the one that waited, each in its turn: neither is left
    // for ever behind a place nobody can give back.
    crate::fleets::change(&rig, "stages", "review", json!({ "rounds": 3 })).await;
    let again = instance_of(&rig, "std/working@25", "/row/column", "ready").await;
    assert_ne!(again, stage);
    let next = again.clone();
    let grant = rig.event("pool.granted", move |event| event.data["for"] == next).await;
    let taken = grant.data["as"].as_str().unwrap();
    assert!(taken == first || taken == second);
    let other = if taken == first { &second } else { &first };
    assert_eq!(pool(&rig).await.0, [format!("key:{taken}")]);
    let_go(&at, taken).await;
    let_go(&at, other).await;
    moved(&rig, &first, "review", 0).await;
    moved(&rig, &second, "review", 0).await;
    pool_is_free(&rig).await;
}

/// A blueprint that stands, and says what it is told to of a pool when it
/// hears `speaker.say` for it (`me`): asks for a place, or gives one back.
const SPEAKER: &str = r#"
var meta = {
  name: "speaker", takes: [{ name: "me", kind: "text" }], ends: ["on"],
  hears: [{ name: "say", on: "speaker.say", where: { me: "${params.me}" } }],
};
function next(view) {
  if (view.by !== "say") return { end: "on" };
  if ((view.done || []).length === 0) {
    var told = view.heard.data;
    return { do: [{ key: "said", do: "emit", must: true, with: { topic: told.topic, pool: told.pool, as: told.as, about: told.as } }] };
  }
  return { end: "on" };
}
"#;

/// Has the speaker `me` (its instance `id`) say `topic` of the place
/// called `name` in the pool `shop/shared` (instance `pool`), and waits
/// until the pool has done with it.
async fn says(rig: &Rig, pool: &str, speaker: (&str, &str), topic: &str, name: &str) -> Arc<Event> {
    says_in(rig, (pool, "shop/shared"), speaker, topic, name).await
}

/// The same in the pool called `called` (instance `pool`).
async fn says_in(
    rig: &Rig,
    (pool, called): (&str, &str),
    (me, id): (&str, &str),
    topic: &str,
    name: &str,
) -> Arc<Event> {
    let after = rig.mark();
    rig.send("/api/emit/speaker.say", json!({ "me": me, "topic": topic, "pool": called, "as": name })).await;
    let (id, wanted, name) = (id.to_string(), topic.to_string(), name.to_string());
    let said = rig
        .event(topic, move |event| {
            event.seq > after
                && event.topic == wanted
                && event.source.instance.as_deref() == Some(id.as_str())
                && event.data["as"] == name.as_str()
        })
        .await;
    let handler = if topic == "pool.asked" { "asked" } else { "released" };
    pool_heard(rig, pool, handler, &said).await;
    said
}

/// What the pool `id` keeps: who holds a place, and who waits for one.
async fn kept_by(rig: &Rig, id: &str) -> (Value, Value) {
    let state = rig.read(&format!("/api/processes/{id}")).await["instance"]["state"].clone();
    (state["held"].clone(), state["waiting"].clone())
}

#[tokio::test]
async fn a_place_held_by_a_name_is_given_back_or_asked_for_again_only_by_whoever_asked_for_it_and_is_free_once_that_is_gone()
 {
    let rig = Rig::new().await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let pool = json!({
        "blueprint": "std/pool", "project": "shop", "key": "shared",
        "params": { "name": "shop/shared", "limit": 1 }, "wait": true,
    });
    let applied = rig.send("/api/apply", pool).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let pool = applied["instance"].as_str().unwrap().to_string();
    rig.send("/api/blueprints", json!({ "source": SPEAKER, "file": "speaker.js" })).await;
    let mut speakers = Vec::new();
    for me in ["a", "b"] {
        let asked = json!({ "blueprint": "speaker", "project": "shop", "key": me, "params": { "me": me }, "wait": true });
        let applied = rig.send("/api/apply", asked).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
        speakers.push(applied["instance"].as_str().unwrap().to_string());
    }
    let (a, b) = (("a", speakers[0].as_str()), ("b", speakers[1].as_str()));

    // One pool, two who ask it, each by a name of its own: the first is
    // given the one place, and the second waits.
    says(&rig, &pool, a, "pool.asked", "x").await;
    says(&rig, &pool, b, "pool.asked", "y").await;
    assert_eq!(kept_by(&rig, &pool).await, (json!(["key:x"]), json!(["key:y"])));

    // The second says the first's place is given back: it is not its own.
    says(&rig, &pool, b, "pool.released", "x").await;
    assert_eq!(
        kept_by(&rig, &pool).await,
        (json!(["key:x"]), json!(["key:y"])),
        "a place held by a name was given back by another than whoever asked for it"
    );
    // Nor does it ask for that place's next turn.
    says(&rig, &pool, b, "pool.asked", "x").await;
    assert_eq!(kept_by(&rig, &pool).await, (json!(["key:x"]), json!(["key:y"])));

    // Given back by whoever asked for it, the place goes to the second,
    // and the grant says whose it is.
    let (_, owner) = b;
    let given_after = rig.mark();
    says(&rig, &pool, a, "pool.released", "x").await;
    assert_eq!(kept_by(&rig, &pool).await, (json!(["key:y"]), json!([])));
    let granted =
        rig.event("pool.granted", move |event| event.seq > given_after && event.data["as"] == "y").await;
    assert_eq!(granted.data["for"], owner, "{:?}", granted.data);

    // Whoever holds a place by a name is stopped: the place is free.
    rig.send(&format!("/api/processes/{owner}/stop"), json!({})).await;
    let mut said = rig.follow_after(rig.mark(), "instance.state");
    soon("the place held by a name whose asker is gone to be free", async {
        while kept_by(&rig, &pool).await != (json!([]), json!([])) {
            said.next().await.unwrap();
        }
    })
    .await;
}

/// A speaker that stands in the shop, called `me`: its instance.
async fn speaker(rig: &Rig, me: &str) -> String {
    rig.send("/api/blueprints", json!({ "source": SPEAKER, "file": "speaker.js" })).await;
    let asked =
        json!({ "blueprint": "speaker", "project": "shop", "key": me, "params": { "me": me }, "wait": true });
    let applied = rig.send("/api/apply", asked).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    applied["instance"].as_str().unwrap().to_string()
}

/// A card whose place in the stage's pool something applied apart asked
/// for by the card's name first, before the card was ready; then made
/// ready, the stage's own ask is refused and said to it, naming who holds
/// the name. The card, the one that holds its name, and the stage.
async fn asked_for_first(rig: &Rig, at: &Path) -> (String, String, String) {
    let card = card_with_a_gate(rig, at, "Add a cart").await;
    let pool_of = instance_of(rig, "std/pool@11", "/name", "shop/ready").await;
    let apart = speaker(rig, "a").await;
    says_in(rig, (&pool_of, "shop/ready"), ("a", &apart), "pool.asked", &card).await;
    assert_eq!(pool(rig).await.0, vec![format!("key:{card}")]);

    move_card(rig, &card, "ready", None).await;
    let named = card.clone();
    let refused = rig.event("pool.refused", move |event| event.data["as"] == named.as_str()).await;
    let stage = instance_of(rig, "std/working@25", "/row/column", "ready").await;
    assert_eq!(
        (&refused.data["to"], &refused.data["held_by"]),
        (&json!(stage), &json!(apart)),
        "{:?}",
        refused.data
    );
    assert_eq!(stands(rig, &card).await.0, "ready", "a card whose place another holds was set to work");
    (card, apart, stage)
}

/// Once its name is free, the stage that was refused it, and nobody else,
/// is told so, once, and the card is taken up and worked, with nothing
/// else said in between.
async fn taken_up_once_free(rig: &Rig, at: &Path, (card, stage): (&str, &str), after: u64) {
    let freed = rig.event("pool.freed", move |event| event.seq > after).await;
    assert_eq!((&freed.data["to"], &freed.data["as"]), (&json!(stage), &json!(card)), "{:?}", freed.data);
    let taken = moved(rig, card, "doing", after).await;
    let_go(at, card).await;
    moved(rig, card, "review", taken).await;
    pool_is_free(rig).await;
    let query = journal::EventQuery { topics: "pool.freed".into(), after, limit: 100, ..Default::default() };
    assert_eq!(rig.said(query).await.len(), 1, "the stage was told once");
}

#[tokio::test]
async fn a_cards_place_another_asked_for_first_is_said_refused_and_the_stage_asks_again_once_that_one_is_gone()
 {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let (card, apart, stage) = asked_for_first(&rig, &at).await;
    // Whoever holds the name is stopped: the place is free, and the card is
    // taken up with nothing else said to bring it about.
    let after = rig.mark();
    rig.send(&format!("/api/processes/{apart}/stop"), json!({})).await;
    taken_up_once_free(&rig, &at, (&card, &stage), after).await;
}

#[tokio::test]
async fn a_cards_place_another_asked_for_first_and_gives_back_while_it_stands_is_asked_for_again_by_the_stage()
 {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let (card, apart, stage) = asked_for_first(&rig, &at).await;
    // Whoever holds the name gives it back and goes on standing.
    let after = rig.mark();
    let pool_of = instance_of(&rig, "std/pool@11", "/name", "shop/ready").await;
    says_in(&rig, (&pool_of, "shop/ready"), ("a", &apart), "pool.released", &card).await;
    taken_up_once_free(&rig, &at, (&card, &stage), after).await;
}

#[cfg(unix)]
#[tokio::test]
async fn places_a_pool_kept_from_before_it_kept_who_asked_are_not_taken_from_the_stage_by_something_apart_that_asks_first()
 {
    let (mut rig, at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let (first, second) = one_holds_and_one_waits(&rig, &at).await;
    let pool_of = instance_of(&rig, "std/pool@11", "/name", "shop/ready").await;
    let key = rig.read(&format!("/api/processes/{pool_of}")).await["instance"]["key"].clone();

    // The pool is left as the program from before left one: it keeps who holds and who waits, and of nobody
    // that they asked.
    rig.stop().await;
    let edit = "state = json_remove(state, '$.owners', '$.refused')";
    assert_eq!(crate::upgraded::left_as(&rig, key.as_str().unwrap(), edit), 1);
    rig.start().await;

    // Something applied apart asks by both cards' names, and goes on standing. Neither place becomes its own:
    // the first is the stage's to give back, and the second is given to the stage.
    let apart = speaker(&rig, "a").await;
    for card in [&first, &second] {
        says_in(&rig, (&pool_of, "shop/ready"), ("a", &apart), "pool.asked", card).await;
    }
    let state = rig.read(&format!("/api/processes/{pool_of}")).await["instance"]["state"].clone();
    let owners: Vec<&Value> = state["owners"].as_object().into_iter().flat_map(|all| all.values()).collect();
    assert!(!owners.contains(&&json!(apart)), "a place kept from before was taken by another: {state}");

    let after = rig.mark();
    let_go(&at, &first).await;
    moved(&rig, &first, "review", after).await;
    let taken = moved(&rig, &second, "doing", after).await;
    let_go(&at, &second).await;
    moved(&rig, &second, "review", taken).await;
    pool_is_free(&rig).await;
    let standing = rig.read(&format!("/api/processes/{apart}")).await["instance"]["status"].clone();
    assert_eq!(standing, "active", "what asked apart stands still, and holds nothing up");
}

#[cfg(unix)]
#[tokio::test]
async fn an_outside_instance_cannot_release_or_requeue_a_held_or_waiting_name_after_upgrade() {
    let (mut rig, _at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let pool = instance_of(&rig, "std/pool@11", "/name", "shop/ready").await;
    let key = rig.read(&format!("/api/processes/{pool}")).await["instance"]["key"].clone();
    // Use names of no current cards, so the stage cannot ask again during startup.
    rig.stop().await;
    let edit = r#"state = json_set(json_remove(state, '$.owners', '$.refused'),
        '$.held', json('["key:x"]'), '$.waiting', json('["key:y"]'))"#;
    assert_eq!(crate::upgraded::left_as(&rig, key.as_str().unwrap(), edit), 1);
    rig.start().await;
    let apart = speaker(&rig, "a").await;
    let before = (json!(["key:x"]), json!(["key:y"]));
    assert_eq!(kept_by(&rig, &pool).await, before);
    let after = rig.mark();
    for topic in ["pool.released", "pool.asked"] {
        for name in ["x", "y"] {
            says_in(&rig, (&pool, "shop/ready"), ("a", &apart), topic, name).await;
            assert_eq!(kept_by(&rig, &pool).await, before, "{topic} {name}");
        }
    }
    assert!(granted_since(&rig, &pool, after).await.is_empty());
    let state = rig.read(&format!("/api/processes/{pool}")).await["instance"]["state"].clone();
    assert_eq!(state["owners"], json!({}));
}

#[tokio::test]
async fn the_last_refused_asker_leaves_no_list_behind_while_the_name_is_held() {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    let (card, owner, stage) = asked_for_first(&rig, &at).await;
    let pool = instance_of(&rig, "std/pool@11", "/name", "shop/ready").await;
    rig.send(&format!("/api/processes/{stage}/stop"), json!({})).await;
    // A later ask passes through the same serial pool handler queue.
    says_in(&rig, (&pool, "shop/ready"), ("a", &owner), "pool.asked", "other").await;
    let state = rig.read(&format!("/api/processes/{pool}")).await["instance"]["state"].clone();
    assert_eq!(state["held"], json!([format!("key:{card}")]));
    assert_eq!(state["refused"], json!({}));
}
