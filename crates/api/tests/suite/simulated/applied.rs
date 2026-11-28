//! A project's board file changed by hand and applied, as the simulation
//! plays it, and a card worked under what it says: the file lays a step
//! into each card's round and gives the stage that reviews more rounds.
//! Stopped anywhere while the file is applied, the rows have all of it or
//! none of it, the person applies it again where they were not answered,
//! and the file is written again from the rows as the daemon starts.

use std::path::PathBuf;

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use kernel::Event;

use super::{put, ready, shop_came_to, shop_with_a_board, tidied, waits};
use crate::fleets;
use crate::observed::{node_with_stand_ins, rows};
use crate::simulation::{Came, Place, Play, Scenario};

/// A card is worked and passed by a person, after a file of the board
/// was applied.
#[derive(Clone)]
pub(crate) struct AppliedThenWorked;

/// What the file is changed to say beside what it says: a step after the
/// work, and a cell of the stage that reviews.
const STEP: &str =
    "\n[[steps]]\ntitle = \"Tidy\"\ncommand = \"exit 0\"\ndoes = \"std/run\"\norder = 15\nstage = \"work\"\n";

/// Whether a place is one of the file being applied: what its write says,
/// what is said of the file written again, and what says the rows were
/// written from outside any behaviour.
pub(crate) fn applying(place: &Place) -> bool {
    let of_a_row = ["record.created", "record.updated", "record.removed"].contains(&place.topic.as_str());
    place.topic.starts_with("settings.")
        || (place.topic == "project.file.changed" && place.behaviour.is_empty())
        || (of_a_row && place.behaviour.is_empty())
}

fn file(play: &Play) -> PathBuf {
    PathBuf::from(play.note("dir")).join(brand::ID).join("boards").join("shop.toml")
}

impl Scenario for AppliedThenWorked {
    const ACTS: usize = 3;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-simulated").await;
        let dir = shop_with_a_board(&rig, &[]).await;
        fleets::fleet(&rig, json!({ "workers": 1, "reviewers": 0 })).await;
        // The file asked for before anything is played: what the person
        // has in front of them, and changes.
        let shown = rig.send("/api/projects/shop/settings/board/export", json!({})).await;
        let text = shown["text"].as_str().unwrap().to_string();
        assert!(text.contains("rounds = 2\n"), "{text}");
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("dir", dir.display().to_string());
        play.notes.insert("wanted", format!("{}{STEP}", text.replacen("rounds = 2\n", "rounds = 4\n", 1)));
        play
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        match nth {
            // As somebody does who is not sure their apply took: only where
            // the rows do not say it yet.
            0 => {
                let laid = rows(&play.rig, "shop", "segments").await;
                if laid.as_array().is_some_and(|laid| laid.iter().any(|title| title == "Tidy")) {
                    play.notes.insert("applied", "yes".into());
                    return;
                }
                let wanted = play.note("wanted").to_string();
                std::fs::write(file(play), &wanted).unwrap();
                let body = json!({ "text": wanted });
                let path = "/api/projects/shop/settings/board/apply";
                let (status, answer) =
                    play.rig.call(Method::POST, path, Some(&play.rig.token), Some(body)).await;
                if status != StatusCode::OK {
                    // Not answered, as the daemon goes: done again once it is back.
                    let _ = answer;
                    std::future::pending::<()>().await;
                }
                play.notes.insert("applied", "yes".into());
            }
            1 => {
                let id = ready(play, "Add a cart").await;
                play.notes.insert("card", id);
            }
            _ => put(play, play.note("card"), "review", "done", None).await,
        }
    }

    fn heard(&self, nth: usize, play: &Play, event: &Event) -> bool {
        match nth {
            0 => play.notes.contains_key("applied"),
            1 => waits(event, play.note("card")),
            _ => tidied(play) == 1,
        }
    }

    /// What the card came to, the rows the file says, and the file as the
    /// rows say it.
    async fn came_to(&self, play: &Play) -> Came {
        let rig = &play.rig;
        let stages = rig.read("/api/collections/shop/stages/records").await;
        let rounds: Vec<Value> = stages["records"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|row| json!([row["data"]["title"], row["data"]["rounds"]]))
            .collect();
        let shown = rig.read("/api/projects/shop/settings/board").await;
        let on_disk = std::fs::read_to_string(file(play)).unwrap_or_default();
        shop_came_to(play, &["shop-worker-1"])
            .await
            .with("what more is done with a card", rows(rig, "shop", "segments").await)
            .with("how often a card may be sent back", json!(rounds))
            .with("the board's file", json!(on_disk))
            .with("the file says the rows", json!(shown["same"] == true && shown["text"] == json!(on_disk)))
    }
}
