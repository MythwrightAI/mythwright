//! Who is next for a card that waits on somebody, as the rows of the
//! project's `chain` say (`std/chain`): each rung told in turn
//! while the card waits as it did, and nothing more once it is moved.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, shop};
use crate::kept::person;
use crate::lanes::{move_card, moved};
use crate::tells::lines;

/// A node on a clock the test moves, whose fleet's stand-ins work any
/// card and approve it.
async fn ticking() -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with("api-chained", move |config, _| {
        config.clock = Some(Arc::new(moved));
        let writes = [
            "swallow",
            "append",
            "CHANGES.md",
            "changed",
            "say",
            "I changed a file.",
            "say",
            "DECISION: done",
        ];
        config.adapters.push(("writer".into(), crate::standin::argv(&writes)));
        config
            .adapters
            .push(("critic".into(), crate::standin::argv(&["swallow", "say", "DECISION: approve"])));
    })
    .await;
    (Rig::owned(rig).await, clock)
}

/// Adds a rung to the chain, and waits for the chain to have read it.
async fn rung(rig: &Rig, fields: Value) {
    let before = rig.mark();
    rig.send("/api/collections/shop/chain/records", json!({ "fields": fields })).await;
    rig.event("run.finished", move |event| {
        event.seq > before && event.data["blueprint"] == "std/chain@5" && event.data["flow"] == "on.changed"
    })
    .await;
}

/// Waits until what the chain does with what was said at `said`, by its
/// handler `flow`, is over.
async fn heard(rig: &Rig, flow: &'static str, said: u64) {
    rig.event("run.finished", move |event| {
        event.seq > said && event.data["blueprint"] == "std/chain@5" && event.data["flow"] == flow
    })
    .await;
}

/// Waits until the rung's time is being waited out (`std/later` has
/// begun its wait), so that the clock moved after it moves past it.
async fn timing(rig: &Rig, after: u64) {
    rig.event("step.waiting", move |event| event.seq > after && event.data.get("until").is_some()).await;
}

