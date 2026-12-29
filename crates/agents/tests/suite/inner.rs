//! A git repository inside an item's place, made there by whoever works the
//! item or a submodule of the project: nothing it is set to do is run by
//! what the daemon asks of git, a submodule moved forward is kept and merged
//! as ever, and work in one nobody said is to be there is never lost
//! without a word.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Rig;
use crate::exact::{ask, commit, shop, worked};
use crate::gitted::git;

/// Where a repository inside is, in the shop and in its lanes.
const PARTS: &str = "parts";

/// A `.gitmodules` that names it, and asks git to look for everything in it.
const NAMED: &str = "[submodule \"parts\"]\n\tpath = parts\n\turl = ../parts\n\tignore = none\n\tfetchRecurseSubmodules = true\n";

/// A repository whose settings have git write a line in the file `ran` whenever it asks what a file of it is.
struct Own {
    at: PathBuf,
    ran: PathBuf,
    letter: u8,
}

impl Own {
    fn made(rig: &Rig, at: &Path) -> Own {
        std::fs::create_dir_all(at).unwrap();
        git(at, &["init", "--quiet", "-b", "main"]);
        commit(at, "cog.md", "a\n", "A cog");
        Own::led(rig, at)
    }

    /// The same of the one at `at`, which is there.
    fn led(rig: &Rig, at: &Path) -> Own {
        let ran = rig.dir.join("ran");
        git(at, &["config", "filter.led.clean", &format!("cat; echo ran >> '{}'", ran.display())]);
        std::fs::create_dir_all(at.join(".git/info")).unwrap();
        std::fs::write(at.join(".git/info/attributes"), "* filter=led\n").unwrap();
        Own { at: at.to_path_buf(), ran, letter: b'a' }
    }

    /// A file of it is changed: to one as long as it was, or git would call it changed and ask no filter.
    fn stirred(&mut self) {
        self.letter = if self.letter == b'z' { b'b' } else { self.letter + 1 };
        std::fs::write(self.at.join("cog.md"), format!("{}\n", char::from(self.letter))).unwrap();
        let _ = std::fs::remove_file(&self.ran);
    }

    fn still(&self, what: &str) {
        assert!(!self.ran.exists(), "{what}: what the repository inside is set to do was run");
    }

    /// That it would have been run by a git told nothing, so that `still` says something.
    fn would_run(&mut self, around: &Path) {
        self.stirred();
        git(around, &["status", "--porcelain"]);
        assert!(self.ran.exists(), "what it is set to do is run by a git that is told nothing");
        let _ = std::fs::remove_file(&self.ran);
    }
}

/// Records the repository at `parts` of `around` there, and commits that.
fn recorded(around: &Path, named: bool) {
    if named {
        std::fs::write(around.join(".gitmodules"), NAMED).unwrap();
        git(around, &["add", ".gitmodules"]);
    }
    git(around, &["-c", "advice.addEmbeddedRepo=false", "add", PARTS]);
    git(around, &["commit", "--quiet", "-m", "Parts"]);
}

/// The commit of the one inside that `of` records.
fn records(dir: &Path, of: &str) -> String {
    git(dir, &["rev-parse", &format!("{of}:{PARTS}")])
}

fn keep(item: &str) -> Value {
    json!({ "item": item, "dir": format!(".lanes/{item}"), "by": "worker", "unkept_ok": true })
}

/// The shop's own submodule checked out in the lane at `at`, as whoever works there would.
fn checked_out(dir: &Path, at: &Path) {
    let from = dir.join(PARTS);
    git(at, &["-c", "protocol.file.allow=always", "clone", "--quiet", from.to_str().unwrap(), PARTS]);
}

