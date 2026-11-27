//! The review that ships raced against the blueprint it took the place
//! of, through a comparison as anything is raced (`compare start --of
//! std/review --per item`): one way the text (`std/review@11`), the other
//! the behaviour (`std/review@12`), each card given one way, turn about,
//! on stand-ins whose every card's outcome is written beforehand (all
//! approve; two send it back until it is left; nobody decides). The
//! counts of the two ways must be the same, since the outcomes were
//! fixed: that is what let the behaviour take the bare name.

use std::collections::BTreeMap;
use std::time::Instant;

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, rig, says, shop};
use crate::lanes::{move_card, moved};

const REVIEWERS: [&str; 3] = ["shop-reviewer-1", "shop-reviewer-2", "shop-reviewer-3"];

/// What one card came to, under whichever way it was given.
#[derive(Debug, Default)]
struct Card {
    way: String,
    status: Value,
    verdicts: Vec<String>,
    /// How many reviews were begun for it.
    reviews: usize,
    runs: usize,
    steps: usize,
    /// What its reviews said, and what was said under them.
    events: usize,
    took_ms: u128,
}

/// Waits for the project's channel to say `what` of `id`.
async fn told(rig: &Rig, id: &str, what: &'static str) {
    let id = id.to_string();
    rig.event("channel.message", move |event| {
        let body = event.data["body"].as_str().unwrap_or_default();
        body.contains(&id) && body.contains(what)
    })
    .await;
}

/// Two cards, one after another, each made ready and waited for until
/// `settled` says it has come to its end: the first given the first way
/// and the second the other, as a comparison gives them turn about.
async fn pair(
    rig: &Rig,
    title: &str,
    settled: &'static str,
    took: &mut BTreeMap<String, u128>,
) -> [String; 2] {
    let mut ids = Vec::new();
    for nth in 1..=2 {
        let began = Instant::now();
        let id = add(rig, &format!("{title} {nth}"), &[]).await;
        move_card(rig, &id, "ready", None).await;
        match settled {
            "done" => drop(moved(rig, &id, "done", 0).await),
            words => told(rig, &id, words).await,
        }
        took.insert(id.clone(), began.elapsed().as_millis());
        ids.push(id);
    }
    [ids[0].clone(), ids[1].clone()]
}

/// What each card came to, read from what the factory says of it.
async fn cards(rig: &Rig, ids: &[String], took: &BTreeMap<String, u128>) -> BTreeMap<String, Card> {
    let everything = journal::EventQuery { limit: 1_000_000, ..Default::default() };
    let said = rig.said(everything).await;
    let instances = rig.read("/api/instances?limit=5000").await;
    let instances = instances["instances"].as_array().unwrap();
    let mut found = BTreeMap::new();
    for id in ids {
        let key = format!("review-{id}-");
        let reviews: Vec<&Value> = instances
            .iter()
            .filter(|one| one["key"].as_str().unwrap_or_default().starts_with(&key))
            .collect();
        let ids_of: Vec<&str> = reviews.iter().filter_map(|one| one["id"].as_str()).collect();
        let (mut runs, mut steps) = (0, 0);
        for instance in &ids_of {
            let listed = rig.read(&format!("/api/runs?instance={instance}")).await;
            for run in listed["runs"].as_array().unwrap() {
                runs += 1;
                let whole = rig.read(&format!("/api/runs/{}", run["id"].as_str().unwrap())).await;
                steps += whole["steps"].as_array().map_or(0, Vec::len);
            }
        }
        let events = said
            .iter()
            .filter(|event| event.source.instance.as_deref().is_some_and(|one| ids_of.contains(&one)))
            .count();
        let verdicts = said
            .iter()
            .filter(|event| event.data["card"] == json!(id))
            .filter(|event| {
                ["review.passed", "review.failed", "review.undecided"].contains(&event.topic.as_str())
            })
            .map(|event| event.topic.clone())
            .collect();
        // Which way it went, by what its reviews ran.
        let ran: Vec<&str> = reviews.iter().filter_map(|one| one["blueprint"].as_str()).collect();
        let way = match ran.as_slice() {
            [first, ..] if ran.iter().all(|one| one == first) && *first == "std/review@12" => "behaviour",
            [first, ..] if ran.iter().all(|one| one == first) => "text",
            _ => "both",
        }
        .to_string();
        let status = card(rig, id).await["status"].clone();
        let took_ms = took[id];
        let card = Card { way, status, verdicts, reviews: reviews.len(), runs, steps, events, took_ms };
        found.insert(id.clone(), card);
    }
    found
}

