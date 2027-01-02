//! An agent's own reactions on what it was asked (card 1177, decision
//! 0026): every agent the factory starts activates `std/agent-reactions`
//! unless its slot says otherwise, which puts the agent's ⏳ on a message or
//! a card's comment while its turn for it is at work, and takes the ⏳ off
//! however the turn ends: answered, called off, or begun again by a daemon
//! started again and then answered. Since version 3 it puts nothing as the
//! turn is taken unless it is told an emoji for that (card 1312), by the
//! agent's instance or the factory's variables. Each reaction is the
//! agent's own, by its name. The stand-ins wait at a hold before they
//! answer, so that the test sees the turn at work.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::{Rig, soon};

const WORKING: &str = "⏳";
const TAKEN: &str = "👍";

/// A node with a project, its channel and its board, and an agent of it,
/// `maker`, added with `params` and whose program waits at a hold before
/// it answers, with the hold.
async fn rig(label: &str, params: Value) -> (Rig, PathBuf) {
    let mut gate = None;
    let rig = Rig::with(label, |config, dir| {
        let pipe = dir.join("gate");
        crate::hold(&pipe);
        let does = ["swallow", "held", &pipe.to_string_lossy(), "waiter", "say", "Here it is."];
        config.adapters.push(("waiter".into(), crate::standin::argv(&does)));
        gate = Some(pipe);
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let asked = json!({
        "name": "maker", "adapter": "waiter", "project": "shop", "channel": "shop",
        "params": params,
    });
    let (status, made) = rig.call(Method::POST, "/api/agents", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    (rig, gate.unwrap())
}

/// `maker` asked `words` in the shop's channel: the message, and the turn it was given.
async fn ask(rig: &Rig, words: &str) -> (String, String) {
    let body = json!({ "body": format!("@maker {words}") });
    let said = rig.send("/api/channels/shop/messages", body).await;
    let message = said["id"].as_str().unwrap_or_else(|| panic!("{said}")).to_string();
    let turn = rig.event("agent.turn.queued", |event| event.data["reply_to"] == message.as_str()).await;
    (message, turn.data["turn"].as_str().unwrap().to_string())
}

/// Waits for `emoji` to be put on (`added`) or taken off (`removed`) what `topic` says it is of (`id`).
async fn reacted(rig: &Rig, topic: &str, id: (&str, &str), emoji: &str, did: &str) -> Value {
    let (field, id) = id;
    let wanted = |event: &kernel::Event| {
        event.data[field] == id && event.data["emoji"] == emoji && event.data["did"] == did
    };
    let event = soon(&format!("{emoji} {did} on {id}"), rig.event(topic, wanted)).await;
    event.data.clone()
}

/// Each emoji on `reactions` with who put it there by name: `👍 maker`.
fn counted(reactions: &Value) -> Vec<String> {
    let all = reactions.as_array().into_iter().flatten();
    all.map(|one| {
        let by: Vec<&str> =
            one["by"].as_array().unwrap().iter().map(|who| who["name"].as_str().unwrap()).collect();
        format!("{} {}", one["emoji"].as_str().unwrap(), by.join(", "))
    })
    .collect()
}

async fn on_message(rig: &Rig, message: &str) -> Vec<String> {
    let listed = rig.read(&format!("/api/messages/{message}/reactions")).await;
    counted(&listed["reactions"])
}

/// The factory's variables made `vars`, as its owner sets them (`std/profile`).
async fn factory_says(rig: &Rig, vars: Value) {
    assert_eq!(crate::variables::set(rig, vars).await["status"], "ok");
}

async fn bodies(rig: &Rig) -> Vec<String> {
    let messages = rig.read("/api/channels/shop/messages").await;
    let all = messages["messages"].as_array().unwrap().iter();
    all.filter_map(|message| message["body"].as_str().map(str::to_string)).collect()
}

#[tokio::test]
async fn an_agent_at_work_on_a_message_shows_only_its_hourglass_there_until_it_has_answered_and_nothing_after()
 {
    let (rig, gate) = rig("api-agentreacted-message", json!({})).await;
    let (message, turn) = ask(&rig, "price the mugs").await;
    let put = reacted(&rig, "channel.reaction", ("id", &message), WORKING, "added").await;
    // The agent's own, credited to it.
    assert_eq!((&put["by"], &put["by_name"]), (&json!("agent:maker"), &json!("maker")), "{put}");
    // Taken, it puts no 👍 (card 1312): its turn was queued before it began, so one would be there by now.
    assert_eq!(on_message(&rig, &message).await, [format!("{WORKING} maker")]);
    // What it marked as at work, listed by its name: this message.
    let marked = rig.read(&format!("/api/reactions?emoji={WORKING}&by=maker")).await;
    assert_eq!(marked["messages"][0]["message"], message.as_str(), "{marked}");
    // No line says it is on it: the reaction does.
    assert!(!bodies(&rig).await.iter().any(|body| body.contains("is on it")));

    crate::pass(&gate, 1);
    assert_eq!(rig.node().app.agents.wait(&turn).await.unwrap().status, "done");
    reacted(&rig, "channel.reaction", ("id", &message), WORKING, "removed").await;
    assert_eq!(on_message(&rig, &message).await, [] as [String; 0]);
    let marked = rig.read(&format!("/api/reactions?emoji={WORKING}&by=maker")).await;
    assert_eq!(marked["messages"], json!([]), "{marked}");
    assert!(bodies(&rig).await.contains(&"Here it is.".to_string()));
}

#[tokio::test]
async fn an_agent_at_work_on_a_cards_comment_shows_its_hourglass_on_that_comment_until_it_has_answered() {
    // It may read the board, as it must to be asked on a card.
    let (rig, gate) = rig("api-agentreacted-card", json!({ "holds": ["board:read", "records:read"] })).await;
    let made = rig.send("/api/board/shop/items", json!({ "title": "Sell mugs" })).await;
    let card = made["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": "@maker what is left?" })).await;
    let put = reacted(&rig, "comment.reacted", ("record", &card), WORKING, "added").await;
    assert_eq!(put["by"], "agent:maker", "{put}");
    let comment = put["comment"].as_u64().unwrap();
    let turn = rig.event("agent.turn.started", |event| event.data["slot"] == "maker").await;
    let turn = turn.data["turn"].as_str().unwrap().to_string();
    let line = |history: &Value| {
        let mut all = history["history"].as_array().unwrap().iter();
        all.find(|line| line["seq"].as_u64() == Some(comment)).cloned().unwrap_or(Value::Null)
    };
    let marked = rig.read(&format!("/api/reactions?emoji={WORKING}&by=agent:maker")).await;
    assert_eq!(
        marked["comments"],
        json!([{ "record": card, "comment": comment, "project": "shop" }]),
        "{marked}"
    );

    crate::pass(&gate, 1);
    assert_eq!(rig.node().app.agents.wait(&turn).await.unwrap().status, "done");
    reacted(&rig, "comment.reacted", ("record", &card), WORKING, "removed").await;
    let history = rig.read(&format!("/api/records/{card}/history")).await;
    assert_eq!(counted(&line(&history)["data"]["reactions"]), [] as [String; 0], "{history}");
}

#[tokio::test]
async fn a_turn_called_off_or_begun_again_after_a_stop_has_its_hourglass_taken_off_once_it_ends() {
    let (mut rig, gate) = rig("api-agentreacted-stopped", json!({})).await;
    // Called off as it works: the ⏳ goes, and why it did not answer is said as ever.
    let (first, turn) = ask(&rig, "one").await;
    reacted(&rig, "channel.reaction", ("id", &first), WORKING, "added").await;
    let (status, answered) =
        rig.call(Method::POST, &format!("/api/turns/{turn}/stop"), Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{answered}");
    reacted(&rig, "channel.reaction", ("id", &first), WORKING, "removed").await;
    assert!(bodies(&rig).await.contains(&"maker could not answer: Ada called it off".to_string()));

    // At work as the daemon stops: begun again as it starts, with its ⏳ there all along, and taken off once it ends.
    let (second, turn) = ask(&rig, "two").await;
    reacted(&rig, "channel.reaction", ("id", &second), WORKING, "added").await;
    rig.restart().await;
    rig.event("agent.turn.started", |event| event.data["turn"] == turn.as_str() && event.data["again"] == 1)
        .await;
    assert!(on_message(&rig, &second).await.contains(&format!("{WORKING} maker")));
    crate::pass(&gate, 1);
    assert_eq!(soon("the turn to end", rig.node().app.agents.wait(&turn)).await.unwrap().status, "done");
    reacted(&rig, "channel.reaction", ("id", &second), WORKING, "removed").await;
    assert_eq!(on_message(&rig, &second).await, [] as [String; 0]);
}

#[tokio::test]
async fn an_agent_whose_slot_activates_nothing_puts_no_reaction_on_what_it_is_asked() {
    let (rig, gate) = rig("api-agentreacted-none", json!({ "activates": ["none"] })).await;
    let (message, turn) = ask(&rig, "price the mugs").await;
    rig.event("agent.turn.started", |event| event.data["turn"] == turn.as_str()).await;
    crate::pass(&gate, 1);
    assert_eq!(rig.node().app.agents.wait(&turn).await.unwrap().status, "done");
    let processes = rig.read("/api/processes").await;
    let listed = processes.to_string();
    assert!(!listed.contains("std/agent-reactions"), "{listed}");
    assert_eq!(on_message(&rig, &message).await, [] as [String; 0]);
}

const KEY: &str = "activates:maker:std/agent-reactions";

/// The live instance of what `maker`'s slot activates, by its id, where there is one.
async fn activated(rig: &Rig) -> Option<String> {
    let processes = rig.read("/api/processes?limit=200").await;
    let all = processes["instances"].as_array().unwrap().iter();
    let mut found = all.filter(|one| one["key"] == KEY && one["status"] == "active");
    found.next().map(|one| one["id"].as_str().unwrap().to_string())
}

#[tokio::test]
async fn an_agent_without_what_its_slot_activates_is_given_it_as_the_daemon_starts_and_reacts_from_then() {
    let (mut rig, gate) = rig("api-agentreacted-owed", json!({})).await;
    // As an agent from before agents activated anything: nothing under it.
    let started = rig.event("instance.started", |event| event.data["key"] == KEY).await;
    let of = started.source.instance.clone();
    rig.event("instance.active", move |event| event.source.instance == of).await;
    let id = activated(&rig).await.expect("what maker activates");
    let (status, stopped) =
        rig.call(Method::POST, &format!("/api/processes/{id}/stop"), Some(&rig.token), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{stopped}");
    assert_eq!(activated(&rig).await, None);
    let mark = rig.mark();
    rig.restart().await;
    let started = rig.event("instance.started", |event| event.seq > mark && event.data["key"] == KEY).await;
    let of = started.source.instance.clone();
    rig.event("instance.active", move |event| event.seq > mark && event.source.instance == of).await;
    assert!(activated(&rig).await.is_some_and(|again| again != id), "given it again as it started");
    let (message, turn) = ask(&rig, "price the mugs").await;
    reacted(&rig, "channel.reaction", ("id", &message), WORKING, "added").await;
    crate::pass(&gate, 1);
    assert_eq!(rig.node().app.agents.wait(&turn).await.unwrap().status, "done");
    reacted(&rig, "channel.reaction", ("id", &message), WORKING, "removed").await;
}

#[tokio::test]
async fn an_agent_whose_applier_was_recorded_without_its_project_is_given_what_it_activates_as_the_daemon_starts()
 {
    let (mut rig, _) = rig("api-agentreacted-recorded", json!({})).await;
    let started = rig.event("instance.started", |event| event.data["key"] == KEY).await;
    let of = started.source.instance.clone();
    rig.event("instance.active", move |event| event.source.instance == of).await;
    let id = activated(&rig).await.expect("what maker activates");
    rig.send(&format!("/api/processes/{id}/stop"), json!({})).await;
    let (files, mark) = (crate::processopened::journals(&rig), rig.mark());
    rig.stop().await;
    let planted = crate::processopened::recorded_without_the_shop(&files);
    assert!(planted.iter().any(|(name, _)| name == "std/agent"), "{planted:?}");
    rig.start().await;
    // By what its applier opens now, and not by what was recorded of them.
    let started = rig.event("instance.started", |event| event.seq > mark && event.data["key"] == KEY).await;
    let of = started.source.instance.clone();
    rig.event("instance.active", move |event| event.seq > mark && event.source.instance == of).await;
    assert!(activated(&rig).await.is_some_and(|again| again != id), "given it again as it started");
}

/// `second`, another of `maker`'s role (`worker`) in the shop, whose program waits at the same hold.
async fn second(rig: &Rig, activates: Value) {
    let asked = json!({
        "name": "second", "adapter": "waiter", "project": "shop", "channel": "shop",
        "params": { "role": "worker", "activates": activates },
    });
    let (status, made) = rig.call(Method::POST, "/api/agents", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
}

/// Waits for `emoji` on `message` to have been put on or taken off (`did`) by `who`.
async fn reacted_by(rig: &Rig, message: &str, emoji: &str, (did, who): (&str, &str)) {
    let wanted = |event: &kernel::Event| {
        event.data["id"] == message
            && event.data["emoji"] == emoji
            && event.data["did"] == did
            && event.data["by_name"] == who
    };
    soon(&format!("{emoji} {did} by {who} on {message}"), rig.event("channel.reaction", wanted)).await;
}

/// `maker` at work on one message, with a second waiting behind it that it
/// took: stopped, it hands the second on to `second` (card 1204).
async fn handed(rig: &Rig) -> (String, String, String) {
    let (first, at_work) = ask(rig, "one").await;
    reacted(rig, "channel.reaction", ("id", &first), WORKING, "added").await;
    let (waiting, turn) = ask(rig, "two").await;
    reacted_by(rig, &waiting, TAKEN, ("added", "maker")).await;
    assert_eq!(on_message(rig, &waiting).await, [format!("{TAKEN} maker")]);
    let (status, stopped) = rig.call(Method::DELETE, "/api/agents/maker", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{stopped}");
    assert_eq!(stopped["handed"][0]["to"], "second", "{stopped}");
    (waiting, turn, at_work)
}

#[tokio::test]
async fn a_turn_handed_to_another_of_its_role_as_its_agent_is_stopped_carries_the_thumb_of_whoever_takes_it()
{
    let (rig, gate) = rig("api-agentreacted-handed", json!({ "role": "worker", "on_stop": "hand_on" })).await;
    // Told by the factory to put 👍 on what an agent takes, as every version before 3 did.
    factory_says(&rig, json!({ "reactions_taken": TAKEN })).await;
    second(&rig, json!([])).await;
    let (waiting, turn, _) = handed(&rig).await;
    // The first's 👍 is taken off and the one's that takes it is put on, each its own.
    reacted_by(&rig, &waiting, TAKEN, ("removed", "maker")).await;
    reacted_by(&rig, &waiting, TAKEN, ("added", "second")).await;
    // Only the one that takes it has a 👍 there; its ⏳ may be there too, as its turn may have begun.
    let now = on_message(&rig, &waiting).await;
    assert!(
        now.contains(&format!("{TAKEN} second")) && !now.iter().any(|one| one.contains("maker")),
        "{now:?}"
    );
    crate::pass(&gate, 1);
    let ended = soon("the handed turn to end", rig.node().app.agents.wait(&turn)).await.unwrap();
    assert_eq!((ended.slot.as_str(), ended.status.as_str()), ("second", "done"), "{ended:?}");
    reacted_by(&rig, &waiting, WORKING, ("removed", "second")).await;
    assert_eq!(on_message(&rig, &waiting).await, [format!("{TAKEN} second")]);
}

#[tokio::test]
async fn an_agent_on_the_first_version_of_its_reactions_moves_a_handed_turns_thumb_as_the_one_that_ships_does()
 {
    // As an agent from before: what it activates runs as version 1, answered by what ships now.
    let (rig, gate) =
        rig("api-agentreacted-handed-was", json!({ "role": "worker", "on_stop": "hand_on" })).await;
    factory_says(&rig, json!({ "reactions_taken": TAKEN })).await;
    second(&rig, json!(["std/agent-reactions@1"])).await;
    let filter = runner::ProcessFilter { live_only: true, limit: 500, ..runner::ProcessFilter::default() };
    let live = rig.node().app.engine.processes(filter).await.unwrap();
    let was = live.iter().find(|one| one.key == "activates:second:std/agent-reactions@1");
    assert_eq!(was.map(|one| one.source.as_str()), Some("behaviour:std/agent-reactions@1"), "{live:?}");
    let (waiting, turn, _) = handed(&rig).await;
    reacted_by(&rig, &waiting, TAKEN, ("removed", "maker")).await;
    reacted_by(&rig, &waiting, TAKEN, ("added", "second")).await;
    crate::pass(&gate, 1);
    assert_eq!(
        soon("the handed turn to end", rig.node().app.agents.wait(&turn)).await.unwrap().status,
        "done"
    );
}

#[tokio::test]
async fn an_agents_emoji_is_taken_off_for_another_only_where_a_turn_was_handed_from_it() {
    let (rig, gate) = rig("api-agentreacted-not-handed", json!({ "role": "worker" })).await;
    factory_says(&rig, json!({ "reactions_taken": TAKEN })).await;
    second(&rig, json!(["none"])).await;
    let (message, turn) = ask(&rig, "one").await;
    reacted_by(&rig, &message, TAKEN, ("added", "maker")).await;
    // A blueprint of the owner's asks to take maker's 👍 off as though the turn had been handed from it to second.
    let source = r#"
var meta = { name: "unmark", takes: [{ name: "turn", kind: "text" }, { name: "from", kind: "text" }], does: ["agent.react"], ends: ["done"] };
function next(view) {
  var done = (view.done || [])[0];
  if (!done || done.status === "in hand") {
    return { do: [{ key: "off", do: "agent.react", with: { turn: view.about.turn, emoji: "👍", off: true, from: view.about.from } }] };
  }
  return { end: "done", said: { why: done.status === "ok" ? "" : done.why } };
}
"#;
    let script = json!({ "source": source, "file": "unmark.js" });
    let (status, loaded) = rig.call(Method::POST, "/api/blueprints", Some(&rig.token), Some(script)).await;
    assert_eq!(status, StatusCode::OK, "{loaded}");
    let apply = json!({
        "blueprint": "unmark", "project": "shop", "wait": true,
        "params": { "turn": turn, "from": "maker" },
    });
    let applied = rig.send("/api/apply", apply).await;
    let said = applied.to_string();
    assert!(said.contains(&format!("the turn `{turn}` was not handed from `maker`")), "{said}");
    assert!(on_message(&rig, &message).await.contains(&format!("{TAKEN} maker")));
    crate::pass(&gate, 1);
    assert_eq!(rig.node().app.agents.wait(&turn).await.unwrap().status, "done");
}

#[tokio::test]
async fn a_turn_handed_on_where_nobody_is_told_an_emoji_for_what_it_takes_moves_nothing_and_shows_only_an_hourglass()
 {
    let (rig, gate) =
        rig("api-agentreacted-handed-bare", json!({ "role": "worker", "on_stop": "hand_on" })).await;
    second(&rig, json!([])).await;
    let (first, _) = ask(&rig, "one").await;
    reacted(&rig, "channel.reaction", ("id", &first), WORKING, "added").await;
    let (waiting, turn) = ask(&rig, "two").await;
    let (status, stopped) = rig.call(Method::DELETE, "/api/agents/maker", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{stopped}");
    assert_eq!(stopped["handed"][0]["to"], "second", "{stopped}");
    reacted_by(&rig, &waiting, WORKING, ("added", "second")).await;
    // Nothing was put as it was taken, by either, so nothing was moved: only the ⏳ of the one at work on it.
    assert_eq!(on_message(&rig, &waiting).await, [format!("{WORKING} second")]);
    crate::pass(&gate, 1);
    let ended = soon("the handed turn to end", rig.node().app.agents.wait(&turn)).await.unwrap();
    assert_eq!((ended.slot.as_str(), ended.status.as_str()), ("second", "done"), "{ended:?}");
    reacted_by(&rig, &waiting, WORKING, ("removed", "second")).await;
    assert_eq!(on_message(&rig, &waiting).await, [] as [String; 0]);
}

/// `maker` asked `words`, at work and then let answer: what is on the message once it has.
async fn asked_through(
    rig: &Rig,
    gate: &std::path::Path,
    words: &str,
    working: &str,
) -> (String, Vec<String>) {
    let (message, turn) = ask(rig, words).await;
    reacted(rig, "channel.reaction", ("id", &message), working, "added").await;
    let mut during = on_message(rig, &message).await;
    during.sort();
    crate::pass(gate, 1);
    assert_eq!(rig.node().app.agents.wait(&turn).await.unwrap().status, "done");
    reacted(rig, "channel.reaction", ("id", &message), working, "removed").await;
    let after = on_message(rig, &message).await;
    (message, [during, vec!["then".to_string()], after].concat())
}

#[tokio::test]
async fn the_emoji_an_agent_puts_are_chosen_for_the_factory_and_for_one_agent_while_the_daemon_runs() {
    let (rig, gate) = rig("api-agentreacted-chosen", json!({})).await;
    let started = rig.event("instance.started", |event| event.data["key"] == KEY).await;
    let of = started.source.instance.clone();
    rig.event("instance.active", move |event| event.source.instance == of).await;

    // For the whole factory, by its variables: heard by the agent's next turn, the daemon running on.
    factory_says(&rig, json!({ "reactions_taken": "👀", "reactions_working": "🔨" })).await;
    let (_, seen) = asked_through(&rig, &gate, "one", "🔨").await;
    assert_eq!(seen, ["👀 maker", "🔨 maker", "then", "👀 maker"]);

    // For this agent alone, by what its instance is told, over the factory's: none taken, ⏳ working.
    let id = activated(&rig).await.expect("what maker activates");
    let told = json!({ "params": { "taken": "", "working": WORKING }, "wait": true });
    let (status, applied) =
        rig.call(Method::POST, &format!("/api/processes/{id}/apply"), Some(&rig.token), Some(told)).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    let (_, seen) = asked_through(&rig, &gate, "two", WORKING).await;
    assert_eq!(seen, [format!("{WORKING} maker"), "then".to_string()]);

    // Brought up again (said again with what it activates), it keeps what it was told.
    let again = json!({
        "name": "maker", "adapter": "waiter", "project": "shop", "channel": "shop",
        "params": { "activates": ["usual"] },
    });
    let (status, made) = rig.call(Method::POST, "/api/agents", Some(&rig.token), Some(again)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let kept = rig.node().app.engine.process(&activated(&rig).await.unwrap()).await.unwrap();
    assert_eq!((&kept.params["taken"], &kept.params["working"]), (&json!(""), &json!(WORKING)), "{kept:?}");
    let (_, seen) = asked_through(&rig, &gate, "three", WORKING).await;
    assert_eq!(seen, [format!("{WORKING} maker"), "then".to_string()]);
}

#[tokio::test]
async fn an_agent_whose_reactions_were_left_on_the_second_version_is_carried_to_the_third_as_the_daemon_starts_and_puts_no_thumb()
 {
    let (mut rig, gate) = rig("api-agentreacted-carried", json!({})).await;
    let started = rig.event("instance.started", |event| event.data["key"] == KEY).await;
    let of = started.source.instance.clone();
    rig.event("instance.active", move |event| event.source.instance == of).await;
    let id = activated(&rig).await.expect("what maker activates");
    // Stopped, what maker activates is made what the program before left: version 2, which put 👍, with its
    // settings filled as 2 filled them.
    rig.stop().await;
    let mut left = 0;
    let data = rig.config.data_dir.clone();
    for db in [data.join("journal.db"), data.join("journals/shop.db")].iter().filter(|db| db.exists()) {
        let connection = rusqlite::Connection::open(db).unwrap();
        let has: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'instances'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        if has == 1 {
            left += connection
                .execute(
                    "UPDATE instances SET behaviour = 'std/agent-reactions@2',
                         params = json_set(params, '$.taken', ?1, '$.working', ?2)
                     WHERE id = ?3 AND behaviour = 'std/agent-reactions@3'",
                    rusqlite::params![TAKEN, WORKING, id],
                )
                .unwrap();
            // And the text it was given, which says the version it runs.
            connection
                .execute(
                    "UPDATE instance_versions SET source = 'behaviour:std/agent-reactions@2'
                     WHERE instance = ?1 AND source = 'behaviour:std/agent-reactions@3'",
                    [&id],
                )
                .unwrap();
        }
    }
    assert_eq!(left, 1, "what maker activates is left on 2");
    rig.start().await;

    // Started, it is on 3, told nothing of its own: so it puts no 👍, and its ⏳ as before.
    let now = rig.node().app.engine.process(&activated(&rig).await.unwrap()).await.unwrap();
    assert_eq!(now.source, "behaviour:std/agent-reactions@3", "{now:?}");
    assert_eq!((&now.params["taken"], &now.params["working"]), (&Value::Null, &Value::Null), "{now:?}");
    let (_, seen) = asked_through(&rig, &gate, "price the mugs", WORKING).await;
    assert_eq!(seen, [format!("{WORKING} maker"), "then".to_string()]);
}
