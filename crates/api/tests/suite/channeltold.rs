//! What is said of a workspace's own channel is told to the workspace's members and to nobody else, wherever events are
//! read back: as they come and in what was said lately (the command line's is `membered` in the `cli` suite). It says
//! no project, and was told once to whoever might hear of channels at all. And what says neither a project, a channel
//! nor a workspace is told to somebody who does not open everything only where it is listed (`journal::FACTORYS`),
//! which every event that is described is held to here, as every event of a channel is to saying its channel.

use std::collections::BTreeSet;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::kept::{Told, person, reads_none, say};
use crate::told::lines_of;

/// The topics of what `token` is told of the past that names `channel`, but for what only passes.
async fn past(rig: &Rig, token: &str, channel: &str) -> Vec<String> {
    let (status, said) = rig.call(Method::GET, "/api/events/recent?limit=1000", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let of = |event: &&Value| event["data"]["channel"] == channel;
    let events = said["events"].as_array().unwrap();
    events.iter().filter(of).map(|event| event["topic"].as_str().unwrap().to_string()).collect()
}

#[tokio::test]
async fn a_workspaces_channel_is_told_of_to_its_members_live_and_past_and_to_nobody_outside_it() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    // Hal is in `lab`, as everybody who comes is in every workspace until somebody says otherwise.
    let hal = person(&rig, "Hal").await;
    let (mut to_grace, mut to_hal) = (Told::of(&rig, &grace).await, Told::of(&rig, &hal.token).await);

    let made = rig.send("/api/channels", json!({ "name": "lab-talk", "workspace": "lab" })).await;
    let channel = made["id"].as_str().unwrap().to_string();
    say(&rig, &rig.token, &channel, json!({ "body": "the medlar ledger" })).await;
    let hers = say(&rig, &hal.token, &channel, json!({ "body": "a quince for @grace" })).await;
    let (status, _) = rig
        .call(
            Method::PATCH,
            &format!("/api/channels/{channel}"),
            Some(&rig.token),
            Some(json!({ "name": "lab-words" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    rig.send("/api/board/a/items", json!({ "title": "first-marker" })).await;
    to_hal.until("first-marker").await;
    to_grace.until("first-marker").await;
    let words = ["medlar", "quince", "lab-talk", "lab-words", channel.as_str(), hers.as_str()];
    reads_none("on what Grace is told as it comes", &to_grace.heard, &words);
    for said in ["channel.created", "channel.placed", "channel.message", "medlar", "quince", "lab-words"] {
        assert!(to_hal.heard.contains(said), "Hal is told `{said}`: {}", to_hal.heard);
    }
    // And lately: Hal all the owner is, and Grace nothing.
    let owners = past(&rig, &rig.token, &channel).await;
    assert!(owners.iter().filter(|topic| *topic == "channel.message").count() == 2, "{owners:?}");
    assert_eq!(past(&rig, &hal.token, &channel).await, owners, "Hal is told of all the owner is");
    assert_eq!(past(&rig, &grace, &channel).await, Vec::<String>::new());

    // Taken away, those it was there for are told that it went.
    let (status, removed) =
        rig.call(Method::DELETE, &format!("/api/channels/{channel}"), Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{removed}");
    rig.send("/api/board/a/items", json!({ "title": "last-marker" })).await;
    to_hal.until("last-marker").await;
    to_grace.until("last-marker").await;
    for said in ["channel.removed", "trash.put"] {
        assert!(to_hal.heard.contains(said), "Hal is told `{said}`: {}", to_hal.heard);
    }
    reads_none("on what Grace is told of its going", &to_grace.heard, &words);
}

#[tokio::test]
async fn a_line_of_somebodys_inbox_is_told_to_them_as_it_comes_whatever_they_open_and_to_nobody_else() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let hal = person(&rig, "Hal").await;
    rig.send("/api/channels", json!({ "name": "a-talk", "project": "a" })).await;
    let (mut to_grace, mut to_hal) = (Told::of(&rig, &grace).await, Told::of(&rig, &hal.token).await);
    say(&rig, &rig.token, "a-talk", json!({ "body": "@grace have a look" })).await;
    to_grace.until("inbox.told").await;
    // That she is brought into a channel she does not open yet is hers to hear, whatever workspace it is of.
    rig.send("/api/channels", json!({ "name": "lab-talk", "workspace": "lab" })).await;
    let (_, me) = rig.call(Method::GET, "/api/me", Some(&grace), None).await;
    rig.send("/api/channels/lab-talk/members", json!({ "actor": me["actor"] })).await;
    to_grace.until(r#""kind":"invited""#).await;
    rig.send("/api/board/a/items", json!({ "title": "last-marker" })).await;
    to_hal.until("last-marker").await;
    reads_none("on what Hal is told", &to_hal.heard, &["inbox.told"]);
}

#[tokio::test]
async fn a_channel_is_told_of_after_a_restart_by_where_its_rows_say_it_is() {
    let mut rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let hal = person(&rig, "Hal").await;
    let made = rig.send("/api/channels", json!({ "name": "lab-talk", "workspace": "lab" })).await;
    let channel = made["id"].as_str().unwrap().to_string();
    say(&rig, &rig.token, &channel, json!({ "body": "the medlar ledger" })).await;
    rig.stop().await;
    rig.start().await;
    // What was said before is asked for as it is read: nothing was written again for it.
    assert!(past(&rig, &hal.token, &channel).await.contains(&"channel.message".to_string()));
    assert_eq!(past(&rig, &grace, &channel).await, Vec::<String>::new());
    // Given to the project she opens, what was said there is hers to read, as the channel is.
    let to = json!({ "project": "a" });
    let (status, moved) =
        rig.call(Method::PUT, &format!("/api/channels/{channel}/belongs"), Some(&rig.token), Some(to)).await;
    assert_eq!(status, StatusCode::OK, "{moved}");
    assert!(past(&rig, &grace, &channel).await.contains(&"channel.message".to_string()));
}

#[tokio::test]
async fn news_of_a_workspaces_channel_reaches_the_inbox_of_whoever_opens_it_and_of_nobody_else() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    let hal = person(&rig, "Hal").await;
    rig.send("/api/channels", json!({ "name": "lab-talk", "workspace": "lab" })).await;
    rig.send("/api/channels", json!({ "name": "a-talk", "project": "a" })).await;
    let news = json!({ "topic": "channel.message", "says": "{body}", "whom": ["everybody"], "told": true });
    let (status, kind) =
        rig.call(Method::PUT, "/api/inbox/kinds/talk.said", Some(&rig.token), Some(news)).await;
    assert_eq!(status, StatusCode::OK, "{kind}");
    say(&rig, &rig.token, "lab-talk", json!({ "body": "the medlar ledger" })).await;
    say(&rig, &rig.token, "a-talk", json!({ "body": "the quince ledger" })).await;
    // Both are told of the second, by which the first was told to whom it is for.
    for (who, token, lab) in [("Hal", &hal.token, true), ("Grace", &grace, false)] {
        crate::soon(&format!("{who} told of what was said in `a`"), async {
            while !inbox(&rig, token).await.contains("quince") {
                tokio::task::yield_now().await;
            }
        })
        .await;
        assert_eq!(inbox(&rig, token).await.contains("medlar"), lab, "{who}");
    }
}

/// The lines of `token`'s inbox, as they are read.
async fn inbox(rig: &Rig, token: &str) -> String {
    let (status, lines) = rig.call(Method::GET, "/api/inbox", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{lines}");
    lines.to_string()
}

const HEARS: &str = r#"
blueprint: hears
on:
  carded:
    event: board.item.created
    steps:
      add: { do: record.add, with: { project: a, collection: heard, fields: { title: "a card" } } }
  worded:
    event: channel.message
    scope: fleet
    steps:
      add: { do: record.add, with: { project: a, collection: heard, fields: { title: "a word" } } }
steps:
  made: { do: collection.ensure, with: { name: heard, fields: { title: { type: text, required: true } } } }
"#;

#[tokio::test]
async fn a_run_is_shown_whole_to_whoever_opens_what_set_it_off_and_says_it_is_kept_from_anybody_else() {
    let rig = Rig::new().await;
    let grace = crate::opening::given_a(&rig).await;
    rig.send("/api/channels", json!({ "name": "lab-talk", "workspace": "lab" })).await;
    let applied =
        rig.send("/api/apply", json!({ "source": HEARS, "project": "a", "force": true, "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let instance = applied["instance"].as_str().unwrap().to_string();
    rig.send("/api/board/a/items", json!({ "title": "a quince" })).await;
    say(&rig, &rig.token, "lab-talk", json!({ "body": "the medlar ledger" })).await;
    for flow in ["on.carded", "on.worded"] {
        let of = instance.clone();
        rig.event("run.finished", move |event| {
            event.source.instance.as_deref() == Some(of.as_str()) && event.data["flow"] == flow
        })
        .await;
    }
    let path = format!("/api/runs?instance={instance}");
    let (status, listed) = rig.call(Method::GET, &path, Some(&grace), None).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    let run = |flow: &str| {
        let runs = listed["runs"].as_array().unwrap();
        runs.iter().find(|run| run["flow"] == flow).unwrap_or_else(|| panic!("{flow}: {listed}")).to_string()
    };
    let (carded, worded) = (run("on.carded"), run("on.worded"));
    assert!(carded.contains("a quince") && !carded.contains("kept_from"), "{carded}");
    assert!(!worded.contains("medlar") && worded.contains(r#""kept_from":true"#), "{worded}");
}

/// What may say none of the three and is not the factory's, and why it needs no listing: whatever hears it is asked
/// something else first.
const ASKED_OTHERWISE: &[(&str, &str)] = &[
    ("appearance.", "said to whose it is alone"),
    ("arranged.", "said to whose it is alone"),
    ("article.", "said to who read it alone"),
    ("clock.", "said to whose it is alone"),
    ("code.allowed", "said to who allowed it alone"),
    ("handler.", "said by the process whose handler it is"),
    ("hook.", "said by the process whose hook it is"),
    ("inbox.", "said to whose inbox it is alone"),
    ("instance.", "said by the process it is of"),
    ("keymap.", "said to whose it is alone"),
    ("log.", "said by the process whose line it is"),
    ("note.", "said to who wrote it alone"),
    ("poll.", "said by the process that asks"),
    ("pool.", "said by the process that keeps the pool"),
    ("router.", "said by the process that keeps it"),
    ("run.", "said by the process whose run it is"),
    ("service.", "said by the process that keeps it"),
    ("step.", "said by the process whose step it is"),
    ("train.", "said by the process that lands it, or of its project from outside"),
];

/// What says a project or a workspace wherever what it is of has one, and what it is of where it says neither: kept
/// back then from whoever does not open everything, as what it is of is.
const KEPT_BACK: &[(&str, &str)] = &[
    ("document.moved", "a library's document is always a project's, and says it"),
    ("topic.", "a page in no place is there only for whoever opens everything (`Opens::place_opened`)"),
];

fn fits(listed: &str, topic: &str) -> bool {
    if listed.ends_with('.') { topic.starts_with(listed) } else { topic == listed }
}

#[tokio::test]
async fn every_event_that_may_say_nothing_of_what_it_is_of_is_listed_as_the_factorys_or_asked_otherwise() {
    let rig = Rig::new().await;
    let described = rig.node().app.engine.registry().own_events();
    let (mut unlisted, mut met) = (Vec::new(), BTreeSet::new());
    for spec in described {
        let always = |name: &str| spec.fields.iter().any(|field| field.name == name && field.always);
        let listed: Vec<&str> = journal::FACTORYS
            .iter()
            .chain(ASKED_OTHERWISE)
            .chain(KEPT_BACK)
            .map(|(listed, _)| *listed)
            .filter(|listed| fits(listed, &spec.topic))
            .collect();
        met.extend(listed.iter().copied());
        if listed.is_empty() && !["project", "channel", "workspace"].iter().any(|name| always(name)) {
            unlisted.push(spec.topic.clone());
        }
    }
    assert!(
        unlisted.is_empty(),
        "these may say neither a project, a channel nor a workspace, and are then kept back from whoever does not \
         open everything. Have each say what it is of, or list it in `journal::FACTORYS` with why it is everybody's: \
         {unlisted:#?}"
    );
    let all = journal::FACTORYS.iter().chain(ASKED_OTHERWISE).chain(KEPT_BACK).map(|(listed, _)| *listed);
    let stale: Vec<&str> = all.filter(|listed| !met.contains(listed)).collect();
    assert!(stale.is_empty(), "listed, and no event described is any of these: {stale:?}");
}

/// The events of the family `channel` that say no channel, and why.
const OF_NO_CHANNEL: &[(&str, &str)] = &[
    ("channel.limits", "of the factory's usual, where it says none"),
    ("channel.speaker_held", "of the bot, in whatever channel"),
    ("channel.speaker_switched", "of every channel of the workspace it says"),
];

#[tokio::test]
async fn no_event_of_a_channel_is_said_without_its_channel() {
    let rig = Rig::new().await;
    let described = rig.node().app.engine.registry().own_events();
    let mut silent: Vec<&str> = described
        .iter()
        .filter(|spec| spec.topic.starts_with("channel."))
        .filter(|spec| !spec.fields.iter().any(|field| field.name == "channel" && field.always))
        .map(|spec| spec.topic.as_str())
        .collect();
    silent.sort_unstable();
    assert_eq!(silent, OF_NO_CHANNEL.iter().map(|(topic, _)| *topic).collect::<Vec<_>>());

    // And in the source: whatever is said of a channel is described, so held to that as it is said, and what says where
    // one is goes with the write that puts it there, which is what the journal learns it from.
    let (mut said, mut wrong) = (0, Vec::new());
    for (file, line, code) in lines_of(&["crates"]) {
        let ways = [".say(", ".say_here(", ".emit(", ".emit_here(", ".emit_ephemeral(", ".pass_on("];
        let Some(way) = ways.into_iter().find(|way| code.contains(&format!("{way}\"channel."))) else {
            continue;
        };
        said += 1;
        let topic = code.split('"').nth(1).unwrap_or_default();
        if !described.iter().any(|spec| spec.topic == topic) {
            wrong.push(format!("{file}:{line}: `{topic}` is not described"));
        }
        if ["channel.created", "channel.placed"].contains(&topic) && way != ".say_here(" {
            wrong.push(format!(
                "{file}:{line}: `{topic}` is said apart from the write that places the channel"
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(said > 25, "the lines that say something of a channel are found: {said}");
}
