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

#[tokio::test]
async fn which_cards_a_stage_is_for_is_set_from_a_terminal_and_said_in_its_rule_and_a_card_says_what_it_skips()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["record", "set", "shop-stages-2", "skip=label:docs,kind:bug"]).await.ok();
    let said = rig.run(&["board", "rules", "shop"]).await.ok();
    assert!(said.contains("Cards labelled docs and cards of kind bug pass through to Done."), "{said}");
    // A card says for itself which stages it skips, by title or column.
    rig.run(&["board", "add", "shop", "Write the readme"]).await.ok();
    rig.run(&["board", "set", "shop-1", "skips=review"]).await.ok();
    let card: serde_json::Value =
        serde_json::from_str(&rig.run(&["record", "show", "shop-1", "--json"]).await.ok()).unwrap();
    assert_eq!(card["data"]["skips"], serde_json::json!(["review"]), "{card}");
    let help = rig.run(&["help", "rules"]).await.ok();
    assert!(help.contains("skips=design") && help.contains("only "), "{help}");
}
