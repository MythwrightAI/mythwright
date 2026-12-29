//! A git too old to be told to fetch nothing (`kernel::git::NO_FETCHING`), or
//! that does not say which it is: what joins two histories is made beside a
//! place that holds a repository of its own, so that nothing that one is set
//! to do is run; one that conflicts is not left there, and what is needed is
//! said; and a place that holds none is merged in as with any other git.
//!
//! The version is a stand-in's, and everything else is asked of the git that
//! is here. That one is told nothing it is said not to know, so it does what
//! an older one would.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::Rig;
use crate::exact::{ask, commit, shop, worked};
use crate::gitted::git;

const PARTS: &str = "parts";

/// Where git keeps the submodules it checked out in the lane.
const MODULES: &str = ".git/worktrees/shop-1/modules";

/// What a git may say of itself that is not known to do as it is told.
const OLDER: [&str; 2] = ["git version 2.39.5", "something else altogether"];

/// A factory whose git says this of itself.
async fn saying(said: &str) -> Rig {
    let rig = Rig::new().await;
    rig.agents.worked_in().version_said_by([crate::STANDIN, "say", said].map(str::to_string).to_vec());
    rig
}

fn head(dir: &Path) -> String {
    git(dir, &["rev-parse", "HEAD"])
}

/// How `branch` last came to be where it is, in git's words.
fn last_moved(dir: &Path, branch: &str) -> String {
    git(dir, &["reflog", "show", "-1", "--format=%gs", branch])
}

/// The repository at `at` says it was cloned in part, and what it lacks is fetched with a command that makes `ran`.
fn promised(at: &Path, ran: &Path) {
    for (key, value) in [
        ("core.repositoryformatversion", "1"),
        ("extensions.partialClone", "origin"),
        ("remote.origin.url", "/nowhere"),
        ("remote.origin.promisor", "true"),
        ("remote.origin.uploadpack", &format!("echo ran >> '{}'; false", ran.display())),
    ] {
        git(at, &["config", key, value]);
    }
}

/// The commit `id` recorded for the one inside, in `dir`, and committed there.
fn records(dir: &Path, id: &str, says: &str) {
    git(dir, &["update-index", "--cacheinfo", &format!("160000,{id},{PARTS}")]);
    git(dir, &["commit", "--quiet", "-m", says]);
}

