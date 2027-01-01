//! A card's worktree whose branch is gone: renamed or deleted by a program
//! that could not tell the worktree. Git commits there all the same, with no
//! parent, and the card's branch then holds none of what was done before. So
//! the factory commits nothing there, and joins no branch that was made so.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use hosting::Shown;
use hosting::repository::{self, Git};
use serde_json::{Value, json};

use crate::Rig;
use crate::behind::Program;
use crate::exact::{ask, shop, worked};
use crate::gitted::git;
use crate::plan::{plan, tolerated};

/// What `action` answers for `with`, or why it was not done.
async fn asks(rig: &Rig, action: &'static str, with: Value) -> Result<Value, String> {
    let name = format!("gone-{}", &kernel::id::secret()[..12]);
    let run = rig.run(plan(&name, &[], vec![tolerated("it", action, with)], json!({})), json!({})).await;
    let step = run.steps.iter().find(|step| step.step == "it").unwrap();
    step.error.clone().map_or_else(|| Ok(json!(step.output)), Err)
}

/// Has the branch of `item` be called `renamed`, and its worktree not know of it: by an agent that may write, at work
/// in the project, where a wall can be held.
fn renames(dir: &Path, item: &str) {
    let (branch, walls) = (format!("lane/{item}"), crate::system_walls());
    if walls.can().is_ok() {
        let mut shown = Shown::starting_in(dir);
        assert_eq!(repository::show_whole(&mut shown, dir), None);
        assert_eq!(repository::show(&mut shown, Git::Write, dir, None), None);
        let (code, said) = Program::behind(&walls, &shown).tells(&format!("git branch -m {branch} renamed"));
        assert!(code != 0 && said.contains("HEAD is not updated"), "{said}");
    } else {
        git(dir, &["branch", "renamed", &branch]);
        git(dir, &["update-ref", "-d", &format!("refs/heads/{branch}")]);
    }
    assert!(!git(dir, &["branch", "--format=%(refname:short)"]).lines().any(|name| name == branch));
}

/// A card's worktree with one commit of its own, and work in it that is not committed: where it is, and that commit.
async fn left(rig: &Rig, dir: &Path, item: &str) -> (PathBuf, String) {
    let (at, tip) = worked(rig, dir, item).await;
    std::fs::write(at.join("LIST.md"), "one\ntwo\n").unwrap();
    std::fs::write(at.join("left.md"), "left\n").unwrap();
    (at, tip)
}

fn is_left(at: &Path) {
    assert_eq!(std::fs::read_to_string(at.join("LIST.md")).unwrap(), "one\ntwo\n");
    assert_eq!(std::fs::read_to_string(at.join("left.md")).unwrap(), "left\n");
}

#[tokio::test]
async fn nothing_is_committed_where_a_cards_branch_is_gone_and_it_is_said_how_to_put_it_back() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let (at, tip) = left(&rig, &dir, "shop-1").await;
    renames(&dir, "shop-1");
    for unkept_ok in [false, true] {
        let with =
            json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker", "unkept_ok": unkept_ok });
        let why = asks(&rig, "place.keep", with).await.expect_err("it was kept");
        assert!(why.contains("`.lanes/shop-1` is on the branch `lane/shop-1`, which is not there"), "{why}");
        assert!(why.contains(&format!("`git branch lane/shop-1 {tip}`")), "{why}");
        is_left(&at);
        assert_eq!(git(&dir, &["branch", "--format=%(refname:short)"]), "main\nrenamed");
    }

    // Put back as it is said, all of it is kept, on what was done before.
    git(&dir, &["branch", "lane/shop-1", &tip]);
    let with = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker" });
    assert_eq!(ask(&rig, "place.keep", with).await["committed"], true);
    assert_eq!(git(&at, &["rev-parse", "HEAD~1"]), tip);
    assert_eq!(git(&at, &["status", "--porcelain"]), "");
    is_left(&at);
    assert_eq!(ask(&rig, "place.merge", json!({ "item": "shop-1", "as": "rebase" })).await["came"], "merged");
}

#[tokio::test]
async fn the_name_of_a_branch_that_is_gone_is_said_so_that_a_shell_runs_nothing_of_it() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let (at, tip) = left(&rig, &dir, "shop-1").await;
    // An agent that commits writes what its worktree is on: here a name with a command in it, which git takes.
    git(&at, &["symbolic-ref", "HEAD", "refs/heads/lane/$(touch${IFS}ran)"]);
    let with = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker" });
    let why = asks(&rig, "place.keep", with).await.expect_err("it was kept");
    assert!(why.contains(&format!("`git branch 'lane/$(touch${{IFS}}ran)' {tip}`")), "{why}");
    is_left(&at);
}

