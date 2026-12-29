//! A project with an empty `.git`, as a wall leaves one where it showed
//! that there is no repository: it is none to anything that asks, its
//! cards are worked as without one, and a person's `git init` there is
//! heard and gone by from then on, with nothing started again.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use hosting::Watch;
use places::seen::{self, For, Heard};
use serde_json::json;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::exact::{ask, commit};
use crate::gitted::git;
use crate::{Rig, ada, soon};

/// A shop whose folder has an empty `.git`. The factory's folder is a repository of the test's own with nothing
/// committed: git asked in the shop finds that one, and never the checkout the tests are run from.
async fn shop(rig: &Rig) -> PathBuf {
    git(&rig.dir, &["init", "--quiet", "-b", "main"]);
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    let dir = rig.studio.projects.dir_of("shop").unwrap();
    std::fs::remove_dir_all(dir.join(".git")).unwrap();
    std::fs::create_dir(dir.join(".git")).unwrap();
    dir.canonicalize().unwrap()
}

/// A person makes `dir` a repository, with what is there committed.
fn made(dir: &Path) {
    git(dir, &["init", "--quiet", "-b", "main"]);
    git(dir, &["config", "user.name", "Ada"]);
    git(dir, &["config", "user.email", "ada@example.com"]);
    commit(dir, "LIST.md", "one\n", "Begin");
}

#[tokio::test]
async fn an_empty_git_folder_is_no_repository_to_anything_that_asks_until_a_person_makes_one_there() {
    let rig = Rig::new().await;
    let dir = shop(&rig).await;
    let projects = &rig.studio.projects;
    let days = ["notes/days".to_string()];
    let listed = async || {
        let all = projects.list().await.unwrap();
        (all[0].repository, projects.get("shop").await.unwrap().repository)
    };
    assert_eq!(listed().await, (false, false));
    assert!(!seen::is_repository(&dir) && seen::folders(&dir).is_empty());
    assert!(places::branches::folders(&dir).is_empty());
    let why = places::fetched::repository("shop", Some(dir.clone())).unwrap_err().message;
    assert!(why.contains("is no repository") && why.contains("git init"), "{why}");
    // It holds nothing that is to be kept from anybody.
    assert!(!projects.history_holds("shop", &days).await);
    // Taken up as a project from where it is, it is none either.
    let other = rig.dir.join("other");
    std::fs::create_dir_all(other.join(".git")).unwrap();
    std::fs::write(other.join("README.md"), "# Other\n").unwrap();
    assert!(!projects.create("Other", Some(other), &ada()).await.unwrap().repository);

    // A card is worked in the project itself, and nothing is made for one there.
    let place = ask(&rig, "place.make", json!({ "item": "shop-1" })).await;
    assert_eq!(place["came"], "none", "{place}");
    assert!(!dir.join(".lanes").exists());
    assert_eq!(std::fs::read_dir(dir.join(".git")).unwrap().count(), 0);

    // Made by a person, it is one at once, and the next card has a lane.
    made(&dir);
    assert!(projects.get("shop").await.unwrap().repository);
    assert!(places::fetched::repository("shop", Some(dir.clone())).is_ok());
    let place = ask(&rig, "place.make", json!({ "item": "shop-2" })).await;
    assert_eq!(place["came"], "fresh", "{place}");
    assert!(dir.join(".lanes/shop-2/LIST.md").is_file());
}

#[cfg(unix)]
#[tokio::test]
async fn an_agent_makes_none_there_in_a_turn_after_another_either_and_nothing_is_made_for_lanes() {
    let walls = hosting::Walls::system();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let walled = crate::walls::Walled::holding(walls).await;
    let project = walled.project();
    git(&walled.rig.dir, &["init", "--quiet", "-b", "main"]);
    std::fs::remove_dir_all(project.join(".git")).unwrap();
    // The first turn leaves the empty folder that the second finds.
    for turn in ["first", "second"] {
        let tries =
            "git init --quiet . 2>/dev/null && echo made || echo refused; echo work > work.md && echo wrote";
        let did = walled.does("builder", tries, None).await;
        assert_eq!((did.status.as_str(), did.reply.as_str()), ("done", "refused\nwrote"), "{turn}");
        assert!(!kernel::git::is_repository(&project), "{turn}");
        assert!(!project.join(".lanes").exists() && !project.join(".builds").exists(), "{turn}");
    }
}

