//! An external agent that waits a while (`agent connect --wait`; card 1373), with the real program: what waited is
//! printed and it ends at once; with nothing waiting, the first line told is printed and it ends; with nothing told,
//! it says so and ends well when the time runs out. What a person says naming nobody in a channel where it is the one
//! listening is told to it so. How long it stays connected after (`agent grace`) is a setting of its slot.

use std::path::{Path, PathBuf};
use std::process::Output;

use crate::external::{handed, invitation};
use crate::fleets::{event_after, now};
use crate::{Rig, command_in, scratch, soon};

/// A factory with `shop` and its channel, and `walls` invited from the `helper` template, joined from a home of its
/// own and brought into `#shop` to listen there: that home.
async fn walls(rig: &Rig, label: &str) -> PathBuf {
    rig.run(&["project", "create", "Shop", "--without", "fleet"]).await.ok();
    rig.run(&["channel", "create", "shop", "--project", "shop"]).await.ok();
    let printed =
        rig.run(&["agent", "invite", "walls", "--project", "shop", "--template", "helper"]).await.ok();
    let home = scratch(label);
    handed(&home, &rig.url, &["agent", "join"], &invitation(&printed)).await.ok();
    rig.run(&["channel", "add", "shop", "walls"]).await.ok();
    home
}

/// `agent connect --wait <seconds>` run as walls from `home`, in a task of its own: what it came to.
fn waiting(home: &Path, url: &str, seconds: &str) -> tokio::task::JoinHandle<Output> {
    let mut command = command_in(home, url, &["--as", "walls", "agent", "connect", "--wait", seconds]);
    command.kill_on_drop(true);
    tokio::spawn(async move { command.output().await.unwrap() })
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn waiting_with_nothing_waiting_an_agent_is_printed_the_first_line_told_and_ends_well() {
    let rig = Rig::signed_in().await;
    let home = walls(&rig, "walls-wait-told").await;
    #[cfg(unix)]
    let _ended = crate::Ended(&home);
    let before = now(&rig);
    let waited = waiting(&home, &rig.url, "60");
    event_after(&rig, before, "agent.slot.connected", |event| event.data["slot"] == "walls").await;

    // A person says something in the channel naming nobody: it is walls's, as the one listening there.
    rig.run(&["post", "shop", "What", "kind", "of", "editor", "do", "I", "need?"]).await.ok();
    let ran = soon("the wait to end with what was told", waited).await.unwrap();
    assert_eq!(ran.status.code(), Some(0), "{}", text(&ran.stderr));
    let (out, err) = (text(&ran.stdout), text(&ran.stderr));
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(
        out.starts_with("inb_") && out.trim_end().ends_with("#shop  [Ada] What kind of editor do I need?"),
        "{out}"
    );
    assert!(err.contains("1 line came for you"), "{err}");
    // Still connected, within the grace it is given between one wait and the next.
    let listed = rig.run(&["agent", "list"]).await.ok();
    assert!(
        listed.lines().any(|line| line.starts_with("walls") && line.contains("joined, connected")),
        "{listed}"
    );

    // Asked again, what waited unread is printed at once, and it ends.
    let again = soon("the wait to end with what waited", waiting(&home, &rig.url, "60")).await.unwrap();
    assert_eq!(again.status.code(), Some(0), "{}", text(&again.stderr));
    assert!(text(&again.stdout).contains("What kind of editor do I need?"), "{}", text(&again.stdout));
    assert!(text(&again.stderr).contains("1 line came for you"), "{}", text(&again.stderr));
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn waiting_with_nothing_told_says_so_and_ends_well_when_the_time_runs_out() {
    let rig = Rig::signed_in().await;
    let home = walls(&rig, "walls-wait-none").await;
    #[cfg(unix)]
    let _ended = crate::Ended(&home);
    let ran = soon("a wait of a second to end", waiting(&home, &rig.url, "1")).await.unwrap();
    assert_eq!(ran.status.code(), Some(0), "{}", text(&ran.stderr));
    assert!(ran.stdout.is_empty(), "{}", text(&ran.stdout));
    let err = text(&ran.stderr);
    assert!(err.contains(&format!("nothing came for you at {} within 1 seconds", rig.url)), "{err}");

    // A wait that is no whole number of seconds is refused before anything is asked.
    for wait in ["soon", "0", "90s"] {
        let refused = soon("a wait refused", waiting(&home, &rig.url, wait)).await.unwrap();
        assert_ne!(refused.status.code(), Some(0));
        assert!(
            text(&refused.stderr).contains("`--wait` is how many seconds to wait"),
            "{}",
            text(&refused.stderr)
        );
    }
    let _ = std::fs::remove_dir_all(&home);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn how_long_an_external_agent_stays_connected_after_its_last_stream_is_set_by_whoever_may_change_agents()
 {
    let rig = Rig::signed_in().await;
    let home = walls(&rig, "walls-grace").await;
    let said = rig.run(&["agent", "grace", "walls"]).await.ok();
    assert!(
        said.contains("walls stays connected for 10s, the usual, after its last stream closes"),
        "{said}"
    );
    let set = rig.run(&["agent", "grace", "walls", "2m"]).await.ok();
    assert!(set.contains("walls stays connected for 2m after its last stream closes"), "{set}");
    assert!(rig.run(&["agent", "grace", "walls"]).await.ok().contains("for 2m after"));
    let none = rig.run(&["agent", "grace", "walls", "0s"]).await.ok();
    assert!(none.contains("walls is away as soon as its last stream closes"), "{none}");
    let usual = rig.run(&["agent", "grace", "walls", "usual"]).await.ok();
    assert!(usual.contains("for 10s, the usual"), "{usual}");

    // Not by the agent itself, and not of an agent the factory starts.
    let itself =
        crate::run_in(&home, &rig.url, &[], &["--as", "walls", "agent", "grace", "walls", "1m"]).await;
    assert_ne!(itself.code, 0, "{}", itself.out);
    rig.run(&["agent", "add", "checker", "--project", "shop"]).await.ok();
    let started = rig.run(&["agent", "grace", "checker", "1m"]).await;
    assert!(started.code != 0 && started.err.contains("is never connected"), "{}", started.err);
    let _ = std::fs::remove_dir_all(&home);
}