/// The command a sentence says to run, done as a person does it: by a shell, in the project's folder.
fn does_what_is_said(dir: &Path, why: &str) {
    let command = why.split('`').find(|said| said.starts_with("git ")).expect("a command is said");
    let mut shell = std::process::Command::new("/bin/sh");
    for name in kernel::git::WHO {
        shell.env_remove(name);
    }
    assert!(shell.args(["-c", command]).current_dir(dir).status().unwrap().success(), "{command}");
}

#[tokio::test]
async fn a_card_whose_branch_went_after_its_last_commit_is_not_passed_over_as_one_with_no_work() {
    // Renamed by a program behind a wall the worktree is on a branch that is gone, and with no wall on the other name.
    for walled in [true, false] {
        let rig = Rig::new().await;
        let dir = shop(&rig).await;
        let (at, _) = worked(&rig, &dir, "shop-1").await;
        let tip = crate::exact::commit(&at, "more.md", "more\n", "More");
        worked(&rig, &dir, "shop-2").await;
        ask(&rig, "place.make", json!({ "item": "shop-3" })).await;
        match walled {
            true => renames(&dir, "shop-1"),
            false => drop(git(&dir, &["branch", "-m", "lane/shop-1", "renamed"])),
        }
        let is = || git(&dir, &["for-each-ref", "--format=%(refname) %(objectname)", "refs/heads"]);
        let before = is();
        let mut whys = Vec::new();
        for way in ["merge", "squash", "rebase"] {
            let came = ask(&rig, "place.merge", json!({ "item": "shop-1", "as": way })).await;
            assert_eq!(came["came"], "stuck", "{way}: {came}");
            whys.push(came["why"].as_str().unwrap().to_string());
        }
        let both = json!({ "item": "shop-3", "items": ["shop-2", "shop-1"] });
        whys.push(asks(&rig, "place.gather", both.clone()).await.expect_err("it was gathered"));
        for why in &whys {
            assert!(
                why.contains("`.lanes/shop-1`") && why.contains("`lane/shop-1`, which is not there"),
                "{why}"
            );
        }
        assert_eq!(is(), before);

        // Put back with the command in the sentence, it goes in with all its commits.
        does_what_is_said(&dir, &whys[0]);
        assert_eq!(git(&dir, &["rev-parse", "lane/shop-1"]), tip);
        assert_eq!(git(&at, &["symbolic-ref", "--short", "HEAD"]), "lane/shop-1");
        let gathered = ask(&rig, "place.gather", both).await;
        assert_eq!(gathered["merged"], json!(["lane/shop-2", "lane/shop-1"]), "{gathered}");
        assert_eq!(ask(&rig, "place.merge", json!({ "item": "shop-1" })).await["came"], "merged");
        assert!(dir.join("shop-1.md").is_file() && dir.join("more.md").is_file());
        // One with no worktree and no branch was worked in the project itself, or is tidied away.
        assert_eq!(ask(&rig, "place.merge", json!({ "item": "shop-9" })).await["came"], "nothing");
    }
}

#[tokio::test]
async fn a_cards_branch_that_is_gone_is_missed_also_where_the_log_says_nothing_of_it() {
    // Logs can be turned off, and what they hold runs out.
    for emptied in [true, false] {
        let rig = Rig::new().await;
        let dir = shop(&rig).await;
        let (at, tip) = left(&rig, &dir, "shop-1").await;
        ask(&rig, "place.make", json!({ "item": "shop-2" })).await;
        renames(&dir, "shop-1");
        let log = dir.join(".git/worktrees/shop-1/logs/HEAD");
        match emptied {
            true => std::fs::write(&log, "").unwrap(),
            false => std::fs::remove_file(&log).unwrap(),
        }
        let keep = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker", "unkept_ok": true });
        let mut whys = vec![asks(&rig, "place.keep", keep.clone()).await.expect_err("it was kept")];
        for way in ["merge", "squash", "rebase"] {
            let came = ask(&rig, "place.merge", json!({ "item": "shop-1", "as": way })).await;
            assert_eq!(came["came"], "stuck", "{way}: {came}");
            whys.push(came["why"].as_str().unwrap().to_string());
        }
        let gather = json!({ "item": "shop-2", "items": ["shop-1"] });
        whys.push(asks(&rig, "place.gather", gather).await.expect_err("it was gathered"));
        for why in &whys {
            assert!(
                why.contains("`.lanes/shop-1` is on the branch `lane/shop-1`, which is not there"),
                "{why}"
            );
            // No commit is named that nobody knows, and it is said where to look for it.
            assert!(why.contains("`git branch lane/shop-1 <commit>`") && !why.contains(&tip), "{why}");
        }
        is_left(&at);
        assert_eq!(git(&dir, &["branch", "--format=%(refname:short)"]), "lane/shop-2\nmain\nrenamed");

        // Found and put back, it is kept as ever.
        git(&dir, &["branch", "lane/shop-1", "renamed"]);
        assert_eq!(ask(&rig, "place.keep", keep).await["committed"], true);
        assert_eq!(git(&at, &["rev-parse", "HEAD~1"]), tip);
    }
}

