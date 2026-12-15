//! What is said to whoever names an external agent while it is away (`agents::away`; card 1156, E4 of
//! `docs/design/external-agents.md`): the channel's speaker, its project's conductor or the factory's bot in a channel
//! of no project, says so in the message's thread, once a thread for each time it is away, naming it without an `@`;
//! nothing where it is connected, where it may not read the channel, in a conversation it is in, for what the factory
//! said itself (an ask's answer), or for a message said before the daemon began.

use std::sync::Arc;

use kernel::{Clock, ManualClock};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::analysed::on;
use crate::{Rig, soon};

/// What an external agent here holds: its box, the channels and reading the board, where what names it is said.
const READS: &[&str] = &["inbox", "channels", "board:read", "records:read"];

/// What every note says of the agent, after its name.
const NOTE: &str = " is an external agent and ";

/// A factory whose clock the test moves, owned by Ada, with a project `shop` and its channel: that channel's id.
async fn clocked(label: &str) -> (Rig, ManualClock, String) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig = Rig::owned(Rig::with(label, |config, _| config.clock = Some(Arc::new(moved))).await).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let shop = rig.send("/api/channels", json!({ "name": "shop", "project": "shop" })).await;
    (rig, clock, shop["id"].as_str().unwrap().to_string())
}

