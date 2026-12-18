//! An agent named on a card moves the card with this program's own
//! command, as itself, and says what it may not do.
//!
//! The agent here is a stand-in that does what an agent's program does
//! when it is asked on a card to move it on: it reads which card from
//! what it is given, runs the factory's command as the real binary,
//! signed in as its own slot, and answers with what came of it. Its answer
//! is said on the card as its comment; the move is its own in the card's
//! history; refused, it says so.
//!
//! Unix's alone, as `threads.rs` is: its agent is a line of a Unix shell.
#![cfg(unix)]

use crate::BINARY;
use crate::fleets::{event_after, now};
use crate::threads::rig_running;

fn mover() -> String {
    format!(
        "asked=$(cat); card=$(printf '%s\\n' \"$asked\" | sed -n 's/^The card \\([^:]*\\):.*/\\1/p' | head -n 1); \
         if out=$(\"{BINARY}\" board move \"$card\" doing --note 'Taking it on.' 2>&1); \
         then echo \"Moved $card to doing.\"; else echo \"I may not move $card: $out\"; fi"
    )
}

#[tokio::test]
async fn an_agent_named_on_a_card_moves_it_as_itself_and_one_that_may_not_says_so_in_its_answer() {
    let rig = rig_running("cardtalk", mover()).await;
    rig.run(&["project", "create", "shop"]).await.ok();
    rig.run(&["agent", "add", "triager", "--adapter", "poster", "--template", "helper", "--yes"]).await.ok();
    let held = ["--scope", "projects", "--scope", "board:read", "--scope", "records:read"];
    rig.run(
        &[&["agent", "add", "looker", "--adapter", "poster", "--template", "helper", "--yes"], &held[..]]
            .concat(),
    )
    .await
    .ok();
    rig.run(&["board", "add", "shop", "Sell", "mugs", "--body", "What it is for."]).await.ok();

    let before = now(&rig);
    rig.run(&["record", "comment", "shop-1", "@looker", "move", "it", "on"]).await.ok();
    event_after(&rig, before, "agent.turn.finished", |event| event.data["slot"] == "looker").await;
    let before = now(&rig);
    rig.run(&["record", "comment", "shop-1", "@triager", "move", "it", "on"]).await.ok();
    event_after(&rig, before.clone(), "agent.turn.finished", |event| event.data["slot"] == "triager").await;
    event_after(&rig, before, "collection.history", |event| {
        event.data["said"].as_str().is_some_and(|said| said.contains("Moved shop-1 to doing."))
    })
    .await;

    let history = rig.run(&["board", "history", "shop-1"]).await.ok();
    assert!(
        history.contains("looker replied to Ada: I may not move shop-1:"),
        "refused, it says so: {history}"
    );
    assert!(history.contains("board:write"), "with what it lacks: {history}");
    assert!(history.contains("triager moved it from"), "the move is its own: {history}");
    assert!(history.contains("to doing, saying: Taking it on."), "{history}");
    assert!(history.contains("triager replied to Ada: Moved shop-1 to doing."), "{history}");
    let following = rig.run(&["board", "talking", "shop-1"]).await.ok();
    assert_eq!(following.trim(), "triager follows what is said on shop-1", "{following}");
}

#[tokio::test]
async fn an_agent_a_cards_members_set_only_to_read_is_refused_moving_it_and_the_members_say_so() {
    let rig = rig_running("cardmembers", mover()).await;
    rig.run(&["project", "create", "shop"]).await.ok();
    rig.run(&["agent", "add", "triager", "--adapter", "poster", "--template", "helper", "--yes"]).await.ok();
    rig.run(&["board", "add", "shop", "Sell", "mugs", "--body", "What it is for."]).await.ok();
    let set = rig
        .run(&["board", "members", "shop-1", "add", "triager", "--may", "read", "--turns", "5"])
        .await
        .ok();
    assert!(set.contains("triager"), "{set}");
    assert!(set.contains("reads and comments (this card's)"), "{set}");
    assert!(set.contains("0 of at most 5 turns"), "{set}");

    let before = now(&rig);
    rig.run(&["record", "comment", "shop-1", "@triager", "move", "it", "on"]).await.ok();
    event_after(&rig, before.clone(), "agent.turn.finished", |event| event.data["slot"] == "triager").await;
    event_after(&rig, before, "collection.history", |event| {
        event.data["said"]
            .as_str()
            .is_some_and(|said| said.contains("triager replied to Ada: I may not move shop-1"))
    })
    .await;
    let history = rig.run(&["board", "history", "shop-1"]).await.ok();
    assert!(history.contains("may only read and comment on shop-1"), "with why: {history}");
    assert!(
        history.contains("brought triager onto it, and let triager only read and comment here"),
        "{history}"
    );
    assert!(!history.contains("triager moved it"), "{history}");

    let listed = rig.run(&["board", "members", "shop-1"]).await.ok();
    assert!(listed.contains("commented"), "{listed}");
    assert!(listed.contains("1 of at most 5 turns"), "{listed}");
    let gone = rig.run(&["board", "members", "shop-1", "remove", "triager"]).await.ok();
    assert!(!gone.contains("reads and comments"), "{gone}");
}
