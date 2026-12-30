//! What the daemon's git may write (`hosting::written`): with a link put back
//! right after the look, which is the moment a program at work has; with a place
//! the wall lays swapped before it is made; wherever a project's repository is;
//! which git is behind a wall and which is not; and a repository come to by a
//! link (`linked`).
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use hosting::Walls;
use hosting::written::{Ready, never_asked, ready};

use crate::walls::{program, scratch};

mod linked;

/// Git as the daemon asks it, told `asked`, as somebody who commits.
fn told(dir: &Path, asked: &[&str]) -> Command {
    let mut git = kernel::git::git(dir);
    git.args(["-c", "user.name=Ada", "-c", "user.email=ada@example.invalid"]).args(asked);
    git
}

pub(crate) fn git(dir: &Path, asked: &[&str]) -> String {
    let said = told(dir, asked).output().unwrap();
    assert!(said.status.success(), "git {asked:?}: {}", String::from_utf8_lossy(&said.stderr));
    String::from_utf8_lossy(&said.stdout).trim().to_string()
}

/// A repository in the folder `name` of `dir`, with one commit.
pub(crate) fn repository(dir: &Path, name: &str) -> PathBuf {
    let shop = dir.join(name);
    std::fs::create_dir_all(&shop).unwrap();
    git(&shop, &["init", "--quiet", "-b", "main"]);
    std::fs::write(shop.join(".gitignore"), ".lanes/\n").unwrap();
    git(&shop, &["add", "-A"]);
    git(&shop, &["commit", "--quiet", "-m", "Begin"]);
    shop.canonicalize().unwrap()
}

/// The system's wall, where it holds one.
pub(crate) fn system() -> Option<Walls> {
    let walls = crate::system_walls();
    match hosting::written::can(&walls) {
        Ok(()) => Some(walls),
        Err(why) => {
            println!("not played: this system holds no wall ({why})");
            None
        }
    }
}

/// The project that the folder `dir` is of: a card's worktree, or its own top.
fn project(dir: &Path) -> &Path {
    dir.parent().filter(|all| all.ends_with(".lanes")).and_then(Path::parent).unwrap_or(dir)
}

pub(crate) fn readied(walls: &Walls, dir: &Path, asked: &[&str]) -> Ready {
    ready(walls, project(dir), dir, told(dir, asked), asked, false).unwrap()
}

pub(crate) fn asks(walls: &Walls, dir: &Path, asked: &[&str]) -> Output {
    let mut ready = readied(walls, dir, asked);
    assert!(ready.held, "{asked:?}: {:?}", ready.unheld);
    ready.git.output().unwrap()
}

/// Everything under `folder`, but for what `git` keeps there itself: each file with what is in it.
fn stands(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    for at in std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()) {
        match at.is_dir() && !at.is_symlink() {
            true => all.extend(stands(&at)),
            false => all.push((at.clone(), std::fs::read(&at).unwrap())),
        }
    }
    all.sort();
    all
}

