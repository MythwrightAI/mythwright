//! `board set <card> part_of=<card>`: no card is made part of itself, nor of
//! a card that is part of it through others (card 1355).

use crate::Rig;

#[tokio::test]
async fn a_card_is_refused_being_part_of_what_is_part_of_it_from_the_terminal_with_the_circle_named() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    for title in ["The shop", "The front", "The door"] {
        rig.run(&["board", "add", "shop", title]).await.ok();
    }
    rig.run(&["board", "set", "shop-2", "part_of=shop-1"]).await.ok();
    rig.run(&["board", "set", "shop-3", "part_of=shop-2"]).await.ok();

    let refused = rig.run(&["board", "set", "shop-1", "part_of=shop-3"]).await;
    assert_ne!(refused.code, 0);
    assert!(
        refused.err.contains(
            "shop-1 cannot be part of what is part of it: shop-1 is part of shop-3, which is part of shop-2, which \
             is part of shop-1 (shop-1 → shop-3 → shop-2 → shop-1)"
        ),
        "{}",
        refused.err
    );
    let itself = rig.run(&["board", "set", "shop-1", "part_of=shop-1"]).await;
    assert!(itself.code != 0 && itself.err.contains("shop-1 cannot be part of itself: "), "{}", itself.err);
    // Nothing was written: the shop is part of nothing still.
    let parts = rig.run(&["board", "parts", "shop-1"]).await.ok();
    assert!(parts.starts_with("part of nothing\n"), "{parts}");
    assert!(!parts.contains("circle"), "{parts}");
}