#[tokio::test]
async fn the_review_that_ships_comes_to_the_same_as_the_blueprint_it_replaced_raced_card_by_card() {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "reviewers": 3, "rounds": 1 })).await;
    // mw compare start review501 --project shop --of std/review --per item \
    //     --way text=std/review@11 --way behaviour=std/review@12
    let asked = json!({
        "name": "review501", "project": "shop", "of": "std/review", "per": "item", "counts": "cards",
        "ways": [
            { "name": "text", "blueprint": "std/review", "version": "11" },
            { "name": "behaviour", "blueprint": "std/review", "version": "12" },
        ],
    });
    let started = rig.send("/api/comparisons", asked).await;
    assert_eq!(started["ways"].as_array().map(Vec::len), Some(2), "{started}");

    let mut took = BTreeMap::new();
    let approved = pair(&rig, "Add a cart", "done", &mut took).await;
    says(&at, REVIEWERS[0], "The total is wrong.", "send_back");
    says(&at, REVIEWERS[2], "Nothing tests it.", "send_back");
    let sent_back = pair(&rig, "Add a till", "left for a person", &mut took).await;
    for reviewer in REVIEWERS {
        std::fs::write(at.join(format!("says-{reviewer}")), "I am not sure what to make of this.\n").unwrap();
    }
    let undecided = pair(&rig, "Add a shelf", "neither approved it nor sent it back", &mut took).await;

    let all: Vec<String> = [approved, sent_back, undecided].concat();
    let found = cards(&rig, &all, &took).await;
    for (id, one) in &found {
        println!("{id}: {one:?}");
    }
    // Each pair went one card each way, and came to the same, card by card.
    for pair in all.chunks(2) {
        let (text, behaved) = (&found[&pair[0]], &found[&pair[1]]);
        assert_eq!((text.way.as_str(), behaved.way.as_str()), ("text", "behaviour"), "{found:?}");
        assert_eq!(
            (&text.status, &text.verdicts, text.reviews),
            (&behaved.status, &behaved.verdicts, behaved.reviews),
            "{found:?}"
        );
        // And with no more said or done under it.
        assert!(
            behaved.events <= text.events && behaved.runs <= text.runs && behaved.steps <= text.steps,
            "{found:?}"
        );
    }
    let took = |way: &str| found.values().filter(|one| one.way == way).map(|one| one.took_ms).sum::<u128>();
    println!(
        "from ready to settled, every card: the text {} ms, the behaviour {} ms",
        took("text"),
        took("behaviour")
    );
    let statuses: Vec<&Value> = found.values().map(|one| &one.status).collect();
    assert_eq!(statuses.iter().filter(|status| ***status == json!("done")).count(), 2, "{found:?}");

    // What the comparison counted of each way is the same, column by column:
    // what came of each card, what its reviewers chose, what was accepted.
    // (What a merge changed again of an earlier card is counted under that
    // card's way, so it goes by the order the cards were worked in.)
    let laid = rig.read("/api/comparisons/review501").await["beside"].clone();
    let rows = laid["rows"].as_array().unwrap();
    let counted: Vec<(&str, &str, Vec<u64>)> = rows
        .iter()
        .filter(|row| ["came", "chose", "accepted"].contains(&row["kind"].as_str().unwrap_or_default()))
        .filter(|row| !row["what"].as_str().unwrap_or_default().starts_with("after "))
        .map(|row| {
            let by = row["by"].as_array().unwrap().iter().map(|cell| cell["count"].as_u64().unwrap_or(0));
            (row["kind"].as_str().unwrap(), row["what"].as_str().unwrap(), by.collect())
        })
        .collect();
    println!("counted side by side: {counted:?}");
    assert!(!counted.is_empty(), "{laid}");
    for (kind, what, by) in &counted {
        assert!(by.len() == 2 && by[0] == by[1], "`{kind} {what}` came to {by:?} the two ways: {laid}");
    }
    let given: Vec<u64> =
        laid["columns"].as_array().unwrap().iter().map(|one| one["given"].as_u64().unwrap()).collect();
    assert_eq!(given, [3, 3], "{laid}");
}