#[test]
fn a_link_put_back_after_the_look_is_written_through_nowhere_outside_and_in_nothing_git_goes_by() {
    let Some(walls) = system() else { return };
    let dir = scratch("written-moment");
    let shop = repository(&dir, "shop");
    git(&shop, &["worktree", "add", "--quiet", ".lanes/one"]);
    git(&shop, &["worktree", "add", "--quiet", ".lanes/two"]);
    let lane = shop.join(".lanes/one");
    let own = shop.join(".git");
    for folder in ["hooks", "modules", "lanes"] {
        std::fs::create_dir_all(own.join(folder)).unwrap();
    }
    std::fs::write(own.join("hooks/pre-commit"), "#!/bin/sh\n").unwrap();
    let theirs = dir.join("theirs");
    std::fs::create_dir_all(theirs.join("folder")).unwrap();
    std::fs::write(theirs.join("file"), "the person's own\n").unwrap();
    // Each with the work that would write there: a person's, and what git goes by in the repository.
    let (part, other) = (own.join("worktrees/one"), own.join("worktrees/two"));
    let ends = [
        theirs.join("file"),
        theirs.join("none"),
        own.join("config"),
        own.join("hooks/pre-commit"),
        own.join("hooks/post-commit"),
        own.join("lanes/one"),
        part.join("gitdir"),
        part.join("commondir"),
        other.join("gitdir"),
        other.join("HEAD"),
        shop.join(".lanes/two/.git"),
    ];
    let held = || {
        let names = ["config", "hooks", "modules", "lanes", "worktrees/two"];
        let mut all: Vec<_> = names
            .iter()
            .flat_map(|name| match own.join(name) {
                at if at.is_file() => vec![(at.clone(), std::fs::read(&at).unwrap())],
                at => stands(&at),
            })
            .collect();
        for at in [part.join("gitdir"), part.join("commondir"), shop.join(".lanes/two/.git")] {
            all.push((at.clone(), std::fs::read(&at).unwrap()));
        }
        (all, stands(&theirs))
    };
    let stood = held();
    let commit = ["commit", "--quiet", "--allow-empty", "-m", "[core]\n\tfsmonitor = false"];
    let mut stopped = 0;
    for to in &ends {
        for name in ["COMMIT_EDITMSG", "logs/HEAD"] {
            for (at, dir) in [(&part, &lane), (&own, &shop)] {
                // The other worktree's own is only the lane's to be kept from: git in the shop writes no part.
                let mut ready = readied(&walls, dir, &commit);
                assert!(ready.held && ready.taken.is_empty(), "{:?}", ready.unheld);
                let link = at.join(name);
                let _ = std::fs::remove_file(&link);
                symlink(to, &link).unwrap();
                let said = ready.git.output().unwrap();
                assert_eq!(held(), stood, "{} led to {}", link.display(), to.display());
                stopped += usize::from(!said.status.success());
                // Looked at again, it goes on.
                let again = readied(&walls, dir, &commit);
                assert_eq!(again.taken.len(), 1, "{:?}", again.taken);
                assert!(!link.is_symlink());
            }
        }
    }
    assert!(stopped > 0, "nothing was led where it could have written");
}

/// What is tried here in the place of git, which writes wherever it is let: in
/// each of the places it is told, as a file and in a folder.
const WRITES: &str =
    "for one; do echo written > \"$one\"; echo written > \"$one/made\"; done 2>/dev/null; echo ran";

