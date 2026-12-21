//! The factory's Agent requests (card 1245): a table every factory has from its first start, a row for each ask of an
//! agent kept from the events that say what came of it as they come (`requested`). An ask in a channel, on a page and
//! on a card each makes a row that goes waiting, working, answered; a name of a stopped agent is a row not asked, with
//! why; a reader sees only the rows of where they may read and of agents they may read; and stopped anywhere in the
//! asking, an ask is one row, answered.

use kernel::Event;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::found::Grain;
use crate::observed::node_with_stand_ins;
use crate::simulation::{Came, Place, Play, Scenario, simulate};

const ROWS: &str = "/api/collections/@/agent-requests/records";

/// The rows `token` may read, each its cells with its id.
async fn rows_as(rig: &Rig, token: &str) -> Vec<Value> {
    let (status, said) = rig.call(Method::GET, ROWS, Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said["records"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            let mut cells = row["data"].clone();
            cells["id"] = row["id"].clone();
            cells
        })
        .collect()
}

/// The row of the ask `wanted` picks, once it has come to `status`: what the rows and the turns were where it never
/// does, named.
pub(crate) async fn row_at(rig: &Rig, status: &str, wanted: impl Fn(&Value) -> bool) -> Value {
    let waited =
        tokio::time::timeout(std::time::Duration::from_secs(40), row_comes(rig, status, wanted)).await;
    match waited {
        Ok(row) => row,
        Err(_) => {
            let rows = rows_as(rig, &rig.token).await;
            let query = journal::EventQuery { topics: "agent.*".into(), ..Default::default() };
            let said: Vec<String> = rig
                .said(query)
                .await
                .iter()
                .filter(|event| event.topic != "agent.output")
                .map(|event| {
                    format!(
                        "{} {} {} {}",
                        event.topic, event.data["slot"], event.data["turn"], event.data["reply_to"]
                    )
                })
                .collect();
            panic!("no row came to {status}: rows {rows:#?}\nwhat the agents said: {said:#?}");
        }
    }
}

async fn row_comes(rig: &Rig, status: &str, wanted: impl Fn(&Value) -> bool) -> Value {
    loop {
        let mark = rig.mark();
        if let Some(row) =
            rows_as(rig, &rig.token).await.into_iter().find(|row| wanted(row) && row["status"] == status)
        {
            return row;
        }
        rig.event("record.updated,record.created", |event| event.seq > mark).await;
    }
}

/// How the row `id` stood, in order: as it was made, and as each change said.
async fn went(rig: &Rig, id: &str) -> Vec<String> {
    let query = journal::EventQuery { topics: "record.created,record.updated".into(), ..Default::default() };
    let mut went = Vec::new();
    for event in rig.said(query).await.iter().filter(|event| event.data["id"] == id) {
        if event.topic == "record.created" {
            went.push("made".to_string());
        }
        if let Some(status) = event.data["chose"]["status"].as_str() {
            went.push(status.to_string());
        }
    }
    went
}

/// What the test waits on, said by a thread of its own where the test's one thread is held and never says it: a timer of
/// the runtime is never come to while its one thread is held.
static WAITING: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn waiting(on: impl Into<String>) {
    *WAITING.lock().unwrap() = on.into();
}

/// Ends the test, saying what it waited on, where its thread has not come back within `limit`; told it came back by
/// what this gives.
fn bounded(limit: std::time::Duration) -> std::sync::mpsc::Sender<()> {
    let (done, ended) = std::sync::mpsc::channel::<()>();
    std::thread::spawn(move || {
        if let Err(std::sync::mpsc::RecvTimeoutError::Timeout) = ended.recv_timeout(limit) {
            eprintln!(
                "held: the test's one thread did not come back in {limit:?}, waiting on {}",
                WAITING.lock().unwrap()
            );
            std::process::exit(101);
        }
    });
    done
}

