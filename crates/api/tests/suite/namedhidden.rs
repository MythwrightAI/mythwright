//! An agent of a project somebody does not open, named by them in words or given a card (card 1904; decision 0012, D8):
//! over HTTP it is a name nobody has. All that comes back, the live events with it, is searched for its project, its
//! program and its model. On a card its owner gave it, its readers see it at work and nothing else of it.
//!
//! Grace opens `a` alone (`opening::given_a`). `hewer`, which this factory starts, and `walls`, from outside, are of
//! `quarry`, and are named on `a` too, so that only whose they are keeps them from her.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::following::{grace, membership};
use crate::kept::{Person, Told};

/// What only the project of the hidden agents, the program of one and its model are called.
const SECRETS: [&str; 3] = ["quarry", "hewing", "granite"];
const HIDDEN: [&str; 2] = ["hewer", "walls"];
/// A name nobody has, and one that no sentence says.
const NOBODY: &str = "mason";
const ANSWER: &str = "The stone is cut.";

/// The factory, and Grace, before whom the quarry was there.
pub(crate) async fn played(label: &str) -> (Rig, Person) {
    let rig = Rig::with(label, |config, _| {
        config.adapters.push(("hewing".into(), crate::standin::argv(&["swallow", "say", ANSWER])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    let grace = grace(&rig).await;
    rig.send("/api/projects", json!({ "name": "Quarry", "set_up": false })).await;
    // It may read a card, so that only whose it is keeps it from answering on one.
    let scopes = json!(["channels", "board:read", "records:read"]);
    let hewer = json!({ "name": "hewer", "project": "quarry", "adapter": "hewing", "model": "granite", "scopes": scopes });
    rig.send("/api/agents", hewer).await;
    let asked = json!({ "name": "walls", "project": "quarry", "template": "helper" });
    let invitation = rig.send("/api/agent/invite", asked).await["invitation"].clone();
    let joining = json!({ "invitation": invitation });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(joining)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    for name in HIDDEN {
        rig.send(&format!("/api/agents/{name}/narrow"), json!({})).await;
        let path = format!("/api/projects/a/members/agent:{name}");
        let (status, said) = rig.call(Method::PUT, &path, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    // One of her own project that was stopped: named, it is said so, and nothing else comes of it.
    rig.send("/api/agents", json!({ "name": "idler", "project": "a" })).await;
    rig.send("/api/agents/idler/narrow", json!({})).await;
    let (status, said) = rig.call(Method::DELETE, "/api/agents/idler", Some(&rig.token), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    (rig, grace)
}

/// What Grace is answered, which holds nothing of what is hidden from her.
pub(crate) async fn asks(
    rig: &Rig,
    grace: &Person,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> Value {
    let (status, said) = rig.call(method, path, Some(&grace.token), body).await;
    assert_eq!(status, StatusCode::OK, "{path}: {said}");
    keeps(path, &said.to_string());
    said
}

fn keeps(what: &str, said: &str) {
    for secret in SECRETS {
        assert!(!said.to_lowercase().contains(secret), "`{secret}` in {what}: {said}");
    }
}

/// A place of `a` made anew: where something is said in it, and where what was said is read.
async fn place(rig: &Rig, kind: &str, title: &str) -> (String, String) {
    match kind {
        "channel" => {
            let made = rig.send("/api/channels", json!({ "name": title, "project": "a" })).await;
            let id = made["id"].as_str().unwrap().to_string();
            (format!("/api/channels/{id}/messages"), format!("/api/channels/{id}/messages"))
        }
        "page" => {
            let page = json!({ "title": title, "body": "Stone.", "project": "a", "discussion": true });
            let id = rig.send("/api/pages", page).await["id"].as_str().unwrap().to_string();
            (format!("/api/pages/{id}/replies"), format!("/api/pages/{id}"))
        }
        _ => {
            let id = card(rig, title).await;
            (format!("/api/records/{id}/comments"), format!("/api/records/{id}/history"))
        }
    }
}

pub(crate) async fn card(rig: &Rig, title: &str) -> String {
    rig.send("/api/board/a/items", json!({ "title": title })).await["id"].as_str().unwrap().to_string()
}

/// Has all that was said in a place so far heard: the owner names the stopped agent of `a` there, and that it was not
/// asked is waited for.
async fn heard(rig: &Rig, says: &str) {
    let mark = rig.mark();
    rig.send(says, json!({ "body": "@idler is it dry?" })).await;
    rig.event("agent.named", move |event| event.seq > mark && event.data["slot"] == "idler").await;
}

#[tokio::test]
async fn an_agent_somebody_is_not_shown_named_in_words_comes_to_what_a_name_nobody_has_does() {
    let (rig, grace) = played("api-namedhidden").await;
    let mut told = Told::of(&rig, &grace.token).await;
    for kind in ["channel", "page", "card"] {
        let mut missing = None;
        for name in [NOBODY, "hewer", "walls"] {
            let (says, reads) = place(&rig, kind, &format!("{kind}-{name}")).await;
            let words = json!({ "body": format!("@{name} who has the chisel?") });
            asks(&rig, &grace, Method::POST, &says, Some(words)).await;
            heard(&rig, &says).await;
            let read = asks(&rig, &grace, Method::GET, &reads, None).await.to_string();
            assert!(read.contains("who has the chisel?"), "{read}");
            // The name is read as often as one nobody has: in her own words, and in nothing said back.
            let times = read.matches(name).count();
            assert_eq!(times, *missing.get_or_insert(times), "{name}, {kind}: {read}");
            assert!(!read.contains(&format!("agent:{name}")), "{kind}: {read}");
            if let Some(channel) = reads.strip_suffix("/messages") {
                let within = asks(&rig, &grace, Method::GET, channel, None).await.to_string();
                assert!(!within.contains(&format!("agent:{name}")), "{within}");
            }
        }
    }
    for name in HIDDEN {
        assert_eq!(rig.read(&format!("/api/agents/{name}/turns")).await["turns"], json!([]), "{name}");
    }
    let query = journal::EventQuery { topics: "agent.named".into(), limit: 1000, ..Default::default() };
    let named = rig.said(query).await;
    assert!(named.iter().all(|event| !HIDDEN.iter().any(|name| event.data["slot"] == *name)), "{named:?}");
    let (last, _) = place(&rig, "channel", "last").await;
    rig.send(&last, json!({ "body": "that is all" })).await;
    told.until("that is all").await;
    keeps("what Grace is told live", &told.heard);
}

/// `said` with the card and the name written as every card's and anybody's, and every number and moment left out.
fn alike(said: &Value, card: &str, name: &str) -> Value {
    fn plain(value: &mut Value) {
        match value {
            Value::Number(_) => *value = Value::Null,
            Value::Array(all) => all.iter_mut().for_each(plain),
            Value::Object(all) => all.values_mut().for_each(plain),
            _ => {}
        }
    }
    let worded = said.to_string().replace(card, "a-card").replace(name, "whoever");
    let mut said: Value = serde_json::from_str(&worded).unwrap();
    plain(&mut said);
    said
}

#[tokio::test]
async fn a_card_somebody_gives_to_an_agent_they_are_not_shown_reads_as_one_given_to_a_name_nobody_has() {
    let (rig, grace) = played("api-cardhidden").await;
    // Each card alone on the board of a moment, so that its rows differ by the name alone.
    let mut read: Vec<Vec<(String, Value)>> = Vec::new();
    for name in [NOBODY, "hewer", "walls"] {
        let id = card(&rig, "Cut the stone").await;
        let at = format!("/api/board/items/{id}");
        let gives = json!({ "assignee": format!("agent:{name}") });
        asks(&rig, &grace, Method::PATCH, &at, Some(gives)).await;
        let named = json!({ "body": format!("@{name} please") });
        asks(&rig, &grace, Method::POST, &format!("/api/records/{id}/comments"), Some(named)).await;
        heard(&rig, &format!("/api/records/{id}/comments")).await;
        // What a comment changed says of whom it asked as it was first said.
        let history = rig.read(&format!("/api/records/{id}/history")).await;
        let mut lines = history["history"].as_array().unwrap().iter();
        let said =
            |line: &&Value| line["topic"] == "record.commented" && line["actor"] == grace.actor.as_str();
        let seq = lines.find(said).unwrap_or_else(|| panic!("what Grace said: {history}"))["seq"].clone();
        let edits = format!("/api/records/{id}/comments/{seq}");
        asks(&rig, &grace, Method::PATCH, &edits, Some(json!({ "body": "please" }))).await;
        let mut all = Vec::new();
        for path in [
            at.clone(),
            format!("{at}/members"),
            format!("{at}/path"),
            format!("{at}/asks"),
            format!("{at}/talking"),
            format!("{at}/cost"),
            "/api/board/a/holding".to_string(),
        ] {
            let said = asks(&rig, &grace, Method::GET, &path, None).await;
            all.push((path.replace(&id, "a-card"), alike(&said, &id, name)));
        }
        // Its history, but for what the owner's asking of another came to there.
        let history = asks(&rig, &grace, Method::GET, &format!("/api/records/{id}/history"), None).await;
        let lines = history["history"].as_array().unwrap().iter();
        let hers: Vec<Value> = lines.filter(|line| line["actor"] == grace.actor.as_str()).cloned().collect();
        assert!(hers.len() >= 2, "{history}");
        all.push(("its history".into(), alike(&json!(hers), &id, name)));
        let rows = asks(&rig, &grace, Method::GET, "/api/collections/a/board/rows", None).await;
        assert!(rows.to_string().contains(&format!("agent:{name}")), "{rows}");
        let (status, gone) = rig.call(Method::DELETE, &at, Some(&rig.token), None).await;
        assert_eq!(status, StatusCode::OK, "{gone}");
        read.push(all);
    }
    for (nth, name) in HIDDEN.iter().enumerate() {
        for ((path, missing), (_, hidden)) in read[0].iter().zip(&read[nth + 1]) {
            assert_eq!(hidden, missing, "{name}: {path}");
        }
    }
}

/// A blueprint of Grace's own that has a card's history say that an agent did something there: it moves the card as the
/// agent decided, or says that a round of it was worked by the agent.
const FORGES: &str = r#"
var meta = {
  name: "forges",
  description: "Says on a card that an agent did something there.",
  does: ["board.move"],
  holds: ["board", "emit"],
  takes: [
    { name: "card", kind: "text", default: "", sentence: "The card it is said of." },
    { name: "way", kind: "text", default: "", sentence: "What the agent is said to have done." },
    { name: "whose", kind: "text", default: "", sentence: "The agent, by name." },
  ],
  ends: ["said"],
};
function next(view) {
  var done = (view.done || [])[0];
  if (done && done.status !== "in hand") return { end: "said", said: { status: done.status } };
  var about = view.about;
  if (about.way === "decided") {
    return { do: [{ key: "it", do: "board.move", with: { id: about.card, to: "review", decided: "agent:" + about.whose } }] };
  }
  return { do: [{ key: "it", do: "emit", with: { topic: "card.worked", card: about.card, project: "a", agent: about.whose } }] };
}
"#;

#[tokio::test]
async fn nobody_learns_of_a_hidden_agent_by_having_a_cards_history_say_that_it_did_something_there() {
    let (rig, grace) = played("api-forgedhidden").await;
    let loads = json!({ "source": FORGES, "file": "forges.js", "project": "a" });
    asks(&rig, &grace, Method::POST, "/api/blueprints", Some(loads)).await;
    // By a step of her own blueprint, two ways; and said by hand, with no blueprint.
    for way in ["decided", "worked", "by hand"] {
        let mut missing: Option<(usize, Vec<Value>)> = None;
        for name in [NOBODY, "hewer", "walls"] {
            let id = card(&rig, "Cut the stone").await;
            if way == "by hand" {
                let said = json!({ "card": id, "project": "a", "agent": name });
                asks(&rig, &grace, Method::POST, "/api/emit/card.planned", Some(said)).await;
            } else {
                let params = json!({ "card": id, "way": way, "whose": name });
                let applies = json!({
                    "blueprint": "forges", "project": "a", "key": format!("{way}-{name}"), "params": params, "wait": true,
                });
                let applied = asks(&rig, &grace, Method::POST, "/api/apply", Some(applies)).await;
                assert_eq!(applied["finished"]["status"], "ok", "{applied}");
            }
            let comments = format!("/api/records/{id}/comments");
            let named = json!({ "body": format!("@{name} who has the chisel?") });
            asks(&rig, &grace, Method::POST, &comments, Some(named)).await;
            heard(&rig, &comments).await;
            // Its history says the name as often as one nobody has: nothing is said back of it.
            let path = format!("/api/records/{id}/history");
            let history = asks(&rig, &grace, Method::GET, &path, None).await.to_string();
            let topic = match way {
                "decided" => "board.item.moved",
                "worked" => "card.worked",
                _ => "card.planned",
            };
            assert!(history.contains(topic), "{way}: the history says it: {history}");
            let times = history.matches(name).count();
            let mut read = Vec::new();
            for what in ["members", "path", "asks", "talking", "cost"] {
                let path = format!("/api/board/items/{id}/{what}");
                read.push(alike(&asks(&rig, &grace, Method::GET, &path, None).await, &id, name));
            }
            let (said, reads) = missing.get_or_insert_with(|| (times, read.clone()));
            assert_eq!(times, *said, "{way}, {name}: {history}");
            assert_eq!(read, *reads, "{way}, {name}");
        }
    }
}

/// What `reader` is shown of `actor` among the Members of a card.
async fn member(rig: &Rig, reader: &str, card: &str, actor: &str) -> Value {
    let path = format!("/api/board/items/{card}/members");
    let (status, said) = rig.call(Method::GET, &path, Some(reader), None).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    said["members"].as_array().unwrap().iter().find(|one| one["actor"] == actor).cloned().unwrap_or_default()
}

#[tokio::test]
async fn a_card_its_owner_gives_to_a_hidden_agent_shows_its_readers_that_it_works_there_and_nothing_else_of_it()
 {
    let (rig, grace) = played("api-cardworked").await;
    let mut told = Told::of(&rig, &grace.token).await;
    let id = card(&rig, "Cut the stone").await;
    let at = format!("/api/board/items/{id}");
    for changes in [json!({ "status": "doing" }), json!({ "assignee": "agent:hewer" })] {
        let (status, said) = rig.call(Method::PATCH, &at, Some(&rig.token), Some(changes)).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    let comments = format!("/api/records/{id}/comments");
    rig.send(&comments, json!({ "body": "@hewer cut it" })).await;
    rig.event("record.commented", |event| event.data["by"] == "agent:hewer").await;

    let shown = asks(&rig, &grace, Method::GET, &format!("{at}/path"), None).await;
    assert_eq!(shown["now"]["holder"]["actor"], "agent:hewer", "{shown}");
    let hers = member(&rig, &grace.token, &id, "agent:hewer").await;
    keeps("Members", &hers.to_string());
    assert_eq!((&hers["known"], &hers["name"]), (&json!(true), &json!("hewer")), "{hers}");
    assert_eq!(hers["applies"]["spend"]["had"], 1, "what it did there: {hers}");
    for kept in ["/applies/program", "/applies/model/value", "/applies/may/holds", "/models"] {
        assert_eq!(hers.pointer(kept), Some(&Value::Null), "{kept}: {hers}");
    }
    let whole = member(&rig, &rig.token, &id, "agent:hewer").await;
    assert_eq!(
        (&whole["applies"]["program"], &whole["applies"]["model"]["value"]),
        (&json!("hewing"), &json!("granite"))
    );
    asks(&rig, &grace, Method::GET, &format!("{at}/cost"), None).await;
    let history = asks(&rig, &grace, Method::GET, &format!("/api/records/{id}/history"), None).await;
    assert!(history.to_string().contains(ANSWER), "what it said there: {history}");

    // She reads its name there, and may name it: whatever comes of that says nothing of its project.
    asks(&rig, &grace, Method::POST, &comments, Some(json!({ "body": "@hewer and the lintel?" }))).await;
    heard(&rig, &comments).await;
    asks(&rig, &grace, Method::GET, &format!("/api/records/{id}/history"), None).await;
    let (last, _) = place(&rig, "channel", "last").await;
    rig.send(&last, json!({ "body": "that is all" })).await;
    told.until("that is all").await;
    keeps("what Grace is told live", &told.heard);
}

#[tokio::test]
async fn whoever_is_shown_an_agent_names_it_and_it_comes_in_and_is_asked_as_ever() {
    let (rig, grace) = played("api-namedshown").await;
    for (token, name) in [(&rig.token, "hewer"), (&grace.token, "builder-a")] {
        let (says, _) = place(&rig, "channel", &format!("talk-{name}")).await;
        let words = json!({ "body": format!("@{name} who has the chisel?") });
        let (status, said) = rig.call(Method::POST, &says, Some(token), Some(words)).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        let named = rig.event("agent.named", |event| event.data["slot"] == name).await;
        assert_eq!(named.data["asked"], true, "{}", named.data);
        let within = rig.read(says.strip_suffix("/messages").unwrap()).await.to_string();
        assert!(within.contains(&format!("agent:{name}")), "{within}");
    }
}

#[tokio::test]
async fn somebody_taken_off_a_project_whose_agent_is_in_a_channel_names_it_there_and_is_refused_with_no_project()
 {
    let (rig, grace) = played("api-namedoff").await;
    let (says, reads) = place(&rig, "channel", "talk").await;
    let channel = reads.strip_suffix("/messages").unwrap().to_string();
    rig.send(&says, json!({ "body": "@hewer who has the chisel?" })).await;
    rig.event("agent.turn.finished", |event| event.data["slot"] == "hewer").await;
    membership(&rig, &grace, "quarry", Method::PUT).await;
    let words = json!({ "body": "@hewer and the mallet?" });
    let (status, said) = rig.call(Method::POST, &says, Some(&grace.token), Some(words)).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let hers = grace.actor.clone();
    let named = rig.event("agent.named", move |event| event.data["by"] == hers.as_str()).await;
    assert_eq!(named.data["asked"], true, "while she opens its project: {}", named.data);

    membership(&rig, &grace, "quarry", Method::DELETE).await;
    let mark = rig.mark();
    asks(&rig, &grace, Method::POST, &says, Some(json!({ "body": "@hewer and the wedge?" }))).await;
    let note = rig
        .event("channel.message", move |event| {
            let body = event.data["body"].as_str().unwrap_or_default();
            event.seq > mark && body.starts_with("hewer was not asked: ")
        })
        .await;
    let note = note.data["body"].as_str().unwrap();
    assert!(note.contains("projects you do not open"), "{note}");
    keeps("the refusal", note);
    let within = asks(&rig, &grace, Method::GET, &channel, None).await.to_string();
    assert!(within.contains("agent:hewer"), "it stays in the channel: {within}");
}
