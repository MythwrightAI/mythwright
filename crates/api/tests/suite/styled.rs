//! How a card's branch goes into the project's, as its stage's row says
//! (card 721): a merge commit (`merge_as: merge`, what ships), one commit
//! (`squash`) or its commits replayed onto the project's branch and that
//! moved on to them (`rebase`); what the commit says (`message`) and what
//! the branch is called (`branch`), each a template. A conflict either way
//! is put to the worker as a merge's is (`conflicted.rs`). Each is played
//! in a real repository, from a card made ready to it done and tidied.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Rig;
use crate::conflicted::rig;
use crate::fleets::{add, change, hold, shop};
use crate::lanes::{git, move_card, moved};

/// A shop whose review stage says these cells, and a card made ready.
async fn shop_saying(rig: &Rig, review: Value) -> (String, PathBuf) {
    let dir = shop(rig, json!({})).await;
    change(rig, "stages", "review", review).await;
    let id = add(rig, "Add a cart", &[]).await;
    move_card(rig, &id, "ready", None).await;
    (id, dir)
}

/// Waits for `id` to be done and the stage that worked it to have tidied its place.
async fn done_and_tidied(rig: &Rig, id: &str) {
    let now = moved(rig, id, "done", 0).await;
    rig.event("run.finished", move |event| event.seq > now && event.data["flow"] == "on.tidied").await;
}

/// The lines the last commit of `at` ends in, by key.
fn trailer(dir: &Path, key: &str, at: &str) -> String {
    git(dir, &["log", "-1", &format!("--format=%(trailers:key={key},valueonly)"), at]).trim().to_string()
}

fn merges(dir: &Path) -> String {
    git(dir, &["rev-list", "--merges", "HEAD"]).trim().to_string()
}

/// A card made ready and approved once the project's own branch has changed
/// the file it changes while its reviewer looked, under a review stage that
/// says these cells.
async fn behind(rig: &Rig, at: &Path, review: Value) -> (String, PathBuf) {
    let pipe = hold(at);
    let (id, dir) = shop_saying(rig, review).await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "shop-reviewer-1").await;
    std::fs::write(dir.join("CHANGES.md"), "something else\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "meanwhile"]);
    crate::pass(&pipe, 8);
    (id, dir)
}

#[tokio::test]
async fn a_card_squashed_goes_in_as_one_commit_saying_its_rows_message_and_its_branch_is_tidied_away() {
    let (rig, _) = rig(&[]).await;
    let (id, dir) = shop_saying(&rig, json!({ "merge_as": "squash", "message": "${title} (${item})" })).await;
    done_and_tidied(&rig, &id).await;
    assert_eq!(merges(&dir), "", "no merge commit");
    assert_eq!(git(&dir, &["log", "-1", "--format=%s"]).trim(), format!("Add a cart ({id})"));
    assert_eq!(trailer(&dir, "Item", "HEAD"), id);
    assert!(!trailer(&dir, "Squashed", "HEAD").is_empty());
    assert_eq!(std::fs::read_to_string(dir.join("CHANGES.md")).unwrap(), "changed\n");
    // What it squashed is in, so its branch went with its place.
    assert_eq!(git(&dir, &["branch", "--list", &format!("lane/{id}")]).trim(), "");
}

#[tokio::test]
async fn a_card_rebased_goes_in_as_its_own_commits_on_the_projects_branch_ending_in_which_card_and_onto_what()
{
    let (rig, _) = rig(&[]).await;
    let (id, dir) = shop_saying(&rig, json!({ "merge_as": "rebase" })).await;
    let before = git(&dir, &["rev-parse", "HEAD"]).trim().to_string();
    done_and_tidied(&rig, &id).await;
    assert_eq!(merges(&dir), "", "no merge commit");
    assert_eq!(git(&dir, &["rev-parse", "HEAD~1"]).trim(), before, "its one commit, on what was there");
    assert_eq!(git(&dir, &["log", "-1", "--format=%an"]).trim(), "shop-worker-1", "the worker's own commit");
    assert_eq!((trailer(&dir, "Item", "HEAD"), trailer(&dir, "Onto", "HEAD")), (id.clone(), before));
    assert_eq!(git(&dir, &["branch", "--list", &format!("lane/{id}")]).trim(), "");
}

#[tokio::test]
async fn a_squash_or_a_rebase_that_conflicts_goes_back_to_its_worker_as_a_merge_does_and_goes_in_its_way_once_put_right()
 {
    for way in ["squash", "rebase"] {
        let (rig, at) = rig(&[]).await;
        let (id, dir) = behind(&rig, &at, json!({ "merge_as": way })).await;
        let back = rig
            .event("board.item.moved", |event| event.data["from"] == "review" && event.data["to"] == "doing")
            .await;
        let note = back.data["note"].as_str().unwrap();
        assert!(note.contains("no longer merges") && note.contains("CHANGES.md"), "{way}: {note}");
        assert_eq!(back.data["uncounted"], true, "{way}: {back:?}");
        done_and_tidied(&rig, &id).await;
        assert_eq!(std::fs::read_to_string(dir.join("CHANGES.md")).unwrap(), "both\n", "{way}");
        assert_eq!(trailer(&dir, "Item", "HEAD"), id, "{way}");
        // A squash is one commit on the project's; a rebase has the
        // project's branch move on to what its worker put right.
        let parents = git(&dir, &["log", "-1", "--format=%P", "HEAD"]);
        match way {
            "squash" => assert_eq!(parents.split_whitespace().count(), 1, "{way}"),
            _ => assert!(!trailer(&dir, "Onto", "HEAD").is_empty(), "{way}"),
        }
    }
}

#[tokio::test]
async fn a_cards_branch_is_called_as_the_working_rows_template_says_and_found_by_everything_after() {
    let (rig, at) = rig(&[]).await;
    let pipe = hold(&at);
    let dir = shop(&rig, json!({})).await;
    change(&rig, "stages", "work", json!({ "branch": "feature/${item}-${title}" })).await;
    change(&rig, "stages", "review", json!({ "message": "Land ${item}" })).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "shop-reviewer-1").await;
    let branch = format!("feature/{id}-add-a-cart");
    assert_eq!(git(&dir, &["branch", "--list", "--format=%(refname:short)", &branch]).trim(), branch);
    // Written down in the repository's own folder, and not in its settings, which nothing of a card writes.
    let named = dir.join(".git").join("lanes").join(&id);
    assert_eq!(std::fs::read_to_string(&named).unwrap().trim(), branch);
    crate::pass(&pipe, 8);
    done_and_tidied(&rig, &id).await;
    assert_eq!(git(&dir, &["log", "-1", "--format=%s"]).trim(), format!("Land {id}"));
    // Tidied away with its place, and nothing kept of its name.
    assert_eq!(git(&dir, &["branch", "--list", &branch]).trim(), "");
    let settings = std::fs::read_to_string(dir.join(".git").join("config")).unwrap();
    assert!(!settings.contains("[lane"), "{settings}");
    assert!(!named.exists());
}