#[tokio::test]
async fn a_card_that_waits_is_told_to_each_rung_of_the_chain_in_turn_while_it_waits_as_it_did() {
    let (rig, clock) = ticking().await;
    let grace = person(&rig, "Grace").await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    rig.event("record.created", |event| event.data["collection"] == "tells").await;

    // 1: the fleet keeps its chain beside its board, with no row: a card
    // that waits is told to whom `tells` names, and nothing is run for
    // it here.
    let tables = rig.read("/api/collections?project=shop").await;
    let table = tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "chain");
    assert_eq!(table.expect("the chain")["beside"], "board", "{tables}");
    let quiet = add(&rig, "Add a shelf", &[]).await;
    move_card(&rig, &quiet, "ready", None).await;
    let its = quiet.clone();
    let waits = rig.event("card.waits", move |event| event.data["card"] == its.as_str()).await;
    crate::tells::heard(&rig, "on.waited", waits.seq).await;
    let chained =
        |event: &kernel::Event| event.topic == "run.started" && event.data["blueprint"] == "std/chain@5";
    let all = journal::EventQuery { topics: "run.started".into(), limit: 10_000, ..Default::default() };
    let ran: Vec<_> = rig.said(all).await.into_iter().filter(|event| chained(event)).collect();
    assert!(ran.iter().all(|event| event.data["flow"] == "main"), "{ran:?}");
    assert_eq!(lines(&rig, &grace.token, "review").await, []);

    // 2: two rungs: Grace first, and after four hours the owner. A card
    // that comes to review is told Grace at once.
    rung(&rig, json!({ "title": "lead", "waits": ["review"], "step": 1, "who": "@grace", "after": "4h" }))
        .await;
    rung(&rig, json!({ "title": "owner", "waits": ["review"], "step": 2, "who": "applier" })).await;
    let id = add(&rig, "Add a lamp", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let its = id.clone();
    let waits = rig.event("card.waits", move |event| event.data["card"] == its.as_str()).await;
    heard(&rig, "on.waited", waits.seq).await;
    timing(&rig, waits.seq).await;
    let sentence = format!(
        "{id} is in review, where nobody in the fleet has the role reviewer: it waits for a person to review it."
    );
    assert_eq!(lines(&rig, &grace.token, "review").await, [(sentence.clone(), 1)]);
    // The owner, told by `tells`, has one line of it.
    let owner =
        || async { lines(&rig, &rig.token, "review").await.into_iter().find(|(says, _)| *says == sentence) };
    assert_eq!(owner().await.map(|(_, count)| count), Some(1));

    // 3: four hours on, it still waits: the owner is told by the second
    // rung, which raises the line they have, and nobody after.
    let before = rig.mark();
    clock.advance(Duration::from_secs(4 * 3600));
    let due = rig.event("later.over", move |event| event.seq > before).await;
    heard(&rig, "on.due", due.seq).await;
    assert_eq!(owner().await.map(|(_, count)| count), Some(2));
    assert_eq!(lines(&rig, &grace.token, "review").await, [(sentence.clone(), 1)]);

    // 4: a card moved on before its time tells no second rung.
    let lamp = add(&rig, "Add a till", &[]).await;
    move_card(&rig, &lamp, "ready", None).await;
    let its = lamp.clone();
    let waits = rig.event("card.waits", move |event| event.data["card"] == its.as_str()).await;
    heard(&rig, "on.waited", waits.seq).await;
    timing(&rig, waits.seq).await;
    let before = rig.mark();
    move_card(&rig, &lamp, "done", None).await;
    moved(&rig, &lamp, "done", before).await;
    let before = rig.mark();
    clock.advance(Duration::from_secs(4 * 3600));
    let due = rig.event("later.over", move |event| event.seq > before).await;
    heard(&rig, "on.due", due.seq).await;
    let of_till = format!("{lamp} is in review");
    let told = lines(&rig, &rig.token, "review").await;
    let till =
        told.iter().find(|(says, _)| says.starts_with(&of_till)).expect("the owner was told by `tells`");
    assert_eq!(till.1, 1, "{told:?}");

    // 5: a column no stage works waits on somebody only where a rung
    // names it.
    rung(&rig, json!({ "title": "parked", "waits": ["idle"], "column": "draft", "who": "@grace" })).await;
    let before = rig.mark();
    move_card(&rig, &quiet, "draft", None).await;
    let moved_at = moved(&rig, &quiet, "draft", before).await;
    heard(&rig, "on.moved", moved_at).await;
    let idle = lines(&rig, &grace.token, "idle").await;
    assert_eq!(
        idle,
        [(format!("{quiet} is in draft, where nobody works its cards: it waits for a person."), 1)]
    );
}

/// A node whose fleet has an agent of the role `lead` beside its worker
/// and nobody to review: `looker` says the card goes back, `critic`
/// approves what it is shown.
async fn led(lead: &str) -> Rig {
    let writes =
        ["swallow", "append", "CHANGES.md", "changed", "say", "I changed a file.", "say", "DECISION: done"];
    led_by(&writes, lead).await
}

