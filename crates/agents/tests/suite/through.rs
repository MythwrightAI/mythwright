//! A link left where git keeps a file of its own, by a program that may
//! write there: nothing outside the repository is written by what the daemon
//! asks of git, whatever the link is called and wherever it leads; the work
//! goes on, and what was found is said of it. With git behind a wall of its
//! own, and where nothing holds one; with the program gone, and still at work.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use hosting::repository::{self, Git};
use hosting::{Shown, Walls};
use serde_json::{Value, json};

use crate::Rig;
use crate::behind::Program;
use crate::exact::{ask, commit, shop, worked};
use crate::gitted::git;
use crate::linked::tried;
use crate::plan::{plan, tolerated};

/// What is a person's, outside everything the daemon's git has to write.
struct Theirs {
    file: PathBuf,
    /// Nothing is there, and nothing is to come there.
    none: PathBuf,
    folder: PathBuf,
}

const SAYS: &str = "the person's own\n";

impl Theirs {
    fn new(rig: &Rig) -> Theirs {
        let at = rig.dir.join("theirs");
        let theirs = Theirs { file: at.join("file"), none: at.join("none"), folder: at.join("folder") };
        std::fs::create_dir_all(&theirs.folder).unwrap();
        std::fs::write(&theirs.file, SAYS).unwrap();
        std::fs::write(theirs.folder.join("HEAD"), SAYS).unwrap();
        theirs
    }

    fn all(&self) -> [&Path; 3] {
        [&self.file, &self.none, &self.folder]
    }

