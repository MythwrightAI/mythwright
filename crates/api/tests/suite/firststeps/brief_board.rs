//! The board keeps the authority of whoever asked for the brief, even
//! when the owner later applies the team (card 1806).

use super::*;
use crate::fleets::{card, detailed, given};
use crate::lanes::{committer, git, move_card, rig_whose_agent};
use crate::simulation::rested;
use kernel::text::unversioned;
use std::collections::BTreeSet;

// The panel's kept key (KEY_SCOPES). It may
// announce a fleet arrangement, but none of the board's events.
pub(super) const SCOPES: &[&str] = &[
    "projects",
    "projects:stop",
    "projects:start",
    "projects:quiet",
    "channels",
    "board",
    "records",
    "search",
    "inbox",
    "columns",
    "agents:read",
    "agents:write",
    "blueprints:read",
    "fleet:read",
    "emit:fleet.arranged",
    "run:std/project",
    "run:std/agent",
    "run:std/board",
    "run:std/docs",
    "run:std/fleet",
    "run:std/cards",
    "run:std/told",
    "run:std/chain",
    "run:std/arrangement",
    "run:std/role",
    "run:std/agent-reactions",
    "run:std/pool",
    "run:std/working",
    "run:std/reviewing",
    "run:std/table",
];

/// The board's own events, each said by its part.
pub(super) const EVENTS: &[&str] = &[
    "card.finished",
    "cards.measured",
    "after.again",
    "card.freed",
    "after.clear",
    "card.waiting",
    "card.answered",
];

async fn play(owner: bool, play: Play) {
    let rig = if matches!(play, Play::Answered) {
        rig_whose_agent(&[
            "read",
            "where",
            "Without tax.",
            "(",
            "say",
            "DECISION: done",
            ")",
            "say",
            "Include tax?",
            "say",
            "DECISION: ask",
        ])
        .await
    } else {
        rig().await.0
    };
    // Keep the node alive to read its runs even if a prerequisite
    // fails, for example if the question never reaches the card.
    let rig = std::sync::Arc::new(rig);
    let node = rig.clone();
    let result = tokio::spawn(async move { exercise(&node, owner, play).await }).await;
    let refused = report(&rig).await;
    if let Err(failure) = result {
        std::panic::resume_unwind(failure.into_panic());
    }
    assert!(refused.is_empty(), "std/cards was refused {refused:?}");
}

/// The shop begun from its brief by the small key, with the team its owner applied: the key.
pub(super) async fn begun(rig: &Rig) -> String {
    shop(rig, false).await.expect("the small key began it")
}

async fn shop(rig: &Rig, owner: bool) -> Option<String> {
    let mut small = None;
    if owner {
        briefed(rig).await;
    } else {
        // The brief becomes a page, and a small key may not set a
        // factory's pages up: that is done as its owner makes the first.
        rig.send("/api/pages", json!({ "title": "Handbook" })).await;
        let token = key(rig, SCOPES).await;
        let body = json!({"name":"Shop", "brief":"# Shop\n\nA shop that sells shelves."});
        let (status, begun) = step(rig, &token, "project.brief", body).await;
        assert_eq!(status, StatusCode::OK, "{begun}");
        for project in ["shop", "other"] {
            let data = json!({"project":project, "card":format!("{project}-3")});
            let (status, reply) =
                rig.call(Method::POST, "/api/emit/after.clear", Some(&token), Some(data)).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{reply}");
        }
        small = Some(token);
    }
    let project = rig.read("/api/projects/shop").await;
    let dir = std::path::Path::new(project["path"].as_str().unwrap());
    git(dir, &["init", "--quiet", "."]);
    committer(dir);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "--quiet", "--allow-empty", "-m", "first"]);
    let team = r#"kind = "team"
name = "shop"
[[agents]]
title = "worker"
adapter = "writer"
count = 1
role = "worker"
"#;
    done(rig, "team.propose", json!({"project":"shop","team":team})).await;
    done(rig, "team.apply", json!({"project":"shop"})).await;
    // A stage still making its first pass could take a card a second way.
    rested(rig).await;
    small
}

/// Three cards, the third ready and waiting on the first, with nobody at work: the first and the third.
pub(super) async fn waiting(rig: &Rig) -> (String, String) {
    let first = detailed(rig, "Lay the floor").await;
    detailed(rig, "Paint the walls").await;
    let id = cart(rig, &[&first]).await;
    move_card(rig, &id, "ready", None).await;
    // The row is written before card.waiting is attempted. Waiting
    // for that event would never reach the manual change on a refusal.
    rested(rig).await;
    let waiting = card(rig, &id).await;
    assert_eq!(waiting["status"], "ready", "{waiting}");
    assert!(waiting["more"]["waiting"].as_str().is_some_and(|s| s.contains(&first)), "{waiting}");
    assert!(given(rig, "shop-worker-1").await.is_empty());
    (first, id)
}

