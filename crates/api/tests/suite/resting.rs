//! A factory at rest wakes for nothing it need not (card 956): what follows files is told of them by the system and
//! looks at none on a timer, so that an idle daemon is not woken once a second for each thing that follows folders it
//! has none of yet. Measured whole, with a page open, by the classic client's `scripts/restrate.mjs` against `build-budget.toml`.

use serde_json::json;

use crate::{Rig, soon};

/// A factory given its workspace (the application project's parts followed as files), with a project and its board,
/// has nothing of its watch looking at files on a timer. Before this was so, each follower of no folders yet (the
/// application project's parts, a project's files) looked at nothing once a second, and the resource types' follower
/// looked once a second for a folder of types that a factory with no type has not got: a factory at rest woke five
/// or six times a second for them.
#[tokio::test]
async fn a_factory_at_rest_looks_at_no_file_on_a_timer() {
    // A new factory as a person's first start makes it: its owner, and the workspace it is given.
    let mut rig = Rig::with("resting", |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    let watch = rig.node().app.hosting.watch();
    // Both that follow the application project's own folder are following it: its parts, and its types, which have
    // no folder of their own yet.
    let top = rig.node().app.shaped.folder().expect("the factory was given its application project");
    assert!(!top.join("types").exists());
    soon("the application project followed by its parts and its types", async {
        while watch.followers(&top) < 2 {
            tokio::task::yield_now().await;
        }
    })
    .await;
    // Where this system will not say that files changed (its limit used up by the tests beside this one), looking
    // is what is asked for, and is not what is held here.
    if let Some(problem) = watch.problem() {
        eprintln!("not held: {problem}");
        return;
    }
    assert_eq!(watch.looking(), 0, "something follows files by looking at them on a timer");
}
