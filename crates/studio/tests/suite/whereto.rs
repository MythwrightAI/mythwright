//! Where a page or a project is to be made or moved, as whoever asks may say it (`studio::whereto`): a project they do
//! not open and a workspace they are not shown are answered as one nobody has, status and words; a workspace they are
//! only shown is refused in words of what was to go there; and where nobody says, the same is asked of where it would
//! go. What a channel is told is in the suite of `channelled`, whose routes ask for one.

use std::collections::BTreeSet;

use kernel::{ErrorKind, Opens, Principal};
use studio::Belongs;
use studio::whereto::{Goes, opened};

use crate::{Rig, ada};

type Answered = Result<Option<String>, (ErrorKind, String)>;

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

/// `front`, the usual workspace, with nothing in it; `back-office` with the project `yard`; and `the-vault` with `shop`.
async fn laid_out() -> Rig {
    let rig = Rig::new().await;
    for (workspace, project) in [("Front", None), ("Back Office", Some("Yard")), ("The Vault", Some("Shop"))]
    {
        let made = rig.studio.workspaces.create(workspace, &ada()).await.unwrap();
        if let Some(project) = project {
            rig.studio.projects.create_in(project, None, &ada(), true, Some(&made.id)).await.unwrap();
        }
    }
    rig
}

async fn asked(rig: &Rig, goes: Goes, belongs: Belongs<'_>, who: &Principal) -> Answered {
    opened(&rig.studio, goes, belongs, who).await.map_err(|refused| (refused.kind, refused.message))
}

fn nowhere(kind: &str, said: &str) -> Answered {
    Err((ErrorKind::NotFound, format!("there is no {kind} `{said}`")))
}

#[tokio::test]
async fn a_hidden_place_is_answered_as_one_nobody_has_whatever_was_to_go_there() {
    let rig = laid_out().await;
    let grace = grace(&["yard"], &["front"]);
    for goes in [Goes::Channel, Goes::Page, Goes::Project] {
        for said in ["shop", "attic"] {
            assert_eq!(asked(&rig, goes, Belongs::Project(said), &grace).await, nowhere("project", said));
        }
        for said in ["the-vault", "The Vault", "attic", "The Attic"] {
            assert_eq!(asked(&rig, goes, Belongs::Workspace(said), &grace).await, nowhere("workspace", said));
        }
    }
}

#[tokio::test]
async fn a_workspace_that_is_only_shown_is_refused_in_words_of_what_was_to_go_there() {
    let rig = laid_out().await;
    let grace = grace(&["yard"], &["front"]);
    for (goes, own, instead) in [
        (Goes::Channel, "own channels", "say a `project` of it"),
        (Goes::Page, "own pages", "say a `project` of it"),
        (Goes::Project, "make projects", "say a `workspace` you are one of the people of"),
    ] {
        for said in ["back-office", "Back Office"] {
            let (kind, words) = asked(&rig, goes, Belongs::Workspace(said), &grace).await.unwrap_err();
            assert_eq!(kind, ErrorKind::Denied, "{words}");
            let shown = format!("you open a project of the workspace `{said}` and not the workspace itself");
            assert!(words.starts_with(&shown), "{words}");
            assert!(words.contains(own) && words.contains(instead), "{words}");
        }
    }
}

#[tokio::test]
async fn with_nothing_said_the_usual_workspace_is_asked_and_a_refusal_does_not_say_which_it_is() {
    let rig = laid_out().await;
    for goes in [Goes::Channel, Goes::Page, Goes::Project] {
        for who in [ada(), grace(&[], &["front"])] {
            assert_eq!(asked(&rig, goes, Belongs::Nothing, &who).await, Ok(Some("front".into())));
        }
        let (kind, words) = asked(&rig, goes, Belongs::Nothing, &grace(&["yard"], &[])).await.unwrap_err();
        assert_eq!(kind, ErrorKind::Denied, "{words}");
        assert!(words.contains("`workspace` that you do") && !words.contains("ront"), "{words}");
    }
    // A factory with no workspace yet asks nothing.
    let bare = Rig::new().await;
    assert_eq!(asked(&bare, Goes::Page, Belongs::Nothing, &grace(&[], &[])).await, Ok(None));
}

#[tokio::test]
async fn a_place_that_is_opened_is_answered_by_its_id() {
    let rig = laid_out().await;
    for goes in [Goes::Page, Goes::Project] {
        for who in [ada(), grace(&["yard"], &["front"])] {
            assert_eq!(asked(&rig, goes, Belongs::Project("yard"), &who).await, Ok(Some("yard".into())));
            for said in ["front", "Front"] {
                assert_eq!(asked(&rig, goes, Belongs::Workspace(said), &who).await, Ok(Some("front".into())));
            }
        }
        assert_eq!(asked(&rig, goes, Belongs::Project("shop"), &ada()).await, Ok(Some("shop".into())));
        let vault = asked(&rig, goes, Belongs::Workspace("The Vault"), &ada()).await;
        assert_eq!(vault, Ok(Some("the-vault".into())));
    }
}
