//! The A/B tests and judges that ship as JavaScript raced against the texts
//! they stand in for: the same card tested the same way in two factories,
//! one whose project keeps the texts as its own (so that every name a test
//! calls finds a text) and one that runs what ships; the same events said
//! in the same order with the same data, and what each cost.
//!
//! Contenders work at once, so what two of them say may come in either
//! order: what is said is compared in order a lane at a time, a lane being
//! a contender's work, an agent's turns, the project's `std/ab`, or the test
//! itself.

use std::collections::BTreeMap;
use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{self, add, says, shop};
use crate::lanes::{move_card, moved};

/// The texts the behaviours stand in for, each as its file is called.
const TEXTS: [(&str, &str); 8] = [
    ("ab", include_str!("../../../../blueprints/std/ab.bp")),
    ("contest", include_str!("../../../../blueprints/std/contest.bp")),
    ("contended", include_str!("../../../../blueprints/std/contended.bp")),
    ("entry", include_str!("../../../../blueprints/std/entry.bp")),
    ("judge", include_str!("../../../../blueprints/std/judge.bp")),
    ("judge-seat", include_str!("../../../../blueprints/std/judge-seat.bp")),
    ("judge-talk", include_str!("../../../../blueprints/std/judge-talk.bp")),
    ("judge-scores", include_str!("../../../../blueprints/std/judge-scores.bp")),
];

/// A card's test, as one race asks it of both.
#[derive(Clone, Copy)]
struct Asked {
    what: &'static str,
    /// The test's row, but its card.
    test: fn() -> Value,
    judges: u64,
    /// What each judge says and decides.
    says: &'static [(&'static str, &'static str, &'static str)],
    /// The judges talk it over, and are not settled until they have heard each other once.
    talks: bool,
    /// The reviewer sends the winner's work back once.
    sends_back: bool,
    /// What a person answers once the card asks which entry is taken.
    answer: Option<&'static str>,
}

/// What a test and what is below it came to: how many runs and steps, how
/// many events said by it, and what it said beside the runner's own words,
/// in order, a lane at a time.
#[derive(Debug)]
struct Raced {
    runs: usize,
    steps: usize,
    events: usize,
    lanes: BTreeMap<String, Vec<(String, Value)>>,
}

/// What an event says that differs between two factories doing the same
/// thing: when, how long, which instance, run or turn, where on disk.
const VARIES: [&str; 14] = [
    "at",
    "seq",
    "instance",
    "run",
    "turn",
    "duration_ms",
    "took",
    "took_ms",
    "ms",
    "started",
    "finished",
    "dir",
    "cwd",
    "path",
];

async fn factory(asked: &Asked, texts: bool) -> (Rig, PathBuf) {
    let (rig, at) = fleets::rig_told(|config| {
        // A judge that is not settled until it has heard the council once, and then takes A.
        let talks = [
            "read",
            "where",
            "Stretch 1:",
            "(",
            "say",
            "Having heard the others, A.",
            "say",
            "DECISION: A",
            ")",
            "say",
            "I would hear the others first.",
        ];
        config.adapters.push(("talker".into(), crate::standin::argv(&talks)));
    })
    .await;
    let judged_by = if asked.talks { "talker" } else { "critic" };
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "writer" },
        { "title": "otter", "role": "otter", "count": 1, "adapter": "writer" },
        { "title": "slate", "role": "slate", "count": 1, "adapter": "writer" },
        { "title": "reviewer", "role": "reviewer", "count": 1, "adapter": "critic", "permission": "read" },
        { "title": "judge", "role": "judge", "count": asked.judges, "adapter": judged_by, "permission": "read" },
    ]);
    shop(&rig, json!({ "agents": agents })).await;
    if texts {
        for (name, text) in TEXTS {
            let saved = json!({ "path": format!("@blueprints/std/{}", brand::blueprint_file(name)), "content": text });
            let (status, kept) =
                rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(saved)).await;
            assert_eq!(status, StatusCode::OK, "{kept}");
        }
    }
    let ab =
        json!({ "blueprint": "std/ab", "project": "shop", "params": { "project": "shop" }, "wait": true });
    let given = rig.send("/api/apply", ab).await;
    assert_eq!(given["finished"]["status"], "ok", "{given}");
    for (judge, words, decision) in asked.says {
        says(&at, judge, words, decision);
    }
    (rig, at)
}

