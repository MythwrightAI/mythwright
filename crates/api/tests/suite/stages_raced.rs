//! The three stages as behaviours raced against the stages as blueprints.
//! The behaviours (`std/working` 18, `std/reviewing` 18, `std/planning`
//! 7) have the bare names, so a factory runs them unless told otherwise;
//! the texts are run by a comparison of each name whose one way is the
//! text's last version (`std/working@17`, …), made before the fleet is
//! brought up, as anything is raced, and the behaviours by the same
//! comparisons with a way that starts what is written. The same cards,
//! whose every outcome the stand-ins read from the title, are played each
//! way, each planned, worked and reviewed: what each card came to (where
//! it is, its history, what the channel said of it, what each agent was
//! asked, and how often each thing was said of it), what the comparisons
//! counted and how many turns the agents took have to come out the same.
//! Nothing is scored; the runs, steps and events each way took are said.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, given, params, rig_told};
use crate::lanes::{git, moved};

/// A worker, a reviewer and an architect whose stand-ins say by the card's
/// title what it comes to.
fn decides(config: &mut api::Config) {
    let works = [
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
    let looks = [
        "read",
        "where",
        "BACK",
        "(",
        "say",
        "The door is wrong.",
        "say",
        "DECISION: send_back",
        ")",
        "say",
        "It does what the card asks.",
        "say",
        "DECISION: approve",
    ];
    let plans = ["swallow", "say", "One piece: all of it.", "say", "DECISION: propose"];
    config.adapters.push(("decider".into(), crate::standin::argv(&works)));
    config.adapters.push(("judge".into(), crate::standin::argv(&looks)));
    config.adapters.push(("planner".into(), crate::standin::argv(&plans)));
}

/// The fleet: who works, reviews and plans, and a stage for each.
fn fleet() -> Value {
    let mut said = params(json!({}));
    said["agents"][0]["adapter"] = json!("decider");
    said["agents"][1]["adapter"] = json!("judge");
    let architect =
        json!({ "title": "architect", "role": "architect", "adapter": "planner", "permission": "read" });
    said["agents"].as_array_mut().unwrap().push(architect);
    let plan =
        json!({ "title": "plan", "column": "draft", "does": "plan", "role": "architect", "pass": "ready" });
    said["stages"].as_array_mut().unwrap().insert(0, plan);
    said
}

/// How long nothing more is written of a card's history before it is read.
const QUIET: std::time::Duration = std::time::Duration::from_millis(500);

/// The stages' texts, each by the version it last shipped at, and what an
/// instance of the behaviour is called.
const TEXTS: [(&str, &str, &str); 3] = [
    ("std/working", "17", "std/working@18"),
    ("std/reviewing", "18", "std/reviewing@19"),
    ("std/planning", "6", "std/planning@7"),
];

/// A comparison of each stage's name with one way, `way`: the text's last
/// version, or what is written (the behaviour).
async fn ways(rig: &Rig, way: &str) {
    for (at, (name, version, _)) in TEXTS.iter().enumerate() {
        let one = match way {
            "text" => json!({ "name": way, "blueprint": name, "version": version }),
            _ => json!({ "name": way }),
        };
        let asked = json!({ "name": format!("stage-{at}"), "project": "shop", "of": name, "ways": [one] });
        let started = rig.send("/api/comparisons", asked).await;
        assert_eq!(started["of"], *name, "{started}");
    }
}

/// A `shop` project that is a repository, with a board, the comparisons
/// of the stages going `way`, and then the fleet: the project's folder.
async fn shop(rig: &Rig, way: &str) -> PathBuf {
    let project = rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let dir = PathBuf::from(project["path"].as_str().unwrap());
    git(&dir, &["init", "--quiet", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "first"]);
    let columns = ["draft", "ready", "doing", "review", "done"];
    let board = json!({ "blueprint": "std/board", "project": "shop", "params": { "columns": columns }, "wait": true });
    let applied = rig.send("/api/apply", board).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    ways(rig, way).await;
    let request = json!({ "blueprint": "std/fleet", "project": "shop", "params": fleet(), "wait": true });
    let applied = rig.send("/api/apply", request).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    // Its stages are started, not yet up: a card added while one looks
    // at its column as it comes up is said to be due once more, or not.
    crate::observed::heard_out(rig).await;
    dir
}

/// Waits for `id` to come to what its title says: done, waiting on its
/// question, left by its worker, or left in review having been sent back
/// as often as it may be.
async fn settled(rig: &Rig, id: &str, title: &str) {
    let card = id.to_string();
    let topic = match title {
        t if t.contains("ASKS") => "card.asked",
        t if t.contains("REFUSED") || t.contains("BACK") => "card.left",
        _ => {
            moved(rig, id, "done", 0).await;
            return;
        }
    };
    rig.event(topic, move |event| event.data["card"] == card.as_str()).await;
    if !title.contains("BACK") {
        // And until its round is over and the stage has taken in what it came to.
        let key = format!("round-{id}");
        rig.event("instance.finished", move |event| event.data["key"] == key.as_str()).await;
    }
}

/// The topics said of a card that are counted for it: what the board, the
/// stages, the reviews and the pools say, and none of the runner's own.
fn counted(topic: &str) -> bool {
    ["card.", "stage.", "review.", "pool.", "after.", "board.item."].iter().any(|of| topic.starts_with(of))
}

/// How often each topic counted was said of each card.
async fn said_of(rig: &Rig) -> BTreeMap<String, BTreeMap<String, u64>> {
    let query = journal::EventQuery { limit: 100_000, ..Default::default() };
    let mut of: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for event in rig.said(query).await {
        if !counted(&event.topic) {
            continue;
        }
        let data = &event.data;
        let card = ["card", "id", "about", "as"]
            .iter()
            .find_map(|key| data[*key].as_str().filter(|one| one.starts_with("shop-")));
        if let Some(card) = card {
            *of.entry(card.to_string()).or_default().entry(event.topic.clone()).or_default() += 1;
        }
    }
    of
}

/// What came of `id`, written so that another card's is the same where it
/// came to the same.
async fn came_of(rig: &Rig, id: &str, title: &str, dir: &Path, asked: &BTreeMap<&str, Vec<String>>) -> Value {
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
    let prompts: BTreeMap<&str, Vec<String>> = asked
        .iter()
        .map(|(who, all)| {
            (*who, all.iter().filter(|one| one.contains(title)).map(|one| written(one)).collect())
        })
        .collect();
    json!({
        "status": now["status"], "again": now["more"]["again"], "plan": now["more"]["plan"],
        "history": lines, "channel": channel, "asked": prompts,
    })
}

/// `text` with the card `id` written `<card>` wherever it is named whole.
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

/// What each stage's instance ran, by its key's first word.
async fn stages(rig: &Rig) -> BTreeMap<String, String> {
    let instances = rig.read("/api/instances?limit=1000").await;
    let mut ran = BTreeMap::new();
    for one in instances["instances"].as_array().unwrap() {
        let key = one["key"].as_str().unwrap_or_default();
        if let Some(stage) = ["working-", "reviewing-", "planning-"].iter().find(|of| key.starts_with(**of)) {
            ran.insert(
                stage.trim_end_matches('-').to_string(),
                one["blueprint"].as_str().unwrap_or_default().into(),
            );
        }
    }
    ran
}

/// How often `name` was measured in all.
async fn measured(rig: &Rig, name: &str) -> u64 {
    let answer = rig.read(&format!("/api/metrics?name={name}")).await;
    answer["series"].as_array().unwrap().iter().filter_map(|one| one["total"]["count"].as_u64()).sum()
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

/// The cards of `titles` played one after another with the stages as
/// `way` goes: what came of each, what the comparisons counted, the
/// agents' turns, and the runs, steps and events of it all.
async fn played(way: &str, titles: &[&str], rows: &[Value]) -> Value {
    let (rig, _) = rig_told(decides).await;
    let dir = shop(&rig, way).await;
    for row in rows {
        crate::fleets::add_row(&rig, "segments", row.clone()).await;
    }
    let mut cards = Vec::new();
    for title in titles {
        let id = add(&rig, title, &[]).await;
        settled(&rig, &id, title).await;
        cards.push((id, title.to_string()));
    }
    // Each stage ran as its way says.
    let ran = stages(&rig).await;
    for (name, _, behaviour) in TEXTS {
        let stage = name.trim_start_matches("std/");
        let meant = if way == "text" { name } else { behaviour };
        assert_eq!(ran.get(stage).map(String::as_str), Some(meant), "{ran:?} going {way}");
    }
    // The last card is settled as it is moved to done, and its stage goes
    // on after that (its place tidied, what it kept taken off the card):
    // read before that was over, a card was updated fewer times one way.
    crate::observed::heard_out(&rig).await;
    let mut written = rig.follow("collection.history");
    while tokio::time::timeout(QUIET, written.next()).await.is_ok() {}
    let mut asked = BTreeMap::new();
    for who in ["shop-worker-1", "shop-reviewer-1", "shop-architect-1"] {
        asked.insert(who, given(&rig, who).await);
    }
    let said = said_of(&rig).await;
    let mut came = Vec::new();
    for (id, title) in &cards {
        let mut one = came_of(&rig, id, title, &dir, &asked).await;
        one["said"] = json!(said.get(id.as_str()).cloned().unwrap_or_default());
        came.push(one);
    }
    // What the comparisons counted of what came of things, which has to
    // be the same; and what each stage cost as the runner measures it
    // under its comparison (its runs, steps and askings), which is said.
    let (mut counted, mut cost) = (Vec::new(), serde_json::Map::new());
    for (at, (stage, _, _)) in TEXTS.iter().enumerate() {
        let shown = rig.read(&format!("/api/comparisons/stage-{at}")).await;
        for one in shown["measured"].as_array().unwrap() {
            let said = |label: &str| one["labels"][label].as_str().unwrap_or_default().to_string();
            let (name, count) =
                (one["name"].as_str().unwrap_or_default(), one["total"]["count"].as_u64().unwrap_or(0));
            match name {
                "system.comparison.came" => {
                    counted.push(format!("{at} {} {} {count}", said("counted"), said("came")))
                }
                _ => drop(cost.insert(format!("{stage} {name}"), json!(count))),
            }
        }
    }
    counted.sort();
    let turns = measured(&rig, "agent.turn").await;
    let all = rig.said(journal::EventQuery { limit: 100_000, ..Default::default() }).await;
    let runs = all.iter().filter(|event| event.topic == "run.finished").count();
    let figures =
        json!({ "runs": runs, "steps": measured(&rig, "step").await, "events": all.len(), "stages": cost });
    json!({ "cards": came, "counted": counted, "turns": turns, "figures": figures })
}

#[tokio::test]
async fn the_stages_as_behaviours_come_to_what_the_stages_as_blueprints_come_to_on_the_same_cards() {
    let titles = ["Add a cart", "ASKS about a till", "REFUSED a shelf", "BACK a door", "Add a sign"];
    let mut text = played("text", &titles, &[]).await;
    let mut behaviour = played("behaviour", &titles, &[]).await;
    let (by_text, by_behaviour) = (text["figures"].take(), behaviour["figures"].take());
    println!("raced: {text}\nfigures: text {by_text}, behaviour {by_behaviour}");
    assert_eq!(differs(&text, &behaviour), Vec::<String>::new());
    let statuses: Vec<&Value> = text["cards"].as_array().unwrap().iter().map(|one| &one["status"]).collect();
    assert_eq!(statuses, ["done", "doing", "doing", "review", "done"], "{text}");
    // Each card planned once, worked, and each done one looked at.
    assert!(text["turns"].as_u64().unwrap() >= 12, "{text}");
}

#[tokio::test]
async fn the_stages_as_behaviours_go_through_what_the_project_lays_about_a_review_and_a_plan_as_the_texts_did()
 {
    let ran = crate::standin::line(&["say", "ran"]);
    let row = |title: &str, stage: &str, order: u64| json!({ "title": title, "stage": stage, "order": order, "does": "std/run", "command": ran });
    let rows = [row("Check", "review", 5), row("Announce", "review", 25), row("Note", "plan", 15)];
    let titles = ["Add a cart", "BACK a door"];
    let mut text = played("text", &titles, &rows).await;
    let mut behaviour = played("behaviour", &titles, &rows).await;
    let (by_text, by_behaviour) = (text["figures"].take(), behaviour["figures"].take());
    println!("raced with rows: {text}\nfigures: text {by_text}, behaviour {by_behaviour}");
    assert_eq!(differs(&text, &behaviour), Vec::<String>::new());
    let statuses: Vec<&Value> = text["cards"].as_array().unwrap().iter().map(|one| &one["status"]).collect();
    assert_eq!(statuses, ["done", "review"], "{text}");
    // What was laid before the review and after the plan was said of each card.
    let said = &text["cards"][0]["said"];
    assert!(said["stage.came"].as_u64().is_some_and(|came| came >= 1), "{text}");
}
