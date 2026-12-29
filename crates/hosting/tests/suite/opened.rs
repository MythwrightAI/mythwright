//! A folder held open (`hosting::opened`): what is done to a name in it is done
//! in that folder, whatever a program has put in its place since, and no link
//! is followed on the way to it.
#![cfg(unix)]

use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use hosting::opened::{Folder, Is, Stopped};

use crate::walls::{put, scratch};

fn mode(path: &Path) -> u32 {
    path.symlink_metadata().unwrap().permissions().mode() & 0o7777
}

fn of_mode(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// Everything under `folder`: each name with its mode and what is in it.
fn stands(folder: &Path) -> Vec<(PathBuf, u32, String)> {
    let mut all = vec![(folder.to_path_buf(), mode(folder), String::new())];
    for entry in std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()) {
        match entry.is_dir() && !entry.is_symlink() {
            true => all.extend(stands(&entry)),
            false => all.push((entry.clone(), mode(&entry), std::fs::read_to_string(&entry).unwrap())),
        }
    }
    all.sort();
    all
}

/// An agent's home with the folder `.tool` in it, and the person's of the same
/// name, with a sign-in in it and shut against writing by a group or others.
fn homes(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let dir = scratch(name);
    let (own, theirs) = (dir.join("own"), dir.join("theirs/.tool"));
    std::fs::create_dir_all(own.join(".tool")).unwrap();
    put(&theirs.join("sign-in"), "a stand-in for a sign-in");
    of_mode(&theirs.join("sign-in"), 0o600);
    (dir, own, theirs)
}