/// The wall is planned, and one of the places it lays is a link to the person's
/// by the time it is started. What is started in git's place writes all it can,
/// so that this goes by no file that git happens to write.
#[test]
fn a_place_swapped_for_a_link_once_the_wall_is_planned_shows_nothing_of_where_it_leads() {
    let Some(walls) = system() else { return };
    let dir = scratch("written-swapped");
    let shop = repository(&dir, "shop");
    git(&shop, &["worktree", "add", "--quiet", ".lanes/one"]);
    let lane = shop.join(".lanes/one");
    std::fs::create_dir_all(shop.join(".git/hooks")).unwrap();
    let theirs = dir.join("theirs");
    // With all in it that is laid in the shop, so that no wall fails for want of a place.
    for own in ["folder", "folder/.git"].map(|own| theirs.join(own)) {
        std::fs::create_dir_all(own.join("hooks")).unwrap();
        std::fs::create_dir_all(own.join("worktrees/one")).unwrap();
        for name in ["config", "worktrees/one/commondir", "worktrees/one/gitdir"] {
            std::fs::write(own.join(name), "the person's own\n").unwrap();
        }
    }
    std::fs::create_dir_all(theirs.join("folder/.lanes/one")).unwrap();
    std::fs::write(theirs.join("file"), "the person's own\n").unwrap();
    let stood = stands(&theirs);
    let commit = &["commit", "--quiet", "--allow-empty", "-m", "Work"][..];
    let list = &["worktree", "prune"][..];
    let (mut harmed, mut unsaid) = (Vec::new(), Vec::new());
    for (at, asked, names) in [
        (
            &lane,
            commit,
            &[
                ".lanes/one",
                ".git",
                ".git/config",
                ".git/hooks",
                ".git/worktrees",
                ".git/worktrees/one",
                ".git/worktrees/one/commondir",
                ".git/worktrees/one/gitdir",
            ][..],
        ),
        (&shop, commit, &["", ".git", ".git/config", ".git/hooks", ".git/worktrees", ".lanes"]),
        (&shop, list, &["", ".git", ".git/config", ".git/hooks"]),
    ] {
        // Led there from the top of the device, and from where the link is: what holds a wall
        // follows each of the two in a way of its own.
        for (name, from_there) in names.iter().flat_map(|name| [(name, false), (name, true)]) {
            let place = if name.is_empty() { shop.clone() } else { shop.join(name) };
            let to = theirs.join(if place.is_file() { "file" } else { "folder" });
            let up = "../".repeat(Path::new(name).components().count());
            let leads = match from_there {
                true => Path::new(&up).join(to.strip_prefix(&dir).unwrap()),
                false => to.clone(),
            };
            let mut tries = Command::new("/bin/sh");
            tries.current_dir(at).args(["-c", WRITES, "sh"]).args([&place, &to, &theirs.join("made")]);
            let mut ready = ready(&walls, &shop, at, tries, asked, false).unwrap();
            assert!(ready.held, "{name}: {:?}", ready.unheld);
            let aside = dir.join("aside");
            std::fs::rename(&place, &aside).unwrap();
            symlink(&leads, &place).unwrap();
            assert!(place.exists(), "{name}: it leads nowhere");
            let ran = ready.git.output().unwrap();
            if stands(&theirs) != stood {
                harmed.push(format!("{asked:?} {name} led to {}", leads.display()));
                for file in ["file", "folder/config", "folder/.git/config"] {
                    std::fs::write(theirs.join(file), "the person's own\n").unwrap();
                }
                for made in ["made", "folder/made"] {
                    let _ = std::fs::remove_file(theirs.join(made));
                }
            }
            assert_eq!(
                std::fs::read_link(&place).unwrap(),
                leads,
                "{name}: what was put there is not touched"
            );
            std::fs::remove_file(&place).unwrap();
            std::fs::rename(&aside, &place).unwrap();
            // Nothing was started, and that is told from an answer of git's.
            let why = never_asked(&walls, &shop, &ran).unwrap_or_default();
            // The system holds the wall all the same, and the next git is behind it (`held`, above).
            assert_eq!(hosting::written::can(&walls), Ok(()), "{name}");
            if !ran.stdout.is_empty() || !why.contains("git was not asked") || !why.contains("is a link") {
                unsaid.push(format!("{asked:?} {name}: {}", String::from_utf8_lossy(&ran.stderr)));
            }
        }
    }
    assert!(harmed.is_empty(), "the person's was written through: {harmed:#?}");
    assert!(unsaid.is_empty(), "started, or not said: {unsaid:#?}");
    // There already as the wall is planned, and led to what reads as a repository or a worktree's part.
    for own in ["folder", "folder/.git"].map(|own| theirs.join(own)) {
        std::fs::create_dir_all(own.join("objects")).unwrap();
        std::fs::write(own.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(own.join("commondir"), shop.join(".git").as_os_str().as_encoded_bytes()).unwrap();
    }
    let stood = stands(&theirs);
    for (at, name) in [(&lane, ".lanes/one"), (&lane, ".git/worktrees/one"), (&lane, ".git"), (&shop, ".git")]
    {
        let (place, to) = (shop.join(name), theirs.join("folder"));
        let mut tries = Command::new("/bin/sh");
        tries.current_dir(at).args(["-c", WRITES, "sh"]).args([&place, &to, &theirs.join("made")]);
        let aside = dir.join("aside");
        std::fs::rename(&place, &aside).unwrap();
        symlink(&to, &place).unwrap();
        match ready(&walls, &shop, at, tries, commit, false) {
            Ok(mut ready) => assert!(ready.held && ready.git.output().unwrap().stdout.is_empty(), "{name}"),
            Err(why) => assert!(why.contains("is a link") || why.contains("leads git to"), "{name}: {why}"),
        }
        assert_eq!(stands(&theirs), stood, "{name}");
        std::fs::remove_file(&place).unwrap();
        std::fs::rename(&aside, &place).unwrap();
    }
    // With everything back in its place the same is done, and writes there alone.
    let mut tries = Command::new("/bin/sh");
    tries.current_dir(&lane).args(["-c", WRITES, "sh"]).args([&lane, &theirs, &theirs.join("file")]);
    let ran = ready(&walls, &shop, &lane, tries, commit, false).unwrap().git.output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "ran\n", "{}", String::from_utf8_lossy(&ran.stderr));
    assert!(lane.join("made").exists() && never_asked(&walls, &shop, &ran).is_none());
    assert_eq!(stands(&theirs), stood);
}

