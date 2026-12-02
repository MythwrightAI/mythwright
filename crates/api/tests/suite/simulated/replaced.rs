//! A behaviour that ships replaced by the project's own while work is
//! under way, as the simulation plays it, stopped anywhere: the round
//! (`std/lane-round`), what it calls to work the card (`std/work`, which a
//! round begun again after a stop calls afresh), the review (`std/review`)
//! and a stage that stands (`std/reviewing`), each with the own `next`
//! written in `replaced.rs`.
//!
//! What is in hand as the project's own is loaded ends as it began, what
//! begins after runs the project's own, and the stage takes it only once
//! applied again by hand; stopped anywhere, before the load, in the middle
//! of it or after it, every card comes to the same, worked or reviewed by
//! the same, with nothing said twice or lost. A person not answered as
//! the daemon went does what they did again once it is back, as one does
//! who is not sure their click took: loading the same text again is
//! nothing new, and taking what is taken already takes nothing.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use kernel::Event;

use super::{put, ready, shop_came_to, shop_with_a_board, tidied};
use crate::fleets;
use crate::observed::node_with_stand_ins;
use crate::replaced::{REVIEW, ROUND, STAGE, doing_as_it_ships, written_from};
use crate::simulation::{Came, Place, Play, Scenario};

/// Which of the three is replaced.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Which {
    Round,
    Work,
    Review,
    Stage,
}

impl Which {
    fn name(self) -> &'static str {
        match self {
            Which::Round => "std/lane-round",
            Which::Work => "std/work",
            Which::Review => "std/review",
            Which::Stage => "std/reviewing",
        }
    }

    fn next(self) -> String {
        match self {
            Which::Round => ROUND.into(),
            Which::Work => doing_as_it_ships("std/work@13"),
            Which::Review => REVIEW.into(),
            Which::Stage => STAGE.into(),
        }
    }

    /// What is under way for the first card when the own is loaded.
    fn in_hand(self) -> &'static str {
        match self {
            Which::Round => "std/lane-round@17",
            Which::Work => "std/work@13",
            Which::Review | Which::Stage => "std/review@13",
        }
    }
}

/// Two cards, the own loaded once the first's round or review is under way.
#[derive(Clone)]
pub(crate) struct Replaced(pub Which);

/// Does `asked` of the daemon as a person does: where it is not answered
/// because the daemon went, they wait for it, and do it again once it is
/// back (the act is begun again).
async fn asked(play: &Play, method: Method, path: &str, body: Value) -> Value {
    let (status, answer) = play.rig.call(method, path, Some(&play.rig.token), Some(body)).await;
    if status != StatusCode::OK {
        // The play cuts the act short as the daemon goes; one answered so
        // while it stays is a fault of its own, said as such.
        let going = format!("the daemon to go, as {path} was answered {status}: {answer}");
        crate::soon(&going, std::future::pending::<()>()).await;
    }
    answer
}

/// Passes a card that waits in review, as a person does who was told it
/// waits for them: one they passed before the daemon went is not passed
/// again. One not in review is the play's fault, having waited for the
/// wrong thing, and is said so rather than passed over.
async fn passes(play: &Play, card: &str) {
    let id = play.note(card);
    let status = fleets::card(&play.rig, id).await["status"].clone();
    assert!(
        status == "review" || status == "done",
        "the {card} card, {id}, was to be passed in review and is in {status}: the play waited for the wrong thing"
    );
    put(play, id, "review", "done", None).await;
}

/// How many times a card has been said to wait for a person, in the play.
fn waited(play: &Play) -> usize {
    play.times(|place| place.topic == "card.waits")
}

/// Whether a place is within what the project's own runs, or of loading
/// and taking it: what the gate stops at.
pub(crate) fn own_or_loading(place: &Place) -> bool {
    let own = place.behaviour.split_once('@').is_some_and(|(_, version)| version.parse::<u64>().is_err());
    own || place.topic.starts_with("blueprint.")
        || (place.topic == "instance.updated" && place.behaviour.is_empty())
}

impl Replaced {
    /// Whether a reviewer reviews its cards: what is replaced is of review.
    fn reviewed(&self) -> bool {
        matches!(self.0, Which::Review | Which::Stage)
    }
}

