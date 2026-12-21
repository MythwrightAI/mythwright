//! A place that is not on its item's own branch is never taken away: a
//! commit made where no branch is checked out (as an agent stopped part way
//! through a rebase leaves it) is named by that place alone, and git removes
//! a clean worktree on no branch without a word. Clearing, or taking another
//! piece of work's place, goes on only where the item's place has its own
//! branch checked out at that branch's tip; anything else is kept for a
//! person, said in a sentence, and asked again (as a start after a stop asks
//! it) it is kept again.

use std::path::Path;

use serde_json::json;

use crate::lanes::{git, rig, shop};
use crate::pieces::{asked, worked};

/// What the place's own HEAD says: its commit and that commit's subject.
fn head(place: &Path) -> (String, String) {
    (git(place, &["rev-parse", "HEAD"]), git(place, &["log", "-1", "--format=%s"]))
}

#[tokio::test]
async fn a_place_left_on_no_branch_part_way_through_a_rebase_is_kept_with_its_commit_and_said_to_be_for_a_person()
 {
    let rig = rig().await;
    let (dir, _) = shop(&rig, json!({})).await;
    worked(&rig, &dir, "shop-1", None, "one").await;
    let place = dir.join(".lanes/shop-1");

    // The project's branch moves on with the same file written another way.
    std::fs::write(dir.join("one.md"), "the project's own\n").unwrap();
    git(&dir, &["add", "one.md"]);
    git(&dir, &["commit", "--quiet", "-m", "theirs"]);
    let onto = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]);

    // The agent rebases onto it, meets the clash, puts it right and commits
    // there, and is stopped before it goes on: the place is clean, on no
    // branch, and its commit has no other name.
    let rebased = crate::lanes::asking(&place).args(["rebase", &onto]).output().unwrap();
    assert!(!rebased.status.success(), "the rebase was to stop at the clash");
    std::fs::write(place.join("one.md"), "both\n").unwrap();
    git(&place, &["add", "one.md"]);
    git(&place, &["commit", "--quiet", "-m", "made on no branch"]);
    assert_eq!(git(&place, &["status", "--porcelain"]), "");
    let (made, subject) = head(&place);
    assert_eq!(subject, "made on no branch");
    assert_eq!(git(&dir, &["branch", "--contains", &made]), "");

    // Cleared, it is kept, and asked again it is kept again.
    for _ in 0..2 {
        let kept = asked(&rig, "place.clear", "{ item: shop-1 }").await.unwrap();
        assert_eq!(kept["came"], "place_kept", "{kept}");
        let why = kept["why"].as_str().unwrap();
        assert!(why.contains("on no branch") && why.contains("a person"), "{why}");
        assert!(place.join("one.md").exists());
        assert_eq!(head(&place).0, made);
        git(&dir, &["rev-parse", "--verify", "--quiet", "refs/heads/lane/shop-1"]);
    }

    // A person who puts it back on its branch has it cleared as any other.
    git(&place, &["rebase", "--abort"]);
    let cleared = asked(&rig, "place.clear", "{ item: shop-1 }").await.unwrap();
    assert_eq!(cleared["came"], "branch_kept", "{cleared}");
    assert!(!place.exists());
}

#[tokio::test]
async fn a_place_with_another_branch_checked_out_is_kept_and_so_is_a_place_on_no_branch_that_another_would_take()
 {
    let rig = rig().await;
    let (dir, _) = shop(&rig, json!({})).await;

    // Another branch checked out in the item's place.
    worked(&rig, &dir, "shop-2", None, "two").await;
    let place = dir.join(".lanes/shop-2");
    git(&place, &["switch", "--quiet", "-c", "elsewhere"]);
    let kept = asked(&rig, "place.clear", "{ item: shop-2 }").await.unwrap();
    assert_eq!(kept["came"], "place_kept", "{kept}");
    assert!(kept["why"].as_str().unwrap().contains("elsewhere"), "{kept}");
    assert!(place.join("two.md").exists());

    // Thrown away by name, it goes whatever it is on.
    let thrown = asked(&rig, "place.clear", "{ item: shop-2, discard: true }").await.unwrap();
    assert_eq!(thrown["came"], "cleared", "{thrown}");
    assert!(!place.exists());

    // The item's own place on no branch, with a commit made there, is not
    // taken away for another piece of work's.
    worked(&rig, &dir, "shop-3", None, "three").await;
    worked(&rig, &dir, "shop-3--a", Some("shop-3"), "three-a").await;
    let place = dir.join(".lanes/shop-3");
    git(&place, &["switch", "--quiet", "--detach"]);
    std::fs::write(place.join("loose.md"), "only here\n").unwrap();
    git(&place, &["add", "loose.md"]);
    git(&place, &["commit", "--quiet", "-m", "loose"]);
    let made = head(&place).0;
    let why = asked(&rig, "place.take", "{ item: shop-3, from: \"shop-3--a\" }").await.unwrap_err();
    assert!(why.contains("on no branch"), "{why}");
    assert_eq!(head(&place).0, made);
    assert!(dir.join(".lanes/shop-3--a").exists());
}
