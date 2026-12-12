//! Limits a person changes while the daemon runs (card 720), each with
//! what ships as its default: how many turns agents that answer each
//! other start in a channel in an hour, and how many of its messages an
//! agent is shown, by the channel and by the factory's usual; how much of
//! a card an agent asked on it is shown, by the board's `std/cards`
//! applied again with it changed; and how often what a blueprint does as
//! a step fails sends the step back. Each is changed through the API, and
//! taken up from then on, with nothing started again.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::given;

/// A node whose agents' programs are stand-ins, each doing what it is
/// named with.
async fn rig(label: &str, programs: &[(&str, &[&str])]) -> Rig {
    let programs: Vec<(String, Vec<String>)> =
        programs.iter().map(|(name, does)| (name.to_string(), crate::standin::argv(does))).collect();
    let rig = Rig::with(label, move |config, _| config.adapters.extend(programs)).await;
    Rig::owned(rig).await
}

/// A channel with the agents in it, each on the program of its name.
async fn channel(rig: &Rig, name: &str, agents: &[&str]) {
    rig.send("/api/channels", json!({ "name": name })).await;
    for agent in agents {
        rig.send("/api/agents", json!({ "name": agent, "adapter": agent, "channel": name })).await;
    }
}

async fn put(rig: &Rig, path: &str, body: Value) -> Value {
    let (status, answer) = rig.call(Method::PUT, path, Some(&rig.token), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

async fn say(rig: &Rig, channel: &str, body: &str) {
    rig.send(&format!("/api/channels/{channel}/messages"), json!({ "body": body })).await;
}

/// How many turns have been asked for, of every agent.
async fn turns(rig: &Rig) -> usize {
    let query = journal::EventQuery { topics: "agent.turn.queued".into(), limit: 1000, ..Default::default() };
    rig.said(query).await.len()
}

/// Waits for the `nth` time a channel's agents were said to wait for a person.
async fn held_back(rig: &Rig, nth: usize) {
    let waits = |event: &kernel::Event| {
        event.data["body"].as_str().is_some_and(|body| body.contains("answering each other a great deal"))
    };
    loop {
        let mark = rig.mark();
        let query =
            journal::EventQuery { topics: "channel.message".into(), limit: 1000, ..Default::default() };
        if rig.said(query).await.iter().filter(|event| waits(event)).count() >= nth {
            return;
        }
        rig.event("channel.message", move |event| event.seq > mark).await;
    }
}

#[tokio::test]
async fn agents_answering_each_other_wait_for_a_person_after_as_many_turns_as_the_factorys_usual_or_their_channel_says()
 {
    let rig = rig(
        "api-limited-turns",
        &[("ann", &["swallow", "say", "@bo your turn"]), ("bo", &["swallow", "say", "@ann your turn"])],
    )
    .await;
    channel(&rig, "talk", &["ann", "bo"]).await;
    let usual = put(&rig, "/api/channel-limits", json!({ "turns_an_hour": 2 })).await;
    assert_eq!(usual, json!({ "turns_an_hour": 2 }));

    // The person's turn, and two that the agents' messages started.
    say(&rig, "talk", "@ann begin").await;
    held_back(&rig, 1).await;
    assert_eq!(turns(&rig).await, 3);

    // The channel says its own, over the usual: a person lets them go on.
    let held = put(&rig, "/api/channels/talk/limits", json!({ "turns_an_hour": 4 })).await;
    assert_eq!(
        (&held["own"]["turns_an_hour"], &held["usual"]["turns_an_hour"], &held["turns_an_hour"]),
        (&json!(4), &json!(2), &json!(4)),
        "{held}"
    );
    say(&rig, "talk", "@ann again").await;
    held_back(&rig, 2).await;
    assert_eq!(turns(&rig).await, 3 + 5);

    // Said as nothing, the usual holds again; out of its range, refused.
    let held = put(&rig, "/api/channels/talk/limits", json!({ "turns_an_hour": null })).await;
    assert_eq!(held["turns_an_hour"], 2, "{held}");
    let (status, refused) = rig
        .call(Method::PUT, "/api/channels/talk/limits", Some(&rig.token), Some(json!({ "shown": 0 })))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("`shown` is a whole number from 1 to 500"), "{refused}");
}

#[tokio::test]
async fn an_agent_asked_in_a_channel_is_shown_as_many_earlier_messages_as_the_channel_or_the_usual_says() {
    let rig = rig("api-limited-shown", &[("ann", &["swallow", "say", "Noted."]), ("bo", &["swallow"])]).await;
    channel(&rig, "notes", &["ann", "bo"]).await;
    for nth in 1..=5 {
        say(&rig, "notes", &format!("line-{nth}")).await;
    }
    put(&rig, "/api/channels/notes/limits", json!({ "shown": 2 })).await;
    say(&rig, "notes", "@ann what now?").await;
    rig.event("agent.turn.finished", |event| event.data["slot"] == "ann").await;
    let first = &given(&rig, "ann").await[0];
    assert!(first.contains("line-5") && first.contains("line-4") && !first.contains("line-3"), "{first}");

    // The channel's own said as nothing, the factory's usual holds.
    put(&rig, "/api/channels/notes/limits", json!({ "shown": null })).await;
    put(&rig, "/api/channel-limits", json!({ "shown": 5 })).await;
    let mark = rig.mark();
    say(&rig, "notes", "@ann and now?").await;
    rig.event("agent.turn.finished", move |event| event.seq > mark && event.data["slot"] == "ann").await;
    let second = &given(&rig, "ann").await[1];
    assert!(second.contains("line-3") && !second.contains("line-2"), "{second}");
}

#[tokio::test]
async fn an_agent_asked_on_a_card_is_shown_as_many_of_its_comments_as_the_boards_cards_say_once_applied_again()
 {
    // Says back what it was handed.
    let rig = rig("api-limited-comments", &[("echo", &["cat"])]).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let board =
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    assert_eq!(board["finished"]["status"], "ok", "{board}");
    rig.send("/api/agents", json!({ "name": "assistant", "adapter": "echo" , "template": "helper" })).await;
    let made = rig.send("/api/board/shop/items", json!({ "title": "Sell mugs" })).await;
    let id = made["id"].as_str().unwrap().to_string();
    for nth in 1..=5 {
        rig.send(&format!("/api/records/{id}/comments"), json!({ "body": format!("remark-{nth}") })).await;
    }

    // The board's own std/cards, applied again with one setting changed.
    let instances = rig.read("/api/processes?limit=500").await;
    let cards = instances["instances"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["blueprint"].as_str().is_some_and(|named| named.starts_with("std/cards@")))
        .cloned()
        .unwrap_or_else(|| panic!("{instances}"));
    let path = format!("/api/processes/{}/apply", cards["id"].as_str().unwrap());
    let applied = rig.send(&path, json!({ "params": { "comments": 2 }, "wait": true })).await;
    assert_eq!(applied["instance"], cards["id"], "{applied}");
    let now = rig.read(&format!("/api/processes/{}", cards["id"].as_str().unwrap())).await;
    let params = &now["instance"]["params"];
    assert_eq!((&params["comments"], &params["project"]), (&json!(2), &json!("shop")), "{now}");

    rig.send(&format!("/api/records/{id}/comments"), json!({ "body": "@assistant what is left?" })).await;
    rig.event("agent.turn.finished", |event| event.data["slot"] == "assistant").await;
    let shown = &given(&rig, "assistant").await[0];
    assert!(
        shown.contains("remark-5") && shown.contains("remark-4") && !shown.contains("remark-3"),
        "{shown}"
    );
}

/// A blueprint whose one step fails, and is sent back for another go by
/// what is done as it fails as many times as it is told.
const FAILS: &str = r#"
var meta = {
  name: "tries-again",
  takes: [{ name: "recoveries", kind: "number", default: -1 }],
  does: ["fs.read"],
  holds: ["projects"],
  ends: ["on"]
};
function next(view) {
  var tried = (view.done || []).filter(function (one) { return one.key === "read"; })[0];
  if (tried && tried.status !== "in hand") return { end: "on" };
  var read = { key: "read", do: "fs.read", with: { path: "nothing-here.txt" }, on_fail: [{ do: "retry" }] };
  if (view.about.recoveries >= 0) read.recoveries = view.about.recoveries;
  return { do: [read] };
}
"#;

#[tokio::test]
async fn a_step_sent_back_by_what_is_done_as_it_fails_goes_again_as_often_as_its_decision_says() {
    let rig = rig("api-limited-recoveries", &[]).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let loaded = rig.send("/api/blueprints", json!({ "source": FAILS, "file": "tries-again.js" })).await;
    let named = format!("tries-again@{}", loaded["version"].as_str().unwrap());
    let mut tried = Vec::new();
    for (key, recoveries) in [("usual", -1), ("four", 4), ("none", 0)] {
        let mark = rig.mark();
        let apply = json!({
            "blueprint": named, "project": "shop", "key": key, "params": { "recoveries": recoveries }, "wait": true,
        });
        rig.send("/api/apply", apply).await;
        let query = journal::EventQuery {
            topics: "step.retrying".into(),
            after: mark,
            limit: 100,
            ..Default::default()
        };
        let again = rig.said(query).await.iter().filter(|event| event.data["by"] == "hook").count();
        tried.push(again);
    }
    assert_eq!(tried, [2, 4, 0]);
}