impl Scenario for Replaced {
    const ACTS: usize = 5;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-simulated").await;
        let dir = shop_with_a_board(&rig, &[]).await;
        let reviewers = if self.reviewed() { 1 } else { 0 };
        fleets::fleet(&rig, json!({ "workers": 1, "reviewers": reviewers })).await;
        let own = written_from(&rig, self.0.name(), &self.0.next()).await;
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("dir", dir.display().to_string());
        play.notes.insert("own", own);
        play
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        match nth {
            0 => {
                let id = ready(play, "Add a cart").await;
                play.notes.insert("first", id);
            }
            // Loaded for the shop, while the first card is in hand.
            1 => {
                let body = json!({ "source": play.note("own"), "file": "own.js", "project": "shop" });
                asked(play, Method::POST, "/api/blueprints", body).await;
                play.notes.insert("loaded", "yes".into());
            }
            // The stage is applied again by hand once the first is through;
            // what is replaced otherwise is in effect for what begins.
            2 => {
                if self.0 == Which::Stage {
                    let path = "/api/projects/shop/blueprints/std%2Freviewing/take";
                    asked(play, Method::POST, path, json!({})).await;
                }
                let id = ready(play, "Add a till").await;
                play.notes.insert("second", id);
            }
            // With nobody to review, each card waits in review for a person,
            // who passes one and then the other, once the first is merged:
            // passed together, the two merged in either order.
            3 if !self.reviewed() => passes(play, "first").await,
            4 if !self.reviewed() => passes(play, "second").await,
            _ => {}
        }
    }

    fn heard(&self, nth: usize, play: &Play, event: &Event) -> bool {
        let reviewed = self.reviewed();
        match nth {
            0 => event.topic == "run.started" && event.data["blueprint"] == self.0.in_hand(),
            1 if self.0 == Which::Stage => play.notes.contains_key("loaded") && tidied(play) >= 1,
            1 => play.notes.contains_key("loaded"),
            2 if reviewed => tidied(play) >= 2,
            // Both cards are said to wait before the first is passed. Which
            // comes to review first is the daemon's pace: after a stop, the
            // first's round is begun again (it keeps nothing) and the second,
            // given the worker meanwhile, may come there first.
            // Counted among the places, as `tidied` is, so it is asked again
            // of whatever was said last when nothing more is.
            2 => waited(play) >= 2,
            3 if !reviewed => tidied(play) >= 1,
            _ => tidied(play) >= 2,
        }
    }

    /// What each card came to, and what worked or reviewed each: the
    /// version that ships, or the shop's own.
    async fn came_to(&self, play: &Play) -> Came {
        let agents: &[&str] = match self.reviewed() {
            false => &["shop-worker-1"],
            true => &["shop-worker-1", "shop-reviewer-1"],
        };
        let all = play.rig.read("/api/instances?project=shop&limit=1000").await;
        let name = self.0.name();
        let mut ran: Vec<Value> = all["instances"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|one| {
                let (named, version) = one["blueprint"].as_str()?.split_once('@')?;
                let whose = if version.parse::<u64>().is_ok() { version } else { "the shop's own" };
                // A card's round or review is keyed by the card; the stage by its row.
                let key = one["key"].as_str()?;
                // A card not yet made, where the play is looked at early, is nobody's.
                let made = |card: &str| play.notes.get(card).map(|id| format!("-{id}"));
                let of = ["first", "second"]
                    .into_iter()
                    .find(|card| made(card).is_some_and(|id| key.contains(&id)));
                let of = match of {
                    Some(card) => card.to_string(),
                    None if key.starts_with("reviewing-") => "the stage".into(),
                    None => return None,
                };
                (named == name).then(|| json!([of, whose]))
            })
            .collect();
        ran.sort_by_key(Value::to_string);
        ran.dedup();
        let mut came = shop_came_to(play, agents).await.with("what ran", json!(ran));
        // Whether the second card waited for the first is the stand-ins'
        // pace, not the factory's: the first may be through by then.
        if let Some(Value::Object(histories)) = came.same.get_mut("histories") {
            for said in histories.values_mut() {
                if let Value::Array(lines) = said {
                    lines.retain(|line| {
                        let line = line.as_str().unwrap_or_default();
                        !line.starts_with("it waits its turn") && line != "its turn came"
                    });
                }
            }
        }
        came
    }
}