/// `name`, invited by Ada holding `scopes`, listed with `shop`, and joined: its token.
async fn joined(rig: &Rig, name: &str, scopes: &[&str]) -> String {
    let asked = json!({ "name": name, "project": "shop", "scopes": scopes });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let handed = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(handed)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

/// Says `body` in `channel` as whoever holds `token`, under `thread` where one is said: the message.
async fn say(rig: &Rig, token: &str, channel: &str, body: &str, thread: Option<&str>) -> Value {
    let path = format!("/api/channels/{channel}/messages");
    let asked = json!({ "body": body, "thread": thread });
    let (status, said) = rig.call(Method::POST, &path, Some(token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said
}

/// The id of a message.
fn id(message: &Value) -> String {
    message["id"].as_str().unwrap().to_string()
}

/// Whether a message is an away note.
fn is_note(data: &Value) -> bool {
    data["body"].as_str().is_some_and(|body| body.contains(NOTE))
}

/// Waits for the note said under the thread `root` after `mark`: what the event says of it.
async fn noted(rig: &Rig, mark: u64, root: &str) -> Arc<kernel::Event> {
    let mut follow = rig.follow_after(mark, "channel.message");
    soon(&format!("the away note in the thread of {root}"), async {
        loop {
            let event = follow.next().await.unwrap();
            if event.data["thread"] == root && is_note(&event.data) {
                return event;
            }
        }
    })
    .await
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

/// Every away note said, of every channel, in the order they were said.
async fn notes(rig: &Rig) -> Vec<kernel::Event> {
    let every = journal::EventQuery { topics: "channel.message".into(), limit: 10_000, ..Default::default() };
    rig.said(every).await.into_iter().filter(|event| is_note(&event.data)).collect()
}

/// The notes said under the thread `root`.
async fn notes_in(rig: &Rig, root: &str) -> Vec<kernel::Event> {
    notes(rig).await.into_iter().filter(|event| event.data["thread"] == root).collect()
}

/// A stream of events opened with `token`, already answered, and `name` said connected.
async fn connect(rig: &Rig, token: &str, name: &str) -> reqwest::Response {
    let mark = rig.mark();
    let opened =
        crate::client().get(format!("{}/api/events", rig.url)).bearer_auth(token).send().await.unwrap();
    assert_eq!(opened.status(), StatusCode::OK);
    slot_said(rig, mark, "agent.slot.connected", name).await;
    opened
}

/// Waits for `name` to be said connected or away (`topic`) after `mark`.
async fn slot_said(rig: &Rig, mark: u64, topic: &str, name: &str) {
    let mut follow = rig.follow_after(mark, topic);
    soon(&format!("{name} on `{topic}`"), async {
        while follow.next().await.unwrap().data["slot"] != name {}
    })
    .await;
}

/// Closes a stream that is `name`'s last, lets its grace run out once the daemon says it closed, and waits for it to
/// be said away: where it asked anything lately, it is working once its grace runs out (card 1490), and away once the
/// factory's `agent.active_for` has gone by with nothing more asked.
pub(crate) async fn leave(rig: &Rig, clock: &ManualClock, stream: reqwest::Response, name: &str) {
    let (mark, mut live) = (rig.mark(), rig.node().app.journal.live());
    drop(stream);
    soon(&format!("{name}'s last stream to be said closed"), async {
        while !(live.recv().await.unwrap().topic == "agent.slot.closed") {}
    })
    .await;
    on(clock, 10_000);
    let then = soon(&format!("{name} to be said away or working"), async {
        loop {
            let event = live.recv().await.unwrap();
            let topic = event.topic.as_str();
            if (topic == "agent.slot.away" || topic == "agent.slot.working") && event.data["slot"] == name {
                return topic.to_string();
            }
        }
    })
    .await;
    if then == "agent.slot.working" {
        on(clock, ACTIVE_FOR);
    }
    slot_said(rig, mark, "agent.slot.away", name).await;
}

/// The usual `agent.active_for`, in milliseconds: how long an external agent that asked anything reads as working.
pub(crate) const ACTIVE_FOR: i64 = 15 * 60_000;

#[tokio::test]
async fn naming_an_away_agent_in_a_projects_channel_has_its_conductor_say_so_once_in_that_thread() {
    let (rig, clock, shop) = clocked("api-awaynote-project").await;
    let walls = joined(&rig, "walls", READS).await;
    let stream = connect(&rig, &walls, "walls").await;
    leave(&rig, &clock, stream, "walls").await;

    on(&clock, 3 * 3_600_000);
    let mark = rig.mark();
    let asked = id(&say(&rig, &rig.token, &shop, "@walls is the gate hung?", None).await);
    let note = noted(&rig, mark, &asked).await;
    // Under the message, starting its thread, by the project's conductor, with when the agent was last there.
    assert_eq!(note.data["author"], "conductor:shop", "{:?}", note.data);
    assert_eq!(
        note.data["body"],
        "walls is an external agent and is away (last connected 3 hours ago): nothing answers for it until it \
         connects again, and it sees this then"
    );
    // And it was told the message, as before.
    told(&rig, mark, "agent:walls", &asked).await;
    // Once: said in that thread, and nowhere else.
    let marker = id(&say(&rig, &rig.token, &shop, "@walls and the latch?", None).await);
    noted(&rig, mark, &marker).await;
    assert_eq!(notes_in(&rig, &asked).await.len(), 1);
    assert_eq!(notes(&rig).await.len(), 2);
}

#[tokio::test]
async fn naming_it_again_in_the_same_thread_says_nothing_more_and_in_another_thread_says_it_there() {
    let (rig, clock, shop) = clocked("api-awaynote-again").await;
    let walls = joined(&rig, "walls", READS).await;
    let stream = connect(&rig, &walls, "walls").await;
    leave(&rig, &clock, stream, "walls").await;
    on(&clock, 600_000);

    let mark = rig.mark();
    let root = id(&say(&rig, &rig.token, &shop, "@walls is the gate hung?", None).await);
    noted(&rig, mark, &root).await;
    // Named again in that thread, by a reply that names it, and by the message it hangs from read as the thread.
    let again = id(&say(&rig, &rig.token, &shop, "@walls still there?", Some(&root)).await);
    // In another thread, the note is said there: and since what is heard is heard in order, the reply above had
    // been heard before it.
    let mark = rig.mark();
    let other = id(&say(&rig, &rig.token, &shop, "@walls and the latch?", None).await);
    noted(&rig, mark, &other).await;
    told(&rig, 0, "agent:walls", &again).await;
    let here = notes_in(&rig, &root).await;
    assert_eq!(here.len(), 1, "{here:?}");
    assert_eq!(notes_in(&rig, &other).await.len(), 1);
    // Each keyed by the same time away, under its own thread.
    let (said, there) = (&here[0].data["said_by"], &notes_in(&rig, &other).await[0].data["said_by"]);
    assert_eq!(said["run"], there["run"], "{said} {there}");
    assert_eq!((&said["step"], &there["step"]), (&json!(root), &json!(other)));
}

#[tokio::test]
async fn naming_a_connected_agent_says_nothing() {
    let (rig, clock, shop) = clocked("api-awaynote-connected").await;
    let walls = joined(&rig, "walls", READS).await;
    let stream = connect(&rig, &walls, "walls").await;

    let mark = rig.mark();
    let asked = id(&say(&rig, &rig.token, &shop, "@walls is the gate hung?", None).await);
    told(&rig, mark, "agent:walls", &asked).await;
    // Away now, a minute on: what names it from here is answered so, and what named it while it was there had
    // nothing, whenever the listener came to it.
    on(&clock, 60_000);
    leave(&rig, &clock, stream, "walls").await;
    let mark = rig.mark();
    let after = id(&say(&rig, &rig.token, &shop, "@walls and the latch?", None).await);
    noted(&rig, mark, &after).await;
    assert!(notes_in(&rig, &asked).await.is_empty());
    assert_eq!(notes(&rig).await.len(), 1);
}

#[tokio::test]
async fn in_a_channel_of_no_project_the_factorys_bot_says_it() {
    let (rig, _, _) = clocked("api-awaynote-bot").await;
    joined(&rig, "walls", READS).await;
    let yard = rig.send("/api/channels", json!({ "name": "yard" })).await;
    let yard = yard["id"].as_str().unwrap().to_string();

    let mark = rig.mark();
    let asked = id(&say(&rig, &rig.token, &yard, "@walls is the gate hung?", None).await);
    let note = noted(&rig, mark, &asked).await;
    let author = note.data["author"].as_str().unwrap();
    assert!(author.starts_with("bot:"), "the factory's bot says it, not {author}");
    assert_eq!(note.data["channel"], json!(yard));
}

#[tokio::test]
async fn a_message_said_before_the_daemon_began_and_heard_after_a_start_gets_no_note() {
    let (mut rig, clock, shop) = clocked("api-awaynote-start").await;
    joined(&rig, "walls", READS).await;
    // Stopped as the message is written and said, before anything has heard it.
    let journal = rig.node().app.journal.clone();
    journal.shut_after(|event| {
        event.topic == "channel.message" && event.data["body"] == "@walls is the gate hung?"
    });
    let path = format!("/api/channels/{shop}/messages");
    let asked = json!({ "body": "@walls is the gate hung?" });
    tokio::select! {
        _ = rig.call(Method::POST, &path, Some(&rig.token), Some(asked)) => {}
        () = journal.shut() => {}
    }
    rig.shut("as the message that names it is said").await;
    on(&clock, 60_000);
    rig.restart().await;

    // Heard after the start: told, and with no note, since whether it was connected then is not known here.
    let said = rig.said(journal::EventQuery { topics: "channel.message".into(), ..Default::default() }).await;
    let root =
        said.iter().find(|event| event.data["body"] == "@walls is the gate hung?").expect("it was said");
    let root = root.data["id"].as_str().unwrap().to_string();
    told(&rig, 0, "agent:walls", &root).await;
    // Named again in its thread now, the note is said, after that message: the first had none.
    let mark = rig.mark();
    let again = id(&say(&rig, &rig.token, &shop, "@walls still there?", Some(&root)).await);
    let note = noted(&rig, mark, &root).await;
    let again = said_at(&rig, &again).await;
    assert!(note.seq > again, "the note is the second message's");
    assert_eq!(notes_in(&rig, &root).await.len(), 1);
}

/// The `seq` of the `channel.message` that said the message `id`.
async fn said_at(rig: &Rig, id: &str) -> u64 {
    let every = journal::EventQuery { topics: "channel.message".into(), limit: 10_000, ..Default::default() };
    let said = rig.said(every).await;
    said.iter().find(|event| event.data["id"] == id).map(|event| event.seq).expect("it was said")
}

#[tokio::test]
async fn naming_an_agent_that_never_connected_twice_in_one_thread_says_so_once() {
    let (rig, _, shop) = clocked("api-awaynote-never").await;
    joined(&rig, "walls", READS).await;

    let mark = rig.mark();
    let root = id(&say(&rig, &rig.token, &shop, "@walls is the gate hung?", None).await);
    let note = noted(&rig, mark, &root).await;
    assert_eq!(
        note.data["body"],
        "walls is an external agent and has not connected yet: nothing answers for it until it connects, and it \
         sees this then"
    );
    assert_eq!(note.data["said_by"]["run"], "away:walls:never", "{:?}", note.data);
    say(&rig, &rig.token, &shop, "@walls are you there?", Some(&root)).await;
    let mark = rig.mark();
    let other = id(&say(&rig, &rig.token, &shop, "@walls and the latch?", None).await);
    noted(&rig, mark, &other).await;
    assert_eq!(notes_in(&rig, &root).await.len(), 1);
}

#[tokio::test]
async fn after_a_stop_with_no_word_the_note_is_keyed_by_when_it_connected_and_is_said_in_a_thread_that_had_the_never_note()
 {
    let (mut rig, clock, shop) = clocked("api-awaynote-crash").await;
    let walls = joined(&rig, "walls", READS).await;
    let mark = rig.mark();
    let root = id(&say(&rig, &rig.token, &shop, "@walls is the gate hung?", None).await);
    let never = noted(&rig, mark, &root).await;
    assert_eq!(never.data["said_by"]["run"], "away:walls:never");

    // Connected, and the daemon goes where it is: nothing says it left.
    on(&clock, 60_000);
    let since = clock.now_ms();
    let stream = connect(&rig, &walls, "walls").await;
    rig.node().app.journal.shut_now();
    rig.shut("now, with an external agent connected").await;
    on(&clock, 2 * 3_600_000);
    rig.restart().await;
    drop(stream);

    let mark = rig.mark();
    say(&rig, &rig.token, &shop, "@walls still there?", Some(&root)).await;
    let note = noted(&rig, mark, &root).await;
    assert_eq!(note.data["said_by"]["run"], json!(format!("away:walls:{since}")), "{:?}", note.data);
    assert_eq!(
        note.data["body"],
        "walls is an external agent and is away (last connected 2 hours ago, until the factory stopped): nothing \
         answers for it until it connects again, and it sees this then"
    );
    assert_eq!(notes_in(&rig, &root).await.len(), 2);
}

#[tokio::test]
async fn naming_it_in_a_conversation_it_is_in_posts_no_note() {
    let (rig, _, shop) = clocked("api-awaynote-conversation").await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    joined(&rig, "walls", READS).await;
    let to = json!({ "to": ["walls"], "subject": "The quay", "text": "@walls who mends it?" });
    let (status, written) =
        rig.call(Method::POST, "/api/inbox/conversations", Some(&rig.token), Some(to)).await;
    assert_eq!(status, StatusCode::OK, "{written}");
    let first = id(&written["message"]);
    // Its line of the conversation is what tells it, raised by what is said there.
    told(&rig, 0, "agent:walls", written["channel"]["id"].as_str().unwrap()).await;

    let mark = rig.mark();
    let after = id(&say(&rig, &rig.token, &shop, "@walls and the latch?", None).await);
    noted(&rig, mark, &after).await;
    assert!(notes_in(&rig, &first).await.is_empty());
    assert_eq!(notes(&rig).await.len(), 1);
}

#[tokio::test]
async fn an_ask_decided_for_an_away_agent_is_said_in_its_thread_with_no_away_note() {
    let (rig, clock, shop) = clocked("api-awaynote-ask").await;
    rig.board("shop").await;
    let walls = joined(&rig, "walls", READS).await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Hang the gate" })).await;
    let card = id(&card);

    // Brought into the channel, it says something there, and asks from its thread for what it may not do.
    rig.send(&format!("/api/channels/{shop}/members"), json!({ "actor": "agent:walls" })).await;
    let root = id(&say(&rig, &walls, &shop, "May I call it the yard gate?", None).await);
    let asking = json!({
        "record": card, "set": { "title": "Hang the yard gate" }, "why": "its name", "channel": shop, "thread": root,
    });
    let (status, came) = rig.call(Method::POST, "/api/asked", Some(&walls), Some(asking)).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    assert_eq!(came["came"], "asked", "{came}");
    let ask = came["ask"]["ask"].as_str().unwrap().to_string();
    // Having asked, it is working (card 1490): away once the factory's `agent.active_for` goes by with nothing asked.
    let mark = rig.mark();
    on(&clock, ACTIVE_FOR);
    slot_said(&rig, mark, "agent.slot.away", "walls").await;

    // Decided by Ada while it is away: the conductor says so in its thread, naming it, which tells it.
    let mark = rig.mark();
    rig.send(&format!("/api/asked/{ask}/approve"), json!({})).await;
    let mut follow = rig.follow_after(mark, "channel.message");
    let answer = soon("the answer to the ask in its thread", async {
        loop {
            let event = follow.next().await.unwrap();
            if event.data["thread"] == root.as_str() && event.data["author"] == "conductor:shop" {
                return event;
            }
        }
    })
    .await;
    assert!(answer.data["body"].as_str().unwrap().starts_with("@walls "), "{:?}", answer.data);
    told(&rig, mark, "agent:walls", answer.data["id"].as_str().unwrap()).await;

    // Ada naming it there is answered with the note, after her message: the factory's own answer had none.
    let mark = rig.mark();
    let named = id(&say(&rig, &rig.token, &shop, "@walls it is done", Some(&root)).await);
    let note = noted(&rig, mark, &root).await;
    assert!(note.seq > said_at(&rig, &named).await);
    assert_eq!(notes_in(&rig, &root).await.len(), 1);
}

#[tokio::test]
async fn the_note_names_it_without_an_at_and_puts_nothing_in_any_box() {
    let (rig, _, shop) = clocked("api-awaynote-nobody").await;
    joined(&rig, "walls", READS).await;

    let mark = rig.mark();
    let asked = id(&say(&rig, &rig.token, &shop, "@walls is the gate hung?", None).await);
    let note = noted(&rig, mark, &asked).await;
    let body = note.data["body"].as_str().unwrap();
    assert!(body.starts_with("walls is an external agent") && !body.contains('@'), "{body}");
    assert_eq!(note.data["mentions"], json!([]));
    // A second naming elsewhere, heard after the note: in between, walls's lines are all that were told.
    let other = id(&say(&rig, &rig.token, &shop, "@walls and the latch?", None).await);
    noted(&rig, mark, &other).await;
    let told = rig.said(journal::EventQuery { topics: "inbox.told".into(), ..Default::default() }).await;
    let told: Vec<(&Value, &Value)> = told
        .iter()
        .filter(|event| event.seq > mark)
        .map(|event| (&event.data["owner"], &event.data["about"]))
        .collect();
    assert_eq!(told, [(&json!("agent:walls"), &json!(asked)), (&json!("agent:walls"), &json!(other))]);
}

#[tokio::test]
async fn nothing_is_said_where_the_agent_may_not_read_the_channel() {
    let (rig, _, shop) = clocked("api-awaynote-unread").await;
    joined(&rig, "walls", READS).await;
    // One that holds its box alone reads no channel: nothing that names it there is told it, nor said to be away.
    joined(&rig, "blind", &["inbox"]).await;

    let mark = rig.mark();
    let asked = id(&say(&rig, &rig.token, &shop, "@blind @walls is the gate hung?", None).await);
    noted(&rig, mark, &asked).await;
    let other = id(&say(&rig, &rig.token, &shop, "@blind and the latch?", None).await);
    let after = id(&say(&rig, &rig.token, &shop, "@walls and the latch?", None).await);
    noted(&rig, mark, &after).await;
    let said: Vec<String> =
        notes(&rig).await.iter().map(|note| note.data["body"].as_str().unwrap().into()).collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said.iter().all(|body| body.starts_with("walls ")), "{said:?}");
    assert!(notes_in(&rig, &other).await.is_empty());
}

#[tokio::test]
async fn naming_an_agent_working_with_no_stream_says_nothing_and_once_away_says_when_it_last_worked() {
    let (rig, clock, shop) = clocked("api-awaynote-working").await;
    let walls = joined(&rig, "walls", READS).await;
    joined(&rig, "gate", READS).await;
    rig.send(&format!("/api/channels/{shop}/members"), json!({ "actor": "agent:walls" })).await;
    on(&clock, 60_000);
    // It says something through the command line, with no stream open: it is working (card 1490).
    let mark = rig.mark();
    say(&rig, &walls, &shop, "Hinges are on.", None).await;
    slot_said(&rig, mark, "agent.slot.working", "walls").await;
    let last = clock.now_ms();

    on(&clock, 5 * 60_000);
    let mark = rig.mark();
    let asked = id(&say(&rig, &rig.token, &shop, "@walls is the gate hung?", None).await);
    told(&rig, mark, "agent:walls", &asked).await;
    // Gate, named after it and away, is said to be: walls, named first, would have been said to be before it.
    let other = id(&say(&rig, &rig.token, &shop, "@gate and the latch?", None).await);
    noted(&rig, mark, &other).await;
    assert!(notes_in(&rig, &asked).await.is_empty(), "nothing is said of an agent at work");

    // Silent for the factory's `agent.active_for` since it last asked: away, and said so with when it last worked.
    on(&clock, 10 * 60_000);
    slot_said(&rig, mark, "agent.slot.away", "walls").await;
    let mark = rig.mark();
    let after = id(&say(&rig, &rig.token, &shop, "@walls and the hinges?", None).await);
    let note = noted(&rig, mark, &after).await;
    assert_eq!(
        note.data["body"],
        json!(
            "walls is an external agent and is away (last working 15 minutes ago): nothing answers for it until it \
             connects again, and it sees this then"
        )
    );
    assert_eq!(note.data["said_by"]["run"], json!(format!("away:walls:{last}")), "{:?}", note.data);
}