/// The same, whose worker's stand-in does `writes`.
async fn led_by(writes: &[&str], lead: &str) -> Rig {
    let rig = Rig::with("api-chained-led", |config, _| {
        let looks = ["swallow", "say", "It cannot be checked here without leave.", "say", "DECISION: back"];
        config.adapters.push(("writer".into(), crate::standin::argv(writes)));
        config.adapters.push(("looker".into(), crate::standin::argv(&looks)));
        config
            .adapters
            .push(("critic".into(), crate::standin::argv(&["swallow", "say", "DECISION: approve"])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "writer" },
        { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": "critic", "permission": "read" },
        { "title": "lead", "role": "lead", "count": 1, "adapter": lead, "permission": "read" },
    ]);
    shop(&rig, json!({ "agents": agents })).await;
    rig.event("record.created", |event| event.data["collection"] == "tells").await;
    rig
}

#[tokio::test]
async fn an_agent_a_rung_names_looks_at_a_card_that_waits_and_sends_it_back_as_its_own_decision() {
    let rig = led("looker").await;
    rung(&rig, json!({ "title": "lead", "waits": ["review"], "who": "role:lead", "does": "look" })).await;
    let id = add(&rig, "Add a lamp", &[]).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "review", before).await;

    // It looks, and sends the card back to be worked with what it said,
    // as its own decision: the move says so, and the card's history.
    let its = id.clone();
    let back = rig
        .event("board.item.moved", move |event| {
            event.data["id"] == its.as_str() && event.data["from"] == "review" && event.data["to"] == "ready"
        })
        .await;
    assert_eq!(
        (&back.data["decided"], &back.data["note"]),
        (&json!("agent:shop-lead-1"), &json!("It cannot be checked here without leave.")),
        "{back:?}"
    );
    // The card's history says the agent moved it, and the behaviour
    // through which it did as detail: the bot said nothing of its own.
    let said = "shop-lead-1 moved it from review to ready, saying: It cannot be checked here without leave.";
    crate::lanes::history(&rig, &id, said).await;
    let history = rig.read(&format!("/api/records/{id}/history")).await;
    let line = history["history"].as_array().unwrap().iter().find(|one| one["said"] == said).unwrap();
    assert_eq!(
        (&line["who"], &line["data"]["through"]),
        (&json!("shop-lead-1"), &json!("std/chain-wait")),
        "{line}"
    );
    // Worked again and sent back again, it is sent back as often as it may
    // be and left for a person: a loop between agents has a number in it.
    let its = id.clone();
    let left = rig.event("card.left", move |event| event.data["card"] == its.as_str()).await;
    assert_eq!(left.data["rounds"], 2, "{left:?}");
}

/// How often `card` was moved to where it is worked by the agent the chain asked, and how often that agent was asked.
async fn chain_backs(rig: &Rig, card: &str) -> (usize, usize) {
    let all = |topic: &str| journal::EventQuery { topics: topic.into(), limit: 1_000, ..Default::default() };
    let moves = rig.said(all("board.item.moved")).await;
    let backs = moves.iter().filter(|event| {
        event.data["id"] == card
            && event.data["decided"] == "agent:shop-lead-1"
            && event.data["to"] == "ready"
    });
    let turns = rig.said(all("agent.turn.started")).await;
    let thread = format!("chain:{card}");
    (backs.count(), turns.iter().filter(|event| event.data["thread"] == thread.as_str()).count())
}

/// A card made ready, that the agent of a rung sends back until the board refuses it, and the owner is told of it.
async fn sent_back_until_refused(rig: &Rig, title: &str) -> String {
    let id = add(rig, title, &[]).await;
    let before = rig.mark();
    move_card(rig, &id, "ready", None).await;
    let failed = rig
        .event("run.failed", move |event| event.seq > before && event.data["blueprint"] == "std/chain@5")
        .await;
    let failed = failed.seq;
    // What failed below the chain is the chain's to say: told once that has been heard.
    rig.event("inbox.told", move |event| {
        event.seq > failed && event.data["about"].as_str().unwrap_or_default().starts_with("in_")
    })
    .await;
    id
}

#[tokio::test]
async fn a_rung_whose_agent_sends_a_card_back_past_its_limit_is_refused_told_once_and_the_chain_goes_on_for_others()
 {
    let rig = led("looker").await;
    let waits = json!(["review", "left"]);
    rung(&rig, json!({ "title": "lead", "waits": waits, "who": "role:lead", "does": "look" })).await;
    // What the owner is told of what failed is one line about the chain, which says the latest and how often it was told.
    let told = async |card: &str, times: u64| {
        let failed = lines(&rig, &rig.token, "failed").await;
        let says = format!("{card} was sent back 2 times, which is as often as Review allows");
        assert!(failed.len() == 1 && failed[0].0.contains(&says) && failed[0].1 == times, "{failed:?}");
    };
    let first = sent_back_until_refused(&rig, "Add a lamp").await;
    assert_eq!(chain_backs(&rig, &first).await, (2, 3), "as often as its stage says, and asked once more");
    told(&first, 1).await;
    let second = sent_back_until_refused(&rig, "Add a till").await;
    assert_eq!(chain_backs(&rig, &second).await, (2, 3), "the chain goes on for another card");
    // Told once of each, and nothing began the rung of the first again meanwhile.
    told(&second, 2).await;
    assert_eq!(chain_backs(&rig, &first).await, (2, 3));
    assert_eq!(crate::fleets::card(&rig, &first).await["status"], "review");
}

#[tokio::test]
async fn a_rung_whose_agent_puts_a_blocked_card_back_past_its_limit_is_refused_and_told_once() {
    let rig =
        led_by(&["swallow", "say", "The mill is not here.", "say", "DECISION: blocked"], "looker").await;
    rung(&rig, json!({ "title": "lead", "waits": ["blocked", "left"], "who": "role:lead", "does": "look" }))
        .await;
    let id = sent_back_until_refused(&rig, "Add a mill").await;
    assert_eq!(chain_backs(&rig, &id).await, (2, 3));
    assert_eq!(crate::fleets::given(&rig, "shop-worker-1").await.len(), 3);
    let failed = lines(&rig, &rig.token, "failed").await;
    let says = format!("{id} was put back to be worked 2 times");
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(failed[0].0.contains(&says) && failed[0].1 == 1, "{failed:?}");
}

#[tokio::test]
async fn an_agent_a_rung_names_reviews_a_card_that_waits_as_its_stage_would_and_its_verdict_is_its_own() {
    let rig = led("critic").await;
    rung(&rig, json!({ "title": "lead", "waits": ["review"], "who": "agent:shop-lead-1", "does": "review" }))
        .await;
    let id = add(&rig, "Add a lamp", &[]).await;
    let before = rig.mark();
    move_card(&rig, &id, "ready", None).await;

    // The agent the rung names reviews it alone, the stage merges it as it
    // would for one of its role, and it goes on, approved by that agent.
    let its = id.clone();
    let passed = rig.event("review.passed", move |event| event.data["card"] == its.as_str()).await;
    assert_eq!(passed.data["by"], "shop-lead-1", "{passed:?}");
    moved(&rig, &id, "done", before).await;
    crate::lanes::history(&rig, &id, "shop-lead-1 approved it").await;
    // Merged by the stage, as a review of its own role's would have been.
    let after = passed.seq;
    rig.event("run.finished", move |event| {
        let merged = event.data["blueprint"].as_str().unwrap_or_default().starts_with("std/merge");
        event.seq > after && merged && event.data["status"] == "ok"
    })
    .await;
}

#[tokio::test]
async fn a_rung_that_names_the_agent_that_worked_the_card_is_passed_over_and_the_next_is_told() {
    let rig = led("looker").await;
    // The worker is named first to look at its own card, and then the owner.
    rung(&rig, json!({ "title": "self", "waits": ["review"], "step": 1, "who": "agent:shop-worker-1", "does": "look" }))
        .await;
    rung(&rig, json!({ "title": "owner", "waits": ["review"], "step": 2, "who": "applier" })).await;
    let id = add(&rig, "Add a lamp", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let its = id.clone();
    let waits = rig.event("card.waits", move |event| event.data["card"] == its.as_str()).await;
    heard(&rig, "on.waited", waits.seq).await;

    // Nobody judges its own work: the worker was asked nothing, and the
    // owner, the rung after it, was told (on the line `tells` told them on).
    let all = journal::EventQuery { topics: "agent.turn.started".into(), limit: 1_000, ..Default::default() };
    let looked =
        rig.said(all).await.into_iter().filter(|event| event.data["thread"] == format!("chain:{id}")).count();
    assert_eq!(looked, 0);
    let told = lines(&rig, &rig.token, "review").await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0].1, 2, "told by `tells` and by the rung after the one passed over: {told:?}");
    let card = crate::fleets::card(&rig, &id).await;
    assert_eq!(card["more"]["rung"], json!(["review", card["moved"][3].clone(), "2"]), "{card}");
}

