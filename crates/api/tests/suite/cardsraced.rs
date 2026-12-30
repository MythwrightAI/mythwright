//! `std/cards` 10 raced against 9 (card 1806): 10 is 9 that says an event
//! before it takes off the card's row what the event is about, so that one
//! it may not say leaves the row as it was, and says so on the card. Where
//! it may say all of them it is to do what 9 did, at what 9 cost, but for
//! that order: whoever hears the event of 9 may read a row emptied already.
//!
//! The same work is played twice, each in a factory of its own, on a board
//! of the owner's, who may say every event. A board has one `std/cards`, so
//! the two ways are two factories rather than two ways of one comparison.
//! Each is brought to its version alike: the factory is stopped at rest, the
//! version written into its rows, and started. A worker on the stand-in
//! then has three things to do with: a card that waited on another and is
//! freed, one it asks about and is answered on, and one that is worked and
//! passed by a person.
//!
//! What is to be equal is each card's row, what the board said of it, the
//! lines of its history, what the worker was told, and the runs and steps it
//! took. The order of the two pairs, event and row, is asserted for each
//! version by itself: a race that ran one version twice fails there.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{card, detailed, given, shop};
use crate::lanes::{WORKER, move_card, moved};
use crate::simulation::rested;

/// Every event the board says itself.
const SAID: &str =
    "card.finished,cards.measured,after.again,card.freed,after.clear,card.waiting,card.answered";

/// The worker: it asks about the card called so, does it once it is told, and does every other at once.
const WORKS: &[&str] = &[
    "read",
    "where",
    "it has been answered",
    "(",
    "append",
    "CHANGES.md",
    "without tax",
    "say",
    "I showed it without tax.",
    "say",
    "DECISION: done",
    ")",
    "where",
    "Price the shelf",
    "(",
    "say",
    "Which total: with tax, or without?",
    "say",
    "DECISION: ask",
    ")",
    "append",
    "CHANGES.md",
    "changed",
    "say",
    "I changed a file.",
    "say",
    "DECISION: done",
];

/// What one version came to.
struct Came {
    /// All that is to be equal, by what it is.
    equal: BTreeMap<&'static str, Value>,
    /// Whether the event was said before the row was emptied: of a card that is freed, and of one that is answered.
    said_first: (bool, bool),
}

/// The board's `std/cards`: its id and the version it runs.
async fn cards(rig: &Rig) -> (String, String) {
    let all = rig.read("/api/processes?project=shop&live=true&limit=500").await;
    let mut found = all["instances"].as_array().unwrap().iter().filter_map(|one| {
        let version = one["blueprint"].as_str()?.strip_prefix("std/cards@")?;
        Some((one["id"].as_str()?.to_string(), version.to_string()))
    });
    let one = found.next().unwrap_or_else(|| panic!("no std/cards: {all}"));
    assert!(found.next().is_none(), "one board has one: {all}");
    one
}

/// The ids of the runs the process `id` made.
async fn runs(rig: &Rig, id: &str) -> Vec<String> {
    let all = rig.read(&format!("/api/runs?instance={id}&limit=500")).await;
    let all = all["runs"].as_array().unwrap();
    assert!(all.len() < 500, "every run is read");
    all.iter().map(|run| run["id"].as_str().unwrap().to_string()).collect()
}

/// Waits until the worker has said something on the card `id` after `mark`.
async fn reported(rig: &Rig, id: &str, mark: u64) {
    let by = format!("agent:{WORKER}");
    rig.event("record.commented", |event| {
        event.seq > mark && event.data["id"] == id && event.data["by"] == by
    })
    .await;
}

/// Waits until the card `id` was worked after `mark` and its worker reported on it, then passes it as a person does,
/// which ends what waits an hour for somebody to answer the report (`std/asks`): the factory comes to rest.
async fn passed(rig: &Rig, id: &str, mark: u64) {
    moved(rig, id, "review", mark).await;
    reported(rig, id, mark).await;
    move_card(rig, id, "done", None).await;
    rested(rig).await;
}

/// Whether `topic` was said of the card `id` after `mark` before `field` of its row was next written.
async fn said_first(rig: &Rig, id: &str, mark: u64, topic: &str, field: &str) -> bool {
    let of = async |topics: &str| {
        let query =
            journal::EventQuery { topics: topics.into(), after: mark, limit: 10_000, ..Default::default() };
        rig.said(query).await
    };
    let said = of(topic).await.into_iter().find(|event| event.data["card"] == id);
    let written = of("board.item.updated")
        .await
        .into_iter()
        .find(|event| event.data["id"] == id && event.data["changed"] == json!([field]));
    let said = said.unwrap_or_else(|| panic!("{topic} was not said of {id}"));
    said.seq < written.unwrap_or_else(|| panic!("{field} of {id} was not written")).seq
}

