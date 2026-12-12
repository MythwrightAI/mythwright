//! Cards merged by a train (`std/merge-train`), as the simulation plays
//! them: four landed together on the project's branch, and three through a
//! chain of trains onto `train/c`, `train/b` and the project's branch whose
//! middle gates fail with the third. Wherever the daemon is stopped, every
//! card is landed once a stage it reaches or sent back once, and no branch
//! is ever at part of a train.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use kernel::Event;
use serde_json::{Value, json};

use super::{Row, ready, shop, shop_came_to, tidied};
use crate::lanes::git;
use crate::simulation::{Came, Play, Scenario};

const TITLES: [&str; 4] = ["Add a cart", "Add a till", "Add a shelf", "Add a door"];
const KEYS: [&str; 4] = ["one", "two", "three", "four"];

/// What the train said of each card, in order.
pub(super) async fn trained(play: &Play) -> Value {
    let query = journal::EventQuery { topics: "train.*".into(), limit: 10_000, ..Default::default() };
    let mut all: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for event in play.rig.said(query).await {
        if !["train.joined", "train.go"].contains(&event.topic.as_str()) {
            let card = event.data["card"].as_str().unwrap_or_default().to_string();
            all.entry(card).or_default().push(format!(
                "{} {}",
                event.topic,
                event.data["train"].as_str().unwrap_or_default()
            ));
        }
    }
    json!(all)
}

/// How much of the work each place a branch has been at holds, oldest
/// first: what the cards wrote, counted.
///
/// Whether the branch is there is asked of its ref alone. This is read at
/// any quiet moment, while the daemon may be adding a worktree, and
/// `git branch --list` reads every worktree's files, of which the one
/// being added may not be written yet: "failed to read
/// .git/worktrees/train--b-1bb/commondir" failed a crowded play (card 1002).
pub(super) fn places(dir: &Path, branch: &str) -> Value {
    let there = format!("refs/heads/{branch}");
    if git(dir, &["for-each-ref", "--format=%(refname)", &there]).trim().is_empty() {
        return json!([]);
    }
    let listed = git(dir, &["reflog", "show", "--format=%H", branch]);
    let mut all: Vec<usize> = listed
        .lines()
        .map(|commit| {
            git(dir, &["ls-tree", "--name-only", commit])
                .lines()
                .filter(|file| file.starts_with("CHANGES-"))
                .count()
        })
        .collect();
    all.reverse();
    all.dedup();
    json!(all)
}

fn joined(event: &Event, card: &str) -> bool {
    event.topic == "train.joined" && event.data["card"] == card
}

/// Four cards approved, one after another, and landed as one train.
#[derive(Clone)]
pub(super) struct TrainOfFour;

impl Scenario for TrainOfFour {
    const ACTS: usize = 4;

    async fn stage(&self) -> Play {
        let rows: [Row; 1] =
            [("stages", "review", json!({ "merges": "std/merge-train", "size": 4, "wait": "1h" }))];
        shop(1, 1, &[], &rows).await
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        let id = ready(play, TITLES[nth]).await;
        play.notes.insert(KEYS[nth], id);
    }

    fn heard(&self, nth: usize, play: &Play, event: &Event) -> bool {
        if nth < 3 { joined(event, play.note(KEYS[nth])) } else { tidied(play) == 4 }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let dir = PathBuf::from(play.note("dir"));
        let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
        shop_came_to(play, &["shop-worker-1", "shop-reviewer-1"])
            .await
            .with("what the train said of each card", trained(play).await)
            .with("what the project's branch has held", places(&dir, &branch))
    }
}

/// Three cards through trains onto `train/c`, `train/b` and the project's
/// branch, the middle one's gates failing with the third among them.
#[derive(Clone)]
pub(super) struct Chained;

/// The rows of a chain of three trains: each a stage that reviews and
/// merges what comes to its column, and the worker's handing on to the first.
fn chain() -> Value {
    let train = |column: &'static str, pass: &str, cells: Value| {
        let mut row = json!({
            "title": column, "column": column, "does": "review", "role": "reviewer", "pass": pass,
            "fail": "draft", "rounds": 1, "merge": true, "merges": "std/merge-train", "wait": "1h",
        });
        row.as_object_mut().unwrap().extend(cells.as_object().cloned().unwrap_or_default());
        row
    };
    let breaks = r#"case " $CARDS " in *" shop-3 "*) echo "shop-3 breaks it"; exit 1;; esac"#;
    json!([
        { "title": "work", "column": "ready", "does": "work", "asks_first": "channel", "role": "worker", "pass": "c" },
        train("c", "b", json!({ "size": 3, "into": "train/c" })),
        train("b", "a", json!({ "size": 3, "into": "train/b", "gates": breaks })),
        train("a", "done", json!({ "size": 2 })),
    ])
}

impl Scenario for Chained {
    // The three are made ready together, so which waits for the one who
    // works is the same however the daemon was stopped.
    const ACTS: usize = 1;

    async fn stage(&self) -> Play {
        chained_shop(chain()).await
    }

    async fn act(&self, _: usize, play: &mut Play) {
        for nth in 0..3 {
            let id = ready(play, TITLES[nth]).await;
            play.notes.insert(KEYS[nth], id);
        }
    }

    fn heard(&self, _: usize, play: &Play, _: &Event) -> bool {
        tidied(play) == 2
    }

