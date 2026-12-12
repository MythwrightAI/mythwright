//! Whether an external agent is connected, or away (`agents::connected`; card 1153, E1 of
//! `docs/design/external-agents.md`): connected while an event stream is open under its own credential and away when
//! the last one closes, each said once and kept with its slot; nobody else ever connected; away as its credential is
//! withdrawn; said away once by a daemon that stops in order, and read as connected until then by one that stopped
//! without a word; forgotten with its slot; and nobody connected in a copy.

use std::sync::Arc;

use kernel::{Clock, ManualClock};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::analysed::on;
use crate::{Rig, soon};

/// A factory whose clock the test moves, with a project.
async fn clocked(label: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::owned(Rig::with(label, |config, _| config.clock = Some(Arc::new(moved))).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    (rig, clock)
}

/// `name`, invited by the owner with its own inbox alone, listed with `shop`, and joined: its token.
async fn joined(rig: &Rig, name: &str) -> String {
    let asked = json!({ "name": name, "project": "shop" });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let handed = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(handed)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

/// A stream of events opened with `token`, already answered.
async fn open(rig: &Rig, token: &str) -> reqwest::Response {
    let opened =
        crate::client().get(format!("{}/api/events", rig.url)).bearer_auth(token).send().await.unwrap();
    assert_eq!(opened.status(), StatusCode::OK);
    opened
}

/// Waits for a stream to be ended from the daemon's side.
async fn ended(what: &str, mut stream: reqwest::Response) {
    soon(what, async { while let Ok(Some(_)) = stream.chunk().await {} }).await;
}

/// How the list of agents says `name` stands.
async fn standing(rig: &Rig, name: &str) -> Value {
    let all = rig.read("/api/agents").await;
    let found = all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == name).cloned();
    found.unwrap_or_else(|| panic!("{name} is not listed: {all}"))["external"].clone()
}

/// Whether it is connected, when it last was, and whether that was until the factory stopped.
fn presence(standing: &Value) -> (Value, Value, Value) {
    (standing["connected"].clone(), standing["last_connected"].clone(), standing["until_stopped"].clone())
}

/// Every stored event on `topic` there has been, in the order they were said.
async fn every(rig: &Rig, topic: &str) -> Vec<kernel::Event> {
    rig.said(journal::EventQuery { topics: topic.into(), limit: 10_000, ..Default::default() }).await
}

/// Waits for `name` to be said connected or away (`topic`) after `mark`.
async fn said(rig: &Rig, mark: u64, topic: &str, name: &str) -> Arc<kernel::Event> {
    let mut follow = rig.follow_after(mark, topic);
    soon(&format!("{name} on `{topic}`"), async {
        loop {
            let event = follow.next().await.unwrap();
            if event.data["slot"] == name {
                return event;
            }
        }
    })
    .await
}

#[tokio::test]
async fn an_external_agent_is_connected_while_a_stream_is_open_under_its_credential_and_away_when_the_last_one_closes()
 {
    let (rig, clock) = clocked("api-presence-open").await;
    let token = joined(&rig, "walls").await;
    // Joined and never connected: away, and nothing is known of when it was last connected.
    assert_eq!(presence(&standing(&rig, "walls").await), (Value::Null, Value::Null, json!(false)));

    on(&clock, 60_000);
    let (mark, since) = (rig.mark(), clock.now_ms());
    let first = open(&rig, &token).await;
    let connected = said(&rig, mark, "agent.slot.connected", "walls").await;
    assert_eq!((&connected.data["since"], &connected.data["project"]), (&json!(since), &json!("shop")));
    assert_eq!(connected.source.actor.as_deref(), Some("agent:walls"));
    assert_eq!(presence(&standing(&rig, "walls").await), (json!(since), Value::Null, json!(false)));

    // A second stream is the same connection's: nothing more is said, and the first closing says nothing.
    on(&clock, 60_000);
    let second = open(&rig, &token).await;
    drop(first);
    on(&clock, 60_000);
    let left = clock.now_ms();
    drop(second);
    let away = said(&rig, mark, "agent.slot.away", "walls").await;
    assert_eq!((&away.data["since"], &away.data["left"]), (&json!(since), &json!(left)), "{:?}", away.data);
    assert!(away.data.get("stopping").is_none(), "{:?}", away.data);
    assert_eq!(every(&rig, "agent.slot.connected").await.len(), 1);
    assert_eq!(every(&rig, "agent.slot.away").await.len(), 1);
    // Away, last connected when its last stream closed: the clock's time at the second.
    assert_eq!(presence(&standing(&rig, "walls").await), (Value::Null, json!(left), json!(false)));

    // Connected again, it is since then.
    on(&clock, 60_000);
    let again = clock.now_ms();
    let third = open(&rig, &token).await;
    let connected = said(&rig, away.seq, "agent.slot.connected", "walls").await;
    assert_eq!(connected.data["since"], json!(again));
    assert_eq!(presence(&standing(&rig, "walls").await), (json!(again), Value::Null, json!(false)));
    drop(third);
}

#[tokio::test]
async fn a_person_a_key_and_an_agent_the_factory_starts_opening_the_stream_are_nobody_connected() {
    let (rig, _) = clocked("api-presence-nobody").await;
    let key = crate::held::key(&rig, &["agents:read"]).await;
    let added = rig.send("/api/agents", json!({ "name": "checker", "project": "shop" })).await;
    assert_eq!(added["name"], "checker", "{added}");
    let started = std::fs::read_to_string(rig.dir.join("data/slots/checker/token")).unwrap();
    let mark = rig.mark();
    let streams = [open(&rig, &rig.token).await, open(&rig, &key).await, open(&rig, started.trim()).await];
    // Each was answered, so each was counted or not; an external agent's, after them, is said, and alone.
    let walls = joined(&rig, "walls").await;
    let theirs = open(&rig, &walls).await;
    said(&rig, mark, "agent.slot.connected", "walls").await;
    let connected = every(&rig, "agent.slot.connected").await;
    let named: Vec<&Value> = connected.iter().map(|event| &event.data["slot"]).collect();
    assert_eq!(named, [&json!("walls")]);
    // And nothing is said as theirs close: walls's closing, after them, is the one away.
    drop(streams);
    drop(theirs);
    said(&rig, mark, "agent.slot.away", "walls").await;
    let away = every(&rig, "agent.slot.away").await;
    assert_eq!(away.iter().map(|event| &event.data["slot"]).collect::<Vec<_>>(), [&json!("walls")]);
    // An agent the factory starts says nothing of being connected at all.
    let listed = rig.read("/api/agents").await;
    let checker =
        listed["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == "checker").unwrap();
    assert!(checker.get("external").is_none(), "{checker}");
}

#[tokio::test]
async fn an_external_agent_whose_credential_is_withdrawn_while_it_follows_is_away() {
    let (rig, clock) = clocked("api-presence-withdrawn").await;
    let token = joined(&rig, "walls").await;
    let mark = rig.mark();
    let stream = open(&rig, &token).await;
    said(&rig, mark, "agent.slot.connected", "walls").await;

    // Stopped by a person: its credential is withdrawn, and what it followed ends.
    on(&clock, 60_000);
    let left = clock.now_ms();
    let (status, _) = rig.call(Method::DELETE, "/api/agents/walls", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK);
    ended("the stream of an agent that was stopped to be over", stream).await;
    let away = said(&rig, mark, "agent.slot.away", "walls").await;
    assert_eq!(away.data["left"], json!(left), "{:?}", away.data);
    let stands = standing(&rig, "walls").await;
    assert_eq!(presence(&stands), (Value::Null, json!(left), json!(false)), "{stands}");
    assert_eq!(stands["joined"], false, "{stands}");
}

#[tokio::test]
async fn a_stop_in_order_says_every_connected_agent_away_once_before_the_daemon_stopped() {
    let (mut rig, clock) = clocked("api-presence-stop").await;
    let (walls, gate) = (joined(&rig, "walls").await, joined(&rig, "gate").await);
    let mark = rig.mark();
    // Two streams of one, one of the other, every one still open as serving stops.
    let streams = [open(&rig, &walls).await, open(&rig, &walls).await, open(&rig, &gate).await];
    said(&rig, mark, "agent.slot.connected", "walls").await;
    said(&rig, mark, "agent.slot.connected", "gate").await;

    on(&clock, 60_000);
    let left = clock.now_ms();
    rig.restart().await;
    // Each said away once, as the daemon stopped, and before it said it had.
    let away = every(&rig, "agent.slot.away").await;
    let mut named: Vec<&str> = away.iter().map(|event| event.data["slot"].as_str().unwrap()).collect();
    named.sort_unstable();
    assert_eq!(named, ["gate", "walls"], "{away:?}");
    for event in &away {
        assert_eq!(
            (&event.data["stopping"], &event.data["left"]),
            (&json!(true), &json!(left)),
            "{:?}",
            event.data
        );
        assert_eq!(event.source.actor.as_deref(), Some("system"));
    }
    let stopped = every(&rig, "system.stopped").await;
    let stopped = stopped.last().expect("the daemon said it stopped");
    assert!(away.iter().all(|event| event.seq < stopped.seq), "{away:?} {stopped:?}");
    // The streams the old daemon served closing now write nothing, and the new one holds nobody connected.
    drop(streams);
    for name in ["walls", "gate"] {
        assert_eq!(presence(&standing(&rig, name).await), (Value::Null, json!(left), json!(false)));
    }
    let token = joined(&rig, "door").await;
    let mark = rig.mark();
    let door = open(&rig, &token).await;
    said(&rig, mark, "agent.slot.connected", "door").await;
    assert_eq!(every(&rig, "agent.slot.away").await.len(), 2);
    drop(door);
}

#[tokio::test]
async fn an_agent_connected_when_the_daemon_stopped_without_a_word_is_away_and_connected_until_then() {
    let (mut rig, clock) = clocked("api-presence-crash").await;
    let token = joined(&rig, "walls").await;
    on(&clock, 60_000);
    let (mark, since) = (rig.mark(), clock.now_ms());
    let stream = open(&rig, &token).await;
    said(&rig, mark, "agent.slot.connected", "walls").await;

    // The daemon goes where it is, with the stream open: nothing more is written.
    rig.node().app.journal.shut_now();
    rig.shut("now, with an external agent connected").await;
    on(&clock, 60_000);
    rig.restart().await;
    drop(stream);
    // Away, and connected until the factory stopped: when that was is not known, so when it connected is said.
    assert_eq!(presence(&standing(&rig, "walls").await), (Value::Null, json!(since), json!(true)));
    assert!(every(&rig, "agent.slot.away").await.is_empty());

    // Connected again, and away again, it is as any time.
    on(&clock, 60_000);
    let mark = rig.mark();
    let again = open(&rig, &token).await;
    said(&rig, mark, "agent.slot.connected", "walls").await;
    on(&clock, 60_000);
    let left = clock.now_ms();
    drop(again);
    said(&rig, mark, "agent.slot.away", "walls").await;
    assert_eq!(presence(&standing(&rig, "walls").await), (Value::Null, json!(left), json!(false)));
}

#[tokio::test]
async fn an_external_agent_removed_while_connected_leaves_no_row_and_its_stream_closing_writes_nothing() {
    let (rig, _) = clocked("api-presence-removed").await;
    let token = joined(&rig, "walls").await;
    let mark = rig.mark();
    let stream = open(&rig, &token).await;
    said(&rig, mark, "agent.slot.connected", "walls").await;

    let (status, removed) = rig.call(Method::POST, "/api/agents/walls/remove", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{removed}");
    ended("the stream of an agent that was taken away to be over", stream).await;
    let kept = rig.node().app.journal.kv_get("agent.connected", "walls").await.unwrap();
    assert_eq!(kept, None);

    // A later agent of the name was never connected, and connecting is the first thing said of it: the stream that
    // closed before wrote nothing, before it or after.
    let later = joined(&rig, "walls").await;
    assert_eq!(presence(&standing(&rig, "walls").await), (Value::Null, Value::Null, json!(false)));
    let mark = rig.mark();
    let again = open(&rig, &later).await;
    said(&rig, mark, "agent.slot.connected", "walls").await;
    assert!(every(&rig, "agent.slot.away").await.is_empty());
    assert_eq!(every(&rig, "agent.slot.connected").await.len(), 2);
    drop(again);
}

#[tokio::test]
async fn a_copy_of_a_factory_has_nobody_connected() {
    use crate::snapshots::{Shared, taken};
    let shared = Shared::new();
    let prod = shared.factory("prod").await;
    prod.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let (walls, gate) = (joined(&prod, "walls").await, joined(&prod, "gate").await);
    let mark = prod.mark();
    // One connected as the copy is taken, and one that was connected and is away.
    let open_one = open(&prod, &walls).await;
    let gone = open(&prod, &gate).await;
    said(&prod, mark, "agent.slot.connected", "walls").await;
    said(&prod, mark, "agent.slot.connected", "gate").await;
    drop(gone);
    said(&prod, mark, "agent.slot.away", "gate").await;
    let to = shared.snapshot("prod-copy");
    taken(&prod, &to).await;

    let dev = shared.copy("dev", &to).await;
    for name in ["walls", "gate"] {
        assert_eq!(presence(&standing(&dev, name).await), (Value::Null, Value::Null, json!(false)), "{name}");
    }
    // Where it was taken from, it is as it was.
    assert!(standing(&prod, "walls").await["connected"].is_i64());
    assert!(standing(&prod, "gate").await["last_connected"].is_i64());
    drop(open_one);
}
