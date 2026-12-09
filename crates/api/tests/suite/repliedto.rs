//! A reply goes to whoever it replies to (card 1169): a person or an agent
//! whose message or comment is replied to (in a channel's thread or by
//! `reply_to`, under a comment of a record by `parent`) is told as if the
//! reply named them, by the same rules as a name: a person in their box,
//! an agent the factory does not start by a line in its box, one it starts
//! by a turn, credited to the person replying; never whoever replies to
//! themselves, never where they may not read where it was said, and once
//! where the reply names them too.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{person, say};
use crate::replied::{by, card, rig, said, say_as, seq, turns_of};

/// A channel `token` makes: its id.
async fn channel(rig: &Rig, token: &str, asked: Value) -> String {
    let (status, made) = rig.call(Method::POST, "/api/channels", Some(token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    made["id"].as_str().unwrap().to_string()
}

/// What was said of channels and boxes since `mark`, in order: what else the factory goes on doing meanwhile
/// (the board's runs it was applied with) is no part of it.
async fn since(rig: &Rig, mark: u64) -> Vec<String> {
    let query = journal::EventQuery {
        topics: "channel.*,inbox.*".into(),
        after: mark,
        limit: 10_000,
        ..Default::default()
    };
    rig.said(query).await.into_iter().map(|event| event.topic).collect()
}

/// Every line of `token`'s at `path` (`/api/notices` or `/api/inbox`), put away or not.
async fn lines(rig: &Rig, token: &str, path: &str) -> Vec<Value> {
    let (status, found) = rig.call(Method::GET, &format!("{path}?all=true"), Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{found}");
    found["lines"].as_array().unwrap().clone()
}

/// What each line is about and why it is there.
fn told(lines: &[Value]) -> Vec<(String, String)> {
    let text = |line: &Value, key: &str| line[key].as_str().unwrap_or_default().to_string();
    lines.iter().map(|line| (text(line, "about"), text(line, "why"))).collect()
}

/// Says `words` on `record` as `token`, replying to the comment at `parent`: it is to go well.
async fn reply(rig: &Rig, token: &str, record: &str, words: &str, parent: u64) {
    let (status, answer) = say_as(rig, token, record, words, Some(parent)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
}

/// Waits for `owner` to be told of something after `mark`.
async fn told_after(rig: &Rig, owner: &str, mark: u64) {
    let owner = owner.to_string();
    rig.event("inbox.told", move |event| event.seq > mark && event.data["owner"] == owner.as_str()).await;
}

#[tokio::test]
async fn a_person_replied_to_in_a_thread_is_told_as_if_named_once_and_never_of_their_own_reply() {
    let rig = rig("api-repliedto-thread", &[]).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    let general = channel(&rig, &mira.token, json!({ "name": "general" })).await;
    let top = say(&rig, &mira.token, &general, json!({ "body": "The quince is in." })).await;

    // Nell answers in its thread naming nobody: Mira is told, as if named, and the line says it was a reply.
    let mark = rig.mark();
    let ripe = say(&rig, &nell.token, &general, json!({ "body": "Ripe yet?", "thread": top })).await;
    // She comes into the channel by saying it, in the same write.
    assert_eq!(since(&rig, mark).await, ["channel.joined", "channel.message", "inbox.told"]);
    let mira_told = lines(&rig, &mira.token, "/api/notices").await;
    assert_eq!(told(&mira_told), [(ripe.clone(), "replied".to_string())], "{mira_told:?}");
    assert_eq!((&mira_told[0]["kind"], &mira_told[0]["from"]), (&json!("named"), &json!(nell.actor)));

    // Mira in her own thread is told nothing of her own words; answering Nell's (`reply_to`), Nell is told.
    let mark = rig.mark();
    say(&rig, &mira.token, &general, json!({ "body": "Nearly.", "thread": top })).await;
    assert_eq!(since(&rig, mark).await, ["channel.message"]);
    let taste =
        say(&rig, &mira.token, &general, json!({ "body": "Taste one.", "thread": top, "reply_to": ripe }))
            .await;
    let nell_told = lines(&rig, &nell.token, "/api/notices").await;
    assert_eq!(told(&nell_told), [(taste, "replied".to_string())], "{nell_told:?}");

    // A reply that names her too tells her once, as named.
    let mark = rig.mark();
    let done = say(&rig, &nell.token, &general, json!({ "body": "@mira done.", "thread": top })).await;
    assert_eq!(since(&rig, mark).await, ["channel.message", "inbox.told"]);
    let mira_told = lines(&rig, &mira.token, "/api/notices").await;
    let of_done: Vec<_> = told(&mira_told).into_iter().filter(|(about, _)| *about == done).collect();
    assert_eq!(of_done, [(done.clone(), "named".to_string())], "{mira_told:?}");

    // Turned off for her, a reply tells her nothing; a name still does.
    let (status, chosen) = rig
        .call(Method::PUT, "/api/notices/chosen/replied", Some(&mira.token), Some(json!({ "told": false })))
        .await;
    assert_eq!(status, StatusCode::OK, "{chosen}");
    let mark = rig.mark();
    say(&rig, &nell.token, &general, json!({ "body": "Sweet.", "thread": top })).await;
    assert_eq!(since(&rig, mark).await, ["channel.message"]);
}

#[tokio::test]
async fn a_person_replied_to_in_a_channel_they_no_longer_read_is_not_told() {
    let rig = rig("api-repliedto-kept", &[]).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    let kept = channel(&rig, &mira.token, json!({ "name": "Quince review", "kept": true })).await;
    let path = format!("/api/channels/{kept}/members");
    let (status, added) =
        rig.call(Method::POST, &path, Some(&mira.token), Some(json!({ "actor": nell.actor }))).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    let top = say(&rig, &nell.token, &kept, json!({ "body": "The ledger is short." })).await;
    let (status, left) =
        rig.call(Method::POST, &format!("/api/channels/{kept}/leave"), Some(&nell.token), None).await;
    assert_eq!(status, StatusCode::OK, "{left}");
    let mark = rig.mark();
    say(&rig, &mira.token, &kept, json!({ "body": "By how much?", "thread": top })).await;
    assert_eq!(since(&rig, mark).await, ["channel.message"], "Nell reads it no more, and is told nothing");
    assert!(lines(&rig, &nell.token, "/api/notices").await.is_empty());
}

#[tokio::test]
async fn a_person_replied_to_on_a_card_finds_it_in_their_inbox_once_where_also_named() {
    let rig = rig("api-repliedto-card", &[]).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let nell = person(&rig, "Nell").await;
    let id = card(&rig).await;
    let (status, said_by_nell) = say_as(&rig, &nell.token, &id, "Blue or green?", None).await;
    assert_eq!(status, StatusCode::OK, "{said_by_nell}");
    let top = seq(&said(&rig, &id, 1).await[0]);

    // The owner replies naming nobody: Nell is told, the line saying whose comment it answers.
    let mark = rig.mark();
    reply(&rig, &rig.token, &id, "Green.", top).await;
    told_after(&rig, &nell.actor, mark).await;
    let boxed = lines(&rig, &nell.token, "/api/inbox").await;
    assert_eq!(boxed.len(), 1, "{boxed:?}");
    let line = &boxed[0];
    assert_eq!(
        (&line["kind"], &line["why"], &line["place"]),
        (&json!("commented"), &json!("replied"), &json!(id))
    );
    assert_eq!(
        (&line["on_record"]["body"], &line["on_record"]["replied"]),
        (&json!("Green."), &json!("Nell"))
    );

    // Naming her too, she is told once, as named.
    let mark = rig.mark();
    reply(&rig, &rig.token, &id, "@nell or blue?", top).await;
    told_after(&rig, &nell.actor, mark).await;
    let boxed = lines(&rig, &nell.token, "/api/inbox").await;
    let whys: Vec<&str> = boxed.iter().map(|line| line["why"].as_str().unwrap()).collect();
    assert_eq!(whys, ["named", "replied"], "{boxed:?}");
    // Her own reply under her own comment tells her nothing: the owner's next name is the next she has.
    reply(&rig, &nell.token, &id, "Blue, then.", top).await;
    let mark = rig.mark();
    say_as(&rig, &rig.token, &id, "@nell noted", None).await;
    told_after(&rig, &nell.actor, mark).await;
    assert_eq!(lines(&rig, &nell.token, "/api/inbox").await.len(), 3);
}

#[tokio::test]
async fn an_external_agent_replied_to_on_a_card_with_no_name_finds_a_line_in_its_box() {
    let rig = rig("api-repliedto-outside", &[]).await;
    let asked = json!({ "name": "walls", "project": "shop", "template": "helper" });
    let invited = rig.send("/api/agent/invite", asked).await;
    let joined = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(joined)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    let walls = joined["token"].as_str().unwrap().to_string();
    let id = card(&rig).await;
    let (status, commented) = say_as(&rig, &walls, &id, "The hinges are on.", None).await;
    assert_eq!(status, StatusCode::OK, "{commented}");
    let top = seq(&said(&rig, &id, 1).await[0]);
    let mark = rig.mark();
    reply(&rig, &rig.token, &id, "And the latch?", top).await;
    told_after(&rig, "agent:walls", mark).await;
    let boxed = lines(&rig, &walls, "/api/inbox").await;
    let line = boxed.iter().find(|line| line["kind"] == "commented").unwrap_or_else(|| panic!("{boxed:?}"));
    assert_eq!((&line["why"], &line["place"]), (&json!("replied"), &json!(id)), "{line}");
    assert!(line["from"].as_str().unwrap().starts_with("user:"), "from the owner, who replied: {line}");
}

#[tokio::test]
async fn an_agent_replied_to_on_a_card_with_no_name_answers_as_if_named_and_once_where_also_named() {
    let rig = rig("api-repliedto-agent", &[("plain", &["swallow", "say", "Noted."])]).await;
    // Agents follow nothing on this board: one answers where it is named, and now where it is replied to.
    let set = json!({ "blueprint": "std/cards", "project": "shop", "params": { "project": "shop", "follows": "off" }, "wait": true });
    rig.send("/api/apply", set).await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "plain", "template": "helper" })).await;
    let id = card(&rig).await;
    say_as(&rig, &rig.token, &id, "@helper hello", None).await;
    let lines = said(&rig, &id, 2).await;
    assert_eq!(by(&lines[1]), "agent:helper", "{lines:?}");
    let answer = seq(&lines[1]);
    reply(&rig, &rig.token, &id, "And the price?", answer).await;
    let lines = said(&rig, &id, 4).await;
    assert_eq!(by(&lines[3]), "agent:helper", "replied to, it answers: {lines:?}");
    reply(&rig, &rig.token, &id, "@helper and the colour?", answer).await;
    let lines = said(&rig, &id, 6).await;
    assert_eq!(by(&lines[5]), "agent:helper", "{lines:?}");
    assert_eq!(turns_of(&rig, "helper").await, 3, "asked once by each, named or not");
}

#[tokio::test]
async fn a_person_replying_in_a_channel_to_an_agents_answer_asks_it_as_if_named_once() {
    let rig = rig(
        "api-repliedto-channel",
        &[("plain", &["swallow", "say", "Noted."]), ("other", &["swallow", "say", "Seen."])],
    )
    .await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "plain", "template": "helper" })).await;
    rig.send("/api/agents", json!({ "name": "scout", "adapter": "other", "template": "helper" })).await;
    let general = channel(&rig, &rig.token, json!({ "name": "general" })).await;
    let answered = |slot: &'static str, mark: u64| {
        move |event: &kernel::Event| {
            event.seq > mark && event.data["author"] == format!("agent:{slot}").as_str()
        }
    };
    let mark = rig.mark();
    say(&rig, &rig.token, &general, json!({ "body": "@helper hello" })).await;
    let answer = rig.event("channel.message", answered("helper", mark)).await;
    let answer = answer.data["id"].as_str().unwrap().to_string();
    // In its answer's thread the owner names scout: helper, whose answer it is, is asked too.
    let mark = rig.mark();
    say(&rig, &rig.token, &general, json!({ "body": "@scout what do you see?", "thread": answer })).await;
    rig.event("channel.message", answered("scout", mark)).await;
    rig.event("channel.message", answered("helper", mark)).await;
    // Named and replied to, helper is asked once.
    let mark = rig.mark();
    say(&rig, &rig.token, &general, json!({ "body": "@helper and you?", "thread": answer })).await;
    rig.event("channel.message", answered("helper", mark)).await;
    assert_eq!((turns_of(&rig, "helper").await, turns_of(&rig, "scout").await), (3, 1));
}
