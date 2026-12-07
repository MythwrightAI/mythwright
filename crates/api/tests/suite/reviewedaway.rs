//! A card moved out of review while an agent is looking at it, and back,
//! stopped anywhere about the move and started again (card 428).
//!
//! Two agents look at a card in review: the one its review asks
//! (`std/review`), and one a row of `segments` lays in the stage's list
//! before the review (`std/turn`, called by the stage's run that has the
//! list gone through). In each scenario the one looking waits, once its
//! program is there, until the play lets it work; meanwhile somebody moves
//! the card back to the drafts. Then it is made ready again, worked again,
//! looked at again and merged.
//!
//! A turn an agent had in hand as the daemon stopped is begun again as it
//! starts, before anybody asks for it, and is given to whoever asks for it
//! again. Stopped as the card is moved, or anywhere until what looked at
//! it has taken the move in, the daemon must not leave that turn to its
//! agent with nobody waiting for it: the agent's program would be at work,
//! and counted, for a card nobody is looking at any more.

use std::path::PathBuf;

use kernel::Event;
use serde_json::{Value, json};

use crate::Rig;
use crate::fleets;
use crate::found::{Found, Grain};
use crate::lanes::move_card;
use crate::simulated::{moved, ready, shop_came_to, shop_with_a_board, tidied};
use crate::simulation::{BEGAN, Came, Place, Play, Scenario, simulate};

/// The program of whoever looks waits here, once it is there, until the
/// play lets it work: so that the card can be moved away while it is at it.
const AT_WORK: &str = "at-work";

/// A node whose agents are stand-ins as the simulation's are, but that the
/// one who looks waits a second time, at [`AT_WORK`], before it approves.
async fn node(label: &str) -> (Rig, PathBuf) {
    let mut at = None;
    let rig = Rig::with(label, |config, dir| {
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        let (began, hold, ended, work) = (file("began"), file("hold"), file("ended"), file(AT_WORK));
        crate::hold(&dir.join(AT_WORK));
        let stands_in = |who: &str, does: &[&str]| {
            let first = ["read", "tell", &began, who, "held", &hold, who];
            crate::standin::argv(&[&first[..], does, &["append", &ended, who][..]].concat())
        };
        let writes =
            stands_in("writer", &["write", "CHANGES-%:sum%.md", "changed", "say", "I changed a file."]);
        let looks = stands_in(
            "critic",
            &["held", &work, "critic", "say", "It does what the card asks.", "say", "DECISION: approve"],
        );
        config.adapters.push(("writer".into(), writes));
        config.adapters.push(("critic".into(), looks));
        at = Some(dir.to_path_buf());
    })
    .await;
    (Rig::owned(rig).await, at.unwrap())
}

/// Whether the first turn of whoever looks is over, however it ended.
fn first_turn_over(play: &Play) -> bool {
    play.times(|place| place.topic == "agent.turn.finished" && place.who == "shop-reviewer-1") >= 1
}

/// Whether the program of whoever looks is a place the play passed.
fn critic_there(place: &Place) -> bool {
    place.topic == BEGAN && place.who == "critic"
}

/// A card is worked and comes to review, where it is moved back to the
/// drafts while an agent looks at it; made ready again, it is worked,
/// looked at and merged. `listed` says whether the one who looks the
/// first time is laid in the stage's list before the review.
#[derive(Clone)]
struct ReviewedAway {
    listed: bool,
}

impl Scenario for ReviewedAway {
    const ACTS: usize = 4;

    async fn stage(&self) -> Play {
        let (rig, at) = node(if self.listed { "api-listedaway" } else { "api-reviewedaway" }).await;
        let dir = shop_with_a_board(&rig, &[]).await;
        fleets::fleet(&rig, json!({ "workers": 1, "reviewers": 1 })).await;
        if self.listed {
            let row = json!({
                "title": "First look", "stage": "review", "order": 5, "does": "std/turn", "role": "reviewer",
                "ends": ["passed=on failed=back"],
            });
            fleets::add_row(&rig, "segments", row).await;
        }
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("dir", dir.display().to_string());
        play.notes.insert("work", at.join(AT_WORK).display().to_string());
        play
    }

