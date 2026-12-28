//! A project's folder put somewhere else on the disk, as plain paths
//! (`projects::shifted`): renamed on one disk, copied whole to another
//! with every file as it was, finished from what is there when it was
//! cut off anywhere, and its repository's worktrees told where they are.

use std::path::{Path, PathBuf};

use projects::Stop;
use projects::shifted::{self, Came};

/// A folder of this test's own, empty.
fn place(called: &str) -> PathBuf {
    let top = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("projects-shifted").join(called);
    let _ = std::fs::remove_dir_all(&top);
    std::fs::create_dir_all(&top).unwrap();
    kernel::whole::whole(&top).unwrap()
}

/// Git as this suite asks it, in `dir`: who commits is the repository's,
/// never the environment's (`kernel::git::WHO`).
fn git(dir: &Path, args: &[&str]) -> String {
    let mut git = std::process::Command::new("git");
    git.current_dir(dir).args(args);
    for name in kernel::git::WHO {
        git.env_remove(name);
    }
    let ran = git.output().unwrap();
    assert!(ran.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&ran.stderr));
    String::from_utf8_lossy(&ran.stdout).trim().to_string()
}

/// A project's folder that is a repository with one commit and a card's
/// worktree in it, as the fleet makes one (`.lanes/<card>` on `lane/<card>`).
fn project(at: &Path) -> PathBuf {
    let dir = at.join("shop");
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "--quiet", "--initial-branch=main", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    git(&dir, &["config", "core.autocrlf", "false"]);
    std::fs::write(dir.join("README.md"), "the shop\n").unwrap();
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "first"]);
    git(&dir, &["worktree", "add", "--quiet", "-b", "lane/shop-1", ".lanes/shop-1"]);
    std::fs::write(dir.join(".lanes/shop-1/CHANGES.md"), "changed\n").unwrap();
    git(&dir.join(".lanes/shop-1"), &["add", "-A"]);
    git(&dir.join(".lanes/shop-1"), &["commit", "--quiet", "-m", "shop-1: Add a cart"]);
    dir
}

/// Where git says the repository at `dir` and its worktrees are, and
/// that none is lost.
fn worktrees(dir: &Path) -> Vec<String> {
    let listed = git(dir, &["worktree", "list", "--porcelain"]);
    assert!(!listed.contains("prunable"), "{listed}");
    shifted::listed(dir)
}

fn said(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[test]
fn a_folder_moved_on_one_disk_is_renamed_and_its_repository_and_worktrees_are_told_where_they_are() {
    let at = place("renamed");
    let from = project(&at);
    let to = at.join("black-friday").join("shop");

    let came = shifted::shift(&from, &to, false, None).unwrap();
    assert_eq!(came, Came::Moved { copied: false, left: None });
    assert!(!from.exists());
    let repaired = shifted::repair(&from, &from, &to);

    assert_eq!(repaired.said, None);
    assert_eq!(repaired.worktrees, vec![said(&to), said(&to.join(".lanes/shop-1"))]);
    assert_eq!(worktrees(&to), repaired.worktrees);
    // Each side finds the other where it now is.
    assert_eq!(git(&to.join(".lanes/shop-1"), &["log", "-1", "--format=%s"]), "shop-1: Add a cart");
    assert_eq!(git(&to, &["log", "-1", "--format=%s", "lane/shop-1"]), "shop-1: Add a cart");
    git(&to, &["merge", "--quiet", "--no-edit", "lane/shop-1"]);
    assert_eq!(std::fs::read_to_string(to.join("CHANGES.md")).unwrap(), "changed\n");
}

#[test]
fn a_folder_copied_to_another_disk_keeps_every_file_as_it_was_and_the_old_one_is_removed() {
    let at = place("copied");
    let from = project(&at);
    std::fs::create_dir_all(from.join("bin")).unwrap();
    std::fs::write(from.join("bin/run"), "#!/bin/sh\n").unwrap();
    let before = std::fs::metadata(from.join("README.md")).unwrap().modified().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(from.join("bin/run"), std::fs::Permissions::from_mode(0o755)).unwrap();
        std::os::unix::fs::symlink("../README.md", from.join("bin/readme")).unwrap();
    }
    let to = at.join("elsewhere").join("shop");

    let came = shifted::shift(&from, &to, true, None).unwrap();

    assert_eq!(came, Came::Moved { copied: true, left: None });
    assert!(!from.exists());
    assert!(!shifted::staging(&to).exists());
    // When each file last changed is as it was: a look over the files finds nothing changed.
    assert_eq!(std::fs::metadata(to.join("README.md")).unwrap().modified().unwrap(), before);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(to.join("bin/run")).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
        assert_eq!(std::fs::read_link(to.join("bin/readme")).unwrap(), PathBuf::from("../README.md"));
    }
    // Git's own files, which may only be read, came too, and the repository is whole.
    let repaired = shifted::repair(&from, &from, &to);
    assert_eq!(repaired.worktrees, vec![said(&to), said(&to.join(".lanes/shop-1"))]);
    assert_eq!(worktrees(&to), repaired.worktrees);
    git(&to, &["fsck", "--no-progress"]);
    assert_eq!(git(&to.join(".lanes/shop-1"), &["log", "-1", "--format=%s"]), "shop-1: Add a cart");
}

