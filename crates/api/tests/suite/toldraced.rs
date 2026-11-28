//! What tells somebody of what waits for a person, and the chain of who is
//! next for a card that waits, as behaviours raced against the texts they
//! stand in for (`std/told` 6, `std/chain` 3 and `std/chain-wait` 6,
//! against `std/told@5`, `std/chain@2` and `std/chain-wait@5`).
//!
//! The same cards are played twice, each time in a factory of its own on a
//! clock the test moves: once with a comparison of each of the three names
//! whose one way is the text's last version, once with one whose way is
//! what is written (the behaviours). A fleet attaches `std/told` and
//! `std/chain`, and what is attached is attached the way a comparison
//! says, as what a step starts is. Every event said by either instance and
//! everything below it (but the runner's own), in order and with its
//! data, the lines in each person's inbox and what was said on each card
//! have to come out the same; and the behaviours with no more runs, steps
//! or events than the texts. Nothing is scored.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use serde_json::{Map, Value, json};

use crate::Rig;
use crate::fleets::{add, fleet};
use crate::kept::person;
use crate::lanes::{git, move_card};

/// A comparison of each of `texts` (its name, the version it last shipped
/// at, and the setting each thing is given one way by) with one way:
/// the text, or what is written (the behaviour).
pub(crate) async fn ways(rig: &Rig, way: &str, texts: &[(&str, &str, &str)]) {
    for (at, (name, version, per)) in texts.iter().enumerate() {
        let one = match way {
            "text" => json!({ "name": way, "blueprint": name, "version": version }),
            _ => json!({ "name": way }),
        };
        let asked = json!({ "name": format!("raced-{at}"), "project": "shop", "of": name, "per": per, "ways": [one] });
        let started = rig.send("/api/comparisons", asked).await;
        assert_eq!(started["of"], *name, "{started}");
    }
}

/// What one instance and everything below it came to: how many runs and
/// steps, how many events, and every event but the runner's own, in
/// order, with its data as both ways can have it.
#[derive(Debug)]
pub(crate) struct Tallied {
    pub runs: usize,
    pub steps: usize,
    pub events: usize,
    pub said: Vec<(String, Value)>,
    /// How many of each topic, the runner's own too.
    pub topics: std::collections::BTreeMap<String, usize>,
}

impl Tallied {
    pub(crate) fn figures(&self) -> String {
        format!("{} runs, {} steps, {} events, {} said", self.runs, self.steps, self.events, self.said.len())
    }
}

/// The instance `root`, and what is below it, tallied.
pub(crate) async fn tallied(rig: &Rig, root: &str) -> Tallied {
    let tally = crate::hostscripts::tally(rig, root, &[]).await;
    let instances = rig.read("/api/instances?limit=5000").await;
    let instances = instances["instances"].as_array().unwrap();
    let mut tree = vec![root.to_string()];
    loop {
        let more: Vec<String> = instances
            .iter()
            .filter(|one| one["parent"].as_str().is_some_and(|parent| tree.iter().any(|id| id == parent)))
            .filter_map(|one| one["id"].as_str().map(str::to_string))
            .filter(|id| !tree.contains(id))
            .collect();
        if more.is_empty() {
            break;
        }
        tree.extend(more);
    }
    let everything = journal::EventQuery { limit: 1_000_000, ..Default::default() };
    let runner = ["instance.", "run.", "step.", "behaviour."];
    let ours: Vec<kernel::Event> = rig
        .said(everything)
        .await
        .into_iter()
        .filter(|event| event.source.instance.as_deref().is_some_and(|one| tree.iter().any(|id| id == one)))
        .collect();
    let mut topics = std::collections::BTreeMap::new();
    for event in &ours {
        *topics.entry(event.topic.clone()).or_insert(0) += 1;
    }
    let said = ours
        .iter()
        .filter(|event| !runner.iter().any(|word| event.topic.starts_with(word)))
        .map(|event| (event.topic.clone(), plain(&event.data)))
        .collect();
    Tallied { runs: tally.runs, steps: tally.steps, events: tally.events, said, topics }
}

/// What a value says beside what is made anew each time: where in the
/// journal and when, which run and step did it, and every id made up.
fn plain(value: &Value) -> Value {
    const MADE: &[&str] =
        &["seq", "ts", "at", "doing", "revision", "duration_ms", "run", "instance", "until", "since"];
    match value {
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .filter(|(key, _)| !MADE.contains(&key.as_str()))
                .map(|(key, value)| (key.clone(), plain(value)))
                .collect::<Map<String, Value>>(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(plain).collect()),
        Value::String(text) => Value::String(unmade(text)),
        other => other.clone(),
    }
}

