//! A project's board and fleet as behaviours raced against them as
//! blueprints. The behaviours (`std/board` 16, `std/cards` 8, `std/fleet`
//! 34, `std/arrangement` 22, `std/pool` 9, `std/role` 7, `std/agent` 3)
//! have the bare names, so a factory runs them unless told otherwise; the
//! texts are run by naming the board and the fleet by their last
//! versions (`std/board@15`, `std/fleet@33`) and by a comparison of each
//! name they start whose one way is the text's last version, made before
//! the fleet is brought up, as anything is raced. The same cards and the
//! same changes to the fleet's rows are played each way, on stand-ins
//! whose every outcome is read from the card's title: what each card came
//! to, everything the channel said, every agent's slot, every instance's
//! key and where it is, what the comparisons counted and how often each
//! thing was said have to come out the same. Nothing is scored; the runs,
//! steps and events each way took are said.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{add, card, given, rig_told};
use crate::lanes::{git, moved};

/// A worker, a reviewer and an architect whose stand-ins say by the card's
/// title what it comes to. The worker on a card that says HELD waits at
/// the file [`HELD`] of the rig's folder until it is let go.
fn decides(config: &mut api::Config) {
    let held = config.data_dir.parent().unwrap().join(HELD).to_string_lossy().into_owned();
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
        "where",
        "HELD",
        "(",
        "held",
        held.as_str(),
        "worker",
        "say",
        "I changed a file.",
        "say",
        "DECISION: done",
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

/// The file in the rig's folder that a worker on a card that says HELD
/// waits at.
const HELD: &str = "held-worker";

/// The names the board and the fleet start, each by the version its text
/// last shipped at, and what an instance of the behaviour is called.
const TEXTS: [(&str, &str, &str); 7] = [
    ("std/board", "15", "std/board@16"),
    ("std/fleet", "33", "std/fleet@34"),
    ("std/cards", "7", "std/cards@8"),
    ("std/arrangement", "21", "std/arrangement@22"),
    ("std/pool", "8", "std/pool@10"),
    ("std/role", "6", "std/role@7"),
    ("std/agent", "2", "std/agent@3"),
];

/// The fleet as a new project's starts, every agent a stand-in, with a
/// reviewer and a stage that plans.
fn fleet() -> Value {
    let agents = json!([
        { "title": "architect", "role": "architect", "count": 1, "wall": "on", "listens": true, "plans": true, "adapter": "planner", "told": "You plan." },
        { "title": "worker", "role": "worker", "count": 1, "wall": "on", "permission": "edit", "adapter": "decider", "told": "You work." },
        { "title": "reviewer", "role": "reviewer", "count": 1, "wall": "on", "permission": "read", "adapter": "judge", "told": "You look." },
    ]);
    let stages = json!([
        { "title": "plan", "column": "draft", "does": "plan", "role": "architect", "pass": "ready" },
        { "title": "work", "column": "ready", "does": "work", "role": "worker", "pass": "review" },
        { "title": "review", "column": "review", "does": "review", "role": "reviewer", "pass": "done", "fail": "doing", "rounds": 2, "merge": true, "in_flight": "finish" },
    ]);
    json!({ "project": "shop", "agents": agents, "stages": stages })
}

/// A comparison of each name the board and the fleet start with one way,
/// `way`: the text's last version, or what is written (the behaviour).
async fn ways(rig: &Rig, way: &str) {
    for (at, (name, version, _)) in TEXTS.iter().enumerate().skip(2) {
        let one = match way {
            "text" => json!({ "name": way, "blueprint": name, "version": version }),
            _ => json!({ "name": way }),
        };
        let asked = json!({ "name": format!("fleet-{at}"), "project": "shop", "of": name, "ways": [one] });
        let started = rig.send("/api/comparisons", asked).await;
        assert_eq!(started["of"], *name, "{started}");
    }
}

/// What the board or the fleet is applied as, going `way`.
fn named(way: &str, at: usize) -> String {
    let (name, version, _) = TEXTS[at];
    match way {
        "text" => format!("{name}@{version}"),
        _ => name.to_string(),
    }
}

/// A `shop` project that is a repository, with a board and a fleet going
/// `way`: the project's folder.
async fn shop(rig: &Rig, way: &str) -> PathBuf {
    let project = rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let dir = PathBuf::from(project["path"].as_str().unwrap());
    git(&dir, &["init", "--quiet", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "--quiet", "-m", "first"]);
    ways(rig, way).await;
    let columns = ["draft", "ready", "doing", "review", "done"];
    let board = json!({ "blueprint": named(way, 0), "project": "shop", "params": { "columns": columns }, "wait": true });
    let applied = rig.send("/api/apply", board).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let request = json!({ "blueprint": named(way, 1), "project": "shop", "params": fleet(), "wait": true });
    let applied = rig.send("/api/apply", request).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    // The fleet's run is over when it has started its stages and pools,
    // not when they have come up: a stage looks at its column as it does,
    // and a card added meanwhile was said to be due once more, or not,
    // as the look came before it or after.
    crate::observed::heard_out(rig).await;
    dir
}

/// Waits for `id` to come to what its title says.
async fn settled(rig: &Rig, id: &str, title: &str) {
    let card = id.to_string();
    let topic = match title {
        t if t.contains("ASKS") => "card.asked",
        t if t.contains("BACK") => "card.left",
        _ => {
            moved(rig, id, "done", 0).await;
            return;
        }
    };
    rig.event(topic, move |event| event.data["card"] == card.as_str()).await;
    if !title.contains("BACK") {
        let key = format!("round-{id}");
        rig.event("instance.finished", move |event| event.data["key"] == key.as_str()).await;
    }
}

/// The topics counted: what the board, the cards, the fleet, the pools
/// and the stages say, and none of the runner's own.
fn counted(topic: &str) -> bool {
    ["card.", "stage.", "review.", "pool.", "after.", "board.", "fleet.", "record.", "agent.", "channel."]
        .iter()
        .any(|of| topic.starts_with(of))
}

/// How often each topic counted was said, of each card or of the fleet.
async fn said_of(rig: &Rig) -> BTreeMap<String, BTreeMap<String, u64>> {
    let query = journal::EventQuery { limit: 100_000, ..Default::default() };
    let mut of: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for event in rig.said(query).await {
        if !counted(&event.topic) || event.topic.starts_with("agent.turn") {
            continue;
        }
        let data = &event.data;
        let card = ["card", "id", "about", "as"]
            .iter()
            .find_map(|key| data[*key].as_str().filter(|one| one.starts_with("shop-")))
            .unwrap_or("the fleet");
        *of.entry(card.to_string()).or_default().entry(event.topic.clone()).or_default() += 1;
    }
    of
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

/// Waits until every turn `pool` gave has been given back.
async fn free(rig: &Rig, pool: &str) {
    let of = |topic: &'static str| async move {
        let query = journal::EventQuery { topics: topic.into(), limit: 100_000, ..Default::default() };
        rig.said(query).await.iter().filter(|event| event.data["pool"] == pool).count()
    };
    let mut released = rig.follow("pool.released");
    crate::soon(&format!("every turn of {pool} given back"), async {
        while of("pool.granted").await > of("pool.released").await {
            released.next().await.unwrap();
        }
    })
    .await;
}

/// What came of `id`.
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
    let prompts: BTreeMap<&str, Vec<String>> = asked
        .iter()
        .map(|(who, all)| {
            (*who, all.iter().filter(|one| one.contains(title)).map(|one| written(one)).collect())
        })
        .collect();
    let fields = ["status", "rounds", "waiting", "question", "asker", "taken", "after"];
    let kept: serde_json::Map<String, Value> =
        fields.iter().map(|field| (field.to_string(), now["more"][*field].clone())).collect();
    json!({ "status": now["status"], "kept": kept, "history": lines, "asked": prompts })
}

