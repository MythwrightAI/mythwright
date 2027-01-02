//! What the daemon does with a card writes nothing in the repository's
//! settings, so what a wall laid on them as a program started is there for
//! as long as the program runs: a card given a place, merged, sent, cleared,
//! thrown away, its place given to another. And a branch with a name of its
//! own is found where that is written now, and where a program from before
//! wrote it.
#![cfg(unix)]

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use hosting::Shown;
use hosting::repository::{self, Git};
use serde_json::json;

use crate::Rig;
use crate::behind::{Program, changes};
use crate::exact::{ask, commit, shop, worked};
use crate::gitted::git;

/// The settings of the shop as they are when a program starts, and a
/// program that may write the repository, begun in the shop itself.
struct Held {
    settings: PathBuf,
    kept: Vec<Kept>,
    ran: PathBuf,
    program: Option<Program>,
}

/// A file of settings: what was in it, and it open since then. One that another was put in the place of has no name
/// left.
struct Kept {
    at: PathBuf,
    were: String,
    file: std::fs::File,
}

impl Kept {
    fn from_now(at: PathBuf) -> Kept {
        Kept { were: std::fs::read_to_string(&at).unwrap(), file: std::fs::File::open(&at).unwrap(), at }
    }

    fn still(&self, what: &str) {
        let at = self.at.display();
        assert_eq!(std::fs::read_to_string(&self.at).unwrap(), self.were, "{what}: {at}");
        assert_eq!(self.file.metadata().unwrap().nlink(), 1, "{what}: another was put in the place of {at}");
    }
}

impl Held {
    fn from_now(dir: &Path) -> Held {
        // And settings of each worktree's own, as git keeps them where it is told to: the project's here.
        git(dir, &["config", "extensions.worktreeConfig", "true"]);
        git(dir, &["config", "--worktree", "shop.own", "yes"]);
        let settings = dir.join(".git/config");
        let walls = crate::system_walls();
        let program = match walls.can() {
            Ok(()) => {
                let mut shown = Shown::starting_in(dir);
                assert_eq!(repository::show_whole(&mut shown, dir), None);
                assert_eq!(repository::show(&mut shown, Git::Write, dir, None), None);
                Some(Program::behind(&walls, &shown))
            }
            Err(why) => {
                println!("asked of the file alone: this system holds no wall ({why})");
                None
            }
        };
        let kept = [settings.clone(), dir.join(".git/config.worktree")].map(Kept::from_now).into();
        Held { ran: dir.join("ran"), settings, kept, program }
    }

    /// Looks after the settings of the worktree of `item` too, from now on.
    fn and_of(&mut self, item: &str) {
        let part = self.settings.with_file_name("worktrees").join(item);
        self.kept.push(Kept::from_now(part.join("config.worktree")));
    }

    /// After `what`, they are the same file with the same in it, and the
    /// program has no way to have git outside run anything.
    fn still(&mut self, what: &str) {
        let at = self.settings.display().to_string();
        if let Some(program) = &mut self.program {
            let runs = format!(
                "printf '[core]\\n\\tfsmonitor = \"touch {}; false\"\\n' >> '{at}'",
                self.ran.display()
            );
            assert_ne!(program.tells(&runs).0, 0, "{what}: the program wrote the settings");
            let dir = self.settings.parent().unwrap();
            let names = ["config", "config.worktree", "commondir", "hooks", "modules", "lanes"];
            program.cannot(&names.iter().flat_map(|name| changes(&dir.join(name))).collect::<Vec<_>>());
        }
        self.kept.iter().for_each(|kept| kept.still(what));
        git(self.settings.parent().unwrap().parent().unwrap(), &["status", "--porcelain"]);
        assert!(!self.ran.exists(), "{what}: git ran, with no wall, what a program behind one told it to");
    }
}

fn branches(dir: &Path) -> Vec<String> {
    git(dir, &["branch", "--format=%(refname:short)"]).lines().map(String::from).collect()
}

/// A remote of the shop's, beside it, with what the shop has.
fn remote(rig: &Rig, dir: &Path) -> PathBuf {
    let at = rig.dir.join("remote.git");
    git(&rig.dir, &["init", "--quiet", "--bare", "-b", "main", at.to_str().unwrap()]);
    git(dir, &["remote", "add", "origin", at.to_str().unwrap()]);
    git(dir, &["push", "--quiet", "origin", "main"]);
    at
}

