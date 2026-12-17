//! What is said in channels, from the terminal: a copy attached to a message kept as a project's file, what runs in
//! a channel and how its discussions go, and what the factory's bot did lately and may ask at most.

use serde_json::Value;

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_channels_running_and_discussing_the_bots_history_and_holds_and_an_attachment_kept_are_said_from_the_terminal()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "shop", "--bare"]).await.ok();
    rig.run(&["channel", "create", "shop-talk", "--project", "shop"]).await.ok();
    let file = rig.dir.join("notes.txt");
    std::fs::write(&file, "Count the till at six.").unwrap();
    rig.run(&["post", "shop-talk", "--attach", file.to_str().unwrap(), "The notes."]).await.ok();
    let read: Value = serde_json::from_str(&rig.run(&["read", "shop-talk", "--json"]).await.ok()).unwrap();
    let said = read["messages"].as_array().unwrap().iter().find(|message| message["body"] == "The notes.");
    let copy = said.and_then(|message| message["attachments"][0]["id"].as_str()).unwrap().to_string();

    // The copy kept as a file of the project, which is there to read.
    let kept = rig.run(&["attachment", "keep", &copy, "shop", "docs/notes.txt"]).await.ok();
    assert_eq!(kept.trim(), "kept notes.txt as shop/docs/notes.txt; the message names that file from now on");
    assert_eq!(rig.run(&["file", "read", "shop", "docs/notes.txt"]).await.ok(), "Count the till at six.");

    // Nothing runs there, and nothing is discussed.
    assert_eq!(
        rig.run(&["channel", "running", "shop-talk"]).await.ok().trim(),
        "nothing runs that posts in #shop-talk"
    );
    let discussing = rig.run(&["channel", "discussing", "shop-talk"]).await.ok();
    assert!(discussing.contains("#shop-talk holds no discussions"), "{discussing}");
    assert!(discussing.contains("no discussion is open there"), "{discussing}");

    // The bot's history is read, and what it may ask narrowed and given back.
    let history = rig.run(&["bots", "history", "--limit", "5"]).await.ok();
    assert!(history.contains("did lately") || history.contains("done nothing lately"), "{history}");
    let held = rig.run(&["bots", "holds", "channels:write"]).await.ok();
    assert!(held.trim().ends_with("may ask at most: channels:write"), "{held}");
    let usual = rig.run(&["bots", "holds", "--usual"]).await.ok();
    assert!(usual.trim().ends_with("may ask everything its commands reach again"), "{usual}");
    let neither = rig.run(&["bots", "holds"]).await;
    assert!(
        neither.code != 0 && neither.err.contains("say the scopes the bot may ask at most"),
        "{}",
        neither.err
    );

    assert!(rig.run(&["help", "bots"]).await.ok().contains("bots holds <scope>..."));
    assert!(rig.run(&["help", "channel"]).await.ok().contains("channel running <channel>"));
}
