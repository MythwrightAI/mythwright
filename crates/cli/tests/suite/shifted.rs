//! A project's folder moved from a terminal (`project move`), to a folder
//! said from where the command is run, and refused where it cannot go.

use crate::{Ran, Rig};

/// `project move` run from the rig's own folder, which a path is said from.
async fn moved(rig: &Rig, args: &[&str]) -> Ran {
    let mut asked = vec!["project", "move"];
    asked.extend_from_slice(args);
    let mut command = crate::command_in(&rig.dir, &rig.url, &asked);
    command.current_dir(&rig.dir);
    let output = command.output().await.unwrap();
    Ran {
        code: output.status.code().unwrap_or(-1),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_projects_folder_is_moved_from_a_terminal_and_refused_where_it_cannot_go() {
    let rig = Rig::signed_in().await;
    rig.run(&["project", "create", "--bare", "Shop"]).await.ok();
    let was = rig.project("shop");
    std::fs::write(was.join("NOTES.md"), "kept\n").unwrap();
    let full = rig.dir.join("full");
    std::fs::create_dir_all(&full).unwrap();
    std::fs::write(full.join("theirs.md"), "somebody's\n").unwrap();

    let missing = moved(&rig, &["shop"]).await;
    assert_ne!(missing.code, 0);
    assert!(missing.err.contains("where its folder is to go"), "{}", missing.err);
    let into_full = moved(&rig, &["shop", "full"]).await;
    assert_ne!(into_full.code, 0);
    assert!(into_full.err.contains("has something in it already"), "{}", into_full.err);
    let into_itself = moved(&rig, &["shop", "data/projects/shop/inside"]).await;
    assert_ne!(into_itself.code, 0);
    assert!(into_itself.err.contains("cannot be moved into itself"), "{}", into_itself.err);
    assert!(was.join("NOTES.md").exists(), "a refused move leaves the folder where it was");

    // Said from where the command is run, with what climbs worked out.
    let to = rig.dir.join("gathered").join("black-friday").join("shop");
    let moved = moved(&rig, &["shop", "gathered/elsewhere/../black-friday/shop"]).await.ok();
    assert!(moved.contains(&format!("The folder of `shop` is now at {}", to.display())), "{moved}");
    assert_eq!(std::fs::read_to_string(to.join("NOTES.md")).unwrap(), "kept\n");
    assert!(!was.exists());
    let listed = rig.run(&["project", "tree", "shop"]).await.ok();
    assert!(listed.contains("NOTES.md"), "{listed}");
    let help = rig.run(&["help", "project"]).await.ok();
    assert!(help.contains("project move <project> <dir>"), "{help}");
}
