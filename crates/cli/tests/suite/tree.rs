//! `tree <workspace>`: a workspace's tree printed as the panel draws it, and changed one operation at a time (card 865,
//! G3): a folder made, a group moved into it, a link put in and taken out; a wrong one refused in the daemon's sentence.

use crate::Rig;

#[tokio::test]
async fn tree_prints_a_workspace_as_it_is_arranged_and_changes_it_one_operation_at_a_time() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    rig.run(&["project", "create", "--bare", "Mill"]).await.ok();
    let listed = rig.run(&["workspace", "list", "--json"]).await.ok();
    let all: serde_json::Value = serde_json::from_str(&listed).unwrap();
    let at = all["workspaces"][0]["id"].as_str().unwrap().to_string();
    let first = rig.run(&["tree", &at]).await.ok();
    assert!(first.starts_with("project:shop\nproject:mill"), "{first}");
    let made = rig.run(&["tree", &at, "folder", "Making", "things"]).await.ok();
    assert!(made.contains("w1  Making things/"), "{made}");
    let moved = rig.run(&["tree", &at, "move", "project:shop", "--in", "w1"]).await.ok();
    assert!(moved.contains("w1  Making things/\n  project:shop"), "{moved}");
    let linked = rig.run(&["tree", &at, "link", "project:mill", "--in", "w1"]).await.ok();
    assert!(linked.contains("  link:project:mill"), "{linked}");
    let unlinked = rig.run(&["tree", &at, "unlink", "project:mill"]).await.ok();
    assert!(!unlinked.contains("link:"), "{unlinked}");
    let wrong = rig.run(&["tree", &at, "move", "w9"]).await;
    assert!(wrong.code != 0 && wrong.err.contains("`w9` is not in this tree."), "{}", wrong.err);
}
