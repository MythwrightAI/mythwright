//! Proposals, plans and features as behaviours raced against the texts
//! they stand in for (`std/proposal` 6 and `std/proposal-round` 8, `std/plan`
//! 5, `std/features` 5, `std/feature` 6 and `std/feature-round` 5, against
//! the texts' last versions).
//!
//! The same work is played twice, each time in a factory of its own: once
//! with a comparison of each name whose one way is the text's last version
//! (and `std/features` applied by its version), once with one whose way is
//! what is written. Every event said by what is raced and everything below
//! it (but the runner's own), in order and with its data, what each agent
//! was asked and what each card and feature came to, have to come out the
//! same; and the behaviours with no more runs or steps than the texts.
//! Nothing is scored.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, add_row, given, rig, says, shop_with};
use crate::lanes::move_card;
use crate::toldraced::{Tallied, same, tallied, ways};

const ARCHITECT: &str = "shop-architect-1";

/// The texts of a card's plan and of features, each by the version it last
/// shipped at, and the setting a comparison of it gives each thing one way by.
const TEXTS: [(&str, &str, &str); 5] = [
    ("std/proposal", "5", "item"),
    ("std/proposal-round", "7", "item"),
    ("std/plan", "4", "path"),
    ("std/feature", "5", "id"),
    ("std/feature-round", "4", "id"),
];

const PLAN: &str = "First what a cart holds, then the page that shows one.\n\n```tickets\n[\n  { \"title\": \"The cart's model\", \"body\": \"What a cart holds.\" },\n  { \"title\": \"The cart's page\", \"after\": [1] }\n]\n```";