    fn as_it_was(&self, what: &str) {
        let read = |at: &Path| std::fs::read(at).map(|said| String::from_utf8_lossy(&said).into_owned());
        assert_eq!(read(&self.file).unwrap(), SAYS, "{what}: a file was written");
        assert!(std::fs::symlink_metadata(&self.none).is_err(), "{what}: made {:?}", read(&self.none));
        let names: Vec<_> = std::fs::read_dir(&self.folder)
            .unwrap()
            .map(|one| one.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(names, ["HEAD"], "{what}: a folder was written in");
        assert_eq!(read(&self.folder.join("HEAD")).unwrap(), SAYS, "{what}: a file in a folder was written");
    }
}

/// What git keeps, for as long as a merge is under way, in the part it is
/// made in: the merge is lost with it, which is the program's own doing.
const OF_A_MERGE: &[&str] = &["MERGE_HEAD", "MERGE_MODE", "MERGE_MSG", "AUTO_MERGE"];

/// The other names git keeps something of its own under, in a worktree's
/// part and in the repository's own folder.
const NAMES: &[&str] = &[
    "COMMIT_EDITMSG",
    "MERGE_RR",
    "SQUASH_MSG",
    "ORIG_HEAD",
    "FETCH_HEAD",
    "REBASE_HEAD",
    "REVERT_HEAD",
    "CHERRY_PICK_HEAD",
    "logs/HEAD",
    "rebase-merge",
    "rebase-apply",
    "sequencer",
];

/// Puts a link that leads to `to` in the place of `at`, whatever is there.
fn led(at: &Path, to: &Path) {
    match std::fs::symlink_metadata(at) {
        Ok(there) if there.is_dir() => std::fs::remove_dir_all(at).unwrap(),
        Ok(_) => std::fs::remove_file(at).unwrap(),
        Err(_) => {}
    }
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    symlink(to, at).unwrap();
}

/// A shop with a remote beside it, and with everything of `theirs` outside it.
async fn begun(walls: &Walls) -> (Rig, PathBuf, Theirs) {
    let rig = Rig::holding(walls.clone()).await;
    let dir = shop(&rig).await;
    let far = rig.dir.join("far");
    git(&dir, &["init", "--quiet", "--bare", "-b", "main", far.to_str().unwrap()]);
    git(&dir, &["remote", "add", "origin", far.to_str().unwrap()]);
    git(&dir, &["push", "--quiet", "origin", "main"]);
    git(&dir, &["branch", "other"]);
    let theirs = Theirs::new(&rig);
    (rig, dir, theirs)
}

/// How git is held as these are played: by the look alone, and behind the
/// system's wall, where it holds one.
pub(crate) fn ways_to_hold() -> Vec<Walls> {
    let system = crate::system_walls();
    match hosting::written::can(&system) {
        Ok(()) => vec![Walls::Open, system],
        Err(why) => {
            println!("played with no wall alone: this system holds none ({why})");
            vec![Walls::Open]
        }
    }
}

/// What was asked, and what is to come of it: the action, its words, and one
/// thing it answers with.
type Asked = (&'static str, Value, &'static str, Value);

/// A card kept, merged each way, brought up to date, taken back, gathered,
/// brought forward, fetched for, sent, checked out and cleared, with `before`
/// done before each, which is told whether that ends a merge under way in its
/// place: everything goes as it does with nothing in the way.
async fn carried(rig: &Rig, dir: &Path, before: impl Fn(bool), after: impl Fn(&str)) {
    let (at, _) = worked(rig, dir, "shop-1").await;
    let does = async |ends: bool, (action, with, key, came): Asked| {
        before(ends);
        let said = ask(rig, action, with.clone()).await;
        assert_eq!(said[key], came, "{action} {with}: {said}");
        after(&format!("{action} {with}"));
        said
    };
    let keep = || -> Asked {
        let with = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker" });
        ("place.keep", with, "committed", json!(true))
    };
    for way in ["merge", "squash", "rebase"] {
        // Something new on both sides, and something left.
        commit(dir, &format!("shop-{way}.md"), "the shop's\n", "The shop's");
        std::fs::write(at.join(format!("left-{way}.md")), "left\n").unwrap();
        does(false, keep()).await;
        let with = json!({ "item": "shop-1", "as": way, "message": "In" });
        does(false, ("place.merge", with, "came", json!("merged"))).await;
        assert!(dir.join(format!("left-{way}.md")).exists(), "{way}");
        // Begun again from there, as a squash leaves its commits behind.
        git(&at, &["reset", "--quiet", "--hard", "main"]);
    }
    // One that conflicts is brought up to date in its place, put right there, and goes in.
    commit(dir, "LIST.md", "the shop's\n", "The shop's list");
    commit(&at, "LIST.md", "the lane's\n", "The lane's list");
    let bring = json!({ "item": "shop-1", "bring": true });
    let said = does(false, ("place.merge", bring.clone(), "came", json!("conflict"))).await;
    assert_eq!((&said["begun"], &said["files"]), (&json!(true), &json!(["LIST.md"])), "{said}");
    std::fs::write(at.join("LIST.md"), "both\n").unwrap();
    does(true, keep()).await;
    does(false, ("place.merge", bring, "came", json!("merged"))).await;
    does(false, ("place.revert", json!({ "item": "shop-1" }), "came", json!("reverted"))).await;
    commit(&at, "more.md", "more\n", "More");
    let items = json!({ "item": "train", "items": ["shop-1"] });
    does(false, ("place.gather", items, "came", json!("gathered"))).await;
    let branches = json!({ "item": "shop-1", "branches": ["main"] });
    does(false, ("place.gather", branches, "came", json!("gathered"))).await;
    let onto = json!({ "item": "shop-1", "onto": "other" });
    does(false, ("place.forward", onto, "came", json!("forwarded"))).await;
    does(false, ("place.make", json!({ "item": "shop-1", "fetch": true }), "unasked", json!(""))).await;
    let place = json!({ "item": "shop-1", "dir": ".lanes/shop-1" });
    does(false, ("place.send", place, "remote", json!("origin"))).await;
    let main = git(dir, &["rev-parse", "main"]);
    does(false, ("place.checkout", json!({ "item": "dev", "commit": "main" }), "commit", json!(main))).await;
    let thrown = json!({ "item": "shop-1", "discard": true });
    does(false, ("place.clear", thrown, "came", json!("cleared"))).await;
    assert!(!at.exists() && git(dir, &["branch", "--list", "lane/shop-1"]).is_empty());
    assert_eq!(git(dir, &["status", "--porcelain", "--untracked-files=no"]), "");
}

/// Everything `carried` does with a link at every name before each step, in
/// the worktree's part and in the repository's own folder, led to each kind of
/// thing outside.
async fn left_and_gone(walls: Walls) {
    // Once without those of a merge, by which git stops before it writes anything.
    for (nth, merges) in [(0, false), (0, true), (1, true), (2, true)] {
        let (rig, dir, theirs) = begun(&walls).await;
        let to = theirs.all()[nth].to_path_buf();
        let (own, part) = (dir.join(".git"), dir.join(".git/worktrees/shop-1"));
        let before = |ends: bool| {
            for at in [&own, &part] {
                let of_a_merge = OF_A_MERGE.iter().filter(|_| merges && !(ends && *at == part));
                NAMES.iter().chain(of_a_merge).for_each(|name| led(&at.join(name), &to));
            }
        };
        let after = |what: &str| {
            theirs.as_it_was(&format!("{walls:?} {what}"));
            // Those git had no need of are still there, and the test's own git follows them.
            let left = NAMES.iter().chain(OF_A_MERGE).flat_map(|name| [own.join(name), part.join(name)]);
            left.filter(|at| at.is_symlink()).for_each(|at| std::fs::remove_file(at).unwrap());
        };
        carried(&rig, &dir, before, after).await;
        // And it is said of the card, by where each was.
        let said = rig.events("place.unlinked").await;
        let of_the_card = said.iter().filter(|event| event.data["card"] == "shop-1");
        let at: String = of_the_card.map(|event| event.data["at"].as_str().unwrap()).collect();
        for name in NAMES.iter().chain(OF_A_MERGE.iter().filter(|_| merges)) {
            for place in [format!("`.git/{name}`"), format!("`.git/worktrees/shop-1/{name}`")] {
                assert!(at.contains(&place), "{place} is not said: {at}");
            }
        }
        assert!(said.iter().all(|event| event.data["project"] == "shop"), "{said:?}");
        assert!(!at.contains("theirs"), "where a link led is the person's, and is not said: {at}");
    }
}

#[tokio::test]
async fn links_a_program_left_where_git_writes_are_taken_away_and_said_and_the_card_goes_on() {
    left_and_gone(Walls::Open).await;
}

#[tokio::test]
async fn nor_is_one_written_through_where_git_is_behind_a_wall_and_the_card_goes_on_there() {
    if let [_, system] = &ways_to_hold()[..] {
        left_and_gone(system.clone()).await;
    }
}

#[tokio::test]
async fn a_card_with_no_link_in_the_way_goes_as_ever_and_nothing_is_said_of_one() {
    for walls in ways_to_hold() {
        let (rig, dir, theirs) = begun(&walls).await;
        carried(&rig, &dir, |_| {}, |what| theirs.as_it_was(what)).await;
        let said = rig.events("place.unlinked").await;
        assert!(said.is_empty(), "{walls:?}: {said:?}");
    }
}

/// A folder of what the branches were at, led elsewhere, is taken away in a
/// worktree's part, where only git makes one, and so is a branch's own file.
#[tokio::test]
async fn what_a_branch_was_at_is_written_in_no_folder_a_link_leads_to() {
    for walls in ways_to_hold() {
        let (rig, dir, theirs) = begun(&walls).await;
        let (at, _) = worked(&rig, &dir, "shop-1").await;
        let keep = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker" });
        let links = [
            (".git/worktrees/shop-1/logs", &theirs.folder),
            (".git/logs/refs/heads/lane", &theirs.folder),
            (".git/logs/refs/heads/lane/shop-1", &theirs.file),
            (".git/logs/refs/heads/lane/shop-1", &theirs.none),
        ];
        for (nth, (name, to)) in links.into_iter().enumerate() {
            std::fs::write(at.join(format!("{nth}.md")), "left\n").unwrap();
            led(&dir.join(name), to);
            assert_eq!(ask(&rig, "place.keep", keep.clone()).await["committed"], true, "{name}");
            theirs.as_it_was(name);
            assert!(!dir.join(name).is_symlink(), "{name}");
        }
    }
}

/// What a person may have put on another disk is not taken away: git is not
/// asked, nothing is written there, and it says what is in the way.
#[tokio::test]
async fn a_link_that_may_be_a_persons_is_left_and_git_is_not_asked() {
    for walls in ways_to_hold() {
        let (rig, dir, theirs) = begun(&walls).await;
        let (at, _) = worked(&rig, &dir, "shop-1").await;
        std::fs::write(at.join("left.md"), "left\n").unwrap();
        let keep = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker" });
        for (name, to) in [
            (".git/logs", &theirs.folder),
            (".git/rr-cache", &theirs.folder),
            (".git/packed-refs", &theirs.file),
            (".git/packed-refs", &theirs.none),
            (".git/worktrees/shop-1/index", &theirs.file),
            (".git/worktrees/shop-1/index", &theirs.none),
        ] {
            let (there, aside) = (dir.join(name), rig.dir.join("aside"));
            let was = there.exists();
            if was {
                std::fs::rename(&there, &aside).unwrap();
            }
            symlink(to, &there).unwrap();
            let step = tried(&rig, "place.keep", keep.clone(), async |_| {}).await;
            let why = step.error.unwrap_or_else(|| panic!("{name}: it was kept: {}", step.output));
            assert!(why.contains(&format!("`{name}` is a link")), "{name}: {why}");
            theirs.as_it_was(name);
            assert_eq!(std::fs::read_link(&there).unwrap(), *to, "{name} was taken away");
            std::fs::remove_file(&there).unwrap();
            if was {
                std::fs::rename(&aside, &there).unwrap();
            }
        }
        // Once that is put right the work is kept.
        assert_eq!(ask(&rig, "place.keep", keep).await["committed"], true);
    }
}

/// An agent's program behind its own wall, which may commit in a card's
/// worktree, and goes on putting links back while the daemon's git writes
/// there: whatever becomes of the card, nothing outside is written.
#[tokio::test]
async fn a_program_still_at_work_that_puts_its_links_back_has_git_write_nothing_outside() {
    let ways = ways_to_hold();
    let [_, system] = &ways[..] else { return };
    let (rig, dir, theirs) = begun(system).await;
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    let mut shown = Shown::starting_in(&at);
    shown.change(&at);
    assert_eq!(repository::show(&mut shown, Git::Commit, &dir, Some(&at)), None);
    let mut program = Program::behind(system, &shown);
    let part = dir.join(".git/worktrees/shop-1");
    let link = |name: &str, to: &Path| format!("ln -sfn '{}' '{}'", to.display(), part.join(name).display());
    // The settings of the repository too, which it is only shown to read.
    let settings = dir.join(".git/config");
    let were = std::fs::read_to_string(&settings).unwrap();
    let links = [
        link("COMMIT_EDITMSG", &theirs.file),
        link("logs/HEAD", &theirs.none),
        link("MERGE_MSG", &settings),
        link("COMMIT_EDITMSG", &settings),
    ];
    let over = at.join("over");
    let links = links.join("; ");
    program.does(&format!("(while [ ! -e '{}' ]; do {links}; done) >/dev/null 2>&1 &", over.display()));
    let keep = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker", "unkept_ok": true });
    for nth in 0..12 {
        std::fs::write(at.join(format!("{nth}.md")), "left\n").unwrap();
        commit(&dir, &format!("shop-{nth}.md"), "the shop's\n", "The shop's");
        tried(&rig, "place.keep", keep.clone(), async |_| {}).await;
        tried(&rig, "place.merge", json!({ "item": "shop-1", "bring": true }), async |_| {}).await;
        theirs.as_it_was(&format!("round {nth}"));
        assert_eq!(std::fs::read_to_string(&settings).unwrap(), were, "round {nth}: the settings");
    }
    // It ends, and the work is kept as ever.
    std::fs::write(&over, "").unwrap();
    drop(program);
    std::fs::write(at.join("last.md"), "left\n").unwrap();
    let kept = ask(&rig, "place.keep", keep).await;
    assert_eq!(kept["committed"], true, "{kept}");
    theirs.as_it_was("once it ended");
}

/// Git behind a wall is started by what holds the wall: a step that is
/// stopped leaves neither at work, nor what git itself had started.
#[tokio::test]
async fn a_step_that_is_stopped_leaves_no_git_at_work_behind_its_wall() {
    let ways = ways_to_hold();
    let [_, system] = &ways[..] else { return };
    let (rig, dir, _) = begun(system).await;
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    // A filter of the person's own that takes for ever, and says its number where it may write.
    let says = at.join("number");
    let slow = format!("echo $$ > '{0}.new' && mv '{0}.new' '{0}' && exec sleep 600", says.display());
    git(&dir, &["config", "filter.slow.clean", &slow]);
    std::fs::write(at.join(".gitattributes"), "*.slow filter=slow\n").unwrap();
    std::fs::write(at.join("one.slow"), "left\n").unwrap();
    let keep = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker" });
    let keeps = plan("stopped", &[], vec![tolerated("it", "place.keep", keep)], json!({}));
    let applied = rig.apply(keeps, json!({})).await;
    let begun = async {
        while !says.exists() {
            tokio::task::yield_now().await;
        }
    };
    crate::soon("the filter to begin", begun).await;
    let number = std::fs::read_to_string(&says).unwrap().trim().to_string();
    assert!(crate::alive(&number));
    rig.engine.stop(&applied.instance).await.unwrap();
    crate::gone("the filter git had started", &[&number]).await;
}

/// Every file under `folder`, with what is in it.
fn stands(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    for at in std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()) {
        match at.is_dir() {
            true => all.extend(stands(&at)),
            false => all.push((at.clone(), std::fs::read(&at).unwrap())),
        }
    }
    all.sort();
    all
}