    async fn came_to(&self, play: &Play) -> Came {
        let dir = PathBuf::from(play.note("dir"));
        let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
        // Which of the three made ready together waits for the one who
        // works is the work stage's order, held by its own plays.
        let leaving = [super::WENT_ON[0], "card.waiting", "card.taken"];
        shop_came_to(play, &["shop-worker-1", "shop-reviewer-1"])
            .await
            .with("histories", crate::observed::histories(&play.rig, "shop", &leaving).await)
            .with("what the trains said of each card", trained(play).await)
            .with("what train/c has held", places(&dir, "train/c"))
            .with("what train/b has held", places(&dir, "train/b"))
            .with("what the project's branch has held", places(&dir, &branch))
    }
}

/// A shop whose board has a column for each train, and whose fleet's
/// stages are the chain's.
pub(super) async fn chained_shop(stages: Value) -> Play {
    let (rig, at) = crate::observed::node_with_stand_ins("api-simulated").await;
    let project = rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let dir = PathBuf::from(project["path"].as_str().unwrap());
    git(&dir, &["init", "--quiet", "."]);
    git(&dir, &["config", "user.name", "Ada"]);
    git(&dir, &["config", "user.email", "ada@example.com"]);
    git(&dir, &["commit", "--quiet", "--allow-empty", "-m", "first"]);
    let columns = ["draft", "ready", "doing", "c", "b", "a", "done"];
    let board = json!({ "blueprint": "std/board", "project": "shop", "params": { "columns": columns }, "wait": true });
    let applied = rig.send("/api/apply", board).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    crate::fleets::fleet(&rig, json!({ "workers": 1, "reviewers": 1, "stages": stages })).await;
    let mut play = Play::on(rig, &at).await;
    play.notes.insert("dir", dir.display().to_string());
    play
}

/// Stopped after each step of the train that stands: as it takes the
/// cards, gathers them, gates them, halves them, brings the branch
/// forward and says what became of each.
fn in_the_train(place: &crate::simulation::Place) -> bool {
    place.behaviour == "std/merge-train-keeper@1" && place.topic == "step.finished"
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_train_of_four_lands_each_card_once_and_the_branch_holds_all_of_it_or_none_wherever_the_daemon_is_stopped()
 {
    let grain = crate::found::Grain::asked_or(crate::found::Grain::Where(in_the_train));
    crate::simulation::simulate("a train of four", TrainOfFour, grain).await.holds();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_chain_of_trains_lands_each_card_once_a_stage_and_sends_back_only_the_one_that_breaks_the_middle_wherever_stopped()
 {
    let grain = crate::found::Grain::asked_or(crate::found::Grain::Where(in_the_train));
    crate::simulation::simulate("a chain of three trains", Chained, grain).await.holds();
}

/// A card waiting for a train of two is routed by hand past the next
/// stage, and merged there: wherever the daemon is stopped it leaves the
/// train once, is merged once, and the train's branch never holds it.
#[derive(Clone)]
pub(super) struct RoutedByHand;

fn routed_by_hand() -> Value {
    json!([
        { "title": "work", "column": "ready", "does": "work", "asks_first": "channel", "role": "worker", "pass": "c" },
        { "title": "c", "column": "c", "does": "review", "role": "reviewer", "pass": "b", "fail": "draft", "rounds": 1,
          "merge": true, "merges": "std/merge-train", "size": 2, "wait": "1h", "into": "train/c" },
        { "title": "b", "column": "b", "does": "review", "role": "reviewer", "pass": "a", "fail": "draft", "rounds": 1,
          "merge": true },
        { "title": "a", "column": "a", "does": "review", "role": "reviewer", "pass": "done", "fail": "draft", "rounds": 1,
          "merge": true },
    ])
}

impl Scenario for RoutedByHand {
    const ACTS: usize = 2;

    async fn stage(&self) -> Play {
        chained_shop(routed_by_hand()).await
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        match nth {
            0 => {
                let id = ready(play, TITLES[0]).await;
                play.notes.insert(KEYS[0], id);
            }
            // Routed on, as a person does who is not sure their last click
            // took: again only where it is not on its way already.
            _ => {
                let id = play.note(KEYS[0]).to_string();
                if crate::fleets::card(&play.rig, &id).await["status"] == "c" {
                    let path = format!("/api/board/items/{id}/route");
                    play.rig.send(&path, json!({ "to": "a", "why": "the till is down" })).await;
                }
            }
        }
    }

    fn heard(&self, nth: usize, play: &Play, event: &Event) -> bool {
        if nth == 0 { joined(event, play.note(KEYS[0])) } else { tidied(play) == 1 }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let dir = PathBuf::from(play.note("dir"));
        let branch = git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
        shop_came_to(play, &["shop-worker-1", "shop-reviewer-1"])
            .await
            .with("what the train said of the card", trained(play).await)
            .with("what train/c has held", places(&dir, "train/c"))
            .with("what the project's branch has held", places(&dir, &branch))
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_card_routed_by_hand_while_it_waits_in_a_train_leaves_it_once_and_is_merged_once_wherever_the_daemon_is_stopped()
 {
    let grain = crate::found::Grain::asked_or(crate::found::Grain::Where(in_the_train));
    crate::simulation::simulate("a card routed by hand while it waits", RoutedByHand, grain).await.holds();
}
