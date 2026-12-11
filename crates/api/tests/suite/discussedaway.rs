//! A discussion taken away while one of its agents has its turn, stopped
//! anywhere about that and started again (card 428).
//!
//! The scenario is a channel that offers its agents discussions, where a
//! person asks one agent something and that agent names the other in its
//! answer; the other's turn in the discussion waits, once its program is
//! there, until the play lets it work. Meanwhile somebody stops what offers
//! the channel discussions, which stops the discussion under way, and its
//! agent's turn is called off.
//!
//! A turn an agent had in hand as the daemon stopped is begun again as it
//! starts, before anybody asks for it, and is given to whoever asks for it
//! again. Stopped as the discussion is taken away, or anywhere until its
//! turn is called off, the daemon must not leave that turn to its agent
//! with nobody waiting for it: its program would be at work for a
//! discussion that is over.

use std::path::PathBuf;

use kernel::Event;
use serde_json::{Value, json};

use crate::Rig;
use crate::found::Grain;
use crate::simulation::{BEGAN, Came, Place, Play, Scenario, simulate};

/// The program of the one named waits here, once it is there, until the
/// play lets it work.
const AT_WORK: &str = "at-work";

/// What the person asks, which begins it.
const ASKED: &str = "@writer how do we keep sessions?";

#[derive(Clone)]
struct TakenAway;

/// Whether the program of the agent named in the discussion is a place
/// the play passed.
fn critic_there(place: &Place) -> bool {
    place.topic == BEGAN && place.who == "critic"
}

/// Whether the critic's turn is over, however it ended.
fn critic_over(play: &Play) -> bool {
    play.times(|place| place.topic == "agent.turn.finished" && place.who == "critic") >= 1
}

impl Scenario for TakenAway {
    const ACTS: usize = 2;

    async fn stage(&self) -> Play {
        let mut at = None;
        let rig = Rig::with("api-discussedaway", |config, dir| {
            let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
            let (began, hold, ended, work) = (file("began"), file("hold"), file("ended"), file(AT_WORK));
            crate::hold(&dir.join(AT_WORK));
            let stands_in = |who: &str, does: &[&str]| {
                let first = ["read", "tell", &began, who, "held", &hold, who];
                crate::standin::argv(&[&first[..], does, &["append", &ended, who][..]].concat())
            };
            let asks = [
                "where",
                "keep sessions",
                "(",
                "say",
                "One table. @critic, is that right?",
                "exit",
                "0",
                ")",
            ];
            config
                .adapters
                .push(("writer".into(), stands_in("writer", &[&asks[..], &["say", "Fine."]].concat())));
            let agrees = ["held", &work, "critic", "say", "Yes.", "say", "DECISION: agree"];
            config.adapters.push(("critic".into(), stands_in("critic", &agrees)));
            at = Some(dir.to_path_buf());
        })
        .await;
        let rig = Rig::owned(rig).await;
        rig.send("/api/channels", json!({ "name": "design" })).await;
        for agent in ["writer", "critic"] {
            rig.send("/api/agents", json!({ "name": agent, "adapter": agent, "channel": "design" })).await;
        }
        let params = json!({ "channel": "design", "agents": ["writer", "critic"] });
        let offer =
            json!({ "blueprint": "std/discuss", "key": "discuss-design", "params": params, "wait": true });
        rig.send("/api/apply", offer).await;
        let at = at.unwrap();
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("work", at.join(AT_WORK).display().to_string());
        play
    }

    /// Looking first, as a person does.
    async fn act(&self, nth: usize, play: &mut Play) {
        match nth {
            0 => {
                let there = play.rig.read("/api/channels/design/messages").await;
                let said = there["messages"].as_array().into_iter().flatten().any(|one| one["body"] == ASKED);
                if !said {
                    play.rig.send("/api/channels/design/messages", json!({ "body": ASKED })).await;
                }
            }
            // What offers the channel discussions is stopped, where it is
            // still there.
            _ => {
                let live = play.rig.read("/api/processes?live=true&limit=1000").await;
                let offers = live["instances"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|one| one["key"] == "discuss-design")
                    .and_then(|one| one["id"].as_str())
                    .map(str::to_string);
                if let Some(id) = offers {
                    play.rig.send(&format!("/api/processes/{id}/stop"), json!({})).await;
                }
            }
        }
    }

    fn heard(&self, nth: usize, play: &Play, _: &Event) -> bool {
        match nth {
            // The one named has its turn, and its program waits to be let work.
            0 => play.times(critic_there) >= 1,
            // What offered discussions is over, and so is the critic's turn:
            // a turn left at work for nobody is never over, its program
            // waiting to be let work, and the play does not come to rest.
            _ => {
                play.times(|place| place.topic == "instance.finished" && place.within("std/discuss")) >= 1
                    && play
                        .times(|place| place.topic == "instance.finished" && place.within("std/discussion"))
                        >= 1
                    && critic_over(play)
            }
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let rig = &play.rig;
        let top = rig.read("/api/channels/design/messages").await;
        let top: Value =
            top["messages"].as_array().into_iter().flatten().map(|one| one["body"].clone()).collect();
        let turns = rig.read("/api/agents/critic/turns").await;
        let ended: Value = turns["turns"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|turn| json!([turn["status"], turn["decision"]]))
            .collect();
        let mut came = Came::default().with("channel", top).with("how the critic's turns ended", ended);
        came.asked = crate::observed::asked(rig, &["writer", "critic"]).await;
        came
    }

    /// Whoever is still held is let go once the play is over: the critic's
    /// program, called off, is ended with its turn.
    async fn strike(&self, play: &mut Play) {
        crate::pass(&PathBuf::from(play.note("work")), 10);
    }
}

/// Where the discussion is taken away and its turn called off, and where
/// the critic's turn is queued, begins and has its program there, the
/// daemon begun again having it in hand as the discussion is taken away.
fn about_the_stop(place: &Place) -> bool {
    let turn = ["agent.turn.queued", "agent.turn.started", "agent.turn.finished"];
    (turn.contains(&place.topic.as_str()) && place.who == "critic")
        || critic_there(place)
        || place.topic.starts_with("instance.")
            && (place.within("std/discuss") || place.within("std/discussion"))
        || place.topic == "channel.discussion.withdrawn"
        || (place.within("std/discuss") && !place.flow.is_empty() && place.flow != "main")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_discussion_taken_away_while_an_agent_has_its_turn_comes_to_the_same_wherever_the_daemon_is_stopped()
 {
    let grain = Grain::asked_or(Grain::Where(about_the_stop));
    let found = simulate("a discussion taken away during a turn", TakenAway, grain).await;
    found.holds();
    let stopped = |place: &Place| place.topic == "instance.stopped" && place.within("std/discuss");
    let there = found.passed.iter().position(critic_there);
    let away = found.passed.iter().position(stopped);
    assert!(
        there.zip(away).is_some_and(|(there, away)| there < away),
        "the critic's program was not there before the discussion was taken away"
    );
    assert!(found.tried.len() >= 8 || std::env::var("SIMULATE").is_ok(), "{}", found.tried.len());
}