/// The third card of the shop, which waits on `after`.
async fn cart(rig: &Rig, after: &[&str]) -> String {
    let body = json!({"title":"Add a cart", "body":"Show the total.", "fields":{"after":after}});
    let added = rig.send("/api/board/shop/items", body).await;
    let id = added["id"].as_str().unwrap();
    assert_eq!(id, "shop-3");
    id.to_string()
}

/// Read each part separately so a busy fleet cannot push the first
/// runs out of the window. A failed run may hide later emits.
async fn report(rig: &Rig) -> BTreeSet<String> {
    let mut cards = BTreeSet::new();
    let all = rig.read("/api/processes?project=shop&limit=500").await;
    for name in ["std/project", "std/board", "std/docs", "std/cards"] {
        let mut refused = BTreeSet::new();
        let mut count = 0;
        for part in all["instances"].as_array().unwrap() {
            if unversioned(part["blueprint"].as_str().unwrap()) != name {
                continue;
            }
            let id = part["id"].as_str().unwrap();
            let runs = rig.read(&format!("/api/runs?instance={id}&limit=500")).await;
            for run in runs["runs"].as_array().unwrap() {
                count += 1;
                let error = run["error"].as_str().unwrap_or_default();
                eprintln!(
                    "{name} {} {} {} {} {error}",
                    run["id"], run["flow"], run["event"]["topic"], run["status"]
                );
                if let Some((_, rest)) = error.split_once("may not say `")
                    && let Some((topic, _)) = rest.split_once('`')
                {
                    refused.insert(topic.to_owned());
                }
            }
        }
        eprintln!("{name} ({count} runs) refused {refused:?}");
        if name == "std/cards" {
            assert!(count > 0, "no runs of std/cards found");
            assert!(
                refused.iter().all(|topic| EVENTS.contains(&topic.as_str())),
                "outside the seven: {refused:?}"
            );
            cards = refused;
        }
    }
    cards
}

enum Play {
    Finished,
    Cleared,
    Answered,
    Alone,
}

async fn exercise(rig: &Rig, owner: bool, play: Play) {
    shop(rig, owner).await;
    let (first, id) = if matches!(play, Play::Finished | Play::Cleared) {
        waiting(rig).await
    } else {
        let first = detailed(rig, "Lay the floor").await;
        detailed(rig, "Paint the walls").await;
        (first, cart(rig, &[]).await)
    };
    let id = id.as_str();
    if matches!(play, Play::Answered) {
        move_card(rig, id, "ready", None).await;
        rig.event("board.item.updated", |e| e.data["id"] == id && e.data["changed"] == json!(["question"]))
            .await;
        assert_eq!(card(rig, id).await["more"]["question"], "Include tax?");
    }

    let mut events = rig.follow_after(rig.mark(), "run.failed,agent.turn.finished");
    match play {
        Play::Finished => move_card(rig, &first, "done", None).await,
        Play::Cleared => {
            let fields = json!({"fields":{"after":[]}});
            let (status, reply) = rig
                .call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(fields))
                .await;
            assert_eq!(status, StatusCode::OK, "{reply}");
        }
        Play::Answered => {
            rig.send(&format!("/api/records/{id}/comments"), json!({"body":"Without tax."})).await;
        }
        Play::Alone => move_card(rig, id, "ready", None).await,
    }
    let outcome = tokio::time::timeout(crate::PATIENCE, async {
        loop {
            let event = events.next().await.unwrap();
            if event.topic == "agent.turn.finished" && event.data["slot"] == "shop-worker-1" {
                return "worker finished";
            }
            if event.data["blueprint"].as_str().is_some_and(|s| unversioned(s) == "std/cards") {
                rested(rig).await;
                return "std/cards failed";
            }
        }
    })
    .await;
    // A failure alone does not prove that the worker missed its turn.
    let prompts = given(rig, "shop-worker-1").await;
    let now = card(rig, id).await;
    let expected = if matches!(play, Play::Answered) { 2 } else { 1 };
    assert_eq!(prompts.len(), expected, "{outcome:?}, {now}, {prompts:?}");
    assert!(prompts[0].contains("Card shop-3: Add a cart"), "{prompts:?}");
    if matches!(play, Play::Answered) {
        assert!(prompts[1].contains("The answer:\n\nWithout tax."), "{prompts:?}");
    }
}

#[tokio::test]
async fn finishing_the_first_card_releases_the_third() {
    play(false, Play::Finished).await;
}

#[tokio::test]
async fn clearing_after_releases_the_third_card() {
    play(false, Play::Cleared).await;
}

#[tokio::test]
async fn the_worker_is_told_the_answer_on_its_card() {
    play(false, Play::Answered).await;
}

#[tokio::test]
async fn the_owners_board_releases_the_third_card() {
    play(true, Play::Finished).await;
}

#[tokio::test]
async fn a_card_waiting_on_nothing_is_taken() {
    play(false, Play::Alone).await;
}