#[test]
fn what_is_done_in_a_folder_held_open_is_done_there_though_a_link_was_put_in_its_place_meanwhile() {
    let (dir, own, theirs) = homes("opened-order");
    of_mode(&theirs, 0o500);
    let (tool, aside) = (own.join(".tool"), own.join("aside"));
    symlink("nowhere", tool.join("sign-in")).unwrap();
    let stood = stands(&theirs);

    // Come to and looked at: a link of the agent's, in its own folder.
    let held = Folder::at(&own).unwrap().within(".tool".as_ref()).unwrap().expect("it is a folder");
    assert_eq!(held.is("sign-in".as_ref()).unwrap(), Is::Link);
    // The program at work there puts the person's in its place.
    std::fs::rename(&tool, &aside).unwrap();
    symlink(&theirs, &tool).unwrap();
    // Each thing the daemon then does is done in the one it looked at.
    of_mode(&aside, 0o500);
    let did = [held.opens_to_us(), held.take_away("sign-in".as_ref()), held.make("made".as_ref())];
    assert_eq!(stands(&theirs), stood, "the person's folder was changed");
    assert!(did.iter().all(Result::is_ok), "{did:?}");
    assert_eq!((aside.join("sign-in").is_symlink(), aside.join("made").is_dir()), (false, true));
    assert_eq!(mode(&aside), 0o700);
    assert_eq!(held.names().unwrap(), ["made"]);

    // And come to anew it is no folder, but a link that is taken away.
    let home = Folder::at(&own).unwrap();
    assert!(home.within(".tool".as_ref()).unwrap().is_none());
    assert!(home.look(Path::new(".tool/sign-in")).is_none());
    assert_eq!(home.without_links(Path::new(".tool/sign-in"), false).unwrap(), Is::Nothing);
    assert!(!tool.is_symlink());
    assert_eq!(stands(&theirs), stood);
    of_mode(&theirs, 0o700);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_folder_is_made_in_the_place_of_a_link_on_the_way_to_it_and_nothing_where_the_link_leads() {
    let (dir, own, theirs) = homes("opened-way");
    let stood = stands(&theirs);
    let home = Folder::at(&own).unwrap();
    std::fs::remove_dir(own.join(".tool")).unwrap();
    symlink(&theirs, own.join(".tool")).unwrap();
    home.folder(Path::new(".tool/deep/er"), false).unwrap();
    assert!(own.join(".tool/deep/er").is_dir() && !own.join(".tool").is_symlink());
    // What is there already is let be, a file that is where one is to be too.
    put(&own.join(".tool/deep/file"), "the agent's");
    home.folder(Path::new(".tool/deep/er"), false).unwrap();
    assert_eq!(home.without_links(Path::new(".tool/deep/file"), false).unwrap(), Is::Other);
    assert_eq!(home.without_links(Path::new(".tool/deep/er"), false).unwrap(), Is::Folder);
    // No folder is made in the place of a file, nor is anything come to by a way up.
    for (within, at) in [(".tool/deep/file", ".tool/deep/file"), (".tool/deep/file/in", ".tool/deep/file")] {
        match home.folder(Path::new(within), true) {
            Err(Stopped::Not(named, _)) => assert_eq!(named, own.join(at)),
            other => panic!("{within}: {other:?}"),
        }
    }
    for within in ["../theirs/.tool/new", ".tool/../../theirs/new", "/new"] {
        assert!(matches!(home.folder(Path::new(within), true), Err(Stopped::Not(..))), "{within}");
        assert!(home.look(Path::new(within)).is_none(), "{within}");
    }
    assert_eq!(std::fs::read_to_string(own.join(".tool/deep/file")).unwrap(), "the agent's");
    assert_eq!(stands(&theirs), stood);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_folder_shut_against_writing_is_opened_only_where_that_is_allowed_and_needed() {
    let (dir, own, _) = homes("opened-shut");
    let home = Folder::at(&own).unwrap();
    put(&own.join(".tool/there"), "");
    symlink("nowhere", own.join("link")).unwrap();
    of_mode(&own, 0o555);
    if std::fs::write(own.join("tried"), "").is_ok() {
        println!("skipped: whoever runs this may write everywhere");
        return;
    }
    // What is there needs no writing.
    assert_eq!(home.without_links(Path::new(".tool/there"), false).unwrap(), Is::Other);
    home.folder(Path::new(".tool"), false).unwrap();
    for within in ["link", "new", "new/deeper"] {
        let made = home.folder(Path::new(within), false).map(|_| ());
        let seen = home.without_links(Path::new(within), false).map(|_| ());
        for came in [made, seen] {
            match came {
                Err(Stopped::Shut(at)) => assert_eq!(at, own, "{within}"),
                other => panic!("{within}: {other:?}"),
            }
        }
    }
    assert_eq!((mode(&own), own.join("link").is_symlink()), (0o555, true));
    // Allowed, it is opened to its owner, and to nobody else.
    assert_eq!(home.without_links(Path::new("link"), true).unwrap(), Is::Nothing);
    assert_eq!(mode(&own), 0o755);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_link_that_is_put_back_each_time_is_given_up_on_and_nothing_is_done_where_it_leads() {
    let (dir, own, theirs) = homes("opened-turned");
    let stood = stands(&theirs);
    let (home, link) = (Folder::at(&own).unwrap(), own.join("turned"));
    let over = AtomicBool::new(false);
    let (mut asked, mut turned) = (0, None);
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| {
                while !over.load(Ordering::Relaxed) {
                    let _ = symlink(&theirs, &link);
                }
            });
        }
        // Each asking comes to an end; which it comes to is chance, until one
        // finds the link there again each time.
        while turned.is_none() && asked < 1_000_000 {
            asked += 1;
            match home.folder(Path::new("turned/deep"), true) {
                Err(Stopped::Turned(at)) => turned = Some(at),
                Ok(_) => std::fs::remove_dir_all(&link).unwrap(),
                Err(other) => println!("{other:?}"),
            }
        }
        over.store(true, Ordering::Relaxed);
    });
    println!("given up on at asking {asked}");
    assert_eq!(turned, Some(link));
    assert_eq!(stands(&theirs), stood);
    std::fs::remove_dir_all(dir).unwrap();
}