/// `text` with each id the factory made (`in_1m8fr5kxwrams9z3`) said as `<id>`.
fn unmade(text: &str) -> String {
    let made = |word: &str| {
        word.split_once('_').is_some_and(|(kind, rest)| {
            !kind.is_empty()
                && kind.chars().all(|c| c.is_ascii_lowercase())
                && rest.len() >= 14
                && rest.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
    };
    let mut out = String::new();
    let mut word = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_alphanumeric() || c == '_' {
            word.push(c);
            continue;
        }
        out.push_str(if made(&word) { "<id>" } else { &word });
        word.clear();
        out.push(c);
    }
    out.pop();
    out
}

/// That `behaviour` said what `text` did, in the same order, and cost no
/// more: or where they first differ.
pub(crate) fn same(what: &str, text: &Tallied, behaviour: &Tallied) {
    let first = text.said.iter().zip(&behaviour.said).position(|(a, b)| a != b);
    if let Some(at) = first
        .or((text.said.len() != behaviour.said.len()).then_some(text.said.len().min(behaviour.said.len())))
    {
        let around = |said: &[(String, Value)]| {
            said.iter()
                .skip(at.saturating_sub(2))
                .take(5)
                .map(|(topic, data)| format!("{topic} {data}"))
                .collect::<Vec<_>>()
        };
        panic!(
            "{what}: what was said differs at {at} of {} / {}:\n text {:#?}\n behaviour {:#?}",
            text.said.len(),
            behaviour.said.len(),
            around(&text.said),
            around(&behaviour.said)
        );
    }
    assert!(!text.said.is_empty(), "{what}: something was said");
    assert!(
        // The events may be a few more: a text's step over a list is one
        // step said, and a behaviour's one decision for each of the list.
        behaviour.runs <= text.runs && behaviour.steps <= text.steps,
        "{what}: text {} / behaviour {}\n text {:?}\n behaviour {:?}",
        text.figures(),
        behaviour.figures(),
        text.topics,
        behaviour.topics
    );
}

/// The texts, each by the version it last shipped at, and the setting a
/// comparison of it gives each thing one way by.
const TEXTS: [(&str, &str, &str); 3] =
    [("std/told", "5", "project"), ("std/chain", "2", "project"), ("std/chain-wait", "5", "item")];

/// A worker whose stand-in says by the card's title what it comes to:
/// asks, is refused what it needed, or does the work; and a critic that
/// approves.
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

/// Waits for a run of `name` (the text, or the behaviour by its version)
/// by its handler `flow` to finish after `after`.
async fn ran(rig: &Rig, name: &'static str, flow: &'static str, after: u64) -> u64 {
    rig.event("run.finished", move |event| {
        let of = event.data["blueprint"].as_str().unwrap_or_default();
        event.seq > after && kernel::worded::bare(of) == name && event.data["flow"] == flow
    })
    .await
    .seq
}

/// Waits for `card`'s `topic` after `after`, and for what tells and the
/// chain did with it.
async fn waited(rig: &Rig, card: &str, topic: &'static str, flow: &'static str, after: u64) {
    let id = card.to_string();
    let said =
        rig.event(topic, move |event| event.seq > after && event.data["card"] == id.as_str()).await.seq;
    ran(rig, "std/told", flow, said).await;
    ran(rig, "std/chain", flow, said).await;
}

/// What one way came to.
struct Came {
    told: Tallied,
    chain: Tallied,
    inbox: Vec<Value>,
    cards: Vec<Value>,
}

async fn played(way: &str) -> Came {
    let clock = ManualClock::new();
    let moved_by = clock.clone();
    let rig = Rig::with("api-toldraced", move |config, _| {
        config.clock = Some(Arc::new(moved_by));
        decides(config);
        config
            .adapters
            .push(("critic".into(), crate::standin::argv(&["swallow", "say", "DECISION: approve"])));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let grace = person(&rig, "Grace").await;
    let project = rig.send("/api/projects", json!({ "name": "Shop" })).await;
    let dir = std::path::PathBuf::from(project["path"].as_str().unwrap());
    for args in [
        &["init", "--quiet", "."][..],
        &["config", "user.name", "Ada"],
        &["config", "user.email", "ada@example.com"],
        &["add", "-A"],
        &["commit", "--quiet", "-m", "first"],
    ] {
        git(&dir, args);
    }
    let columns = ["draft", "ready", "doing", "review", "done"];
    let board = json!({ "blueprint": "std/board", "project": "shop", "params": { "columns": columns }, "wait": true });
    assert_eq!(rig.send("/api/apply", board).await["finished"]["status"], "ok");
    ways(&rig, way, &TEXTS).await;
    let mut more = crate::fleets::params(json!({ "reviewers": 0 }));
    more["agents"][0]["adapter"] = json!("decider");
    fleet(&rig, json!({ "agents": more["agents"], "reviewers": 0 })).await;
    rig.event("record.created", |event| event.data["collection"] == "tells").await;

    // Two rungs: Grace first, and four hours on whoever applied the fleet;
    // Grace for what is left; and Grace for a card in a column nobody works.
    let rungs = [
        json!({ "title": "lead", "waits": ["review"], "step": 1, "who": "@grace", "after": "4h" }),
        json!({ "title": "owner", "waits": ["review"], "step": 2, "who": "applier" }),
        json!({ "title": "stuck", "waits": ["left", "asked"], "step": 1, "who": "@grace" }),
        json!({ "title": "parked", "waits": ["idle"], "column": "done", "who": "@grace" }),
    ];
    for fields in rungs {
        let before = rig.mark();
        rig.send("/api/collections/shop/chain/records", json!({ "fields": fields })).await;
        ran(&rig, "std/chain", "on.changed", before).await;
    }
    let mut cards = Vec::new();

    // A card worked and waiting for a person to review it: Grace at once,
    // the owner by `tells`, and four hours on the owner by the chain.
    let lamp = add(&rig, "Add a lamp", &[]).await;
    let before = rig.mark();
    move_card(&rig, &lamp, "ready", None).await;
    waited(&rig, &lamp, "card.waits", "on.waited", before).await;
    rig.event("step.waiting", move |event| event.seq > before && event.data.get("until").is_some()).await;
    let before = rig.mark();
    clock.advance(Duration::from_secs(4 * 3600));
    let due = rig.event("later.over", move |event| event.seq > before).await.seq;
    ran(&rig, "std/chain", "on.due", due).await;
    cards.push(lamp);

    // A card whose worker asks: said on the card naming whom, and Grace by the chain.
    let cart = add(&rig, "ASKS about the cart", &[]).await;
    let before = rig.mark();
    move_card(&rig, &cart, "ready", None).await;
    waited(&rig, &cart, "card.asked", "on.asked", before).await;
    cards.push(cart);

    // A card whose worker is refused what it needed: left for a person.
    let till = add(&rig, "REFUSED the till", &[]).await;
    let before = rig.mark();
    move_card(&rig, &till, "ready", None).await;
    waited(&rig, &till, "card.left", "on.left", before).await;
    cards.push(till);

    // A card put in a column nobody works, which a rung names.
    let shelf = add(&rig, "Add a shelf", &[]).await;
    let before = rig.mark();
    move_card(&rig, &shelf, "done", None).await;
    let id = shelf.clone();
    let at = rig
        .event("board.item.moved", move |event| event.seq > before && event.data["id"] == id.as_str())
        .await
        .seq;
    ran(&rig, "std/chain", "on.moved", at).await;
    cards.push(shelf);

    let instances = rig.read("/api/instances?project=shop&limit=500").await;
    let of = |name: &str| {
        let found = instances["instances"].as_array().unwrap().iter().find(|one| {
            kernel::worded::bare(one["blueprint"].as_str().unwrap_or_default()) == name
                && one["status"] == "active"
        });
        found.unwrap_or_else(|| panic!("no {name} runs: {instances}"))["id"].as_str().unwrap().to_string()
    };
    let (told, chain) = (tallied(&rig, &of("std/told")).await, tallied(&rig, &of("std/chain")).await);
    let mut inbox = Vec::new();
    for token in [&rig.token, &grace.token] {
        let (lines, _) = crate::tells::inbox(&rig, token).await;
        for line in lines {
            inbox.push(json!({ "says": line["says"], "why": line["why"], "count": line["count"] }));
        }
    }
    let mut said = Vec::new();
    for card in &cards {
        let history = rig.read(&format!("/api/records/{card}/history")).await;
        let lines: Vec<Value> =
            history["history"].as_array().unwrap().iter().map(|one| one["said"].clone()).collect();
        said.push(json!({ "card": card, "history": lines }));
    }
    Came { told, chain, inbox, cards: said }
}

#[tokio::test]
async fn told_lines_and_a_chain_come_to_the_same_as_behaviours_as_they_did_as_texts_on_the_same_cards() {
    let text = played("text").await;
    let behaviour = played("behaviour").await;
    for (what, text, behaviour) in
        [("told", &text.told, &behaviour.told), ("chain", &text.chain, &behaviour.chain)]
    {
        eprintln!("raced {what}: text {} / behaviour {}", text.figures(), behaviour.figures());
        same(what, text, behaviour);
    }
    assert_eq!(text.inbox, behaviour.inbox, "the lines in each box");
    assert!(!text.inbox.is_empty());
    assert_eq!(text.cards, behaviour.cards, "what each card's history says");
}
