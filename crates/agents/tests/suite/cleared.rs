//! What a wall leaves behind in an agent's own home, and when it is taken
//! away (`agents::cleared`): to lay a file there its holder makes an empty
//! one that nobody may write, which is in the program's way once nothing is
//! laid on it.
//!
//! All of it is asked behind the system's own wall, so that what is left is
//! what its holder leaves, with a stand-in for a program that opens a file to
//! be written as it starts and ends where it cannot.
#![cfg(unix)]

use std::io::Write;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use agents::{SlotSpec, TurnRequest};
use hosting::Walls;

use crate::homes::{does, kept};
use crate::onlyread::{named_to_the_daemon, read, said};
use crate::walls::Walled;
use crate::{ada, soon};

/// A program that cannot start without writing its id, as one was found not
/// to on 28 December 2026.
const WRITES_ITS_ID: &str = r#"#!/bin/sh
at=${STANDIN_FOLDER:-$HOME/.standin}
mkdir -p "$at" 2>/dev/null
{ test -s "$at/id" || echo 'an id of its own'; } >> "$at/id" || { echo "cannot start" >&2; exit 13; }
if [ "$1" = models ]; then
    printf '{"models":[{"key":"quick"}]}\n'
    exit 0
fi
said=$(sh -c "$(tail -n 1)" 2>&1 | awk 'NR>1{printf "\\n"} {printf "%s", $0}')
printf '{"text":"%s"}\n' "$said"
"#;

/// Its package as it was, which has the id only read, and as it is.
pub(crate) const BEFORE: &str = "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\", \".standin.json\"]\n    \
                      signin: [\".standin/credentials\", \".standin/second\", \".standin.json\"]\n    \
                      reads: [\".standin/settings\", \".standin/id\"]\n";
pub(crate) const NOW: &str = "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\", \".standin.json\"]\n    \
                   signin: [\".standin/credentials\"]\n    reads: [\".standin/settings\"]\n";

const THEIR_ID: &str = "the person's id\n";

/// `builder` on that program behind the system's own wall, where it holds
/// one, with the package as `wall` says.
pub(crate) async fn starts_by_writing(wall: &str) -> Option<Walled> {
    starts_behind(crate::system_walls(), wall).await
}

/// The same behind what holds a wall by the system's own.
pub(crate) async fn starts_behind(walls: Walls, wall: &str) -> Option<Walled> {
    if let Err(why) = crate::system_walls().can() {
        println!("skipped: this system holds no wall ({why})");
        return None;
    }
    let walled = Walled::holding(walls).await;
    crate::program(&walled.here.join("program"), WRITES_ITS_ID);
    walled.package_says(wall).await;
    Some(walled)
}

pub(crate) fn own(walled: &Walled) -> PathBuf {
    walled.rig.dir.join("slots/builder/home")
}

/// Holds that `file` is what a wall's holder leaves.
pub(crate) fn is_left(file: &Path) {
    let meta = file.symlink_metadata().unwrap_or_else(|err| panic!("{}: {err}", file.display()));
    assert!(meta.is_file(), "{}", file.display());
    assert_eq!((meta.len(), meta.permissions().mode() & 0o7777), (0, 0o444), "{}", file.display());
}

pub(crate) fn an_empty_one_only_read(file: &Path) {
    std::fs::write(file, "").unwrap();
    std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o444)).unwrap();
}

pub(crate) async fn tries(walled: &Walled) -> agents::tried::Tried {
    soon("the try to end", walled.rig.agents.try_program("builder", &ada())).await.unwrap()
}

#[tokio::test]
async fn a_program_that_could_not_start_under_the_package_before_starts_in_every_home_once_it_is_updated() {
    let Some(walled) = starts_by_writing(BEFORE).await else { return };
    let theirs = walled.home.join(".standin/id");
    std::fs::write(&theirs, THEIR_ID).unwrap();
    let channel = kept(&walled, "Pay review").await;
    let of_the_channel = walled.rig.dir.join("slots/builder/kept").join(&channel).join("home");
    let homes = [(None, own(&walled)), (Some(channel.as_str()), of_the_channel)];
    for (asked_in, own) in &homes {
        let turn = does(&walled, *asked_in, "echo started").await.unwrap();
        assert_eq!(turn.status, "failed", "{}", turn.reply);
        for file in [".standin/id", ".standin.json", ".standin/credentials"] {
            is_left(&own.join(file));
        }
    }

    walled.package_says(NOW).await;
    let makes = "echo started; echo mine > \"$HOME/.standin.json\" && cat \"$HOME/.standin/credentials\"";
    for (asked_in, own) in &homes {
        let turn = does(&walled, *asked_in, makes).await.unwrap();
        said(&turn, &["started", "the person's own sign-in"]);
        assert_eq!(read(&own.join(".standin/id")), "an id of its own\n");
        assert_eq!(read(&own.join(".standin.json")), "mine\n");
        // What it made is there in its next turn.
        said(&does(&walled, *asked_in, "cat \"$HOME/.standin.json\"").await.unwrap(), &["mine"]);
    }
    assert_eq!(read(&theirs), THEIR_ID);
    assert_eq!(read(&walled.home.join(".standin.json")), "{}");
}

