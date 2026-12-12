//! Whose an event is: the project its data names, or that of the instance
//! that said it, and otherwise nobody's, the factory's own
//! (`runner::whose`). What says no `scope` hears its own project's and
//! what is nobody's, so an event of a project's that did not say so would
//! be heard in every project.
//!
//! Each journey here is played in a factory with one project and then
//! everything that was said is asked whose it is: all of it is the
//! project's but what is listed as the factory's own.

use std::collections::{BTreeMap, BTreeSet};

use kernel::Source;
use serde_json::json;

use crate::Rig;
use crate::fleets::{add, rig, shop};
use crate::lanes::{move_card, moved};

/// What is said in a factory with one project and is no project's: what
/// is of the factory itself, of who is in it, of the one index
/// everything is searched by, of the workspace it has from when its
/// owner registered, which is above its projects, and of somebody's
/// inbox, which is theirs whatever a line of it is about.
const THE_FACTORYS_OWN: &[&str] = &["system.", "identity.", "search.", "workspace.", "inbox."];

/// Whose everything said so far is, by topic: the projects, and `nobody`.
/// What was passed on and not kept is among it: it is heard all the same.
async fn whose(rig: &Rig) -> BTreeMap<String, BTreeSet<String>> {
    let app = &rig.node().app;
    let query = journal::EventQuery { limit: 100_000, ..Default::default() };
    let mut all: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // What the factory's conductor says of its own runs is the factory's own: it looks after what is nobody's. So is
    // what the process it keeps the runs of nobody's with says.
    let conductor = rig.read("/api/conductors/@").await;
    let mut factorys: Vec<String> =
        conductor["process"]["id"].as_str().map(str::to_string).into_iter().collect();
    let looks_after = conductor["looks_after"].as_array().cloned().unwrap_or_default();
    factorys.extend(
        looks_after
            .iter()
            .filter(|one| one["key"] == "runs-kept")
            .filter_map(|one| one["id"].as_str().map(str::to_string)),
    );
    for event in rig.said(query).await {
        if event.source.instance.as_ref().is_some_and(|one| factorys.contains(one)) {
            continue;
        }
        // The factory's Agent requests are a table of the factory's own (card 1245), whose rows of the shop's asks are
        // told by their place (`Journal::whose`) and heard by any project's handlers as what is nobody's.
        let asks = |key: &str| event.data[key] == kernel::place::AGENT_REQUESTS;
        if event.data["project"] == kernel::place::FACTORY && (asks("collection") || asks("name")) {
            continue;
        }
        let whose = app.engine.whose(&event).await.unwrap_or_else(|| "nobody".to_string());
        all.entry(event.topic.clone()).or_default().insert(whose);
    }
    all
}

/// Holds everything said so far to being the shop's or the factory's
/// own, and hands back the topics that were the shop's.
async fn the_shops(rig: &Rig) -> BTreeSet<String> {
    let all = whose(rig).await;
    let astray: Vec<String> = all
        .iter()
        .filter(|(topic, whose)| {
            let own = THE_FACTORYS_OWN.iter().any(|family| topic.starts_with(family));
            // A channel that is nobody's (`general`) is said to be made
            // and joined as the first person comes.
            let general = topic.starts_with("channel.") && whose.contains("nobody");
            !own && !general && **whose != BTreeSet::from(["shop".to_string()])
        })
        .map(|(topic, whose)| format!("{topic}: {whose:?}"))
        .collect();
    assert!(
        astray.is_empty(),
        "said in a factory whose one project is the shop, and not the shop's:\n{}",
        astray.join("\n")
    );
    all.into_iter().filter(|(_, whose)| whose.contains("shop")).map(|(topic, _)| topic).collect()
}

/// Fails unless each of these was said, and was the shop's.
fn said(shops: &BTreeSet<String>, topics: &[&str]) {
    let missing: Vec<&&str> = topics.iter().filter(|topic| !shops.contains(**topic)).collect();
    assert!(missing.is_empty(), "never said as the shop's: {missing:?}\nwhat was: {shops:?}");
}

