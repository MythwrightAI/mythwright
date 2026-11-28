//! A factory upgraded from a program that ran texts: what it had alive is
//! carried over to the behaviour of each name as the daemon starts, in
//! place and once, and goes on to what the texts would have come to.
//!
//! The program from before is played by a node that runs every blueprint
//! as its text (`Config::texts_only`): its fleet, board, stages, pools,
//! roles and agents are the shipped texts, and so is everything a card's
//! work and review start. It is stopped with a review in session (its
//! reviewer looking) and a card's turn asked and not answered, and
//! started again as this program, which stands behaviours in for texts.
//! The same is played with the node started again as the program from
//! before, and the two come to the same: each card where it would be,
//! each worked, reviewed and merged once, every agent asked as often,
//! every line of the channel and of each card's history the same.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::Rig;
use crate::fleets::{self, add, card};
use crate::lanes::{move_card, moved};

/// What a play came to, to be held against the other.
#[derive(Debug, PartialEq)]
struct Came {
    statuses: Vec<String>,
    histories: Vec<Vec<String>>,
    asked: BTreeMap<String, usize>,
    channel: Vec<String>,
}

/// Each live instance of the project, by what it runs: its name, and
/// whether a behaviour runs it.
async fn live(rig: &Rig) -> BTreeMap<String, usize> {
    let all = rig.read("/api/instances?project=shop").await;
    let mut counted = BTreeMap::new();
    let alive = |one: &&Value| one["status"] == "active" || one["status"] == "starting";
    for one in all["instances"].as_array().unwrap().iter().filter(alive) {
        *counted.entry(one["blueprint"].as_str().unwrap().to_string()).or_default() += 1;
    }
    counted
}

