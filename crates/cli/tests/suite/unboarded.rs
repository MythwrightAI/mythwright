//! `board remove <card>` (card 1341): a card taken off its board into the
//! Trash from the terminal, as the client's Remove does, saying what waited
//! on it (which waits on it no more until it is given back, card 1342); and
//! refused, saying who and what to do, while an agent has it in hand.

use crate::Rig;

#[tokio::test]
async fn a_card_is_taken_to_the_trash_from_the_terminal_saying_what_waited_on_it_and_is_given_back_whole() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/board", "--project", "shop"]).await.ok();
    rig.run(&["board", "add", "shop", "Lay", "the", "floor"]).await.ok();
    rig.run(&["board", "add", "shop", "Put", "the", "shelves", "up", "--field", "after=shop-1"]).await.ok();
    rig.run(&["board", "add", "shop", "Paint", "the", "walls"]).await.ok();

    // A card nothing waits on: where it went and how it comes back, and nothing more.
    let alone = rig.run(&["board", "remove", "shop-3"]).await.ok();
    assert!(alone.starts_with("took shop-3 away, into the Trash as `"), "{alone}");
    assert!(alone.contains("` for 30 days; `") && alone.contains(" trash restore "), "{alone}");
    assert!(!alone.contains("waited on it"), "{alone}");

    // One the shelves wait on: they are said, and wait on it no more.
    let said = rig.run(&["board", "remove", "shop-1"]).await.ok();
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines.len(), 3, "{said}");
    assert_eq!(lines[1], "What waited on it waits on it no more, until it is given back:");
    assert_eq!(lines[2], "  shop-2  Put the shelves up (backlog)");
    let board = rig.run(&["board", "shop"]).await.ok();
    assert!(!board.contains("shop-1") && !board.contains("shop-3") && board.contains("shop-2"), "{board}");

    // Given back, it is on the board again, and the shelves still wait on it.
    let trash = lines[0].split('`').nth(1).unwrap().to_string();
    rig.run(&["trash", "restore", &trash]).await.ok();
    let board = rig.run(&["board", "shop"]).await.ok();
    assert!(board.contains("shop-1  Lay the floor"), "{board}");
    let shelves = rig.run(&["record", "show", "shop-2"]).await.ok();
    assert!(shelves.lines().any(|line| line.contains("after") && line.contains("shop-1")), "{shelves}");

    // As JSON, the daemon's answer; and a card that is not there is said so.
    let json = rig.run(&["--json", "board", "remove", "shop-2"]).await.ok();
    let answer: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(answer["trash"].is_string() && answer["waited"] == serde_json::json!([]), "{answer}");
    let missing = rig.run(&["board", "remove", "shop-9"]).await;
    assert_ne!(missing.code, 0);
    assert!(missing.err.contains("there is no card `shop-9`"), "{}", missing.err);
    let refused = rig.run(&["board", "remove"]).await;
    assert!(refused.code != 0 && refused.err.contains("the card"), "{}", refused.err);

    // Said in the help of the command and of the Trash.
    assert!(rig.run(&["help"]).await.ok().contains("board remove <card>"));
    let help = rig.run(&["help", "trash"]).await.ok();
    assert!(
        help.contains("board remove <card>") && help.contains("refused while an agent has the card in hand")
    );
}

/// The fleet that ships, its worker's program a stand-in held at `hold` once
/// it is asked, and nobody else's run.
#[cfg(unix)]
#[tokio::test]
async fn a_card_an_agent_has_in_hand_is_refused_saying_who_and_how_to_call_its_round_off() {
    use crate::standin::{Hold, argv};

    let hold = Hold::new().await;
    let dir = crate::scratch("unboarded");
    let order = std::sync::Arc::new(journal::Order::default());
    let mut config = api::Config {
        listen: "127.0.0.1:0".parse().unwrap(),
        device: Some("test-device".into()),
        default_adapter: Some("builtin".into()),
        walls: Some(api::Walls::Open),
        stands_between: true,
        disk: journal::Disk::Unwaited,
        order: Some(order.clone()),
        ..api::Config::new(dir.join("data"))
    };
    config
        .adapters
        .push(("writer".into(), argv(&["swallow", "held", &hold.address(), "worker", "say", "done"])));
    let node = api::Node::start(config).await.unwrap();
    let rig = Rig { url: node.url(), node: Some(node), dir, order };
    rig.run(&["register", "--email", "ada@example.com", "--name", "Ada", "--password", "correct horse"])
        .await
        .ok();
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/board", "--project", "shop"]).await.ok();
    rig.run(&["apply", "std/fleet", "--project", "shop", "--param", "project=shop"]).await.ok();
    crate::fleets::set(&rig, "shop-agents-2", &["adapter=writer"]).await;

    rig.run(&["board", "add", "shop", "A", "cart"]).await.ok();
    rig.run(&["board", "move", "shop-1", "ready"]).await.ok();
    let held = hold.came().await;
    assert_eq!(held.who, "worker");

    let refused = rig.run(&["board", "remove", "shop-1"]).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    assert!(refused.err.contains("shop-worker-1 has shop-1 in hand just now, working it"), "{}", refused.err);
    assert!(refused.err.contains("board move shop-1 backlog"), "{}", refused.err);
    let board = rig.run(&["board", "shop"]).await.ok();
    assert!(board.contains("shop-1  A cart"), "it is still on its board: {board}");
    held.go().await;
}
