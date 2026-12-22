//! Listing and answering a card's questions at the terminal.

use crate::Rig;

#[tokio::test]
async fn board_decide_prints_the_choice_kept_on_the_card() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["apply", "std/board", "--project", "shop"]).await.ok();
    let body = "Which cover?\n\n```decide\nname: cover\nSky | Sea\n```";
    rig.run(&["board", "add", "shop", "Print", "--body", body]).await.ok();
    let answer =
        rig.run(&["board", "decide", "shop-1", "cover", "2", "--comment", "More contrast."]).await.ok();
    let read = rig.run(&["board", "decide", "shop-1"]).await.ok();
    for shown in [answer, read] {
        assert!(shown.contains("Sky | [Sea]") && shown.contains("More contrast."), "{shown}");
    }
}
