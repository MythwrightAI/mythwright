//! A message marked to come back to from the terminal (card 707): saved to
//! one's own list, listed with where it was said, taken off again; and
//! pinned to its channel for everybody in it, which a message always is;
//! and a line of the inbox saved as itself (card 992).

use serde_json::Value;

use crate::Rig;

#[tokio::test]
async fn a_message_is_saved_listed_and_unsaved_and_pinned_for_everybody_in_its_channel_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["channel", "create", "orchard"]).await.ok();
    let said: Value = serde_json::from_str(
        &rig.run(&["post", "orchard", "the", "quinces", "are", "in", "--json"]).await.ok(),
    )
    .unwrap();
    let id = said["id"].as_str().unwrap();

    let none = rig.run(&["saved"]).await.ok();
    assert!(none.starts_with("nothing is saved"), "{none}");
    let saved = rig.run(&["save", id]).await.ok();
    assert!(saved.starts_with(&format!("saved {id}")), "{saved}");
    assert_eq!(rig.run(&["save", id]).await.ok().trim_end(), format!("{id} was saved already"));
    let listed = rig.run(&["saved"]).await.ok();
    assert!(
        listed.contains(id) && listed.contains("#orchard") && listed.contains("the quinces are in"),
        "{listed}"
    );
    assert_eq!(rig.run(&["unsave", id]).await.ok().trim_end(), format!("{id} is saved no longer"));
    assert!(rig.run(&["saved"]).await.ok().starts_with("nothing is saved"));

    // Pinned, with or without --everyone, it is the channel's, listed with its words.
    let pinned = rig.run(&["channel", "pin", "orchard", &format!("message:{id}")]).await.ok();
    assert!(pinned.contains("for everyone, by") && pinned.contains("the quinces are in"), "{pinned}");
    let left = rig.run(&["channel", "unpin", "orchard", &format!("message:{id}")]).await.ok();
    assert_eq!(left.trim_end(), "nothing is pinned to its Tools panel");

    let told = rig.run(&["help", "saved"]).await.ok();
    assert!(told.contains("save <message>") && told.contains("unsave <message>"), "{told}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_told_line_of_the_inbox_is_saved_listed_once_put_away_and_unsaved_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let told = rig.dir.join("told.bp");
    std::fs::write(
        &told,
        "blueprint: told\npermissions: [inbox]\nsteps:\n  told:\n    do: inbox.tell\n    with:\n      to: applier\n      \
         says: The nightly release went out.\n      why: released\n",
    )
    .unwrap();
    rig.run(&["apply", told.to_str().unwrap(), "--project", "shop"]).await.ok();
    let boxed = rig.run(&["inbox"]).await.ok();
    let line = boxed.lines().find(|one| one.contains("The nightly release went out."));
    let line = line.unwrap_or_else(|| panic!("told: {boxed}")).split_whitespace().next().unwrap().to_string();

    let saved = rig.run(&["save", &line]).await.ok();
    assert!(saved.starts_with(&format!("saved {line}")), "{saved}");
    rig.run(&["inbox", "away", &line]).await.ok();
    let listed = rig.run(&["saved"]).await.ok();
    assert!(listed.starts_with(&line) && listed.contains("The nightly release went out."), "{listed}");
    assert_eq!(rig.run(&["unsave", &line]).await.ok().trim_end(), format!("{line} is saved no longer"));
    assert!(rig.run(&["saved"]).await.ok().starts_with("nothing is saved"));
    let told = rig.run(&["help", "saved"]).await.ok();
    assert!(told.contains("save <message> | <line>"), "{told}");
}
