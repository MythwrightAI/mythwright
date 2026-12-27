//! An agent that may read and write records, and nothing of the channels,
//! asks for a change while it answers somebody in one: the ask is kept,
//! whoever could make it is told, and what came of it is said where it was
//! asked, by the factory's bot, which gives the agent a turn. Naming any
//! other channel or thread takes `channels:write`, and is refused with
//! nothing kept.
//!
//! The agent waits at a hold before it answers, so that its turn is in
//! hand while the test asks as it, with its own credential, as its
//! program would.
//!
//! Unix's alone, as `kept_agents.rs` is: one of the channels is kept to
//! its members, and what holds the wall there is a file of a Unix shell.
#![cfg(unix)]

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::asked::{settings, token_of};
use crate::held::said;
use crate::kept::say;
use crate::takeasked::{TAKE, tally};

const ROW: &str = "shop-settings-1";

/// The shop with its settings, a channel of it, and the cofounder in that
/// channel, holding the scopes given.
struct Shop {
    rig: Rig,
    gate: PathBuf,
    channel: String,
    token: String,
}

impl Shop {
    async fn new(kept: bool, scopes: &[&str]) -> Shop {
        let mut gate = None;
        let rig = Rig::with("api-askedinturn", |config, dir| {
            config.walls = Some(api::Walls::Held(crate::kept_agents::holder(dir)));
            let pipe = dir.join("gate");
            crate::hold(&pipe);
            let does = ["swallow", "held", &pipe.to_string_lossy(), "waiter", "say", "I asked for one."];
            config.adapters.push(("waiter".into(), crate::standin::argv(&does)));
            gate = Some(pipe);
        })
        .await;
        let (rig, gate) = (Rig::owned(rig).await, gate.unwrap());
        settings(&rig).await;
        let agent = json!({ "name": "cofounder", "adapter": "waiter", "project": "shop", "scopes": scopes });
        rig.send("/api/agents", agent).await;
        let made = json!({ "name": "Hiring", "project": "shop", "kept": kept });
        let channel = rig.send("/api/channels", made).await["id"].as_str().unwrap().to_string();
        let brought = json!({ "actor": "agent:cofounder" });
        rig.send(&format!("/api/channels/{channel}/members"), brought).await;
        let token = token_of(&rig, "cofounder");
        Shop { rig, gate, channel, token }
    }

    /// Says something to the cofounder and waits for it to be answering:
    /// the message, and where the journal was before it.
    async fn asks(&self, words: &str, thread: Option<&str>) -> (String, u64) {
        let before = self.rig.mark();
        let body = json!({ "body": format!("@cofounder {words}"), "thread": thread });
        let message = say(&self.rig, &self.rig.token, &self.channel, body).await;
        self.answering(before).await;
        (message, before)
    }

    /// Waits for a turn of the cofounder's begun after `before`.
    async fn answering(&self, before: u64) {
        let its = |event: &kernel::Event| event.seq > before && event.data["slot"] == "cofounder";
        self.rig.event("agent.turn.started", its).await;
    }

    /// Lets the cofounder answer, and waits until it has.
    async fn answered(&self, before: u64) {
        crate::let_go("the cofounder to be waiting at its hold", &self.gate).await;
        let its = |event: &kernel::Event| event.seq > before && event.data["slot"] == "cofounder";
        self.rig.event("agent.turn.finished", its).await;
    }

    async fn as_it(&self, path: &str, body: Value) -> (StatusCode, Value) {
        self.rig.call(Method::POST, path, Some(&self.token), Some(body)).await
    }

    /// Asks as the cofounder for the note to be `note`, with `more` in the request.
    async fn change(&self, note: &str, why: &str, more: Value) -> (StatusCode, Value) {
        let mut body = json!({ "record": ROW, "set": { "note": note }, "why": why });
        body.as_object_mut().unwrap().extend(more.as_object().cloned().unwrap_or_default());
        self.as_it("/api/asked", body).await
    }

    /// The same, which is kept: the ask.
    async fn kept(&self, note: &str, more: Value) -> String {
        let (status, came) = self.change(note, "we need more hands", more).await;
        assert_eq!((status, &came["came"]), (StatusCode::OK, &json!("asked")), "{came}");
        came["ask"]["ask"].as_str().unwrap().to_string()
    }

    /// Whether Ada was told of `ask`, by a line of her inbox.
    async fn ada_was_told(&self, ask: &str) -> bool {
        let inbox = self.rig.read("/api/inbox").await;
        inbox["lines"].as_array().unwrap().iter().any(|line| line["why"] == format!("asked {ask}"))
    }

    /// What the factory's bot said to the cofounder in the channel itself,
    /// or in `thread`, oldest first.
    async fn told(&self, thread: Option<&str>) -> Vec<String> {
        let under = thread.map(|thread| format!("?thread={thread}")).unwrap_or_default();
        let read = self.rig.read(&format!("/api/channels/{}/messages{under}", self.channel)).await;
        let messages = read["messages"].as_array().unwrap().iter();
        messages
            .filter(|one| one["author"] == "conductor:shop")
            .map(|one| one["body"].as_str().unwrap().to_string())
            .filter(|body| body.starts_with("@cofounder "))
            .collect()
    }
}

