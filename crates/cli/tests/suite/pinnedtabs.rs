//! Tabs pinned to a channel's Tools panel from the terminal: one for
//! whoever asks alone, kept with their account; one for everybody in the
//! channel, by whoever manages it; each said by the line it is known by,
//! listed, unpinned, and one that is no tab refused in a sentence.

use crate::Rig;

#[tokio::test]
async fn tabs_are_pinned_to_a_channel_for_oneself_and_for_everybody_from_the_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["channel", "create", "general"]).await.ok();
    let none = rig.run(&["channel", "pins", "general"]).await.ok();
    assert_eq!(none.trim_end(), "nothing is pinned to its Tools panel");

    let mine = rig.run(&["channel", "pin", "#general", "activity"]).await.ok();
    assert!(mine.contains("activity") && mine.contains("for you"), "{mine}");
    let everyone = rig.run(&["channel", "pin", "general", "api", "--everyone"]).await.ok();
    assert!(everyone.contains("for everyone, by"), "{everyone}");
    let listed = rig.run(&["channel", "pins", "general"]).await.ok();
    assert!(listed.find("api").unwrap() < listed.find("activity").unwrap(), "the channel's first: {listed}");

    // Kept with the account: what the client draws reads the same.
    let kept = rig.run(&["channel", "pins", "general", "--json"]).await.ok();
    assert!(kept.contains("\"kind\": \"activity\"") || kept.contains("\"kind\":\"activity\""), "{kept}");

    let refused = rig.run(&["channel", "pin", "general", "settings"]).await;
    assert!(
        refused.code != 0 && refused.err.contains("`settings` is no page a pinned tab shows"),
        "{}",
        refused.err
    );

    rig.run(&["channel", "unpin", "general", "activity"]).await.ok();
    let left = rig.run(&["channel", "unpin", "general", "api", "--everyone"]).await.ok();
    assert_eq!(left.trim_end(), "nothing is pinned to its Tools panel");
    let told = rig.run(&["help", "pins"]).await.ok();
    assert!(told.contains("channel pin <channel> <tab> [--everyone]"), "{told}");
}
