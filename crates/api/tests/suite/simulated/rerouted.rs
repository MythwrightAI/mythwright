//! A stage's routing rule changed with a card it routed already, as the
//! simulation plays it under each `reroute`: with `new` the card stays;
//! with `waiting` one in no train is sent where the rule now says; with
//! `unlanded` one in a train still gathering is taken out of it and sent
//! on, one whose train's gates run is asked again once they land, and one
//! whose train is cancelled while they run is asked again then. Wherever
//! the daemon is stopped, the card is asked once and moved once, and
//! lands on no branch it was taken from.

use std::path::PathBuf;

use kernel::Event;
use serde_json::{Value, json};

use super::trained::{places, trained};
use super::{ready, shop_came_to, tidied};
use crate::simulation::{Came, Play, Scenario};

/// How the card is held when the rule changes, under which `reroute`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Held {
    /// Waiting in `b` for a person, in no train, under `new`.
    Kept,
    /// Waiting in `b` for a person, in no train, under `waiting`.
    Waiting,
    /// In `b`'s train still gathering, under `unlanded`.
    Gathering,
    /// In `b`'s train whose gates run, under `unlanded`, which then land.
    Riding,
    /// The same, and the train cancelled while they run.
    Cancelled,
}

#[derive(Clone)]
pub(super) struct RuleChanged(pub Held);

const TITLE: &str = "Add a cart";

impl RuleChanged {
    fn rows(&self, gates: &str) -> Value {
        let mode = match self.0 {
            Held::Kept => "new",
            Held::Waiting => "waiting",
            _ => "unlanded",
        };
        let b = match self.0 {
            Held::Kept | Held::Waiting => json!({ "role": "auditor" }),
            Held::Gathering => json!({ "merges": "std/merge-train", "size": 2, "wait": "1h" }),
            Held::Riding | Held::Cancelled => {
                json!({ "merges": "std/merge-train", "size": 1, "gates": gates })
            }
        };
        let review = |column: &str, pass: &str, cells: Value| {
            let mut row = json!({
                "title": column, "column": column, "does": "review", "role": "reviewer", "pass": pass,
                "fail": "draft", "rounds": 1, "merge": true,
            });
            row.as_object_mut().unwrap().extend(cells.as_object().cloned().unwrap_or_default());
            row
        };
        json!([
            { "title": "work", "column": "ready", "does": "work", "asks_first": "channel", "role": "worker", "pass": "c" },
            review("c", "b", json!({ "into": "train/c", "routes": "std/next-column", "reroute": mode })),
            review("b", "a", b.as_object().map(|b| { let mut b = b.clone(); b.insert("into".into(), json!("train/b")); Value::Object(b) }).unwrap()),
            review("a", "done", json!({})),
        ])
    }
}

/// Whether `event` says `card` is where the rule is to change under it.
fn in_place(held: Held, event: &Event, card: &str) -> bool {
    match held {
        Held::Kept | Held::Waiting => event.topic == "card.waits" && event.data["card"] == card,
        Held::Gathering => event.topic == "train.joined" && event.data["card"] == card,
        // The gates run, and listen for a cancel.
        Held::Riding | Held::Cancelled => {
            event.topic == "step.waiting" && event.data["event"] == "train.cancel"
        }
    }
}

impl Scenario for RuleChanged {
    const ACTS: usize = 3;