/// Asked for in the channel itself and then in a thread, approved, and told there.
async fn asks_and_is_told_where_it_asked(kept: bool) {
    let shop = Shop::new(kept, &["projects:read", "records"]).await;
    let mut root = None;
    for note in ["one worker", "two workers"] {
        let thread = root.clone();
        let (message, before) = shop.asks("we need more hands", thread.as_deref()).await;
        let ask = shop.kept(note, json!({})).await;
        assert!(shop.ada_was_told(&ask).await, "kept: {kept}, {note}");
        shop.answered(before).await;

        let before = shop.rig.mark();
        shop.rig.send(&format!("/api/asked/{ask}/approve"), json!({})).await;
        assert_eq!(shop.rig.read(&format!("/api/records/{ROW}")).await["data"]["note"], note);
        // It is named there, and so is given a turn, which it takes in the same place.
        shop.answering(before).await;
        let told = format!("@cofounder Ada approved your change of {ROW}, and it is made.");
        assert_eq!(shop.told(thread.as_deref()).await, [told], "kept: {kept}, in {thread:?}");
        shop.answered(before).await;
        root = Some(message);
    }
}

#[tokio::test]
async fn an_agent_with_no_scope_of_the_channels_asks_from_its_turn_and_is_told_in_the_channel_and_the_thread()
{
    asks_and_is_told_where_it_asked(false).await;
}

#[tokio::test]
async fn an_agent_in_a_channel_kept_to_its_members_asks_from_its_turn_and_is_told_there() {
    asks_and_is_told_where_it_asked(true).await;
}

#[tokio::test]
async fn a_channel_said_that_is_the_turns_own_is_the_turns_own_by_its_name_and_by_its_id() {
    let shop = Shop::new(false, &["projects:read", "records"]).await;
    let (_, before) = shop.asks("we need more hands", None).await;
    let mut asks = Vec::new();
    for said in ["hiring", "#hiring", &shop.channel] {
        asks.push(shop.kept(&format!("asked in {said}"), json!({ "channel": said })).await);
    }
    shop.answered(before).await;
    for ask in &asks {
        let before = shop.rig.mark();
        shop.rig.send(&format!("/api/asked/{ask}/decline"), json!({ "why": "not now" })).await;
        shop.answering(before).await;
        shop.answered(before).await;
    }
    let told = format!("@cofounder Ada declined your change of {ROW}: not now.");
    assert_eq!(shop.told(None).await, vec![told; asks.len()]);
}

#[tokio::test]
async fn another_channel_or_thread_takes_writing_in_channels_and_refused_nothing_of_the_ask_is_kept() {
    let shop = Shop::new(false, &["projects:read", "records"]).await;
    let rig = &shop.rig;
    // It is in the other channel too, which is no turn of its there.
    let other = rig.send("/api/channels", json!({ "name": "elsewhere", "project": "shop" })).await;
    let other = other["id"].as_str().unwrap().to_string();
    let brought = json!({ "actor": "agent:cofounder" });
    rig.send(&format!("/api/channels/{other}/members"), brought).await;
    let (thread, before) = shop.asks("something else first", None).await;
    shop.answered(before).await;
    let (_, before) = shop.asks("we need more hands", None).await;
    let refusals = [
        json!({ "channel": "elsewhere" }),
        json!({ "channel": other }),
        json!({ "channel": "nowhere" }),
        json!({ "thread": thread }),
        json!({ "channel": "hiring", "thread": thread }),
    ];
    for more in refusals {
        let (status, refused) = shop.change("loud", "the first why", more.clone()).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{more}: {refused}");
        assert!(said(&refused).contains("`channels:write`"), "{more}: {refused}");
    }

    // Not in the table, not listed to either, not said, and in nobody's inbox.
    let rows = rig.node().app.journal.records_of(Some("shop"));
    let count = |connection: &mut rusqlite::Connection| {
        connection.query_row("SELECT COUNT(*) FROM asked", [], |row| row.get::<_, i64>(0))
    };
    assert_eq!(rows.db().call(count).await.unwrap(), 0);
    for token in [&shop.token, &rig.token] {
        let (_, listed) = rig.call(Method::GET, "/api/asked", Some(token), None).await;
        assert_eq!(listed["asked"], json!([]), "{listed}");
    }
    assert_eq!(rig.count_of("record.asked").await, 0);
    let inbox = rig.read("/api/inbox").await;
    assert!(!inbox.to_string().contains("asked ask_"), "{inbox}");

    // Asked again with another why, it is that ask, with its own.
    let (status, came) = shop.change("loud", "the second why", json!({})).await;
    assert_eq!((status, &came["ask"]["why"]), (StatusCode::OK, &json!("the second why")), "{came}");
    shop.answered(before).await;
}

