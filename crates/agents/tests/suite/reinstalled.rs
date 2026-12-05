//! The program installed again while agents work behind walls, and the
//! daemon started again on it: every agent's client works throughout.
//!
//! An install puts the new program in by a rename over the old one
//! (`xtask/src/install.rs`). The daemon that is running was started from
//! the old one, and the system names that afterwards by a path that is not
//! there (`<path> (deleted)`): a wall that asked the system then showed no
//! program at all, and what its agent found at the path was the empty file
//! a wall before had left in its home to show the program over. Here the
//! program is a script under the home of whoever runs the daemon, as an
//! install puts it, and a real wall is held where the system holds one.
#![cfg(unix)]

use std::path::{Path, PathBuf};

use agents::{SlotSpec, TurnRequest};
use hosting::Walls;

use crate::walls::Walled;
use crate::{ada, soon};

/// Where the rig says its daemon was started from (`Config::program`).
fn installed(walled: &Walled) -> PathBuf {
    walled.home.join(".local/lib/installed/factory")
}

/// Installs the client that says `text`, as an install does: written
/// beside, and renamed over whatever is there.
fn install(walled: &Walled, text: &str) {
    let at = installed(walled);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    let beside = at.with_file_name(".factory.new");
    crate::program(&beside, &format!("#!/bin/sh\necho '{text}'\n"));
    std::fs::rename(&beside, &at).unwrap();
}

/// Waits until `file` has been made, told by the system when it is.
async fn made(walled: &Walled, file: &Path) {
    let mut changes = walled.rig.hosting.watch().files(&[file]).or_looking();
    soon(&format!("{} to be made", file.display()), async {
        while !file.exists() {
            changes.next().await;
        }
    })
    .await;
}

/// What `slot` says its client said, asked for a turn of its own.
async fn asks(walled: &Walled, slot: &str) -> String {
    let turn = walled.does(slot, &format!("echo \"now: $({})\"", brand::CLI), None).await;
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    turn.reply
}

#[tokio::test]
async fn installed_again_while_agents_work_behind_walls_every_agents_client_works_before_and_after_the_restart()
 {
    let walls = Walls::system();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let mut walled = Walled::holding(walls).await;
    let outlives = SlotSpec { name: "builder".into(), outlives: Some(true), ..SlotSpec::default() };
    walled.rig.agents.ensure(outlives, &ada()).await.unwrap();
    walled.rig.agent("helper", "standin").await;
    // Its daemon is started from the program an install put in the home.
    install(&walled, "client one");
    walled.rig.restart().await;
    let said = asks(&walled, "helper").await;
    assert!(said.contains("now: client one"), "{said}");

    // A turn that asks its client, waits to be let go, and asks it again.
    let project = walled.project();
    let (before, go) = (project.join("said-before"), project.join("go"));
    let fifo = std::process::Command::new("mkfifo").arg(&go).status().unwrap();
    assert!(fifo.success());
    let tries = format!(
        "echo \"before: $({cli})\" > said.tmp && mv said.tmp said-before; read word < go; echo \"after: $({cli})\"",
        cli = brand::CLI
    );
    let request = TurnRequest {
        slot: "builder".into(),
        kind: "task".into(),
        thread: "work".into(),
        prompt: format!("Please see to this.\n{tries}"),
        ..TurnRequest::default()
    };
    let id = walled.rig.agents.enqueue(request).await.unwrap();
    made(&walled, &before).await;
    assert_eq!(std::fs::read_to_string(&before).unwrap(), "before: client one\n");

    // Installed again mid-turn, the daemon still the one from before: a
    // turn begun now is shown the program now at that path, whole.
    install(&walled, "client two");
    let said = asks(&walled, "helper").await;
    assert!(said.contains("now: client two"), "{said}");

    // The daemon started again on it, with the turn mid-way: the turn is
    // taken up, and its client still answers, the one it was shown.
    walled.rig.restart().await;
    walled.rig.event("agent.turn.started", |event| event.data["taken_up"] == true).await;
    let letting = std::thread::spawn(move || std::fs::write(go, "go\n"));
    let turn = soon("the turn to end", walled.rig.agents.wait(&id)).await.unwrap();
    letting.join().unwrap().unwrap();
    assert_eq!(turn.status, "done", "{:?}", turn.error);
    assert!(turn.reply.contains("after: client one"), "{}", turn.reply);
    assert_eq!(turn.restarts, 1);

    // And a turn after the restart asks the new one.
    let said = asks(&walled, "helper").await;
    assert!(said.contains("now: client two"), "{said}");
    let said = asks(&walled, "builder").await;
    assert!(said.contains("now: client two"), "{said}");
}