/// Plays a factory of texts stopped with work in hand, started again as
/// this program (`carried`) or as the one from before.
async fn play(carried: bool) -> (Came, BTreeMap<String, usize>, Vec<Value>) {
    let (mut rig, at) = fleets::rig_told(|config| {
        config.texts_only = true;
        // A worker that waits where the test holds it before it writes.
        let dir = config.data_dir.parent().unwrap().to_path_buf();
        let hold = dir.join("hold-slow").to_string_lossy().into_owned();
        let does =
            ["swallow", "held", &hold, "slow", "append", "CHANGES.md", "changed", "say", "I changed a file."];
        config.adapters.push(("slow".into(), crate::standin::argv(&does)));
    })
    .await;
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 2, "adapter": "slow" },
        { "title": "reviewer", "role": "reviewer", "count": 1, "adapter": "critic", "permission": "read" },
    ]);
    // Merged as a program from before merged, by its text.
    let stages = json!([
        { "title": "work", "column": "ready", "does": "work", "role": "worker", "pass": "review" },
        {
            "title": "review", "column": "review", "does": "review", "role": "reviewer",
            "pass": "done", "fail": "doing", "rounds": 2, "merge": true, "merges": "std/merge",
        },
    ]);
    fleets::shop(&rig, json!({ "agents": agents, "stages": stages })).await;
    let before: BTreeMap<String, usize> = live(&rig).await;
    assert!(before.keys().all(|name| !name.contains('@')), "texts only, before: {before:?}");

    // A card in review, its reviewer looking.
    let looking = at.join("hold");
    crate::hold(&looking);
    let mark = rig.mark();
    let looked_at = add(&rig, "Looked at", &[]).await;
    move_card(&rig, &looked_at, "ready", None).await;
    rig.event("agent.turn.started", move |event| {
        event.seq > mark && event.data["slot"].as_str().is_some_and(|slot| slot.contains("reviewer"))
    })
    .await;
    // A card whose turn is asked and not answered.
    let working = at.join("hold-slow");
    crate::hold(&working);
    let mark = rig.mark();
    let in_hand = add(&rig, "In hand", &[]).await;
    move_card(&rig, &in_hand, "ready", None).await;
    rig.event("agent.turn.started", move |event| {
        event.seq > mark && event.data["slot"].as_str().is_some_and(|slot| slot.contains("worker"))
    })
    .await;
    let stopped_with = live(&rig).await;

    rig.stop().await;
    rig.config.texts_only = !carried;
    let started = rig.mark();
    rig.start().await;
    let after = live(&rig).await;
    if carried {
        assert!(after.keys().all(|name| name.contains('@')), "a text is alive after the start: {after:?}");
    } else {
        assert!(after.keys().all(|name| !name.contains('@')), "{after:?}");
    }

    crate::pass(&working, 100);
    crate::pass(&looking, 100);
    for id in [&looked_at, &in_hand] {
        moved(&rig, id, "done", started).await;
    }
    let mut came =
        Came { statuses: Vec::new(), histories: Vec::new(), asked: BTreeMap::new(), channel: Vec::new() };
    for id in [&looked_at, &in_hand] {
        came.statuses.push(card(&rig, id).await["status"].as_str().unwrap().to_string());
        let history = rig.read(&format!("/api/records/{id}/history")).await;
        let mut said: Vec<String> = history["history"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["said"].as_str().unwrap().to_string())
            .collect();
        said.sort();
        came.histories.push(said);
    }
    for agent in ["shop-worker-1", "shop-worker-2", "shop-reviewer-1"] {
        came.asked.insert(agent.to_string(), fleets::given(&rig, agent).await.len());
    }
    let mut channel: Vec<String> = crate::lanes::said(&rig).await.lines().map(str::to_string).collect();
    channel.sort();
    came.channel = channel;

    // What was carried, as the start said it; and nothing ran a text after.
    let query = journal::EventQuery {
        topics: "instance.updated,run.finished".into(),
        limit: 100_000,
        ..Default::default()
    };
    let said: Vec<kernel::Event> =
        rig.said(query).await.into_iter().filter(|event| event.seq > started).collect();
    let upgraded: Vec<Value> = said
        .iter()
        .filter(|event| event.topic == "instance.updated" && event.data["upgraded"] == true)
        .map(|event| event.data.clone())
        .collect();
    if carried {
        let kept_nothing = |event: &&kernel::Event| {
            event.data["error"]
                .as_str()
                .is_some_and(|error| error.starts_with("it keeps nothing across a restart"))
        };
        let texts: Vec<&kernel::Event> = said
            .iter()
            .filter(|event| {
                event.topic == "run.finished"
                    && !event.data["blueprint"].as_str().unwrap_or("@").contains('@')
            })
            .filter(|event| !kept_nothing(event))
            .collect();
        assert!(texts.is_empty(), "runs of texts after the start: {texts:?}");
        let live_now = live(&rig).await;
        assert!(live_now.keys().all(|name| name.contains('@')), "{live_now:?}");
    }
    eprintln!("carried {carried}: alive before the stop {stopped_with:?}, after the start {after:?}");
    (came, stopped_with, upgraded)
}

#[tokio::test]
async fn a_factory_that_ran_texts_has_what_it_had_alive_carried_to_the_behaviour_of_each_name_once_and_comes_to_what_the_texts_would()
 {
    let (texts, alive, none) = play(false).await;
    assert!(none.is_empty(), "{none:?}");
    let (carried, alive_too, upgraded) = play(true).await;
    assert_eq!(carried, texts);
    assert_eq!(texts.statuses, ["done", "done"]);

    // Every kind that was alive and that keeps what it does was carried,
    // once, to the behaviour of its name; what keeps nothing was over
    // with the stop, as it always was, and what started it began it again.
    let mut by_name: BTreeMap<String, usize> = BTreeMap::new();
    for one in &upgraded {
        let named = one["blueprint"].as_str().unwrap();
        *by_name.entry(named.split('@').next().unwrap().to_string()).or_default() += 1;
    }
    eprintln!("carried over by name: {by_name:?}");
    for kind in [
        "std/fleet",
        "std/arrangement",
        "std/board",
        "std/cards",
        "std/working",
        "std/reviewing",
        "std/pool",
        "std/role",
        "std/agent",
        "std/review",
        "std/told",
        "std/chain",
    ] {
        let had = alive_too.get(kind).copied().unwrap_or(0);
        assert!(had > 0, "{kind} was not alive at the stop: {alive_too:?}");
        assert_eq!(by_name.get(kind).copied().unwrap_or(0), had, "{kind}: {by_name:?} of {alive_too:?}");
    }
    assert_eq!(alive, alive_too);
}