#[test]
fn a_move_cut_off_anywhere_is_finished_from_what_is_on_the_disk() {
    // Before anything, a copy half made, a whole copy not put in place,
    // one put in place with the old folder there, and either way done.
    let cuts: [(&str, bool, Option<Stop>); 5] = [
        ("before", true, Some(Stop::Noted)),
        ("half", true, None),
        ("copied", true, Some(Stop::Copied)),
        ("placed", true, Some(Stop::Placed)),
        ("renamed", false, None),
    ];
    for (called, copy, stop) in cuts {
        let at = place(&format!("cut-{called}"));
        let from = project(&at);
        let to = at.join("black-friday").join("shop");
        match (called, stop) {
            ("before", _) => {}
            ("half", _) => {
                std::fs::create_dir_all(shifted::staging(&to).join(".git")).unwrap();
                std::fs::write(shifted::staging(&to).join("README.md"), "half").unwrap();
            }
            (_, Some(stop)) => {
                assert_eq!(shifted::shift(&from, &to, copy, Some(stop)).unwrap(), Came::Stopped)
            }
            (_, None) => {
                assert!(matches!(shifted::shift(&from, &to, copy, None).unwrap(), Came::Moved { .. }))
            }
        }

        let came = shifted::finish(&from, &to, copy).unwrap();

        assert!(matches!(came, Came::Moved { left: None, .. }), "{called}: {came:?}");
        assert!(!from.exists(), "{called}: the old folder is there still");
        assert!(!shifted::staging(&to).exists(), "{called}: a copy is left beside it");
        assert_eq!(std::fs::read_to_string(to.join("README.md")).unwrap(), "the shop\n", "{called}");
        shifted::repair(&from, &from, &to);
        assert_eq!(worktrees(&to), vec![said(&to), said(&to.join(".lanes/shop-1"))], "{called}");
    }
}

#[test]
fn a_move_with_neither_folder_there_is_not_finished_and_says_why() {
    let at = place("neither");
    let why = shifted::finish(&at.join("shop"), &at.join("elsewhere"), false).unwrap_err();
    assert!(why.message.contains("neither"), "{}", why.message);
}

#[test]
fn a_folder_that_is_no_repository_is_moved_and_nothing_is_asked_of_git() {
    let at = place("plain");
    // Git asked here all the same finds this one, and never the checkout the tests are run from.
    git(&at, &["init", "--quiet", "--initial-branch=main", "."]);
    let from = at.join("notes");
    // Nor is one with an empty folder of that name, as a wall leaves it.
    std::fs::create_dir_all(from.join(".git")).unwrap();
    std::fs::write(from.join("a.md"), "a").unwrap();
    let to = at.join("kept").join("notes");
    shifted::shift(&from, &to, false, None).unwrap();
    assert_eq!(shifted::repair(&from, &from, &to), shifted::Repaired::default());
    assert_eq!(std::fs::read_to_string(to.join("a.md")).unwrap(), "a");
}