#[tokio::test]
async fn everything_said_and_kept_of_a_card_from_added_to_done_is_its_projects() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({})).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    moved(&rig, &id, "done", 0).await;
    // A log attached to it, kept beside its records.
    let attach = format!("{}/api/records/{id}/attachments?name=tests.log", rig.url);
    let sent = rig.client.post(attach).bearer_auth(&rig.token).body("12 passed").send().await.unwrap();
    assert_eq!(sent.status(), reqwest::StatusCode::OK);
    // Its body written again, whose earlier text is kept beside its records.
    let body = Some(json!({ "body": "Customers carry what they buy in it." }));
    let (status, _) =
        rig.call(reqwest::Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), body).await;
    assert_eq!(status, reqwest::StatusCode::OK);
    // And one added and deleted, which is kept in the Trash.
    let gone = add(&rig, "Not this one", &[]).await;
    let path = format!("/api/board/items/{gone}");
    let (status, _) = rig.call(reqwest::Method::DELETE, &path, Some(&rig.token), None).await;
    assert_eq!(status, reqwest::StatusCode::OK);
    // And the board looked at, which is kept for its Analytics.
    rig.read("/api/board/shop").await;
    // What is kept: every row of every file is where its table's line
    // says, and where the shop has a journal of its own that holds its
    // tables, its cards, what was said of them and its agents' turns.
    let held = crate::apart::rows_are_kept_where_their_lines_say(&rig).await;
    for (table, _) in studio::apart::KEPT_APART.iter().chain(agents::apart::KEPT_APART) {
        // Nothing in this journey asks for a change somebody may not make
        // (`told::asks`), nor sets an automation off (`automations.rs` looks
        // at those), nor sends a form (`formlimit.rs`), whose rows are held where their line says all the same.
        if matches!(*table, "asked" | "automation_acts" | "form_sent") {
            continue;
        }
        let rows = held.iter().find(|(project, kept, _)| project == "shop" && kept == table);
        let own = journal::apart() != Some(false);
        assert!(!own || rows.is_some_and(|(_, _, rows)| *rows > 0), "`{table}` of the shop: {held:?}");
    }
    let shops = the_shops(&rig).await;
    said(
        &shops,
        &[
            "board.item.created",
            "board.item.moved",
            "record.created",
            "board.item.updated",
            "card.worked",
            "review.due",
            "review.passed",
            "pool.granted",
            "fleet.arranged",
            "agent.slot.created",
            "agent.turn.queued",
            "agent.turn.started",
            "agent.turn.finished",
            "channel.created",
            "channel.joined",
            "channel.message",
            "instance.active",
            "run.finished",
            "trash.put",
            "record.attached",
        ],
    );
}

#[tokio::test]
async fn everything_said_of_a_boards_kinds_and_a_cards_parts_is_its_projects() {
    let (rig, _) = rig().await;
    shop(&rig, json!({})).await;
    rig.send("/api/board/shop/kinds", json!({ "add": "Epic" })).await;
    let cart = rig.send("/api/board/shop/items", json!({ "title": "A cart" })).await["id"].clone();
    let model = json!({ "title": "The cart's model", "fields": { "part_of": cart } });
    let model = rig.send("/api/board/shop/items", model).await["id"].as_str().unwrap().to_string();
    let change = Some(json!({ "fields": { "part_of": null } }));
    rig.call(reqwest::Method::PATCH, &format!("/api/board/items/{model}"), Some(&rig.token), change).await;
    let shops = the_shops(&rig).await;
    said(&shops, &["record.created", "board.item.created", "board.item.updated"]);
}

