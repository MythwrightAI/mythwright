//! Which blueprints an agent's slot activates, said from the terminal
//! (card 1204): `--activates` of `agent add` and `agent set`, and what
//! `agent list` says of each.

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_an_agent_activates_is_said_as_it_is_added_and_set_and_listed_with_the_usual_spelled_out() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let added = rig.run(&["agent", "add", "helper", "--project", "shop", "--activates", "none"]).await.ok();
    assert!(added.contains("It activates nothing"), "{added}");
    let listed = rig.run(&["agent", "list"]).await.ok();
    assert!(listed.contains("activates nothing"), "{listed}");

    let set = rig.run(&["agent", "set", "helper", "--activates", "usual"]).await.ok();
    assert!(set.contains("It activates std/agent-reactions, the usual"), "{set}");
    let listed = rig.run(&["agent", "list"]).await.ok();
    assert!(listed.contains("activates std/agent-reactions, the usual"), "{listed}");
    let listed = rig.run(&["agent", "list", "--json"]).await.ok();
    assert!(listed.contains("\"blueprint\": \"std/agent-reactions\""), "{listed}");

    // Refused in the daemon's words, and of nobody.
    let refused = rig.run(&["agent", "set", "helper", "--activates", "none,usual"]).await;
    assert!(refused.code != 0 && refused.err.contains("say `none` alone"), "{}", refused.err);
    let refused = rig.run(&["agent", "set", "nobody", "--activates", "none"]).await;
    assert!(
        refused.code != 0 && refused.err.contains("there is no agent called `nobody`"),
        "{}",
        refused.err
    );
}
