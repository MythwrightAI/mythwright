//! An external agent as the one talked to in a channel (`agents::heard`, card 1373): what a person says there naming
//! nobody is put in its box where it is the channel's one listening agent, or the agent the person was already
//! talking to in a thread, as it would be asked of an agent the factory starts; with the away note where it is away,
//! and none within its grace. It is not listened through where an agent the factory starts listens, nor where it was
//! brought in only to answer what names it.

use std::sync::Arc;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::awaynote::leave;
use crate::{Rig, soon};

/// What the external agent holds: its box and the channels.
const READS: &[&str] = &["inbox", "channels"];

/// A factory whose clock the test moves, with a project `shop` and its channel, in which no agent the factory starts
/// is (`set_up: false`), and a program that says back what it is told: the channel's id.
async fn clocked(label: &str) -> (Rig, ManualClock, String) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::with(label, |config, _| {
        config.clock = Some(Arc::new(moved));
        config.adapters.push(("echo".into(), crate::standin::argv(&["swallow", "say", "Heard."])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let shop = rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    (rig, clock, shop["id"].as_str().unwrap().to_string())
}

/// `name`, invited listed with `shop` holding [`READS`] and joined, and brought into `channel` by a person, which
/// is to listen there: its token.
async fn brought(rig: &Rig, name: &str, channel: &str) -> String {
    let asked = json!({ "name": name, "project": "shop", "scopes": READS });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let handed = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(handed)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    if !channel.is_empty() {
        rig.send(&format!("/api/channels/{channel}/members"), json!({ "actor": format!("agent:{name}") }))
            .await;
    }
    joined["token"].as_str().unwrap().to_string()
}

/// Says `body` in `channel` as whoever holds `token`, under `thread` where one is said: the message's id.
async fn say(rig: &Rig, token: &str, channel: &str, body: &str, thread: Option<&str>) -> String {
    let path = format!("/api/channels/{channel}/messages");
    let (status, said) =
        rig.call(Method::POST, &path, Some(token), Some(json!({ "body": body, "thread": thread }))).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said["id"].as_str().unwrap().to_string()
}

/// Waits for `owner`'s box to be told of the message `about` after `mark`.
async fn told(rig: &Rig, mark: u64, owner: &str, about: &str) {
    let mut follow = rig.follow_after(mark, "inbox.told");
    soon(&format!("{owner} to be told of {about}"), async {
        loop {
            let event = follow.next().await.unwrap();
            if event.data["owner"] == owner && event.data["about"] == about {
                return;
            }
        }
    })
    .await;
}

/// The lines of the box of whoever holds `token`, newest first.
async fn lines(rig: &Rig, token: &str) -> Vec<Value> {
    let (status, found) = rig.call(Method::GET, "/api/inbox?all=true", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    found["lines"].as_array().cloned().unwrap_or_default()
}

/// The line of `token`'s box about the message `about`, if there is one.
async fn line_of(rig: &Rig, token: &str, about: &str) -> Option<Value> {
    lines(rig, token).await.into_iter().find(|line| line["about"] == about)
}

/// The messages said in the thread of `root` by the channel's speaker that say an agent is away.
async fn notes_in(rig: &Rig, root: &str) -> usize {
    let every = journal::EventQuery { topics: "channel.message".into(), limit: 10_000, ..Default::default() };
    let said = rig.said(every).await;
    said.iter()
        .filter(|event| event.data["thread"] == root)
        .filter(|event| {
            event.data["body"].as_str().is_some_and(|body| body.contains(" is an external agent and "))
        })
        .count()
}

/// Waits for a message after `mark` that the speaker said in the thread of `root`.
async fn noted(rig: &Rig, mark: u64, root: &str) {
    let mut follow = rig.follow_after(mark, "channel.message");
    soon(&format!("the away note in the thread of {root}"), async {
        loop {
            let event = follow.next().await.unwrap();
            let body = event.data["body"].as_str().unwrap_or_default();
            if event.data["thread"] == root && body.contains(" is an external agent and ") {
                return;
            }
        }
    })
    .await;
}

/// Opens a stream as whoever holds `token`, and waits for `name` to be said connected.
async fn connect(rig: &Rig, token: &str, name: &str) -> reqwest::Response {
    let mut follow = rig.follow_after(rig.mark(), "agent.slot.connected");
    let opened =
        crate::client().get(format!("{}/api/events", rig.url)).bearer_auth(token).send().await.unwrap();
    assert_eq!(opened.status(), StatusCode::OK);
    soon(&format!("{name} to be connected"), async {
        while follow.next().await.unwrap().data["slot"] != name {}
    })
    .await;
    opened
}

#[tokio::test]
async fn what_a_person_says_naming_nobody_where_an_external_agent_is_the_one_listening_is_put_in_its_box() {
    let (rig, clock, shop) = clocked("api-listened-box").await;
    let walls = brought(&rig, "walls", &shop).await;

    // Never connected: told in its box, as named is, why `heard`; asked nothing; and the conductor says it is away.
    let mark = rig.mark();
    let asked = say(&rig, &rig.token, &shop, "What kind of editor do I need?", None).await;
    told(&rig, mark, "agent:walls", &asked).await;
    // The note first: reading its box is asking something, which makes it working from then on (card 1490).
    noted(&rig, mark, &asked).await;
    let line = line_of(&rig, &walls, &asked).await.expect("a line of the message");
    assert_eq!(
        (&line["kind"], &line["why"], &line["place"]),
        (&json!("named"), &json!("heard"), &json!(shop))
    );
    let turns = rig.read("/api/agents/walls/turns").await;
    assert_eq!(turns["turns"].as_array().map_or(0, Vec::len), 0, "{turns}");

    // Connected, it answers in the thread; the person's reply there naming nobody is its too, with no note.
    let stream = connect(&rig, &walls, "walls").await;
    say(&rig, &walls, &shop, "A level editor, I think. For which engine?", Some(&asked)).await;
    let mark = rig.mark();
    let reply = say(&rig, &rig.token, &shop, "Godot, for a platformer", Some(&asked)).await;
    told(&rig, mark, "agent:walls", &reply).await;
    let line = line_of(&rig, &walls, &reply).await.expect("a line of the reply");
    assert_eq!(line["why"], "heard", "{line}");
    // What it says itself is told to nobody, itself included.
    let own = say(&rig, &walls, &shop, "Noted.", None).await;
    assert!(line_of(&rig, &walls, &own).await.is_none());

    // Its last stream closed and within its grace, a new message names nobody: told, and no note, as connected.
    leave_within_grace(&rig, stream).await;
    let mark = rig.mark();
    let later = say(&rig, &rig.token, &shop, "And it needs tilemaps", None).await;
    told(&rig, mark, "agent:walls", &later).await;
    // Gone for good, what is said next gets the note in its thread, once: what it asked while connected leaves it
    // working for nothing once its grace runs out (card 1490).
    let mut away = rig.follow_after(rig.mark(), "agent.slot.away");
    on(&clock, 10_000);
    soon("walls to be said away", async { while away.next().await.unwrap().data["slot"] != "walls" {} })
        .await;
    let mark = rig.mark();
    let last = say(&rig, &rig.token, &shop, "Are you still there?", None).await;
    noted(&rig, mark, &last).await;
    assert_eq!(notes_in(&rig, &later).await, 0);
    assert_eq!(notes_in(&rig, &last).await, 1);
}

/// Closes `stream`, an agent's last, and waits for the daemon to say it closed: within its grace from here.
async fn leave_within_grace(rig: &Rig, stream: reqwest::Response) {
    let mut live = rig.node().app.journal.live();
    drop(stream);
    soon("the last stream to be said closed", async {
        while live.recv().await.unwrap().topic != "agent.slot.closed" {}
    })
    .await;
}

fn on(clock: &ManualClock, ms: i64) {
    crate::analysed::on(clock, ms);
}

#[tokio::test]
async fn an_external_agent_is_not_listened_through_where_an_agent_the_factory_starts_listens_there() {
    let (rig, clock, shop) = clocked("api-listened-started").await;
    let walls = brought(&rig, "walls", &shop).await;
    let stream = connect(&rig, &walls, "walls").await;
    rig.send(
        "/api/agents",
        json!({ "name": "helper", "adapter": "echo", "project": "shop", "channel": "shop" }),
    )
    .await;

    // The architect of a fleet stays the one asked: a turn of helper's, and nothing in walls's box.
    let mark = rig.mark();
    let asked = say(&rig, &rig.token, &shop, "Who reads this?", None).await;
    let turn =
        rig.event("agent.turn.queued", |event| event.seq > mark && event.data["slot"] == "helper").await;
    assert_eq!(turn.data["slot"], "helper");
    rig.event("agent.turn.finished", |event| event.seq > mark && event.data["slot"] == "helper").await;
    assert!(line_of(&rig, &walls, &asked).await.is_none(), "{:?}", lines(&rig, &walls).await);
    // Named, it is told as ever.
    let mark = rig.mark();
    let named = say(&rig, &rig.token, &shop, "@walls and you?", None).await;
    told(&rig, mark, "agent:walls", &named).await;
    assert_eq!(line_of(&rig, &walls, &named).await.unwrap()["why"], "named");
    leave(&rig, &clock, stream, "walls").await;
}

#[tokio::test]
async fn an_external_agent_brought_in_only_by_being_named_is_not_told_what_names_nobody() {
    let (rig, _clock, shop) = clocked("api-listened-asked").await;
    let walls = brought(&rig, "walls", "").await;
    // Named in the channel, it is brought in to answer what names it, not to listen.
    let mark = rig.mark();
    let named = say(&rig, &rig.token, &shop, "@walls is the gate hung?", None).await;
    told(&rig, mark, "agent:walls", &named).await;
    let channel = rig.read(&format!("/api/channels/{shop}")).await;
    let member =
        channel["members"].as_array().unwrap().iter().find(|one| one["actor"] == "agent:walls").cloned();
    assert_eq!(member.expect("brought in")["listens"], false, "{channel}");

    // What names nobody is nobody's: nothing in its box, and nothing said of it being away.
    let mark = rig.mark();
    let nobody = say(&rig, &rig.token, &shop, "Anyone?", None).await;
    let marker = say(&rig, &rig.token, &shop, "@walls one more", None).await;
    told(&rig, mark, "agent:walls", &marker).await;
    assert!(line_of(&rig, &walls, &nobody).await.is_none(), "{:?}", lines(&rig, &walls).await);
    assert_eq!(notes_in(&rig, &nobody).await, 0);
}
