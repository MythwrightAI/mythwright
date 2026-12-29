//! Many cards' places in one repository at once (card 508): each card's
//! place is made, kept and cleared beside every other's, and only what
//! writes in the project's own folder (a merge into its branch) waits for
//! another card. Why, and what git needs of the daemon for it, is in
//! `crates/places/src/asking.rs`.

use std::path::Path;

use serde_json::{Value, json};

use crate::lanes::{git, rig, shop};
use crate::{Rig, soon};

/// Asks one thing of a place and does not wait for it: the run.
async fn asking(rig: &Rig, name: &str, action: &str, with: &str) -> String {
    let source = format!(
        "blueprint: errand-{name}\npermissions: [shell]\nsteps:\n  go:\n    do: {action}\n    with: {with}\n"
    );
    let went = rig.send("/api/apply", json!({ "project": "shop", "source": source })).await;
    went["run"].as_str().unwrap_or_else(|| panic!("{action}: {went}")).to_string()
}

/// What the step of such a run gave, once the run has ended well.
async fn gave(rig: &Rig, run: &str) -> Value {
    let run = soon("the run to end", rig.node().app.engine.wait_run(run)).await.unwrap();
    assert_eq!(run.status, runner::RunStatus::Ok, "{run:?}");
    run.steps[0].output.clone()
}

/// Asks `action` of each card at once, with what `with` says for it, and
/// what each gave, in the order of `cards`.
async fn all_at_once(rig: &Rig, cards: &[String], action: &str, with: impl Fn(&str) -> String) -> Vec<Value> {
    let mut runs = Vec::new();
    for card in cards {
        runs.push(asking(rig, &format!("{action}-{card}"), action, &with(card)).await);
    }
    let mut gave_all = Vec::new();
    for run in &runs {
        gave_all.push(gave(rig, run).await);
    }
    gave_all
}

/// What came of each, as git's answers were read.
fn came(gave: &[Value]) -> Vec<String> {
    gave.iter().map(|one| one["came"].as_str().unwrap_or_default().to_string()).collect()
}

fn cards(from: usize, to: usize) -> Vec<String> {
    (from..=to).map(|n| format!("shop-{n}")).collect()
}

/// Every second card says a branch of its own (written in the
/// repository's settings), and the last two take up a branch the remote
/// has for them (which git sets the branch to follow, in the settings too).
fn made_with(card: &str) -> String {
    let n: usize = card.trim_start_matches("shop-").parse().unwrap();
    match n {
        7 | 8 => format!("{{ item: {card}, fetch: true }}"),
        n if n % 2 == 0 => format!("{{ item: {card}, branch: feature/{card} }}"),
        _ => format!("{{ item: {card} }}"),
    }
}

fn kept_with(card: &str) -> String {
    format!("{{ item: {card}, dir: .lanes/{card}, by: shop-worker-1, message: \"{card}: its work\" }}")
}

fn worked(dir: &Path, cards: &[String]) {
    for card in cards {
        std::fs::write(dir.join(".lanes").join(card).join(format!("{card}.md")), "its work\n").unwrap();
    }
}

