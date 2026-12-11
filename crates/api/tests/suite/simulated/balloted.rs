//! A council of a channel asked once, its seats' answers ballots kept
//! private (`std/council` 7, `std/council-session` 5; card 1076, P2 of
//! `docs/design/councils.md`): two agents of the project, each a ballot
//! written as a row before it is asked; one answers with no word its
//! ballot counts and is asked once more in the same thread, then approves.
//! Stopped anywhere, no ballot is written or handed twice, no seat is asked
//! twice, the one asked again is asked again once, nothing is said twice,
//! and each ballot ends written what its seat came to.

use serde_json::{Value, json};

use kernel::Event;

use crate::observed::{alive, asked, node_whose_writer, rows, under_way};
use crate::simulation::{Came, Grain, Place, Play, Scenario, simulate};

const SEATS: [&str; 2] = ["shop-ann", "shop-bo"];
const ASKED: &str = "@review look at the branch shop-12";

/// What the first seat does: answers with no word its ballot counts, and approves once asked again.
const MISSES: &[&str] = &[
    "where",
    "did not end with",
    "(",
    "say",
    "Approve, on a second look.",
    "say",
    "DECISION: approve",
    ")",
    "say",
    "Looks fine to me.",
];

/// Each ballot as it ended: who sat, how it ended, its word and whether it was asked again.
async fn ballots(play: &Play) -> Value {
    let read = play.rig.read("/api/collections/shop/council-ballots/records").await;
    let mut said: Vec<String> = read["records"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            let data = &row["data"];
            format!("{} {} {} {}", data["title"], data["status"], data["word"], data["asked_again"])
        })
        .collect();
    said.sort();
    json!(said)
}

#[derive(Clone)]
pub(crate) struct Balloted;

/// A channel's id by its name, where it is there.
async fn channel(play: &Play, name: &str) -> Option<String> {
    let channels = play.rig.read("/api/channels").await;
    let found = channels["channels"].as_array().into_iter().flatten().find(|one| one["name"] == name);
    found.and_then(|one| one["id"].as_str()).map(str::to_string)
}

/// Every message of a channel's, and of each of its threads, as `<author>: <body>`, in the order of the words: a
/// thing said twice where it was meant once is a fault.
async fn all_said(play: &Play, id: &str) -> Value {
    let top = play.rig.read(&format!("/api/channels/{id}/messages")).await;
    let mut said = Vec::new();
    for one in top["messages"].as_array().cloned().unwrap_or_default() {
        // A person by what they are, since each play's factory gives its owner an id of its own.
        let line = |one: &Value| {
            let author = one["author"].as_str().unwrap_or("");
            let author = if author.starts_with("user:") { "a person" } else { author };
            format!("{author}: {}", one["body"].as_str().unwrap_or(""))
        };
        said.push(line(&one));
        let root = one["id"].as_str().unwrap_or_default();
        let under = play.rig.read(&format!("/api/channels/{id}/messages?thread={root}")).await;
        for reply in under["messages"].as_array().cloned().unwrap_or_default() {
            if reply["id"] != one["id"] {
                said.push(format!("  {}", line(&reply)));
            }
        }
    }
    said.sort();
    json!(said)
}

impl Scenario for Balloted {
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        let (rig, at) = node_whose_writer("api-simulated", MISSES).await;
        rig.send("/api/projects", json!({ "name": "Shop" })).await;
        rig.post("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
        for (name, adapter) in SEATS.iter().zip(["writer", "critic"]) {
            let agent = json!({ "name": name, "adapter": adapter, "project": "shop", "channel": "shop" });
            rig.send("/api/agents", agent).await;
        }
        let seats: Vec<String> = SEATS.iter().map(|name| format!("agent:{name}")).collect();
        let params = json!({ "channel": "shop", "name": "review", "seats": seats });
        let applied = json!({ "blueprint": "std/council", "key": "council-shop-review", "params": params, "wait": true });
        let (_, answer) = rig.post("/api/apply", applied).await;
        assert!(answer["instance"].is_string(), "{answer}");
        Play::on(rig, &at).await
    }

    /// Ada asks the council, unless what she said is there already.
    async fn act(&self, _: usize, play: &mut Play) {
        let shop = channel(play, "shop").await.expect("#shop");
        let read = play.rig.read(&format!("/api/channels/{shop}/messages")).await;
        let there = read["messages"].as_array().into_iter().flatten().any(|one| one["body"] == ASKED);
        if !there {
            play.rig.send(&format!("/api/channels/{shop}/messages"), json!({ "body": ASKED })).await;
        }
    }

    fn heard(&self, _: usize, _: &Play, event: &Event) -> bool {
        event.topic == "instance.finished"
            && event.data["key"].as_str().is_some_and(|key| key.starts_with("council-review-"))
    }

    async fn came_to(&self, play: &Play) -> Came {
        let shop = channel(play, "shop").await.unwrap_or_default();
        let room = channel(play, "shop-review-room").await.unwrap_or_default();
        let mut came = Came::default()
            .with("what #shop holds", all_said(play, &shop).await)
            .with("what the room holds", all_said(play, &room).await)
            .with("the sessions' rows", rows(&play.rig, "shop", "council-sessions").await)
            .with("the ballots", ballots(play).await)
            .with("alive", alive(&play.rig, None).await)
            .with("runs under way", under_way(&play.rig).await);
        came.asked = asked(&play.rig, &SEATS).await;
        came
    }
}

/// Every step of the session that writes, hands, asks or says something, and each seat's turn as it is queued.
fn of_the_session(place: &Place) -> bool {
    let handing = [
        "opened",
        "row",
        "ballot-row-1",
        "ballot-row-2",
        "ballot-1",
        "ballot-2",
        "seat-1",
        "seat-2",
        "seat-1-again-asks",
        "seat-1-again",
        "ballot-answered-1",
        "ballot-answered-2",
        "row-ended",
        "said",
        "told",
    ];
    (place.within("std/council-session")
        && place.topic == "step.started"
        && handing.contains(&place.step.as_str()))
        || (place.topic == "agent.turn.queued" && SEATS.contains(&place.who.as_str()))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_council_that_keeps_ballots_writes_and_hands_each_once_and_asks_a_miss_again_once_wherever_it_is_stopped()
 {
    let grain = Grain::asked_or(Grain::Where(of_the_session));
    simulate("a council asked once, its ballots kept, one asked again", Balloted, grain).await.holds();
}