#[tokio::test]
async fn an_ask_from_a_turn_whose_channel_is_gone_is_kept_and_answered_in_the_agents_inbox() {
    let shop = Shop::new(false, &["projects:read", "records", "inbox"]).await;
    let (_, before) = shop.asks("we need more hands", None).await;
    let path = format!("/api/channels/{}", shop.channel);
    let (status, gone) = shop.rig.call(Method::DELETE, &path, Some(&shop.rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    let ask = shop.kept("one worker", json!({})).await;
    shop.answered(before).await;
    shop.rig.send(&format!("/api/asked/{ask}/approve"), json!({})).await;
    let (_, inbox) = shop.rig.call(Method::GET, "/api/inbox", Some(&shop.token), None).await;
    let told = json!(format!("Ada approved your change of {ROW}, and it is made."));
    assert!(inbox["lines"].as_array().unwrap().iter().any(|line| line["says"] == told), "{inbox}");
}

/// Or it could give itself turns for as long as it liked, asking for one field and changing another.
#[tokio::test]
async fn an_ask_an_agent_makes_stale_by_changing_the_record_itself_begins_no_turn_of_its() {
    let shop = Shop::new(false, &["projects:read", "records", "inbox"]).await;
    for (round, title) in ["Gate", "Window"].into_iter().enumerate() {
        // What was said before this is taken up before it: a turn the last round began would be there by now.
        let (_, before) = shop.asks("we need more hands", None).await;
        let turns = shop.rig.read("/api/agents/cofounder/turns").await;
        assert_eq!(turns["turns"].as_array().unwrap().len(), round + 1, "{turns}");

        let ask = shop.kept("one worker", json!({})).await;
        let itself = json!({ "record": ROW, "set": { "title": title } });
        let (status, made) = shop.as_it("/api/asked", itself).await;
        assert_eq!((status, &made["came"]), (StatusCode::OK, &json!("made")), "{made}");
        // It is told, in its inbox and not in the channel.
        let its = |event: &kernel::Event| event.seq > before && event.data["owner"] == "agent:cofounder";
        shop.rig.event("inbox.told", its).await;
        assert_eq!(shop.rig.read(&format!("/api/asked/{ask}")).await["status"], "stale");
        assert_eq!(shop.told(None).await, Vec::<String>::new());
        shop.answered(before).await;
    }
    let (_, before) = shop.asks("that is all", None).await;
    let turns = shop.rig.read("/api/agents/cofounder/turns").await;
    assert_eq!(turns["turns"].as_array().unwrap().len(), 3, "one for each time Ada asked: {turns}");
    shop.answered(before).await;
}

#[tokio::test]
async fn a_take_asked_from_an_agents_turn_with_no_scope_of_the_channels_is_kept_and_answered_there() {
    let shop = Shop::new(false, &["projects:read", "records", "blueprints:read"]).await;
    let rig = &shop.rig;
    let load = |mark: &'static str| json!({ "source": tally(mark), "file": "tally.js", "project": "shop" });
    rig.send("/api/blueprints", load("one")).await;
    let apply = json!({ "blueprint": "tally", "key": "tally", "project": "shop", "params": { "step": 1 }, "wait": true });
    rig.send("/api/apply", apply).await;
    rig.send("/api/blueprints", load("two")).await;

    let (_, before) = shop.asks("take up the new tally", None).await;
    let (status, came) = shop.as_it(TAKE, json!({})).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    let ask = came["asked"][0]["ask"].as_str().unwrap_or_else(|| panic!("not asked: {came}"));
    assert!(shop.ada_was_told(ask).await);
    shop.answered(before).await;
    let before = rig.mark();
    rig.send(&format!("/api/asked/{ask}/approve"), json!({})).await;
    shop.answering(before).await;
    let told = shop.told(None).await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].starts_with("@cofounder ") && told[0].contains("approved your take"), "{told:?}");
    shop.answered(before).await;
}

#[tokio::test]
async fn an_agent_that_may_ask_from_its_turn_still_posts_nothing_makes_no_channel_and_brings_nobody_in() {
    let shop = Shop::new(false, &["projects:read", "records"]).await;
    let (_, before) = shop.asks("we need more hands", None).await;
    shop.kept("one worker", json!({})).await;
    let channel = format!("/api/channels/{}", shop.channel);
    let tries = [
        (format!("{channel}/messages"), json!({ "body": "hello" })),
        ("/api/channels".to_string(), json!({ "name": "mine", "project": "shop" })),
        (format!("{channel}/members"), json!({ "actor": "agent:cofounder" })),
        (format!("{channel}/agents"), json!({ "name": "friend", "adapter": "builtin" })),
    ];
    for (path, body) in tries {
        let (status, refused) = shop.as_it(&path, body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}: {refused}");
    }
    shop.answered(before).await;
}