#[tokio::test]
async fn what_is_said_in_a_projects_channel_and_an_agents_answer_there_are_its_projects() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({})).await;
    // Brought into the project's channel, an agent is the project's.
    let helper = json!({ "name": "helper", "adapter": "writer" });
    let brought = rig.send("/api/channels/shop/agents", helper).await;
    assert_eq!(brought["agent"]["project"], "shop", "{brought}");
    rig.send("/api/channels/shop/messages", json!({ "body": "@helper are you there?" })).await;
    let answer = rig.event("channel.message", |event| event.data["author"] == "agent:helper").await;
    assert_eq!(answer.data["project"], "shop", "{}", answer.data);
    rig.event("agent.turn.finished", |event| event.data["slot"] == "helper").await;
    // Each said of the agent that it was asked, began and ended, and each
    // of those names the project: none names an instance to go by.
    let app = &rig.node().app;
    for topic in ["agent.turn.queued", "agent.turn.started", "agent.turn.finished"] {
        let query = journal::EventQuery { topics: topic.to_string(), limit: 100, ..Default::default() };
        let turns = app.journal.read_every(query).await.unwrap();
        let turn = turns.iter().find(|event| event.data["slot"] == "helper").unwrap();
        assert_eq!(
            (turn.data["project"].as_str(), turn.source.instance.as_deref()),
            (Some("shop"), None),
            "{turn:?}"
        );
    }
    let shops = the_shops(&rig).await;
    said(
        &shops,
        &[
            "channel.message",
            "channel.joined",
            "agent.turn.queued",
            "agent.turn.started",
            "agent.turn.finished",
        ],
    );
}

#[tokio::test]
async fn a_comparison_of_a_projects_work_and_everything_said_while_it_counts_are_its_projects() {
    let (rig, _at) = rig().await;
    shop(&rig, json!({})).await;
    let asked = json!({
        "name": "ways", "project": "shop", "of": "std/lane-round", "per": "item", "also": ["std/review"],
        "counts": "cards",
        "ways": [{ "name": "one" }, { "name": "other" }],
    });
    rig.send("/api/comparisons", asked).await;
    for title in ["Add a cart", "Add a till"] {
        let id = add(&rig, title, &[]).await;
        move_card(&rig, &id, "ready", None).await;
        moved(&rig, &id, "done", 0).await;
    }
    let shown = rig.read("/api/comparisons/ways").await;
    let counted =
        shown["measured"].as_array().unwrap().iter().any(|one| one["name"] == "system.comparison.came");
    assert!(counted, "{shown}");
    rig.send("/api/comparisons/ways/end", json!({})).await;
    // A comparison is said to start and to end with its project, so those
    // two are the project's though they are the system's to say.
    let all = whose(&rig).await;
    for topic in ["system.comparison.started", "system.comparison.ended"] {
        assert_eq!(all.get(topic), Some(&BTreeSet::from(["shop".to_string()])), "{topic}: {all:?}");
    }
    let shops = the_shops(&rig).await;
    said(&shops, &["board.item.moved", "card.worked", "review.passed", "agent.turn.finished"]);
}

#[tokio::test]
async fn an_event_of_a_projects_agent_or_channel_that_does_not_say_the_project_is_a_fault() {
    let (mut rig, _at) = rig().await;
    shop(&rig, json!({})).await;
    let journal = rig.node().app.journal.clone();
    // As it is said, it is no fault.
    assert_eq!(rig.node().undeclared(), Vec::<String>::new());
    // Said with no project it would be nobody's, and heard by every
    // project's handlers that say no scope.
    journal.emit("agent.slot.stopped", Source::default(), json!({ "slot": "shop-worker-1" })).await.unwrap();
    let turn = json!({ "slot": "shop-worker-1", "turn": "t-1", "kind": "task", "project": "blog" });
    journal.emit("agent.turn.started", Source::default(), turn).await.unwrap();
    // Something said in the shop's channel, as it was said, but for whose it is.
    let query = journal::EventQuery { topics: "channel.message".to_string(), limit: 1, ..Default::default() };
    let mut message = journal.read_every(query).await.unwrap().remove(0).data;
    assert_eq!(message["project"], "shop", "{message}");
    message.as_object_mut().unwrap().remove("project");
    journal.emit("channel.message", Source::default(), message).await.unwrap();
    let faults = rig.node().undeclared();
    let about = |words: &str| faults.iter().any(|fault| fault.contains(words));
    assert!(
        about(
            "`agent.slot.stopped` is said of the agent `shop-worker-1`, which is in the project `shop`, and \
             says no `project`"
        ),
        "{faults:?}"
    );
    assert!(about("says `project: blog`"), "{faults:?}");
    assert!(about("`channel.message` is said of the channel `"), "{faults:?}");
    assert_eq!(faults.len(), 3, "{faults:?}");
    // The node is put away here and not by the rig, which would fail the
    // test for what it was made to say.
    rig.node.take().unwrap().stop().await;
}