/// Every line the project's channel said, the channel's id written as one
/// word, in the order it was said.
async fn channel(rig: &Rig) -> Vec<String> {
    let id = rig.read("/api/channels/shop").await["id"].as_str().unwrap_or("shop").to_string();
    let messages = rig.read("/api/channels/shop/messages?limit=500").await;
    let mut lines: Vec<String> = messages["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            let by = one["author"].as_str().unwrap_or_default();
            format!("{by}: {}", one["body"].as_str().unwrap_or_default().replace(&id, "<channel>"))
        })
        .collect();
    // What two stages, or a stage and the fleet, say side by side may be
    // said in either order: what was said is held, and how often.
    lines.sort();
    lines
}

/// Every agent of the project's slot, as it is set up.
async fn slots(rig: &Rig) -> Vec<Value> {
    let all = rig.read("/api/agents").await;
    let mut slots: Vec<Value> = all["agents"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["name"].as_str().is_some_and(|name| name.starts_with("shop-")))
        .map(|one| {
            let cells = [
                "name",
                "role",
                "rank",
                "active",
                "adapter",
                "model",
                "permission_mode",
                "instructions",
                "wall",
                "git",
                "reads",
                "changes",
                "secrets",
                "outlives",
                "web",
                "scopes",
                "channels",
                "project",
            ];
            Value::Object(cells.iter().map(|cell| (cell.to_string(), one[*cell].clone())).collect())
        })
        .collect();
    slots.sort_by_key(|one| one["name"].as_str().unwrap_or_default().to_string());
    slots
}