#[tokio::test]
async fn trying_an_agent_straight_after_its_package_is_updated_finds_its_program_starting() {
    let Some(walled) = starts_by_writing(BEFORE).await else { return };
    std::fs::write(walled.home.join(".standin/id"), THEIR_ID).unwrap();
    let before = tries(&walled).await;
    assert!(before.walled && !before.ok, "{before:?}");
    is_left(&own(&walled).join(".standin/id"));
    walled.package_says(NOW).await;
    let now = tries(&walled).await;
    assert!(now.walled && now.ok, "{now:?}");
    assert_eq!(read(&own(&walled).join(".standin/id")), "an id of its own\n");
}

#[tokio::test]
async fn once_the_person_takes_a_file_of_theirs_away_the_agent_can_make_its_own() {
    let Some(walled) = starts_by_writing(NOW).await else { return };
    walled.on_full("builder").await;
    let theirs = walled.home.join(".standin");
    for file in ["settings", "credentials"] {
        let name = format!("$HOME/.standin/{file}");
        std::fs::write(theirs.join(file), "the person's\n").unwrap();
        said(&does(&walled, None, &format!("cat \"{name}\"")).await.unwrap(), &["the person's"]);
        is_left(&own(&walled).join(".standin").join(file));

        std::fs::remove_file(theirs.join(file)).unwrap();
        let makes = format!("echo mine > \"{name}\" && echo made");
        said(&does(&walled, None, &makes).await.unwrap(), &["made"]);
        assert!(!theirs.join(file).exists(), "{file}");
        assert_eq!(read(&own(&walled).join(".standin").join(file)), "mine\n");

        // Put back, the person's is what it is shown, and its own stays.
        std::fs::write(theirs.join(file), "the person's again\n").unwrap();
        said(&does(&walled, None, &format!("cat \"{name}\"")).await.unwrap(), &["the person's again"]);
        assert_eq!(read(&own(&walled).join(".standin").join(file)), "mine\n");
    }
}

#[tokio::test]
async fn nothing_is_taken_from_a_home_where_a_program_of_the_agent_is_at_work_taken_up_or_not() {
    for taken_up in [false, true] {
        let Some(mut walled) = starts_by_writing(BEFORE).await else { return };
        walled.on_full("builder").await;
        std::fs::write(walled.home.join(".standin/second"), "another sign-in\n").unwrap();
        let outlives = SlotSpec { name: "builder".into(), outlives: Some(true), ..SlotSpec::default() };
        walled.rig.agents.ensure(outlives, &ada()).await.unwrap();
        let (gate, asked) = (walled.project().join("gate"), walled.project().join("asked"));
        let waits = "mkfifo gate && echo asked > asked && read go < gate; cat \"$HOME/.standin/second\"; \
                     echo renewed > \"$HOME/.standin/credentials\" && echo renewed";
        let request = TurnRequest {
            slot: "builder".into(),
            kind: "task".into(),
            thread: "lane:shop-1".into(),
            prompt: format!("Please see to this.\n{waits}"),
            ..TurnRequest::default()
        };
        let turn = walled.rig.agents.enqueue(request).await.unwrap();
        crate::outlives::until(&walled.rig, &asked, |file| read(file).ends_with('\n')).await;

        // What its package no longer names is laid in its view, and in the
        // view of nothing that is started from now on.
        walled.package_says(NOW).await;
        if taken_up {
            walled.rig.restart().await;
            walled.rig.event("agent.turn.started", |event| event.data["taken_up"] == true).await;
        }
        assert!(tries(&walled).await.ok);
        let second = own(&walled).join(".standin/second");
        is_left(&second);

        // Open both ways, which waits for nobody, and until the turn is over:
        // what is written is lost where nobody has it open.
        let mut lets_go = std::fs::File::options().read(true).write(true).open(&gate).unwrap();
        lets_go.write_all(b"go on\n").unwrap();
        let turn = soon("the turn to end", walled.rig.agents.wait(&turn)).await.unwrap();
        drop(lets_go);
        said(&turn, &["another sign-in", "renewed"]);
        assert_eq!(read(&walled.home.join(".standin/credentials")), "renewed\n");

        // Nobody is at work there now.
        assert!(tries(&walled).await.ok);
        assert!(!second.exists(), "taken up: {taken_up}");
    }
}

