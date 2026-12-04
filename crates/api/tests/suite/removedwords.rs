//! Comments edited by whoever said them, and redacted or deleted by a
//! person who manages the factory (`topics::comments`,
//! `served::removed`): who may do which, what is left in its place, and
//! that words removed are found nowhere the factory answers and in no file
//! of its data, wherever it was stopped on the way.

use std::path::{Path, PathBuf};

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use served::removed::{Removed, Stop};

use crate::Rig;
use crate::kept::{Person, person};

const PAGE: &str = "PAGESECRETQ first";
const ANSWER: &str = "ANSWERSECRETQ";
const CARD: &str = "CARDSECRETQ asked";

/// Hears what is said on a board's cards, passes it on in an event of its
/// own, and keeps it in a step.
const HEARS: &str = r#"
blueprint: passes-on
permissions: [records]
on:
  said:
    event: record.commented
    steps:
      noted: { do: emit, with: { topic: test.heard, words: "${event.data.body}" } }
  heard:
    event: test.heard
    steps:
      again: { do: emit, with: { topic: test.again, words: "It was: ${event.data.words}" } }
"#;

/// Hears the same, and goes on once it is told to.
const WAITS: &str = r#"
blueprint: waits-for-it
permissions: [records]
on:
  said:
    event: record.commented
    steps:
      waited: { do: wait, with: { event: test.go } }
      noted: { do: emit, with: { topic: test.done, words: "${event.data.body}" } }
"#;

struct Said {
    rig: Rig,
    nell: Person,
    page: String,
    card: String,
    /// The comments, by the number each was said at: a person's on the page, the agent's answer to it, and one on a card.
    asked: u64,
    answered: u64,
    on_card: u64,
}

/// What was said on `record`, oldest first, once there are `count` comments.
async fn said(rig: &Rig, record: &str, count: usize) -> Vec<Value> {
    loop {
        let mark = rig.mark();
        let history = rig.read(&format!("/api/records/{record}/history")).await;
        let lines = history["history"].as_array().into_iter().flatten();
        let said: Vec<Value> = lines.filter(|line| line["topic"] == "record.commented").cloned().collect();
        if said.len() >= count {
            return said;
        }
        rig.event("collection.history", |event| event.seq > mark).await;
    }
}

fn seq(line: &Value) -> u64 {
    line["seq"].as_u64().unwrap()
}

