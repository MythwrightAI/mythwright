//! Comparing ways of doing what a fleet does, over HTTP and with stand-in
//! agents: the two questions somebody running a fleet asks first. Which of
//! two agents, each on a model of its own, does a card better; and whether
//! a card is better done in one turn by one of them or in smaller turns by
//! the other. Neither is written in any blueprint: each is said from
//! outside of the round that ships, and the daemon does the rest.
//!
//! What is asserted is what was counted under each way. Which is better is
//! not something the daemon says.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, given, rig, shop};
use crate::lanes::{move_card, moved};

/// Two who work, each a row of its own with a model of its own, and one
/// who reviews.
fn two() -> Value {
    json!([
        { "title": "big", "role": "worker", "count": 1, "adapter": "writer", "model": "big" },
        { "title": "small", "role": "worker", "count": 1, "adapter": "writer", "model": "small" },
        { "title": "reviewer", "role": "reviewer", "count": 1, "adapter": "critic", "permission": "read" },
    ])
}

/// A card added, made ready, worked, reviewed and done: its id.
async fn done(rig: &Rig, title: &str) -> String {
    let id = add(rig, title, &[]).await;
    move_card(rig, &id, "ready", None).await;
    moved(rig, &id, "done", 0).await;
    id
}

/// How often `name` was measured under each way of the comparison, and by whom.
async fn counted(rig: &Rig, comparison: &str, name: &str) -> Vec<(String, String, u64)> {
    let path = format!("/api/metrics?name={name}&by=way,slot&labels=compared:{comparison}");
    let answer = rig.read(&path).await;
    let mut all: Vec<(String, String, u64)> = answer["series"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            let said = |label: &str| one["labels"][label].as_str().unwrap_or_default().to_string();
            (said("way"), said("slot"), one["total"]["count"].as_u64().unwrap())
        })
        .collect();
    all.sort();
    all
}

/// What was counted of what came of the things of a comparison: the way,
/// the count with what it came to, and how many.
async fn came(rig: &Rig, comparison: &str) -> Vec<(String, String, u64)> {
    let shown = rig.read(&format!("/api/comparisons/{comparison}")).await;
    let mut all: Vec<(String, String, u64)> = shown["measured"]
        .as_array()
        .unwrap()
        .iter()
        // How many things each way was given is counted beside these, and read from the columns.
        .filter(|one| one["name"] == "system.comparison.came" && one["labels"]["counted"] != "given")
        .map(|one| {
            let said = |label: &str| one["labels"][label].as_str().unwrap_or_default().to_string();
            assert!(one["total"]["max"].as_f64().unwrap() >= 0.0 && !said("text").is_empty(), "{one}");
            (
                said("way"),
                format!("{} {}", said("counted"), said("came")),
                one["total"]["count"].as_u64().unwrap(),
            )
        })
        .collect();
    all.sort();
    all
}

fn row(way: &str, slot: &str, count: u64) -> (String, String, u64) {
    (way.to_string(), slot.to_string(), count)
}