#[tokio::test]
async fn a_branch_begun_with_no_commit_in_a_cards_worktree_is_not_said_to_have_been_renamed() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let (at, tip) = left(&rig, &dir, "shop-1").await;
    git(&at, &["checkout", "--quiet", "--orphan", "anew"]);
    let with = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker" });
    let why = asks(&rig, "place.keep", with).await.expect_err("it was kept");
    assert!(why.contains("is on the branch `anew`, which is not there"), "{why}");
    assert!(
        why.contains("or begun with no commit") && why.contains(&format!("`git branch anew {tip}`")),
        "{why}"
    );
    is_left(&at);
}

#[tokio::test]
async fn a_repository_with_no_commit_yet_is_given_its_first() {
    // Its `.git` a folder, and a file that leads to one, as that of a submodule is: a card's worktree is known by
    // where it is, and not by that.
    for apart in [false, true] {
        is_given_its_first(apart).await;
    }
}

async fn is_given_its_first(apart: bool) {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &crate::ada()).await.unwrap();
    let dir = rig.studio.projects.dir_of("shop").unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let kept = rig.dir.join("kept-apart.git");
    let to = format!("--separate-git-dir={}", kept.display());
    git(
        &dir,
        &if apart {
            vec!["init", "--quiet", "-b", "main", &to]
        } else {
            vec!["init", "--quiet", "-b", "main"]
        },
    );
    assert_eq!(dir.join(".git").is_file(), apart);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    std::fs::write(dir.join("LIST.md"), "one\n").unwrap();
    let kept = ask(&rig, "place.keep", json!({ "item": "shop-1", "dir": ".", "by": "worker" })).await;
    assert_eq!(kept["committed"], true, "{kept}");
}

#[tokio::test]
async fn a_branch_that_shares_no_commit_with_the_projects_goes_in_no_way_and_nothing_is_changed() {
    // With a file in it that the project has too and that is another there, and with none: then it would go in.
    for clashes in [true, false] {
        goes_in_no_way(clashes).await;
    }
}

async fn goes_in_no_way(clashes: bool) {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let (at, _) = left(&rig, &dir, "shop-1").await;
    if !clashes {
        git(&at, &["checkout", "--quiet", "--", "LIST.md"]);
    }
    renames(&dir, "shop-1");
    // The agent commits by itself, before the factory looks: git makes a commit with no parent.
    git(&at, &["add", "-A"]);
    git(&at, &["commit", "--quiet", "-m", "All of it"]);
    assert_eq!(git(&at, &["rev-list", "--count", "HEAD"]), "1");
    std::fs::write(at.join("later.md"), "not committed\n").unwrap();
    let tip = git(&at, &["rev-parse", "HEAD"]);
    ask(&rig, "place.make", json!({ "item": "shop-2" })).await;
    git(&dir, &["commit", "--quiet", "--allow-empty", "-m", "Meanwhile"]);
    let is = || {
        let heads = git(&dir, &["for-each-ref", "--format=%(refname) %(objectname)", "refs/heads"]);
        let places = [&dir, &at, &dir.join(".lanes/shop-2")]
            .map(|at| (git(at, &["status", "--porcelain"]), git(at, &["rev-parse", "HEAD"])));
        (heads, places)
    };
    let before = is();

    let mut all = Vec::new();
    for way in ["merge", "squash", "rebase"] {
        for bring in [false, true] {
            all.push(("place.merge", json!({ "item": "shop-1", "as": way, "bring": bring })));
            all.push(("place.merge", json!({ "item": "shop-1", "as": way, "bring": bring, "seen": tip })));
        }
    }
    all.push(("place.gather", json!({ "item": "shop-2", "items": ["shop-1"] })));
    all.push(("place.forward", json!({ "item": "shop-1" })));
    all.push(("place.forward", json!({ "item": "shop-1", "commit": tip })));
    let mut went = Vec::new();
    for (action, with) in all {
        let came = asks(&rig, action, with.clone()).await;
        let why = match &came {
            Ok(came) if ["stuck", "diverged"].contains(&came["came"].as_str().unwrap()) => {
                format!("{}{}", came["said"].as_str().unwrap_or_default(), came["why"].as_str().unwrap())
            }
            Ok(_) => String::new(),
            Err(why) => why.clone(),
        };
        if why.trim().is_empty() || is() != before {
            went.push(format!("{action} {with}: {came:?}"));
            // For the next to be asked of the same.
            git(&dir, &["reset", "--quiet", "--hard", before.1[0].1.as_str()]);
        }
        if action == "place.merge" && with["as"] == "rebase" {
            assert!(why.is_empty() || why.contains("`lane/shop-1` shares no commit with"), "{why}");
        }
    }
    assert!(went.is_empty(), "{went:#?}");
}