#[tokio::test]
async fn a_persons_objects_on_another_disk_are_said_to_be_in_the_way_and_nothing_is_written_there() {
    for walls in ways_to_hold() {
        let (rig, dir, _) = begun(&walls).await;
        let (at, _) = worked(&rig, &dir, "shop-1").await;
        std::fs::write(at.join("left.md"), "left\n").unwrap();
        let (objects, disk) = (dir.join(".git/objects"), rig.dir.join("disk"));
        std::fs::rename(&objects, &disk).unwrap();
        symlink(&disk, &objects).unwrap();
        let stood = stands(&disk);
        let keep = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker" });
        let merge = json!({ "item": "shop-1", "bring": true });
        for (action, with) in [("place.keep", &keep), ("place.merge", &merge)] {
            let step = tried(&rig, action, with.clone(), async |_| {}).await;
            // A merge that did not come to be says why in what it answers.
            let why = step.error.or_else(|| step.output["why"].as_str().map(str::to_string));
            let why = why.unwrap_or_else(|| panic!("{action} was done: {}", step.output));
            assert!(
                why.contains("`.git/objects` is a link") && why.contains("mount --bind"),
                "{action}: {why}"
            );
        }
        assert_eq!((std::fs::read_link(&objects).unwrap(), stands(&disk)), (disk.clone(), stood));
        // The folder itself in its place, the work is kept.
        std::fs::remove_file(&objects).unwrap();
        std::fs::rename(&disk, &objects).unwrap();
        assert_eq!(ask(&rig, "place.keep", keep).await["committed"], true);
    }
}

