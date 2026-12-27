//! What is being done with a card now, as the stage it is in says it
//! (`now` of `GET /api/board/items/{id}/path`, `agents::doing`), and the
//! log of a turn on it (`GET /api/board/items/{id}/turns/{turn}/log`).
//!
//! The fleet that ships works a card with a worker whose program says
//! the step it is on, a line at a time, and waits at a hold after each:
//! while it waits, the card's stage says its turn is in hand, since when,
//! and the last step it said; the turn's log holds every step said so
//! far. A card given to a person says who has it and the last thing they
//! said on it. Whoever may not read the board reads neither.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::fleets::{add, shop};
use crate::lanes::move_card;
use crate::{Rig, hold, let_go};

/// A package for a product there is not, whose program is the stand-in
/// doing `words`: a line of JSON with a `step` is a step it says it is
/// on, and one with a `text` its answer.
fn package(name: &str, words: &[&str]) -> String {
    let args: Vec<String> = words.iter().map(|word| json!(word).to_string()).collect();
    format!(
        "extension: {name}\ntitle: {name}\ndescription: Not a real agent.\nagent:\n  models:\n    list:\n      - {{ id: quick, default: true }}\n  program: {program}\n  \
         args:\n    - [{args}]\n  input: ${{ turn.prompt }}\n  output:\n    - when: ${{ event.step != null }}\n      \
         show: ${{ event.step }}\n    - when: ${{ event.text != null }}\n      answer: ${{ event.text }}\n",
        program = json!(crate::STANDIN),
        args = args.join(", "),
    )
}

fn step(words: &str) -> String {
    json!({ "step": words }).to_string()
}

/// The stage as `path` says it: each turn not over, short, and who has it.
fn now(path: &Value) -> (Vec<String>, Value) {
    let turns = path["now"]["turns"].as_array().unwrap().iter().map(|turn| {
        format!(
            "{} {} {}: {}",
            turn["slot"].as_str().unwrap(),
            turn["does"].as_str().unwrap_or("-"),
            if turn["waiting"] == true { "waiting" } else { "in hand" },
            turn["last"]["words"].as_str().unwrap_or("-")
        )
    });
    (turns.collect(), path["now"]["holder"].clone())
}

/// The words of what a turn's log holds.
async fn logged(rig: &Rig, card: &str, turn: &str) -> Vec<String> {
    let log = rig.read(&format!("/api/board/items/{card}/turns/{turn}/log")).await;
    log["lines"].as_array().unwrap().iter().map(|line| line["text"].as_str().unwrap().to_string()).collect()
}

/// Waits until the worker's program has said `words`, as it works.
async fn said(seen: &mut crate::Followed, words: &str) {
    crate::soon(&format!("the worker to say `{words}`"), async {
        while seen.next().await.unwrap().data["text"] != words {}
    })
    .await;
}

#[tokio::test]
async fn a_card_in_hand_says_whose_turn_it_is_since_when_and_the_last_step_it_said_and_its_log_holds_every_step()
 {
    let rig = Rig::owned(Rig::with("api-doing", |_, _| {}).await).await;
    let (first, then) = (rig.dir.join("hold-first"), rig.dir.join("hold-then"));
    hold(&first);
    hold(&then);
    let (reading, testing) = (step("reading the card"), step("running the tests"));
    let answer = json!({ "text": "I changed a file." }).to_string();
    let (first_at, then_at) = (first.to_string_lossy().into_owned(), then.to_string_lossy().into_owned());
    let words = [
        "swallow",
        "say",
        &reading,
        "held",
        &first_at,
        "worker",
        "say",
        &testing,
        "held",
        &then_at,
        "worker",
        "append",
        "CHANGES.md",
        "changed",
        "say",
        &answer,
    ];
    let looks = json!({ "text": "It does what the card asks.\nDECISION: approve" }).to_string();
    for source in [package("stepper", &words), package("looker", &["swallow", "say", &looks])] {
        rig.send("/api/packages", json!({ "source": source })).await;
    }
    let rows = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "stepper" },
        { "title": "reviewer", "role": "reviewer", "count": 1, "adapter": "looker", "permission": "read" },
    ]);
    shop(&rig, json!({ "agents": rows })).await;
    let mut seen = rig.follow("agent.output");
    let id = add(&rig, "Add a cart", &[]).await;
    let path = format!("/api/board/items/{id}/path");
    let fresh = rig.read(&path).await;
    assert_eq!(now(&fresh), (vec![], Value::Null), "nothing is being done with a card nobody has: {fresh:#}");

    move_card(&rig, &id, "ready", None).await;
    said(&mut seen, "reading the card").await;
    let working = rig.read(&path).await;
    assert_eq!(now(&working).0, ["shop-worker-1 works in hand: reading the card"], "{working:#}");
    let turn = working["now"]["turns"][0].clone();
    assert!(turn["since"].as_i64().unwrap() <= turn["last"]["at"].as_i64().unwrap(), "{turn}");
    let turn = turn["turn"].as_str().unwrap().to_string();
    assert_eq!(logged(&rig, &id, &turn).await, ["reading the card"]);

    let_go("the worker at its first step", &first).await;
    said(&mut seen, "running the tests").await;
    assert_eq!(now(&rig.read(&path).await).0, ["shop-worker-1 works in hand: running the tests"]);
    assert_eq!(logged(&rig, &id, &turn).await, ["reading the card", "running the tests"]);
    let after = rig.read(&format!("/api/board/items/{id}/turns/{turn}/log?after=1")).await;
    assert_eq!(after["lines"].as_array().unwrap().len(), 1, "read on from the line after: {after}");

    // Whoever may not read the board reads neither the stage nor the log.
    let less = crate::held::key(&rig, &["projects:read", "records:read", "agents:read"]).await;
    let (status, refused) =
        rig.call(Method::GET, &format!("/api/board/items/{id}/turns/{turn}/log"), Some(&less), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, missing) = rig
        .call(Method::GET, &format!("/api/board/items/{id}/turns/nothing/log"), Some(&rig.token), None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{missing}");
    let_go("the worker at its second step", &then).await;
}