/// A running instance of a text is carried over with where each of its
/// handlers had got to, and a run a handler had under way: so a behaviour
/// that stands in for a text hears what the text heard under the names
/// its handlers had (`Hears::name`), or the run is ended, its handler
/// being no longer there, and what it was doing is lost.
#[tokio::test]
async fn every_behaviour_that_stands_in_for_a_text_that_ships_hears_under_the_names_its_handlers_had() {
    use conductor::library::Library;
    let rig = Rig::new().await;
    let standard = conductor::library::standard();
    let mut unheard = Vec::new();
    for name in standard.names(None) {
        let (status, shown) = rig.get(&format!("/api/behaviours/{}", name.replace('/', "%2F"))).await;
        if status != reqwest::StatusCode::OK {
            continue;
        }
        let meta = &shown["versions"][0]["meta"];
        let hears: Vec<String> = meta["hears"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .enumerate()
            .map(|(at, one)| one["name"].as_str().map_or(format!("heard-{}", at + 1), str::to_string))
            .collect();
        let text = standard.load(&name, None).unwrap();
        let read = blueprint::check(&text, &behaviour::NoCatalog).blueprint.unwrap();
        for handler in read.triggers.iter().map(|trigger| trigger.name.clone()) {
            // What the text said to itself as it took a row where it was
            // (`stage.taken`), the behaviour does as it is carried.
            let folded = name == "std/reviewing" && handler == "taken";
            if !hears.contains(&handler) && !folded {
                unheard.push(format!("{name}: `{handler}` (it hears {hears:?})"));
            }
        }
    }
    assert!(unheard.is_empty(), "handlers of texts no behaviour hears by name:\n{}", unheard.join("\n"));
}

#[tokio::test]
async fn a_projects_own_text_under_a_behaviours_name_is_not_run_and_one_somebody_changed_is_said_once_as_the_daemon_starts()
 {
    use conductor::library::Library;
    let (mut rig, _) = fleets::rig().await;
    fleets::shop(&rig, json!({})).await;
    let standard = conductor::library::standard();
    let save = |name: &str, content: String| {
        let path = format!("@blueprints/{}", brand::blueprint_file(name));
        json!({ "path": path, "content": content })
    };
    // The arrangement with a step of its own, saved by the owner; and the
    // review word for word as it ships.
    let arrangement = standard.load("std/arrangement", None).unwrap();
    let step = "\nsteps:\n  planted: { do: emit, with: { topic: shop.planted } }\n\n";
    let planted = arrangement.replacen("\nsteps:\n", step, 1);
    for (name, content) in
        [("std/arrangement", planted), ("std/review", standard.load("std/review", None).unwrap())]
    {
        let (status, answer) = rig
            .call(
                reqwest::Method::PUT,
                "/api/projects/shop/file",
                Some(&rig.token),
                Some(save(name, content)),
            )
            .await;
        assert_eq!(status, reqwest::StatusCode::OK, "{answer}");
    }
    fleets::change(&rig, "agents", "worker", json!({ "told": "Work the card." })).await;
    assert_eq!(rig.count_of("shop.planted").await, 0, "the project's own text ran");

    // Once the daemon is back, the one somebody changed is said to be no
    // longer run, once, where the project reports; the copy is not.
    rig.restart().await;
    let said = rig.event("project.text_retired", |_| true).await;
    assert_eq!(said.data["blueprint"], "std/arrangement", "{said:?}");
    let body = said.data["says"].as_str().unwrap().to_string();
    assert!(body.contains("is no longer run") && body.contains("The file is left where it is"), "{body}");
    crate::soon("the sentence in the project's channel", async {
        let mut said = rig.follow("channel.message");
        while !crate::lanes::said(&rig).await.contains(&body) {
            said.next().await.unwrap();
        }
    })
    .await;
    rig.restart().await;
    fleets::change(&rig, "agents", "worker", json!({ "told": "Work the card well." })).await;
    assert_eq!(rig.count_of("project.text_retired").await, 1);
    assert_eq!(rig.count_of("shop.planted").await, 0);
}