/// A system may hold the wall an agent's program is behind and not this one, in
/// which every mount of the device has to be let be shown only to read.
#[test]
fn a_system_that_cannot_show_the_whole_device_to_read_says_so_and_has_the_look_alone() {
    let Some(_) = system() else { return };
    let dir = scratch("written-odd");
    let shop = repository(&dir, "shop");
    let holder = dir.join("holder");
    let odd = "Can't remount readonly on /newroot/odd: Permission denied";
    // The device, put together under a name of the one start's, laid at the top.
    let refuses = format!("case \" $* \" in *'--bind /put/'{}' / '*)", "?".repeat(52));
    let says = format!(
        "#!/bin/sh\n{refuses} echo \"bwrap: {odd}\" >&2; exit 1 ;; esac\nexec /usr/bin/bwrap \"$@\"\n"
    );
    program(&holder, &says);
    let walls = Walls::Held(holder);
    assert_eq!(walls.can(), Ok(()), "an agent's program is held there");
    let why = hosting::written::can(&walls).unwrap_err();
    assert!(why.contains("could not show the whole device only to read") && why.contains(odd), "{why}");
    let commit = &["commit", "--quiet", "--allow-empty", "-m", "Work"][..];
    let mut looked = readied(&walls, &shop, commit);
    assert_eq!((looked.held, looked.unheld), (false, Some(why)));
    assert!(looked.git.output().unwrap().status.success());
}

#[test]
fn git_does_its_work_behind_the_wall_wherever_a_projects_repository_is() {
    let Some(walls) = system() else { return };
    let dir = scratch("written-places");
    let shop = repository(&dir, "shop");
    std::fs::create_dir_all(shop.join("inside")).unwrap();
    git(&shop, &["worktree", "add", "--quiet", "-b", "apart", "../apart"]);
    git(&dir, &["clone", "--quiet", "--bare", "shop", "bare"]);
    // One with its repository's folder kept somewhere else, and one come to by a link.
    std::fs::create_dir_all(dir.join("kept")).unwrap();
    git(&dir, &["init", "--quiet", "-b", "main", "--separate-git-dir", "kept/repository", "parted"]);
    symlink(&shop, dir.join("led")).unwrap();
    let around = repository(&dir, "around");
    let with =
        ["-c", "protocol.file.allow=always", "submodule", "--quiet", "add", shop.to_str().unwrap(), "sub"];
    git(&around, &with);
    for (name, bare) in [
        ("shop", false),
        ("shop/inside", false),
        ("apart", false),
        ("parted", false),
        ("led", false),
        ("around/sub", false),
        ("bare", true),
    ] {
        let at = dir.join(name);
        let does = |asked: &[&str]| {
            let said = asks(&walls, &at, asked);
            assert!(said.status.success(), "{name} {asked:?}: {}", String::from_utf8_lossy(&said.stderr));
        };
        if !bare {
            std::fs::write(at.join("work.md"), format!("{name}\n")).unwrap();
            does(&["add", "-A"]);
            does(&["commit", "--quiet", "-m", "Work"]);
            assert_eq!(git(&at, &["log", "-1", "--format=%s"]), "Work", "{name}");
            // One of its files changed above the folder it is asked in too.
            does(&["reset", "--quiet", "--hard", "HEAD"]);
        }
        let lane = at.join(".lanes/one").display().to_string();
        let branch = format!("lane/{}", name.replace('/', "-"));
        does(&["worktree", "add", "--quiet", "-b", &branch, &lane]);
        std::fs::write(at.join(".lanes/one/more.md"), "more\n").unwrap();
        for asked in [&["add", "-A"][..], &["commit", "--quiet", "-m", "More"]] {
            let said = asks(&walls, Path::new(&lane), asked);
            assert!(said.status.success(), "{name}'s: {}", String::from_utf8_lossy(&said.stderr));
        }
        does(&["worktree", "remove", "--force", &lane]);
        does(&["maintenance", "run", "--auto", "--quiet"]);
    }
}

