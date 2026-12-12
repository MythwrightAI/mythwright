//! Reactions (card 1168): an emoji put on a message, a card's comment or a
//! page's reply by whoever may read it, counted by emoji with who put each,
//! taken back by them, said in an event heard as what it is on is heard,
//! written with its row in one write, and there after a restart.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Told, key, person, say};
use crate::removedwords::{said, seq};

async fn react(rig: &Rig, token: &str, message: &str, emoji: &str, on: bool) -> (StatusCode, Value) {
    let how = if on { Method::PUT } else { Method::DELETE };
    rig.call(how, &format!("/api/messages/{message}/reactions/{emoji}"), Some(token), None).await
}

async fn react_on(
    rig: &Rig,
    token: &str,
    record: &str,
    at: u64,
    emoji: &str,
    on: bool,
) -> (StatusCode, Value) {
    let how = if on { Method::PUT } else { Method::DELETE };
    let path = format!("/api/records/{record}/comments/{at}/reactions/{emoji}");
    rig.call(how, &path, Some(token), None).await
}

/// Each emoji on what `reactions` says, with who put it there by name: `👍 Mira, Nell`.
fn counted(reactions: &Value) -> Vec<String> {
    let all = reactions.as_array().into_iter().flatten();
    all.map(|one| {
        let by: Vec<&str> =
            one["by"].as_array().unwrap().iter().map(|who| who["name"].as_str().unwrap()).collect();
        format!("{} {}", one["emoji"].as_str().unwrap(), by.join(", "))
    })
    .collect()
}

/// The reactions on `message`, as the channel's messages read it to `token`.
async fn on_message(rig: &Rig, token: &str, channel: &str, message: &str) -> Vec<String> {
    let (status, read) =
        rig.call(Method::GET, &format!("/api/channels/{channel}/messages"), Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{read}");
    let all =
        read["messages"].as_array().or(read.as_array()).unwrap_or_else(|| panic!("messages: {read}")).clone();
    let one = all.iter().find(|one| one["id"] == message).unwrap_or_else(|| panic!("{message} in {read}"));
    counted(&one["reactions"])
}

#[tokio::test]
async fn whoever_may_read_a_message_reacts_to_it_counted_by_emoji_with_who_and_takes_it_back() {
    let mut rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(json!({ "name": "orchard" }))).await;
    let message = say(&rig, &mira.token, "orchard", json!({ "body": "the quinces are in" })).await;

    // Mira and Nell put 👍 on it, Nell a 🎉 as well, and ❤ typed either way is one reaction.
    let mut heard = Told::of(&rig, &nell.token).await;
    let before = rig.mark();
    let (status, done) = react(&rig, &mira.token, &message, "👍", true).await;
    assert_eq!((status, &done["changed"]), (StatusCode::OK, &json!(true)), "{done}");
    let told = rig.event("channel.reaction", move |event| event.seq > before).await;
    assert_eq!(
        (
            told.data["id"].as_str(),
            told.data["emoji"].as_str(),
            told.data["did"].as_str(),
            told.data["by"].as_str()
        ),
        (Some(message.as_str()), Some("👍"), Some("added"), Some(mira.actor.as_str()))
    );
    assert!(!told.data.to_string().contains("quinces"), "what it says is not said: {}", told.data);
    heard.until("channel.reaction").await;
    react(&rig, &nell.token, &message, "👍", true).await;
    react(&rig, &nell.token, &message, "🎉", true).await;
    react(&rig, &mira.token, &message, "❤", true).await;
    let (_, again) = react(&rig, &mira.token, &message, "❤\u{fe0f}", true).await;
    assert_eq!(again["changed"], false, "the same heart, however typed: {again}");
    assert_eq!(
        on_message(&rig, &nell.token, "orchard", &message).await,
        ["👍 Mira, Nell", "🎉 Nell", "❤\u{fe0f} Mira"]
    );
    let (_, listed) =
        rig.call(Method::GET, &format!("/api/messages/{message}/reactions"), Some(&nell.token), None).await;
    assert_eq!(counted(&listed["reactions"]), ["👍 Mira, Nell", "🎉 Nell", "❤\u{fe0f} Mira"]);

    // Taken back by whoever put it: once, and a second time is no change and says nothing.
    let (_, taken) = react(&rig, &mira.token, &message, "👍", false).await;
    assert_eq!(
        (&taken["changed"], counted(&taken["reactions"])),
        (&json!(true), vec!["👍 Nell".to_string(), "🎉 Nell".into(), "❤\u{fe0f} Mira".into()])
    );
    let quiet = rig.mark();
    assert_eq!(react(&rig, &mira.token, &message, "👍", false).await.1["changed"], false);
    let more = journal::EventQuery { after: quiet, topics: "channel.reaction".into(), ..Default::default() };
    assert!(rig.said(more).await.is_empty(), "nothing was said of what changed nothing");

    // What is no emoji is refused in a sentence; and nothing is put on what is no message.
    let (status, refused) = react(&rig, &mira.token, &message, "yes", true).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("one emoji"), "{refused}");
    assert_eq!(react(&rig, &mira.token, "msg_nonesuch", "👍", true).await.0, StatusCode::NOT_FOUND);

    // A key that reads channels and nothing more does not react; one given `react` alone does.
    let reads = key(&rig, &nell.token, &["channels:read"]).await;
    assert_eq!(react(&rig, &reads, &message, "👀", true).await.0, StatusCode::FORBIDDEN);
    // (Given by the owner: `react` is given to whom they choose, and a member holds what writing takes.)
    let reacts = key(&rig, &rig.token, &["channels:read", "react"]).await;
    assert_eq!(react(&rig, &reacts, &message, "👀", true).await.0, StatusCode::OK);

    // After a restart every reaction is where it was (a key named as it is, as what it says is).
    rig.restart().await;
    assert_eq!(
        on_message(&rig, &rig.token, "orchard", &message).await,
        ["👍 Nell", "🎉 Nell", "❤\u{fe0f} Mira", "👀 key"]
    );
}