// On the one thread of a plain test, as a daemon's runtime may be held to one under load: one run in six of a crowd
// held that thread at its full while a handler that hears two journals gave back the event of each by turns, waiting
// for another of its instance that could not run on it (card 1250).
#[tokio::test]
async fn an_ask_in_a_channel_on_a_page_and_on_a_card_each_is_a_row_that_goes_waiting_working_and_answered() {
    let done = bounded(std::time::Duration::from_secs(60));
    let rig = Rig::with("api-agentrequests", |config, _| {
        config.adapters.push(("echo".into(), crate::standin::argv(&["say", "Done."])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    // Every factory has it from its first start, kept by the factory and read with the agents.
    let tables = rig.read("/api/collections?project=@").await;
    let tables = tables["collections"].as_array().cloned().unwrap_or_default();
    let table = tables.iter().find(|one| one["name"] == "agent-requests").cloned();
    let table = table.expect("the factory's Agent requests");
    assert_eq!((&table["reads"], &table["by_hand"]), (&json!("agents:read"), &json!(false)), "{table}");
    rig.send("/api/agents", json!({ "name": "scout", "adapter": "echo", "template": "helper" })).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");

    let channel = rig.send("/api/channels", json!({ "name": "lobby" })).await;
    let channel = channel["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/channels/{channel}/messages"), json!({ "body": "@scout which linker?" })).await;
    let page = rig.send("/api/pages", json!({ "discussion": true, "title": "Linking" })).await;
    let page = page["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/pages/{page}/replies"), json!({ "body": "@scout is this right?" })).await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Sell mugs" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": "@scout what is left here?" })).await;

    for (words, from, place) in [
        ("@scout which linker?", "channel", format!("/resource/channel:{channel}")),
        ("@scout is this right?", "page", format!("/resource/page:{page}")),
        ("@scout what is left here?", "card", format!("/resource/record:shop/board/{card}")),
    ] {
        waiting(format!("the ask {words:?} answered"));
        let row = row_at(&rig, "answered", |row| row["words"] == words).await;
        assert_eq!((&row["agent"], &row["from"]), (&json!("agent:scout"), &json!(from)), "{row}");
        assert_eq!((&row["where"], &row["answer"]), (&json!(place), &json!(place)), "{row}");
        assert!(row["asked_by"].as_str().unwrap().starts_with("user:"), "{row}");
        for cell in ["asked_at", "picked_at", "finished_at", "waited", "worked"] {
            assert!(!row[cell].is_null(), "{cell} said: {row}");
        }
        // Made waiting by the name that asked it, then taken up, then answered.
        let id = row["id"].as_str().unwrap();
        assert_eq!(went(&rig, id).await, ["made", "working", "answered"], "{words}");
    }
    assert_eq!(rows_as(&rig, &rig.token).await.len(), 3, "one row for each ask, and none for an answer");
    let _ = done.send(());
}