/// A shop with a submodule, and a lane where that is checked out and says it was cloned in part: where the lane is,
/// and the file that is made where that one is fetched for.
async fn with_parts(rig: &Rig) -> (PathBuf, PathBuf, PathBuf) {
    let dir = shop(rig).await;
    let parts = dir.join(PARTS);
    std::fs::create_dir_all(&parts).unwrap();
    git(&parts, &["init", "--quiet", "-b", "main"]);
    commit(&parts, "cog.md", "a\n", "A cog");
    std::fs::write(dir.join(".gitmodules"), "[submodule \"parts\"]\n\tpath = parts\n\turl = ../parts\n")
        .unwrap();
    git(&dir, &["-c", "advice.addEmbeddedRepo=false", "add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "Parts"]);
    let (at, _) = worked(rig, &dir, "shop-1").await;
    let from = parts.to_str().unwrap();
    git(&at, &["-c", "protocol.file.allow=always", "clone", "--quiet", from, PARTS]);
    let ran = rig.dir.join("ran");
    promised(&at.join(PARTS), &ran);
    (dir, at, ran)
}

/// Commits of the one inside that nobody here has.
const ONE: &str = "1111111111111111111111111111111111111111";
const OTHER: &str = "2222222222222222222222222222222222222222";
const BOTH: &str = "3333333333333333333333333333333333333333";

/// The shop and its lane, each of which moved the one inside and has since taken in the other's, with one commit for
/// it in both: what each has now goes together, and git, to find that, joins what they came from and looks for the
/// commits it was moved to. What is in `LIST.md` conflicts in the shop, and not where the lane says how it is merged.
async fn crossed(rig: &Rig) -> (PathBuf, PathBuf, PathBuf) {
    let (dir, at, ran) = with_parts(rig).await;
    records(&at, ONE, "The lane's cog");
    records(&dir, OTHER, "The shop's cog");
    let (lane, shop) = (head(&at), head(&dir));
    for (one, other) in [(&at, &shop), (&dir, &lane)] {
        git(one, &["merge", "--quiet", "-s", "ours", "--no-edit", other]);
        git(one, &["update-index", "--cacheinfo", &format!("160000,{BOTH},{PARTS}")]);
        git(one, &["commit", "--quiet", "--amend", "--no-edit"]);
    }
    commit_but_parts(&at, ".gitattributes", "LIST.md merge=union\n");
    commit_but_parts(&at, "LIST.md", "one\nthe lane's\n");
    commit_but_parts(&dir, "LIST.md", "one\nthe shop's\n");
    assert_eq!(git(&dir, &["merge-base", "--all", "HEAD", "lane/shop-1"]).lines().count(), 2);
    (dir, at, ran)
}

/// `file` written and committed, with the one inside left as it is recorded.
fn commit_but_parts(at: &Path, file: &str, text: &str) {
    std::fs::write(at.join(file), text).unwrap();
    git(at, &["add", file]);
    git(at, &["commit", "--quiet", "-m", file]);
}

/// The one inside is at another commit in its folder than is recorded, which is a change nobody committed: its folder
/// is put where the record says it is, with nothing of that commit there.
fn as_recorded(at: &Path) {
    std::fs::write(at.join(PARTS).join(".git/HEAD"), format!("{BOTH}\n")).unwrap();
}

fn nothing_left(dir: &Path, at: &Path) {
    assert!(!git(dir, &["worktree", "list"]).contains("--seen"), "what was made beside it is taken away");
    assert_eq!(git(at, &["rev-parse", "--abbrev-ref", "HEAD"]), "lane/shop-1");
}

#[tokio::test]
async fn what_is_joined_in_a_place_that_holds_a_repository_is_made_beside_it_where_git_is_older() {
    for said in OLDER {
        for action in ["place.gather", "place.merge"] {
            let rig = saying(said).await;
            let (dir, at, ran) = crossed(&rig).await;
            as_recorded(&at);
            let with = match action {
                "place.merge" => json!({ "item": "shop-1", "bring": true }),
                _ => json!({ "item": "shop-1", "branches": ["main"] }),
            };
            let came = ask(&rig, action, with).await;
            assert!(!ran.exists(), "{said}, {action}: what the one inside is fetched with was run: {came}");
            let wanted = if action == "place.merge" { "merged" } else { "gathered" };
            assert_eq!(came["came"], wanted, "{said}, {action}: {came}");
            // The lane has both, by a merge that was made elsewhere and that its branch was moved on to.
            let list = std::fs::read_to_string(at.join("LIST.md")).unwrap();
            assert!(list.contains("the lane's") && list.contains("the shop's"), "{said}, {action}: {list}");
            assert_eq!(git(&at, &["rev-list", "--parents", "-n", "1", "HEAD"]).split(' ').count(), 3);
            assert_eq!(git(&at, &["rev-parse", &format!("HEAD:{PARTS}")]), BOTH);
            nothing_left(&dir, &at);
        }
    }
}

#[tokio::test]
async fn a_merge_that_conflicts_in_such_a_place_is_not_left_there_and_the_git_that_is_needed_is_said() {
    for said in OLDER {
        for way in ["rebase", "squash", "merge"] {
            let rig = saying(said).await;
            let (dir, at, ran) = with_parts(&rig).await;
            let own = commit(&at.join(PARTS), "cog.md", "b\n", "The lane's cog");
            records(&at, &own, "The lane's cog");
            records(&dir, OTHER, "The shop's cog");
            // Kept as git keeps one it checked out itself: among its own files, and no longer in the folder.
            let among = way == "squash";
            if among {
                git(&at, &["submodule", "--quiet", "absorbgitdirs"]);
                assert!(dir.join(MODULES).join(PARTS).is_dir());
            }
            let (lane, shop) = (head(&at), head(&dir));
            let came = ask(&rig, "place.merge", json!({ "item": "shop-1", "bring": true, "as": way })).await;
            assert!(!ran.exists(), "{said}, {way}: what the one inside is fetched with was run: {came}");
            assert_eq!((&came["came"], &came["begun"]), (&json!("conflict"), &json!(false)), "{way}: {came}");
            let why = came["why"].as_str().unwrap();
            let here = if said == OLDER[0] { "git here is 2.39.5" } else { "git here did not say which" };
            assert!(
                why.contains(".lanes/shop-1 holds a git repository of its own")
                    && why.contains(here)
                    && why.contains("needs git 2.45 or newer"),
                "{said}, {way}: {why}"
            );
            // Nothing is changed, in the lane or in the shop, and nothing is under way.
            assert_eq!((head(&at), head(&dir)), (lane, shop), "{said}, {way}");
            assert_eq!(git(&at, &["status", "--porcelain", "--ignore-submodules=dirty"]), "", "{way}");
            nothing_left(&dir, &at);
            assert_eq!(why.contains(&format!("take `{MODULES}` away")), among, "{said}, {way}: {why}");
            // Once the folder of the one inside is emptied, as is said, it is left there as with any git.
            std::fs::remove_dir_all(at.join(PARTS)).unwrap();
            std::fs::create_dir(at.join(PARTS)).unwrap();
            if among {
                // Git finds it all the same while it is kept there.
                let with = json!({ "item": "shop-1", "bring": true, "as": way });
                assert_eq!(ask(&rig, "place.merge", with).await["begun"], false, "{said}");
                assert!(!ran.exists(), "{said}: it was looked for among git's own files");
                std::fs::remove_dir_all(dir.join(MODULES)).unwrap();
            }
            let came = ask(&rig, "place.merge", json!({ "item": "shop-1", "bring": true, "as": way })).await;
            assert_eq!((&came["begun"], &came["files"]), (&json!(true), &json!([PARTS])), "{way}: {came}");
            assert!(!ran.exists(), "{said}, {way}");
        }
    }
}

#[tokio::test]
async fn work_replayed_from_such_a_place_goes_in_and_is_taken_back_with_nothing_run() {
    let rig = saying(OLDER[0]).await;
    let (dir, at, ran) = with_parts(&rig).await;
    promised(&dir.join(PARTS), &ran);
    commit(&dir, "beside.md", "beside it\n", "Beside it");
    let lane = head(&at);
    let came = ask(&rig, "place.merge", json!({ "item": "shop-1", "as": "rebase" })).await;
    assert_eq!(came["came"], "merged", "{came}");
    assert!(dir.join("shop-1.md").exists() && dir.join("beside.md").exists());
    // The lane is as it was: its commits were replayed beside it.
    assert_eq!(head(&at), lane);
    nothing_left(&dir, &at);

    let (_, _) = worked(&rig, &dir, "shop-2").await;
    assert_eq!(ask(&rig, "place.merge", json!({ "item": "shop-2" })).await["came"], "merged");
    let back = ask(&rig, "place.revert", json!({ "item": "shop-2" })).await;
    assert_eq!((&back["came"], &back["commit"]), (&json!("reverted"), &json!(head(&dir))), "{back}");
    assert!(!dir.join("shop-2.md").exists() && dir.join("shop-1.md").exists());
    assert!(last_moved(&dir, "main").contains("Fast-forward"), "it was made beside the folder");
    assert_eq!(ask(&rig, "place.revert", json!({ "item": "shop-2" })).await["commit"], head(&dir));
    assert!(!ran.exists(), "what the one inside is fetched with was run");
}

#[tokio::test]
async fn a_place_that_holds_no_repository_is_merged_in_as_ever_whatever_git_is_here() {
    for said in ["git version 2.39.5", "something else altogether", "git version 2.45.0", "git version 3.0.1"]
    {
        let rig = saying(said).await;
        let dir = shop(&rig).await;
        // One made is merged in the project's own folder, and one brought up to date in the lane.
        let (at, _) = worked(&rig, &dir, "shop-1").await;
        commit(&at, ".gitattributes", "LIST.md merge=union\n", "How it is merged");
        commit(&at, "LIST.md", "one\nthe lane's\n", "The lane's list");
        commit(&dir, "LIST.md", "one\nthe shop's\n", "The shop's list");
        let came = ask(&rig, "place.merge", json!({ "item": "shop-1", "bring": true })).await;
        assert_eq!(came["came"], "merged", "{said}: {came}");
        for branch in ["main", "lane/shop-1"] {
            let moved = last_moved(&dir, branch);
            assert!(moved.contains("Merge made by"), "{said}: {branch} was moved another way: {moved}");
        }
        // One that conflicts is left under way there, for whoever works it to end.
        let (at, _) = worked(&rig, &dir, "shop-2").await;
        commit(&at, "TILL.md", "the lane's\n", "The lane's till");
        commit(&dir, "TILL.md", "the shop's\n", "The shop's till");
        let came = ask(&rig, "place.merge", json!({ "item": "shop-2", "bring": true })).await;
        assert_eq!((&came["begun"], &came["files"]), (&json!(true), &json!(["TILL.md"])), "{said}: {came}");
    }
}

#[tokio::test]
async fn a_project_cloned_in_part_is_fetched_for_in_its_own_folder_whatever_lanes_it_has() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let far = rig.dir.join("far");
    git(&dir, &["clone", "--quiet", "--bare", ".", far.to_str().unwrap()]);
    for key in ["uploadpack.allowFilter", "uploadpack.allowAnySHA1InWant"] {
        git(&far, &["config", key, "true"]);
    }
    let theirs = rig.dir.join("theirs");
    git(&rig.dir, &["clone", "--quiet", far.to_str().unwrap(), theirs.to_str().unwrap()]);
    git(&theirs, &["checkout", "--quiet", "-b", "more"]);
    commit(&theirs, "more.md", "more\n", "More");
    git(&theirs, &["push", "--quiet", "origin", "more"]);
    git(&dir, &["remote", "add", "origin", &format!("file://{}", far.display())]);
    git(&dir, &["fetch", "--quiet", "--filter=blob:none", "origin"]);
    // A lane is a worktree with a `.git` of its own in the project's folder, and is no repository made there.
    worked(&rig, &dir, "shop-1").await;
    git(&dir, &["branch", "--quiet", "--no-track", "lane/shop-2", "origin/more"]);
    let came = ask(&rig, "place.merge", json!({ "item": "shop-2" })).await;
    assert_eq!(came["came"], "merged", "{came}");
    assert_eq!(std::fs::read_to_string(dir.join("more.md")).unwrap(), "more\n");
}
