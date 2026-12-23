//! Whether an external agent at work with no stream open is working, not away (`agents::connected`, decision 0045,
//! card 1490): anything it asks under its own credential says so at once, said once however much it asks, and it is
//! away only once the factory's `agent.active_for` has gone by with nothing asked; a stream open still reads
//! connected, as it did, and asks nothing of the setting; and the setting is said by whoever may change agents,
//! never by an external agent, and holds at once.

use std::sync::Arc;

use kernel::{Clock, ManualClock};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::analysed::on;
use crate::{Rig, soon};

/// The usual `agent.active_for`, in milliseconds.
const ACTIVE_FOR: i64 = 15 * 60_000;

/// The usual grace, in milliseconds: how long an external agent stays connected after its last stream closes.
const GRACE: i64 = 10_000;

/// A factory whose clock the test moves, with a project and its channel: that channel's id.
async fn clocked(label: &str) -> (Rig, ManualClock, String) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::owned(Rig::with(label, |config, _| config.clock = Some(Arc::new(moved))).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let shop = rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    (rig, clock, shop["id"].as_str().unwrap().to_string())
}

/// `name`, invited by the owner with its box and the channels, listed with `shop`, and joined: its token.
async fn joined(rig: &Rig, name: &str) -> String {
    let asked = json!({ "name": name, "project": "shop", "scopes": ["inbox", "channels", "agents:write"] });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let handed = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(handed)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    let token = joined["token"].as_str().unwrap().to_string();
    rig.send("/api/channels/shop/members", json!({ "actor": format!("agent:{name}") })).await;
    token
}

