//! A card's plan, a plan written into the project and a feature, each
//! played whole and again with the daemon stopped at each place inside
//! what plans them (`std/proposal` and `std/proposal-round`, `std/plan`,
//! `std/features`, `std/feature` and `std/feature-round`, behaviours that
//! ship as JavaScript): wherever it is stopped, each comes out as one never
//! stopped, nothing said twice or lost.
//!
//! - **Proposed**: a card comes to where a stage plans; its architect asks
//!   which shop it is for, is answered on the card, and says how it would
//!   be done, which is kept on the card as its plan, the card waiting for
//!   a person to accept it.
//! - **Written**: a plan with two tickets is written into the project, and
//!   its tickets become two cards, the second waiting on the first.
//! - **Featured**: a feature is asked for, planned by the architect,
//!   accepted by being moved on, and comes to the two cards its plan lists.

use std::path::PathBuf;

use kernel::Event;
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets;
use crate::found::Grain;
use crate::observed::{cards, histories};
use crate::simulated::shop_with_a_board;
use crate::simulation::{Came, Place, Play, Scenario, simulate};

const ARCHITECT: &str = "shop-architect-1";

/// What the architect says of a feature: how it would be built, and its tickets.
const PLAN: &[&str] = &[
    "First what a cart holds, then the page that shows one.",
    "```tickets",
    "[{ \"title\": \"The cart's model\" }, { \"title\": \"The cart's page\", \"after\": [1] }]",
    "```",
];

/// A node whose stand-ins wait to be let go as the plays' do, with an
/// architect that asks of a card until it is told which shop, then plans
/// it, and plans any feature it is given.
async fn node() -> (Rig, PathBuf) {
    let mut at = None;
    let rig = Rig::with("api-planplayed", |config, dir| {
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (began, hold, ended) = (file("began"), file("hold"), file("ended"));
        let first = |who: &str| -> Vec<String> {
            ["read", "tell", &began, who, "held", &hold, who].iter().map(|word| word.to_string()).collect()
        };
        let end = |who: &str| -> Vec<String> {
            ["append", &ended, who].iter().map(|word| word.to_string()).collect()
        };
        let words = |who: &str, does: &[&str]| -> Vec<String> {
            let mut all = first(who);
            all.extend(does.iter().map(|word| word.to_string()));
            all.extend(end(who));
            all
        };
        let writer = words("writer", &["write", "CHANGES-%:sum%.md", "changed", "say", "I changed a file."]);
        let critic = words("critic", &["say", "It does what the card asks.", "say", "DECISION: approve"]);
        let mut planner = first("planner");
        let mut branch = |when: &str, says: &[&str]| {
            planner.extend(["where".to_string(), when.to_string(), "(".to_string()]);
            for line in says {
                planner.extend(["say".to_string(), line.to_string()]);
            }
            planner.extend(end("planner"));
            planner.push(")".to_string());
        };
        let mut feature = PLAN.to_vec();
        feature.push("DECISION: propose");
        branch("This feature", &feature);
        branch("high street", &["First the cart's model, then its page.", "DECISION: propose"]);
        planner.extend(
            ["say", "Which shop is the cart for?", "say", "DECISION: ask"]
                .iter()
                .map(|word| word.to_string()),
        );
        planner.extend(end("planner"));
        for (name, does) in [("writer", writer), ("critic", critic), ("planner", planner)] {
            let does: Vec<&str> = does.iter().map(String::as_str).collect();
            config.adapters.push((name.to_string(), crate::standin::argv(&does)));
        }
        at = Some(dir.to_path_buf());
    })
    .await;
    (Rig::owned(rig).await, at.unwrap())
}

/// The shop, its fleet with an architect beside its worker, and a stage
/// that plans the cards in `draft`, which stay there with a plan.
async fn planned() -> Play {
    staged(true).await
}