#[tokio::test]
async fn a_reaction_in_a_kept_channel_is_put_and_heard_by_its_members_alone() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let (mira, nell) = (person(&rig, "Mira").await, person(&rig, "Nell").await);
    let asked = json!({ "name": "Pay review", "kept": true });
    let (status, made) = rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let id = made["id"].as_str().unwrap().to_string();
    let message = say(&rig, &mira.token, &id, json!({ "body": "the greengage figures" })).await;
    rig.call(Method::POST, "/api/channels", Some(&mira.token), Some(json!({ "name": "orchard" }))).await;

    // Nell is not in it: she neither reacts there nor hears Mira's.
    let mut theirs = Told::of(&rig, &nell.token).await;
    assert_eq!(react(&rig, &nell.token, &message, "👍", true).await.0, StatusCode::NOT_FOUND);
    assert_eq!(react(&rig, &mira.token, &message, "👍", true).await.0, StatusCode::OK);
    let open = say(&rig, &mira.token, "orchard", json!({ "body": "an open word" })).await;
    react(&rig, &mira.token, &open, "🌳", true).await;
    theirs.until("🌳").await;
    assert!(!theirs.heard.contains(&message), "Nell hears nothing of the kept channel's: {}", theirs.heard);
}

#[tokio::test]
async fn whoever_may_read_a_card_reacts_to_its_comments_and_a_pages_replies_and_an_agent_as_itself() {
    let mut rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let nell = person(&rig, "Nell").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    let card = rig.send("/api/board/shop/items", json!({ "title": "Mugs", "body": "" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": "agreed, do it" })).await;
    let comment = seq(&said(&rig, &card, 1).await[0]);

    // Nell reacts, said as the comment's change, the line saying who put each.
    let before = rig.mark();
    let (status, done) = react_on(&rig, &nell.token, &card, comment, "👍", true).await;
    assert_eq!((status, &done["changed"]), (StatusCode::OK, &json!(true)), "{done}");
    let told = rig.event("comment.reacted", move |event| event.seq > before).await;
    assert_eq!(
        (told.data["record"].as_str(), told.data["comment"].as_u64(), told.data["emoji"].as_str()),
        (Some(card.as_str()), Some(comment), Some("👍"))
    );
    assert!(!told.data.to_string().contains("agreed"), "what it says is not said: {}", told.data);
    // An agent reacts as itself, with what an agent holds.
    let asked = json!({ "name": "walls", "project": "shop", "template": "helper" });
    let invited = rig.send("/api/agent/invite", asked).await;
    let (_, joined) = rig
        .call(Method::POST, "/api/agent/join", None, Some(json!({ "invitation": invited["invitation"] })))
        .await;
    let agent = joined["token"].as_str().unwrap().to_string();
    assert_eq!(react_on(&rig, &agent, &card, comment, "👍", true).await.0, StatusCode::OK);
    assert_eq!(react_on(&rig, &agent, &card, comment, "⏳", true).await.0, StatusCode::OK);
    assert_eq!(react_on(&rig, &agent, &card, comment, "⏳", false).await.1["changed"], true);
    let line = &said(&rig, &card, 1).await[0];
    assert_eq!(counted(&line["data"]["reactions"]), ["👍 Nell, walls"], "{line}");
    assert_eq!(line["data"]["reactions"][0]["by"][1]["actor"], "agent:walls");

    // Somebody who may not read the board neither reacts nor learns the card is there.
    let none = key(&rig, &rig.token, &["channels:read", "react"]).await;
    assert_eq!(react_on(&rig, &none, &card, comment, "👀", true).await.0, StatusCode::FORBIDDEN);
    // One who reads it and holds `react` alone does; one who only reads it does not.
    let reads = key(&rig, &nell.token, &["board:read"]).await;
    assert_eq!(react_on(&rig, &reads, &card, comment, "👀", true).await.0, StatusCode::FORBIDDEN);
    let reacts = key(&rig, &rig.token, &["board:read", "react"]).await;
    assert_eq!(react_on(&rig, &reacts, &card, comment, "👀", true).await.0, StatusCode::OK);

    // A page's reply, read with the page.
    let page =
        rig.send("/api/pages", json!({ "discussion": true, "title": "Glazes", "body": "Glazes." })).await;
    let page = page["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/pages/{page}/replies"), json!({ "body": "celadon, then" })).await;
    let reply = seq(&said(&rig, &page, 1).await[0]);
    assert_eq!(react_on(&rig, &nell.token, &page, reply, "🎉", true).await.0, StatusCode::OK);
    let read = rig.read(&format!("/api/pages/{page}")).await;
    assert_eq!(counted(&read["replies"][0]["reactions"]), ["🎉 Nell"], "{read}");

    // After a restart each is where it was.
    rig.restart().await;
    let line = &said(&rig, &card, 1).await[0];
    assert_eq!(counted(&line["data"]["reactions"]), ["👍 Nell, walls", "👀 key"]);
    let read = rig.read(&format!("/api/pages/{page}")).await;
    assert_eq!(counted(&read["replies"][0]["reactions"]), ["🎉 Nell"]);
}

#[tokio::test]
async fn a_blueprint_reacts_to_a_message_as_whoever_applied_it() {
    let rig = Rig::new().await;
    rig.call(Method::POST, "/api/channels", Some(&rig.token), Some(json!({ "name": "orchard" }))).await;
    let message = say(&rig, &rig.token, "orchard", json!({ "body": "the plums are ripe" })).await;
    let reacts = format!(
        "blueprint: acknowledges\npermissions: [react, channels:read]\nsteps:\n  seen:\n    do: message.react\n    \
         with: {{ message: {message}, emoji: \"👀\" }}\n"
    );
    let applied = rig.send("/api/apply", json!({ "source": reacts, "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let (_, listed) =
        rig.call(Method::GET, &format!("/api/messages/{message}/reactions"), Some(&rig.token), None).await;
    assert_eq!(listed["reactions"][0]["emoji"], "👀", "{listed}");
    // Credited to whoever applied it, as anything a blueprint does is.
    assert_eq!(listed["reactions"][0]["by"][0]["name"], "Ada", "{listed}");
}
