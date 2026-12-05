//! A service hosted behind a slot and rolled out to a second version, as
//! the simulation plays it: what answers at the slot's address is the
//! play's own, and the program the slot hosts does nothing.

use serde_json::{Value, json};

use kernel::Event;

use crate::observed::{alive, node_with_stand_ins, under_way};
use crate::simulation::{Came, Play, Scenario};

/// Something that answers every connection to its port with its name: the port.
async fn version(name: &'static str) -> u64 {
    use tokio::io::AsyncWriteExt;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let _ = stream.write_all(name.as_bytes()).await;
        }
    });
    u64::from(port)
}

/// Who answers at a port just now; nobody, where nothing does in a moment.
async fn answers(port: u64) -> String {
    use tokio::io::AsyncReadExt;
    let asking = async {
        let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port as u16)).await.ok()?;
        let mut answer = String::new();
        stream.read_to_string(&mut answer).await.ok()?;
        Some(answer)
    };
    match tokio::time::timeout(std::time::Duration::from_millis(300), asking).await {
        Ok(Some(answer)) if !answer.is_empty() => answer,
        _ => "nobody".to_string(),
    }
}

/// What a slot called `web` is told, for a version that answers at `at`.
/// The program it hosts does nothing; what answers is the play's own.
fn slot(at: u64) -> Value {
    json!({
        "name": "web",
        "service": { "cmd": [crate::STANDIN, "idle"], "port": at, "restart": "never" },
        "weights": [50, 100],
        "observe": "50ms",
    })
}

/// A service is hosted behind a slot, and a second version of it is
/// rolled out: given half the connections, then all, and promoted.
#[derive(Clone)]
pub(crate) struct RolledOut;

impl Scenario for RolledOut {
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-simulated").await;
        let (one, two) = (version("one").await, version("two").await);
        let first = json!({ "blueprint": "std/slot", "params": slot(one), "wait": true });
        let applied = rig.send("/api/apply", first).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("slot", applied["instance"].as_str().unwrap().to_string());
        play.notes.insert("at", applied["finished"]["outputs"]["port"].to_string());
        play.notes.insert("two", two.to_string());
        play
    }

    async fn act(&self, _: usize, play: &mut Play) {
        // As somebody does who is not sure their asking took: only if the
        // second version is not all there is already.
        if answers(play.note("at").parse().unwrap()).await != "two" {
            let two: u64 = play.note("two").parse().unwrap();
            play.rig
                .send("/api/apply", json!({ "blueprint": "std/slot", "params": slot(two), "wait": false }))
                .await;
        }
    }

    fn heard(&self, _: usize, _: &Play, event: &Event) -> bool {
        event.topic == "slot.promoted"
    }

    async fn came_to(&self, play: &Play) -> Came {
        let at: u64 = play.note("at").parse().unwrap();
        // Asked several times, since a slot may be sharing its connections
        // out; once, where nobody answers at all.
        let mut who = std::collections::BTreeSet::from([answers(at).await]);
        if !who.contains("nobody") {
            for _ in 0..7 {
                who.insert(answers(at).await);
            }
        }
        let fleet = play.rig.read("/api/fleet").await;
        Came::default()
            .with("who answers at the slot's address", json!(who))
            .with("how many services there are", json!(fleet["services"].as_array().map_or(0, Vec::len)))
            .with("alive", alive(&play.rig, None).await)
            .with("runs under way", under_way(&play.rig).await)
    }

    async fn strike(&self, play: &mut Play) {
        // A daemon leaves what it hosts running: the slot is stopped, and
        // what it hosted with it.
        let stop = format!("/api/processes/{}/stop", play.note("slot"));
        let _ = play.rig.post(&stop, json!({})).await;
    }
}