/// The work, on a board whose `std/cards` is at `version`.
async fn played(version: &str) -> Came {
    let rig = Rig::with(&format!("api-cardsraced-{version}"), |config, _| {
        config.adapters.push(("writer".into(), crate::standin::argv(WORKS)));
    })
    .await;
    let mut rig = Rig::owned(rig).await;
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "writer" },
        { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": "writer" },
    ]);
    // What the worker says of a card is said on the card, as it is where nobody says otherwise.
    shop(&rig, json!({ "agents": agents, "asks_first": "" })).await;
    rested(&rig).await;
    let before: BTreeSet<String> = runs(&rig, &cards(&rig).await.0).await.into_iter().collect();
    rig.stop().await;
    let at =
        format!("behaviour = 'std/cards@{version}', source = 'behaviour:std/cards@{version}', text = NULL");
    assert_eq!(crate::upgraded::left_as(&rig, "cards", &at), 1);
    rig.start().await;
    rested(&rig).await;
    let (id, runs_at) = cards(&rig).await;
    assert_eq!(runs_at, version);

    // A card waits on another, and is freed.
    let floor = detailed(&rig, "Lay the floor").await;
    let body = json!({ "title": "Add a cart", "body": "Show the total.", "fields": { "after": [floor] } });
    let cart = rig.send("/api/board/shop/items", body).await["id"].as_str().unwrap().to_string();
    let mark = rig.mark();
    move_card(&rig, &cart, "ready", None).await;
    rig.event("card.waiting", |event| event.seq > mark && event.data["card"] == cart.as_str()).await;
    rested(&rig).await;
    let freed = rig.mark();
    move_card(&rig, &floor, "done", None).await;
    passed(&rig, &cart, freed).await;

    // A question is asked on a card, and answered there.
    let shelf = detailed(&rig, "Price the shelf").await;
    let mark = rig.mark();
    move_card(&rig, &shelf, "ready", None).await;
    rig.event("board.item.updated", |event| {
        event.seq > mark && event.data["id"] == shelf.as_str() && event.data["changed"] == json!(["question"])
    })
    .await;
    reported(&rig, &shelf, mark).await;
    let answered = rig.mark();
    rig.send(&format!("/api/records/{shelf}/comments"), json!({ "body": "Without tax." })).await;
    // Read once the run that says the answer is over: a person's move takes off a question that was left there.
    let run = rig
        .event("card.answered", |event| event.seq > answered && event.data["card"] == shelf.as_str())
        .await
        .source
        .run
        .clone();
    rig.event("run.finished", |event| event.seq > answered && event.source.run == run).await;
    let left = card(&rig, &shelf).await["more"]["question"].clone();
    passed(&rig, &shelf, answered).await;

    // A card is worked, and passed with what it came to.
    let walls = detailed(&rig, "Paint the walls").await;
    let mark = rig.mark();
    move_card(&rig, &walls, "ready", None).await;
    passed(&rig, &walls, mark).await;

    assert_eq!(cards(&rig).await, (id.clone(), version.to_string()), "the version raced did the work");
    let said_first = (
        said_first(&rig, &cart, freed, "card.freed", "waiting").await,
        said_first(&rig, &shelf, answered, "card.answered", "question").await,
    );
    let mut equal = BTreeMap::new();
    let all = [&floor, &cart, &shelf, &walls];
    let query = journal::EventQuery { topics: SAID.into(), limit: 10_000, ..Default::default() };
    let (mut rows, mut said, mut lines) = (json!({}), json!({}), json!({}));
    for one in all {
        let mut row = json!({ "on the board": card(&rig, one).await });
        row["kept"] = rig.read(&format!("/api/records/{one}")).await;
        rows[one] = row;
        let history = rig.read(&format!("/api/records/{one}/history")).await;
        let mut told: Vec<String> = history["history"].as_array().unwrap().iter().map(line).collect();
        told.sort();
        lines[one] = json!(told);
        for topic in SAID.split(',') {
            said[one][topic] = json!([]);
        }
    }
    rows[&shelf]["its question once it was answered"] = left;
    for event in rig.said(query).await {
        let of = event.data["card"].as_str().unwrap().to_string();
        said[of][event.topic.as_str()].as_array_mut().unwrap().push(event.data);
    }
    for topic in SAID.split(',') {
        assert!(all.iter().any(|one| said[*one][topic] != json!([])), "the work says `{topic}`: {said}");
    }
    // By what began them, how many runs and how many steps; one that found nothing to do is kept in no row.
    let mut took = BTreeMap::<String, (usize, usize)>::new();
    for run in runs(&rig, &id).await.iter().filter(|run| !before.contains(*run)) {
        let run = rig.read(&format!("/api/runs/{run}")).await;
        assert_eq!(run["status"], "ok", "{run}");
        let flow = took.entry(run["flow"].as_str().unwrap().to_string()).or_default();
        *flow = (flow.0 + 1, flow.1 + run["steps"].as_array().map_or(0, Vec::len));
    }
    equal.insert("each card's row", rows);
    equal.insert("what the board said of each card", said);
    equal.insert("each card's history", lines);
    let given = given(&rig, WORKER).await;
    assert_eq!(given.len(), 4, "a turn for each card worked, and one more for the answer: {given:?}");
    assert!(given[2].contains("The answer:\n\nWithout tax."), "{given:?}");
    equal.insert("what the worker was told", json!(given));
    equal.insert("runs and steps", json!(took));
    equal.values_mut().for_each(alike);
    Came { equal, said_first }
}

