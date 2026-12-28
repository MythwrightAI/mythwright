//! A workspace as whoever asks for it by its id or its name is answered (`Workspaces::asked`; decision 0012, D8): one
//! they are not shown as one nobody has, in the word it was asked by, so that neither the refusal nor the id in it says
//! it is there; one they are only shown with the projects they open and nothing of its own; and one they open whole. Who
//! may change one (`Workspaces::asked_to_change`), and what is said of a name that one of them has already.
//!
//! Three workspaces: `Front`, which Grace is one of the people of; `Back Office` (`back-office`), which she is only
//! shown, because she opens `yard` there and not `till`; and `The Vault` (`the-vault`), which she is not shown.

use std::collections::BTreeSet;

use kernel::{ErrorKind, Opens, Principal};

use crate::{Rig, ada};

/// Somebody who opens these projects, and is one of the people of these workspaces.
fn grace(projects: &[&str], workspaces: &[&str]) -> Principal {
    let set = |of: &[&str]| of.iter().map(|one| one.to_string()).collect::<BTreeSet<_>>();
    Principal {
        id: "grace".into(),
        name: "Grace".into(),
        opens: Opens::Only { projects: set(projects), workspaces: set(workspaces) },
        ..ada()
    }
}

async fn laid_out() -> Rig {
    let rig = Rig::new().await;
    for (workspace, id, projects) in [
        ("Front", "front", vec!["Mill"]),
        ("Back Office", "back-office", vec!["Yard", "Till"]),
        ("The Vault", "the-vault", vec!["Shop"]),
    ] {
        assert_eq!(rig.studio.workspaces.create(workspace, &ada()).await.unwrap().id, id);
        for project in projects {
            rig.studio.projects.create_in(project, None, &ada(), true, Some(id)).await.unwrap();
        }
        let own = rig.studio.channels.create(&format!("{id}-talk"), None, "", &ada()).await.unwrap();
        let there = studio::Belongs::Workspace(id);
        rig.studio.workspaces.place_channel(&own.id, there, &ada()).await.unwrap();
    }
    rig
}

#[tokio::test]
async fn a_workspace_somebody_is_not_shown_is_answered_as_one_nobody_has_in_the_word_it_was_asked_by() {
    let rig = laid_out().await;
    let grace = grace(&["mill", "yard"], &["front"]);
    for said in ["the-vault", "The Vault", "THE VAULT", "the-attic", "The Attic", "THE ATTIC"] {
        let refused = rig.studio.workspaces.asked(said, &grace).await.unwrap_err();
        assert_eq!(
            (refused.kind, refused.message),
            (ErrorKind::NotFound, format!("there is no workspace `{said}`"))
        );
    }
}

#[tokio::test]
async fn a_workspace_somebody_is_shown_is_answered_with_what_they_open_of_it_and_whole_to_who_opens_it() {
    let rig = laid_out().await;
    let only_shown = grace(&["mill", "yard"], &["front"]);
    let named = grace(&["yard"], &["back-office"]);
    for said in ["back-office", "Back Office"] {
        let asked = async |who: &Principal| {
            let found = rig.studio.workspaces.asked(said, who).await.unwrap();
            assert_eq!(found.id, "back-office");
            (found.projects, found.channels.len())
        };
        assert_eq!(asked(&only_shown).await, (vec!["yard".to_string()], 0));
        assert_eq!(
            asked(&named).await,
            (vec!["yard".to_string()], 1),
            "one of its people, by the projects named"
        );
        assert_eq!(asked(&ada()).await, (vec!["till".to_string(), "yard".to_string()], 1));
    }
    let vault = rig.studio.workspaces.asked("The Vault", &grace(&[], &["the-vault"])).await.unwrap();
    assert_eq!((vault.id.as_str(), vault.projects.len(), vault.channels.len()), ("the-vault", 0, 1));
}

#[tokio::test]
async fn a_workspace_is_changed_by_its_people_and_whoever_is_only_shown_it_is_told_to_ask_one_of_them() {
    let rig = laid_out().await;
    let workspaces = &rig.studio.workspaces;
    let only_shown = grace(&["mill", "yard"], &["front"]);
    for said in ["back-office", "Back Office"] {
        let refused = workspaces.asked_to_change(said, &only_shown).await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Denied, "{refused}");
        let shown = format!("you open a project of the workspace `{said}` and not the workspace itself");
        assert!(refused.message.starts_with(&shown), "{refused}");
        assert!(refused.message.contains("ask one of its people to let you in"), "{refused}");
        for who in [grace(&["yard"], &["back-office"]), grace(&[], &["back-office"]), ada()] {
            assert_eq!(workspaces.asked_to_change(said, &who).await.unwrap().id, "back-office");
        }
    }
    // One they are not shown is not there for this either.
    for said in ["the-vault", "The Vault", "the-attic", "The Attic"] {
        let refused = workspaces.asked_to_change(said, &only_shown).await.unwrap_err();
        assert_eq!(
            (refused.kind, refused.message),
            (ErrorKind::NotFound, format!("there is no workspace `{said}`"))
        );
    }
}

#[tokio::test]
async fn a_name_a_hidden_workspace_has_is_said_to_be_taken_and_never_what_that_one_is_called() {
    let rig = laid_out().await;
    let workspaces = &rig.studio.workspaces;
    // Called something else since it was made: its id is a word it is no longer called by.
    workspaces.rename("the-vault", "Night Desk", &ada()).await.unwrap();
    let stands = async || (workspaces.list().await.unwrap(), rig.events("workspace.*").await.len());
    let was = stands().await;
    // As somebody who asks is answered for making one called `said`, and for calling `front` so.
    let refused = async |said: &str, who: &Principal| {
        let made = workspaces.create(said, who).await.unwrap_err();
        let renamed = workspaces.rename("front", said, who).await.unwrap_err();
        for refused in [&made, &renamed] {
            assert_eq!(refused.kind, ErrorKind::Conflict, "{said}: {refused}");
        }
        [made.message, renamed.message]
    };

    let outside = grace(&["mill", "yard"], &["front"]);
    for said in ["Night Desk", "night-desk", "NIGHT  DESK!", "the-vault", "The Vault", " the vault "] {
        let taken = format!("`{}` is taken: call this one something else", said.trim());
        assert_eq!(refused(said, &outside).await, [taken.clone(), taken]);
    }
    // Whoever is shown it is told which it is, as they always were: one who is only shown it, its people, and Ada.
    let named = grace(&["mill"], &["front", "the-vault"]);
    for (who, said, called) in [
        (&outside, "back office", "Back Office"),
        (&outside, "back-office", "Back Office"),
        (&named, "night desk", "Night Desk"),
        (&named, "The Vault", "Night Desk"),
        (&ada(), "night desk", "Night Desk"),
        (&ada(), "The Vault", "Night Desk"),
    ] {
        let whole = format!(
            "there is already a workspace called `{called}`, and two would read the same: call this one something \
             other than `{said}`"
        );
        assert_eq!(refused(said, who).await, [whole.clone(), whole]);
    }
    assert_eq!(stands().await, was, "nothing is made or renamed, and nothing said");

    // A name nobody has is anybody's to give.
    assert_eq!(workspaces.create("The Attic", &outside).await.unwrap().id, "the-attic");
    assert_eq!(workspaces.rename("front", "Shop Front", &outside).await.unwrap().name, "Shop Front");
}
