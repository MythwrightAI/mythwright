//! `board hierarchy`: which kinds of card may be part of which, set by
//! kind or as the hierarchy offered, said by the board's settings file,
//! and held when a card is changed from the terminal (card 1032).

use crate::Rig;

#[tokio::test]
async fn a_boards_hierarchy_is_set_from_the_terminal_and_holds_a_card_changed_there() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    let none = rig.run(&["board", "hierarchy", "shop"]).await.ok();
    assert!(
        none.starts_with(
            "Feature: part of anything\nTask: part of anything\nBug: part of anything\nIssue: part of anything\n"
        ),
        "{none}"
    );
    assert!(none.contains("offered: --preset tasks, Tasks under features, bugs and issues\n"), "{none}");

    let set = rig.run(&["board", "hierarchy", "shop", "--preset", "tasks"]).await.ok();
    assert!(set.contains("Task: part of only Feature, Bug or Issue\n"), "{set}");
    assert!(set.contains("Tasks under features, bugs and issues (chosen)"), "{set}");
    rig.run(&["board", "kinds", "add", "shop", "Epic"]).await.ok();
    let set = rig.run(&["board", "hierarchy", "shop", "Feature=Epic"]).await.ok();
    assert!(set.contains("Feature: part of only Epic\n"), "{set}");
    let wrong = rig.run(&["board", "hierarchy", "shop", "Task=Saga"]).await;
    assert!(wrong.code != 0 && wrong.err.contains("has no card type called Saga"), "{}", wrong.err);

    for title in ["Checkout", "Paint the till"] {
        rig.run(&["board", "add", "shop", title]).await.ok();
    }
    rig.run(&["board", "set", "shop-1", "kind=Feature"]).await.ok();
    rig.run(&["board", "set", "shop-2", "kind=Task", "part_of=shop-1"]).await.ok();
    let refused = rig.run(&["board", "set", "shop-1", "kind=Epic"]).await;
    assert_ne!(refused.code, 0);
    assert!(
        refused.err.contains(
            "shop-1 cannot be of type Epic while shop-2 is part of it: a card of type Task may be part of only a card \
             of type Feature, Bug or Issue (the board's hierarchy of card types)"
        ),
        "{}",
        refused.err
    );

    // The board's file says it by titles.
    rig.run(&["settings", "export", "shop", "board"]).await.ok();
    let file = rig.run(&["settings", "show", "shop", "board"]).await.ok();
    assert!(file.contains("parents = [\"Feature\", \"Bug\", \"Issue\"]"), "{file}");

    // Taken away, the rule holds nothing back.
    let cleared = rig.run(&["board", "hierarchy", "shop", "Task="]).await.ok();
    assert!(cleared.contains("Task: part of anything\n"), "{cleared}");
    rig.run(&["board", "set", "shop-1", "kind=Epic"]).await.ok();
}