/// The times of a card's row and of its measures, each a number of milliseconds.
const TIMES: [&str; 7] = ["created", "updated", "edited", "added", "done", "whole_ms", "work_ms"];

/// `value` without what no two factories have alike, and nothing else: a time is said to be there and not which; the
/// account of the one person of each is said to be an account; and so is a commit in a line of history (`said`).
fn alike(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            for (key, value) in fields {
                match value {
                    Value::Number(_) if TIMES.contains(&key.as_str()) => *value = json!("a time"),
                    // How long a card was in each column of the board.
                    Value::Object(columns) if key == "columns" => {
                        columns
                            .values_mut()
                            .filter(|one| one.is_number())
                            .for_each(|one| *one = json!("a time"));
                    }
                    _ => alike(value),
                }
            }
        }
        Value::Array(all) => all.iter_mut().for_each(alike),
        Value::String(text) if text.starts_with("user:acct_") => *text = "user:acct".into(),
        _ => {}
    }
}

/// A line of a card's history, with each commit it names (seven letters of its name) said to be one.
fn line(said: &Value) -> String {
    let text = format!("{} · {} · {}", said["topic"], said["who"], said["said"]);
    let commit = |word: &str| {
        let word = word.trim_end_matches([',', ':']);
        word.len() == 7 && word.chars().all(|one| one.is_ascii_hexdigit())
    };
    text.split(' ').map(|word| if commit(word) { "a-commit" } else { word }).collect::<Vec<_>>().join(" ")
}

/// Where `nine` and `ten` differ: each place, with what is there in each.
fn differ(at: &str, nine: &Value, ten: &Value, found: &mut Vec<String>) {
    match (nine, ten) {
        (Value::Object(one), Value::Object(other)) => {
            for key in one.keys().chain(other.keys()).collect::<BTreeSet<_>>() {
                differ(&format!("{at}/{key}"), &nine[key], &ten[key], found);
            }
        }
        (Value::Array(one), Value::Array(other)) if one.len() == other.len() => {
            for (nth, (one, other)) in one.iter().zip(other).enumerate() {
                differ(&format!("{at}/{nth}"), one, other, found);
            }
        }
        _ if nine == ten => {}
        _ => found.push(format!("{at}\n   9: {nine}\n  10: {ten}")),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn version_ten_does_what_version_nine_did_but_says_an_event_before_it_empties_the_row() {
    let (nine, ten) = (played("9").await, played("10").await);
    let took = "runs and steps";
    println!("{took}: 9 {}, 10 {}", nine.equal[took], ten.equal[took]);
    println!("said before the row was emptied: 9 {:?}, 10 {:?}", nine.said_first, ten.said_first);
    let mut found = Vec::new();
    for (what, one) in &nine.equal {
        differ(what, one, &ten.equal[what], &mut found);
    }
    assert!(found.is_empty(), "9 and 10 came to something else:\n{}", found.join("\n"));
    assert_eq!((nine.said_first, ten.said_first), ((false, false), (true, true)), "freed, and answered");
}
