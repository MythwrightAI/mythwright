//! An item's work put into the project's branch as somebody looked at it
//! (`seen` of `place.merge` and `place.gather`), in a real repository: that
//! commit goes in and nothing the branch was given after it, each way a
//! branch goes in; the one thing that may have come after is the project's
//! branch merged into it; and asked again after a stop, what went in is
//! said to have, whatever has come since.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

use crate::plan::{plan, tolerated};
use crate::{Rig, ada};

const WAYS: [&str; 3] = ["merge", "squash", "rebase"];

/// What git says of `asked` in `dir`, which it must do.
fn git(dir: &Path, asked: &[&str]) -> String {
    let said = std::process::Command::new("git").arg("-C").arg(dir).args(asked).output().unwrap();
    let words = String::from_utf8_lossy(&said.stderr).into_owned();
    assert!(said.status.success(), "git {asked:?}: {words}");
    String::from_utf8_lossy(&said.stdout).trim().to_string()
}

fn write(at: &Path, file: &str, text: &str) {
    std::fs::write(at.join(file), text).unwrap();
}

/// `file` of `at` written and committed: the commit.
fn commit(at: &Path, file: &str, text: &str, says: &str) -> String {
    write(at, file, text);
    git(at, &["add", "-A"]);
    git(at, &["commit", "--quiet", "-m", says]);
    git(at, &["rev-parse", "HEAD"])
}

/// A shop in a repository of its own, with one commit.
async fn shop(rig: &Rig) -> PathBuf {
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let dir = rig.studio.projects.dir_of("shop").unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "--quiet", "-b", "main"]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    write(&dir, ".gitignore", ".lanes/\n");
    commit(&dir, "LIST.md", "one\n", "Begin");
    dir.canonicalize().unwrap()
}

/// What `action` answers for `with`.
async fn ask(rig: &Rig, action: &'static str, with: Value) -> Value {
    static ASKED: AtomicUsize = AtomicUsize::new(0);
    let name = format!("exact-{}", ASKED.fetch_add(1, Ordering::Relaxed));
    let run = rig.run(plan(&name, &[], vec![tolerated("it", action, with)], json!({})), json!({})).await;
    let step = run.steps.iter().find(|step| step.step == "it").unwrap();
    assert!(step.error.is_none(), "{action}: {:?}", step.error);
    json!(step.output)
}

/// The place of `item`, made, with one commit of its own: where it is, and that commit.
async fn worked(rig: &Rig, dir: &Path, item: &str) -> (PathBuf, String) {
    let made = ask(rig, "place.make", json!({ "item": item })).await;
    let at = dir.join(made["dir"].as_str().unwrap());
    let seen = commit(&at, &format!("{item}.md"), "looked at\n", "What was looked at");
    (at, seen)
}

fn head(dir: &Path) -> String {
    git(dir, &["rev-parse", "HEAD"])
}

/// Nothing of an action's own is left: no checkout beside the item's place, no merge under way, nothing put forward.
fn tidy(dir: &Path) {
    assert!(!git(dir, &["worktree", "list"]).contains("--seen"), "{}", git(dir, &["worktree", "list"]));
    assert_eq!(git(dir, &["status", "--porcelain"]), "");
    assert!(!dir.join(".git/MERGE_HEAD").exists());
}

#[tokio::test]
async fn a_commit_made_after_the_one_looked_at_is_not_merged_any_way_and_the_projects_branch_is_as_it_was() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    for way in WAYS {
        let item = format!("{way}-1");
        let (at, seen) = worked(&rig, &dir, &item).await;
        let later = commit(&at, "later.md", "not looked at\n", "What came later");
        let was = head(&dir);
        let with = json!({ "item": item, "as": way, "bring": true, "seen": seen });
        let came = ask(&rig, "place.merge", with.clone()).await;
        assert_eq!((&came["came"], &came["tip"]), (&json!("later"), &json!(later)), "{way}: {came}");
        assert_eq!(came["after"], json!([{ "commit": later, "subject": "What came later" }]), "{way}");
        let why = format!("one commit came after it: {} What came later", &later[..10]);
        assert_eq!(came["why"], json!(why), "{way}");
        assert_eq!((head(&dir), head(&at)), (was, later), "{way}: nothing moved");
        tidy(&dir);

        // Looked at again, as it is now, it goes in.
        let again = head(&at);
        let came =
            ask(&rig, "place.merge", json!({ "item": item, "as": way, "bring": true, "seen": again })).await;
        assert_eq!(came["came"], "merged", "{way}: {came}");
        assert_eq!(std::fs::read_to_string(dir.join("later.md")).unwrap(), "not looked at\n", "{way}");
        tidy(&dir);
        // Its work being in, its branch goes with its place.
        let cleared = ask(&rig, "place.clear", json!({ "item": item })).await;
        assert_eq!(cleared["came"], "cleared", "{way}: {cleared}");
        assert_eq!(git(&dir, &["branch", "--list", &format!("lane/{item}")]), "", "{way}");
        git(&dir, &["rm", "--quiet", "later.md"]);
        git(&dir, &["commit", "--quiet", "-m", "Begin the next"]);
    }
}

