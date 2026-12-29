//! A workspace's graph, as whoever does not open the workspace is answered (card 1872; decision 0012, D5 and D8): one
//! they are not shown as one nobody has, and one they are only shown with what they open of it alone.
//!
//! `Back Office` (`back-office`) is shown to Grace because she opens `yard` in it; `till`, beside it, and the
//! workspace's own pages she does not open. `The Vault` (`the-vault`) she is not shown.

use std::collections::BTreeSet;

use kernel::graph::Asked;
use kernel::{ErrorKind, Opens, Principal};

use crate::{Rig, ada, person};

fn opening(projects: &[&str], workspaces: &[&str]) -> Principal {
    let set = |of: &[&str]| of.iter().map(|one| one.to_string()).collect::<BTreeSet<_>>();
    Principal {
        opens: Opens::Only { projects: set(projects), workspaces: set(workspaces) },
        ..person("Grace", &["records", "projects:read"])
    }
}

async fn laid_out() -> Rig {
    let rig = Rig::new().await;
    for (workspace, id, projects) in
        [("Back Office", "back-office", vec!["Yard", "Till"]), ("The Vault", "the-vault", vec!["Shop"])]
    {
        assert_eq!(rig.studio.workspaces.create(workspace, &ada()).await.unwrap().id, id);
        for project in projects {
            rig.studio.projects.create_in(project, None, &ada(), true, Some(id)).await.unwrap();
        }
    }
    for (title, place) in [
        ("Shelves", (None, Some("yard"))),
        ("Takings", (None, Some("till"))),
        ("Wages", (Some("back-office"), None)),
        ("Merger", (Some("the-vault"), None)),
        ("Ledger", (None, Some("shop"))),
    ] {
        rig.topics.make(title, "", place, (None, false), &ada()).await.unwrap();
    }
    rig
}

/// What the pages in the graph are called, as `who` is answered it.
async fn pages(rig: &Rig, said: &str, who: &Principal) -> Vec<String> {
    let graph = rig.topics.graph(said, &Asked::default(), who).await.unwrap();
    let nodes = graph["nodes"].as_array().unwrap().iter();
    let mut titles: Vec<String> = nodes.map(|node| node["title"].as_str().unwrap().to_string()).collect();
    titles.sort();
    titles
}

#[tokio::test]
async fn the_graph_of_a_workspace_somebody_is_not_shown_is_refused_as_of_one_nobody_has() {
    let rig = laid_out().await;
    let grace = opening(&["yard"], &[]);
    let mut told = Vec::new();
    for said in ["the-vault", "The Vault", "the-attic", "The Attic"] {
        match rig.topics.graph(said, &Asked::default(), &grace).await {
            Err(refused)
                if (refused.kind, refused.message.as_str())
                    == (ErrorKind::NotFound, &format!("there is no workspace `{said}`")) => {}
            other => told.push(format!("{said}: {other:?}")),
        }
    }
    assert!(told.is_empty(), "{told:#?}");
}

#[tokio::test]
async fn the_graph_of_a_workspace_somebody_is_only_shown_holds_the_pages_of_the_projects_they_open_alone() {
    let rig = laid_out().await;
    for said in ["back-office", "Back Office"] {
        assert_eq!(pages(&rig, said, &opening(&["yard"], &[])).await, ["Shelves"]);
        assert_eq!(pages(&rig, said, &opening(&["yard"], &["back-office"])).await, ["Shelves", "Wages"]);
        assert_eq!(pages(&rig, said, &ada()).await, ["Shelves", "Takings", "Wages"]);
    }
    assert_eq!(pages(&rig, "The Vault", &opening(&["shop"], &["the-vault"])).await, ["Ledger", "Merger"]);
}