#[tokio::test]
async fn many_cards_places_in_one_repository_are_made_kept_merged_and_cleared_at_once_and_each_comes_whole() {
    let rig = rig().await;
    let (dir, _) = shop(&rig, json!({})).await;
    // The remote has a branch for two of them already.
    for card in ["shop-7", "shop-8"] {
        let branch = format!("lane/{card}");
        git(&dir, &["branch", "--quiet", &branch]);
        git(&dir, &["push", "--quiet", "origin", &branch]);
        git(&dir, &["branch", "--quiet", "-D", &branch]);
    }

    let first = cards(1, 8);
    let made = all_at_once(&rig, &first, "place.make", made_with).await;
    let fresh = ["fresh", "fresh", "fresh", "fresh", "fresh", "fresh", "pulled", "pulled"];
    assert_eq!(came(&made), fresh);
    worked(&dir, &first);
    let kept = all_at_once(&rig, &first, "place.keep", kept_with).await;
    assert!(kept.iter().all(|one| one["committed"] == true), "{kept:?}");

    // Merging the first eight, while the next eight's places are made.
    let next = cards(9, 16);
    let merge = |card: &str| format!("{{ item: {card}, message: \"{card}: its work\" }}");
    let mut runs = Vec::new();
    for (merged, making) in first.iter().zip(&next) {
        runs.push(asking(&rig, &format!("merge-{merged}"), "place.merge", &merge(merged)).await);
        runs.push(asking(&rig, &format!("make-{making}"), "place.make", &made_with(making)).await);
    }
    for run in &runs {
        let came = gave(&rig, run).await["came"].as_str().unwrap_or_default().to_string();
        assert!(["merged", "fresh"].contains(&came.as_str()), "{came}");
    }
    let merges = git(&dir, &["log", "--merges", "--format=%s"]);
    assert_eq!(merges.lines().count(), 8, "{merges}");
    for card in &first {
        assert!(merges.contains(&format!("{card}: its work")), "{merges}");
    }

    // The first eight cleared, while the next eight keep their work.
    worked(&dir, &next);
    let mut runs = Vec::new();
    for (cleared, keeping) in first.iter().zip(&next) {
        runs.push(
            asking(&rig, &format!("clear-{cleared}"), "place.clear", &format!("{{ item: {cleared} }}")).await,
        );
        runs.push(asking(&rig, &format!("keep-{keeping}"), "place.keep", &kept_with(keeping)).await);
    }
    for (n, run) in runs.iter().enumerate() {
        let gave = gave(&rig, run).await;
        match n % 2 {
            0 => assert_eq!(gave["came"], "cleared", "{gave}"),
            _ => assert_eq!(gave["committed"], true, "{gave}"),
        }
    }

    // Nothing is left of the first eight: no worktree, no branch, nothing
    // in the settings; and the next eight are each where they were made.
    let listed = git(&dir, &["worktree", "list", "--porcelain"]);
    assert_eq!(listed.lines().filter(|line| line.starts_with("worktree ")).count(), 9, "{listed}");
    assert!(!listed.contains("locked"), "{listed}");
    for card in &first {
        assert!(!listed.contains(&format!(".lanes/{card}\n")), "{listed}");
    }
    let branches = git(&dir, &["branch", "--list", "--format=%(refname:short)"]);
    let left: Vec<&str> =
        branches.lines().filter(|branch| *branch != "master" && *branch != "main").collect();
    assert_eq!(left.len(), 8, "{branches}");
    let settings = git(&dir, &["config", "--local", "--list"]);
    for card in &first {
        assert!(!settings.contains(&format!("lane.{card}.")), "{settings}");
        assert!(!settings.contains(&format!("branch.lane/{card}.")), "{settings}");
        assert!(!dir.join(".git").join("lanes").join(card).exists(), "{card}");
    }
    for card in &next {
        let place = dir.join(".lanes").join(card);
        assert_eq!(git(&place, &["status", "--porcelain"]), "", "{card}");
        assert_eq!(git(&place, &["log", "--format=%s", "-1"]), format!("{card}: its work"));
    }
    assert_eq!(git(&dir, &["status", "--porcelain", "--untracked-files=no"]), "");
}