/// A factory where a page's comment names an agent and Nell, the agent
/// answers it, and a comment on a card is heard by blueprints. `removes` is
/// whether what is owed is done as it comes.
async fn rig(label: &str, removes: bool) -> Said {
    let rig = Rig::with(label, |config, dir| {
        config.removes = removes;
        let hold = dir.join("hold").to_string_lossy().into_owned();
        let slow = ["swallow", "held", &hold, "slow", "say", "Done."];
        config.adapters.push(("slow".into(), crate::standin::argv(&slow)));
        config
            .adapters
            .push(("says".into(), crate::standin::argv(&["swallow", "say", &format!("{ANSWER} said")])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let nell = person(&rig, "Nell").await;
    rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let applied =
        rig.send("/api/apply", json!({ "blueprint": "std/board", "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let applied = rig.send("/api/apply", json!({ "source": HEARS, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    rig.send("/api/agents", json!({ "name": "scout", "adapter": "says", "template": "helper" })).await;

    let made =
        rig.send("/api/pages", json!({ "discussion": true, "title": "Linkers", "body": "Links." })).await;
    let page = made["id"].as_str().unwrap().to_string();
    rig.send(&format!("/api/pages/{page}/replies"), json!({ "body": format!("@scout @nell {PAGE}") })).await;
    rig.event("agent.turn.finished", |event| event.data["slot"] == "scout").await;
    let lines = said(&rig, &page, 2).await;
    let (asked, answered) = (seq(&lines[0]), seq(&lines[1]));
    assert_eq!(lines[1]["actor"], "agent:scout", "{lines:?}");

    let card = rig.send("/api/board/shop/items", json!({ "title": "Mugs", "body": "" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    let mark = rig.mark();
    rig.send(&format!("/api/records/{card}/comments"), json!({ "body": format!("@scout {CARD}") })).await;
    rig.event("test.again", |event| event.seq > mark).await;
    rig.event("agent.turn.finished", |event| event.seq > mark && event.data["slot"] == "scout").await;
    let lines = said(&rig, &card, 2).await;
    let on_card = seq(&lines[0]);
    Said { rig, nell, page, card, asked, answered, on_card }
}

async fn change(rig: &Rig, token: &str, record: &str, seq: u64, body: Value) -> (StatusCode, Value) {
    rig.call(Method::PATCH, &format!("/api/records/{record}/comments/{seq}"), Some(token), Some(body)).await
}

async fn delete(rig: &Rig, token: &str, record: &str, seq: u64, note: &str) -> (StatusCode, Value) {
    let body = json!({ "note": note });
    rig.call(Method::DELETE, &format!("/api/records/{record}/comments/{seq}"), Some(token), Some(body)).await
}

fn agents(rig: &Rig, agent: &str) -> String {
    std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
}

/// Every file of the factory's data that has `words`, but the program
/// itself, which is this test.
fn files(dir: &Path, words: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() && !path.is_symlink() {
            if path.file_name().is_some_and(|name| name != "bin") {
                found.extend(files(&path, words));
            }
        } else if let Ok(bytes) = std::fs::read(&path)
            && bytes.windows(words.len()).any(|part| part == words.as_bytes())
        {
            found.push(path);
        }
    }
    found
}

/// Where the factory answers `token` with `words`, of everywhere it
/// answers what was said on the page and the card.
async fn answers(it: &Said, token: &str, words: &str) -> Vec<String> {
    let rig = &it.rig;
    let mut asked: Vec<String> = vec![
        format!("/api/records/{}/history", it.page),
        format!("/api/records/{}/history", it.card),
        format!("/api/pages/{}", it.page),
        format!("/api/pages/{}/linked", it.page),
        "/api/pages".into(),
        format!("/api/board/items/{}", it.card),
        format!("/api/board/items/{}/talking", it.card),
        format!("/api/search?q={words}"),
        "/api/inbox?all=true".into(),
        "/api/history".into(),
        "/api/agents/scout/turns".into(),
        "/api/runs?limit=500".into(),
        "/api/workspaces".into(),
        "/api/events/recent?limit=1000".into(),
    ];
    let (_, spaces) = rig.call(Method::GET, "/api/workspaces", Some(token), None).await;
    for space in spaces["workspaces"].as_array().into_iter().flatten() {
        asked.push(format!("/api/workspaces/{}/graph", space["id"].as_str().unwrap_or_default()));
    }
    let (_, runs) = rig.call(Method::GET, "/api/runs?limit=500", Some(token), None).await;
    for run in runs["runs"].as_array().into_iter().flatten() {
        asked.push(format!("/api/runs/{}", run["id"].as_str().unwrap_or_default()));
        asked.push(format!("/api/runs/{}/logs", run["id"].as_str().unwrap_or_default()));
    }
    let mut found = Vec::new();
    for path in asked {
        let (status, body) = rig.call(Method::GET, &path, Some(token), None).await;
        // What was looked for is said back by the search: only what it found counts.
        let body = match path.starts_with("/api/search") {
            true => json!(body["hits"]),
            false => body,
        };
        if status == StatusCode::OK && body.to_string().contains(words) {
            found.push(path);
        }
    }
    // What every journal keeps of everything that was said.
    let every = journal::EventQuery { limit: 100_000, ..Default::default() };
    let events = rig.said(every).await;
    found.extend(
        events
            .iter()
            .filter(|event| event.data.to_string().contains(words))
            .map(|event| format!("event {}", event.topic)),
    );
    found
}

/// Waits for what is owed to be done, by looking at it as the daemon does,
/// and again as each run and turn it waits for ends: then `words` is nowhere
/// the owner is answered, once the search has heard of it.
async fn gone(it: &Said, words: &str) {
    let app = &it.rig.node().app;
    let removed = Removed::of(&app.journal, &app.studio, &app.agents, &app.engine);
    loop {
        let mark = it.rig.mark();
        let look = removed.look(false, &mut Stop::default()).await.unwrap();
        if !look.waiting {
            break;
        }
        let ended = |event: &kernel::Event| event.seq > mark;
        tokio::select! {
            _ = it.rig.event("run.finished", ended) => {}
            _ = it.rig.event("agent.turn.finished", ended) => {}
        }
    }
    // What the search is told comes as it hears it.
    let search = format!("/api/search?q={words}");
    for _ in 0..5000 {
        if it.rig.read(&search).await["hits"].as_array().is_none_or(Vec::is_empty) {
            break;
        }
        tokio::task::yield_now().await;
    }
    let left = answers(it, &it.rig.token, words).await;
    if left.is_empty() {
        return;
    }
    panic!("{words} is still answered: {left:?}");
}

#[tokio::test]
async fn a_comment_redacted_or_deleted_is_found_nowhere_the_factory_answers_and_in_no_file_of_its_data() {
    let mut it = rig("api-removedwords-nowhere", true).await;
    let (owner, agent) = (it.rig.token.clone(), agents(&it.rig, "scout"));
    for words in ["PAGESECRETQ", ANSWER, "CARDSECRETQ"] {
        let found = answers(&it, &owner, words).await;
        for at in
            ["/history", "/api/history", "/agents/scout/turns", "/api/runs/", "/events/recent", "event "]
        {
            assert!(found.iter().any(|one| one.contains(at)), "{words} was answered at {at}: {found:?}");
        }
        assert!(!files(&it.rig.dir, words).is_empty(), "{words} is in its files");
    }
    // The agent's answer is deleted with a note, the person's question redacted, and what was said on the card too.
    let (status, deleted) = delete(&it.rig, &owner, &it.page, it.answered, "it named a customer").await;
    assert_eq!(status, StatusCode::OK, "{deleted}");
    assert!(deleted["stays"].as_str().unwrap().starts_with("Removed from this factory."), "{deleted}");
    let body = json!({ "body": "@scout @nell which one?", "redact": true, "note": "a key" });
    let (status, redacted) = change(&it.rig, &owner, &it.page, it.asked, body).await;
    assert_eq!(status, StatusCode::OK, "{redacted}");
    let body = json!({ "body": "@scout is it done?", "redact": true });
    let (status, redacted) = change(&it.rig, &owner, &it.card, it.on_card, body).await;
    assert_eq!(status, StatusCode::OK, "{redacted}");
    // And the agent's answer on the card.
    let answer = seq(&said(&it.rig, &it.card, 2).await[1]);
    let (status, deleted) = delete(&it.rig, &owner, &it.card, answer, "").await;
    assert_eq!(status, StatusCode::OK, "{deleted}");

    for words in ["PAGESECRETQ", ANSWER, "CARDSECRETQ"] {
        gone(&it, words).await;
        for token in [&owner, &it.nell.token, &agent] {
            assert_eq!(answers(&it, token, words).await, Vec::<String>::new(), "{words}");
        }
    }
    // Its place stays: who said it and when, that it was deleted, by whom, when and why.
    let lines = said(&it.rig, &it.page, 2).await;
    let (first, second) = (&lines[0], &lines[1]);
    assert_eq!((&second["actor"], seq(second)), (&json!("agent:scout"), it.answered));
    let deleted = &second["data"];
    assert_eq!((&deleted["body"], &deleted["deleted"]), (&json!(""), &json!(true)), "{second}");
    let last = deleted["changes"].as_array().unwrap().last().unwrap();
    assert_eq!(
        (&last["kind"], &last["who"], &last["note"]),
        (&json!("deleted"), &json!("Ada"), &json!("it named a customer"))
    );
    assert!(last["at"].as_i64().is_some(), "{last}");
    assert_eq!(second["said"], json!("scout said something, which Ada deleted: it named a customer"));
    // A redaction is whoever made it's, and never passes as the author's own words.
    assert_eq!(first["data"]["body"], json!("@scout @nell which one?"));
    assert_eq!(first["data"]["changes"][0]["kind"], json!("redacted"));
    assert!(first["said"].as_str().unwrap().ends_with("(edited by Ada: a key)"), "{first}");

    // It is not counted, not said to anybody again, and no agent is asked again.
    // A redacted one is found by what it says now.
    let mut found = json!(null);
    for _ in 0..2000 {
        found = it.rig.read("/api/search?q=which%20one").await;
        if found["hits"].as_array().is_some_and(|hits| !hits.is_empty()) {
            break;
        }
        tokio::task::yield_now().await;
    }
    assert_eq!(found["hits"][0]["link"]["reply"], json!(it.asked), "{found}");
    let counted = it.rig.read("/api/collections/@/topics/commented").await;
    assert_eq!(counted["commented"][it.page.as_str()], json!(1), "{counted}");
    it.rig.stop().await;
    for words in ["PAGESECRETQ", ANSWER, "CARDSECRETQ"] {
        assert_eq!(files(&it.rig.dir, words), Vec::<PathBuf>::new(), "{words}");
    }
    it.rig.start().await;
    for words in ["PAGESECRETQ", ANSWER, "CARDSECRETQ"] {
        assert_eq!(answers(&it, &owner, words).await, Vec::<String>::new(), "{words} once it is back");
    }
    // Nothing is owed any more, and nothing is said again.
    gone(&it, "nothing-said").await;
    assert_eq!(said(&it.rig, &it.page, 2).await.len(), 2, "its answer is not said again");
}

#[tokio::test]
async fn words_removed_are_gone_wherever_the_factory_was_stopped_on_the_way() {
    for part in 0.. {
        let mut it = rig(&format!("api-removedwords-stopped-{part}"), false).await;
        let owner = it.rig.token.clone();
        let answer = seq(&said(&it.rig, &it.card, 2).await[1]);
        for (record, seq) in [(&it.page, it.answered), (&it.card, answer)] {
            let (status, deleted) = delete(&it.rig, &owner, record, seq, "why").await;
            assert_eq!(status, StatusCode::OK, "{deleted}");
        }
        for (record, seq) in [(&it.page, it.asked), (&it.card, it.on_card)] {
            let body = json!({ "body": "now", "redact": true });
            let (status, redacted) = change(&it.rig, &owner, record, seq, body).await;
            assert_eq!(status, StatusCode::OK, "{redacted}");
        }
        let app = &it.rig.node().app;
        let removed = Removed::of(&app.journal, &app.studio, &app.agents, &app.engine);
        let look = removed.look(false, &mut Stop::before(part)).await.unwrap();
        // Let go before the node is stopped: it holds what the node holds.
        drop(removed);
        it.rig.config.removes = true;
        it.rig.restart().await;
        for words in ["PAGESECRETQ", ANSWER, "CARDSECRETQ"] {
            gone(&it, words).await;
        }
        it.rig.stop().await;
        for words in ["PAGESECRETQ", ANSWER, "CARDSECRETQ"] {
            assert_eq!(
                files(&it.rig.dir, words),
                Vec::<PathBuf>::new(),
                "{words}, stopped before part {part}"
            );
        }
        if !look.stopped {
            assert!(part > 12, "it has parts to be stopped between: {part}");
            return;
        }
    }
}

#[tokio::test]
async fn a_run_under_way_keeps_what_it_heard_until_it_has_ended_and_then_the_words_are_gone_from_it() {
    let mut it = rig("api-removedwords-underway", true).await;
    let owner = it.rig.token.clone();
    let applied =
        it.rig.send("/api/apply", json!({ "source": WAITS, "project": "shop", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let mark = it.rig.mark();
    it.rig.send(&format!("/api/records/{}/comments", it.card), json!({ "body": "UNDERWAYQ" })).await;
    let mine = |event: &kernel::Event| event.data["words"] == "UNDERWAYQ" && event.topic == "test.heard";
    it.rig.event("test.heard", move |event| event.seq > mark && mine(event)).await;
    it.rig.event("step.waiting", |event| event.seq > mark).await;
    let lines = said(&it.rig, &it.card, 4).await;
    let line = lines.iter().find(|line| line["data"]["body"] == "UNDERWAYQ").unwrap();
    let (status, deleted) = delete(&it.rig, &owner, &it.card, seq(line), "").await;
    assert_eq!(status, StatusCode::OK, "{deleted}");
    // Its run still has it, and nothing else does; a stop changes nothing of that.
    it.rig.restart().await;
    let runs = it.rig.read("/api/runs?limit=500").await;
    let waits: Vec<String> = runs["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|run| run["status"] == "running")
        .map(|run| run["id"].as_str().unwrap().to_string())
        .collect();
    let mut held = 0;
    for run in &waits {
        held += usize::from(it.rig.read(&format!("/api/runs/{run}")).await.to_string().contains("UNDERWAYQ"));
    }
    assert_eq!(held, 1, "the run under way is asked again by what it keeps: {runs}");
    let mark = it.rig.mark();
    let (status, emitted) = it.rig.post("/api/emit/test.go", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{emitted}");
    it.rig.event("test.done", |event| event.seq > mark).await;
    gone(&it, "UNDERWAYQ").await;
    it.rig.stop().await;
    assert_eq!(files(&it.rig.dir, "UNDERWAYQ"), Vec::<PathBuf>::new());
}

#[tokio::test]
async fn whoever_said_a_comment_edits_it_and_it_is_marked_edited_and_asks_no_agent_and_tells_whom_it_newly_names()
 {
    let it = rig("api-removedwords-edited", true).await;
    let (rig, owner) = (&it.rig, it.rig.token.clone());
    let sam = person(rig, "Sam").await;
    let turns = rig.count_of("agent.turn.queued").await;
    let mark = rig.mark();
    let body = json!({ "body": format!("@scout @nell @sam {PAGE} zanzibar") });
    let (status, edited) = change(rig, &owner, &it.page, it.asked, body).await;
    assert_eq!(status, StatusCode::OK, "{edited}");
    assert!(edited.get("stays").is_none(), "nothing is removed: {edited}");
    let line = &said(rig, &it.page, 2).await[0];
    assert_eq!(line["data"]["body"], json!(format!("@scout @nell @sam {PAGE} zanzibar")));
    assert_eq!(line["data"]["changes"][0]["kind"], json!("edited"));
    assert!(line["said"].as_str().unwrap().ends_with("(edited)"), "{line}");
    let event = rig.event("comment.edited", |event| event.seq > mark).await;
    assert!(!event.data.to_string().contains("PAGESECRETQ"), "it says none of the words: {event:?}");
    // Sam is told, once; Nell, whom it named already, is told nothing more; no agent is asked.
    let his = sam.actor.clone();
    rig.event("inbox.told", move |event| event.seq > mark && event.data["owner"] == his.as_str()).await;
    let (_, box_) = rig.call(Method::GET, "/api/inbox?all=true", Some(&sam.token), None).await;
    let lines: Vec<&Value> =
        box_["lines"].as_array().unwrap().iter().filter(|line| line["kind"] == "commented").collect();
    assert_eq!((lines.len(), &lines[0]["on_record"]["seq"]), (1, &json!(it.asked)), "{box_}");
    let (_, box_) = rig.call(Method::GET, "/api/inbox?all=true", Some(&it.nell.token), None).await;
    let hers = box_["lines"].as_array().unwrap().iter().filter(|line| line["kind"] == "commented").count();
    assert_eq!(hers, 1, "{box_}");
    // What is found is what it says now.
    let mut found = rig.read("/api/search?q=zanzibar").await;
    for _ in 0..2000 {
        if found["hits"].as_array().is_some_and(|hits| !hits.is_empty()) {
            break;
        }
        tokio::task::yield_now().await;
        found = rig.read("/api/search?q=zanzibar").await;
    }
    assert!(found["hits"].to_string().contains("zanzibar"), "{found}");
    // An edit that newly names the agent asks it nothing.
    rig.send(&format!("/api/pages/{}/replies", it.page), json!({ "body": "nobody is asked this" })).await;
    let plain = seq(said(rig, &it.page, 3).await.last().unwrap());
    let before = rig.count_of("agent.turn.queued").await;
    let (status, _) = change(rig, &owner, &it.page, plain, json!({ "body": "@scout are you asked?" })).await;
    assert_eq!(status, StatusCode::OK);
    rig.send(&format!("/api/pages/{}/replies", it.page), json!({ "body": "and after it" })).await;
    said(rig, &it.page, 4).await;
    assert_eq!(rig.count_of("agent.turn.queued").await, before, "asked {turns} times before");
}

#[tokio::test]
async fn nobody_edits_or_removes_a_comment_but_whoever_said_it_and_a_person_who_manages_the_factory() {
    let it = rig("api-removedwords-who", true).await;
    let (rig, owner) = (&it.rig, it.rig.token.clone());
    let refused = |answer: (StatusCode, Value)| {
        assert_eq!(answer.0, StatusCode::FORBIDDEN, "{}", answer.1);
        answer.1["error"]["message"].as_str().unwrap().to_string()
    };
    // An agent, of its own comment and of anybody's, whatever it holds; one the factory does not start too.
    let scout = agents(rig, "scout");
    let invited = rig
        .send(
            "/api/agent/invite",
            json!({ "name": "walls", "project": "shop", "scopes": ["admin", "records", "board"] }),
        )
        .await;
    let joined = rig
        .call(Method::POST, "/api/agent/join", None, Some(json!({ "invitation": invited["invitation"] })))
        .await;
    let walls = joined.1["token"].as_str().unwrap_or_else(|| panic!("{}", joined.1)).to_string();
    for token in [&scout, &walls] {
        for seq in [it.answered, it.asked] {
            let why = refused(change(rig, token, &it.page, seq, json!({ "body": "mine now" })).await);
            assert!(why.contains("never by an agent"), "{why}");
            refused(change(rig, token, &it.page, seq, json!({ "body": "mine now", "redact": true })).await);
            refused(delete(rig, token, &it.page, seq, "").await);
        }
    }
    // A member who said neither.
    let why = refused(change(rig, &it.nell.token, &it.page, it.asked, json!({ "body": "mine now" })).await);
    assert!(why.contains("only whoever said it"), "{why}");
    refused(delete(rig, &it.nell.token, &it.page, it.answered, "").await);
    // Who manages the factory, with a key, removes nothing: it cannot be put back, and is done elevated.
    let key = crate::held::key(rig, &["admin", "records"]).await;
    refused(delete(rig, &key, &it.page, it.answered, "").await);
    // A member edits their own, and deletes it no more than anybody's.
    let said_by_nell = rig
        .call(
            Method::POST,
            &format!("/api/pages/{}/replies", it.page),
            Some(&it.nell.token),
            Some(json!({ "body": "mine" })),
        )
        .await;
    assert_eq!(said_by_nell.0, StatusCode::OK, "{}", said_by_nell.1);
    let hers = seq(said(rig, &it.page, 3).await.last().unwrap());
    let (status, _) = change(rig, &it.nell.token, &it.page, hers, json!({ "body": "mine, put right" })).await;
    assert_eq!(status, StatusCode::OK);
    refused(delete(rig, &it.nell.token, &it.page, hers, "").await);
    // Nothing of it changed; and what is deleted is changed no more.
    assert!(said(rig, &it.page, 3).await[1]["data"]["body"].as_str().unwrap().contains(ANSWER));
    let (status, _) = delete(rig, &owner, &it.page, hers, "").await;
    assert_eq!(status, StatusCode::OK);
    let (status, again) = change(rig, &it.nell.token, &it.page, hers, json!({ "body": "back" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{again}");
    // Nothing of a comment, and nothing that is none.
    let (status, none) = change(rig, &owner, &it.page, it.asked, json!({ "body": "  " })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{none}");
    let (status, none) = change(rig, &owner, &it.page, 999_999, json!({ "body": "x" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{none}");
}

#[tokio::test]
async fn an_agent_at_work_on_removed_words_is_let_finish_and_then_they_are_gone_from_its_turn() {
    let mut it = rig("api-removedwords-inhand", true).await;
    let owner = it.rig.token.clone();
    it.rig.send("/api/agents", json!({ "name": "slow", "adapter": "slow" , "template": "helper" })).await;
    let hold = it.rig.dir.join("hold");
    crate::hold(&hold);
    let asked = json!({ "body": "@slow INHANDQ please" });
    let asked = it.rig.send(&format!("/api/pages/{}/replies", it.page), asked).await["seq"].as_u64().unwrap();
    it.rig.event("agent.turn.started", |event| event.data["slot"] == "slow").await;
    let (status, deleted) = delete(&it.rig, &owner, &it.page, asked, "").await;
    assert_eq!(status, StatusCode::OK, "{deleted}");
    let turns = it.rig.read("/api/agents/slow/turns").await;
    assert!(turns.to_string().contains("INHANDQ"), "it is at work on it: {turns}");
    let mark = it.rig.mark();
    crate::let_go("the agent to be waiting", &hold).await;
    it.rig.event("agent.turn.finished", |event| event.seq > mark && event.data["slot"] == "slow").await;
    gone(&it, "INHANDQ").await;
    it.rig.stop().await;
    assert_eq!(files(&it.rig.dir, "INHANDQ"), Vec::<PathBuf>::new());
}

/// Every Rust file under `dir`.
fn sources(dir: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| entry.path());
    entries
        .flat_map(|path| match path.is_dir() {
            true => sources(&path),
            false => vec![path],
        })
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .collect()
}

#[test]
fn only_what_removes_a_comments_words_clears_an_event_and_nothing_else_rewrites_one() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let (mut clears, mut rewrites) = (Vec::new(), Vec::new());
    for file in std::fs::read_dir(&crates).unwrap().flatten().flat_map(|one| sources(&one.path().join("src")))
    {
        let text = std::fs::read_to_string(&file).unwrap();
        let named = file.strip_prefix(&crates).unwrap().to_string_lossy().replace('\\', "/");
        if text.contains(".clear_words(") {
            clears.push(named.clone());
        }
        if text.contains("UPDATE events") {
            rewrites.push(named);
        }
    }
    clears.sort();
    assert_eq!(clears, ["served/src/removed.rs", "topics/src/comments.rs"]);
    assert_eq!(rewrites, ["journal/src/together.rs"]);
}

#[tokio::test]
async fn words_removed_are_gone_and_owed_no_more_with_no_restart_once_nothing_is_behind_them() {
    let it = rig("api-removedwords-settled", true).await;
    let owner = it.rig.token.clone();
    let mark = it.rig.mark();
    let answer = seq(&said(&it.rig, &it.card, 2).await[1]);
    let (status, _) = delete(&it.rig, &owner, &it.page, it.answered, "").await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) =
        change(&it.rig, &owner, &it.card, it.on_card, json!({ "body": "now", "redact": true })).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = delete(&it.rig, &owner, &it.card, answer, "").await;
    assert_eq!(status, StatusCode::OK);
    // Each is said to be owed no more by the daemon as it runs, once every handler is past what carried its words.
    for comment in [it.answered, it.on_card, answer] {
        it.rig
            .event("comment.settled", move |event| event.seq > mark && event.data["comment"] == comment)
            .await;
    }
    for words in [ANSWER, "CARDSECRETQ"] {
        for token in [&owner, &it.nell.token] {
            assert_eq!(answers(&it, token, words).await, Vec::<String>::new(), "{words}");
        }
    }
    let app = &it.rig.node().app;
    let mut owed = 0;
    for journal in app.journal.every() {
        owed += journal
            .db()
            .call(|connection| {
                connection.query_row("SELECT count(*) FROM kv WHERE namespace = 'comments.owed'", [], |row| {
                    row.get::<_, i64>(0)
                })
            })
            .await
            .unwrap();
    }
    assert_eq!(owed, 0, "nothing is owed any more");
}
