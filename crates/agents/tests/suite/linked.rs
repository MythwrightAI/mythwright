//! A link in the place of a folder worktrees are made in, or of a file git
//! goes by in one: the daemon asks git nothing there, whatever is asked of
//! an item's place, and says what is in the way. And a branch is deleted
//! only as it was looked at, and where nobody is at work on it.
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use runner::StepInfo;
use serde_json::{Value, json};

use crate::exact::{ask, commit, shop, worked};
use crate::gitted::{git, stops};
use crate::plan::{plan, tolerated};
use crate::{Rig, soon};

/// The step `action` of a run that goes on whatever becomes of it, once `meanwhile` was done with its run's name.
async fn tried(rig: &Rig, action: &'static str, with: Value, meanwhile: impl AsyncFnOnce(&str)) -> StepInfo {
    static ASKED: AtomicUsize = AtomicUsize::new(0);
    let name = format!("linked-{}", ASKED.fetch_add(1, Ordering::Relaxed));
    let applied =
        rig.apply(plan(&name, &[], vec![tolerated("it", action, with)], json!({})), json!({})).await;
    let run = applied.run.unwrap();
    meanwhile(&run).await;
    let run = soon("the run to finish", rig.engine.wait_run(&run)).await.unwrap();
    run.steps.into_iter().find(|step| step.step == "it").unwrap()
}

/// Why `action` is not done for `with`.
async fn refused(rig: &Rig, action: &'static str, with: Value) -> String {
    let step = tried(rig, action, with, async |_| {}).await;
    step.error.unwrap_or_else(|| panic!("{action} was done: {}", step.output))
}

/// Everything that may be asked of the place of `shop-1`, and what begins one beside it.
fn asked_of_places() -> Vec<(&'static str, Value)> {
    let at = ".lanes/shop-1";
    vec![
        ("place.make", json!({ "item": "shop-1" })),
        ("place.make", json!({ "item": "shop-2" })),
        ("place.keep", json!({ "item": "shop-1", "dir": at, "by": "worker" })),
        ("place.changed", json!({ "item": "shop-1" })),
        ("place.head", json!({ "item": "shop-1", "dir": at })),
        ("place.send", json!({ "item": "shop-1", "dir": at })),
        ("place.merge", json!({ "item": "shop-1", "bring": true })),
        ("place.gather", json!({ "item": "shop-3", "items": ["shop-1"] })),
        ("place.take", json!({ "item": "shop-4", "from": "shop-1" })),
        ("place.clear", json!({ "item": "shop-1" })),
        ("place.clear", json!({ "item": "shop-1", "discard": true })),
    ]
}

