//! A board's rules from a terminal (`board rules`), by the real program
//! asking a daemon: each column's rules in sentences with the bot's name,
//! what a rule that moves cards into a column says there, and a rule
//! paused from its row said so.

use crate::Rig;

#[tokio::test]
async fn the_rules_of_a_board_are_said_column_by_column_with_the_bots_name_and_a_paused_one_says_so() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    let said = rig.run(&["board", "rules", "shop"]).await.ok();
    let ready = "ready\n  When a worker is free, Shop conductor moves the next card to Doing and gives it to a worker; on pass, to Review. (shop-stages-1)\n";
    assert!(said.contains(ready), "{said}");
    assert!(
        said.contains("doing\n  Shop conductor brings cards here from Ready (0 at work, 1 worker free).\n"),
        "{said}"
    );
    assert!(
        said.contains("done\n  Shop conductor brings cards here from Review once they pass.\n"),
        "{said}"
    );
    assert!(said.contains("  no rule\n"), "a column with no rule says so: {said}");

    rig.run(&["record", "set", "shop-stages-1", "paused=true"]).await.ok();
    let paused = rig.run(&["board", "rules", "shop"]).await.ok();
    assert!(
        paused.contains("    Paused: Shop conductor takes no card from Ready until the rule is resumed.\n"),
        "{paused}"
    );

    // As the daemon answered it, for a script.
    let answered: serde_json::Value =
        serde_json::from_str(&rig.run(&["board", "rules", "shop", "--json"]).await.ok()).unwrap();
    assert_eq!(answered["bot"], "Shop conductor");
    let help = rig.run(&["help", "rules"]).await.ok();
    assert!(help.contains("board rules <project>") && help.contains("gives_to"), "{help}");
}