async fn watch_handbacks(rig: &Rig, owner: &str) {
    let applied = rig
        .send(
            "/api/apply",
            json!({
                "blueprint": "std/handbacks", "project": "shop", "wait": true,
                "params": { "project": "shop", "owner": owner, "fallback": "applier", "after": "5m" }
            }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
}

/// The run of `std/handbacks` by `flow` that finished first after `mark`, as `/api/runs` reads it. What the
/// watcher would pass by at once begins no run (`passes_by`), so only what it acts on is waited for here.
async fn handback_heard(rig: &Rig, mark: u64, flow: &'static str) -> Value {
    let ended = rig
        .event("run.finished", move |event| {
            event.seq > mark && event.data["blueprint"] == "std/handbacks@1" && event.data["flow"] == flow
        })
        .await;
    assert_eq!(ended.data["status"], "ok", "{}", ended.data);
    rig.read(&format!("/api/runs/{}", ended.source.run.as_deref().unwrap())).await
}

async fn handbacks(rig: &Rig) -> Vec<Value> {
    let rows = rig.read("/api/collections/shop/handbacks/records").await;
    rows["records"].as_array().unwrap().iter().map(|row| row["data"].clone()).collect()
}

#[tokio::test]
async fn handback_tells_one_owner_or_passes_to_the_fallback_and_keeps_the_wait_across_restarts() {
    for passed in [false, true] {
        let (mut rig, clock) = ticking().await;
        let stages = json!([crate::fleets::params(json!({}))["stages"][0]]);
        shop(&rig, json!({"stages": stages})).await;
        let reader = crate::outsideworkers::joined(&rig, "reader").await;
        let actor = "agent:reader";
        let worker = "agent:shop-worker-1";
        watch_handbacks(&rig, if passed { worker } else { actor }).await;
        let id = add(&rig, "A shelf", &[]).await;
        move_card(&rig, &id, "ready", None).await;
        let its = id.clone();
        let review =
            rig.event("board.item.moved", move |e| e.data["id"] == its && e.data["to"] == "review").await;
        let review_seq = review.seq;
        rig.event("step.waiting", move |e| e.seq > review_seq && e.source.step.as_deref() == Some("waited"))
            .await;
        clock.advance(Duration::from_secs(120));
        rig.restart().await;
        assert!(handbacks(&rig).await.is_empty());
        // Stop inside delivery or row creation, before the run can save the row id.
        let card = id.clone();
        rig.node().app.journal.shut_after(move |event| {
            if passed {
                event.topic == "record.created" && event.data["collection"] == "handbacks"
            } else {
                event.topic == "inbox.told" && event.data["owner"] == actor && event.data["about"] == card
            }
        });
        let mark = rig.mark();
        clock.advance(Duration::from_secs(180));
        rig.shut("as the hand-back is told or recorded").await;
        rig.restart().await;
        handback_heard(&rig, mark, "on.due").await;
        let rows = handbacks(&rig).await;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["card"], id);
        let (told, quiet) = if passed {
            assert_eq!(rows[0]["passed"], json!([worker]));
            (&rig.token, &reader)
        } else {
            assert_eq!(rows[0]["told"], actor);
            (&reader, &rig.token)
        };
        let got = lines(&rig, told, "handback").await;
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].1, 1);
        assert!(lines(&rig, quiet, "handback").await.is_empty());
        rig.restart().await;
        clock.advance(Duration::from_secs(60));
        if passed {
            // A hold for the move before this visit is passed by and begins no run; the one for this visit's
            // move ends it. The two are heard in turn, so the first run after both is of whichever was acted on.
            let moves = review.data["moves"].as_u64().unwrap();
            let mark = rig.mark();
            for coming in [moves - 1, moves] {
                let held = json!({"project":"shop","id":id,"card":id,"status":"review","coming":coming,
                    "waits":["Signed"],"who":["person"],"says":"Waiting for a signature."});
                rig.node()
                    .app
                    .journal
                    .of(Some("shop"))
                    .emit("board.item.held", kernel::Source::default(), held)
                    .await
                    .unwrap();
            }
            let run = handback_heard(&rig, mark, "on.held").await;
            assert_eq!(run["event"]["data"]["coming"], moves, "{run}");
        } else {
            let mark = rig.mark();
            move_card(&rig, &id, "done", None).await;
            handback_heard(&rig, mark, "on.moved").await;
        }
        let rows = handbacks(&rig).await;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["elapsed_ms"], 360000);
        assert_eq!(crate::fleets::given(&rig, "shop-worker-1").await.len(), 1);
        assert_eq!(lines(&rig, if passed { &rig.token } else { &reader }, "handback").await, got);
    }
}