#[tokio::test]
async fn a_card_worked_merged_and_cleared_leaves_the_settings_as_a_running_program_was_shown_them() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let mut held = Held::from_now(&dir);
    for (item, branch) in [("shop-1", ""), ("shop-2", "feature/two")] {
        let called = if branch.is_empty() { format!("lane/{item}") } else { branch.to_string() };
        // Merged, and its place cleared.
        let with = json!({ "item": item, "branch": branch });
        let made = ask(&rig, "place.make", with.clone()).await;
        assert_eq!(made["came"], "fresh", "{made}");
        held.still("place.make");
        let at = dir.join(made["dir"].as_str().unwrap());
        assert_eq!(git(&at, &["rev-parse", "--abbrev-ref", "HEAD"]), called);
        held.and_of(item);
        std::fs::write(at.join(format!("{item}.md")), "work\n").unwrap();
        let left = json!({ "item": item, "dir": made["dir"], "by": "worker" });
        assert_eq!(ask(&rig, "place.keep", left).await["committed"], true);
        held.still("place.keep");
        // The project's own branch moves on, so that the work is replayed on it, in its place.
        git(&dir, &["commit", "--quiet", "--allow-empty", "-m", "Meanwhile"]);
        // Whatever is said by then, it is the branch it was begun on.
        let came = ask(&rig, "place.merge", json!({ "item": item, "as": "rebase", "bring": true })).await;
        assert_eq!(came["came"], "merged", "{came}");
        held.still("place.merge");
        // Its place goes, and its own settings with it.
        held.kept.pop();
        let cleared = ask(&rig, "place.clear", json!({ "item": item })).await;
        assert_eq!((&cleared["came"], &cleared["branch"]), (&json!("cleared"), &json!(called)), "{cleared}");
        assert_eq!(branches(&dir), ["main"]);
        held.still("place.clear");

        // Begun again, and thrown away with work nobody else has.
        let made = ask(&rig, "place.make", with).await;
        commit(&dir.join(made["dir"].as_str().unwrap()), "gone.md", "work\n", "Thrown away");
        let cleared = ask(&rig, "place.clear", json!({ "item": item, "discard": true })).await;
        assert_eq!(cleared["came"], "cleared", "{cleared}");
        assert_eq!(branches(&dir), ["main"]);
        // A wall makes the folder; where the system holds none, it may be missing.
        let names = match std::fs::read_dir(dir.join(".git/lanes")) {
            Ok(names) => names.map(|name| name.unwrap().file_name()).collect::<Vec<_>>(),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(err) => panic!("`.git/lanes` could not be read: {err}"),
        };
        assert!(names.is_empty(), "{item}: still in `.git/lanes`: {names:?}");
        held.still("place.clear, thrown away");
    }
}

#[tokio::test]
async fn a_card_sent_or_begun_from_the_remotes_branch_or_given_anothers_place_leaves_them_so_too() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let remote = remote(&rig, &dir);
    // Somebody else's work on the card, on the remote alone.
    git(&dir, &["push", "--quiet", "origin", "main:lane/shop-2"]);
    git(&dir, &["fetch", "--quiet", "origin"]);
    let mut held = Held::from_now(&dir);

    let (_, tip) = worked(&rig, &dir, "shop-1").await;
    ask(&rig, "place.send", json!({ "item": "shop-1", "dir": ".lanes/shop-1" })).await;
    assert_eq!(git(&remote, &["rev-parse", "lane/shop-1"]), tip);
    held.still("place.send");
    // On the remote, its work is somewhere else, and the branch here goes.
    assert_eq!(ask(&rig, "place.clear", json!({ "item": "shop-1" })).await["came"], "cleared");
    assert_eq!(branches(&dir), ["main"]);
    held.still("place.clear, sent");

    let made = ask(&rig, "place.make", json!({ "item": "shop-2", "fetch": true })).await;
    assert_eq!(made["came"], "pulled", "{made}");
    held.still("place.make, pulled");

    let (_, tip) = worked(&rig, &dir, "shop-3--b").await;
    let taken = ask(&rig, "place.take", json!({ "item": "shop-3", "from": "shop-3--b" })).await;
    assert_eq!(taken["came"], "taken", "{taken}");
    assert_eq!(git(&dir.join(".lanes/shop-3"), &["rev-parse", "HEAD"]), tip);
    assert_eq!(branches(&dir), ["lane/shop-2", "lane/shop-3", "main"]);
    held.still("place.take");
}

