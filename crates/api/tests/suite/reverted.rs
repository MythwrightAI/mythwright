//! An item's merge taken back (`place.revert`): as a commit of its own that
//! says which item, found taken back when asked again, refused where what
//! was merged since rests on it, and made once where git was cut off in
//! the middle of it.

use std::path::Path;

use serde_json::json;

use crate::Rig;
use crate::gathered::{asked, shop, subjects};
use crate::lanes::git;

/// The project's `main` with `items` merged in that order, as approved
/// work is.
async fn merged(rig: &Rig, items: &[(&str, &str, &str)]) -> std::path::PathBuf {
    let (dir, _) = shop(rig, items).await;
    for (item, _, _) in items {
        let message = format!("{item}: its work");
        let came = asked(rig, "place.merge", json!({ "item": item, "message": message })).await;
        assert_eq!(came["came"], "merged", "{came}");
    }
    dir
}

fn file(dir: &Path, name: &str) -> bool {
    dir.join(name).exists()
}

#[tokio::test]
async fn a_merge_is_taken_back_as_a_commit_of_its_own_that_says_which_item_and_found_taken_back_when_asked_again()
 {
    let rig = Rig::new().await;
    let dir = merged(&rig, &[("shop-1", "one.md", "one"), ("shop-2", "two.md", "two")]).await;
    let merge = git(&dir, &["log", "-1", "--format=%H", "--grep", "Item: shop-1", "main"]).trim().to_string();

    let came = asked(&rig, "place.revert", json!({ "item": "shop-1" })).await;
    assert_eq!(came["came"], "reverted", "{came}");
    assert_eq!(came["merge"], merge.as_str());
    assert!(!file(&dir, "one.md") && file(&dir, "two.md"), "only shop-1's work is taken back");
    let message = git(&dir, &["log", "-1", "--format=%B", "main"]);
    assert!(message.starts_with("Revert \"shop-1: its work\""), "{message}");
    assert!(message.contains(&format!("This reverts commit {merge}")), "{message}");

    // Asked again, nothing is done again: it is found taken back.
    let again = asked(&rig, "place.revert", json!({ "item": "shop-1" })).await;
    assert_eq!(again["came"], "reverted", "{again}");
    assert_eq!(again["commit"], came["commit"]);
    assert_eq!(subjects(&dir, "main").len(), 4, "{:?}", subjects(&dir, "main"));
}

#[tokio::test]
async fn a_merge_that_something_merged_since_changes_the_files_of_again_is_not_taken_back_and_what_is_said() {
    let rig = Rig::new().await;
    let dir = merged(&rig, &[("shop-1", "one.md", "one"), ("shop-2", "two.md", "two")]).await;
    // shop-3 changes shop-1's file again, and is merged after it.
    let at = dir.join(".work");
    git(&dir, &["worktree", "add", "--quiet", "-b", "lane/shop-3", at.to_str().unwrap(), "main"]);
    std::fs::write(at.join("one.md"), "one, and more\n").unwrap();
    git(&at, &["commit", "--quiet", "-am", "shop-3: more of one"]);
    git(&dir, &["worktree", "remove", at.to_str().unwrap()]);
    let came = asked(&rig, "place.merge", json!({ "item": "shop-3", "message": "shop-3: more" })).await;
    assert_eq!(came["came"], "merged", "{came}");
    let head = git(&dir, &["rev-parse", "main"]);

    let refused = asked(&rig, "place.revert", json!({ "item": "shop-1" })).await;
    assert_eq!(refused["came"], "refused", "{refused}");
    assert_eq!(refused["by"], json!(["shop-3"]), "{refused}");
    let why = refused["why"].as_str().unwrap();
    assert!(
        why.contains("shop-3") && why.contains("one.md") && why.contains("take that back first"),
        "{why}"
    );
    assert_eq!(git(&dir, &["rev-parse", "main"]), head, "nothing is changed when it is refused");
    assert!(git(&dir, &["status", "--porcelain"]).trim().is_empty());

    // shop-2 shares no file with what came after it, and is taken back.
    let came = asked(&rig, "place.revert", json!({ "item": "shop-2" })).await;
    assert_eq!(came["came"], "reverted", "{came}");
}

#[tokio::test]
async fn a_revert_git_was_cut_off_in_is_called_off_and_made_once_and_an_item_never_merged_has_nothing_to_take_back()
 {
    let rig = Rig::new().await;
    let dir = merged(&rig, &[("shop-1", "one.md", "one")]).await;
    let merge = git(&dir, &["log", "-1", "--format=%H", "--grep", "Item: shop-1", "main"]).trim().to_string();
    // What a stop between git writing the files and the commit leaves.
    git(&dir, &["revert", "-m", "1", "--no-commit", &merge]);
    let came = asked(&rig, "place.revert", json!({ "item": "shop-1" })).await;
    assert_eq!(came["came"], "reverted", "{came}");
    let reverts = git(&dir, &["log", "--format=%s", "--grep", "This reverts commit", "main"]);
    assert_eq!(reverts.lines().count(), 1, "{reverts}");
    assert!(git(&dir, &["status", "--porcelain"]).trim().is_empty());

    let nothing = asked(&rig, "place.revert", json!({ "item": "shop-9" })).await;
    assert_eq!(nothing["came"], "nothing", "{nothing}");
}