#[tokio::test]
async fn a_card_given_to_a_person_says_who_has_it_and_the_last_thing_they_said_on_it() {
    let rig = Rig::owned(Rig::with("api-doing-held", |_, _| {}).await).await;
    shop(&rig, json!({ "agents": [] })).await;
    let id = add(&rig, "Paint the door", &[]).await;
    let me = rig.read("/api/me").await;
    let actor = me["actor"].as_str().unwrap().to_string();
    let given = json!({ "assignee": actor });
    let (status, _) =
        rig.call(Method::PATCH, &format!("/api/board/items/{id}"), Some(&rig.token), Some(given)).await;
    assert_eq!(status, StatusCode::OK);
    let path = format!("/api/board/items/{id}/path");
    let held = rig.read(&path).await;
    assert_eq!(held["now"]["holder"]["actor"], json!(actor), "{held:#}");
    assert!(held["now"]["holder"]["last"].is_null(), "nothing said on it yet: {held:#}");
    let mut lines = rig.follow("collection.history");
    for words in ["Bought the paint.", "The first coat is on."] {
        rig.send(&format!("/api/records/{id}/comments"), json!({ "body": words })).await;
    }
    // What was said is in its history once the lines that say so are written.
    crate::soon("both comments in the card's history", async {
        let mut both = 0;
        while both < 2 {
            let line = lines.next().await.unwrap();
            both += usize::from(line.data["record"] == id && line.data["topic"] == "record.commented");
        }
    })
    .await;
    let held = rig.read(&path).await;
    let holder = &held["now"]["holder"];
    assert_eq!(holder["last"]["words"], "The first coat is on.", "{held:#}");
    assert_eq!(holder["who"], "Ada", "by the name on their account: {held:#}");
    assert_eq!(held["now"]["turns"], json!([]));
}

async fn two_answers(restart: bool) {
    let mut rig = Rig::owned(Rig::with("api-two-answers", |_, _| {}).await).await;
    let between = rig.dir.join("between");
    hold(&between);
    let first = json!({"text":"Hand-back\nLine two\nDECISION: blocked"}).to_string();
    let last = json!({"text":"Nothing left to do."}).to_string();
    let path = between.to_string_lossy();
    let marker = step("waiting for the command");
    let asked = rig.dir.join("asked");
    let starts = asked.to_string_lossy();
    let words = [
        "swallow", "append", &starts, "asked", "say", &first, "say", &marker, "held", &path, "worker", "say",
        &last,
    ];
    rig.send("/api/packages", json!({"source": package("twice", &words)})).await;
    let agents = json!([
        {"title":"worker", "role":"worker", "count":1, "adapter":"twice"},
        {"title":"reviewer", "role":"reviewer", "count":0, "adapter":"twice"}
    ]);
    shop(&rig, json!({"agents":agents, "asks_first":""})).await;
    crate::fleets::change(&rig, "agents", "worker", json!({"outlives":"on"})).await;
    let gate = json!({"title":"Gate", "stage":"work", "order":15, "does":"std/run", "command":"exit 0"});
    crate::fleets::add_row(&rig, "segments", gate).await;
    let id = add(&rig, "Add a cart", &[]).await;
    move_card(&rig, &id, "ready", None).await;
    said(&mut rig.follow("agent.output"), "waiting for the command").await;
    if restart {
        rig.restart().await;
    }
    let_go("the worker between answers", &between).await;

    let card = id.clone();
    let left = rig.event("card.left", move |event| event.data["card"] == card).await;
    assert_eq!(left.data["as"], "blocked");
    assert_eq!(std::fs::read_to_string(asked).unwrap().lines().count(), 1);
    assert_eq!(crate::fleets::card(&rig, &id).await["status"], "doing");
    let expected = "Hand-back\nLine two\n\nNothing left to do.";
    let comments = crate::leads::comments(&rig, &id, 1).await;
    assert_eq!(comments.len(), 1, "{comments:?}");
    let once = |body: &str| {
        assert!(body.contains(expected), "{body}");
        assert_eq!(body.matches("Hand-back").count(), 1);
        assert_eq!(body.matches("Nothing left to do.").count(), 1);
        assert!(!body.contains("DECISION:"));
    };
    once(&comments[0].1);
    crate::tells::heard(&rig, "on.left", left.seq).await;
    let told = crate::tells::lines(&rig, &rig.token, "blocked").await;
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!(told[0].1, 1);
    once(&told[0].0);
    let query =
        journal::EventQuery { topics: "instance.started".into(), limit: 10_000, ..Default::default() };
    assert!(!rig.said(query).await.iter().any(|event| event.data["blueprint"] == "std/run@9"));
}

#[tokio::test]
async fn two_answers_leave_one_blocked_hand_back() {
    two_answers(false).await;
}

#[tokio::test]
async fn two_answers_across_a_restart_leave_one_blocked_hand_back() {
    two_answers(true).await;
}