/// A card's worktree made before `.git` was made a link names that, and one
/// made since names where it leads: neither has anything written there.
#[tokio::test]
async fn a_card_of_a_project_whose_git_is_a_link_stops_and_is_kept_once_what_is_said_was_done() {
    for walls in ways_to_hold() {
        let (rig, dir, _) = begun(&walls).await;
        let (own, disk) = (dir.join(".git"), rig.dir.join("disk"));
        let (before, _) = worked(&rig, &dir, "shop-1").await;
        std::fs::rename(&own, &disk).unwrap();
        symlink(&disk, &own).unwrap();
        // By a person's own git: the factory makes none there.
        git(&dir, &["worktree", "add", "--quiet", "-b", "lane/shop-2", ".lanes/shop-2"]);
        let after = dir.join(".lanes/shop-2");
        let says = std::fs::read_to_string(after.join(".git")).unwrap();
        assert!(says.contains(disk.to_str().unwrap()), "{says}");
        let made = tried(&rig, "place.make", json!({ "item": "shop-3" }), async |_| {}).await;
        assert!(made.error.is_some_and(|why| why.contains("is a link")), "{}", made.output);
        let keep = |item: &str| json!({ "item": item, "dir": format!(".lanes/{item}"), "by": "worker" });
        let stood = stands(&disk);
        for (item, at) in [("shop-2", &after), ("shop-1", &before)] {
            std::fs::write(at.join("left.md"), "left\n").unwrap();
            let step = tried(&rig, "place.keep", keep(item), async |_| {}).await;
            assert!(stands(&disk) == stood, "{walls:?} {item}: it was written behind the link");
            let why = step.error.unwrap_or_else(|| panic!("{item} was kept: {}", step.output));
            assert!(why.contains(&format!("`{}` is a link", own.display())), "{item}: {why}");
            assert!(why.contains("`git worktree repair`") && !why.contains("ask again"), "{item}: {why}");
            // It is shown as ever: what the card changed, and the Git page of it and of the project.
            let changed = ask(&rig, "place.changed", json!({ "item": item })).await;
            assert_eq!(changed["there"], true, "{changed}");
            assert_eq!(changed["changed"].to_string().contains("shop-1.md"), item == "shop-1", "{changed}");
            let seen = places::seen::seen(at, None).await.unwrap();
            assert!(seen.changes.iter().any(|change| change.path == "left.md"), "{item}");
            assert_eq!(seen.head.branch.as_deref(), Some(format!("lane/{item}").as_str()));
        }
        let seen = places::seen::seen(&dir, None).await.unwrap();
        assert_eq!(seen.head.branch.as_deref(), Some("main"));

        std::fs::remove_file(&own).unwrap();
        std::fs::rename(&disk, &own).unwrap();
        git(&dir, &["worktree", "repair"]);
        for item in ["shop-1", "shop-2"] {
            assert_eq!(ask(&rig, "place.keep", keep(item)).await["committed"], true, "{walls:?} {item}");
        }
        assert_eq!(ask(&rig, "place.make", json!({ "item": "shop-3" })).await["came"], "fresh");
    }
}