/// The same, with the stage that plans where `plans` says so, and else
/// the project's features in its place, their cards made ready by nobody.
async fn staged(plans: bool) -> Play {
    let (rig, at) = node().await;
    let dir = shop_with_a_board(&rig, &[]).await;
    fleets::fleet(&rig, json!({ "workers": 1, "reviewers": 0 })).await;
    let architect =
        json!({ "title": "architect", "role": "architect", "adapter": "planner", "permission": "read" });
    fleets::add_row(&rig, "agents", architect).await;
    let plan = json!({ "title": "plan", "column": "draft", "does": "plan", "role": "architect", "pass": "" });
    if plans {
        fleets::add_row(&rig, "stages", plan).await;
    } else {
        let params = json!({ "project": "shop", "channel": "shop", "ready": false });
        let asked = json!({ "blueprint": "std/features", "project": "shop", "params": params, "wait": true });
        assert_eq!(rig.send("/api/apply", asked).await["finished"]["status"], "ok");
    }
    rig.event("record.created", |event| event.data["collection"] == "tells").await;
    let mut play = Play::on(rig, &at).await;
    play.notes.insert("dir", dir.display().to_string());
    play
}

/// Whether a run of `name` by its handler `flow` has finished so many times.
fn over(play: &Play, name: &str, flow: &str, times: usize) -> bool {
    play.times(|place| place.topic == "run.finished" && place.within(name) && place.flow == flow) >= times
}

/// What a play came to: the board's cards and every line of their
/// histories, what the architect was asked, and the owner's inbox.
async fn came(play: &Play) -> Came {
    let rig = &play.rig;
    let inbox = rig.read("/api/inbox?all=true").await;
    let lines: Vec<Value> = inbox["lines"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|line| json!([line["says"], line["why"], line["count"]]))
        .collect();
    let mut asked = std::collections::BTreeSet::new();
    for prompt in fleets::given(rig, ARCHITECT).await {
        asked.insert(prompt);
    }
    Came::default()
        .with("cards", cards(rig, "shop").await)
        .with("histories", histories(rig, "shop", &[]).await)
        .with("told", json!(lines))
        .with("the architect was asked", json!(asked))
}

#[derive(Clone)]
struct Proposed;

impl Scenario for Proposed {
    const ACTS: usize = 2;

    async fn stage(&self) -> Play {
        planned().await
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        match nth {
            0 => {
                let id = match crate::simulated::card_called(play, "Add a cart").await {
                    Some(card) => card["id"].as_str().unwrap().to_string(),
                    None => fleets::add(&play.rig, "Add a cart", &[]).await,
                };
                play.notes.insert("card", id);
            }
            _ => {
                // Said once, as a person would who was not sure their last
                // word took: not again where it is there.
                let id = play.note("card").to_string();
                let history = play.rig.read(&format!("/api/records/{id}/history")).await;
                let said = history["history"].as_array().into_iter().flatten().any(|line| {
                    line["said"].as_str().is_some_and(|said| said.contains("The one on the high street."))
                });
                if !said {
                    let answer = json!({ "body": "The one on the high street." });
                    play.rig.send(&format!("/api/records/{id}/comments"), answer).await;
                }
            }
        }
    }