/// The test asked in a factory whose project keeps the texts as its own
/// (`texts`) or not, played until the card is done and the test's own
/// comparison over; what it came to.
async fn played(asked: &Asked, texts: bool) -> (Value, Raced) {
    let (rig, at) = factory(asked, texts).await;
    if asked.sends_back {
        says(&at, "shop-reviewer-1", "The total is wrong.", "send_back");
    }
    let id = add(&rig, "Add a cart", &[]).await;
    let mut fields = (asked.test)();
    fields["card"] = json!(id);
    let before = rig.mark();
    let test = rig.send("/api/collections/shop/contests/records", json!({ "fields": fields })).await;
    let test = test["id"].as_str().unwrap().to_string();
    rig.event("fleet.arranged", move |event| event.seq > before).await;
    move_card(&rig, &id, "ready", None).await;
    if asked.sends_back {
        let taken = moved(&rig, &id, "doing", 0).await;
        moved(&rig, &id, "doing", taken).await;
        std::fs::remove_file(at.join("says-shop-reviewer-1")).unwrap();
    }
    if let Some(answer) = asked.answer {
        let card = id.clone();
        rig.event("card.asked", move |event| event.data["card"] == card.as_str()).await;
        let said = rig.send(&format!("/api/records/{id}/comments"), json!({ "body": answer })).await;
        assert!(said.get("error").is_none(), "{said}");
    }
    moved(&rig, &id, "done", 0).await;
    crate::soon("the test's own comparison to be over", async {
        while !rig.read(&format!("/api/comparisons/ab-{test}")).await["comparison"]["ended"].is_number() {
            tokio::task::yield_now().await;
        }
    })
    .await;
    let row = rig.read(&format!("/api/records/{test}")).await["data"].clone();
    let entries = rig.read("/api/collections/shop/entries/records").await["records"].clone();
    let mut entries: Vec<Value> = entries
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| {
            let data = &entry["data"];
            json!([
                data["way"],
                data["letter"],
                data["state"],
                data["verdict"],
                data["agent"],
                data["scores"]
            ])
        })
        .collect();
    entries.sort_by_key(Value::to_string);
    let came = json!({
        "test": [row["state"], row["winner"], row["agent"], row["why"]],
        "entries": entries,
        "card": crate::fleets::card(&rig, &id).await["assignee"],
    });
    (came, raced(&rig).await)
}

/// Every test of the project and the project's `std/ab`, tallied.
async fn raced(rig: &Rig) -> Raced {
    let instances = rig.read("/api/instances?limit=5000").await;
    let instances = instances["instances"].as_array().cloned().unwrap_or_default();
    let named =
        |one: &Value| one["blueprint"].as_str().unwrap_or_default().split('@').next().unwrap().to_string();
    let parent: BTreeMap<String, String> = instances
        .iter()
        .filter_map(|one| Some((one["id"].as_str()?.to_string(), one["parent"].as_str()?.to_string())))
        .collect();
    let of: BTreeMap<String, &Value> =
        instances.iter().filter_map(|one| Some((one["id"].as_str()?.to_string(), one))).collect();
    // The lane an instance's events are in, and whether it is in what is raced at all.
    let lane = |id: &str| -> Option<String> {
        let mut at = Some(id.to_string());
        let mut entry = None;
        while let Some(id) = at {
            let one = of.get(&id)?;
            let key = one["key"].as_str().unwrap_or_default();
            if key.starts_with("entry-") && entry.is_none() {
                entry = Some(key.to_string());
            }
            match named(one).as_str() {
                "std/ab" => return Some("ab".into()),
                "std/contest" => return Some(entry.unwrap_or_else(|| "test".into())),
                _ => {}
            }
            at = parent.get(&id).cloned();
        }
        None
    };
    let lanes_of: BTreeMap<String, String> =
        of.keys().filter_map(|id| lane(id).map(|lane| (id.clone(), lane))).collect();
    let (mut runs, mut steps) = (0, 0);
    for instance in lanes_of.keys() {
        let listed = rig.read(&format!("/api/runs?instance={instance}")).await;
        for run in listed["runs"].as_array().unwrap() {
            runs += 1;
            let whole = rig.read(&format!("/api/runs/{}", run["id"].as_str().unwrap())).await;
            steps += whole["steps"].as_array().map_or(0, Vec::len);
        }
    }
    let everything = journal::EventQuery { limit: 1_000_000, ..Default::default() };
    let ours: Vec<kernel::Event> = rig
        .said(everything)
        .await
        .into_iter()
        .filter(|event| event.source.instance.as_deref().is_some_and(|one| lanes_of.contains_key(one)))
        .collect();
    let runner = ["instance.", "run.", "step.", "behaviour."];
    let mut lanes: BTreeMap<String, Vec<(String, Value)>> = BTreeMap::new();
    for event in ours.iter().filter(|event| !runner.iter().any(|word| event.topic.starts_with(word))) {
        let mut data = event.data.as_object().cloned().unwrap_or_default();
        data.retain(|key, _| !VARIES.contains(&key.as_str()));
        let data = unversioned(Value::Object(data));
        // An agent's turns are its own lane: a council's seats take theirs side by side.
        let lane = match data["agent"].as_str() {
            Some(agent) if event.topic.starts_with("agent.") => format!("turns of {agent}"),
            _ => lanes_of[event.source.instance.as_deref().unwrap()].clone(),
        };
        lanes.entry(lane).or_default().push((event.topic.clone(), data));
    }
    Raced { runs, steps, events: ours.len(), lanes }
}

