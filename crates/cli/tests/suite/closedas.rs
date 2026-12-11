//! `board move <card> <last column> --closed-as <reason> [--duplicate-of <card>]`: a card closed from the terminal
//! says why, as issue trackers' `close --reason` does, in the move's write; and the daemon's sentence where a move
//! that is no closing says a reason (card 36).

use crate::Rig;

#[tokio::test]
async fn a_card_is_closed_as_not_planned_or_as_a_duplicate_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "A", "cart"]).await.ok();
    rig.run(&["board", "add", "shop", "A", "cart", "again"]).await.ok();

    let moved = rig.run(&["board", "move", "shop-1", "done", "--closed-as", "not planned"]).await.ok();
    assert!(moved.contains("shop-1 is now in done"), "{moved}");
    let card = rig.run(&["record", "show", "shop-1"]).await.ok();
    assert!(card.lines().any(|line| line.contains("closed_as") && line.contains("not-planned")), "{card}");

    rig.run(&["board", "move", "shop-2", "done", "--duplicate-of", "shop-1"]).await.ok();
    let history = rig.run(&["board", "history", "shop-2"]).await.ok();
    assert!(history.contains("moved it from backlog to done as a duplicate of shop-1"), "{history}");

    // A move that opens it is no closing, and says no reason.
    let refused = rig.run(&["board", "move", "shop-1", "doing", "--closed-as", "completed"]).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    assert!(refused.err.contains("the board's last column"), "{}", refused.err);
}