#[tokio::test]
async fn handback_waiting_for_a_person_makes_no_episode() {
    let (rig, clock) = ticking().await;
    shop(&rig, json!({"reviewers": 0})).await;
    watch_handbacks(&rig, "agent:shop-worker-1").await;
    let id = add(&rig, "A shelf", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    let waits = rig.event("card.waits", move |e| e.data["card"] == id).await;
    let waited = waits.seq;
    handback_heard(&rig, waited, "on.person").await;
    // The visit's timer is stopped, so the deadline passing cannot tell anybody. Nothing else is waited for after
    // it: what the watcher passes by begins no run, and a timer that is stopped says nothing.
    rig.event("instance.finished", move |e| {
        e.seq > waited
            && e.data["status"] == "stopped"
            && e.data["key"].as_str().is_some_and(|key| key.starts_with("handback-"))
    })
    .await;
    clock.advance(Duration::from_secs(360));
    assert!(handbacks(&rig).await.is_empty());
    assert!(lines(&rig, &rig.token, "handback").await.is_empty());
}

async fn visit(rig: &Rig, id: &str) {
    let before = rig.mark();
    move_card(rig, id, "ready", Some("Check the totals.")).await;
    let its = id.to_owned();
    let waits = rig.event("card.waits", move |event| event.seq > before && event.data["card"] == its).await;
    heard(rig, "on.waited", waits.seq).await;
    timing(rig, waits.seq).await;
}

async fn elapse(rig: &Rig, clock: &ManualClock, hours: u64) {
    let before = rig.mark();
    clock.advance(Duration::from_secs(hours * 3600));
    let due = rig.event("later.over", move |event| event.seq > before).await;
    heard(rig, "on.due", due.seq).await;
}

#[tokio::test]
async fn a_second_review_visit_has_its_own_four_hours() {
    let (rig, clock) = ticking().await;
    let grace = person(&rig, "Grace").await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    rung(&rig, json!({"title":"lead","waits":["review"],"step":1,"who":"applier","after":"4h"})).await;
    rung(&rig, json!({"title":"next","waits":["review"],"step":2,"who":"@grace"})).await;
    let id = add(&rig, "Check totals", &[]).await;
    visit(&rig, &id).await;
    clock.advance(Duration::from_secs(3600));
    visit(&rig, &id).await;
    elapse(&rig, &clock, 3).await;
    let early = lines(&rig, &grace.token, "review").await;
    elapse(&rig, &clock, 1).await;
    let due = lines(&rig, &grace.token, "review").await;
    assert!(early.is_empty(), "hour four {early:?}, hour five {due:?}");
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].1, 1);
}

