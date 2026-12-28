//! A sign-in renewed by somebody else while a turn is at work with it: the
//! turn costs one more start of its program, and no person.
//!
//! Behind a wall a sign-in that is one file is shown as the file that was
//! there when the program started. Whoever renews it puts another file in
//! its place, and the program that is running goes on reading the old one.
//!
//! Held behind the system's own wall, since what is asked is what a
//! program that is running reads there. The program and the sign-in are
//! stand-ins.
#![cfg(unix)]

use std::io::Write;
use std::time::Duration;

use agents::TurnRequest;
use hosting::Walls;

use crate::soon;
use crate::walls::Walled;

const WALL: &str = "  wall:\n    beside: [\"..\"]\n    keeps: [\".standin\"]\n    \
                    signin: [\".standin/credentials\"]\n  retry:\n    renewal: [\"session expired\"]\n    \
                    after: 1ms\n";

/// Reads its sign-in as it starts. With an old one it waits to be told to
/// go on, reads it again as a program about to renew it does, and fails
/// where it is still the old one.
const PROGRAM: &str = r#"#!/bin/sh
if [ "$1" = models ]; then
    printf '{"models":[{"key":"quick"},{"key":"careful"}]}\n'
    exit 0
fi
cat >/dev/null
read -r found < "$HOME/.standin/credentials"
echo "started with: $found" >> "$HOME/read"
if [ "$found" = expired ]; then
    read -r on < "$HOME/goes-on"
    read -r found < "$HOME/.standin/credentials"
    echo "went on with: $found" >> "$HOME/read"
fi
if [ "$found" = expired ]; then
    echo 'Failed to authenticate: session expired and could not be refreshed' >&2
    exit 1
fi
echo '{"text":"signed in"}'
"#;

#[tokio::test]
async fn a_sign_in_renewed_while_a_turn_runs_costs_that_turn_one_new_start_and_no_person() {
    let walls = Walls::system();
    if let Err(why) = walls.can() {
        println!("skipped: this system holds no wall ({why})");
        return;
    }
    let walled = Walled::holding(walls).await;
    walled.package_says(WALL).await;
    crate::program(&walled.here.join("program"), PROGRAM);
    let rig = &walled.rig;
    let signin = walled.home.join(".standin/credentials");
    std::fs::write(&signin, "expired\n").unwrap();
    // Its home of its own, where it says what it read and waits.
    let own = rig.dir.join("slots/builder/home");
    std::fs::create_dir_all(&own).unwrap();
    let (read, goes_on) = (own.join("read"), own.join("goes-on"));
    assert!(std::process::Command::new("mkfifo").arg(&goes_on).status().unwrap().success());

    let request = TurnRequest {
        slot: "builder".into(),
        kind: "task".into(),
        thread: "lane:shop-1".into(),
        prompt: "Please see to this.".into(),
        ..TurnRequest::default()
    };
    let turn = rig.agents.enqueue(request).await.unwrap();
    crate::outlives::until(rig, &read, |file| {
        std::fs::read_to_string(file).is_ok_and(|said| said == "started with: expired\n")
    })
    .await;

    // Somebody else renews it, as such a program does: a new file, put in
    // the place of the old one.
    let renewed = walled.home.join(".standin/credentials.new");
    std::fs::write(&renewed, "renewed\n").unwrap();
    std::fs::rename(&renewed, &signin).unwrap();
    let next = rig.clock.sleep_count() + 1;
    // Opened to read as well, so that opening it waits for nobody.
    let mut pipe = std::fs::OpenOptions::new().read(true).write(true).open(&goes_on).unwrap();
    pipe.write_all(b"on\n").unwrap();
    soon("the second try", rig.clock.sleeps_started(next)).await;
    rig.clock.advance(Duration::from_millis(1));

    let turn = soon("the turn to end", rig.agents.wait(&turn)).await.unwrap();
    assert_eq!((turn.status.as_str(), turn.reply.as_str()), ("done", "signed in"), "{:?}", turn.error);
    assert_eq!(
        std::fs::read_to_string(&read).unwrap(),
        "started with: expired\nwent on with: expired\nstarted with: renewed\n",
        "what each start of its program read"
    );
    let again = rig.events("agent.turn.again").await;
    assert_eq!(again.len(), 1, "{again:?}");
    assert_eq!((&again[0].data["renewal"], &again[0].data["card"]), (&true.into(), &"shop-1".into()));
}
