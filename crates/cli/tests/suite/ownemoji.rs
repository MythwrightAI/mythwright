//! The factory's own emoji from the terminal (card 1253): one added from a
//! file, listed with who added it, reacted with by name, and removed into
//! the Trash, from which it is given back.

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_emoji_is_added_from_a_file_listed_reacted_with_and_removed_into_the_trash_from_the_terminal() {
    let rig = Rig::signed_in().await;
    assert!(rig.run(&["emoji", "list"]).await.ok().contains("no emoji of its own yet"));
    let file = rig.dir.join("shipit.png");
    std::fs::write(&file, b"\x89PNG\r\n\x1a\n-a-png-").unwrap();
    let file = file.to_string_lossy().into_owned();

    let added = rig.run(&["emoji", "add", "shipit", &file]).await.ok();
    assert!(added.starts_with("added :shipit: (image/png)"), "{added}");
    let listed = rig.run(&["emoji"]).await.ok();
    assert!(listed.starts_with(":shipit:  image/png, 1 KB, added by "), "{listed}");
    // A name that is a built-in emoji's is refused in a sentence, as a file that is no picture is.
    let refused = rig.run(&["emoji", "add", "rocket", &file]).await;
    assert!(refused.code != 0 && refused.err.contains("built-in"), "{}", refused.err);
    let words = rig.dir.join("words.txt");
    std::fs::write(&words, "just words").unwrap();
    let refused = rig.run(&["emoji", "add", "words", &words.to_string_lossy()]).await;
    assert!(refused.code != 0 && refused.err.contains("PNG, GIF, WebP or SVG"), "{}", refused.err);

    // Reacted with by its name.
    rig.run(&["channel", "create", "orchard"]).await.ok();
    let said: serde_json::Value =
        serde_json::from_str(&rig.run(&["post", "orchard", "ready", ":shipit:", "--json"]).await.ok())
            .unwrap();
    let id = said["id"].as_str().unwrap();
    let reacted = rig.run(&["react", id, ":shipit:"]).await.ok();
    assert!(reacted.starts_with("reacted :shipit:: :shipit: 1 ("), "{reacted}");

    // Removed into the Trash, and given back from there.
    let removed = rig.run(&["emoji", "remove", ":shipit:"]).await.ok();
    assert!(removed.starts_with("removed :shipit: into the Trash ("), "{removed}");
    let trash = removed.split('(').nth(1).and_then(|rest| rest.split(')').next()).unwrap().to_string();
    assert!(rig.run(&["emoji", "list"]).await.ok().contains("no emoji of its own yet"));
    let refused = rig.run(&["react", id, ":shipit:", "--json"]).await;
    assert!(
        refused.code != 0 && refused.err.contains("no emoji of its own called `:shipit:`"),
        "{}",
        refused.err
    );
    rig.run(&["trash", "restore", &trash]).await.ok();
    assert!(rig.run(&["emoji", "list"]).await.ok().starts_with(":shipit:"));

    let told = rig.run(&["help", "emoji"]).await.ok();
    assert!(told.contains("emoji add <name> <file>") && told.contains("emoji:write"), "{told}");
}
