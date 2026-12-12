//! A card a working stage's own round has taken by the time the stage
//! looks for what a stage before it left in hand.
//!
//! A working stage newly there looks for the cards a stage that had its
//! column before it was stopped with in hand (`took` in `std/working`,
//! `std/resumed`): in `doing`, taken from its column, their rows saying
//! a round was begun and nothing more. Its own first round may have taken
//! a card by then, on a busy machine, and a card that round has in hand
//! looks just so. Taken up as left, the card's place in the pool was
//! given back from under the round and the card was marked as taken up
//! again; so the next time it was sent back, its agent was told it was
//! taken out of its hands, and not what was said as it was sent back. A
//! card whose branch no longer merged went back to its worker that way,
//! told nothing of the merge under way for it, and was left for a person
//! (about one play in forty, eight at once on four processors). The stage now looks at each such card again in the
//! card's own turn, which its own round holds until it has handed the
//! card on, and takes it up only where nobody has moved it since it was
//! found.
//!
//! The look is a step of the stage's own (`took` of the behaviour
//! `std/working`), which nothing outside can hold at a gate as the text it
//! called could be: so what a late look says of each card it finds
//! (`stage.resumed`, with the card's moves as it found them) is said here
//! while the stage's own round has the card, as such a look said it.

use std::path::PathBuf;

use serde_json::json;

use crate::fleets::{card, fleet, given, rig_told};
use crate::lanes::{git, move_card, moved};

#[tokio::test]
async fn a_card_a_working_stage_took_before_it_looked_for_what_was_left_in_hand_is_its_own_rounds_and_not_taken_up_as_left()
 {
    // A worker that waits, once there is a hold, before it does the work.
    let mut hold = PathBuf::new();
    let (rig, _) = rig_told(|config| {
        hold = config.data_dir.join("hold-worker");
        let held = hold.to_string_lossy().into_owned();
        let writes = [
            "swallow",
            "held",
            &held,
            "worker",
            "append",
            "CHANGES.md",
            "changed",
            "say",
            "I changed a file.",
        ];
        config.adapters.retain(|(name, _)| name != "writer");
        config.adapters.push(("writer".into(), crate::standin::argv(&writes)));
    })
    .await;
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = PathBuf::from(project["path"].as_str().unwrap());
    git(&dir, &["init", "--quiet", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "first"]);
    rig.board("shop").await;
    crate::hold(&hold);
    fleet(&rig, json!({ "reviewers": 0 })).await;
    rig.event("run.finished", |event| {
        event.data["blueprint"] == "std/working@22" && event.data["flow"] == "on.took"
    })
    .await;

    // A card the stage's row says it took, put in hand: its round begins
    // with what was said as it came, and its worker waits.
    let fields = json!({ "taken": "ready" });
    let id =
        rig.send("/api/board/shop/items", json!({ "title": "Add a cart", "fields": fields })).await["id"]
            .as_str()
            .unwrap()
            .to_string();
    move_card(&rig, &id, "doing", Some("Begin with the cart.")).await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "shop-worker-1").await;
    // Looked at now, the card is in doing, taken from the stage's column,
    // its row saying a round began and nothing more: found as left.
    let found = card(&rig, &id).await;
    let stage = rig.read("/api/processes?project=shop&live=true&limit=1000").await;
    let stage =
        stage["instances"].as_array().unwrap().iter().find(|one| one["blueprint"] == "std/working@22");
    let stage = stage.unwrap()["id"].as_str().unwrap().to_string();
    let said = json!({ "card": id, "moved": found["moved"], "project": "shop", "stage": "ready" });
    let resumed = rig.node().app.journal.emit("stage.resumed", kernel::Source::process(&stage), said).await;
    let resumed = resumed.unwrap().seq;

    // Let finish, the round hands the card on, and nothing took it up as
    // left: no place was given back from under the round, and the card
    // does not say it was taken up again.
    crate::pass(&hold, 8);
    moved(&rig, &id, "review", 0).await;
    rig.event("run.finished", move |event| event.seq > resumed && event.data["flow"] == "on.resumed").await;
    let worked = card(&rig, &id).await;
    assert_ne!(worked["more"]["again"][0], "resumed", "{worked}");
    let sent = journal::EventQuery { topics: "pool.released".into(), limit: 1000, ..Default::default() };
    let freed = rig.said(sent).await;
    assert!(freed.iter().all(|event| event.source.step.as_deref() != Some("freed")), "{freed:?}");

    // Sent back, its worker is told what was said, as one sent back is.
    let now = rig.mark();
    move_card(&rig, &id, "doing", Some("The total is wrong.")).await;
    moved(&rig, &id, "review", now).await;
    let told = given(&rig, "shop-worker-1").await;
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(told[0].contains("Begin with the cart."), "{}", told[0]);
    assert!(told[1].contains("The total is wrong."), "{}", told[1]);
    assert!(!told[1].contains("taken out of your hands"), "{}", told[1]);
}
