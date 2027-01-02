//! A new project's first steps from the command line (card 1422): `project
//! brief`, `project team <project> propose|apply` and `project build`, each
//! asked of the daemon's route for it, as the bot and the API ask the same.

use crate::Rig;

#[tokio::test]
async fn a_project_is_begun_from_a_brief_given_its_team_and_started_building_from_the_command_line() {
    let rig = Rig::signed_in().await;
    let begun = rig.run(&["project", "brief", "Shop", "--brief", "A shop that sells shelves."]).await.ok();
    assert!(begun.contains("begun from its brief: shop"), "{begun}");
    let team =
        "kind = \"team\"\nname = \"shop\"\n\n[[agents]]\ntitle = \"builder\"\ncount = 1\nrole = \"worker\"\n";
    std::fs::write(rig.project("shop").join("team.toml"), team).unwrap();
    let proposed = rig.run(&["project", "team", "shop", "propose", "team.toml"]).await.ok();
    assert!(proposed.contains("nothing changes until"), "{proposed}");
    let listed = rig.run(&["record", "list", "shop", "agents"]).await;
    assert_ne!(listed.code, 0, "a proposal changes nothing: {}", listed.out);
    let applied = rig.run(&["project", "team", "shop", "apply"]).await.ok();
    assert!(applied.contains("applied: its team file is at version"), "{applied}");
    let listed = rig.run(&["record", "list", "shop", "agents"]).await.ok();
    assert!(listed.contains("builder"), "{listed}");
    rig.run(&["board", "add", "shop", "Shelves", "--body", "What it is for."]).await.ok();
    let built = rig.run(&["project", "build", "shop"]).await.ok();
    assert!(built.contains("1 moved to be worked, 0 waiting"), "{built}");
    // A flag the step does not read is refused before anything is sent.
    let refused = rig.run(&["project", "build", "shop", "--brief", "x"]).await;
    assert!(refused.err.contains("takes no `--brief`"), "{}", refused.err);
}

#[tokio::test]
async fn a_project_key_needs_agents_write_to_apply_the_team() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "brief", "Shop"]).await.ok();
    let team = "[[agents]]\ntitle = \"builder\"\ncount = 2\nholds = [\"projects\"]\nrole = \"worker\"\n";
    std::fs::write(rig.project("shop").join("team.toml"), team).unwrap();
    rig.run(&["project", "team", "shop", "propose", "team.toml"]).await.ok();
    let agents = rig.run(&["agent", "list", "--json"]).await.ok();
    let narrow = rig.run(&["key", "narrow", "--scope", "projects"]).await.ok();
    let apply = |token| ["project", "team", "shop", "apply", "--token", token];
    let refused = rig.run(&apply(narrow.lines().next().unwrap())).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("agents:write"), "{}", refused.err);
    assert_ne!(rig.run(&["record", "list", "shop", "agents"]).await.code, 0);
    let limited = rig.run(&["key", "editor", "--scope", "projects", "--scope", "agents:write"]).await.ok();
    let refused = rig.run(&apply(limited.lines().next().unwrap())).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("`shell`") && refused.err.contains("`fleet`"), "{}", refused.err);
    assert_ne!(rig.run(&["record", "list", "shop", "agents"]).await.code, 0);
    assert_eq!(rig.run(&["agent", "list", "--json"]).await.ok(), agents);
    let all = rig.run(&["processes", "--all", "--project", "shop", "--json"]).await.ok();
    let processes: serde_json::Value = serde_json::from_str(&all).unwrap();
    assert!(
        processes["instances"]
            .as_array()
            .unwrap()
            .iter()
            .all(|one| { !one["blueprint"].as_str().unwrap().starts_with("std/fleet") }),
        "{all}"
    );
    let mut args = vec!["key", "builder"];
    for scope in [
        "projects",
        "channels",
        "board",
        "records",
        "search",
        "blueprints",
        "agents",
        "fleet",
        "shell",
        "emit",
        "inbox",
    ] {
        args.extend(["--scope", scope]);
    }
    let allowed = rig.run(&args).await.ok();
    let applied = rig.run(&apply(allowed.lines().next().unwrap())).await.ok();
    assert!(applied.contains("applied: its team file is at version"), "{applied}");
    assert!(rig.run(&["record", "list", "shop", "agents"]).await.ok().contains("builder"));
}

#[tokio::test]
async fn interview_permissions_from_the_terminal_allow_only_the_shipped_pair_on_projects_begin() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "brief", "Shop"]).await.ok();
    let made = rig.run(&["key", "starter", "--scope", "projects:begin"]).await.ok();
    let token = made.lines().next().unwrap();
    let refused =
        rig.run(&["project", "interview", "shop", "--blueprint", "std/board", "--token", token]).await;
    assert_ne!(refused.code, 0);
    assert!(refused.err.contains("run:std/board"), "{}", refused.err);
    rig.run(&["apply", "std/guided", "--project", "shop", "--key", "seed", "--param", "project=shop"])
        .await
        .ok();
    rig.run(&["record", "add", "shop", "steps", "title=Purpose", "rounds=1"]).await.ok();
    let args = ["project", "interview", "shop", "--token", token];
    assert!(rig.run(&args).await.ok().contains("begun, as you"));
    assert!(rig.run(&args).await.ok().contains("begun already"));
    crate::soon("the interview's gate", async {
        loop {
            let said = rig.run(&["read", "shop", "--json"]).await.ok();
            if said.contains("Purpose") && said.contains("```decide") {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
}
