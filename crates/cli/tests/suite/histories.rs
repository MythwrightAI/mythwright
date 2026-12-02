//! `history`: everything's history in one place from the terminal: every
//! line of every record's history whoever asks may read, newest first,
//! narrowed as the client's Activity narrows it.

use crate::Rig;

#[tokio::test]
async fn everything_s_history_is_said_from_the_terminal_newest_first_and_narrowed() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["project", "create", "Mill"]).await.ok();
    rig.run(&["board", "add", "shop", "A", "till"]).await.ok();
    rig.run(&["board", "add", "mill", "Grind", "corn"]).await.ok();
    rig.run(&["record", "comment", "shop-1", "Brass", "or", "steel?"]).await.ok();

    // What the keeper of histories writes it writes as it hears: read again until the comment is there.
    let mut said = String::new();
    for _ in 0..200 {
        said = rig.run(&["history", "--kind", "cards"]).await.ok();
        if said.contains("Brass") {
            break;
        }
        rig.run(&["status"]).await.ok();
    }
    let lines: Vec<&str> = said.lines().collect();
    assert!(
        lines[0].contains("shop board  shop-1 A till: ") && lines[0].contains("said: Brass or steel?"),
        "{said}"
    );
    assert!(lines.iter().any(|line| line.contains("mill board  mill-1 Grind corn: ")), "{said}");

    let shop = rig.run(&["history", "--project", "shop", "--kind", "cards"]).await.ok();
    assert!(shop.contains("shop-1") && !shop.contains("mill-1"), "{shop}");
    let words = rig.run(&["history", "--words", "steel", "--by", "me", "--since", "1d"]).await.ok();
    assert_eq!(words.lines().count(), 1, "{words}");
    let nobody = rig.run(&["history", "--by", "agent:nobody"]).await.ok();
    assert!(nobody.contains("nothing you may read has a history that fits"), "{nobody}");
    let one = rig.run(&["history", "--limit", "1"]).await.ok();
    assert!(one.contains("(more: --before "), "{one}");
    let json = rig.run(&["history", "--limit", "1", "--json"]).await.ok();
    let laid: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(laid["lines"].as_array().map(Vec::len), Some(1), "{laid}");
    let refused = rig.run(&["history", "--kind", "best"]).await;
    assert!(refused.code != 0 && refused.err.contains("no kind of thing"), "{}", refused.err);
    assert!(rig.run(&["help", "history"]).await.ok().contains("--workspace W"));
    assert!(rig.run(&["help"]).await.ok().contains("history [--project P]"));
}
