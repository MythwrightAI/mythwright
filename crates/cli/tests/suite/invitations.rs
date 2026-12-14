//! A channel's invitations from a terminal (card 278): `channel invite` makes an invitation to register that brings
//! whoever registers into the channel, or adds a person with an account as the channel says; `channel invitations`
//! says how they go, changes it and lists those that wait; `inbox` lists the line that asks, and `inbox accept` and
//! `inbox decline` answer it; `channel uninvite` withdraws one.

use crate::{Rig, run_in, scratch};

#[tokio::test]
async fn a_channels_invitations_are_made_listed_answered_and_withdrawn_from_a_terminal() {
    let rig = Rig::signed_in().await;
    rig.run(&["tier", "premium"]).await.ok();
    rig.run(&["channel", "create", "orchard"]).await.ok();
    let said = rig.run(&["channel", "invitations", "orchard"]).await.ok();
    assert!(said.contains("a person added is added straight away; no invitation waits"), "{said}");

    // An invitation to register made from the channel: Nell is in it once she registers, and told so.
    let invited = rig.run(&["channel", "invite", "orchard", "--email", "nell@example.com"]).await.ok();
    assert!(invited.contains("are added to #orchard or asked to join it"), "{invited}");
    let code = invited.lines().next().unwrap().trim_start_matches("invitation code: ").to_string();
    let home = scratch("nell-invited");
    let nell = async |args: &[&str]| run_in(&home, &rig.url, &[], args).await;
    let registered =
        ["register", "--email", "nell@example.com", "--name", "Nell", "--password", "correct horse"];
    nell(&[&registered[..], &["--invite", &code]].concat()).await.ok();
    let listed = nell(&["inbox"]).await.ok();
    assert!(listed.contains("added you to #orchard"), "{listed}");

    // A channel that asks first: added, Nell is invited, and joins once she accepts from her inbox.
    rig.run(&["channel", "create", "porch"]).await.ok();
    let set = rig.run(&["channel", "invitations", "porch", "asked"]).await.ok();
    assert!(set.contains("a person added to #porch is asked first from now"), "{set}");
    let added = rig.run(&["channel", "add", "porch", "Nell"]).await.ok();
    assert!(added.contains("Nell is invited to #porch, which asks first"), "{added}");
    let waiting = rig.run(&["channel", "invitations", "porch"]).await.ok();
    assert!(waiting.contains("asked first") && waiting.contains("Nell, invited by"), "{waiting}");
    let listed = nell(&["inbox"]).await.ok();
    let line =
        listed.lines().find(|line| line.contains("invited you to #porch")).expect("the line that asks");
    assert!(line.contains("inbox accept"), "{line}");
    let id =
        line.split_whitespace().find(|word| word.starts_with("inb_")).unwrap_or_else(|| panic!("{listed}"));
    let accepted = nell(&["inbox", "accept", id]).await.ok();
    assert_eq!(accepted.trim(), "you are in #porch now");
    let again = nell(&["inbox", "decline", id]).await;
    assert_ne!(again.code, 0);
    assert!(again.err.contains("is no longer waiting"), "{}", again.err);

    // Invited and withdrawn: another channel, and the invitation is no more.
    rig.run(&["channel", "create", "attic"]).await.ok();
    rig.run(&["channel", "invitations", "attic", "asked"]).await.ok();
    rig.run(&["channel", "invite", "attic", "Nell"]).await.ok();
    let waiting = rig.run(&["channel", "invitations", "attic"]).await.ok();
    let invitation = waiting.lines().last().unwrap().split_whitespace().next().unwrap().to_string();
    let gone = rig.run(&["channel", "uninvite", &invitation]).await.ok();
    assert_eq!(gone.trim(), "the invitation of Nell to #attic is withdrawn");
    let refused = nell(&["inbox", "accept", &invitation]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("it was withdrawn"), "{}", refused.err);
    let wrong = rig.run(&["channel", "invitations", "attic", "maybe"]).await;
    assert_ne!(wrong.code, 0);
}

#[tokio::test]
async fn an_invitation_to_register_is_listed_with_its_channel_and_has_the_channel_taken_from_it_from_a_terminal()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["tier", "premium"]).await.ok();
    rig.run(&["channel", "create", "orchard"]).await.ok();
    rig.run(&["channel", "invite", "orchard", "--email", "nell@example.com"]).await.ok();
    let waiting = rig.run(&["channel", "invitations", "orchard"]).await.ok();
    let line = waiting.lines().find(|line| line.contains("nell@example.com, to register")).expect("listed");
    let id = line.split_whitespace().next().unwrap().to_string();
    assert!(id.starts_with("rinv_") && !waiting.contains("inv_ "), "{waiting}");
    let refused = rig.run(&["channel", "uninvite", &id]).await;
    assert_ne!(refused.code, 0);
    let gone = rig.run(&["channel", "uninvite", &id, "orchard"]).await.ok();
    assert_eq!(gone.trim(), format!("the invitation to register {id} named nothing else, and is withdrawn"));
    let waiting = rig.run(&["channel", "invitations", "orchard"]).await.ok();
    assert!(waiting.contains("no invitation waits"), "{waiting}");
}
