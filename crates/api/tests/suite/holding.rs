//! Who has a card just now (`GET /api/board/{project}/holding`): the
//! agent whose turn on it is not over, while its worker works it and its
//! reviewer looks at it; the command its stage runs for it, which is no
//! agent's; and nobody once it is done. A daemon started again while the
//! worker has the card says the same. And who has said something on each
//! card (`GET /api/collections/{project}/board/talked`), which its face
//! shows. Played with stand-ins, each held where the test says.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, add_row, shop};
use crate::lanes::{move_card, moved};

/// A node whose worker waits at `hold-work` and whose reviewers wait at
/// `hold-look`, each then doing its part, the reviewer approving.
async fn rig() -> (Rig, PathBuf) {
    let mut at = None;
    let rig = Rig::with("api-holding", |config, dir| {
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let name = format!("%{}%", brand::env_var("SLOT"));
        let (work, look) = (file("hold-work"), file("hold-look"));
        let writes =
            ["swallow", "held", &work, &name, "append", "CHANGES.md", "changed", "say", "I changed it."];
        let looks = [
            "swallow",
            "held",
            &look,
            &name,
            "say",
            "It does what the card asks.",
            "say",
            "DECISION: approve",
        ];
        config.adapters.push(("writer".into(), crate::standin::argv(&writes)));
        config.adapters.push(("critic".into(), crate::standin::argv(&looks)));
        at = Some(dir.to_path_buf());
    })
    .await;
    (Rig::owned(rig).await, at.unwrap())
}

fn held(at: &Path, name: &str) -> PathBuf {
    let hold = at.join(format!("hold-{name}"));
    crate::hold(&hold);
    hold
}

/// Who has `card` now: each agent's turn as `(agent, conversation, waiting)`, and each work that is no agent's by what it is.
async fn has(rig: &Rig, card: &str) -> (Vec<(String, String, bool)>, Vec<String>) {
    let holding = rig.read("/api/board/shop/holding").await;
    let turns = holding["turns"].as_array().unwrap().iter().filter(|turn| turn["card"] == card);
    let turns = turns
        .map(|turn| {
            (
                turn["slot"].as_str().unwrap().to_string(),
                turn["thread"].as_str().unwrap().to_string(),
                turn["waiting"].as_bool().unwrap(),
            )
        })
        .collect();
    let work = holding["work"].as_array().unwrap().iter();
    let work = work
        .filter(|one| one["cards"].as_array().unwrap().iter().any(|named| named == card))
        .map(|one| one["what"].as_str().unwrap().to_string())
        .collect();
    (turns, work)
}

/// Waits for an agent's turn on `card` to begin after `after`, by its conversation's word.
async fn begun(rig: &Rig, card: &str, word: &str, after: u64) -> u64 {
    let thread = format!("{word}:{card}");
    rig.event("agent.turn.started", move |event| {
        event.seq > after && event.data["thread"].as_str().is_some_and(|said| said.starts_with(&thread))
    })
    .await
    .seq
}

#[tokio::test]
async fn a_card_says_who_has_it_at_each_step_of_the_fleet_and_nobody_once_it_is_done() {
    let (mut rig, at) = rig().await;
    let (work, look) = (held(&at, "work"), held(&at, "look"));
    let check = held(&at, "check");
    shop(&rig, json!({})).await;
    // A command the review's stage runs for the card before anybody looks at it, which waits to be let go.
    let command = crate::standin::line(&["held", &check.to_string_lossy(), "check"]);
    add_row(
        &rig,
        "segments",
        json!({ "title": "Tests", "stage": "review", "order": 5, "does": "std/run", "command": command }),
    )
    .await;
    let card = add(&rig, "Add a cart", &[]).await;
    assert_eq!(has(&rig, &card).await, (vec![], vec![]), "a card nobody has taken is nobody's");

    move_card(&rig, &card, "ready", None).await;
    let started = begun(&rig, &card, "lane", 0).await;
    let worked = (vec![("shop-worker-1".to_string(), format!("lane:{card}"), false)], vec![]);
    assert_eq!(has(&rig, &card).await, worked);
    // What waited in the worker's queue said which card it was about as it was queued.
    let queued =
        rig.said(journal::EventQuery { topics: "agent.turn.queued".into(), ..Default::default() }).await;
    let theirs: Vec<&Value> = queued
        .iter()
        .filter(|event| event.data["slot"] == "shop-worker-1")
        .map(|event| &event.data["thread"])
        .collect();
    assert_eq!(theirs, [&json!(format!("lane:{card}"))]);

    // Started again while the worker has it, the daemon says the same: the turn it takes up.
    rig.restart().await;
    assert_eq!(has(&rig, &card).await, worked, "a daemon started again says who it found with the card");

    // Handed on, its worker has it no more, and the command its stage runs for it is said.
    let mark = rig.mark();
    crate::let_go("the worker to be waiting", &work).await;
    moved(&rig, &card, "review", started).await;
    rig.event("instance.started", move |event| {
        event.seq > mark && event.data["blueprint"].as_str().is_some_and(|name| name.starts_with("std/run"))
    })
    .await;
    assert_eq!(has(&rig, &card).await, (vec![], vec!["command".to_string()]));

    // Passed, its reviewer looks at it.
    let mark = rig.mark();
    crate::let_go("the command to be waiting", &check).await;
    begun(&rig, &card, "review", mark).await;
    let (turns, work) = has(&rig, &card).await;
    assert_eq!(work, Vec::<String>::new(), "its command is over");
    assert_eq!(turns, [("shop-reviewer-1".to_string(), format!("review:{card}:1"), false)]);

    // Approved and merged, it is nobody's.
    crate::let_go("the reviewer to be waiting", &look).await;
    moved(&rig, &card, "done", mark).await;
    loop {
        let mark = rig.mark();
        if has(&rig, &card).await == (vec![], vec![]) {
            break;
        }
        rig.event("instance.finished", move |event| event.seq > mark).await;
    }
}

#[tokio::test]
async fn who_said_something_on_each_card_is_said_once_each_in_the_order_they_first_did() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    let (talked, quiet) = (add(&rig, "Add a cart", &[]).await, add(&rig, "Add a till", &[]).await);
    for words in ["Is this the cart for the shop?", "It is."] {
        rig.send(&format!("/api/records/{talked}/comments"), json!({ "body": words })).await;
    }
    // The line of what was said is written just after it is said: it is waited for.
    let answer = loop {
        let mark = rig.mark();
        let answer = rig.read("/api/collections/shop/board/talked").await;
        if !answer["talked"][&talked].is_null() {
            break answer;
        }
        rig.event("collection.history", move |event| event.seq > mark).await;
    };
    let me = rig.read("/api/me").await;
    assert_eq!(
        answer["talked"][&talked],
        json!([{ "actor": me["actor"], "who": answer["talked"][&talked][0]["who"] }])
    );
    assert!(answer["talked"][&talked][0]["who"].as_str().is_some_and(|who| !who.is_empty()));
    assert!(answer["talked"][&quiet].is_null(), "a card nothing was said on is not listed: {answer}");
}