/// What one way came to.
struct Came {
    raced: Vec<(&'static str, Tallied)>,
    asked: Vec<String>,
    cards: Value,
    feature: Value,
}

/// The instances of the project that run `name`, by its name alone.
async fn running(rig: &Rig, name: &str) -> Vec<String> {
    let instances = rig.read("/api/instances?project=shop&limit=1000").await;
    instances["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| kernel::worded::bare(one["blueprint"].as_str().unwrap_or_default()) == name)
        .filter_map(|one| one["id"].as_str().map(str::to_string))
        .collect()
}

async fn comment(rig: &Rig, id: &str, words: &str) {
    let (status, answer) = rig
        .call(
            Method::POST,
            &format!("/api/records/{id}/comments"),
            Some(&rig.token),
            Some(json!({ "body": words })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

async fn played(way: &str) -> Came {
    let (rig, at) = rig().await;
    // Cards begin in `inbox`, so that the cards a plan adds are not planned
    // again where the stage plans.
    shop_with(&rig, &["inbox", "draft", "ready", "doing", "review", "done"], json!({})).await;
    let architect =
        json!({ "title": "architect", "role": "architect", "adapter": "critic", "permission": "read" });
    add_row(&rig, "agents", architect).await;
    let plan = json!({ "title": "plan", "column": "draft", "does": "plan", "role": "architect", "pass": "" });
    add_row(&rig, "stages", plan).await;
    ways(&rig, way, &TEXTS).await;

    // A card its architect asks about, is answered on, plans, and is then
    // moved on, which ends its proposal.
    says(&at, ARCHITECT, "Which shop is the cart for?", "ask");
    let cart = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &cart, "draft", None).await;
    let id = cart.clone();
    rig.event("card.asked", move |event| event.data["card"] == id.as_str()).await;
    says(&at, ARCHITECT, "First the cart's model, then its page.", "propose");
    comment(&rig, &cart, "The one on the high street.").await;
    let id = cart.clone();
    rig.event("card.planned", move |event| event.data["card"] == id.as_str()).await;
    let proposal = running(&rig, "std/proposal").await;
    let before = rig.mark();
    move_card(&rig, &cart, "ready", None).await;
    let of = proposal[0].clone();
    rig.event("instance.stopped", move |event| {
        event.seq > before && event.source.instance.as_deref() == Some(&of)
    })
    .await;

    // A plan written into the project: its tickets become cards; one that
    // cannot be read adds none, and says why.
    for (path, content) in [
        (
            "docs/plans/shelves.md",
            "Shelves.\n\n```tickets\n[{ \"title\": \"Lay the floor\" }, { \"title\": \"Put the shelves up\", \"after\": [1] }]\n```\n",
        ),
        ("docs/plans/broken.md", "Broken.\n\n```tickets\n[ not a list\n```\n"),
    ] {
        let before = rig.mark();
        let asked = json!({ "path": path, "content": content });
        let (status, answer) =
            rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(asked)).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        rig.event("run.finished", move |event| {
            event.seq > before && event.data["flow"] == "main" && {
                let of = event.data["blueprint"].as_str().unwrap_or_default();
                kernel::worded::bare(of) == "std/plan"
            }
        })
        .await;
    }

    // A feature planned, accepted, and done when its cards are.
    let features = match way {
        "text" => "std/features@4",
        _ => "std/features",
    };
    let asked = json!({ "blueprint": features, "project": "shop", "params": { "project": "shop", "channel": "shop" }, "wait": true });
    assert_eq!(rig.send("/api/apply", asked).await["finished"]["status"], "ok");
    says(&at, ARCHITECT, PLAN, "propose");
    let fields = json!({ "fields": { "title": "A shopping cart", "body": "More than one thing.", "status": "backlog" } });
    let feature =
        rig.send("/api/collections/shop/features/records", fields).await["id"].as_str().unwrap().to_string();
    let id = feature.clone();
    rig.event("feature.planned", move |event| event.data["record"] == id.as_str()).await;
    let (status, answer) = rig
        .call(
            Method::PATCH,
            &format!("/api/records/{feature}"),
            Some(&rig.token),
            Some(json!({ "fields": { "status": "building" } })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let id = feature.clone();
    rig.event("feature.done", move |event| event.data["record"] == id.as_str()).await;

    let mut raced = Vec::new();
    for name in ["std/proposal", "std/plan", "std/features"] {
        // Each instance in the order it was made, its ids being made in order.
        let mut all = running(&rig, name).await;
        all.sort();
        let mut whole =
            Tallied { runs: 0, steps: 0, events: 0, said: Vec::new(), topics: Default::default() };
        for one in &all {
            let one = tallied(&rig, one).await;
            whole.runs += one.runs;
            whole.steps += one.steps;
            whole.events += one.events;
            whole.said.extend(one.said);
            for (topic, count) in one.topics {
                *whole.topics.entry(topic).or_insert(0) += count;
            }
        }
        raced.push((name, whole));
    }
    let board = rig.read("/api/board/shop").await;
    let cards: Vec<Value> = board["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| json!({ "id": one["id"], "title": one["title"], "status": one["status"], "more": one["more"] }))
        .collect();
    let history = rig.read(&format!("/api/records/{feature}/history")).await;
    let lines: Vec<Value> =
        history["history"].as_array().unwrap().iter().map(|one| one["said"].clone()).collect();
    let data = rig.read(&format!("/api/records/{feature}")).await["data"].clone();
    let mut card_lines = Vec::new();
    for one in &cards {
        let id = one["id"].as_str().unwrap();
        let history = rig.read(&format!("/api/records/{id}/history")).await;
        card_lines.push(
            history["history"].as_array().unwrap().iter().map(|one| one["said"].clone()).collect::<Vec<_>>(),
        );
    }
    Came {
        raced,
        asked: given(&rig, ARCHITECT).await,
        cards: json!({ "cards": cards, "histories": card_lines }),
        feature: json!({ "data": data, "history": lines }),
    }
}

#[tokio::test]
async fn proposals_plans_and_features_come_to_the_same_as_behaviours_as_they_did_as_texts_on_the_same_work() {
    let text = played("text").await;
    let behaviour = played("behaviour").await;
    for ((what, text), (_, behaviour)) in text.raced.iter().zip(&behaviour.raced) {
        eprintln!("raced {what}: text {} / behaviour {}", text.figures(), behaviour.figures());
        same(what, text, behaviour);
    }
    assert_eq!(text.asked, behaviour.asked, "what the architect was asked, word for word");
    assert_eq!(text.cards, behaviour.cards, "what each card came to");
    assert_eq!(text.feature, behaviour.feature, "what the feature came to");
}