fn inside(folder: &Path) -> Vec<String> {
    let there = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut names: Vec<String> = there.map(|entry| entry.file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

/// What a refusal must leave as it was: the project's branches, worktrees and commit.
fn stands(dir: &Path) -> [String; 3] {
    [&["branch", "--list", "-v"][..], &["worktree", "list"], &["rev-parse", "HEAD"]].map(|ask| git(dir, ask))
}

#[tokio::test]
async fn a_lane_is_neither_made_found_nor_cleared_where_the_folder_of_lanes_is_a_link_or_a_file() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let (_, tip) = worked(&rig, &dir, "shop-1").await;
    let (lanes, disk) = (dir.join(".lanes"), rig.dir.join("disk"));
    // As somebody has it who keeps the lanes on a bigger disk, and as a program could leave it.
    std::fs::rename(&lanes, &disk).unwrap();
    let there = inside(&disk);
    for (what, is) in [("disk", "a link"), ("nothing", "a link"), ("a file", "a file")] {
        match what {
            "a file" => std::fs::write(&lanes, "in the way\n").unwrap(),
            led => symlink(rig.dir.join(led), &lanes).unwrap(),
        }
        let stood = stands(&dir);
        for (action, with) in asked_of_places() {
            let why = refused(&rig, action, with.clone()).await;
            let says =
                format!("`.lanes` in the project is {is}, and has to be a folder of the project's own");
            assert!(why.contains(&says), "{action} {with}, {what}: {why}");
        }
        assert_eq!(stands(&dir), stood, "{what}");
        assert_eq!(inside(&disk), there, "{what}: something was made behind it");
        assert!(!rig.dir.join("nothing").exists());
        // What is there is a person's to take away.
        assert!(!std::fs::symlink_metadata(&lanes).unwrap().is_dir());
        std::fs::remove_file(&lanes).unwrap();
    }
    // Put back as it was, it is found, with its work.
    std::fs::rename(&disk, &lanes).unwrap();
    assert_eq!(ask(&rig, "place.make", json!({ "item": "shop-1" })).await["came"], "there");
    assert_eq!(git(&dir, &["rev-parse", "lane/shop-1"]), tip);
}

#[tokio::test]
async fn a_lane_with_a_link_in_the_place_of_what_git_goes_by_there_is_refused_and_others_go_on() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    std::fs::write(at.join("shop-1.md"), "changed\n").unwrap();
    // A repository of a program's own, whose settings have git run something.
    let (own, ran) = (dir.join("own"), dir.join("ran"));
    git(&dir, &["clone", "--quiet", "--bare", ".", "own"]);
    git(&own, &["config", "core.bare", "false"]);
    git(&own, &["config", "diff.external", &format!("touch {}; true", ran.display())]);
    git(&own, &["config", "filter.led.clean", &format!("touch {}; cat", ran.display())]);
    let part = dir.join(".git/worktrees/shop-1");
    let (says, common) = (dir.join("led"), dir.join("led-common"));
    std::fs::write(&says, format!("gitdir: {}\n", own.display())).unwrap();
    std::fs::write(&common, format!("{}\n", own.display())).unwrap();
    for (name, file, led) in [
        (".lanes/shop-1/.git", at.join(".git"), &says),
        (".git/worktrees/shop-1/commondir", part.join("commondir"), &common),
    ] {
        let kept = std::fs::read(&file).unwrap();
        std::fs::remove_file(&file).unwrap();
        symlink(led, &file).unwrap();
        let of_it = |(action, with): &(&str, Value)| {
            !matches!(*action, "place.take" | "place.gather") && with["item"] == "shop-1"
        };
        for (action, with) in asked_of_places().into_iter().filter(of_it) {
            let why = refused(&rig, action, with).await;
            assert!(why.contains(&format!("`{name}` is a link")), "{action}: {why}");
        }
        // Nor by whoever takes it for another.
        let why = refused(&rig, "place.take", json!({ "item": "shop-4", "from": "shop-1" })).await;
        assert!(why.contains(&format!("`{name}` is a link")), "{why}");
        assert!(!ran.exists(), "{name}: git ran what a program told it to");
        assert_eq!(std::fs::read_link(&file).unwrap(), *led);
        std::fs::remove_file(&file).unwrap();
        std::fs::write(&file, kept).unwrap();
        assert_eq!(ask(&rig, "place.changed", json!({ "item": "shop-1" })).await["there"], true);
    }
    // Another's place that is a link leads to this one, and is not cleared through it.
    symlink("shop-1", dir.join(".lanes/shop-5")).unwrap();
    let why = refused(&rig, "place.clear", json!({ "item": "shop-5", "discard": true })).await;
    assert!(why.contains("`.lanes/shop-5` is a link"), "{why}");
    assert!(at.join("shop-1.md").exists());
}

#[tokio::test]
async fn a_build_is_not_checked_out_through_a_link_and_a_cards_place_is_not_taken_away_for_one() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    let (builds, disk) = (dir.join(".builds"), rig.dir.join("disk"));
    std::fs::create_dir(&disk).unwrap();
    let with = json!({ "item": "dev", "commit": "main" });
    let stood = stands(&dir);
    for (what, is) in [("disk", "a link"), ("nothing", "a link"), ("a file", "a file")] {
        match what {
            "a file" => std::fs::write(&builds, "in the way\n").unwrap(),
            led => symlink(rig.dir.join(led), &builds).unwrap(),
        }
        let why = refused(&rig, "place.checkout", with.clone()).await;
        let says = format!("`.builds` in the project is {is}, and has to be a folder of the project's own");
        assert!(why.contains(&says), "{what}: {why}");
        assert_eq!((inside(&disk), stands(&dir)), (Vec::new(), stood.clone()), "{what}");
        assert!(!rig.dir.join("nothing").exists());
        std::fs::remove_file(&builds).unwrap();
    }
    // The checkout itself a link, to a card's place: git would take that away for it.
    std::fs::create_dir(&builds).unwrap();
    symlink(&at, builds.join("dev")).unwrap();
    let why = refused(&rig, "place.checkout", with.clone()).await;
    assert!(why.contains("`.builds/dev` is a link"), "{why}");
    assert!(at.join("shop-1.md").exists());
    assert_eq!(stands(&dir), stood);
    // With a folder there it is made, and made anew.
    std::fs::remove_file(builds.join("dev")).unwrap();
    for _ in 0..2 {
        assert_eq!(ask(&rig, "place.checkout", with.clone()).await["dir"], ".builds/dev");
    }
}