    /// Looking first, as a person does.
    async fn act(&self, nth: usize, play: &mut Play) {
        if nth == 0 {
            let id = ready(play, "Hang the door").await;
            play.notes.insert("card", id);
            return;
        }
        let id = play.note("card").to_string();
        let column = fleets::card(&play.rig, &id).await["status"].clone();
        // Whoever looks is let work, however often it is asked from here;
        // where its review is over already, the card is made ready again
        // at once, so that what is waited for after is still to be said.
        if nth == 2 {
            crate::pass(&PathBuf::from(play.note("work")), 100);
        }
        let again = if self.listed { 3 } else { 2 };
        match (nth, column.as_str()) {
            (1, Some("review")) => move_card(&play.rig, &id, "draft", Some("Not yet.")).await,
            (nth, Some("draft")) if nth == again => move_card(&play.rig, &id, "ready", Some("Now.")).await,
            _ => {}
        }
    }

    fn heard(&self, nth: usize, play: &Play, event: &Event) -> bool {
        match nth {
            // Its program is there, and waits to be let work.
            0 => play.times(critic_there) >= 1,
            // It is in the drafts; and its review, which stops itself as
            // its card is moved away, is over, with the turn its agent had:
            // a turn left at work for nobody is never over, its program
            // waiting to be let work, and the play does not come to rest.
            // The turn a list lays before the review is nobody's to call
            // off, and goes on until its agent is let work.
            1 if self.listed => moved(event, play.note("card"), "draft"),
            1 => {
                play.times(|place| place.topic == "instance.finished" && place.within("std/review")) >= 1
                    && first_turn_over(play)
            }
            // The first turn of whoever looked is over, however it ended:
            // the one a list laid once it is let work.
            2 if self.listed => first_turn_over(play),
            _ => tidied(play) == 1,
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        // And how each turn of whoever looks ended: one at work for a card
        // nobody looks at any more is let go of, as it would have been with
        // nothing in the way, and does not end as one that was answered.
        let turns = play.rig.read("/api/agents/shop-reviewer-1/turns").await;
        let mut ended: Vec<Value> = turns["turns"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|turn| json!([turn["status"], turn["decision"]]))
            .collect();
        ended.sort_by_key(Value::to_string);
        shop_came_to(play, &["shop-worker-1", "shop-reviewer-1"])
            .await
            .with("how the turns of whoever looks ended", json!(ended))
    }
}

/// Where the card is moved and what looked at it takes that in; and
/// where whoever looks is first queued, begins and has its program there,
/// the daemon begun again having its turn in hand as the card is moved.
fn about_the_move(place: &Place) -> bool {
    let turn = place.topic == "agent.turn.queued" || place.topic == "agent.turn.started";
    let first = place.nth == 1 && ((turn && place.who == "shop-reviewer-1") || critic_there(place));
    first
        || (place.topic == "board.item.moved" && place.nth == 2)
        || (place.within("std/review") && place.flow == "on.moved")
        || (place.within("std/reviewing") && place.flow == "on.came" && place.nth <= 4)
        || (place.topic == "agent.turn.finished" && place.who == "shop-reviewer-1" && place.nth == 1)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_card_moved_out_of_review_while_its_review_looks_comes_to_the_same_wherever_the_daemon_is_stopped()
{
    let grain = Grain::asked_or(Grain::Where(about_the_move));
    let found =
        simulate("a card taken out of its review and back", ReviewedAway { listed: false }, grain).await;
    found.holds();
    // Its agent's program was there before the card was moved away.
    there_before_the_move(&found);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_card_moved_out_of_review_while_its_list_has_an_agent_look_comes_to_the_same_wherever_the_daemon_is_stopped()
 {
    let grain = Grain::asked_or(Grain::Where(about_the_move));
    let found = simulate(
        "a card taken out of review while its list has an agent look, and back",
        ReviewedAway { listed: true },
        grain,
    )
    .await;
    found.holds();
    there_before_the_move(&found);
}

/// Holds that the program of whoever looks was there, with nothing in the
/// way, before the card was moved away, and that the play was stopped
/// about the move, as each place of [`about_the_move`] is played.
fn there_before_the_move(found: &Found) {
    let moved_away =
        |place: &Place| place.topic == "board.item.moved" && place.behaviour.is_empty() && place.nth == 2;
    let there = found.passed.iter().position(critic_there);
    let away = found.passed.iter().position(moved_away);
    assert!(
        there.zip(away).is_some_and(|(there, away)| there < away),
        "the program of whoever looks was not there before the card was moved away"
    );
    assert!(found.tried.len() >= 10 || std::env::var("SIMULATE").is_ok(), "{}", found.tried.len());
}
