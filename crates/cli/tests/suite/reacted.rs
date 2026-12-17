//! Reactions from the terminal (card 1168): an emoji put on a message and
//! on a card's comment, counted with who put it, shown beside the message
//! as it is read, and taken back.

use serde_json::Value;

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_emoji_is_put_on_a_message_and_a_comment_listed_with_who_and_taken_back_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["channel", "create", "orchard"]).await.ok();
    let said: Value =
        serde_json::from_str(&rig.run(&["post", "orchard", "agreed,", "do", "it", "--json"]).await.ok())
            .unwrap();
    let id = said["id"].as_str().unwrap();

    assert!(rig.run(&["reactions", id]).await.ok().starts_with("no reactions"));
    let reacted = rig.run(&["react", id, "👍"]).await.ok();
    assert!(reacted.starts_with("reacted 👍: 👍 1 ("), "{reacted}");
    assert!(rig.run(&["react", id, "👍"]).await.ok().starts_with("you had reacted 👍 already"));
    let listed = rig.run(&["reactions", id]).await.ok();
    assert!(listed.starts_with("👍 1 ("), "{listed}");
    let read = rig.run(&["read", "orchard"]).await.ok();
    assert!(read.contains("agreed, do it [👍 1 ("), "{read}");
    let refused = rig.run(&["react", id, "yes"]).await;
    assert!(refused.code != 0 && refused.err.contains("one emoji"), "{}", refused.err);
    assert!(rig.run(&["unreact", id, "👍"]).await.ok().starts_with("took back 👍: no reactions"));

    // On what was said on a card, by the card and the number it was said at.
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "Mugs"]).await.ok();
    let card = "shop-1";
    rig.run(&["record", "comment", card, "glazed,", "please"]).await.ok();
    let history: Value =
        serde_json::from_str(&rig.run(&["api", "GET", &format!("/api/records/{card}/history")]).await.ok())
            .unwrap();
    let line = history["history"].as_array().unwrap().iter().find(|line| line["topic"] == "record.commented");
    let at = line.unwrap()["seq"].to_string();
    let reacted = rig.run(&["react", card, &at, "🎉"]).await.ok();
    assert!(reacted.starts_with("reacted 🎉: 🎉 1 ("), "{reacted}");
    assert!(rig.run(&["reactions", card, &at]).await.ok().starts_with("🎉 1 ("));

    let told = rig.run(&["help", "react"]).await.ok();
    assert!(told.contains("react <message> <emoji>") && told.contains("unreact"), "{told}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_one_marked_with_an_emoji_is_listed_across_channels_and_cards_until_it_is_taken_back() {
    let rig = Rig::signed_in().await;
    rig.run(&["channel", "create", "orchard"]).await.ok();
    let said: Value =
        serde_json::from_str(&rig.run(&["post", "orchard", "the", "plums", "--json"]).await.ok()).unwrap();
    let id = said["id"].as_str().unwrap();
    assert!(rig.run(&["reactions", "--mine", "⏳"]).await.ok().starts_with("nothing carries ⏳"));

    rig.run(&["react", id, "⏳"]).await.ok();
    rig.run(&["project", "create", "Shop"]).await.ok();
    rig.run(&["board", "add", "shop", "Mugs"]).await.ok();
    rig.run(&["record", "comment", "shop-1", "glazed,", "please"]).await.ok();
    let history: Value =
        serde_json::from_str(&rig.run(&["api", "GET", "/api/records/shop-1/history"]).await.ok()).unwrap();
    let line = history["history"].as_array().unwrap().iter().find(|line| line["topic"] == "record.commented");
    let at = line.unwrap()["seq"].to_string();
    rig.run(&["react", "shop-1", &at, "⏳"]).await.ok();
    // Another emoji is another mark.
    rig.run(&["react", id, "👍"]).await.ok();

    let listed = rig.run(&["reactions", "--mine", "⏳"]).await.ok();
    let lines: Vec<&str> = listed.lines().collect();
    assert_eq!(lines, [format!("{id}  #orchard"), format!("shop-1 {at}")], "{listed}");
    let json: Value =
        serde_json::from_str(&rig.run(&["reactions", "--mine", "⏳", "--json"]).await.ok()).unwrap();
    assert_eq!(json["messages"].as_array().unwrap().len(), 1, "{json}");
    assert_eq!(json["comments"][0]["project"], "shop", "{json}");

    // Taken back, it is listed no more.
    rig.run(&["unreact", id, "⏳"]).await.ok();
    rig.run(&["unreact", "shop-1", &at, "⏳"]).await.ok();
    assert!(rig.run(&["reactions", "--mine", "⏳"]).await.ok().starts_with("nothing carries ⏳"));
    assert!(rig.run(&["help", "react"]).await.ok().contains("reactions --mine <emoji>"));
}