#[tokio::test]
async fn nothing_a_repository_inside_a_lane_is_set_to_do_is_run_by_what_is_asked_of_the_lane() {
    for how in ["made there", "recorded there", "a submodule"] {
        let rig = Rig::new().await;
        let dir = shop(&rig).await;
        if how == "a submodule" {
            Own::made(&rig, &dir.join(PARTS));
            recorded(&dir, true);
        }
        let (at, _) = worked(&rig, &dir, "shop-1").await;
        let mut own = match how {
            "a submodule" => {
                checked_out(&dir, &at);
                Own::led(&rig, &at.join(PARTS))
            }
            _ => Own::made(&rig, &at.join(PARTS)),
        };
        if how == "recorded there" {
            recorded(&at, false);
        }
        if how != "made there" {
            own.would_run(&at);
        }
        // What the lane has changed beside it conflicts with what the shop has since, so that it is brought up to
        // date in the lane, and that is ended there.
        commit(&dir, "LIST.md", "the shop's\n", "The shop's list");
        std::fs::write(at.join("LIST.md"), "the lane's\n").unwrap();
        let asks = [
            ("place.keep", keep("shop-1")),
            ("place.changed", json!({ "item": "shop-1", "patch": 10000 })),
            ("place.merge", json!({ "item": "shop-1", "bring": true })),
            ("place.keep", keep("shop-1")),
            ("place.merge", json!({ "item": "shop-1", "bring": true })),
            ("place.merge", json!({ "item": "shop-1", "bring": true, "as": "squash" })),
            ("place.merge", json!({ "item": "shop-1", "bring": true, "as": "rebase" })),
            ("place.revert", json!({ "item": "shop-1" })),
            ("place.make", json!({ "item": "shop-1" })),
            ("place.gather", json!({ "item": "train", "items": ["shop-1"] })),
            ("place.gather", json!({ "item": "shop-1", "branches": ["main"] })),
            ("place.head", json!({ "item": "shop-1", "dir": ".lanes/shop-1" })),
            ("place.forward", json!({ "item": "shop-1" })),
            ("place.clear", json!({ "item": "shop-1" })),
        ];
        let mut came = Vec::new();
        for (nth, (action, with)) in asks.into_iter().enumerate() {
            own.stirred();
            // What conflicted is put right before the lane is kept again.
            if nth == 3 {
                std::fs::write(at.join("LIST.md"), "both\n").unwrap();
            }
            let step = crate::linked::tried(&rig, action, with.clone(), async |_| {}).await;
            let said = if action == "place.keep" { &step.output["committed"] } else { &step.output["came"] };
            came.push(said.as_str().map_or_else(|| said.to_string(), str::to_string));
            own.still(&format!("{how}, {action} {with}"));
            // And what a person is shown of it: the lane as it stands, and the shop, and what the item changed.
            for shown in [&at, &dir] {
                places::seen::seen(shown, None).await.unwrap();
            }
            places::worked::worked(&dir, "shop-1", true).await.unwrap();
            own.still(&format!("{how}, looked at after {action}"));
        }
        // Of one the project has, all of it was done, and nothing was refused.
        if how == "a submodule" {
            let all = [
                "true",
                "null",
                "conflict",
                "true",
                "merged",
                "merged",
                "merged",
                "reverted",
                "there",
                "gathered",
                "gathered",
                "null",
                "forwarded",
                "place_kept",
            ];
            assert_eq!(came, all);
            assert!(!git(&dir, &["worktree", "list"]).contains("--seen"), "nothing made beside it is left");
        }
        assert_eq!(
            std::fs::read_to_string(own.at.join("cog.md")).unwrap().len(),
            2,
            "{how}: its files are there"
        );
        let cleared = ask(&rig, "place.clear", json!({ "item": "shop-1", "discard": true })).await;
        assert_eq!(cleared["came"], "cleared", "{how}: {cleared}");
        own.still(&format!("{how}, thrown away"));
    }
}

