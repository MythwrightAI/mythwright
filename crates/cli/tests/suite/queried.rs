//! `board <project> --query <line>`: a board's cards held to a line in the syntax of issue trackers' search, as a
//! view's search reads it (card 36): each card a line, and what could not be read said after them.

use crate::Rig;

#[tokio::test]
async fn a_boards_cards_are_held_to_a_line_in_the_familiar_syntax_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "A", "cart", "--body", "What it is for.", "--label", "ui"]).await.ok();
    rig.run(&["board", "add", "shop", "A", "wheel", "--body", "What it is for.", "--label", "ops"])
        .await
        .ok();
    rig.run(&["board", "add", "shop", "A", "bell", "--body", "What it is for.", "--label", "ui"]).await.ok();
    rig.run(&["board", "move", "shop-3", "done"]).await.ok();

    let open = rig.run(&["board", "shop", "--query", "is:open label:ui"]).await.ok();
    let lines: Vec<&str> = open.lines().collect();
    assert_eq!(lines.len(), 1, "{open}");
    assert!(lines[0].starts_with("shop-1") && lines[0].contains("A cart"), "{open}");
    let unread = rig.run(&["board", "shop", "--query", "flavour:mint is:closed"]).await.ok();
    assert!(unread.lines().next().is_some_and(|line| line.starts_with("shop-3")), "{unread}");
    assert!(unread.contains("not read: flavour:mint: this table has no column `flavour`"), "{unread}");
    assert!(rig.run(&["help"]).await.ok().contains("board <project> [--query LINE]"));
}
