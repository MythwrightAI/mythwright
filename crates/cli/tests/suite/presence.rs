//! Whether an external agent is connected, with the real program (card 1153, E1 of
//! `docs/design/external-agents.md`): `agent list` says it, and when it last was; and a program following as the
//! agent that is killed leaves it away at once, found by the daemon reading the closed connection, not by the next
//! keep-alive it writes.

use std::time::Duration;

use crate::external::{handed, invitation};
use crate::fleets::{event_after, now};
use crate::followed::Following;
use crate::{Rig, scratch};

/// How long the daemon is given to find a killed program's connection closed: half the stream's keep-alive (20 s),
/// so that what finds it is reading, not the next write. `soon` would allow 40.
const FOUND_CLOSED: Duration = Duration::from_secs(10);

/// `walls`, invited with its own inbox alone and joined from a home of its own: that home.
async fn walls(rig: &Rig) -> std::path::PathBuf {
    let home = scratch("walls");
    let invited = invitation(&rig.run(&["agent", "invite", "walls"]).await.ok());
    handed(&home, &rig.url, &["agent", "join"], &invited).await.ok();
    // Away as soon as its last stream closes, with no grace to wait out: what is shown here is when it is found closed.
    rig.run(&["agent", "grace", "walls", "0s"]).await.ok();
    home
}

/// The line `agent list` prints for walls.
async fn listed(rig: &Rig) -> String {
    let listed = rig.run(&["agent", "list"]).await.ok();
    let line = listed.lines().find(|line| line.starts_with("walls"));
    line.unwrap_or_else(|| panic!("walls is not listed:\n{listed}")).to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn agent_list_says_whether_an_external_agent_is_connected_and_when_it_last_was() {
    let rig = Rig::signed_in().await;
    let home = walls(&rig).await;
    let line = listed(&rig).await;
    assert!(line.ends_with("joined, away, never connected; holds its own inbox alone"), "{line}");

    // Following its inbox as itself, it is connected.
    let before = now(&rig);
    let mut following = Following::start(&home, &rig.url, &["--as", "walls", "inbox", "--follow", "--json"]);
    event_after(&rig, before, "agent.slot.connected", |event| event.data["slot"] == "walls").await;
    let line = listed(&rig).await;
    assert!(line.ends_with("joined, connected; holds its own inbox alone"), "{line}");

    // Ended, it is away, and was last connected a moment ago.
    let before = now(&rig);
    following.child.kill().await.unwrap();
    event_after(&rig, before, "agent.slot.away", |event| event.data["slot"] == "walls").await;
    let line = listed(&rig).await;
    assert!(line.contains("joined, away, last connected "), "{line}");
    assert!(line.contains("just now") || line.contains("minute"), "{line}");
    assert!(!line.contains("until the factory stopped"), "{line}");
    // Somebody else's command, and one asked as the agent that follows nothing, connect nobody.
    let followed = crate::run_in(&home, &rig.url, &[], &["--as", "walls", "whoami"]).await.ok();
    assert!(followed.starts_with("walls (agent:walls)"), "{followed}");
    assert!(listed(&rig).await.contains("joined, away, last connected "));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_external_agent_whose_following_program_is_killed_is_away_without_waiting_for_a_keep_alive() {
    let rig = Rig::signed_in().await;
    let home = walls(&rig).await;
    let before = now(&rig);
    let mut following = Following::start(&home, &rig.url, &["--as", "walls", "inbox", "--follow", "--json"]);
    event_after(&rig, before, "agent.slot.connected", |event| event.data["slot"] == "walls").await;

    let before = now(&rig);
    following.child.kill().await.unwrap();
    let away = event_after(&rig, before, "agent.slot.away", |event| event.data["slot"] == "walls");
    match tokio::time::timeout(FOUND_CLOSED, away).await {
        Ok(away) => assert!(away.data.get("stopping").is_none(), "{:?}", away.data),
        Err(_) => panic!(
            "timed out waiting for: the killed program's connection to be found closed within {FOUND_CLOSED:?}, \
             half the stream's keep-alive"
        ),
    }
}