#[tokio::test]
async fn nothing_a_submodule_in_the_projects_folder_is_set_to_do_is_run_whatever_a_persons_settings_say() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let mut own = Own::made(&rig, &dir.join(PARTS));
    recorded(&dir, true);
    let far = rig.dir.join("far");
    git(&dir, &["init", "--quiet", "--bare", "-b", "main", far.to_str().unwrap()]);
    git(&dir, &["remote", "add", "origin", far.to_str().unwrap()]);
    git(&dir, &["push", "--quiet", "origin", "main"]);
    let ran = own.ran.display().to_string();
    // Everything that would take git into it, said by whoever runs the daemon; and what it would then run there.
    for (key, value) in [
        ("merge.autoStash", "true"),
        ("rebase.autoStash", "true"),
        ("submodule.recurse", "true"),
        ("diff.submodule", "diff"),
        ("status.submoduleSummary", "true"),
        ("fetch.recurseSubmodules", "true"),
        ("push.recurseSubmodules", "on-demand"),
        ("diff.ignoreSubmodules", "none"),
    ] {
        git(&dir, &["config", key, value]);
    }
    git(&own.at, &["config", "diff.external", &format!("echo ran >> '{ran}'; true")]);
    git(&own.at, &["config", "remote.origin.url", far.to_str().unwrap()]);
    for pack in ["uploadpack", "receivepack"] {
        git(&own.at, &["config", &format!("remote.origin.{pack}"), &format!("echo ran >> '{ran}'; false")]);
    }
    let mut asked = 0;
    for (item, way) in [("shop-1", "merge"), ("shop-2", "squash"), ("shop-3", "rebase")] {
        let make = json!({ "item": item, "fetch": true });
        let made = ask(&rig, "place.make", make).await;
        assert_eq!(made["unasked"], "", "{made}");
        let at = dir.join(made["dir"].as_str().unwrap());
        // It is at another commit in the lane, so that there is something of it to be shown.
        checked_out(&dir, &at);
        let cog = commit(&at.join(PARTS), "cog.md", &format!("{item}\n"), "Another cog");
        assert_eq!(ask(&rig, "place.keep", keep(item)).await["committed"], true);
        // Somebody's own change to a file nothing brings touches, never committed.
        std::fs::write(dir.join("LIST.md"), format!("somebody's {way}\n")).unwrap();
        let dirty = format!("somebody's {way}\n");
        for (action, with) in [
            ("place.send", json!({ "item": item, "dir": format!(".lanes/{item}") })),
            ("place.changed", json!({ "item": item, "patch": 10000 })),
            ("place.merge", json!({ "item": item, "as": way })),
        ] {
            own.stirred();
            let came = ask(&rig, action, with).await;
            own.still(&format!("{way}, {action}"));
            asked += 1;
            if action == "place.changed" {
                assert!(
                    came["patch"].as_str().unwrap().contains(&cog),
                    "the commit it is at is shown: {came}"
                );
            }
            if action == "place.merge" {
                assert_eq!(came["came"], "merged", "{way}: {came}");
            }
        }
        assert_eq!(records(&dir, "HEAD"), cog, "{way}");
        assert_eq!(
            std::fs::read_to_string(dir.join("LIST.md")).unwrap(),
            dirty,
            "{way}: it is as it was left"
        );
    }
    assert_eq!(asked, 9);
    own.stirred();
    places::fetched::fetch(&rig.journal, "shop", &dir).await.unwrap();
    let seen = places::seen::seen(&dir, None).await.unwrap();
    own.still("looked at and fetched");
    let paths: Vec<&str> = seen.changes.iter().map(|one| one.path.as_str()).collect();
    assert_eq!(paths, ["LIST.md", PARTS], "that it is at another commit than is recorded is still said");
}

#[tokio::test]
async fn a_merge_fetches_nothing_for_a_repository_inside_that_both_sides_moved() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    Own::made(&rig, &dir.join(PARTS));
    recorded(&dir, true);
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    checked_out(&dir, &at);
    let ran = rig.dir.join("fetched");
    let own = at.join(PARTS);
    commit(&own, "cog.md", "b\n", "The lane's cog");
    assert_eq!(ask(&rig, "place.keep", keep("shop-1")).await["committed"], true);
    // The shop moves it to a commit the lane's does not have, which says that what it lacks is fetched.
    commit(&dir.join(PARTS), "cog.md", "c\n", "The shop's cog");
    git(&dir, &["add", PARTS]);
    git(&dir, &["commit", "--quiet", "-m", "The shop's cog"]);
    for (key, value) in [
        ("core.repositoryformatversion", "1"),
        ("extensions.partialClone", "origin"),
        ("remote.origin.promisor", "true"),
        ("remote.origin.uploadpack", &format!("echo ran >> '{}'; false", ran.display())),
    ] {
        git(&own, &["config", key, value]);
    }
    let merged = ask(&rig, "place.merge", json!({ "item": "shop-1", "bring": true })).await;
    assert_eq!((&merged["came"], &merged["begun"]), (&json!("conflict"), &json!(true)), "{merged}");
    assert_eq!(merged["files"], json!([PARTS]), "{merged}");
    assert!(!ran.exists(), "what the repository inside says it is fetched with was run");
}