#[tokio::test]
async fn a_file_that_is_empty_and_may_be_written_is_left() {
    let Some(walled) = starts_by_writing(NOW).await else { return };
    said(&does(&walled, None, ": > \"$HOME/.standin/mine\"; echo made").await.unwrap(), &["made"]);
    said(&does(&walled, None, "test -f \"$HOME/.standin/mine\" && echo there").await.unwrap(), &["there"]);
}

#[tokio::test]
async fn a_file_with_something_in_it_is_left_though_nobody_may_write_it() {
    let Some(walled) = starts_by_writing(NOW).await else { return };
    let makes = "echo kept > \"$HOME/.standin/mine\"; chmod 444 \"$HOME/.standin/mine\"; echo made";
    said(&does(&walled, None, makes).await.unwrap(), &["made"]);
    said(&does(&walled, None, "cat \"$HOME/.standin/mine\"").await.unwrap(), &["kept"]);
}

#[tokio::test]
async fn one_that_something_is_laid_on_again_is_left() {
    let Some(walled) = starts_by_writing(NOW).await else { return };
    let credentials = own(&walled).join(".standin/credentials");
    let which = || credentials.symlink_metadata().map(|meta| (meta.ino(), meta.mtime(), meta.mtime_nsec()));
    said(&does(&walled, None, "echo done").await.unwrap(), &["done"]);
    is_left(&credentials);
    let first = which().unwrap();
    let reads = "cat \"$HOME/.standin/credentials\"";
    said(&does(&walled, None, reads).await.unwrap(), &["the person's own sign-in"]);
    assert_eq!(which().unwrap(), first, "the same file, and not another made in its place");
}

#[tokio::test]
async fn nothing_is_taken_by_way_of_a_link_the_agent_put_in_its_home() {
    let Some(walled) = starts_by_writing(NOW).await else { return };
    walled.on_full("builder").await;
    let theirs = walled.home.join("elsewhere");
    std::fs::create_dir_all(&theirs).unwrap();
    an_empty_one_only_read(&theirs.join("empty"));
    let plants = format!(
        "mv \"$HOME/.standin\" \"$HOME/aside\" && ln -s '{}' \"$HOME/.standin\" && echo planted",
        theirs.display()
    );
    said(&does(&walled, None, &plants).await.unwrap(), &["planted"]);
    assert!(own(&walled).join(".standin/empty").exists(), "on the device the link leads to the person's");
    // Whether a program starts there is the agent's own doing.
    let turn = does(&walled, None, "echo done").await.unwrap();
    println!("{}: {:?}", turn.status, turn.error);
    println!("{:?}", tries(&walled).await);
    is_left(&theirs.join("empty"));
}

#[tokio::test]
async fn the_folder_shown_in_place_of_one_named_to_the_daemon_is_cleared_as_a_home_is() {
    const NAME: &str =
        "cleared::the_folder_shown_in_place_of_one_named_to_the_daemon_is_cleared_as_a_home_is";
    let Some(folder) = named_to_the_daemon(NAME) else { return };
    let Some(walled) = starts_by_writing(BEFORE).await else { return };
    walled.on_full("builder").await;
    for (file, holds) in [("id", THEIR_ID), ("credentials", "the sign-in\n"), ("settings", "theirs\n")] {
        std::fs::write(folder.join(file), holds).unwrap();
    }
    // One nobody may write, in the person's own folder.
    an_empty_one_only_read(&folder.join("empty"));
    let shown = own(&walled).join(".standin");
    assert_eq!(does(&walled, None, "echo started").await.unwrap().status, "failed");
    for file in ["id", "credentials", "settings"] {
        is_left(&shown.join(file));
    }

    walled.package_says(NOW).await;
    let reads = "cat \"$STANDIN_FOLDER/credentials\" \"$STANDIN_FOLDER/settings\"";
    said(&does(&walled, None, reads).await.unwrap(), &["the sign-in", "theirs"]);
    assert_eq!(read(&shown.join("id")), "an id of its own\n");
    assert_eq!(read(&folder.join("id")), THEIR_ID);
    is_left(&folder.join("empty"));

    std::fs::remove_file(folder.join("settings")).unwrap();
    let makes = "echo mine > \"$STANDIN_FOLDER/settings\" && echo made";
    said(&does(&walled, None, makes).await.unwrap(), &["made"]);
    assert!(!folder.join("settings").exists());
}
