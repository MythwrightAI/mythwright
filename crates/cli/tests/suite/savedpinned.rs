//! A message marked to come back to from the terminal (card 707): saved to
//! one's own list, listed with where it was said, taken off again; and
//! pinned to its channel for everybody in it, which a message always is.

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