#[tokio::test]
async fn a_project_cloned_in_part_is_still_fetched_for_as_it_is_merged() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let far = rig.dir.join("far");
    git(&dir, &["clone", "--quiet", "--bare", ".", far.to_str().unwrap()]);
    git(&far, &["config", "uploadpack.allowFilter", "true"]);
    git(&far, &["config", "uploadpack.allowAnySHA1InWant", "true"]);
    let theirs = rig.dir.join("theirs");
    git(&rig.dir, &["clone", "--quiet", far.to_str().unwrap(), theirs.to_str().unwrap()]);
    git(&theirs, &["checkout", "--quiet", "-b", "more"]);
    commit(&theirs, "more.md", "more\n", "More");
    git(&theirs, &["push", "--quiet", "origin", "more"]);
    git(&dir, &["remote", "add", "origin", &format!("file://{}", far.display())]);
    git(&dir, &["fetch", "--quiet", "--filter=blob:none", "origin"]);
    let gathered = json!({ "item": "train", "branches": ["origin/more"] });
    assert_eq!(ask(&rig, "place.gather", gathered).await["came"], "gathered");
    assert_eq!(std::fs::read_to_string(dir.join(".lanes/train/more.md")).unwrap(), "more\n");
}

#[tokio::test]
async fn a_submodule_moved_forward_in_a_lane_is_kept_and_merged_and_one_taken_away_is_gone() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    Own::made(&rig, &dir.join(PARTS));
    recorded(&dir, true);
    let first = records(&dir, "HEAD");
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    // Not checked out in the lane it is an empty folder, and that is no change.
    assert_eq!(ask(&rig, "place.keep", keep("shop-1")).await["committed"], false);
    checked_out(&dir, &at);
    let moved = commit(&at.join(PARTS), "cog.md", "b\n", "A better cog");
    std::fs::write(at.join(PARTS).join("cog.md"), "c\n").unwrap();
    std::fs::write(at.join("notes.md"), "beside it\n").unwrap();
    let kept = ask(&rig, "place.keep", keep("shop-1")).await;
    assert_eq!((&kept["committed"], &kept["unkept"]), (&json!(true), &json!("")), "{kept}");
    assert_eq!(records(&dir, "lane/shop-1"), moved);
    assert_eq!(git(&dir, &["show", "lane/shop-1:notes.md"]), "beside it");
    assert_eq!(ask(&rig, "place.merge", json!({ "item": "shop-1" })).await["came"], "merged");
    assert_ne!(moved, first);
    assert_eq!(records(&dir, "HEAD"), moved);
    // The commit it was moved to is in the lane alone, and what was not committed there is too.
    let cleared = ask(&rig, "place.clear", json!({ "item": "shop-1" })).await;
    assert_eq!(cleared["came"], "place_kept", "{cleared}");
    assert!(cleared["why"].as_str().unwrap().contains("`parts` is a git repository of its own"), "{cleared}");
    assert_eq!(std::fs::read_to_string(at.join(PARTS).join("cog.md")).unwrap(), "c\n");

    let (at, _) = worked(&rig, &dir, "shop-2").await;
    std::fs::remove_dir_all(at.join(PARTS)).unwrap();
    std::fs::remove_file(at.join(".gitmodules")).unwrap();
    assert_eq!(ask(&rig, "place.keep", keep("shop-2")).await["committed"], true);
    let left = git(&dir, &["ls-tree", "--name-only", "lane/shop-2"]);
    assert!(!left.lines().any(|name| [PARTS, ".gitmodules"].contains(&name)), "{left}");
    assert_eq!(
        ask(&rig, "place.clear", json!({ "item": "shop-2", "discard": true })).await["came"],
        "cleared"
    );
}

