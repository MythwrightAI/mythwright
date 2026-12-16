//! The first things to look at when something is wrong, from the terminal: how far the search index is, everything
//! read for it again, and what a service printed (a service that prints is read in `unsaid.rs`).

use crate::Rig;

#[tokio::test]
async fn the_search_index_is_said_and_read_again_and_a_service_that_printed_nothing_says_so() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();

    let index = rig.run(&["search", "--index"]).await.ok();
    assert!(index.starts_with("the search index is"), "{index}");
    let json = rig.run(&["search", "--index", "--json"]).await.ok();
    let status: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(
        status["phase"].is_string() && status["docs"].is_number(),
        "the owner is told its counts: {status}"
    );
    let begun = rig.run(&["search", "--reindex"]).await.ok();
    assert!(begun.contains("being read for search again") && begun.contains("search --index"), "{begun}");
    // A search answers meanwhile: what is found by its name is never in the index.
    let found = rig.run(&["search", "shop", "--kind", "project"]).await.ok();
    assert!(found.contains("Shop"), "{found}");

    let nothing = rig.run(&["services", "log", "nothing"]).await.ok();
    assert!(nothing.contains("nothing has printed nothing here"), "{nothing}");
    let tail = rig.run(&["services", "log", "nothing", "--tail", "many"]).await;
    assert!(tail.code != 0 && tail.err.contains("`--tail` is a number"), "{}", tail.err);
    let wrong = rig.run(&["services", "restart"]).await;
    assert!(wrong.code != 0 && wrong.err.contains("`services log <name>`"), "{}", wrong.err);
}