#[test]
fn what_reads_reaches_a_remote_or_is_signed_is_started_as_it_was_and_so_is_all_where_none_is_held() {
    let dir = scratch("written-which");
    let shop = repository(&dir, "shop");
    let commit = &["commit", "--allow-empty", "-m", "one"][..];
    let plain = |ready: &Ready| !ready.held && ready.git.get_program() == "git" && ready.unheld.is_none();
    if let Some(walls) = system() {
        for asked in
            [&["rev-parse", "HEAD"][..], &["status"], &["fetch", "origin"], &["push", "origin", "main"]]
        {
            assert!(plain(&readied(&walls, &shop, asked)), "{asked:?}");
        }
        for asked in [commit, &["add", "-A"], &["maintenance", "run", "--auto"]] {
            assert!(readied(&walls, &shop, asked).held, "{asked:?}");
        }
        // What signs may start a program that writes in the person's home.
        assert!(plain(&ready(&walls, &shop, &shop, told(&shop, commit), commit, true).unwrap()));
        let add = &["add", "-A"][..];
        assert!(ready(&walls, &shop, &shop, told(&shop, add), add, true).unwrap().held);
        // Where no repository is found one may be there by the time git looks: it says so itself, and has
        // nowhere to write.
        let mut unfound = Command::new("/bin/sh");
        unfound.current_dir("/").args(["-c", WRITES, "sh"]).args([&shop, &dir, &dir.join("made")]);
        let stood = stands(&dir);
        let mut ready = ready(&walls, Path::new("/"), Path::new("/"), unfound, commit, false).unwrap();
        assert!(ready.held && ready.git.output().unwrap().status.success());
        assert_eq!(stands(&dir), stood);
        let said = readied(&walls, Path::new("/"), commit).git.output().unwrap();
        assert!(String::from_utf8_lossy(&said.stderr).contains("not a git repository"), "{said:?}");
    }
    // A link in the place of the repository itself is somebody's too: what writes is not asked, what reads is.
    let linked = dir.join("linked");
    std::fs::create_dir_all(&linked).unwrap();
    symlink(shop.join(".git"), linked.join(".git")).unwrap();
    let refused = ready(&Walls::Open, &linked, &linked, told(&linked, commit), commit, false);
    assert!(refused.err().expect("it was let be asked").contains("linked/.git` is a link"));
    assert!(plain(&readied(&Walls::Open, &linked, &["rev-parse", "HEAD"])));
    // Nor is what writes asked in a card's worktree that is led to another repository than the project's.
    let other = repository(&dir, "other");
    std::fs::create_dir_all(shop.join(".lanes/led")).unwrap();
    git(&other, &["worktree", "add", "--quiet", "--detach", "../shop/.lanes/led/there"]);
    std::fs::rename(shop.join(".lanes/led/there/.git"), shop.join(".lanes/led/.git")).unwrap();
    let led = shop.join(".lanes/led");
    let refused = ready(&Walls::Open, &shop, &led, told(&led, commit), commit, false);
    assert!(refused.err().expect("it was let be asked").contains("no worktree's part of this project's"));
    // Where no repository is, git is left to say so.
    assert!(plain(&readied(&Walls::Open, Path::new("/"), commit)));
    // With no wall each place is looked at all the same, those no word names too.
    let none = Walls::Held(dir.join("nothing"));
    for walls in [Walls::Open, none] {
        let file = dir.join("theirs");
        std::fs::write(&file, "the person's own\n").unwrap();
        for name in ["COMMIT_EDITMSG", "logs/refs/heads/other/one", "logs/refs/remotes/origin/main"] {
            let link = shop.join(".git").join(name);
            std::fs::create_dir_all(link.parent().unwrap()).unwrap();
            let _ = std::fs::remove_file(&link);
            symlink(&file, &link).unwrap();
        }
        let mut looked = readied(&walls, &shop, commit);
        assert_eq!(looked.taken.len(), 3, "{:?}", looked.taken);
        assert_eq!((looked.held, looked.unheld.is_some()), (false, walls != Walls::Open));
        assert!(looked.git.output().unwrap().status.success());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "the person's own\n");
        // A folder of branches that is a link is somebody's, and stays: git is not asked.
        let led = shop.join(".git/refs/heads/led");
        std::fs::create_dir_all(dir.join("elsewhere")).unwrap();
        symlink(dir.join("elsewhere"), &led).unwrap();
        let refused = ready(&walls, &shop, &shop, told(&shop, commit), commit, false);
        let why = refused.err().expect("it was let be asked");
        assert!(why.starts_with("`.git/refs/heads/led` is a link") && why.contains("mount --bind"), "{why}");
        std::fs::remove_file(&led).unwrap();
        // So is a folder of objects.
        let objects = shop.join(".git/objects/ab");
        let _ = std::fs::rename(&objects, dir.join("ab"));
        symlink(dir.join("elsewhere"), &objects).unwrap();
        let refused = ready(&walls, &shop, &shop, told(&shop, commit), commit, false);
        let why = refused.err().expect("it was let be asked");
        assert!(why.starts_with("`.git/objects/ab` is a link") && why.contains("mount --bind"), "{why}");
        std::fs::remove_file(&objects).unwrap();
        let _ = std::fs::rename(dir.join("ab"), &objects);
        // A branch that is itself a link is let be, to a file and to nothing: git writes in its place.
        for to in [shop.join(".git/HEAD"), dir.join("nothing")] {
            symlink(to, &led).unwrap();
            assert!(ready(&walls, &shop, &shop, told(&shop, commit), commit, false).is_ok());
            assert!(led.is_symlink());
            std::fs::remove_file(&led).unwrap();
        }
    }
}