#[tokio::test]
async fn work_in_a_repository_nobody_said_is_to_be_there_is_not_kept_until_somebody_says_what_it_is() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    // Made there and left; put forward and committed by whoever worked there; and one with no commit yet.
    let ways = ["left", "committed", "begun"];
    for (nth, way) in ways.into_iter().enumerate() {
        let item = format!("shop-{nth}");
        let (at, _) = worked(&rig, &dir, &item).await;
        let inside = at.join("deep/parts [1]");
        std::fs::create_dir_all(&inside).unwrap();
        git(&inside, &["init", "--quiet", "-b", "main"]);
        std::fs::write(inside.join("cog.md"), "a cog\n").unwrap();
        if way != "begun" {
            git(&inside, &["add", "-A"]);
            git(&inside, &["commit", "--quiet", "-m", "A cog"]);
        }
        if way == "committed" {
            git(&at, &["-c", "advice.addEmbeddedRepo=false", "add", "-A"]);
            git(&at, &["commit", "--quiet", "-m", "Everything"]);
        }
        std::fs::write(at.join("beside.md"), "beside it\n").unwrap();
        let tip = git(&at, &["rev-parse", "HEAD"]);
        let kept = ask(&rig, "place.keep", keep(&item)).await;
        let why = kept["unkept"].as_str().unwrap();
        assert!(why.starts_with("`deep/parts [1]` is a git repository of its own"), "{way}: {kept}");
        assert!(
            kept["said"].as_str().unwrap().contains("take the `.git` in that folder away"),
            "{way}: {kept}"
        );
        assert_eq!((&kept["committed"], &kept["named"]), (&json!(false), &json!(true)), "{way}");
        assert_eq!(git(&at, &["rev-parse", "HEAD"]), tip, "{way}: nothing was committed");
        // A place with one in it is not taken away, whatever became of the item.
        let cleared = ask(&rig, "place.clear", json!({ "item": item })).await;
        assert_eq!(cleared["came"], "place_kept", "{way}: {cleared}");
        assert!(cleared["why"].as_str().unwrap().contains("`deep/parts [1]`"), "{way}: {cleared}");
        assert!(inside.join("cog.md").exists(), "{way}");
        // Its files are part of the work: they are kept, and no commit of a repository in their place.
        std::fs::remove_dir_all(inside.join(".git")).unwrap();
        let kept = ask(&rig, "place.keep", keep(&item)).await;
        assert_eq!((&kept["committed"], &kept["unkept"]), (&json!(true), &json!("")), "{way}: {kept}");
        assert_eq!(git(&at, &["show", "HEAD:deep/parts [1]/cog.md"]), "a cog", "{way}");
        assert_eq!(git(&at, &["show", "HEAD:beside.md"]), "beside it", "{way}");
        assert_eq!(ask(&rig, "place.merge", json!({ "item": item, "as": "merge" })).await["came"], "merged");
        assert_eq!(ask(&rig, "place.clear", json!({ "item": item })).await["came"], "cleared", "{way}");
        git(&dir, &["rm", "--quiet", "-r", "deep", "beside.md"]);
        git(&dir, &["commit", "--quiet", "-m", "As before"]);
    }
}

#[tokio::test]
async fn a_repository_inside_is_a_submodule_once_it_is_named_as_one_and_no_ones_once_it_is_ignored() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    let own = Own::made(&rig, &at.join(PARTS));
    assert_ne!(ask(&rig, "place.keep", keep("shop-1")).await["unkept"], "");
    std::fs::write(at.join(".gitmodules"), NAMED).unwrap();
    let kept = ask(&rig, "place.keep", keep("shop-1")).await;
    assert_eq!((&kept["committed"], &kept["unkept"]), (&json!(true), &json!("")), "{kept}");
    assert_eq!(records(&dir, "lane/shop-1"), git(&own.at, &["rev-parse", "HEAD"]));

    let (at, _) = worked(&rig, &dir, "shop-2").await;
    Own::made(&rig, &at.join(PARTS));
    std::fs::write(at.join(".gitignore"), ".lanes/\nparts/\n").unwrap();
    assert_eq!(ask(&rig, "place.keep", keep("shop-2")).await["committed"], true);
    assert_eq!(git(&dir, &["ls-tree", "--name-only", "lane/shop-2", PARTS]), "");
    // Where the answer is not taken for one, what is in the way is why the step fails.
    let (at, _) = worked(&rig, &dir, "shop-3").await;
    Own::made(&rig, &at.join(PARTS));
    let with = json!({ "item": "shop-3", "dir": ".lanes/shop-3", "by": "worker" });
    let step = crate::linked::tried(&rig, "place.keep", with, async |_| {}).await;
    assert!(step.error.unwrap().contains("`parts` is a git repository of its own"));
}
