//! A reply to a comment on a record (`parent` of `POST
//! /api/records/{id}/comments`): kept under the comment it answers, in its
//! thread, oldest first, the history saying whom it replied to; whoever it
//! names is told, the line saying it was a reply and opening at it; a
//! private table's replies are read only by whoever may read the table. On
//! a card an agent named in a reply, or following the card, answers in the
//! reply's thread, and following, handing on and the rule against agents
//! asking each other in a ring hold for each thread (`kernel::talked`);
//! stopped anywhere in the asking, it answers once.

use kernel::Event;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::found::Grain;
use crate::kept::{key, person};
use crate::observed::node_with_stand_ins;
use crate::simulation::{Came, Place, Play, Scenario, simulate};

/// Notes kept private, where what is said is kept.
const NOTES: &str = r#"
blueprint: notes
permissions: [projects, records]
steps:
  notes:
    do: collection.ensure
    with:
      name: notes
      reads: private:notes
      fields: { title: { type: text, required: true } }
      history: [record.*]
"#;

/// A factory whose agents run on the stand-ins `adapters` names, with a
/// project whose board is the one that ships.
pub(crate) async fn rig(label: &str, adapters: &[(&str, &[&str])]) -> Rig {
    let adapters: Vec<(String, Vec<String>)> =
        adapters.iter().map(|(name, does)| (name.to_string(), crate::standin::argv(does))).collect();
    let rig = Rig::with(label, move |config, _| config.adapters.extend(adapters)).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    rig
}

pub(crate) async fn card(rig: &Rig) -> String {
    let made = rig.send("/api/board/shop/items", json!({ "title": "Sell mugs" })).await;
    made["id"].as_str().unwrap().to_string()
}

/// Says `words` on `record` as `token`, in reply to the comment at `parent` (as the rig hands numbers over) where
/// there is one: what the route answered.
pub(crate) async fn say_as(
    rig: &Rig,
    token: &str,
    record: &str,
    words: &str,
    parent: Option<u64>,
) -> (StatusCode, Value) {
    let mut body = json!({ "body": words });
    if let Some(parent) = parent {
        body["parent"] = json!(rig.number(parent));
    }
    rig.call(Method::POST, &format!("/api/records/{record}/comments"), Some(token), Some(body)).await
}

pub(crate) async fn say(rig: &Rig, record: &str, words: &str, parent: Option<u64>) {
    let (status, said) = say_as(rig, &rig.token, record, words, parent).await;
    assert_eq!(status, StatusCode::OK, "{said}");
}

/// What was said on `record`, oldest first, once there are `count` comments.
pub(crate) async fn said(rig: &Rig, record: &str, count: usize) -> Vec<Value> {
    loop {
        let mark = rig.mark();
        let history = rig.read(&format!("/api/records/{record}/history")).await;
        let said: Vec<Value> = history["history"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|line| line["topic"] == "record.commented")
            .cloned()
            .collect();
        if said.len() >= count {
            return said;
        }
        rig.event("collection.history", |event| event.seq > mark).await;
    }
}

pub(crate) fn seq(line: &Value) -> u64 {
    line["seq"].as_u64().unwrap()
}

/// What a line answers, by its number in its journal (what `Rig::number` tells a number the rig hands over as):
/// nothing for one that answers nothing.
pub(crate) fn parent(line: &Value) -> Option<u64> {
    line["data"]["parent"].as_u64()
}

pub(crate) fn by(line: &Value) -> &str {
    line["data"]["by"].as_str().unwrap_or_default()
}

pub(crate) fn body(line: &Value) -> &str {
    line["data"]["body"].as_str().unwrap_or_default()
}

/// How many turns `slot` has been given.
pub(crate) async fn turns_of(rig: &Rig, slot: &str) -> usize {
    let query = journal::EventQuery { topics: "agent.turn.queued".into(), limit: 1000, ..Default::default() };
    // Every journal once: kept one way, the factory's and the project's are one, and read as two each turn was
    // counted twice (card 629).
    rig.said(query).await.iter().filter(|event| event.data["slot"] == slot).count()
}