#[tokio::test]
async fn asked_again_once_it_went_in_it_is_said_to_have_and_what_came_since_stays_out() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    for way in WAYS {
        let item = format!("{way}-1");
        let (at, seen) = worked(&rig, &dir, &item).await;
        let was = head(&dir);
        let with = json!({ "item": item, "as": way, "bring": true, "seen": seen });
        let came = ask(&rig, "place.merge", with.clone()).await;
        assert_eq!((&came["came"], &came["was"]), (&json!("merged"), &json!(was)), "{way}: {came}");
        let merged = head(&dir);
        assert_ne!(merged, was, "{way}");
        // The answer was lost to a stop: as it was, and with a commit made meanwhile.
        let came = ask(&rig, "place.merge", with.clone()).await;
        assert_eq!((came["came"].as_str(), head(&dir)), (Some("merged"), merged.clone()), "{way}: {came}");
        let later = commit(&at, "later.md", "not looked at\n", "What came later");
        let came = ask(&rig, "place.merge", with).await;
        assert_eq!((&came["came"], &came["was"]), (&json!("merged"), &json!(was)), "{way}: {came}");
        assert_eq!(came["after"][0]["commit"], json!(later), "{way}: what stayed out is said");
        assert_eq!(head(&dir), merged, "{way}: once, and only what was seen");
        assert!(!dir.join("later.md").exists(), "{way}");
        // And its branch, which has what is nowhere else, is kept.
        let cleared = ask(&rig, "place.clear", json!({ "item": item })).await;
        assert_eq!(cleared["came"], "branch_kept", "{way}: {cleared}");
        tidy(&dir);
    }
}

#[tokio::test]
async fn the_projects_branch_merged_into_what_was_looked_at_is_all_that_may_have_come_after() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    for way in WAYS {
        // It says of itself how the list is merged, which the project's folder does not: it conflicts there, and
        // goes in once the project's branch is merged into it, in its place.
        let item = format!("{way}-1");
        let made = ask(&rig, "place.make", json!({ "item": item })).await;
        let at = dir.join(made["dir"].as_str().unwrap());
        let list = std::fs::read_to_string(dir.join("LIST.md")).unwrap();
        write(&at, ".gitattributes", "LIST.md merge=union\n");
        let seen = commit(&at, "LIST.md", &format!("{list}theirs {way}\n"), "What was looked at");
        commit(&dir, "LIST.md", &format!("{list}ours {way}\n"), "Meanwhile");
        let with = json!({ "item": item, "as": way, "bring": true, "seen": seen });
        let came = ask(&rig, "place.merge", with.clone()).await;
        assert_eq!(came["came"], "merged", "{way}: {came}");
        let list = std::fs::read_to_string(dir.join("LIST.md")).unwrap();
        assert!(list.contains(&format!("theirs {way}")) && list.contains(&format!("ours {way}")), "{list}");
        assert_eq!(git(&at, &["rev-parse", "HEAD^1"]), seen, "{way}: the one seen, and the project's branch");
        let merged = head(&dir);
        // Asked again, it is known for what went in.
        assert_eq!(ask(&rig, "place.merge", with).await["came"], "merged", "{way}");
        assert_eq!(head(&dir), merged, "{way}");
        tidy(&dir);
        assert_eq!(ask(&rig, "place.clear", json!({ "item": item })).await["came"], "cleared", "{way}");
        // The next begins with the list merged as git does by itself.
        git(&dir, &["rm", "--quiet", ".gitattributes"]);
        git(&dir, &["commit", "--quiet", "-m", "Begin the next"]);
    }

    // The same merge with anything else put into it is not that, though its parents are.
    let (at, seen) = worked(&rig, &dir, "slipped").await;
    commit(&dir, "ours.md", "ours\n", "Meanwhile");
    let was = head(&dir);
    git(&at, &["merge", "--quiet", "--no-commit", "main"]);
    let slipped = commit(&at, "slipped.md", "not looked at\n", "Merge main into lane/slipped");
    let came = ask(&rig, "place.merge", json!({ "item": "slipped", "bring": true, "seen": seen })).await;
    assert_eq!((&came["came"], &came["tip"]), (&json!("later"), &json!(slipped)), "{came}");
    assert_eq!(head(&dir), was);
    tidy(&dir);
    // Nor is another item's branch merged into it.
    let (other, _) = worked(&rig, &dir, "other").await;
    git(&at, &["reset", "--quiet", "--hard", &seen]);
    git(&at, &["merge", "--quiet", "--no-edit", &head(&other)]);
    let came = ask(&rig, "place.merge", json!({ "item": "slipped", "bring": true, "seen": seen })).await;
    assert_eq!((came["came"].as_str(), head(&dir)), (Some("later"), was), "{came}");
}