/// `value` with what names a behaviour by its version named as the text
/// it stands in for was: `std/ab@6` is `std/ab`.
fn unversioned(value: Value) -> Value {
    match value {
        // Who owns the factory is another account in each.
        Value::String(text) if text.starts_with("user:acct_") => Value::String("user:owner".into()),
        Value::String(text) => match text.split_once('@') {
            Some((name, version))
                if name.starts_with("std/") && version.chars().all(|one| one.is_ascii_digit()) =>
            {
                Value::String(name.to_string())
            }
            _ => Value::String(text),
        },
        Value::Array(items) => Value::Array(items.into_iter().map(unversioned).collect()),
        Value::Object(fields) => {
            Value::Object(fields.into_iter().map(|(key, value)| (key, unversioned(value))).collect())
        }
        other => other,
    }
}

/// The first place two lanes differ, said whole.
fn first_difference(text: &Raced, behaved: &Raced) -> Option<String> {
    let names: Vec<&String> = text.lanes.keys().chain(behaved.lanes.keys()).collect();
    for name in names {
        let (one, two) = (text.lanes.get(name), behaved.lanes.get(name));
        let (one, two) = (one.map(Vec::as_slice).unwrap_or(&[]), two.map(Vec::as_slice).unwrap_or(&[]));
        for at in 0..one.len().max(two.len()) {
            if one.get(at) != two.get(at) {
                return Some(format!(
                    "lane `{name}`, event {at}:\n  text:      {:?}\n  behaviour: {:?}",
                    one.get(at),
                    two.get(at)
                ));
            }
        }
    }
    None
}

async fn race(asked: Asked) {
    let (text, by_text) = played(&asked, true).await;
    let (behaved, by_behaviour) = played(&asked, false).await;
    let said = |raced: &Raced| (raced.runs, raced.steps, raced.events);
    eprintln!("{}: text {:?}, behaviour {:?}", asked.what, said(&by_text), said(&by_behaviour));
    assert_eq!(text, behaved, "{}", asked.what);
    if let Some(differs) = first_difference(&by_text, &by_behaviour) {
        panic!("{}: {differs}", asked.what);
    }
    assert!(
        by_behaviour.runs <= by_text.runs
            && by_behaviour.steps <= by_text.steps
            && by_behaviour.events <= by_text.events,
        "{}: {:?} / {:?}",
        asked.what,
        said(&by_text),
        said(&by_behaviour)
    );
}

#[tokio::test]
async fn a_card_tested_two_ways_and_picked_by_one_judge_comes_to_what_its_texts_came_to() {
    race(Asked {
        what: "picked by one judge",
        test: || json!({ "contenders": ["otter", "slate"], "judges": "judge" }),
        judges: 1,
        says: &[("shop-judge-1", "A does what the card asks; B does not.", "A")],
        talks: false,
        sends_back: false,
        answer: None,
    })
    .await;
}

#[tokio::test]
async fn a_card_sent_back_after_its_test_comes_to_what_its_texts_came_to() {
    race(Asked {
        what: "sent back after its test",
        test: || json!({ "contenders": ["otter", "slate"], "judges": "judge" }),
        judges: 1,
        says: &[("shop-judge-1", "A is the one.", "A")],
        talks: false,
        sends_back: true,
        answer: None,
    })
    .await;
}

#[tokio::test]
async fn a_shadow_test_judged_by_ways_comes_to_what_its_texts_came_to() {
    race(Asked {
        what: "a shadow test",
        test: || json!({ "contenders": ["slate"], "shadow": "otter", "judges": "judge", "known_by": "ways" }),
        judges: 1,
        says: &[("shop-judge-1", "slate does what the card asks; otter does not.", "slate")],
        talks: false,
        sends_back: false,
        answer: None,
    })
    .await;
}

#[tokio::test]
async fn scores_left_to_a_person_and_answered_come_to_what_their_texts_came_to() {
    race(Asked {
        what: "scores a person takes",
        test: || json!({ "contenders": ["otter", "slate"], "judges": "judge", "judging": "std/judge-scores" }),
        judges: 1,
        says: &[("shop-judge-1", "A: 3\nB: 8", "A")],
        talks: false,
        sends_back: false,
        answer: Some("B"),
    })
    .await;
}

#[tokio::test]
async fn a_council_that_talks_for_two_stretches_comes_to_what_its_texts_came_to() {
    race(Asked {
        what: "a council that talks",
        test: || json!({ "contenders": ["otter", "slate"], "judges": "judge", "seats": 2, "council": "talks" }),
        judges: 2,
        says: &[],
        talks: true,
        sends_back: false,
        answer: None,
    })
    .await;
}

#[tokio::test]
async fn a_council_of_two_that_votes_comes_to_what_its_texts_came_to() {
    race(Asked {
        what: "a council that votes",
        test: || json!({ "contenders": ["otter", "slate"], "judges": "judge", "seats": 2, "needed": 2 }),
        judges: 2,
        says: &[("shop-judge-1", "A is the one.", "A"), ("shop-judge-2", "A, plainly.", "A")],
        talks: false,
        sends_back: false,
        answer: None,
    })
    .await;
}