/// Every instance of the project: its key, the key of what it is under,
/// what it runs by its bare name, and whether it is there.
async fn instances(rig: &Rig) -> Vec<String> {
    let all = rig.read("/api/instances?limit=1000").await;
    let all = all["instances"].as_array().unwrap().clone();
    let key_of = |id: &Value| {
        all.iter().find(|one| one["id"] == *id).and_then(|one| one["key"].as_str()).unwrap_or("").to_string()
    };
    let mut keys: Vec<String> = all
        .iter()
        .filter(|one| one["project"] == "shop")
        .map(|one| {
            let blueprint = one["blueprint"].as_str().unwrap_or_default();
            let bare = blueprint.split('@').next().unwrap_or_default();
            // A review's and a merge's key end with where in the journal
            // what began it was said, which is each factory's own.
            let key = one["key"].as_str().unwrap_or_default();
            let key = match key.rsplit_once('-') {
                Some((before, seq))
                    if (key.starts_with("review-") || key.starts_with("merge-"))
                        && seq.parse::<u64>().is_ok() =>
                {
                    before
                }
                _ => key,
            };
            format!(
                "{key} under {} runs {bare}: {}",
                key_of(&one["parent"]),
                one["status"].as_str().unwrap_or_default()
            )
        })
        .collect();
    keys.sort();
    keys
}