#[tokio::test]
async fn a_name_a_program_from_before_wrote_in_the_settings_is_found_and_the_branch_kept_merged_and_cleared()
{
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    // As it was left: the branch, its worktree, and its name in the settings.
    for (item, branch) in [("shop-1", "feature/one"), ("shop-2", "feature/two")] {
        git(&dir, &["config", "--local", &format!("lane.{item}.branch"), branch]);
        git(&dir, &["worktree", "add", "--quiet", "-b", branch, &format!(".lanes/{item}")]);
        commit(&dir.join(".lanes").join(item), &format!("{item}.md"), "work\n", "Work");
    }
    let mut held = Held::from_now(&dir);
    // Whatever its stage's row says by now.
    let made = ask(&rig, "place.make", json!({ "item": "shop-1", "branch": "other/one" })).await;
    assert_eq!(made["came"], "there", "{made}");
    assert_eq!(ask(&rig, "place.merge", json!({ "item": "shop-1" })).await["came"], "merged");
    let cleared = ask(&rig, "place.clear", json!({ "item": "shop-1" })).await;
    assert_eq!(
        (&cleared["came"], &cleared["branch"]),
        (&json!("cleared"), &json!("feature/one")),
        "{cleared}"
    );
    let cleared = ask(&rig, "place.clear", json!({ "item": "shop-2", "discard": true })).await;
    assert_eq!(
        (&cleared["came"], &cleared["branch"]),
        (&json!("cleared"), &json!("feature/two")),
        "{cleared}"
    );
    assert_eq!(branches(&dir), ["main"]);
    held.still("the branches of a program from before, cleared");

    // Begun again, each is called as is said now, or as always: what the settings still say is over.
    for (item, with, called) in [
        ("shop-1", json!({ "item": "shop-1" }), "lane/shop-1"),
        ("shop-2", json!({ "item": "shop-2", "branch": "other/two" }), "other/two"),
    ] {
        ask(&rig, "place.make", with).await;
        let at = dir.join(".lanes").join(item);
        assert_eq!(git(&at, &["rev-parse", "--abbrev-ref", "HEAD"]), called);
        let cleared = ask(&rig, "place.clear", json!({ "item": item })).await;
        assert_eq!((&cleared["came"], &cleared["branch"]), (&json!("cleared"), &json!(called)), "{cleared}");
    }
    held.still("begun again");
}

#[tokio::test]
async fn a_place_given_to_another_item_is_so_wherever_the_giving_was_cut_off() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    for cut in 0..5 {
        let (item, from) = (format!("shop-{cut}"), format!("shop-{cut}--b"));
        let (branch, theirs) = (format!("lane/{item}"), format!("feature/{item}"));
        // The item has a branch of its own, behind the other's.
        ask(&rig, "place.make", json!({ "item": item })).await;
        let made = ask(&rig, "place.make", json!({ "item": from, "branch": theirs })).await;
        let tip = commit(&dir.join(made["dir"].as_str().unwrap()), &format!("{item}.md"), "work\n", "Work");
        let at = dir.join(".lanes").join(&item);
        // What had been done when it was cut off, one more each time.
        if cut > 0 {
            git(&dir, &["worktree", "remove", &format!(".lanes/{item}")]);
            git(&dir, &["worktree", "move", &format!(".lanes/{from}"), &format!(".lanes/{item}")]);
        }
        if cut > 1 {
            git(&dir, &["branch", "--quiet", "-f", &branch, &theirs]);
        }
        if cut > 2 {
            git(&at, &["symbolic-ref", "HEAD", &format!("refs/heads/{branch}")]);
        }
        if cut > 3 {
            git(&dir, &["update-ref", "-d", &format!("refs/heads/{theirs}")]);
        }
        // And asked once more when it is all done, which is said to be so.
        for came in [if cut > 3 { "there" } else { "taken" }, "there"] {
            let taken = ask(&rig, "place.take", json!({ "item": item, "from": from })).await;
            assert_eq!((&taken["came"], &taken["branch"]), (&json!(came), &json!(branch)), "{cut}: {taken}");
            assert_eq!(git(&at, &["rev-parse", "HEAD"]), tip, "{cut}");
            assert_eq!(git(&at, &["rev-parse", "--abbrev-ref", "HEAD"]), branch, "{cut}");
            assert_eq!(git(&at, &["status", "--porcelain"]), "", "{cut}");
            assert!(!branches(&dir).contains(&theirs), "{cut}");
        }
    }
}

#[tokio::test]
async fn a_branch_somebody_has_checked_out_elsewhere_is_left_and_said_to_be() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    for (item, with) in
        [("shop-1", json!({ "item": "shop-1" })), ("shop-2", json!({ "item": "shop-2", "discard": true }))]
    {
        ask(&rig, "place.make", json!({ "item": item })).await;
        let (branch, own) = (format!("lane/{item}"), rig.dir.join(format!("own-{item}")));
        git(&dir, &["worktree", "remove", &format!(".lanes/{item}")]);
        git(&dir, &["worktree", "add", "--quiet", own.to_str().unwrap(), &branch]);
        let cleared = ask(&rig, "place.clear", with).await;
        assert_eq!(cleared["came"], "untidied", "{cleared}");
        assert!(cleared["why"].as_str().unwrap().contains(&branch), "{cleared}");
        assert!(branches(&dir).contains(&branch));
        assert_eq!(git(&own, &["rev-parse", "HEAD"]), git(&dir, &["rev-parse", "main"]));
    }
}
