//! What the daemon's git may write (`hosting::written`): with a link put back
//! right after the look, which is the moment a program at work has; wherever a
//! project's repository is; and which git is behind a wall and which is not.
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use hosting::Walls;
use hosting::written::{Ready, ready};

use crate::walls::scratch;

/// Git as the daemon asks it, told `asked`, as somebody who commits.
fn told(dir: &Path, asked: &[&str]) -> Command {
    let mut git = kernel::git::git(dir);
    git.args(["-c", "user.name=Ada", "-c", "user.email=ada@example.invalid"]).args(asked);
    git
}

fn git(dir: &Path, asked: &[&str]) -> String {
    let said = told(dir, asked).output().unwrap();
    assert!(said.status.success(), "git {asked:?}: {}", String::from_utf8_lossy(&said.stderr));
    String::from_utf8_lossy(&said.stdout).trim().to_string()
}

/// A repository in the folder `name` of `dir`, with one commit.
fn repository(dir: &Path, name: &str) -> PathBuf {
    let shop = dir.join(name);
    std::fs::create_dir_all(&shop).unwrap();
    git(&shop, &["init", "--quiet", "-b", "main"]);
    std::fs::write(shop.join(".gitignore"), ".lanes/\n").unwrap();
    git(&shop, &["add", "-A"]);
    git(&shop, &["commit", "--quiet", "-m", "Begin"]);
    shop.canonicalize().unwrap()
}

/// The system's wall, where it holds one.
fn system() -> Option<Walls> {
    let walls = Walls::system();
    match walls.can() {
        Ok(()) => Some(walls),
        Err(why) => {
            println!("not played: this system holds no wall ({why})");
            None
        }
    }
}

fn readied(walls: &Walls, dir: &Path, asked: &[&str]) -> Ready {
    ready(walls, dir, told(dir, asked), asked, false).unwrap()
}

fn asks(walls: &Walls, dir: &Path, asked: &[&str]) -> Output {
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
        assert!(plain(&ready(&walls, &shop, told(&shop, commit), commit, true).unwrap()));
        let add = &["add", "-A"][..];
        assert!(ready(&walls, &shop, told(&shop, add), add, true).unwrap().held);
    }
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
        let refused = ready(&walls, &shop, told(&shop, commit), commit, false);
        let why = refused.err().expect("it was let be asked");
        assert!(why.starts_with("`.git/refs/heads/led` is a link") && why.contains("mount --bind"), "{why}");
        std::fs::remove_file(&led).unwrap();
    }
}
