//! A private note on a member from the terminal (card 1279): kept, said,
//! changed and cleared by `note`, and said to be one's own alone by its help.

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_private_note_is_kept_said_changed_and_cleared_from_the_terminal() {
    let rig = Rig::signed_in().await;
    let none = rig.run(&["note", "agent:scout"]).await.ok();
    assert!(none.starts_with("you keep no private note on agent:scout"), "{none}");

    let kept = rig.run(&["note", "agent:scout", "Quiet", "in", "the", "mornings."]).await.ok();
    assert_eq!(kept.trim(), "Quiet in the mornings.");
    assert_eq!(rig.run(&["note", "agent:scout"]).await.ok().trim(), "Quiet in the mornings.");
    let changed = rig.run(&["note", "agent:scout", "Loud", "after", "lunch."]).await.ok();
    assert_eq!(changed.trim(), "Loud after lunch.");
    let json: serde_json::Value =
        serde_json::from_str(&rig.run(&["note", "agent:scout", "--json"]).await.ok()).unwrap();
    assert_eq!(
        (&json["note"], &json["nth"]),
        (&serde_json::json!("Loud after lunch."), &serde_json::json!(2))
    );

    // Words beside `--clear` are refused before anything is sent; alone, it clears the note.
    let refused = rig.run(&["note", "agent:scout", "more", "--clear"]).await;
    assert!(refused.code != 0 && refused.err.contains("takes no words"), "{}", refused.err);
    let cleared = rig.run(&["note", "agent:scout", "--clear"]).await.ok();
    assert_eq!(cleared.trim(), "cleared your private note on agent:scout");
    assert!(rig.run(&["note", "agent:scout"]).await.ok().starts_with("you keep no private note"));
    let again = rig.run(&["note", "agent:scout", "--clear"]).await.ok();
    assert_eq!(again.trim(), "you keep no private note on agent:scout");
    // A note on nothing that is a person or an agent is refused in a sentence.
    let refused = rig.run(&["note", "channel:orchard", "words"]).await;
    assert!(refused.code != 0 && refused.err.contains("a person or an agent"), "{}", refused.err);

    let told = rig.run(&["help", "note"]).await.ok();
    assert!(
        told.contains("only you see") && told.contains("notes:write") && told.contains("4,000"),
        "{told}"
    );
}