#[tokio::test]
async fn a_cards_place_is_kept_while_another_cards_merge_waits_for_somebodys_lock_and_a_second_merge_waits_its_turn()
 {
    let rig = rig().await;
    let (dir, _) = shop(&rig, json!({})).await;
    let cards = cards(1, 3);
    all_at_once(&rig, &cards, "place.make", |card| format!("{{ item: {card} }}")).await;
    worked(&dir, &cards);
    all_at_once(&rig, &cards[..2], "place.keep", kept_with).await;
    // Somebody's own git is at work in the project's folder, and has the
    // lock on its index, as a `git status` has for a moment.
    let theirs = dir.join(".git/index.lock");
    std::fs::write(&theirs, "").unwrap();

    let merge = |card: &str| format!("{{ item: {card}, message: \"{card}: its work\" }}");
    let merging = asking(&rig, "merge-1", "place.merge", &merge("shop-1")).await;
    crate::halfdone::logged(&rig, &merging, "this waits for it and asks again").await;
    // Another card's place is its own: what was left there is kept, and
    // another place is made, while the merge waits.
    assert_eq!(
        gave(&rig, &asking(&rig, "keep-3", "place.keep", &kept_with("shop-3")).await).await["committed"],
        true
    );
    let making = asking(&rig, "make-4", "place.make", "{ item: shop-4 }").await;
    assert_eq!(gave(&rig, &making).await["came"], "fresh");
    assert_eq!(git(&dir, &["log", "--format=%s", "-1", "lane/shop-3"]), "shop-3: its work");
    // A second merge is into the same folder, and waits its turn.
    let second = asking(&rig, "merge-2", "place.merge", &merge("shop-2")).await;
    crate::halfdone::logged(&rig, &second, "at work in the project's folder: this waits its turn").await;
    assert_eq!(git(&dir, &["log", "--format=%s", "-1"]), "first");

    // Their git is done, and both merges are: the first first.
    std::fs::remove_file(&theirs).unwrap();
    assert_eq!(gave(&rig, &merging).await["came"], "merged");
    assert_eq!(gave(&rig, &second).await["came"], "merged");
    assert_eq!(git(&dir, &["log", "--merges", "--format=%s"]), "shop-2: its work\nshop-1: its work");
}

#[tokio::test]
async fn what_git_did_while_saying_it_could_not_take_a_lock_on_the_side_is_done_once() {
    let rig = rig().await;
    let (dir, _) = shop(&rig, json!({})).await;
    let card = ["shop-1".to_string()];
    all_at_once(&rig, &card, "place.make", |card| format!("{{ item: {card} }}")).await;
    worked(&dir, &card);
    // Another git has `packed-refs`: a commit in a place waits a moment for
    // it to clear what a merge would have left, then says it could not,
    // and has committed.
    let theirs = dir.join(".git/packed-refs.lock");
    std::fs::write(&theirs, "").unwrap();
    let kept = all_at_once(&rig, &card, "place.keep", kept_with).await;
    std::fs::remove_file(&theirs).unwrap();
    assert_eq!(kept[0]["committed"], true, "{kept:?}");
    assert_eq!(git(&dir, &["log", "--format=%s", "-2", "lane/shop-1"]), "shop-1: its work\nfirst");
}

#[tokio::test]
async fn git_keeps_the_repository_up_after_a_commit_of_the_daemons_within_the_action_and_leaves_nothing_behind_it()
 {
    let rig = rig().await;
    let (dir, _) = shop(&rig, json!({})).await;
    // Git's geometric upkeep, which git keeps for every repository where
    // nothing else is said (2.56 on the hosted machines), said here for a
    // git that has another: it takes away worktrees left unfinished.
    git(&dir, &["config", "maintenance.strategy", "geometric"]);
    let card = cards(1, 1);
    all_at_once(&rig, &card, "place.make", made_with).await;
    worked(&dir, &card);
    // What a git cut off just as it began a worktree leaves in the list,
    // and what a worktree being added is for a moment: its folder, with
    // nothing yet in it.
    let unfinished = dir.join(".git").join("worktrees").join("cut-off");
    std::fs::create_dir_all(&unfinished).unwrap();
    let kept = gave(&rig, &asking(&rig, "keep-shop-1", "place.keep", &kept_with("shop-1")).await).await;
    assert_eq!(kept["committed"], true, "{kept}");
    // Git would have kept the repository up after the commit by itself,
    // detached, in no turn of the daemon's: it was done before the action
    // was over, which is where the list was held for it.
    assert!(!unfinished.exists(), "the upkeep after the commit was not done within the action");
    let place = dir.join(".lanes").join("shop-1");
    assert_eq!(git(&place, &["log", "--format=%s", "-1"]), "shop-1: its work");
}
