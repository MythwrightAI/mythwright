//! `std/proposal` 7 raced against 6 (card 629): 7 takes a move into its
//! column said late, as the daemon came back, for the card coming and not
//! for a sending back.
//!
//! The same work is played twice, each in a factory of its own with a
//! comparison of `std/proposal` whose one way is the version raced: 6 as it
//! last shipped (`raced/proposal6.js`, loaded as the factory's own), and 7
//! as it ships. A card asked about, answered, planned and moved on; a card
//! planned, sent back with what was wrong and planned again; and a card put
//! back and another added where cards are planned with nobody told as the
//! daemon went, planned when it is back. Counted and never scored: each
//! way's runs, steps and events of its proposals, what each said, what the
//! architect was asked, and what each card came to and its history. They
//! are to come out the same but for the late cards, which 6 now and then
//! plans twice where the stage's look began their proposal before their
//! coming was said (`PROJECT_JOURNALS=one`).

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, add_row, rig, says, shop};
use crate::lanes::move_card;

const ARCHITECT: &str = "shop-architect-1";

/// What one way came to.
struct Came {
    /// Which versions its proposals ran.
    ran: std::collections::BTreeSet<String>,
    runs: usize,
    steps: usize,
    events: usize,
    /// What its proposals said, but the runner's own, in order.
    said: Vec<(String, Value)>,
    /// How many of each topic, the runner's own too.
    topics: std::collections::BTreeMap<String, usize>,
    /// What the architect was asked, by the conversation it was asked in.
    asked: Vec<String>,
    /// Each card: its status, its plan and the lines of its history.
    cards: Vec<Value>,
}

impl Came {
    fn figures(&self) -> String {
        format!(
            "{} runs, {} steps, {} events, {} said, {} turns of the architect",
            self.runs,
            self.steps,
            self.events,
            self.said.len(),
            self.asked.len()
        )
    }
}

/// What is said of an event that the same work says the same way in two factories: its data, without
/// what one factory makes up for itself (ids of instances, runs, turns and accounts, times).
fn plain(data: &Value) -> Value {
    match data {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(key, _)| {
                    !["turn", "instance", "run", "at", "ts", "revision", "seq"].contains(&key.as_str())
                })
                .map(|(key, value)| (key.clone(), plain(value)))
                .collect(),
        ),
        Value::Array(all) => Value::Array(all.iter().map(plain).collect()),
        // The owner, by the id each factory made up for them.
        Value::String(said) if said.starts_with("user:acct_") => json!("user:the owner"),
        other => other.clone(),
    }
}