/// What each instance of the names raced ran, by its bare name.
async fn ran(rig: &Rig) -> BTreeMap<String, Vec<String>> {
    let all = rig.read("/api/instances?limit=1000").await;
    let mut ran: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for one in all["instances"].as_array().unwrap() {
        let blueprint = one["blueprint"].as_str().unwrap_or_default();
        let bare = blueprint.split('@').next().unwrap_or_default();
        if TEXTS.iter().any(|(name, ..)| *name == bare) {
            ran.entry(bare.to_string()).or_default().push(blueprint.to_string());
        }
    }
    for all in ran.values_mut() {
        all.sort();
        all.dedup();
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

/// Waits until the fleet has taken a change of its rows.
async fn arranged(rig: &Rig, after: u64) {
    rig.event("fleet.arranged", move |event| event.seq > after).await;
}

/// The last event's place in the journal.
async fn now(rig: &Rig) -> u64 {
    let query = journal::EventQuery { limit: 1, ..Default::default() };
    rig.said(query).await.last().map(|event| event.seq).unwrap_or(0)
}

/// The cards and the changes played with the board and the fleet going
/// `way`: what came of each card, of the channel, of the agents and of the
/// instances, what the comparisons counted, and the runs, steps and
/// events it all took.
async fn played(way: &str) -> Value {
    let (rig, at) = rig_told(decides).await;
    let dir = shop(&rig, way).await;
    let mut cards = Vec::new();
    for title in ["Add a cart", "ASKS about a till", "BACK a door"] {
        let id = add(&rig, title, &[]).await;
        settled(&rig, &id, title).await;
        cards.push((id, title.to_string()));
    }
    // What was asked is answered by a person on the card.
    let asks = cards[1].0.clone();
    rig.send(&format!("/api/records/{asks}/comments"), json!({ "body": "Red." })).await;
    let answered = asks.clone();
    let seq = rig.event("card.answered", move |event| event.data["card"] == answered.as_str()).await.seq;
    // Taken up again with the answer, it asks again.
    let again = asks.clone();
    rig.event("card.asked", move |event| event.seq > seq && event.data["card"] == again.as_str()).await;
    let key = format!("round-{asks}");
    rig.event("instance.finished", move |event| event.seq > seq && event.data["key"] == key.as_str()).await;
    // Two cards where one is worked at a time, so that one waits its turn,
    // and a card that waits on one of them until it is done. The first is
    // added once every turn of the column is given back, and its worker
    // holds its place until the second waits for one: so it is the second
    // that waits each way. Added together, the two were planned
    // side by side, and which came to the column first was chance.
    free(&rig, "shop/ready").await;
    let hold = at.join(HELD);
    crate::hold(&hold);
    let (signed, shelved) = ("Add a sign, HELD", "Add a shelf");
    let sign = add(&rig, signed, &[]).await;
    let first = sign.clone();
    rig.event("pool.granted", move |event| {
        event.data["pool"] == "shop/ready" && event.data["as"] == first.as_str()
    })
    .await;
    let shelf = add(&rig, shelved, &[]).await;
    let till = add(&rig, "Add a till", &[shelf.as_str()]).await;
    // Let go once the second is said to wait, and not before: what says
    // that a card waits and what says its turn came are two instances,
    // each hearing its pool, so a place given at once after it was asked
    // for was now and then said to have come before the wait was said.
    let second = shelf.clone();
    rig.event("card.waiting", move |event| event.data["card"] == second.as_str()).await;
    crate::let_go("the worker on the first card to be held", &hold).await;
    for (id, title) in [(sign, signed), (shelf, shelved), (till, "Add a till")] {
        settled(&rig, &id, title).await;
        cards.push((id, title.into()));
    }
    // The fleet's rows changed: more who review, a row called what another
    // is, a stage for a role nobody has, and that stage taken away.
    let mark = now(&rig).await;
    crate::fleets::change(&rig, "agents", "reviewer", json!({ "count": 2 })).await;
    arranged(&rig, mark).await;
    let mark = now(&rig).await;
    crate::fleets::add_row(
        &rig,
        "agents",
        json!({ "title": "worker", "role": "worker", "adapter": "decider" }),
    )
    .await;
    arranged(&rig, mark).await;
    let mark = now(&rig).await;
    crate::fleets::add_row(
        &rig,
        "stages",
        json!({ "title": "test", "column": "test", "does": "review", "role": "tester" }),
    )
    .await;
    arranged(&rig, mark).await;
    let mark = now(&rig).await;
    crate::fleets::remove_row(&rig, "stages", "test").await;
    arranged(&rig, mark).await;
    // A pool told to start nothing for now, and to go on.
    rig.send("/api/emit/pool.pause", json!({ "pool": "shop/ready", "why": "the bill is being looked at" }))
        .await;
    rig.event("pool.paused", |_| true).await;
    let mark = now(&rig).await;
    rig.send("/api/emit/pool.resume", json!({ "pool": "shop/ready" })).await;
    rig.event("pool.fill", move |event| event.seq > mark).await;
    // And a reviewer fewer, whose agent leaves.
    let mark = now(&rig).await;
    crate::fleets::change(&rig, "agents", "reviewer", json!({ "count": 1 })).await;
    arranged(&rig, mark).await;
    // What the last change set going is over before anything is read: the
    // pool going on fills its column, and the reviewer fewer leaves.
    crate::observed::heard_out(&rig).await;
    let mut written = rig.follow("collection.history");
    while tokio::time::timeout(std::time::Duration::from_millis(500), written.next()).await.is_ok() {}
    // Each name raced ran as its way says.
    let ran = ran(&rig).await;
    for (name, _, behaviour) in TEXTS {
        let meant = if way == "text" { name.to_string() } else { behaviour.to_string() };
        assert_eq!(ran.get(name).map(|all| all.as_slice()), Some(&[meant][..]), "{ran:?} going {way}");
    }
    let mut asked = BTreeMap::new();
    for who in ["shop-worker-1", "shop-reviewer-1", "shop-reviewer-2", "shop-architect-1"] {
        asked.insert(who, given(&rig, who).await);
    }
    let said = said_of(&rig).await;
    let mut came = Vec::new();
    for (id, title) in &cards {
        let mut one = came_of(&rig, id, title, &dir, &asked).await;
        one["said"] = json!(said.get(id.as_str()).cloned().unwrap_or_default());
        came.push(one);
    }
    let mut counted = Vec::new();
    for at in 2..TEXTS.len() {
        let shown = rig.read(&format!("/api/comparisons/fleet-{at}")).await;
        for one in shown["measured"].as_array().unwrap() {
            let label = |name: &str| one["labels"][name].as_str().unwrap_or_default().to_string();
            if one["name"] == "system.comparison.came" {
                let count = one["total"]["count"].as_u64().unwrap_or(0);
                counted.push(format!("{at} {} {} {count}", label("counted"), label("came")));
            }
        }
    }
    counted.sort();
    let all = rig.said(journal::EventQuery { limit: 100_000, ..Default::default() }).await;
    let runs = all.iter().filter(|event| event.topic == "run.finished").count();
    let figures = json!({ "runs": runs, "steps": measured(&rig, "step").await, "events": all.len() });
    json!({
        "cards": came,
        "fleet": said.get("the fleet").cloned().unwrap_or_default(),
        "channel": channel(&rig).await,
        "slots": slots(&rig).await,
        "instances": instances(&rig).await,
        "counted": counted,
        "turns": measured(&rig, "agent.turn").await,
        "figures": figures,
    })
}

#[tokio::test]
async fn the_board_and_the_fleet_as_behaviours_come_to_what_they_came_to_as_blueprints_on_the_same_work() {
    let mut text = played("text").await;
    let mut behaviour = played("behaviour").await;
    let (by_text, by_behaviour) = (text["figures"].take(), behaviour["figures"].take());
    println!("raced: {text}\nfigures: text {by_text}, behaviour {by_behaviour}");
    assert_eq!(differs(&text, &behaviour), Vec::<String>::new());
    let statuses: Vec<&Value> = text["cards"].as_array().unwrap().iter().map(|one| &one["status"]).collect();
    assert_eq!(statuses, ["done", "doing", "review", "done", "done", "done"], "{text}");
    // The fleet said it was up, and what each change of its rows came to.
    let lines = text["channel"].as_array().unwrap();
    for said in [
        "is up",
        "Two rows of the fleet's agents are called worker",
        "no row of the fleet's agents has that role",
        "A stage of the fleet was taken away",
        "No new work is being started for now",
    ] {
        assert!(lines.iter().any(|line| line.as_str().unwrap_or_default().contains(said)), "{said}: {text}");
    }
}
