//! A council given to one card while it is in work, over its column's
//! policy: the column takes its seats each and decides once every seat
//! has marked; the card says three seats, all three to approve. The card
//! is reviewed seat by seat, and between the first mark and the second its
//! own policy (two of the three to approve) and its column's (two seats,
//! which the card says itself and so does not reach it) are changed. It
//! passes on the three marks and is merged, wherever the daemon is
//! stopped: as each seat is asked, as its agent is at it, as it marks, and
//! as the stage weighs the marks and takes the changes in.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use kernel::Event;

use super::{put, shop_came_to, shop_with_a_board, tidied};
use crate::simulation::{BEGAN, Came, Place, Play, Scenario};

const AGENTS: [&str; 4] = ["shop-worker-1", "shop-reviewer-1", "shop-reviewer-2", "shop-reviewer-3"];

/// A node whose stand-ins wait where the harness holds them, then where
/// the play holds them (`hold-work` for the one who works,
/// `hold-<name>` for each who reviews), then do their part.
async fn node(label: &str) -> (crate::Rig, PathBuf) {
    let mut at = None;
    let rig = crate::Rig::with(label, |config, dir| {
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (began, hold, ended) = (file("began"), file("hold"), file("ended"));
        let name = format!("%{}%", brand::env_var("SLOT"));
        let stands_in = |who: &str, own: String, does: &[&str]| {
            let first = ["read", "tell", &began, who, "held", &hold, who, "held", &own, &name];
            crate::standin::argv(&[&first[..], does, &["append", &ended, who][..]].concat())
        };
        let writes = ["write", "CHANGES-%:sum%.md", "changed", "say", "I changed a file."];
        let looks = ["say", "It does what the card asks.", "say", "DECISION: approve"];
        config.adapters.push(("writer".into(), stands_in("writer", file("hold-work"), &writes)));
        config.adapters.push(("critic".into(), stands_in("critic", file(&format!("hold-{name}")), &looks)));
        at = Some(dir.to_path_buf());
    })
    .await;
    (crate::Rig::owned(rig).await, at.unwrap())
}

/// Lets everybody go at the play's own hold `name`, from now on.
fn open(at: &Path, name: &str) {
    crate::pass(&at.join(format!("hold-{name}")), 1000);
}

/// A card's own fields set, as `mw board set` sets them.
async fn set(play: &Play, id: &str, fields: Value) {
    let (status, answer) = play
        .rig
        .call(
            reqwest::Method::PATCH,
            &format!("/api/board/items/{id}"),
            Some(&play.rig.token),
            Some(json!({ "fields": fields })),
        )
        .await;
    assert_eq!(status, reqwest::StatusCode::OK, "{answer}");
}

/// Whether the stage has weighed the column's policy changed for the
/// card under review: counted among the places, as `tidied` is.
fn policy_weighed(play: &Play) -> bool {
    play.times(|place| {
        place.topic == "run.finished" && place.within("std/reviewing") && place.flow == "on.policy"
    }) >= 1
}

#[derive(Clone)]
pub(crate) struct Policied;

impl Scenario for Policied {
    const ACTS: usize = 4;

    async fn stage(&self) -> Play {
        let (rig, at) = node("api-simulated").await;
        let dir = shop_with_a_board(&rig, &[]).await;
        crate::fleets::fleet(&rig, json!({ "workers": 1, "reviewers": 3, "seats": 1 })).await;
        // The column's policy: seats taken each, decided once all have marked.
        crate::fleets::change(&rig, "stages", "review", json!({ "seating": "each", "decides": "all" })).await;
        for who in ["work", "shop-reviewer-2", "shop-reviewer-3"] {
            crate::hold(&at.join(format!("hold-{who}")));
        }
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("dir", dir.display().to_string());
        play.notes.insert("at", at.display().to_string());
        play
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        let at = PathBuf::from(play.note("at").to_string());
        match nth {
            // A card made ready, and taken into work, where its worker waits.
            0 => {
                let id = match super::card_called(play, "Add a cart").await {
                    Some(card) => card["id"].as_str().unwrap().to_string(),
                    None => crate::fleets::add(&play.rig, "Add a cart", &[]).await,
                };
                put(play, &id, "draft", "ready", None).await;
                play.notes.insert("card", id);
            }
            // In work, it is given a council of its own; its work goes on.
            1 => {
                let id = play.note("card").to_string();
                set(play, &id, json!({ "seats": 3, "needed": 3 })).await;
                open(&at, "work");
            }
            // Between the first mark and the second: two of the three to
            // approve, and a column of two seats, which the card says itself.
            2 => {
                let id = play.note("card").to_string();
                set(play, &id, json!({ "needed": 2 })).await;
                let rows = play.rig.read("/api/collections/shop/stages/records").await;
                let review =
                    rows["records"].as_array().unwrap().iter().find(|row| row["data"]["title"] == "review");
                if review.is_some_and(|row| row["data"]["seats"] != 2) {
                    crate::fleets::change(&play.rig, "stages", "review", json!({ "seats": 2 })).await;
                }
            }
            // Once the stage has taken both in, the other two mark.
            _ => {
                open(&at, "shop-reviewer-2");
                open(&at, "shop-reviewer-3");
            }
        }
    }

    fn heard(&self, nth: usize, play: &Play, event: &Event) -> bool {
        match nth {
            0 => event.topic == "agent.turn.started" && event.data["slot"] == "shop-worker-1",
            1 => event.topic == "card.marked" && event.data["by"] == "shop-reviewer-1",
            // The column's change comes to the card's review in the card's
            // turn, after the card's own: let go before then, the marks
            // would race it, and the card be decided first or after.
            2 => policy_weighed(play),
            _ => tidied(play) == 1,
        }
    }

    fn either(&self, place: &Place) -> Option<&'static str> {
        crate::either::a_seat_over(place)
    }

    async fn came_to(&self, play: &Play) -> Came {
        let mut came = shop_came_to(play, &AGENTS).await;
        // Three look, each in its own time, so their program is counted
        // by the seat, as in a council seated together.
        if let Some(started) = came.asked.get_mut("the program of the critic") {
            *started = started.div_ceil(3);
        }
        came
    }
}

/// Every place of the council: each seat's agent given its turn and at
/// it, each mark, each change taken in and each weighing.
pub(crate) fn of_the_council(place: &Place) -> bool {
    let weighs = place.within("std/reviewing")
        && ["on.marked", "on.retold", "on.policy"].contains(&place.flow.as_str())
        && place.topic == "step.finished";
    let seat = place.within("std/seat") && place.topic == "step.finished";
    place.topic == "agent.turn.started"
        || place.topic == BEGAN
        || ["card.marked", "card.council", "card.waiting", "review.passed"].contains(&place.topic.as_str())
        || weighs
        || seat
}
