//! `storage` (card 1629, decision 0053): what each project takes on disk in plain words, counted first where
//! nothing was counted, and the factory's settings of its counts, as the real program says them.

use serde_json::Value;

use crate::Rig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn storage_counts_first_where_nothing_was_counted_and_says_each_part_in_plain_words() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "shop"]).await.ok();
    let said = rig.run(&["storage"]).await.ok();
    assert!(said.starts_with("Counted just now, in "), "{said}");
    for words in ["shop: ", "Your files", "Media", "Versions", "Can likely be made again", "The Trash"] {
        assert!(said.contains(words), "`{words}` in: {said}");
    }
    // Its journal named for what it is, or, kept in the factory's own (as one way of keeping them has it), said so.
    assert!(
        said.contains("records, pages and what happened")
            && !said.contains("kept in the factory's own journal")
            || said.contains("(its records, pages and what happened are kept in the factory's own journal"),
        "its journal named for what it is: {said}"
    );
    assert!(said.contains("The factory's own: "), "the owner manages the factory: {said}");
    assert!(said.contains("The disk at "), "{said}");

    // Every figure ends in the same column, so that they can be read down.
    let ends: std::collections::BTreeSet<usize> =
        said.lines().filter(|line| line.starts_with("  ")).map(|line| line.chars().count()).collect();
    assert_eq!(ends.len(), 1, "the figures end in one column: {said}");

    // Asked again at once, the count is the one there was: nothing walks.
    let again = rig.run(&["storage", "count", "shop"]).await.ok();
    assert!(again.starts_with("Counted just now"), "{again}");
    assert!(!again.contains("The factory's own"), "narrowed to the project: {again}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn storage_json_is_what_the_route_answers() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "shop"]).await.ok();
    let said: Value = serde_json::from_str(&rig.run(&["storage", "--json"]).await.ok()).unwrap();
    let shop = said["projects"].as_array().unwrap().iter().find(|one| one["id"] == "shop").unwrap();
    let parts: Vec<&str> =
        shop["parts"].as_array().unwrap().iter().map(|one| one["part"].as_str().unwrap()).collect();
    assert_eq!(parts, ["files", "media", "versions", "made_again", "trash"]);
    assert!(said["counted"]["ended"].as_i64().is_some(), "{said}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn storage_counting_says_its_settings_defaults_and_changes_the_names_counted_as_build_output() {
    let rig = Rig::signed_in().await;
    let usual = rig.run(&["storage", "counting"]).await.ok();
    assert!(usual.contains("target, node_modules, dist, build, .venv, __pycache__"), "{usual}");
    assert!(usual.contains("fresh for 60 minutes"), "{usual}");
    let changed =
        rig.run(&["storage", "counting", "--built", "out,target", "--fresh", "5", "--floor", "0"]).await.ok();
    assert!(changed.contains("by its folders' names: out, target"), "{changed}");
    assert!(changed.contains("fresh for 5 minutes") && changed.contains("within 0 seconds"), "{changed}");
    let refused = rig.run(&["storage", "counting", "--fresh", "soon"]).await;
    assert!(refused.code != 0 && refused.err.contains("whole number"), "{}", refused.err);
    assert!(rig.run(&["help", "storage"]).await.ok().contains("storage counting [--built NAME,NAME]"));
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn storage_says_a_try_that_could_not_read_everything_and_never_that_nothing_was_counted() {
    use std::os::unix::fs::PermissionsExt;
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "shop"]).await.ok();
    let listed: Value = serde_json::from_str(&rig.run(&["project", "list", "--json"]).await.ok()).unwrap();
    let shop = listed["projects"].as_array().unwrap().iter().find(|one| one["id"] == "shop").unwrap().clone();
    let locked = std::path::PathBuf::from(shop["path"].as_str().unwrap()).join("locked");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let said = rig.run(&["storage"]).await;
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    let said = said.ok();
    assert!(said.starts_with("Counting now came to no count: "), "what the try came to is said: {said}");
    assert!(said.contains("A count was tried") && said.contains("could not read everything"), "{said}");
    assert!(said.contains("could not read ") && said.contains("locked"), "the owner is told which: {said}");
    assert!(!said.contains("nothing has been counted"), "{said}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn storage_shows_the_previous_count_then_the_new_one_only_when_it_walks() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "shop"]).await.ok();
    rig.run(&["storage"]).await.ok();
    let kept = rig.run(&["storage", "count"]).await.ok();
    assert_eq!(kept.matches("Counted ").count(), 1, "{kept}");
    rig.run(&["storage", "counting", "--floor", "0"]).await.ok();
    std::fs::write(rig.project("shop").join("new"), vec![1; 1_000_000]).unwrap();
    let refreshed = rig.run(&["storage", "count"]).await.ok();
    let counts: Vec<_> = refreshed.lines().filter(|line| line.starts_with("shop: ")).collect();
    assert_eq!(refreshed.matches("Counted ").count(), 2, "{refreshed}");
    assert_eq!(counts.len(), 2, "{refreshed}");
    assert_ne!(counts[0], counts[1], "{refreshed}");
    let json = rig.run(&["storage", "count", "--json"]).await;
    assert!(json.err.is_empty(), "{}", json.err);
    assert_eq!(serde_json::from_str::<Value>(&json.ok()).unwrap()["walked"], true);
}
