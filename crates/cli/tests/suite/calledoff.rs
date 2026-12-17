//! One turn called off from the terminal, its agent kept (card 715):
//! `agent turn stop <turn>`, with the real program as the daemon and a
//! stand-in as its agent's, which waits at a hold until it is let go.
//!
//! Unix's alone, as `drained.rs` is: the daemon is a process of its own.
#![cfg(unix)]

use crate::daemon::Daemon;
use crate::soon;
use crate::standin::{Hold, argv};

/// The turns of `agent`, the newest first: each one's id, status and error.
async fn turns(daemon: &Daemon, agent: &str) -> Vec<(String, String, String)> {
    let found = daemon.run(&["--json", "agent", "turns", agent]).await.ok();
    let found: serde_json::Value = serde_json::from_str(&found).unwrap();
    let text = |turn: &serde_json::Value, key: &str| turn[key].as_str().unwrap_or_default().to_string();
    found["turns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|turn| (text(turn, "id"), text(turn, "status"), text(turn, "error")))
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_turn_in_hand_is_called_off_from_the_terminal_and_its_agent_takes_what_waits() {
    let hold = Hold::new().await;
    let waits = argv(&["swallow", "held", &hold.address(), "builder", "say", "done"]);
    let told = ["--walls", "off", "--command", &format!("writer={}", waits.join(" "))];
    let daemon = Daemon::start_told("serve", None, None, &told).await;
    daemon
        .run(&["register", "--email", "ada@example.com", "--name", "Ada", "--password", "correct horse"])
        .await
        .ok();
    daemon.run(&["project", "create", "--bare", "Shop"]).await.ok();
    daemon.run(&["channel", "create", "shop", "--project", "shop"]).await.ok();
    let add = [
        "agent",
        "add",
        "builder",
        "--adapter",
        "writer",
        "--project",
        "shop",
        "--channel",
        "shop",
        "--no-wall",
    ];
    daemon.run(&add).await.ok();

    daemon.run(&["post", "shop", "@builder add a cart"]).await.ok();
    let held = hold.came().await;
    daemon.run(&["post", "shop", "@builder and a till"]).await.ok();
    let (first, second) = soon("both turns to be listed", async {
        loop {
            let listed = turns(&daemon, "builder").await;
            if listed.len() == 2 {
                return (listed[1].0.clone(), listed[0].0.clone());
            }
            tokio::task::yield_now().await;
        }
    })
    .await;

    let said = daemon.run(&["agent", "turn", "stop", &first]).await.ok();
    assert!(said.contains(&format!("{first} was called off")) && said.contains("builder goes on"), "{said}");
    // The next is begun, as after any turn, and let through it answers. The first's program is let go only once
    // its turn has ended: let go sooner, it could answer in the moment it was being stopped.
    let next = hold.came().await;
    drop(held);
    next.go().await;
    soon("the turn that waited to be done", async {
        loop {
            let listed = turns(&daemon, "builder").await;
            if listed.iter().any(|(id, status, _)| *id == second && status == "done") {
                return;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
    let listed = turns(&daemon, "builder").await;
    let ended = listed.iter().find(|(id, ..)| *id == first).unwrap();
    assert_eq!((ended.1.as_str(), ended.2.as_str()), ("failed", "Ada called it off"), "{listed:?}");

    // One that has ended is refused, saying so.
    let refused = daemon.run(&["agent", "turn", "stop", &first]).await;
    assert!(refused.code != 0 && refused.err.contains("has ended already"), "{}", refused.err);
    let listed = daemon.run(&["agent", "list"]).await.ok();
    assert!(listed.contains("active"), "{listed}");
}
