//! The card's round as behaviours raced against the round as blueprints.
//! The behaviours (`std/lane-round` 16, going through `std/work` 12,
//! `std/turn` 9, `std/keep` 3, `std/send` 3, and `std/run` 9 for a row's
//! command) have the bare names, so a factory runs them unless told
//! otherwise; the texts are run by a comparison of each name whose one way
//! is the text's last version (`std/lane-round@15`, …), as anything is
//! raced, and the round as behaviours by the same comparisons with a way
//! that starts what is written. The same cards, whose every outcome the
//! worker's stand-in reads from the title, are played each way: what each
//! card came to (where it is, its history, what the channel said of it,
//! what its agent was asked), what the comparisons counted and how many
//! turns its agent took have to come out the same. Nothing is scored.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, add_row, card, given, params, rig_told, shop};
use crate::lanes::{move_card, moved};

/// A worker whose stand-in says by the card's title what it comes to:
/// asks, is refused what it needed, or does the work.
fn decides(config: &mut api::Config) {
    let words = [
        "read",
        "append",
        "CHANGES.md",
        "changed",
        "where",
        "ASKS",
        "(",
        "say",
        "What colour is the cart?",
        "say",
        "DECISION: ask",
        ")",
        "where",
        "REFUSED",
        "(",
        "say",
        "I was refused the network.",
        "say",
        "DECISION: blocked",
        ")",
        "say",
        "I changed a file.",
        "say",
        "DECISION: done",
    ];
    config.adapters.push(("decider".into(), crate::standin::argv(&words)));
}

/// The fleet with the deciding worker.
fn fleet(push: bool) -> Value {
    let mut said = params(json!({ "push": push }));
    said["agents"][0]["adapter"] = json!("decider");
    json!({ "agents": said["agents"], "push": push })
}

/// How long nothing more is written of a card's history before it is read.
const QUIET: std::time::Duration = std::time::Duration::from_millis(500);

/// The round's texts, each by the version it last shipped at.
const TEXTS: [(&str, &str); 6] = [
    ("std/lane-round", "15"),
    ("std/work", "11"),
    ("std/turn", "8"),
    ("std/keep", "2"),
    ("std/send", "2"),
    ("std/run", "8"),
];

/// A comparison of each of the round's names with one way, `way`: the
/// text's last version, or what is written (the behaviour). Every card's
/// round, and everything in it, then goes that way.
async fn ways(rig: &Rig, way: &str) {
    for (at, (name, version)) in TEXTS.iter().enumerate() {
        let one = match way {
            "text" => json!({ "name": way, "blueprint": name, "version": version }),
            _ => json!({ "name": way }),
        };
        let mut asked = json!({ "name": format!("round-{at}"), "project": "shop", "of": name, "per": "item", "ways": [one] });
        if at == 0 {
            asked["counts"] = json!("cards");
        }
        let started = rig.send("/api/comparisons", asked).await;
        assert_eq!(started["of"], *name, "{started}");
    }
}

/// Waits for `id` to come to what its title says: done, waiting on its
/// question, or left for a person.
async fn settled(rig: &Rig, id: &str, title: &str) {
    let card = id.to_string();
    let topic = match title {
        t if t.contains("ASKS") => "card.asked",
        t if t.contains("REFUSED") => "card.left",
        _ => {
            moved(rig, id, "done", 0).await;
            return;
        }
    };
    rig.event(topic, move |event| event.data["card"] == card.as_str()).await;
    // And until its round is over and the stage has taken in what it came to.
    let key = format!("round-{id}");
    rig.event("instance.finished", move |event| event.data["key"] == key.as_str()).await;
}