#[tokio::test]
async fn a_review_visit_can_wait_before_the_first_rung_acts() {
    let (rig, clock) = ticking().await;
    let grace = person(&rig, "Grace").await;
    shop(&rig, json!({ "reviewers": 0 })).await;
    rung(&rig, json!({"title":"lead","waits":["review"],"who":"@grace","before":"3h"})).await;
    let id = add(&rig, "Check totals", &[]).await;
    visit(&rig, &id).await;
    assert!(lines(&rig, &grace.token, "review").await.is_empty());
    elapse(&rig, &clock, 3).await;
    assert_eq!(lines(&rig, &grace.token, "review").await.len(), 1);
}

/// Leave the running timer and its deadline in place, with the parameters
/// version 3 stored before a timer carried its visit.
async fn legacy_timers(rig: &mut Rig, expected: usize) {
    let db = if rig.node().app.journal.rows_of("shop").is_some() {
        rig.config.data_dir.join("journals/shop.db")
    } else {
        rig.config.data_dir.join("journal.db")
    };
    rig.stop().await;
    {
        let connection = rusqlite::Connection::open(db).unwrap();
        let timers = connection
            .execute(
                "UPDATE instances SET params = json_remove(params, '$.says.visit')
                 WHERE key LIKE 'later-shop-%' AND json_type(params, '$.says.visit') IS NOT NULL",
                [],
            )
            .unwrap();
        assert_eq!(timers, expected);
        connection
            .execute(
                "UPDATE instance_versions SET params = json_remove(params, '$.says.visit')
                 WHERE instance IN (SELECT id FROM instances WHERE key LIKE 'later-shop-%')",
                [],
            )
            .unwrap();
        assert_eq!(
            connection
                .execute(
                    "UPDATE instances SET behaviour = 'std/chain@3', source = 'behaviour:std/chain@3'
                     WHERE behaviour LIKE 'std/chain@%' AND project = 'shop'",
                    [],
                )
                .unwrap(),
            1
        );
        connection
            .execute(
                "UPDATE instance_versions SET source = 'behaviour:std/chain@3'
                 WHERE instance IN (SELECT id FROM instances WHERE behaviour = 'std/chain@3')",
                [],
            )
            .unwrap();
    }
    rig.start().await;
}