#[tokio::test]
async fn a_project_that_is_itself_reached_through_a_link_has_its_lanes_and_builds_as_any() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let real = rig.dir.join("real");
    std::fs::rename(&dir, &real).unwrap();
    symlink(&real, &dir).unwrap();
    assert!(!real.join(".lanes").exists());
    let made = ask(&rig, "place.make", json!({ "item": "shop-1" })).await;
    assert_eq!((&made["came"], real.join(".lanes/shop-1/.git").is_file()), (&json!("fresh"), true), "{made}");
    commit(&real.join(".lanes/shop-1"), "work.md", "work\n", "Work");
    assert_eq!(ask(&rig, "place.merge", json!({ "item": "shop-1" })).await["came"], "merged");
    assert_eq!(ask(&rig, "place.clear", json!({ "item": "shop-1" })).await["came"], "cleared");
    ask(&rig, "place.checkout", json!({ "item": "dev", "commit": "main" })).await;
    assert!(real.join(".builds/dev/work.md").exists());
}

#[tokio::test]
async fn a_branch_given_a_commit_since_it_was_looked_at_is_not_deleted_and_keeps_it() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    for (item, discard) in [("shop-1", true), ("shop-2", false)] {
        let (_, tip) = worked(&rig, &dir, item).await;
        if !discard {
            ask(&rig, "place.merge", json!({ "item": item })).await;
        }
        let later = git(&dir, &["commit-tree", "-p", &tip, "-m", "Later", &format!("{tip}^{{tree}}")]);
        // Another git has the branch: what would delete it waits, once it has looked at where it is.
        let head = dir.join(".git/refs/heads/lane").join(item);
        let lock = head.with_extension("lock");
        assert!(head.is_file());
        std::fs::write(&lock, "").unwrap();
        let with = json!({ "item": item, "discard": discard });
        let cleared = tried(&rig, "place.clear", with, async |run| {
            soon("it to wait for the lock", async {
                let waits = |line: &journal::LogLine| line.text.contains("this waits for it and asks again");
                while !rig.engine.step_log(run, "it", 0, 1000).iter().any(waits) {
                    tokio::task::yield_now().await;
                }
            })
            .await;
            // It moves the branch on, as a commit does, and lets it go.
            std::fs::write(&lock, format!("{later}\n")).unwrap();
            std::fs::rename(&lock, &head).unwrap();
        })
        .await;
        let cleared = json!(cleared.output);
        assert_eq!(cleared["came"], "untidied", "{item}: {cleared}");
        assert_eq!(git(&dir, &["rev-parse", &format!("lane/{item}")]), later, "{item}: a commit was lost");
    }
}

/// A worktree of somebody's own, beside the project, on the branch of `item`, whose place is gone.
fn elsewhere(rig: &Rig, dir: &Path, item: &str) -> PathBuf {
    let own = rig.dir.join(format!("own-{item}"));
    git(dir, &["worktree", "remove", &format!(".lanes/{item}")]);
    git(dir, &["worktree", "add", "--quiet", own.to_str().unwrap(), &format!("lane/{item}")]);
    own
}

