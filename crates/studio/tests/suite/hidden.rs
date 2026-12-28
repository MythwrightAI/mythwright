//! A workspace as whoever asks for it by its id or its name is answered (`Workspaces::asked`; decision 0012, D8): one
//! they are not shown as one nobody has, in the word it was asked by, so that neither the refusal nor the id in it says
//! it is there; one they are only shown with the projects they open and nothing of its own; and one they open whole.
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