#[tokio::test]
async fn a_stopped_agent_named_is_a_row_not_asked_with_why() {
    let rig = Rig::with("api-agentrequests-stopped", |config, _| {
        config.adapters.push(("echo".into(), crate::standin::argv(&["say", "Done."])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/agents", json!({ "name": "scout", "adapter": "echo", "template": "helper" })).await;
    let (status, said) = rig.call(Method::DELETE, "/api/agents/scout", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let channel = rig.send("/api/channels", json!({ "name": "lobby" })).await;
    let channel = channel["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/channels/{channel}/messages"), json!({ "body": "@scout are you there?" })).await;
    let row = row_at(&rig, "not-asked", |row| row["words"] == "@scout are you there?").await;
    assert_eq!((&row["agent"], &row["why"]), (&json!("agent:scout"), &json!("it is stopped")), "{row}");
    assert!(row["picked_at"].is_null() && row["turn"].as_str().unwrap().starts_with("named:scout:"), "{row}");
    assert_eq!(rig.count_of("agent.turn.queued").await, 0);
    let named = rig.event("agent.named", |event| event.data["slot"] == "scout").await;
    assert_eq!((&named.data["asked"], &named.data["why"]), (&json!(false), &json!("it is stopped")));
}

/// The ids of the rows a window of the agent requests answers, in order, and what is counted of it: `ask` after `rows`.
async fn window(rig: &Rig, ask: &str) -> (Vec<String>, Value) {
    let path = format!("/api/collections/@/agent-requests/rows{ask}");
    let (status, answer) = rig.call(Method::GET, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let ids = answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap().to_string())
        .collect();
    let path = format!("/api/collections/@/agent-requests/rows/counted{ask}");
    let (status, counted) = rig.call(Method::GET, &path, Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{counted}");
    (ids, counted)
}

// The table opens newest first, and an agent's own Asked of it is the same table held to that agent by a line, its rows
// and what is counted of them alike (card 1461).
#[tokio::test]
async fn the_agent_requests_open_newest_first_and_held_to_one_agent_count_only_its_rows() {
    let rig = Rig::with("api-agentrequests-newest", |config, _| {
        config.adapters.push(("echo".into(), crate::standin::argv(&["say", "Done."])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    for name in ["scout", "ranger"] {
        rig.send("/api/agents", json!({ "name": name, "adapter": "echo", "template": "helper" })).await;
        let (status, said) =
            rig.call(Method::DELETE, &format!("/api/agents/{name}"), Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    let channel = rig.send("/api/channels", json!({ "name": "lobby" })).await;
    let channel = channel["id"].as_str().unwrap().to_string();
    let mut asked = Vec::new();
    for words in ["@scout first?", "@ranger second?", "@scout third?"] {
        rig.send(&format!("/api/channels/{channel}/messages"), json!({ "body": words })).await;
        asked.push(
            row_at(&rig, "not-asked", |row| row["words"] == words).await["id"].as_str().unwrap().to_string(),
        );
    }
    let tables = rig.read("/api/collections?project=@").await;
    let table =
        tables["collections"].as_array().unwrap().iter().find(|one| one["name"] == "agent-requests").cloned();
    let views = table.expect("the factory's Agent requests")["views"].clone();
    for view in views.as_array().unwrap() {
        assert_eq!(view["sorts"], json!([{ "field": "asked_at", "down": true }]), "{view}");
    }
    let newest: Vec<String> = asked.iter().rev().cloned().collect();
    let (ids, counted) = window(&rig, "?view=all&sort=asked_at&down=1").await;
    assert_eq!(ids, newest, "newest first");
    assert_eq!((&counted["count"], &counted["of"]), (&json!(3), &json!(3)), "{counted}");
    let (ids, counted) = window(&rig, "?view=all&sort=asked_at&down=1&q=agent%3A%22agent%3Ascout%22").await;
    assert_eq!(ids, [asked[2].clone(), asked[0].clone()], "scout's alone, newest first");
    assert_eq!(counted["count"], json!(2), "what is counted is held to the line: {counted}");
}

#[tokio::test]
async fn a_reader_sees_only_the_asks_of_where_they_may_read_and_of_agents_they_may_read() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    // On a's card its own agent, which is asked; on b's card b's, which is asked; and on a's card b's, which may not
    // read it and is not asked.
    for (project, named) in [("a", "builder-a"), ("b", "builder-b"), ("a", "builder-b")] {
        let card = rig.send(&format!("/api/board/{project}/items"), json!({ "title": "Sell mugs" })).await;
        let card = card["id"].as_str().unwrap().to_string();
        let words = format!("@{named} what is left on {project}?");
        rig.send(&format!("/api/records/{card}/comments"), json!({ "body": words })).await;
    }
    let all: Vec<Value> = loop {
        // A row created during the read can miss its snapshot and be the last event we get.
        let mark = rig.mark();
        let rows = rows_as(&rig, &rig.token).await;
        if rows.len() >= 3 && rows.iter().all(|row| row["status"] != "waiting") {
            break rows;
        }
        rig.event("record.created,record.updated", |event| event.seq > mark).await;
    };
    let words = |rows: &[Value]| {
        let mut words: Vec<String> =
            rows.iter().map(|row| row["words"].as_str().unwrap().to_string()).collect();
        words.sort();
        words
    };
    assert_eq!(
        words(&all),
        ["@builder-a what is left on a?", "@builder-b what is left on a?", "@builder-b what is left on b?"]
    );
    let refused = all.iter().find(|row| row["words"] == "@builder-b what is left on a?").unwrap();
    assert_eq!(refused["status"], "not-asked", "{refused}");
    // Grace opens a alone: she reads the ask of a's agent on a, and neither of b's, which she may not read.
    let hers = rows_as(&rig, &grace).await;
    assert_eq!(words(&hers), ["@builder-a what is left on a?"], "{hers:?}");
    for row in all.iter().filter(|row| row["words"] != "@builder-a what is left on a?") {
        let id = row["id"].as_str().unwrap();
        let (status, said) = rig.call(Method::GET, &format!("/api/records/{id}"), Some(&grace), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{id} is no row of hers: {said}");
    }
    // Read a window at a time, as the client reads it, the same.
    let (status, windowed) =
        rig.call(Method::GET, "/api/collections/@/agent-requests/rows?limit=50", Some(&grace), None).await;
    assert_eq!(status, StatusCode::OK, "{windowed}");
    let windowed: Vec<Value> =
        windowed["rows"].as_array().unwrap().iter().map(|row| row["data"].clone()).collect();
    assert_eq!(words(&windowed), ["@builder-a what is left on a?"]);
}

/// Somebody names an agent in a channel, which answers there.
#[derive(Clone)]
struct Asked;

const ASKED: &str = "@helper what is left here?";

impl Scenario for Asked {
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-agentrequests-stops").await;
        rig.send("/api/agents", json!({ "name": "helper", "adapter": "critic", "template": "helper" })).await;
        let channel = rig.send("/api/channels", json!({ "name": "lobby" })).await;
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("channel", channel["id"].as_str().unwrap().to_string());
        play
    }

    /// Looking first, as a person does: what they said as the daemon went is there.
    async fn act(&self, _: usize, play: &mut Play) {
        let channel = play.note("channel").to_string();
        let read = play.rig.read(&format!("/api/channels/{channel}/messages")).await;
        let there = read["messages"].as_array().into_iter().flatten().any(|message| message["body"] == ASKED);
        if !there {
            play.rig.send(&format!("/api/channels/{channel}/messages"), json!({ "body": ASKED })).await;
        }
    }

    fn heard(&self, _: usize, _: &Play, event: &Event) -> bool {
        event.topic == "record.updated" && event.data["chose"]["status"] == "answered"
    }

    async fn came_to(&self, play: &Play) -> Came {
        let rows: Vec<Value> = rows_as(&play.rig, &play.rig.token)
            .await
            .iter()
            .map(|row| {
                json!([row["agent"], row["words"], row["from"], row["status"], row["where"] == row["answer"]])
            })
            .collect();
        Came::default().with("rows", json!(rows))
    }
}

/// As the name is said and its turn queued, begun and ended, and as each row is written.
fn in_the_asking(place: &Place) -> bool {
    matches!(place.topic.as_str(), "agent.named" | "record.created" | "record.updated" | "channel.message")
        || place.topic.starts_with("agent.turn.")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_ask_is_one_row_answered_wherever_the_daemon_is_stopped_in_the_asking() {
    let found = simulate("an ask kept as a row", Asked, Grain::asked_or(Grain::Where(in_the_asking))).await;
    found.holds();
}