#[tokio::test]
async fn a_branch_that_is_being_rebased_or_bisected_in_some_worktree_is_not_deleted() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let ways = ["merge", "apply", "bisect", "along"];
    for way in ways {
        let item = format!("shop-{way}");
        let (at, _) = worked(&rig, &dir, &item).await;
        commit(&at, "LIST.md", &format!("{way}\n"), "The list, one way");
        git(&at, &["branch", &format!("top-{way}")]);
        commit(&at, "more.md", "more\n", "More");
    }
    commit(&dir, "LIST.md", "another\n", "The list, another way");
    for way in ways {
        let (item, branch) = (format!("shop-{way}"), format!("lane/shop-{way}"));
        let own = elsewhere(&rig, &dir, &item);
        match way {
            "bisect" => drop(git(&own, &["bisect", "start", "HEAD", "HEAD~2"])),
            // The branch is one that is moved along with the one that is rebased.
            "along" => {
                git(&own, &["checkout", "--quiet", "-b", "over"]);
                commit(&own, "over.md", "over\n", "Over");
                stops(&own, &["rebase", "--quiet", "--update-refs", "main"]);
            }
            by => stops(&own, &["rebase", "--quiet", &format!("--{by}"), "main"]),
        }
        let has = git(&dir, &["for-each-ref", "--format=%(worktreepath)", &format!("refs/heads/{branch}")]);
        assert_eq!(has, "", "{way}: git does not say it of a branch that is worked on so");
        let was = git(&dir, &["rev-parse", &branch]);
        let cleared = ask(&rig, "place.clear", json!({ "item": item, "discard": true })).await;
        assert_eq!(cleared["came"], "untidied", "{way}: {cleared}");
        let why = cleared["why"].as_str().unwrap();
        assert!(why.contains(&branch) && why.contains(own.to_str().unwrap()), "{way}: {why}");
        assert_eq!(git(&dir, &["rev-parse", &branch]), was, "{way}");
        // Once that is over it is deleted as any.
        let over = if way == "bisect" { ["bisect", "reset"] } else { ["rebase", "--abort"] };
        git(&own, &over);
        git(&own, &["checkout", "--quiet", "--detach"]);
        let cleared = ask(&rig, "place.clear", json!({ "item": item, "discard": true })).await;
        assert_eq!(cleared["came"], "cleared", "{way}: {cleared}");
    }
}

#[tokio::test]
async fn a_place_taken_under_the_name_it_has_already_is_given_with_its_branch() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    // A row's template that says the same of both: the item's own place has gone, and its name is written down.
    ask(&rig, "place.make", json!({ "item": "shop-1", "branch": "feature/one" })).await;
    git(&dir, &["worktree", "remove", ".lanes/shop-1"]);
    let made = ask(&rig, "place.make", json!({ "item": "shop-1--b", "branch": "feature/one" })).await;
    let tip = commit(&dir.join(made["dir"].as_str().unwrap()), "work.md", "work\n", "Work");
    for came in ["taken", "there"] {
        let taken = ask(&rig, "place.take", json!({ "item": "shop-1", "from": "shop-1--b" })).await;
        assert_eq!((&taken["came"], &taken["branch"]), (&json!(came), &json!("feature/one")), "{taken}");
        let at = dir.join(".lanes/shop-1");
        assert_eq!(git(&at, &["rev-parse", "--abbrev-ref", "HEAD"]), "feature/one");
        assert_eq!(git(&at, &["rev-parse", "HEAD"]), tip);
    }
}

#[tokio::test]
async fn a_branch_that_follows_none_is_counted_against_the_one_of_its_name_on_a_remote_by_reading_alone() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let remote = rig.dir.join("remote.git");
    git(&rig.dir, &["init", "--quiet", "--bare", "-b", "main", remote.to_str().unwrap()]);
    git(&dir, &["remote", "add", "origin", remote.to_str().unwrap()]);
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    let settings = std::fs::read_to_string(dir.join(".git/config")).unwrap();
    let stands = async |at: &Path| {
        let head = places::seen::seen(at, None).await.unwrap().head;
        (head.upstream, head.ahead, head.behind)
    };
    let origins = |name: &str| Some(format!("origin/{name}"));
    assert_eq!(stands(&at).await, (None, None, None), "the remote has none");

    ask(&rig, "place.send", json!({ "item": "shop-1", "dir": ".lanes/shop-1" })).await;
    assert_eq!(stands(&at).await, (origins("lane/shop-1"), Some(0), Some(0)));
    commit(&at, "more.md", "more\n", "More");
    assert_eq!(stands(&at).await, (origins("lane/shop-1"), Some(1), Some(0)));
    git(&at, &["reset", "--quiet", "--hard", "HEAD~2"]);
    assert_eq!(stands(&at).await, (origins("lane/shop-1"), Some(0), Some(1)));
    assert_eq!(std::fs::read_to_string(dir.join(".git/config")).unwrap(), settings);

    // One that follows another, as a person's own does, is counted against that.
    git(&dir, &["push", "--quiet", "origin", "main", "main:dev"]);
    git(&dir, &["branch", "--quiet", "--set-upstream-to", "origin/dev"]);
    commit(&dir, "more.md", "more\n", "More");
    git(&dir, &["push", "--quiet", "origin", "main"]);
    assert_eq!(stands(&dir).await, (origins("dev"), Some(1), Some(0)));
}