/// A folder of a test's own, with nothing in it, that is given to `followed`.
struct Followed {
    dir: PathBuf,
    watch: Watch,
    heard: UnboundedReceiver<Heard>,
    follows: tokio::task::JoinHandle<()>,
}

impl Drop for Followed {
    fn drop(&mut self) {
        self.follows.abort();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Followed {
    fn begun(empty: bool) -> Followed {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("followed-{}", &kernel::id::secret()[..12]));
        std::fs::create_dir_all(&dir).unwrap();
        if empty {
            std::fs::create_dir(dir.join(".git")).unwrap();
        }
        let (says, heard) = unbounded_channel();
        let (watch, says) = (Watch::new(), Arc::new(says));
        let wants = For { page: true, branches: false };
        let follows = tokio::spawn(seen::followed(watch.clone(), dir.clone(), wants, move |heard| {
            let _ = says.send(heard);
            async {}
        }));
        Followed { dir, watch, heard, follows }
    }

    /// Waits until what is made in its `.git` is followed.
    async fn follows_inside(&self) {
        soon("the empty folder to be followed", async {
            while self.watch.followers(&self.dir.join(".git")) == 0 {
                tokio::task::yield_now().await;
            }
        })
        .await;
    }

    async fn next(&mut self) -> Heard {
        soon("something to be heard", self.heard.recv()).await.unwrap()
    }

    /// Waits until `heard` is, whatever else of the same making is heard before it.
    async fn hears(&mut self, commit: impl FnOnce(&Path)) {
        while self.heard.try_recv().is_ok() {}
        commit(&self.dir);
        assert_eq!(self.next().await, Heard::Changed);
    }
}

#[tokio::test]
async fn a_repository_made_in_an_empty_git_folder_is_heard_and_followed_and_the_empty_one_says_nothing() {
    let mut shop = Followed::begun(true);
    shop.follows_inside().await;
    // What is made there that makes it no repository is no news.
    std::fs::create_dir(shop.dir.join(".git/hooks")).unwrap();
    std::fs::write(shop.dir.join(".git/description"), "a shop\n").unwrap();
    git(&shop.dir, &["init", "--quiet", "-b", "main"]);
    assert_eq!(shop.next().await, Heard::Made);
    assert!(kernel::git::is_repository(&shop.dir));
    shop.hears(|dir| drop(commit(dir, "LIST.md", "one\n", "Begin"))).await;
    assert_eq!(shop.watch.looking(), 0);
}

#[tokio::test]
async fn one_made_anew_where_a_wall_left_an_empty_folder_as_it_was_followed_is_heard_too() {
    let mut shop = Followed::begun(false);
    let made = shop.dir.join(".git");
    // As the first command's wall leaves it.
    std::fs::create_dir(&made).unwrap();
    shop.follows_inside().await;
    assert!(shop.heard.try_recv().is_err(), "an empty folder was said to be a repository");
    // Taken away by a person, who makes one: another folder by the same name, whose changes are heard as well.
    std::fs::remove_dir(&made).unwrap();
    git(&shop.dir, &["init", "--quiet", "-b", "main"]);
    assert_eq!(shop.next().await, Heard::Made);
    shop.hears(|dir| drop(commit(dir, "LIST.md", "one\n", "Begin"))).await;
    shop.hears(|dir| drop(git(dir, &["branch", "cart"]))).await;
}

#[tokio::test]
async fn a_folder_that_comes_to_be_a_worktree_of_another_is_said_to_be_one_and_followed_no_more() {
    let mut shop = Followed::begun(true);
    shop.follows_inside().await;
    std::fs::remove_dir(shop.dir.join(".git")).unwrap();
    std::fs::write(shop.dir.join(".git"), "gitdir: ../elsewhere/.git/worktrees/shop\n").unwrap();
    assert_eq!(shop.next().await, Heard::Made);
    assert!(soon("it to end", shop.heard.recv()).await.is_none());
}