    fn heard(&self, nth: usize, play: &Play, _: &Event) -> bool {
        match nth {
            0 => {
                play.times(|place| place.topic == "card.asked") > 0
                    && over(play, "std/proposal", "on.first", 1)
            }
            _ => {
                play.times(|place| place.topic == "card.planned") > 0
                    && over(play, "std/proposal", "on.said", 1)
                    && over(play, "std/told", "on.drafted", 1)
            }
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let card = play.note("card");
        let plan = play.rig.read(&format!("/api/records/{card}")).await["data"]["plan"].clone();
        came(play).await.with("plan", plan)
    }
}

fn in_a_proposal(place: &Place) -> bool {
    place.within("std/proposal") || place.within("std/proposal-round")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_card_planned_after_its_question_is_answered_comes_to_the_same_wherever_the_daemon_is_stopped_in_its_proposal()
 {
    let found =
        simulate("a card asked about and planned", Proposed, Grain::asked_or(Grain::Where(in_a_proposal)))
            .await;
    found.holds();
}

#[derive(Clone)]
struct Written;

const SHELVES: &str = "Shelves.\n\n```tickets\n[{ \"title\": \"Lay the floor\" }, { \"title\": \"Put the shelves up\", \"after\": [1] }]\n```\n";

impl Scenario for Written {
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        planned().await
    }

    async fn act(&self, _: usize, play: &mut Play) {
        // Written once: not again where it is there.
        if PathBuf::from(play.note("dir")).join("docs/plans/shelves.md").exists() {
            return;
        }
        let asked = json!({ "path": "docs/plans/shelves.md", "content": SHELVES });
        let (status, answer) = play
            .rig
            .call(reqwest::Method::PUT, "/api/projects/shop/file", Some(&play.rig.token), Some(asked))
            .await;
        assert_eq!(status, reqwest::StatusCode::OK, "{answer}");
    }

    fn heard(&self, _: usize, play: &Play, _: &Event) -> bool {
        over(play, "std/plan", "main", 1) && over(play, "std/fleet", "on.planned", 1)
    }

    async fn came_to(&self, play: &Play) -> Came {
        let file = std::fs::read_to_string(PathBuf::from(play.note("dir")).join("docs/plans/shelves.md"));
        came(play).await.with("the plan", json!(file.unwrap_or_default()))
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_plan_written_into_the_project_comes_to_the_same_cards_wherever_the_daemon_is_stopped_in_it() {
    let found =
        simulate("a plan written", Written, Grain::asked_or(Grain::Where(|place| place.within("std/plan"))))
            .await;
    found.holds();
}

#[derive(Clone)]
struct Featured;

impl Scenario for Featured {
    const ACTS: usize = 2;

    async fn stage(&self) -> Play {
        // No stage plans the cards a feature comes to.
        staged(false).await
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        let rig = &play.rig;
        match nth {
            0 => {
                let there = rig.read("/api/collections/shop/features/records").await;
                let id = match there["records"].as_array().and_then(|all| all.first()) {
                    Some(one) => one["id"].as_str().unwrap().to_string(),
                    None => {
                        let fields = json!({ "fields": { "title": "A shopping cart", "status": "backlog" } });
                        rig.send("/api/collections/shop/features/records", fields).await["id"]
                            .as_str()
                            .unwrap()
                            .to_string()
                    }
                };
                play.notes.insert("feature", id);
            }
            _ => {
                let id = play.note("feature").to_string();
                let moved = json!({ "fields": { "status": "building" } });
                rig.call(
                    reqwest::Method::PATCH,
                    &format!("/api/records/{id}"),
                    Some(&rig.token),
                    Some(moved),
                )
                .await;
            }
        }
    }

    fn heard(&self, nth: usize, play: &Play, _: &Event) -> bool {
        match nth {
            0 => {
                play.times(|place| place.topic == "feature.planned") > 0
                    && over(play, "std/feature", "on.first", 1)
            }
            _ => {
                play.times(|place| place.topic == "feature.accepted") > 0
                    && over(play, "std/feature", "on.taken", 1)
            }
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let id = play.note("feature");
        let feature = play.rig.read(&format!("/api/records/{id}")).await["data"].clone();
        let history = play.rig.read(&format!("/api/records/{id}/history")).await;
        let lines: Vec<Value> =
            history["history"].as_array().unwrap().iter().map(|one| one["said"].clone()).collect();
        came(play).await.with("feature", feature).with("its history", json!(lines))
    }
}

fn in_a_feature(place: &Place) -> bool {
    place.within("std/features") || place.within("std/feature") || place.within("std/feature-round")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_feature_planned_and_accepted_comes_to_the_same_cards_wherever_the_daemon_is_stopped_in_it() {
    let found =
        simulate("a feature planned and accepted", Featured, Grain::asked_or(Grain::Where(in_a_feature)))
            .await;
    found.holds();
}