    async fn stage(&self) -> Play {
        let (rig, at) = crate::observed::node_with_stand_ins("api-simulated").await;
        let gate = at.join("hold-gates");
        crate::hold(&gate);
        let router = crate::rerouted::router("to-done", "done");
        let loaded = rig.send("/api/blueprints", json!({ "source": router, "file": "to-done.js" })).await;
        assert_eq!(loaded["name"], "to-done", "{loaded}");
        let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
        let dir = PathBuf::from(project["path"].as_str().unwrap());
        crate::lanes::git(&dir, &["init", "--quiet", "."]);
        crate::lanes::git(&dir, &["config", "user.name", "Ada"]);
        crate::lanes::git(&dir, &["config", "user.email", "ada@example.com"]);
        crate::lanes::git(&dir, &["commit", "--quiet", "--allow-empty", "-m", "first"]);
        let columns = ["draft", "ready", "doing", "c", "b", "a", "done"];
        let board = json!({ "blueprint": "std/board", "project": "shop", "params": { "columns": columns }, "wait": true });
        let applied = rig.send("/api/apply", board).await;
        assert_eq!(applied["finished"]["status"], "ok", "{applied}");
        let stages = self.rows(&crate::rerouted::held_gates(&gate));
        crate::fleets::fleet(&rig, json!({ "workers": 1, "reviewers": 1, "stages": stages })).await;
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("dir", dir.display().to_string());
        play.notes.insert("gate", gate.display().to_string());
        play
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        match nth {
            0 => {
                let id = ready(play, TITLE).await;
                play.notes.insert("card", id);
            }
            // The rule changed, where it is not changed already.
            1 => {
                let rows = play.rig.read("/api/collections/shop/stages/records").await;
                let c = rows["records"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|row| row["data"]["title"] == "c")
                    .cloned();
                if c.is_some_and(|row| row["data"]["routes"] != "to-done") {
                    crate::fleets::change(&play.rig, "stages", "c", json!({ "routes": "to-done" })).await;
                }
            }
            // The gates let go, or the train cancelled, while it is there.
            _ => match self.0 {
                Held::Riding => crate::pass(std::path::Path::new(play.note("gate")), 100),
                Held::Cancelled => {
                    let path = "/api/board/shop/trains/b/cancel";
                    let body = json!({ "why": "the rule changed" });
                    // Asked again after a stop, refused: it was cancelled
                    // already, its gates ending or ended.
                    play.rig.call(reqwest::Method::POST, path, Some(&play.rig.token), Some(body)).await;
                }
                _ => {}
            },
        }
    }

    fn heard(&self, nth: usize, play: &Play, event: &Event) -> bool {
        let card = play.note("card");
        match (nth, self.0) {
            (0, held) => in_place(held, event, card),
            // The change taken in: asked again, or, under `new`, the stage's row taken.
            (1, Held::Kept) => event.topic == "stage.taken" && event.data["stage"] == "c",
            (1, _) => {
                event.topic == "run.finished"
                    && event.data["blueprint"].as_str().is_some_and(|one| one.starts_with("std/reroute@"))
            }
            (_, Held::Kept) => true,
            (_, _) => tidied(play) == 1,
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let dir = PathBuf::from(play.note("dir"));
        let card = play.note("card").to_string();
        let query = journal::EventQuery { topics: "card.routed".into(), limit: 1000, ..Default::default() };
        let routed: Vec<String> = play
            .rig
            .said(query)
            .await
            .iter()
            .map(|event| {
                format!(
                    "{} {} {}",
                    event.data["card"].as_str().unwrap_or_default(),
                    event.data["why"].as_str().unwrap_or_default(),
                    event.data["to"].as_str().unwrap_or_default()
                )
            })
            .collect();
        let moves = crate::merging::rig_moves(&play.rig, crate::merging::moves(), &card).await;
        shop_came_to(play, &["shop-worker-1", "shop-reviewer-1"])
            .await
            .with("where the card went", json!(moves))
            .with("what was said of its routing", json!(routed))
            .with("what the train said of the card", trained(play).await)
            .with("what train/b has held", places(&dir, "train/b"))
    }
}

/// Stopped after each step of what asks the rule again, of the card's
/// merge in the train and of the train, and as the stage takes the change.
fn in_the_rerouting(place: &crate::simulation::Place) -> bool {
    let ours = ["std/reroute@", "std/merge-train@", "std/merge-train-keeper@", "std/merge-train-gates@"];
    let taken = place.behaviour.starts_with("std/reviewing@") && place.step.starts_with("row-");
    (ours.iter().any(|one| place.behaviour.starts_with(one)) || taken) && place.topic == "step.finished"
}

async fn played(name: &'static str, held: Held) {
    let grain = crate::found::Grain::asked_or(crate::found::Grain::Where(in_the_rerouting));
    crate::simulation::simulate(name, RuleChanged(held), grain).await.holds();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn with_reroute_new_a_card_routed_before_the_rule_changed_stays_where_it_was_sent_wherever_stopped() {
    played("a rule changed under new", Held::Kept).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn with_reroute_waiting_a_card_in_no_train_is_asked_again_and_moved_once_wherever_the_daemon_is_stopped()
 {
    played("a rule changed under waiting", Held::Waiting).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn with_reroute_unlanded_a_card_in_a_gathering_train_leaves_it_once_and_is_moved_once_wherever_stopped()
{
    played("a rule changed under unlanded, gathering", Held::Gathering).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn with_reroute_unlanded_a_card_whose_gates_run_lands_once_and_is_asked_again_once_wherever_stopped() {
    played("a rule changed under unlanded, riding", Held::Riding).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn with_reroute_unlanded_a_card_whose_train_is_cancelled_is_asked_again_once_and_lands_nowhere_wherever_stopped()
 {
    played("a rule changed under unlanded, cancelled", Held::Cancelled).await;
}