/// What is said of a part that is a link, and whose folder is gone: both are
/// taken away, and the card has its worktree again on its branch.
#[tokio::test]
async fn a_card_whose_part_is_a_link_has_its_worktree_again_once_both_are_taken_away() {
    for walls in ways_to_hold() {
        let (rig, dir, theirs) = begun(&walls).await;
        let (at, tip) = worked(&rig, &dir, "shop-1").await;
        let part = dir.join(".git/worktrees/shop-1");
        led(&part, &theirs.folder);
        let checkout = json!({ "item": "dev", "commit": "main" });
        // Git's own tidying before a checkout would have emptied it.
        ask(&rig, "place.checkout", checkout).await;
        theirs.as_it_was("place.checkout");
        assert!(part.is_symlink(), "a person's link was taken away");
        std::fs::remove_dir_all(&at).unwrap();
        std::fs::remove_file(&part).unwrap();
        assert_eq!(ask(&rig, "place.make", json!({ "item": "shop-1" })).await["came"], "rejoined");
        assert_eq!(git(&at, &["rev-parse", "HEAD"]), tip);
        theirs.as_it_was("place.make");
    }
}

/// A filter of the person's that keeps what is large in a store, and leaves a
/// word for it in the commit.
#[tokio::test]
async fn a_filter_with_its_store_outside_the_repository_is_said_with_what_to_set_and_goes_well_inside() {
    let ways = ways_to_hold();
    let [_, system] = &ways[..] else { return };
    let (rig, dir, _) = begun(system).await;
    let (at, _) = worked(&rig, &dir, "shop-1").await;
    let store = |at: &Path| {
        std::fs::create_dir_all(at).unwrap();
        let clean = format!("cat > '{}/one' && echo stored", at.display());
        git(&dir, &["config", "filter.large.clean", &clean]);
    };
    let (outside, inside) = (rig.dir.join("store"), dir.join(".git/store"));
    store(&outside);
    git(&dir, &["config", "filter.large.required", "true"]);
    std::fs::write(at.join(".gitattributes"), "*.large filter=large\n").unwrap();
    std::fs::write(at.join("one.large"), "all of it\n").unwrap();
    let keep = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker" });
    let says = ["may write only in the repository", "`lfs.storage`", "inside the repository"];
    let kept = || git(&at, &["show", "HEAD:one.large"]);
    let logged = |run: &str| -> String {
        let lines = rig.engine.step_log(run, "it", 0, 1000);
        lines.into_iter().map(|line| line.text + "\n").collect()
    };

    // One that has to do its work: the step fails, with git's words first and what to do after.
    let step = tried(&rig, "place.keep", keep.clone(), async |_| {}).await;
    let why = step.error.unwrap_or_else(|| panic!("it was kept: {}", step.output));
    assert!(why.contains("large") && says.iter().all(|says| why.contains(says)), "{why}");
    let (git_says, ours) = (why.find("failed"), why.find("may write only"));
    assert!(git_says.is_some() && git_says < ours, "git's own words are gone, or after: {why}");
    assert!(stands(&outside).is_empty());

    // Once the store is where git may write it goes well, and nothing is said.
    store(&inside);
    let mut run = String::new();
    let step = tried(&rig, "place.keep", keep.clone(), async |id| run = id.to_string()).await;
    assert_eq!((json!(step.output)["committed"].clone(), step.error), (json!(true), None));
    assert_eq!(kept(), "stored");
    assert_eq!(std::fs::read_to_string(inside.join("one")).unwrap(), "all of it\n");
    assert!(!logged(&run).contains("may write only"), "{}", logged(&run));

    // One of which nothing is said is held to it as well, however often it is asked: the file is never kept as it is.
    store(&outside);
    git(&dir, &["config", "--unset", "filter.large.required"]);
    std::fs::write(at.join("one.large"), "all of it, again\n").unwrap();
    for nth in ["first", "second"] {
        let step = tried(&rig, "place.keep", keep.clone(), async |_| {}).await;
        let why = step.error.unwrap_or_else(|| panic!("kept at the {nth} try: {}", step.output));
        let ways = ["`large`", "`one.large`", "Nothing was committed", "Mend the filter", "`.gitattributes`"];
        assert!(ways.iter().chain(&says).all(|says| why.contains(says)), "the {nth} try: {why}");
        assert_eq!((kept(), stands(&outside).len()), ("stored".to_string(), 0), "the {nth} try");
    }

    // One the person says may fail: git goes on without it and ends well, and the step's log is where that is said.
    git(&dir, &["config", "filter.large.required", "false"]);
    let step = tried(&rig, "place.keep", keep, async |id| run = id.to_string()).await;
    assert_eq!((json!(step.output)["committed"].clone(), step.error), (json!(true), None));
    assert_eq!(kept(), "all of it, again");
    let log = logged(&run);
    assert!(
        log.contains("may have been kept as it is") && says.iter().all(|says| log.contains(says)),
        "{log}"
    );
}

