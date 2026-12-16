//! A card among boards from the terminal: what it waits on of another board and what waits on it, the cards of other
//! boards it may wait on, a board read a column at a time, and a file at the tip of a card's branch.

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_card_among_boards_and_a_board_a_column_at_a_time_are_read_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop"]).await.ok();
    rig.run(&["project", "create", "till"]).await.ok();
    rig.run(&["board", "add", "till", "Sign the contract"]).await.ok();
    for title in ["Ship the release", "Pack an order", "Count the till"] {
        rig.run(&["board", "add", "shop", title]).await.ok();
    }

    // The cards of another board one may wait on, found by their words.
    let offered = rig.run(&["board", "elsewhere", "shop", "contract"]).await.ok();
    assert!(offered.contains("till-1") && offered.contains("Sign the contract"), "{offered}");
    assert!(
        rig.run(&["board", "elsewhere", "shop", "nothing"]).await.ok().contains("no card of another board")
    );

    // One waits on it: said of both.
    assert!(rig.run(&["board", "across", "shop-1"]).await.ok().contains("waits on no card of another board"));
    rig.run(&["board", "set", "shop-1", "after=till-1"]).await.ok();
    let waits = rig.run(&["board", "across", "shop-1"]).await.ok();
    assert!(
        waits.starts_with("shop-1 waits on:") && waits.contains("till-1  backlog  Sign the contract"),
        "{waits}"
    );
    let blocking = rig.run(&["board", "across", "till-1"]).await.ok();
    assert!(blocking.contains("waiting on till-1:") && blocking.contains("shop-1"), "{blocking}");

    // A column a window at a time, and on from where it got to.
    let first = rig.run(&["board", "column", "shop", "backlog", "--limit", "2"]).await.ok();
    assert!(first.starts_with("2 of 3 cards in backlog"), "{first}");
    let place = first.split("--after ").nth(1).and_then(|rest| rest.split(')').next()).unwrap_or_default();
    assert!(!place.is_empty(), "{first}");
    let rest = rig.run(&["board", "column", "shop", "backlog", "--after", place]).await.ok();
    assert!(rest.starts_with("1 of 3 cards in backlog") && !rest.contains("(more"), "{rest}");

    // A file at the tip of a card's branch: one never worked on has none, and says so.
    let none = rig.run(&["board", "file", "shop-1", "README.md"]).await;
    assert!(none.code != 0 && none.err.contains("branch has no file `README.md`"), "{}", none.err);
    assert!(rig.run(&["help", "across"]).await.ok().contains("board column <project> <column>"));
}