async fn comment(rig: &Rig, id: &str, words: &str) {
    let body = json!({ "body": words });
    let (status, answer) =
        rig.call(Method::POST, &format!("/api/records/{id}/comments"), Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

/// Waits for `card` to be planned once more than `before` said it was.
async fn planned(rig: &Rig, card: &str, after: u64) {
    let card = card.to_string();
    rig.event("card.planned", move |event| event.seq > after && event.data["card"] == card.as_str()).await;
}

/// Waits until nothing has been said for a moment and no run or agent turn is under way, as the rows say.
async fn rested(rig: &Rig) {
    let mut follow = rig.follow("**");
    crate::soon("the factory to come to rest", async {
        loop {
            if tokio::time::timeout(std::time::Duration::from_millis(400), follow.next()).await.is_ok() {
                continue;
            }
            let (runs, turns, _) = crate::observed::at_work(rig).await;
            if runs == 0 && turns == 0 {
                return;
            }
        }
    })
    .await;
}

async fn played(way: &str) -> Came {
    let (mut rig, at) = rig().await;
    shop(&rig, json!({})).await;
    let architect =
        json!({ "title": "architect", "role": "architect", "adapter": "critic", "permission": "read" });
    add_row(&rig, "agents", architect).await;
    let plan = json!({ "title": "plan", "column": "draft", "does": "plan", "role": "architect", "pass": "" });
    add_row(&rig, "stages", plan).await;
    // The way raced: 6 as it last shipped, loaded as the factory's own; 7 as it ships.
    let version = match way {
        "6" => {
            // Its text as it shipped at 6, which names no version here: 6 is found as what ships now, and the text
            // loaded is known by its hash.
            let source = include_str!("raced/proposal6.js").replacen("  version: 6,\n", "", 1);
            let loaded = rig.send("/api/blueprints", json!({ "source": source })).await;
            loaded["version"].as_str().unwrap_or_else(|| panic!("{loaded}")).to_string()
        }
        _ => way.to_string(),
    };
    let one = json!({ "name": format!("v{way}"), "blueprint": "std/proposal", "version": version });
    let asked =
        json!({ "name": "proposals", "project": "shop", "of": "std/proposal", "per": "item", "ways": [one] });
    assert_eq!(rig.send("/api/comparisons", asked).await["of"], "std/proposal");

    // First, on a board at rest, as `planned.rs` plays it: put back and added where cards are planned with
    // nobody told as the daemon went.
    says(&at, ARCHITECT, "First the shelf, then its labels.", "propose");
    let new = json!({ "title": "Add a shelf", "status": "done" });
    let put_back = rig.send("/api/board/shop/items", new).await["id"].as_str().unwrap().to_string();
    crate::late::moved_and_not_said(&rig, &put_back, "draft").await;
    let added = crate::late::added_and_not_said(&rig, &put_back, "Add a door", "draft").await;
    // Stopped at rest, so that no run is cut off by the stop and taken up after, as either version's might be.
    rested(&rig).await;
    rig.restart().await;
    for id in [&put_back, &added] {
        planned(&rig, id, 0).await;
    }
    // At rest: each late card's proposal has had every round it is to have.
    rested(&rig).await;

    // Then asked about, answered, planned, and moved on, which ends its proposal.
    says(&at, ARCHITECT, "Which shop is the cart for?", "ask");
    let mark = rig.mark();
    let cart = add(&rig, "Add a cart", &[]).await;
    let id = cart.clone();
    rig.event("card.asked", move |event| event.seq > mark && event.data["card"] == id.as_str()).await;
    // Answered once the question is on the card, as a person who read it would.
    let id = cart.clone();
    rig.event("record.commented", move |event| {
        event.seq > mark
            && event.data["id"] == id.as_str()
            && event.data["body"].as_str().is_some_and(|body| body.contains("Which shop"))
    })
    .await;
    says(&at, ARCHITECT, "First the cart's model, then its page.", "propose");
    let mark = rig.mark();
    comment(&rig, &cart, "The one on the high street.").await;
    planned(&rig, &cart, mark).await;
    move_card(&rig, &cart, "done", None).await;

    // Planned, taken on, sent back with what was wrong, and planned again.
    says(&at, ARCHITECT, "One piece: the till.", "propose");
    let mark = rig.mark();
    let till = add(&rig, "Add a till", &[]).await;
    planned(&rig, &till, mark).await;
    says(&at, ARCHITECT, "Two pieces: the drawer, then the screen.", "propose");
    let mark = rig.mark();
    move_card(&rig, &till, "done", None).await;
    // Sent back once it has reached done, as a person would: what the board says of that is said first.
    let id = till.clone();
    rig.event("card.finished", move |event| event.seq > mark && event.data["card"] == id.as_str()).await;
    // And once its proposal has heard it go and ended (card 1492). Sent back before that, the proposal planning
    // begins for it coming back is the one still open under its key, which the move to done it has yet to hear then
    // stops: the card is never planned again.
    let key = format!("proposal-{till}");
    rig.event("instance.finished", move |event| event.seq > mark && event.data["key"] == key.as_str()).await;
    let mark = rig.mark();
    move_card(&rig, &till, "draft", Some("Too big for one piece.")).await;
    planned(&rig, &till, mark).await;

    rested(&rig).await;

    // Its proposals, and what each started (its rounds and what they started), each in the order it was made.
    let instances = rig.read("/api/processes?project=shop&limit=5000").await;
    let all = instances["instances"].as_array().unwrap();
    let proposals: Vec<&Value> = all
        .iter()
        .filter(|one| kernel::worded::bare(one["blueprint"].as_str().unwrap_or_default()) == "std/proposal")
        .collect();
    let ran: std::collections::BTreeSet<String> =
        proposals.iter().filter_map(|one| one["blueprint"].as_str().map(str::to_string)).collect();
    let mut ours: Vec<String> =
        proposals.iter().filter_map(|one| one["id"].as_str().map(str::to_string)).collect();
    loop {
        let more: Vec<String> = all
            .iter()
            .filter(|one| one["parent"].as_str().is_some_and(|parent| ours.iter().any(|id| id == parent)))
            .filter_map(|one| one["id"].as_str().map(str::to_string))
            .filter(|id| !ours.contains(id))
            .collect();
        if more.is_empty() {
            break;
        }
        ours.extend(more);
    }
    let (mut runs, mut steps) = (0, 0);
    for instance in &ours {
        let listed = rig.read(&format!("/api/runs?instance={instance}&limit=1000")).await;
        for run in listed["runs"].as_array().unwrap() {
            runs += 1;
            let whole = rig.read(&format!("/api/runs/{}", run["id"].as_str().unwrap())).await;
            steps += whole["steps"].as_array().map_or(0, Vec::len);
        }
    }
    let everything = journal::EventQuery { limit: 1_000_000, ..Default::default() };
    let theirs: Vec<kernel::Event> = rig
        .said(everything)
        .await
        .into_iter()
        .filter(|event| event.source.instance.as_deref().is_some_and(|one| ours.iter().any(|id| id == one)))
        .collect();
    let mut topics = std::collections::BTreeMap::new();
    for event in &theirs {
        *topics.entry(event.topic.clone()).or_insert(0) += 1;
    }
    let runner = ["instance.", "run.", "step.", "behaviour."];
    // By card, each card's in the order it was said: two late cards are planned at once, in either order.
    let mut said: Vec<(String, Value)> = theirs
        .iter()
        .filter(|event| !runner.iter().any(|word| event.topic.starts_with(word)))
        .map(|event| (event.topic.clone(), plain(&event.data)))
        .collect();
    let card = |data: &Value| data["card"].as_str().or(data["id"].as_str()).unwrap_or_default().to_string();
    said.sort_by_key(|(_, data)| card(data));
    let board = rig.read("/api/board/shop").await;
    let mut cards = Vec::new();
    for one in board["items"].as_array().unwrap() {
        let id = one["id"].as_str().unwrap();
        let history = rig.read(&format!("/api/records/{id}/history")).await;
        // Every line, as often as it was said: a late card's coming and its plan are said in either order, as the
        // stage's look and the late saying come, whichever version plans it.
        let mut lines: Vec<String> = history["history"]
            .as_array()
            .unwrap()
            .iter()
            .map(|line| line["said"].as_str().unwrap_or_default().to_string())
            .collect();
        lines.sort();
        let plan = rig.read(&format!("/api/records/{id}")).await["data"]["plan"].clone();
        cards.push(json!({ "id": id, "status": one["status"], "plan": plan, "history": lines }));
    }
    let turns = rig.read(&format!("/api/agents/{ARCHITECT}/turns")).await;
    let mut asked: Vec<String> = turns["turns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|turn| turn["thread"].as_str().unwrap_or_default().to_string())
        .collect();
    // By card, as what was said is.
    asked.sort();
    Came { ran, runs, steps, events: theirs.len(), said, topics, asked, cards }
}

#[tokio::test]
async fn proposal_7_comes_to_what_6_did_on_the_same_work_but_for_a_late_card_planned_once() {
    let six = played("6").await;
    let seven = played("7").await;
    eprintln!("raced std/proposal: 6 {} / 7 {}", six.figures(), seven.figures());
    assert!(
        six.ran.iter().all(|one| one.starts_with("std/proposal@") && one != "std/proposal@7"),
        "{:?}",
        six.ran
    );
    assert_eq!(seven.ran.iter().collect::<Vec<_>>(), ["std/proposal@7"], "{:?}", seven.ran);
    eprintln!("raced std/proposal: 6 asked {:?}", six.asked);
    eprintln!("raced std/proposal: 7 asked {:?}", seven.asked);
    // 7 plans each card as often as it was meant to be: each late card once, the cart and the till twice.
    let threads =
        |came: &Came, card: &str| came.asked.iter().filter(|one| *one == &format!("plan:{card}")).count();
    let wanted = [("shop-1", 1), ("shop-2", 1), ("shop-3", 2), ("shop-4", 2)];
    for (card, times) in wanted {
        assert_eq!(threads(&seven, card), times, "7 asked about {card}: {:?}", seven.asked);
    }
    // 6 the same, where it did not plan a late card twice; and nothing else differs.
    let doubled = wanted.iter().any(|(card, times)| threads(&six, card) > *times);
    eprintln!("raced std/proposal: 6 planned a late card twice: {doubled}");
    if !doubled {
        assert_eq!(six.asked, seven.asked, "what the architect was asked");
        assert_eq!(six.said, seven.said, "what the proposals said, in order");
        assert_eq!(six.cards, seven.cards, "what each card came to, and its history");
        // What the behaviour says, by topic. The runner's own (`instance.`, `run.`, `step.`) are counted and said
        // above, and not held the same: on two processors with four plays at once, a run begun as its proposal was
        // stopped is now and then cut off (`step.cancelled`, one run and one step more), whichever version it is of.
        let own = |came: &Came| {
            let mut topics = came.topics.clone();
            topics.retain(|topic, _| {
                !["instance.", "run.", "step."].iter().any(|word| topic.starts_with(word))
            });
            topics
        };
        assert_eq!(
            own(&six),
            own(&seven),
            "what each said, by topic\n6 {:?}\n7 {:?}",
            six.topics,
            seven.topics
        );
    } else {
        for (card, times) in &wanted[2..] {
            assert_eq!(threads(&six, card), *times, "6 asked about {card} as 7 did: {:?}", six.asked);
        }
        let early = |came: &Came| {
            came.cards
                .iter()
                .filter(|card| card["id"] == "shop-3" || card["id"] == "shop-4")
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(early(&six), early(&seven), "the cards no late move touched come to the same");
    }
}