/// What signs, as git asks a keeper of keys to: it writes beside its keys,
/// which are nowhere near what it signs.
const SIGNS: &str = r#"#!/bin/sh
cat > /dev/null
echo signed >> "$0.ring" || exit 1
printf '\n[GNUPG:] SIG_CREATED \n' >&2
printf '%s\n' '-----BEGIN PGP SIGNATURE-----' '' 'c3RhbmQtaW4=' '-----END PGP SIGNATURE-----'
"#;

#[tokio::test]
async fn what_a_person_has_signed_is_signed_as_ever_by_a_program_that_writes_outside_the_repository() {
    for walls in ways_to_hold() {
        let (rig, dir, _) = begun(&walls).await;
        let (at, _) = worked(&rig, &dir, "shop-1").await;
        // A stand-in of the test's own: no key of anybody's is asked for.
        let signer = rig.dir.join("signer");
        crate::program(&signer, SIGNS);
        for (name, value) in [
            ("commit.gpgSign", "true"),
            ("gpg.format", "openpgp"),
            ("gpg.program", signer.to_str().unwrap()),
            ("gpg.openpgp.program", signer.to_str().unwrap()),
            ("user.signingKey", "stand-in"),
        ] {
            git(&dir, &["config", name, value]);
        }
        let signed = |at: &Path, what: &str| {
            let said = git(at, &["cat-file", "commit", "HEAD"]);
            assert!(said.contains("gpgsig") && said.contains("c3RhbmQtaW4="), "{walls:?} {what}: {said}");
        };
        commit(&dir, "shop.md", "the shop's\n", "The shop's");
        std::fs::write(at.join("left.md"), "left\n").unwrap();
        let keep = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker" });
        assert_eq!(ask(&rig, "place.keep", keep).await["committed"], true);
        signed(&at, "kept");
        let merge = json!({ "item": "shop-1", "as": "merge", "message": "In" });
        assert_eq!(ask(&rig, "place.merge", merge).await["came"], "merged");
        signed(&dir, "merged");
        assert_eq!(ask(&rig, "place.revert", json!({ "item": "shop-1" })).await["came"], "reverted");
        signed(&dir, "taken back");
        // What a wall holds never signs a commit: each of these came from the signer.
        let ring = std::fs::read_to_string(rig.dir.join("signer.ring")).unwrap();
        assert!(ring.lines().count() >= 4, "{ring}");
    }
}