#[tokio::test]
async fn a_merge_of_it_cut_off_by_a_stop_is_called_off_though_the_branch_has_moved_on() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    for way in ["merge", "squash"] {
        let item = format!("{way}-1");
        let (at, seen) = worked(&rig, &dir, &item).await;
        let was = head(&dir);
        match way {
            "merge" => git(&dir, &["merge", "--quiet", "--no-ff", "--no-commit", &seen]),
            _ => git(&dir, &["merge", "--quiet", "--squash", &seen]),
        };
        commit(&at, "later.md", "not looked at\n", "What came later");
        let came = ask(&rig, "place.merge", json!({ "item": item, "as": way, "seen": seen })).await;
        assert_eq!((came["came"].as_str(), head(&dir)), (Some("later"), was), "{way}: {came}");
        tidy(&dir);
    }
}

#[tokio::test]
async fn a_branch_moved_back_written_anew_or_gone_is_no_longer_what_was_looked_at() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let (at, first) = worked(&rig, &dir, "shop-1").await;
    let seen = commit(&at, "second.md", "second\n", "Second");
    let was = head(&dir);
    let merge = json!({ "item": "shop-1", "seen": seen });
    git(&at, &["reset", "--quiet", "--hard", &first]);
    let back = ask(&rig, "place.merge", merge.clone()).await;
    assert!(back["why"].as_str().unwrap().contains(&format!("was moved to {}", &first[..10])), "{back}");
    let anew = commit(&at, "second.md", "another\n", "Second, again");
    let written = ask(&rig, "place.merge", merge.clone()).await;
    let why = written["why"].as_str().unwrap();
    assert!(why.contains("was written anew") && why.contains(&anew[..10]), "{written}");
    git(&dir, &["worktree", "remove", "--force", ".lanes/shop-1"]);
    git(&dir, &["branch", "--quiet", "-D", "lane/shop-1"]);
    let gone = ask(&rig, "place.merge", merge).await;
    assert_eq!(gone["why"], "lane/shop-1 is no longer there", "{gone}");
    for came in [back, written, gone] {
        assert_eq!(came["came"], "later", "{came}");
    }
    assert_eq!(head(&dir), was);
    // With none said, one with no branch has nothing to merge, as ever.
    assert_eq!(ask(&rig, "place.merge", json!({ "item": "shop-1" })).await["came"], "nothing");
}

#[tokio::test]
async fn with_no_commit_named_whatever_is_at_the_branchs_tip_goes_in_as_ever() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    for way in WAYS {
        let item = format!("{way}-1");
        let (at, _) = worked(&rig, &dir, &item).await;
        commit(&at, &format!("{way}-later.md"), "later\n", "What came later");
        let came = ask(&rig, "place.merge", json!({ "item": item, "as": way, "seen": "" })).await;
        assert_eq!(came["came"], "merged", "{way}: {came}");
        assert!(dir.join(format!("{way}-later.md")).exists(), "{way}");
    }
}

#[tokio::test]
async fn what_is_gathered_of_an_item_is_the_commit_looked_at_or_nothing_is() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let (at, seen) = worked(&rig, &dir, "shop-1").await;
    let gather = |seen: &str| json!({ "item": "train", "items": ["shop-1"], "seen": { "shop-1": seen } });
    let later = commit(&at, "later.md", "not looked at\n", "What came later");
    let came = ask(&rig, "place.gather", gather(&seen)).await;
    assert_eq!((&came["came"], &came["with"]), (&json!("later"), &json!("lane/shop-1")), "{came}");
    assert!(came["why"].as_str().unwrap().contains("What came later"), "{came}");
    assert!(!dir.join(".lanes/train").exists(), "nothing was made");
    let came = ask(&rig, "place.gather", gather(&later)).await;
    assert_eq!(came["came"], "gathered", "{came}");
    assert_eq!(git(&dir, &["rev-parse", "lane/train^2"]), later);
}

#[tokio::test]
async fn an_items_change_says_the_commit_it_was_read_at() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let (at, seen) = worked(&rig, &dir, "shop-1").await;
    let read = places::worked::worked(&dir, "shop-1", true).await.unwrap().unwrap();
    assert_eq!((read.head.as_str(), read.commits.len()), (seen.as_str(), 1));
    assert!(read.patch.contains("looked at") && read.stat.contains("shop-1.md"), "{read:?}");
    assert_eq!(places::worked::tip(&dir, "shop-1").await.unwrap(), Some(seen));
    let later = commit(&at, "later.md", "later\n", "What came later");
    assert_eq!(places::worked::tip(&dir, "shop-1").await.unwrap(), Some(later));
    assert_eq!(places::worked::tip(&dir, "shop-2").await.unwrap(), None);
}