#[tokio::test]
async fn a_reply_is_kept_under_its_comment_and_read_back_in_order_with_whom_it_replied_to() {
    let rig = rig("api-replied-kept", &[]).await;
    let id = card(&rig).await;
    say(&rig, &id, "Blue or green?", None).await;
    say(&rig, &id, "Shipping is late.", None).await;
    let first = said(&rig, &id, 2).await;
    let (top, other) = (seq(&first[0]), seq(&first[1]));
    say(&rig, &id, "Blue.", Some(top)).await;
    say(&rig, &id, "Green.", Some(top)).await;
    say(&rig, &id, "By a week.", Some(other)).await;
    let lines = said(&rig, &id, 5).await;
    let thread: Vec<(&str, Option<u64>)> = lines.iter().map(|line| (body(line), parent(line))).collect();
    assert_eq!(
        thread,
        [
            ("Blue or green?", None),
            ("Shipping is late.", None),
            ("Blue.", Some(rig.number(top))),
            ("Green.", Some(rig.number(top))),
            ("By a week.", Some(rig.number(other))),
        ]
    );
    assert_eq!(lines[2]["said"], "Ada replied to Ada: Blue.", "{}", lines[2]);
    assert_eq!(
        lines[0]["said"], "Ada said: Blue or green?",
        "a comment that answers nothing is said as ever"
    );
    // What it answers has to be something said on that record.
    let (status, refused) = say_as(&rig, &rig.token, &id, "Hm.", Some(seq(&lines[4]) + 1000)).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{refused}");
    let (status, refused) = rig
        .call(
            Method::POST,
            &format!("/api/records/{id}/comments"),
            Some(&rig.token),
            Some(json!({ "body": "Hm.", "parent": "first" })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("`parent` is the number"), "{refused}");
}

#[tokio::test]
async fn somebody_named_in_a_reply_is_told_and_the_line_says_it_was_a_reply_and_opens_at_it() {
    let rig = rig("api-replied-named", &[]).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let nell = person(&rig, "Nell").await;
    let id = card(&rig).await;
    say(&rig, &id, "Blue or green?", None).await;
    let top = seq(&said(&rig, &id, 1).await[0]);
    say(&rig, &id, "@nell which do you think?", Some(top)).await;
    let reply = said(&rig, &id, 2).await[1].clone();
    let actor = nell.actor.clone();
    rig.event("inbox.told", move |event| {
        event.data["owner"] == actor.as_str() && event.data["kind"] == "commented"
    })
    .await;
    let (status, found) = rig.call(Method::GET, "/api/inbox?all=true", Some(&nell.token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    let line = found["lines"].as_array().unwrap().iter().find(|line| line["kind"] == "commented").cloned();
    let line = line.unwrap_or_else(|| panic!("she is told: {found}"));
    let on = &line["on_record"];
    assert_eq!((&on["record"], &on["body"]), (&json!(id), &json!("@nell which do you think?")));
    // It opens at the reply, and says whose comment it answers.
    assert_eq!(on["seq"], reply["seq"], "{line}");
    assert_eq!(on["replied"], "Ada", "{line}");
    assert_eq!(on["parent"].as_u64(), Some(rig.number(top)), "{line}");
}

#[tokio::test]
async fn a_private_tables_replies_are_read_and_told_only_where_the_table_is_read() {
    let rig = rig("api-replied-private", &[]).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let nell = person(&rig, "Nell").await;
    let applied = rig.send("/api/apply", json!({ "source": NOTES, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let note =
        rig.send("/api/collections/shop/notes/records", json!({ "fields": { "title": "Pricing" } })).await;
    let note = note["id"].as_str().unwrap().to_string();
    say(&rig, &note, "Prices for next year", None).await;
    let top = seq(&said(&rig, &note, 1).await[0]);
    say(&rig, &note, "@nell up by a tenth", Some(top)).await;
    let lines = said(&rig, &note, 2).await;
    assert_eq!(parent(&lines[1]), Some(rig.number(top)));
    // Something said on the card after it, naming her, is told: so the reply was come to, and told her nothing.
    let id = card(&rig).await;
    say(&rig, &id, "@nell the card", None).await;
    let actor = nell.actor.clone();
    rig.event("inbox.told", move |event| {
        event.data["owner"] == actor.as_str() && event.data["kind"] == "commented"
    })
    .await;
    let (_, found) = rig.call(Method::GET, "/api/inbox?all=true", Some(&nell.token), None).await;
    let places: Vec<&Value> = found["lines"].as_array().unwrap().iter().map(|line| &line["place"]).collect();
    assert_eq!(places, [&json!(id)], "{found}");
    // Neither she nor a key that reads records but not the table reads it, nor may reply there.
    let reads = key(&rig, &rig.token, &["records"]).await;
    for token in [&nell.token, &reads] {
        let (status, _) =
            rig.call(Method::GET, &format!("/api/records/{note}/history"), Some(token), None).await;
        assert!(status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND, "{status}");
        let (status, _) = say_as(&rig, token, &note, "me too", Some(top)).await;
        assert!(status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND, "{status}");
    }
    assert_eq!(said(&rig, &note, 2).await.len(), 2);
}

#[tokio::test]
async fn an_agent_named_in_a_reply_answers_in_that_thread_and_following_holds_for_each_thread() {
    let rig = rig(
        "api-replied-thread",
        &[("plain", &["swallow", "say", "Noted."]), ("other", &["swallow", "say", "Seen."])],
    )
    .await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "plain" , "template": "helper" })).await;
    rig.send("/api/agents", json!({ "name": "scout", "adapter": "other" , "template": "helper" })).await;
    let id = card(&rig).await;
    // Named on the card, helper answers under what asked it, and follows the card.
    say(&rig, &id, "@helper hello", None).await;
    let lines = said(&rig, &id, 2).await;
    let top = seq(&lines[0]);
    assert_eq!((by(&lines[1]), parent(&lines[1])), ("agent:helper", Some(rig.number(top))), "{lines:?}");
    assert!(lines[1]["said"].as_str().unwrap().starts_with("helper replied to Ada: Noted."), "{}", lines[1]);
    // In that thread scout is named: it answers in the thread, under the comment it begins with.
    say(&rig, &id, "@scout what do you see?", Some(top)).await;
    let lines = said(&rig, &id, 4).await;
    assert_eq!(
        (by(&lines[3]), body(&lines[3]), parent(&lines[3])),
        ("agent:scout", "Seen.", Some(rig.number(top)))
    );
    // Said in the thread naming nobody, scout answers there: the thread is scout's now.
    say(&rig, &id, "And the price?", Some(top)).await;
    let lines = said(&rig, &id, 6).await;
    assert_eq!((by(&lines[5]), parent(&lines[5])), ("agent:scout", Some(rig.number(top))), "{lines:?}");
    // Said on the card naming nobody, helper answers under it: the card is still helper's.
    say(&rig, &id, "Anything else?", None).await;
    let lines = said(&rig, &id, 8).await;
    let asked = seq(&lines[6]);
    assert_eq!((by(&lines[7]), parent(&lines[7])), ("agent:helper", Some(rig.number(asked))), "{lines:?}");
    assert_eq!((turns_of(&rig, "helper").await, turns_of(&rig, "scout").await), (2, 2));
    let following = rig.read(&format!("/api/board/items/{id}/talking")).await;
    assert_eq!(following["following"], json!(["helper"]), "the card's own conversation: {following}");
}

#[tokio::test]
async fn two_agents_that_name_each_other_in_a_thread_are_each_asked_once_there() {
    let rig = rig(
        "api-replied-ring",
        &[
            ("one", &["swallow", "say", "@scout over to you."]),
            ("two", &["swallow", "say", "@helper back to you."]),
        ],
    )
    .await;
    for (name, adapter) in [("helper", "one"), ("scout", "two")] {
        rig.send("/api/agents", json!({ "name": name, "adapter": adapter , "template": "helper" })).await;
    }
    let id = card(&rig).await;
    say(&rig, &id, "The plan for mugs.", None).await;
    let top = seq(&said(&rig, &id, 1).await[0]);
    say(&rig, &id, "@helper start, please", Some(top)).await;
    let lines = said(&rig, &id, 4).await;
    let spoken: Vec<(&str, Option<u64>)> = lines.iter().map(|line| (by(line), parent(line))).collect();
    assert_eq!(
        &spoken[2..],
        [("agent:helper", Some(rig.number(top))), ("agent:scout", Some(rig.number(top)))],
        "{lines:?}"
    );
    // Something said after it is heard after the scout's answer: the helper was not asked by it.
    say(&rig, &id, "Seen, thanks.", None).await;
    said(&rig, &id, 5).await;
    assert_eq!((turns_of(&rig, "helper").await, turns_of(&rig, "scout").await), (1, 1));
}

/// The card's first comment, and what a person replies to it, to the agent.
const TOP: &str = "The plan for mugs.";
const ASKED: &str = "@helper what is left here?";

/// A person replies to a comment on a card naming an agent, which answers in the thread.
#[derive(Clone)]
struct Replied;

impl Scenario for Replied {
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-replied").await;
        rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
        rig.send("/api/agents", json!({ "name": "helper", "adapter": "critic", "template": "helper" })).await;
        let id = card(&rig).await;
        say(&rig, &id, TOP, None).await;
        said(&rig, &id, 1).await;
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("card", id);
        play
    }

    /// Looking first, as a person does: what they said as the daemon went is there.
    async fn act(&self, _: usize, play: &mut Play) {
        let id = play.note("card").to_string();
        let lines = comments(play, &id).await;
        if !lines.iter().any(|line| body(line) == ASKED) {
            let top = lines.iter().find(|line| body(line) == TOP).map(seq);
            say(&play.rig, &id, ASKED, top).await
        }
    }

    fn heard(&self, _: usize, _: &Play, event: &Event) -> bool {
        event.topic == "record.commented" && event.data["by"] == "agent:helper"
    }

    async fn came_to(&self, play: &Play) -> Came {
        let id = play.note("card").to_string();
        let lines = comments(play, &id).await;
        let top = lines.first().map(|line| play.rig.number(seq(line)));
        // Who said what, and whether it is in the first comment's thread.
        let said: Vec<Value> = lines
            .iter()
            .map(|line| {
                let who = if by(line).starts_with("user:") { "a person" } else { by(line) };
                json!([who, body(line), parent(line).is_some() && parent(line) == top])
            })
            .collect();
        Came::default().with("said", json!(said))
    }
}

/// What was said on the card, as its history keeps it.
async fn comments(play: &Play, card: &str) -> Vec<Value> {
    let history = play.rig.read(&format!("/api/records/{card}/history")).await;
    let lines = history["history"].as_array().into_iter().flatten();
    lines.filter(|line| line["topic"] == "record.commented").cloned().collect()
}

/// As the reply is said, as the agent's turn is queued, begun and ended,
/// as its answer is said, and as each line of the card's history is written.
fn in_the_asking(place: &Place) -> bool {
    matches!(place.topic.as_str(), "record.commented" | "collection.history")
        || place.topic.starts_with("agent.turn.")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_agent_named_in_a_reply_answers_once_in_its_thread_wherever_the_daemon_is_stopped_in_the_asking() {
    let found =
        simulate("an agent named in a reply", Replied, Grain::asked_or(Grain::Where(in_the_asking))).await;
    found.holds();
}