#[tokio::test]
async fn legacy_chain_timers_keep_their_original_review_visit_across_an_upgrade() {
    for returned in [false, true] {
        let (mut rig, clock) = ticking().await;
        let grace = person(&rig, "Grace").await;
        shop(&rig, json!({ "reviewers": 0 })).await;
        rung(&rig, json!({"title":"lead","waits":["review"],"step":1,"who":"applier","after":"4h"})).await;
        rung(&rig, json!({"title":"next","waits":["review"],"step":2,"who":"@grace"})).await;
        let id = add(&rig, "Check totals", &[]).await;
        visit(&rig, &id).await;
        clock.advance(Duration::from_secs(3600));
        if returned {
            visit(&rig, &id).await;
        }
        legacy_timers(&mut rig, if returned { 2 } else { 1 }).await;
        for hours in [3, 1].into_iter().take(if returned { 2 } else { 1 }) {
            let before = rig.mark();
            clock.advance(Duration::from_secs(hours * 3600));
            let due = rig.event("later.over", move |e| e.seq > before).await;
            assert!(due.data["says"].get("visit").is_none(), "{}", due.data);
            let over = rig
                .event("run.finished", move |e| {
                    e.seq > due.seq && e.data["blueprint"] == "std/chain@3" && e.data["flow"] == "on.due"
                })
                .await;
            assert_eq!(over.data["status"], "ok", "{}", over.data);
            let told = lines(&rig, &grace.token, "review").await;
            if returned && hours == 3 {
                assert!(told.is_empty(), "previous visit escalated: {told:?}");
            } else {
                assert_eq!(told.len(), 1, "lost escalation after upgrade: {told:?}");
                assert_eq!(told[0].1, 1);
            }
        }
    }
}