/// Whose each event on `topic` so far is, in the order they were said.
async fn each(rig: &Rig, topic: &str) -> Vec<String> {
    let app = &rig.node().app;
    let query = journal::EventQuery { topics: topic.to_string(), limit: 10_000, ..Default::default() };
    let mut all = Vec::new();
    for event in rig.said(query).await {
        all.push(app.engine.whose(&event).await.unwrap_or_else(|| "nobody".to_string()));
    }
    all
}

/// Puts `body` at `path`, as the owner.
async fn put(rig: &Rig, path: &str, body: serde_json::Value) {
    let (status, answer) = rig.call(reqwest::Method::PUT, path, Some(&rig.token), Some(body)).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{path}: {answer}");
}

#[tokio::test]
async fn a_workspaces_events_are_nobodys_and_what_is_placed_says_whose_it_is_from_then_on() {
    let rig = Rig::new().await;
    let say = |words: &'static str| rig.send("/api/channels/floor/messages", json!({ "body": words }));
    // A workspace is above projects: what is said of one is no project's.
    rig.send("/api/workspaces", json!({ "name": "Front" })).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    // A project put in one is said as the project's own news.
    put(&rig, "/api/projects/shop/workspace", json!({ "workspace": "front" })).await;
    // A channel made for no project, which is the usual workspace's own,
    // then the shop's, then another workspace's: what is said in it is
    // nobody's, the shop's, nobody's.
    rig.send("/api/channels", json!({ "name": "floor" })).await;
    say("to nobody in particular").await;
    put(&rig, "/api/channels/floor/belongs", json!({ "project": "shop" })).await;
    say("to the shop").await;
    put(&rig, "/api/channels/floor/belongs", json!({ "workspace": "front" })).await;
    say("to the whole front").await;
    let (status, renamed) = rig
        .call(
            reqwest::Method::PATCH,
            "/api/workspaces/front",
            Some(&rig.token),
            Some(json!({ "name": "Shops" })),
        )
        .await;
    assert_eq!(status, reqwest::StatusCode::OK, "{renamed}");
    // Taken away, what was in it goes to the workspace the factory
    // always has: the project's move is the project's news, the
    // channel's nobody's.
    let to = Some(json!({ "to": "ada-s-workspace" }));
    let (status, removed) =
        rig.call(reqwest::Method::DELETE, "/api/workspaces/front", Some(&rig.token), to).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{removed}");

    assert_eq!(each(&rig, "workspace.created").await, ["nobody", "nobody"]);
    for topic in ["workspace.renamed", "workspace.removed"] {
        assert_eq!(each(&rig, topic).await, ["nobody"], "{topic}");
    }
    // As it was made, as it was put in another, and as that one went.
    assert_eq!(each(&rig, "project.placed").await, ["shop", "shop", "shop"]);
    // Made a workspace's own it is nobody's news; placed in the shop,
    // the shop's; placed in the workspace, nobody's, so that the shop
    // hears that it went; and so is its move with the workspace.
    assert_eq!(each(&rig, "channel.placed").await, ["nobody", "shop", "nobody", "nobody"]);
    let said = each(&rig, "channel.message").await;
    assert_eq!(said[said.len() - 3..], ["nobody", "shop", "nobody"], "{said:?}");
    // And the node is held, as every node is, to what is said in a
    // channel saying the project the channel was last placed in.
    assert_eq!(rig.node().undeclared(), Vec::<String>::new());
}
