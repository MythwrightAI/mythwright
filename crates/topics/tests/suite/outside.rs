//! Nobody makes a page in a project or a workspace they do not open, or moves one into it, and nobody learns there that
//! it exists (card 1854; decision 0012, D1 and D8).
//!
//! Three workspaces: Ada's, the usual one, which Grace is one of the people of; `Back Office` (`back-office`), which she
//! is only shown, because the project `yard` is in it and she opens that; and `The Vault` (`the-vault`), with the
//! project `shop`, which she is not shown at all.

use std::collections::BTreeSet;

use kernel::{ErrorKind, Opens, Principal};
use serde_json::{Value, json};

use crate::{Rig, ada, person};

const USUAL: &str = "ada-s-workspace";

/// Where a page is said to go: a workspace, a project.
type Said<'a> = (Option<&'a str>, Option<&'a str>);

/// The hidden places, each beside one nobody has: by a project's id, a workspace's id and its name.
const HIDDEN: [(&str, [&str; 2]); 3] = [
    ("project", ["shop", "attic"]),
    ("workspace", ["the-vault", "attic"]),
    ("workspace", ["The Vault", "The Attic"]),
];

fn said<'a>(kind: &str, place: &'a str) -> Said<'a> {
    match kind {
        "project" => (None, Some(place)),
        _ => (Some(place), None),
    }
}

fn opening(projects: &[&str], workspaces: &[&str]) -> Principal {
    let set = |of: &[&str]| of.iter().map(|one| one.to_string()).collect::<BTreeSet<_>>();
    Principal {
        opens: Opens::Only { projects: set(projects), workspaces: set(workspaces) },
        ..person("Grace", &["records", "projects:read"])
    }
}

fn grace() -> Principal {
    opening(&["yard"], &[USUAL])
}

async fn laid_out() -> Rig {
    let rig = Rig::new().await;
    for (workspace, id, project) in
        [("Back Office", "back-office", "Yard"), ("The Vault", "the-vault", "Shop")]
    {
        assert_eq!(rig.studio.workspaces.create(workspace, &ada()).await.unwrap().id, id);
        rig.studio.projects.create_in(project, None, &ada(), true, Some(id)).await.unwrap();
    }
    assert_eq!(rig.studio.workspaces.usual().await.unwrap().as_deref(), Some(USUAL));
    for (title, place) in [("Ledger", (None, Some("shop"))), ("Notes", (None, Some("yard")))] {
        rig.topics.make(title, "", place, (None, false), &ada()).await.unwrap();
    }
    rig.topics.make_under("Hers", "", "Notes", (None, false), &ada()).await.unwrap();
    rig
}

/// Every page as it stands, its place, number and position with it, and each event there is: but for the lines the
/// keeper of histories writes after what they tell of, which may be of what was laid out.
async fn all(rig: &Rig) -> (Vec<Value>, Vec<String>) {
    let events = rig.events("**").await;
    let said = events.into_iter().filter(|event| event.topic != "collection.history");
    let said = said.map(|event| format!("{} {}", event.topic, event.data)).collect();
    (rig.topics.list(&ada()).await.unwrap(), said)
}

/// How `who` is refused as they make a page there, and as they move theirs there.
async fn refused(rig: &Rig, place: Said<'_>, who: &Principal) -> [(ErrorKind, String); 2] {
    let made = rig.topics.make("Sloe", "her words", place, (None, false), who).await.unwrap_err();
    let moved = rig.topics.place("Hers", place, who).await.unwrap_err();
    [made, moved].map(|refused| (refused.kind, refused.message))
}

#[tokio::test]
async fn a_page_made_in_or_moved_to_a_place_that_is_not_opened_is_refused_as_for_a_name_nobody_has() {
    let rig = laid_out().await;
    let was = all(&rig).await;
    for (kind, [hidden, missing]) in HIDDEN {
        for place in [hidden, missing] {
            let nowhere = (ErrorKind::NotFound, format!("there is no {kind} `{place}`"));
            assert_eq!(refused(&rig, said(kind, place), &grace()).await, [nowhere.clone(), nowhere]);
        }
    }
    assert_eq!(all(&rig).await, was, "nothing is made, moved, renumbered or said");
}

#[tokio::test]
async fn a_page_made_in_or_moved_to_a_workspace_that_is_only_shown_is_refused_plainly() {
    let rig = laid_out().await;
    let was = all(&rig).await;
    for place in ["back-office", "Back Office"] {
        for (kind, words) in refused(&rig, (Some(place), None), &grace()).await {
            assert_eq!(kind, ErrorKind::Denied, "{words}");
            assert!(words.contains(&format!("a project of the workspace `{place}`")), "{words}");
            assert!(words.contains("own pages") && words.contains("say a `project`"), "{words}");
        }
    }
    assert_eq!(all(&rig).await, was);
}

#[tokio::test]
async fn with_no_place_said_whoever_does_not_open_the_usual_workspace_is_told_to_say_one_and_not_which_it_is()
{
    let rig = laid_out().await;
    let was = all(&rig).await;
    let who = opening(&["yard"], &[]);
    for place in [(None, None), (Some(""), Some(""))] {
        let refused = rig.topics.make("Sloe", "", place, (None, false), &who).await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Denied, "{}", refused.message);
        assert!(
            refused.message.contains("this page would go to a place you do not open"),
            "{}",
            refused.message
        );
        assert!(!refused.message.to_lowercase().contains("ada"), "{}", refused.message);
    }
    assert_eq!(all(&rig).await, was);
    // With the project they open they make it as always.
    rig.topics.make("Sloe", "", (None, Some("yard")), (None, false), &who).await.unwrap();
}

#[tokio::test]
async fn in_a_place_that_is_opened_a_page_is_made_and_moved_as_it_always_was() {
    let rig = laid_out().await;
    let open: [(Said<'_>, Value, Value); 4] = [
        ((None, Some("yard")), Value::Null, json!("yard")),
        ((Some(USUAL), None), json!(USUAL), Value::Null),
        ((Some("Ada's workspace"), None), json!(USUAL), Value::Null),
        ((None, None), json!(USUAL), Value::Null),
    ];
    let hidden: [(Said<'_>, Value, Value); 3] = [
        ((None, Some("shop")), Value::Null, json!("shop")),
        ((Some("Back Office"), None), json!("back-office"), Value::Null),
        ((Some("the-vault"), None), json!("the-vault"), Value::Null),
    ];
    for (who, places) in [(grace(), open.to_vec()), (ada(), [open.to_vec(), hidden.to_vec()].concat())] {
        for (place, workspace, project) in places {
            let made = rig.topics.make("Plans", "", place, (None, false), &who).await.unwrap();
            assert_eq!(
                (&made["data"]["workspace"], &made["data"]["project"]),
                (&workspace, &project),
                "{made}"
            );
            if place == (None, None) {
                continue;
            }
            // From where the last one left it, and asked again where it is already.
            let moved =
                rig.topics.make("Moved", "", (None, Some("yard")), (None, false), &who).await.unwrap();
            let id = moved["id"].as_str().unwrap();
            for _ in 0..2 {
                let moved = rig.topics.place(id, place, &who).await.unwrap();
                assert_eq!(
                    (&moved["data"]["workspace"], &moved["data"]["project"]),
                    (&workspace, &project),
                    "{moved}"
                );
            }
        }
    }
}