/// What came of `id`, written so that another card's is the same where it
/// came to the same: where it is, what its history and the channel say of
/// it, and what its worker was asked.
async fn came_of(rig: &Rig, id: &str, dir: &Path, asked: &[String]) -> Value {
    let channel = rig.read("/api/channels/shop").await["id"].as_str().unwrap_or("shop").to_string();
    let written = |text: &str| {
        plain(text, id).replace(&dir.to_string_lossy().into_owned(), "<shop>").replace(&channel, "<channel>")
    };
    let now = card(rig, id).await;
    let history = rig.read(&format!("/api/records/{id}/history")).await;
    let lines: Vec<String> = history["history"]
        .as_array()
        .map(|all| all.iter().map(|one| written(one["said"].as_str().unwrap_or_default())).collect())
        .unwrap_or_default();
    let messages = rig.read("/api/channels/shop/messages").await;
    let channel: Vec<String> = messages["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["body"].as_str().unwrap_or_default())
        .filter(|body| plain(body, id) != *body)
        .map(written)
        .collect();
    let prompts: Vec<String> =
        asked.iter().filter(|one| one.contains(&format!("Card {id}:"))).map(|one| written(one)).collect();
    json!({
        "status": now["status"], "again": now["more"]["again"], "history": lines, "channel": channel,
        "asked": prompts,
    })
}

/// `text` with the card `id` written `<card>` wherever it is named whole
/// (not `shop-10` for `shop-1`).
fn plain(text: &str, id: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(id) {
        let after = &rest[at + id.len()..];
        let whole = !after.starts_with(|c: char| c.is_ascii_digit());
        out.push_str(&rest[..at]);
        out.push_str(if whole { "<card>" } else { id });
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Which round each card was worked by, by the blueprint its instance ran.
async fn rounds(rig: &Rig) -> BTreeMap<String, Vec<String>> {
    let instances = rig.read("/api/instances?limit=1000").await;
    let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for one in instances["instances"].as_array().unwrap() {
        let key = one["key"].as_str().unwrap_or_default();
        if let Some(card) = key.strip_prefix("round-") {
            by.entry(card.to_string())
                .or_default()
                .push(one["blueprint"].as_str().unwrap_or_default().into());
        }
    }
    by
}

/// How much of `name` was measured under each way of the comparison.
async fn measured(rig: &Rig, name: &str) -> BTreeMap<String, u64> {
    let path = format!("/api/metrics?name={name}&by=way&labels=compared:round-0");
    let answer = rig.read(&path).await;
    answer["series"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (
                one["labels"]["way"].as_str().unwrap_or_default().to_string(),
                one["total"]["count"].as_u64().unwrap(),
            )
        })
        .collect()
}

/// Where two values differ: each path, with what each has there.
fn differs(text: &Value, behaviour: &Value) -> Vec<String> {
    fn walk(path: String, a: &Value, b: &Value, out: &mut Vec<String>) {
        match (a, b) {
            (Value::Object(a), Value::Object(b)) => {
                let keys: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
                for key in keys {
                    let none = Value::Null;
                    walk(
                        format!("{path}.{key}"),
                        a.get(key).unwrap_or(&none),
                        b.get(key).unwrap_or(&none),
                        out,
                    );
                }
            }
            (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
                for (at, (a, b)) in a.iter().zip(b).enumerate() {
                    walk(format!("{path}[{at}]"), a, b, out);
                }
            }
            (a, b) if a != b => out.push(format!("{path}: text {a} / behaviour {b}")),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(String::new(), text, behaviour, &mut out);
    out
}

/// The cards of `titles` played one after another with the round as
/// `way` goes: what came of each, what the comparison of the round counted
/// of them, its agent's turns and the steps of it all.
async fn played(way: &str, titles: &[&str], push: bool, row: Option<Value>) -> Value {
    let (rig, _) = rig_told(decides).await;
    let dir = shop(&rig, fleet(push)).await;
    if push {
        let remote = rig.dir.join("remote.git");
        crate::lanes::git(&rig.dir, &["init", "--quiet", "--bare", remote.to_str().unwrap()]);
        crate::lanes::git(&dir, &["remote", "add", "origin", remote.to_str().unwrap()]);
    }
    if let Some(row) = row {
        add_row(&rig, "segments", row).await;
    }
    ways(&rig, way).await;
    let mut cards = Vec::new();
    for title in titles {
        let id = add(&rig, title, &[]).await;
        move_card(&rig, &id, "ready", None).await;
        settled(&rig, &id, title).await;
        cards.push(id);
    }
    // Each card's round ran as its way says, and no other.
    let meant = if way == "text" { "std/lane-round" } else { "std/lane-round@16" };
    for (card, ran) in rounds(&rig).await {
        assert!(ran.iter().all(|one| one == meant), "{card} was worked by {ran:?} going {way}");
    }
    let worked = given(&rig, "shop-worker-1").await;
    // A card's history is written as what it says is heard: read once no
    // more has been written for a while.
    let mut written = rig.follow("collection.history");
    while tokio::time::timeout(QUIET, written.next()).await.is_ok() {}
    let mut came = Vec::new();
    for id in &cards {
        came.push(came_of(&rig, id, &dir, &worked).await);
    }
    let shown = rig.read("/api/comparisons/round-0").await;
    let mut counted: Vec<(String, u64)> = shown["measured"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["name"] == "system.comparison.came")
        .map(|one| {
            let said = |label: &str| one["labels"][label].as_str().unwrap_or_default().to_string();
            (format!("{} {}", said("counted"), said("came")), one["total"]["count"].as_u64().unwrap())
        })
        .collect();
    counted.sort();
    let turns = measured(&rig, "agent.turn").await.remove(way);
    let steps = measured(&rig, "step").await.remove(way);
    let pushed = rig.count_of("card.pushed").await;
    json!({ "cards": came, "counted": counted, "turns": turns, "pushed": pushed, "steps": steps })
}

#[tokio::test]
async fn the_round_as_behaviours_comes_to_what_the_round_as_blueprints_comes_to_on_the_same_cards() {
    let titles = ["Add a cart", "ASKS about a till", "REFUSED a shelf", "Add a door", "Add a sign"];
    let mut text = played("text", &titles, false, None).await;
    let mut behaviour = played("behaviour", &titles, false, None).await;
    let (by_text, by_behaviour) = (text["steps"].take(), behaviour["steps"].take());
    println!("raced: {text}\nsteps: text {by_text}, behaviour {by_behaviour}");
    assert_eq!(differs(&text, &behaviour), Vec::<String>::new());
    let statuses: Vec<&Value> = text["cards"].as_array().unwrap().iter().map(|one| &one["status"]).collect();
    assert_eq!(statuses, ["done", "doing", "doing", "done", "done"], "{text}");
    assert!(text["counted"].as_array().is_some_and(|all| !all.is_empty()), "{text}");
    assert_eq!(text["turns"], 5, "{text}");
}

#[tokio::test]
async fn a_round_as_behaviours_sends_its_branch_and_runs_the_projects_command_as_the_texts_do() {
    // A command that passes the second time it is run for a card.
    let command = crate::standin::line(&["first", "RAN-%CARD%", "3", "say", "ran"]);
    let row = json!({ "title": "Tidy", "stage": "work", "order": 15, "does": "std/run", "command": command });
    let mut text = played("text", &["Add a cart"], true, Some(row.clone())).await;
    let mut behaviour = played("behaviour", &["Add a cart"], true, Some(row)).await;
    let (by_text, by_behaviour) = (text["steps"].take(), behaviour["steps"].take());
    println!("raced with a command: {text}\nsteps: text {by_text}, behaviour {by_behaviour}");
    assert_eq!(differs(&text, &behaviour), Vec::<String>::new());
    let card = &text["cards"][0];
    assert_eq!(
        (&card["status"], card["asked"].as_array().map(Vec::len)),
        (&json!("done"), Some(2)),
        "{text}"
    );
    assert_eq!(text["pushed"], 1, "{text}");
}
