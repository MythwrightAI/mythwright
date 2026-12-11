//! Groups chosen at the door, from the terminal (card 1065): `agent add
//! --group` puts a new agent in each group named, holding nothing else of
//! its own; and `invite --group` puts whoever accepts the invitation in
//! them, as they register.

use serde_json::Value;

use crate::{Rig, run_in, scratch};

/// Who is in the group called `name`, as the daemon lists it.
async fn members(rig: &Rig, name: &str) -> Value {
    let listed: Value = serde_json::from_str(&rig.run(&["api", "GET", "/api/groups"]).await.ok()).unwrap();
    let found = listed["groups"].as_array().unwrap().iter().find(|one| one["name"] == name).cloned();
    found.unwrap_or_else(|| panic!("{listed}"))["members"].clone()
}

#[tokio::test]
async fn agent_add_and_invite_put_who_comes_in_in_the_groups_said() {
    let rig = Rig::signed_in().await;
    rig.run(&["tier", "premium"]).await.ok();
    rig.run(&["group", "make", "reviewers", "--scope", "search"]).await.ok();
    rig.run(&["group", "make", "deploys", "--scope", "environments:secrets"]).await.ok();

    let added =
        rig.run(&["agent", "add", "checker", "--group", "reviewers", "--group", "deploys"]).await.ok();
    assert!(added.contains("It holds what its groups hold: reviewers, deploys"), "{added}");
    assert_eq!(members(&rig, "reviewers").await, serde_json::json!(["agent:checker"]));
    assert_eq!(members(&rig, "deploys").await, serde_json::json!(["agent:checker"]));

    // A group that is not there is refused, and the agent is not made.
    let refused = rig.run(&["agent", "add", "stray", "--group", "nowhere"]).await;
    assert_ne!(refused.code, 0, "{}", refused.out);
    assert!(refused.err.contains("there is no group `nowhere`"), "{}", refused.err);
    assert!(!rig.run(&["agent", "list"]).await.ok().contains("stray"));

    let invited = rig.run(&["invite", "nell@example.com", "--group", "reviewers"]).await.ok();
    let code = invited.lines().next().unwrap().trim_start_matches("invitation code: ").to_string();
    assert_eq!(
        members(&rig, "reviewers").await,
        serde_json::json!(["agent:checker"]),
        "not until it is accepted"
    );
    let home = scratch("nell-doored");
    let registered = [
        "register",
        "--email",
        "nell@example.com",
        "--name",
        "Nell",
        "--password",
        "correct horse",
        "--invite",
    ];
    run_in(&home, &rig.url, &[], &[&registered[..], &[code.as_str()]].concat()).await.ok();
    let reviewers = members(&rig, "reviewers").await;
    let theirs: Vec<&str> = reviewers.as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(theirs.len() == 2 && theirs.contains(&"agent:checker"), "{reviewers}");
    assert!(theirs.iter().any(|one| one.starts_with("user:")), "{reviewers}");
}