#[tokio::test]
async fn which_of_two_agents_works_a_card_better_is_compared_by_handing_each_way_one_of_them() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({ "agents": two() })).await;

    // mw compare start models --project shop --of std/lane-round --per item --also std/review \
    //     --way big --with big.agent=shop-big-1 --way small --with small.agent=shop-small-1
    let asked = json!({
        "name": "models", "project": "shop", "of": "std/lane-round", "per": "item", "also": ["std/review"],
        // What comes of each card: the usual counts for a board's cards, asked for by their word.
        "counts": "cards",
        "ways": [
            { "name": "big", "with": { "agent": "shop-big-1" } },
            { "name": "small", "with": { "agent": "shop-small-1" } },
        ],
    });
    let started = rig.send("/api/comparisons", asked).await;
    assert_eq!(started["of"], "std/lane-round", "{started}");
    assert_eq!(started["counts"].as_array().map(Vec::len), Some(11), "{started}");
    assert_eq!(
        started["counts"][0],
        json!({ "name": "moved", "topic": "board.item.moved", "thing": "id", "by": ["from", "to"], "accepts": ["done"] })
    );

    for title in ["Add a cart", "Add a till", "Add a shelf", "Add a door"] {
        done(&rig, title).await;
    }
    // Each card went to one of them, turn about, and nobody chose which.
    assert_eq!((given(&rig, "shop-big-1").await.len(), given(&rig, "shop-small-1").await.len()), (2, 2));
    let shown = rig.read("/api/comparisons/models").await;
    let went: Vec<(&str, u64)> = shown["comparison"]["ways"]
        .as_array()
        .unwrap()
        .iter()
        .map(|way| (way["name"].as_str().unwrap(), way["went"].as_u64().unwrap()))
        .collect();
    assert_eq!(went, [("big", 2), ("small", 2)]);
    // Their turns side by side, and beside each the turns of whoever
    // reviewed what that way made: the review is started as it is written
    // and counted with the card's way.
    assert_eq!(
        counted(&rig, "models", "agent.turn").await,
        [
            row("big", "shop-big-1", 2),
            row("big", "shop-reviewer-1", 2),
            row("small", "shop-reviewer-1", 2),
            row("small", "shop-small-1", 2),
        ]
    );
    // What is shown of it holds every measurement under each way, by its name.
    let names: Vec<&str> =
        shown["measured"].as_array().unwrap().iter().map(|one| one["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"agent.turn") && names.contains(&"step"), "{names:?}");

    // What came of the cards, under the way each went: taken, handed to
    // review, passed and done, two of each a way, and for each how long
    // since the card was given its way. Nothing says which way did better.
    let mut wanted: Vec<(String, String, u64)> = ["big", "small"]
        .iter()
        .flat_map(|way| {
            // And each card once as accepted, having passed and come to done.
            ["accepted ", "moved doing>review", "moved ready>doing", "moved review>done", "verdict passed"]
                .map(|came| (way.to_string(), came.to_string(), 2))
        })
        .collect();
    // And what came after each card's work was merged: every card's work changes the one file, so
    // each later card's merge changes again the files of every card before it, under that card's
    // way. Worked one after another, turn about, big has the first and the third (three and one),
    // small the second and the last (two and none).
    wanted.extend(
        [("big", 4), ("small", 2)].map(|(way, count)| (way.into(), "after changed_again".into(), count)),
    );
    wanted.sort();
    crate::soon("what came of each card to be counted", async {
        while came(&rig, "models").await != wanted {
            tokio::task::yield_now().await;
        }
    })
    .await;

    // The same laid beside each other, as the command line and the client show it: a column for
    // each way with how many cards it was given, and under it what came of them in the order it
    // comes about, then what those who reviewed chose, then what else was measured.
    let laid = rig.read("/api/comparisons/models").await["beside"].clone();
    let columns: Vec<(&str, u64)> = laid["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|column| (column["way"].as_str().unwrap(), column["given"].as_u64().unwrap()))
        .collect();
    assert_eq!(columns, [("big", 2), ("small", 2)], "{laid}");
    let rows: Vec<(&str, &str, Vec<u64>)> = laid["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let by = row["by"].as_array().unwrap().iter().map(|cell| cell["count"].as_u64().unwrap_or(0));
            (row["kind"].as_str().unwrap(), row["what"].as_str().unwrap(), by.collect())
        })
        .collect();
    let came: Vec<&str> = rows.iter().filter(|row| row.0 == "came").map(|row| row.1).collect();
    assert_eq!(came.first(), Some(&"moved ready>doing"), "taken first, as it comes about: {came:?}");
    assert_eq!(came.len(), 5, "{came:?}");
    assert!(rows.contains(&("chose", "agent.turn approve", vec![2, 2])), "{rows:?}");
    assert!(rows.iter().any(|row| row.0 == "took" && row.1 == "step"), "{rows:?}");
    // Every card of each was accepted, of the two it was given.
    assert!(rows.contains(&("accepted", "accepted", vec![2, 2])), "{rows:?}");
    let kinds: Vec<&str> = rows.iter().map(|row| row.0).collect();
    let order = ["came", "chose", "spent", "accepted", "per_accepted", "took"];
    assert!(kinds.is_sorted_by_key(|kind| order.iter().position(|one| one == kind)), "{kinds:?}");
    assert!(laid.to_string().find("better").is_none() && laid.get("winner").is_none(), "nothing is scored");

    // Ended saying which way everything goes from now on: no longer counted.
    let ended = rig.send("/api/comparisons/models/end", json!({ "goes": "small" })).await;
    assert_eq!(ended["goes"], "small", "{ended}");
    done(&rig, "Add a sign").await;
    done(&rig, "Add a bell").await;
    assert_eq!((given(&rig, "shop-big-1").await.len(), given(&rig, "shop-small-1").await.len()), (2, 4));
    assert_eq!(counted(&rig, "models", "agent.turn").await.iter().map(|one| one.2).sum::<u64>(), 8);
}

#[tokio::test]
async fn a_card_left_for_a_person_is_counted_under_its_way_with_the_usual_counts_of_a_boards_cards() {
    let (rig, at) = rig().await;
    shop(&rig, json!({ "agents": two() })).await;
    // Whoever reviews neither approves nor sends back, so the card is left for a person.
    std::fs::write(at.join("says-shop-reviewer-1"), "I am not sure what to make of this.\n").unwrap();
    let asked = json!({
        "name": "left", "project": "shop", "of": "std/lane-round", "per": "item", "also": ["std/review"],
        "counts": "cards",
        "ways": [
            { "name": "big", "with": { "agent": "shop-big-1" } },
            { "name": "small", "with": { "agent": "shop-small-1" } },
        ],
    });
    let started = rig.send("/api/comparisons", asked).await;
    let counts = started["counts"].as_array().unwrap();
    assert!(counts.contains(&json!({ "name": "left", "topic": "card.left", "thing": "card" })), "{started}");
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    rig.event("card.left", move |event| event.data["card"] == id).await;
    // The first card goes to the first way: taken, handed to review, undecided and left there,
    // which is a count of its own beside what the review came to. Nothing of it was accepted.
    let wanted: Vec<(String, String, u64)> =
        ["left left", "moved doing>review", "moved ready>doing", "verdict undecided"]
            .map(|came| ("big".to_string(), came.to_string(), 1))
            .into();
    crate::soon("the card left for a person to be counted", async {
        while came(&rig, "left").await != wanted {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

#[tokio::test]
async fn two_prompts_for_those_who_review_are_compared_with_nothing_else_changed() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({ "agents": two() })).await;
    // Other words for whoever reviews, a file of the project's own, saved by its owner.
    let strict = "Card ${item}: ${title}\n\nBe strict with it. ${where} Choose `approve` or `send_back`.\n";
    let saved = json!({ "path": "@blueprints/prompts/strict.md", "content": strict });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(saved)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");

    // mw compare start prompts --project shop --of std/review --per item \
    //     --way usual --way strict --prompt strict.std/prompts/review-seat.md=prompts/strict.md
    let asked = json!({
        "name": "prompts", "project": "shop", "of": "std/review", "per": "item", "counts": "cards",
        "ways": [
            { "name": "usual" },
            { "name": "strict", "prompts": { "std/prompts/review-seat.md": "prompts/strict.md" } },
        ],
    });
    let started = rig.send("/api/comparisons", asked).await;
    let reads = &started["ways"][1]["prompts"]["std/prompts/review-seat.md"];
    assert_eq!(reads["name"], "prompts/strict.md", "{started}");
    assert!(
        reads["handed"].as_array().unwrap().contains(&json!("where")),
        "what the seat hands its file: {reads}"
    );

    for title in ["Add a cart", "Add a till", "Add a shelf", "Add a door"] {
        done(&rig, title).await;
    }
    // Each card's review went one way: two were asked in the words that ship, two in the project's.
    let asked_how = async || {
        let all = given(&rig, "shop-reviewer-1").await;
        let strict = all.iter().filter(|prompt| prompt.contains("Be strict with it.")).count();
        let usual = all.iter().filter(|prompt| prompt.contains("This card has been worked on")).count();
        (usual, strict)
    };
    assert_eq!(asked_how().await, (2, 2));
    // Shown under each way: which words it was run with, and what came of its cards.
    let shown = rig.read("/api/comparisons/prompts").await;
    let columns = shown["beside"]["columns"].as_array().unwrap();
    assert_eq!((&columns[0]["way"], &columns[0]["reads"]), (&json!("usual"), &json!([])), "{columns:?}");
    let read = &columns[1]["reads"][0];
    assert_eq!(
        (&columns[1]["way"], &read["for"], &read["name"]),
        (&json!("strict"), &json!("std/prompts/review-seat.md"), &json!("prompts/strict.md")),
        "{columns:?}"
    );
    assert_eq!(read["words"].as_str().map(str::len), Some(8), "{read}");
    assert_eq!((&columns[0]["given"], &columns[1]["given"]), (&json!(2), &json!(2)));
    crate::soon("what the reviews came to under each way to be counted", async {
        loop {
            let passed: Vec<u64> = came(&rig, "prompts")
                .await
                .iter()
                .filter(|one| one.1 == "verdict passed")
                .map(|one| one.2)
                .collect();
            if passed == [2, 2] {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;

    // Ended saying the project's words go on: every review is asked in them from now on.
    let ended = rig.send("/api/comparisons/prompts/end", json!({ "goes": "strict" })).await;
    assert_eq!(ended["goes"], "strict", "{ended}");
    done(&rig, "Add a sign").await;
    done(&rig, "Add a bell").await;
    assert_eq!(asked_how().await, (2, 4));
    // What is wrong with what a way is to read is said when it is started.
    let wrong = json!({
        "name": "other", "project": "shop", "of": "std/lane-round",
        "ways": [{ "name": "a", "prompts": { "std/prompts/review-seat.md": "prompts/strict.md" } }],
    });
    let (status, refused) = rig.call(Method::POST, "/api/comparisons", Some(&rig.token), Some(wrong)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("nothing this comparison starts links that file"), "{refused}");
}

#[tokio::test]
async fn a_comparison_is_started_by_whoever_may_apply_and_refused_with_what_is_wrong_with_it() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({})).await;
    let ask = |asked: Value| rig.call(Method::POST, "/api/comparisons", Some(&rig.token), Some(asked));
    let (status, answer) =
        ask(json!({ "name": "x", "project": "shop", "of": "std/nothing", "ways": [{ "name": "a" }] })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{answer}");
    let hands = json!({
        "name": "x", "project": "shop", "of": "std/lane-round",
        "ways": [{ "name": "a", "with": { "volume": 11 } }],
    });
    let (status, answer) = ask(hands).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert!(answer.to_string().contains("hands `volume`, which `std/lane-round` does not take"), "{answer}");
    // What is counted is each count, or the one word for a board's cards; and a count is of an event's own fields.
    let word = json!({ "name": "x", "project": "shop", "of": "std/lane-round", "ways": [{ "name": "a" }], "counts": "everything" });
    let (status, answer) = ask(word).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    assert!(answer.to_string().contains("or `cards` for the usual ones of a board's cards"), "{answer}");
    let no_thing = json!({
        "name": "x", "project": "shop", "of": "std/lane-round", "ways": [{ "name": "a" }],
        "counts": [{ "name": "moved", "topic": "board.item.moved", "thing": "" }],
    });
    let (status, answer) = ask(no_thing).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{answer}");
    // Nobody who is not signed in says how anything is started.
    let asked = json!({ "name": "x", "of": "std/lane-round", "ways": [{ "name": "a" }] });
    let (status, _) = rig.call(Method::POST, "/api/comparisons", None, Some(asked)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(rig.read("/api/comparisons?project=shop").await["comparisons"], json!([]));
}
