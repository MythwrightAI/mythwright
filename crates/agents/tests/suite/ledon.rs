//! A sign-in that the person keeps as a link into a project, which an agent
//! that may change that project leads on to another of their files
//! (`hosting::wall::led`): the next start of any agent is refused with a
//! sentence that says what to do, and the file is shown to nobody.
//!
//! Asked behind the system's own wall, with stand-ins for the program and for
//! everything of the person's.
#![cfg(unix)]

use std::os::unix::fs::symlink;
use std::path::Path;

use agents::SlotSpec;

use crate::ada;
use crate::cleared::{NOW, starts_by_writing};
use crate::homes::does;
use crate::onlyread::{read, said};
use crate::walls::Walled;

const READS: &str = "cat \"$HOME/.standin/credentials\"";

/// The person's sign-in moved into a folder of settings in their home, which
/// is another project of theirs, and linked.
async fn linked_into_another_project(walled: &Walled) -> std::path::PathBuf {
    let project = walled.home.canonicalize().unwrap().join("dotfiles");
    std::fs::create_dir(&project).unwrap();
    walled.rig.studio.projects.create("Dotfiles", Some(project.clone()), &ada()).await.unwrap();
    let (kept, name) = (project.join("standin/credentials"), walled.home.join(".standin/credentials"));
    std::fs::create_dir_all(kept.parent().unwrap()).unwrap();
    std::fs::rename(&name, &kept).unwrap();
    symlink(&kept, &name).unwrap();
    kept
}

/// Holds that `builder` is not started, and why: it says each of `parts`, and
/// nothing of working with no wall.
async fn is_refused(walled: &Walled, parts: &[&Path]) {
    let turn = does(walled, None, READS).await.unwrap();
    assert_eq!(turn.status, "failed", "shown: {}", turn.reply);
    let why = turn.error.unwrap();
    println!("{why}\n");
    for part in parts {
        assert!(why.contains(&format!("`{}`", part.display())), "{}: {why}", part.display());
    }
    assert!(why.contains("was not started") && why.contains("link's place"), "{why}");
    assert!(!why.contains("no-wall") && !why.contains("a private key"), "{why}");
    assert!(walled.rig.events("agent.turn.again").await.is_empty());
}

#[tokio::test]
async fn a_sign_in_linked_into_a_project_is_not_led_on_to_another_file_by_who_may_change_the_project() {
    let Some(walled) = starts_by_writing(NOW).await else { return };
    let kept = linked_into_another_project(&walled).await;
    let name = walled.home.join(".standin/credentials");
    // Linked once it is shown, and renewed where it is.
    said(&does(&walled, None, READS).await.unwrap(), &["the person's own sign-in"]);
    let renews = "echo renewed > \"$HOME/.standin/credentials\" && echo done";
    said(&does(&walled, None, renews).await.unwrap(), &["done"]);
    assert_eq!(read(&kept), "renewed\n");

    // The file replaced, as an agent that works there could.
    let key = walled.home.join(".ssh/id_rsa");
    std::fs::remove_file(&kept).unwrap();
    symlink(&key, &kept).unwrap();
    is_refused(&walled, &[&name, &kept, &key]).await;
    // The folder it is in replaced, where the other has a file of that name.
    let folder = kept.parent().unwrap();
    std::fs::remove_dir_all(folder).unwrap();
    std::fs::write(walled.home.join(".ssh/credentials"), "a private key").unwrap();
    symlink(walled.home.join(".ssh"), folder).unwrap();
    is_refused(&walled, &[&name, folder, &walled.home.join(".ssh/credentials")]).await;
    assert_eq!(read(&key), "a private key");

    // Put right as it says, it is signed in again.
    std::fs::remove_file(&name).unwrap();
    std::fs::write(&name, "the person's own sign-in").unwrap();
    said(&does(&walled, None, READS).await.unwrap(), &["the person's own sign-in"]);
}

#[tokio::test]
async fn an_agent_that_may_change_the_folder_a_sign_in_is_linked_into_is_not_started_with_it() {
    let Some(walled) = starts_by_writing(NOW).await else { return };
    let kept = linked_into_another_project(&walled).await;
    let (project, name) =
        (kept.parent().unwrap().parent().unwrap().to_path_buf(), walled.home.join(".standin/credentials"));
    let may = |reads: &[&Path], changes: &[&Path]| {
        let said = |all: &[&Path]| Some(all.iter().map(|one| one.to_string_lossy().into_owned()).collect());
        SlotSpec { name: "builder".into(), reads: said(reads), changes: said(changes), ..SlotSpec::default() }
    };
    for (reads, changes) in [(vec![], vec![project.as_path()]), (vec![project.as_path()], vec![])] {
        walled.rig.agents.ensure(may(&reads, &changes), &ada()).await.unwrap();
        is_refused(&walled, &[&name, &kept, &project]).await;
    }
    walled.rig.agents.ensure(may(&[], &[]), &ada()).await.unwrap();
    said(&does(&walled, None, READS).await.unwrap(), &["the person's own sign-in"]);
    // Nor in the project it works in itself.
    walled.rig.agents.move_to("builder", Some("dotfiles".into()), &ada(), &walled.rig.engine).await.unwrap();
    is_refused(&walled, &[&name, &kept, &project]).await;
}
