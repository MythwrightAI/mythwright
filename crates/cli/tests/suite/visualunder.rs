//! A page's visual asked for from a terminal in a project with environments
//! (card 1162): made under the project's only one without naming it, under
//! the one `--environment` names, and refused, naming them, only where the
//! project has several and none is named.

use serde_json::Value;

use crate::Rig;

/// What each `std/visualise` of `project` runs under, as `processes --json` lists them.
async fn under(rig: &Rig, project: &str) -> Vec<String> {
    let listed: Value =
        serde_json::from_str(&rig.run(&["processes", "--all", "--project", project, "--json"]).await.ok())
            .unwrap();
    listed["instances"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|one| one["blueprint"].as_str().is_some_and(|name| name.starts_with("std/visualise")))
        .map(|one| one["environment"].as_str().unwrap_or_default().to_string())
        .collect()
}

#[tokio::test]
async fn a_simulation_asked_from_a_terminal_of_a_page_of_a_project_with_one_environment_is_made_under_it() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "BigLeagues"]).await.ok();
    // A simulation here is its agent's to make in one turn (`std/visualise`), as under its mode `agent` (card 1424).
    rig.run(&["project", "mode", "bigleagues", "agent"]).await.ok();
    rig.run(&["project", "environment", "bigleagues", "dev", "add"]).await.ok();
    let body = "# Patches\n\n## Win rates\n\nWin rates move with each patch.\n";
    rig.run(&["page", "make", "Patches", "--body", body, "--project", "bigleagues"]).await.ok();
    let asked = rig
        .run(&[
            "page",
            "visualise",
            "Patches",
            "--simulation",
            "--heading",
            "Win rates",
            "--changes",
            "Show it.",
        ])
        .await
        .ok();
    assert_eq!(asked.trim(), "v1 is being made, as visuals/patches-1.html in bigleagues");
    // Named as well, it is the same.
    let named = rig
        .run(&[
            "page",
            "visualise",
            "Patches",
            "--simulation",
            "--heading",
            "Win rates",
            "--environment",
            "dev",
        ])
        .await
        .ok();
    assert_eq!(named.trim(), "v2 is being made, as visuals/patches-2.html in bigleagues");
    assert_eq!(under(&rig, "bigleagues").await, ["dev", "dev"]);
}

#[tokio::test]
async fn a_visual_asked_from_a_terminal_in_a_project_with_several_environments_names_one_or_is_refused_naming_them()
 {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    // A simulation here is its agent's to make in one turn (`std/visualise`), as under its mode `agent` (card 1424).
    rig.run(&["project", "mode", "shop", "agent"]).await.ok();
    for name in ["dev", "prod"] {
        rig.run(&["project", "environment", "shop", name, "add"]).await.ok();
    }
    rig.run(&["page", "make", "Prices", "--body", "# Prices\n\nPrices rise.\n", "--project", "shop"])
        .await
        .ok();
    let refused = rig.run(&["page", "visualise", "Prices", "--simulation", "--heading", "Prices"]).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    assert!(
        refused.err.contains(
            "shop runs everything under one of its environments, and this names none: say one of dev, prod \
             (`--environment dev`)"
        ),
        "{}",
        refused.err
    );
    let picking = rig.run(&["page", "visualise", "Prices", "--pick"]).await;
    assert!(picking.err.contains("say one of dev, prod"), "{}", picking.err);
    let named = rig
        .run(&["page", "visualise", "Prices", "--simulation", "--heading", "Prices", "--environment", "prod"])
        .await
        .ok();
    assert_eq!(
        named.trim(),
        "v1 is being made, as visuals/prices-1.html in shop",
        "nothing kept of the refused"
    );
    assert_eq!(under(&rig, "shop").await, ["prod"]);
}