/// Says something in `channel` as whoever holds `token`.
async fn post(rig: &Rig, token: &str, channel: &str, body: &str) {
    let path = format!("/api/channels/{channel}/messages");
    let (status, said) = rig.call(Method::POST, &path, Some(token), Some(json!({ "body": body }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// How the list of agents says `name` stands.
async fn standing(rig: &Rig, name: &str) -> Value {
    let all = rig.read("/api/agents").await;
    let found = all["agents"].as_array().unwrap().iter().find(|agent| agent["name"] == name).cloned();
    found.unwrap_or_else(|| panic!("{name} is not listed: {all}"))["external"].clone()
}

/// Every stored event on `topic` said of `name`, in the order they were said.
async fn every(rig: &Rig, topic: &str, name: &str) -> Vec<kernel::Event> {
    let asked = journal::EventQuery { topics: topic.into(), limit: 10_000, ..Default::default() };
    rig.said(asked).await.into_iter().filter(|event| event.data["slot"] == name).collect()
}

/// Waits for `name` to be said on `topic` after `mark`.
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
async fn an_external_agent_with_no_stream_that_posts_reads_working_at_once_and_away_only_after_active_for_of_silence()
 {
    let (rig, clock, shop) = clocked("api-working-posts").await;
    let walls = joined(&rig, "walls").await;
    // Joined and never there: away.
    let stands = standing(&rig, "walls").await;
    assert_eq!((&stands["connected"], &stands["working"]), (&Value::Null, &Value::Null), "{stands}");

    on(&clock, 60_000);
    let (mark, began) = (rig.mark(), clock.now_ms());
    post(&rig, &walls, &shop, "Hinges are on.").await;
    // At once: what the list says is the daemon's count, before anything is written.
    let stands = standing(&rig, "walls").await;
    assert_eq!((&stands["connected"], &stands["working"]), (&Value::Null, &json!(began)), "{stands}");
    let working = said(&rig, mark, "agent.slot.working", "walls").await;
    assert_eq!((&working.data["since"], &working.data["project"]), (&json!(began), &json!("shop")));
    assert_eq!(working.source.actor.as_deref(), Some("agent:walls"));
    assert!(working.data.get("left").is_none(), "{:?}", working.data);

    // Asking more, as long as it asks within the time, is the same work: nothing more is written.
    on(&clock, ACTIVE_FOR - 60_000);
    let last = clock.now_ms();
    assert_eq!(rig.call(Method::GET, "/api/inbox", Some(&walls), None).await.0, StatusCode::OK);
    on(&clock, ACTIVE_FOR - 1);
    let stands = standing(&rig, "walls").await;
    assert_eq!(stands["working"], json!(last), "still at work a moment short of the time: {stands}");
    assert_eq!(every(&rig, "agent.slot.working", "walls").await.len(), 1);
    assert!(every(&rig, "agent.slot.away", "walls").await.is_empty());

    // The time gone by since its last request with nothing asked: away, as having left with that request.
    on(&clock, 1);
    let away = said(&rig, mark, "agent.slot.away", "walls").await;
    assert_eq!(
        (&away.data["since"], &away.data["left"], &away.data["worked"]),
        (&json!(began), &json!(last), &json!(true)),
        "{:?}",
        away.data
    );
    let stands = standing(&rig, "walls").await;
    assert_eq!((&stands["working"], &stands["last_worked"]), (&Value::Null, &json!(last)), "{stands}");
    assert_eq!(stands["last_connected"], Value::Null, "it never connected: {stands}");
    assert_eq!(every(&rig, "agent.slot.away", "walls").await.len(), 1);

    // Asking again is working again, said again.
    on(&clock, 3_600_000);
    let mark = rig.mark();
    post(&rig, &walls, &shop, "And the latch.").await;
    said(&rig, mark, "agent.slot.working", "walls").await;
    assert_eq!(every(&rig, "agent.slot.working", "walls").await.len(), 2);
}

#[tokio::test]
async fn an_agent_with_a_stream_open_reads_connected_as_today_and_working_after_its_grace_only_where_it_asked_since()
 {
    let (rig, clock, shop) = clocked("api-working-stream").await;
    let walls = joined(&rig, "walls").await;
    on(&clock, 60_000);
    let (mark, since) = (rig.mark(), clock.now_ms());
    let stream = open(&rig, &walls).await;
    said(&rig, mark, "agent.slot.connected", "walls").await;
    // Opening the stream is being connected, not work; and what it asks while connected writes nothing.
    post(&rig, &walls, &shop, "Here.").await;
    let stands = standing(&rig, "walls").await;
    assert_eq!((&stands["connected"], &stands["working"]), (&json!(since), &Value::Null), "{stands}");
    assert!(every(&rig, "agent.slot.working", "walls").await.is_empty());

    // Its stream closed and its grace run out, having asked nothing since: away, as it always was.
    close(&rig, stream).await;
    on(&clock, GRACE);
    said(&rig, mark, "agent.slot.away", "walls").await;
    let stands = standing(&rig, "walls").await;
    assert_eq!((&stands["connected"], &stands["working"]), (&Value::Null, &Value::Null), "{stands}");
    assert!(every(&rig, "agent.slot.working", "walls").await.is_empty());

    // Connected again, its stream closed, and asking within the grace: working from when it left, not away.
    on(&clock, 60_000);
    let mark = rig.mark();
    let stream = open(&rig, &walls).await;
    said(&rig, mark, "agent.slot.connected", "walls").await;
    let left = clock.now_ms();
    close(&rig, stream).await;
    post(&rig, &walls, &shop, "Back in a moment.").await;
    on(&clock, GRACE);
    let working = said(&rig, mark, "agent.slot.working", "walls").await;
    assert_eq!(
        (&working.data["since"], &working.data["left"]),
        (&json!(left), &json!(left)),
        "{:?}",
        working.data
    );
    let stands = standing(&rig, "walls").await;
    assert_eq!((&stands["connected"], &stands["last_connected"]), (&Value::Null, &json!(left)), "{stands}");
    assert!(stands["working"].is_i64(), "{stands}");
    assert_eq!(every(&rig, "agent.slot.away", "walls").await.len(), 1);

    // A stream opened while it works is connected again, its work ended in the same write.
    let mark = rig.mark();
    let again = open(&rig, &walls).await;
    said(&rig, mark, "agent.slot.connected", "walls").await;
    let stands = standing(&rig, "walls").await;
    assert_eq!(stands["working"], Value::Null, "{stands}");
    assert!(stands["connected"].is_i64(), "{stands}");
    drop(again);
}

/// A stream of events opened with `token`, already answered.
async fn open(rig: &Rig, token: &str) -> reqwest::Response {
    let opened =
        crate::client().get(format!("{}/api/events", rig.url)).bearer_auth(token).send().await.unwrap();
    assert_eq!(opened.status(), StatusCode::OK);
    opened
}

/// Closes `stream`, an agent's last, and waits for the daemon to say it closed: within its grace from here.
async fn close(rig: &Rig, stream: reqwest::Response) {
    let mut live = rig.node().app.journal.live();
    drop(stream);
    soon("the last stream to be said closed", async {
        while live.recv().await.unwrap().topic != "agent.slot.closed" {}
    })
    .await;
}

#[tokio::test]
async fn agent_active_for_is_said_by_whoever_may_change_agents_never_an_external_agent_and_holds_at_once() {
    let (rig, clock, shop) = clocked("api-working-setting").await;
    let walls = joined(&rig, "walls").await;
    const PATH: &str = "/api/agents/presence/active-for";
    let usual = rig.read(PATH).await;
    assert_eq!((&usual["active_for"], &usual["usual"]), (&json!(ACTIVE_FOR), &json!(ACTIVE_FOR)), "{usual}");

    // An external agent says nothing of how long it reads as working, whatever it holds; asking is working all the same.
    let mark = rig.mark();
    let asked = Some(json!({ "active_for": "1d" }));
    let (status, refused) = rig.call(Method::PUT, PATH, Some(&walls), asked).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    // Nor is more than a day said, nor what is no duration.
    for wrong in ["2d", "soon"] {
        let (status, refused) =
            rig.call(Method::PUT, PATH, Some(&rig.token), Some(json!({ "active_for": wrong }))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}: {refused}");
    }

    post(&rig, &walls, &shop, "Hinges are on.").await;
    let began = said(&rig, mark, "agent.slot.working", "walls").await.data["since"].clone();
    on(&clock, 5 * 60_000);
    // Five minutes said while it works holds at once: it has been silent that long, and is away.
    let (status, set) =
        rig.call(Method::PUT, PATH, Some(&rig.token), Some(json!({ "active_for": "5m" }))).await;
    assert_eq!((status, &set["active_for"]), (StatusCode::OK, &json!(5 * 60_000)), "{set}");
    let away = said(&rig, mark, "agent.slot.away", "walls").await;
    assert_eq!((&away.data["left"], &away.data["worked"]), (&began, &json!(true)), "{:?}", away.data);
    let asked =
        journal::EventQuery { topics: "agent.active_for.set".into(), limit: 10, ..Default::default() };
    let changed = rig.said(asked).await;
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].data["active_for"], json!(5 * 60_000));

    // `0s`: working never, connected only by a stream.
    rig.call(Method::PUT, PATH, Some(&rig.token), Some(json!({ "active_for": "0s" }))).await;
    post(&rig, &walls, &shop, "And the latch.").await;
    let stands = standing(&rig, "walls").await;
    assert_eq!(stands["working"], Value::Null, "{stands}");
    assert_eq!(every(&rig, "agent.slot.working", "walls").await.len(), 1);
}

#[tokio::test]
async fn working_lists_age_from_the_line_change_and_end_with_the_outside_workers_assignment() {
    let (rig, clock, _) = clocked("api-working-list").await;
    rig.board("shop").await;
    let token = crate::outsideworkers::joined(&rig, "walls").await;
    let card = rig.send("/api/board/shop/items", json!({"title":"Build"})).await;
    let path = format!("/api/board/items/{}", card["id"].as_str().unwrap());
    let patch = json!({"status":"doing","assignee":"agent:walls"});
    let (status, changed) = rig.call(Method::PATCH, &path, Some(&rig.token), Some(patch)).await;
    assert_eq!(status, StatusCode::OK, "{changed}");
    rig.event("inbox.told", |e| e.data["owner"] == "agent:walls").await;
    let mark = rig.mark();
    let say = |body| rig.call(Method::POST, "/api/agent/working", Some(&token), Some(body));
    let mut events = rig.follow("agent.planned");
    let (status, answer) = say(json!({"action":"set","lines":["Read","Choosing","Write"]})).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    let event = soon("the list", events.next()).await.unwrap();
    assert_eq!(event.data["card"], card["id"]);
    let doing = json!({"action":"doing","line":2});
    let (_, begun) = say(doing.clone()).await;
    let event = soon("the second line", events.next()).await.unwrap();
    assert_eq!(event.data["tasks"][1]["state"], "doing");
    on(&clock, 38 * 60_000);
    say(doing).await;
    say(json!({"action":"done","line":1})).await;
    let plan = rig.read("/api/agents/walls/working").await["working"][0].clone();
    assert_eq!(plan["line"], "Choosing, 2 of 3");
    assert_eq!(plan["since"], begun["plan"]["since"]);
    assert_eq!(plan["stale"], true);
    assert!(plan["age"].as_str().unwrap().contains("38 minutes"));
    let route = format!("{path}/path");
    assert_eq!(rig.read(&route).await["plans"][0], plan);
    for bad in [
        json!({"action":"set","lines":vec!["a";21]}),
        json!({"action":"set","lines":["x".repeat(161)]}),
        json!({"action":"done","line":4}),
    ] {
        assert_eq!(say(bad).await.0, StatusCode::BAD_REQUEST);
    }
    assert_eq!(say(json!({"action":"clear","slot":"another"})).await.0, StatusCode::FORBIDDEN);
    assert_eq!(say(json!({"action":"clear","turn":"another"})).await.0, StatusCode::FORBIDDEN);
    for topic in ["inbox.told", "agent.turn.queued", "channel.message"] {
        let query = journal::EventQuery { topics: topic.into(), limit: 1000, ..Default::default() };
        assert!(rig.said(query).await.iter().all(|e| e.seq <= mark), "{topic}");
    }
    let (status, answer) =
        rig.call(Method::PATCH, &path, Some(&rig.token), Some(json!({"status":"review"}))).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(rig.read("/api/agents/walls/working").await["working"], json!([]));
    let ended = rig.read(&route).await["plans"][0].clone();
    assert_eq!(ended["live"], false);
    assert_eq!(ended["tasks"], plan["tasks"]);
}
