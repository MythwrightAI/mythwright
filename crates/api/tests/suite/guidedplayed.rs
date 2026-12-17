//! A guided process stopped anywhere and started again (`std/guided`, card 1419).
//!
//! Three steps under guided (and under autopilot, with no press), each worked by a stand-in agent that writes the spec and says so, each gated in the
//! process's channel and approved by a person. Wherever the daemon goes, every step is approved once, each gate is
//! said once, nothing is asked of a person twice, and the process ends with the three approved in their order.

use kernel::Event;
use serde_json::{Value, json};

use crate::found::Grain;
use crate::guided::{gates, press, shop, step};
use crate::observed::node_whose_writer;
use crate::simulation::{Came, Place, Play, Scenario, simulate};

/// The process started, and then, under guided, each of its three gates approved; under autopilot, nothing more.
#[derive(Clone)]
struct Guided {
    pressed: bool,
}

impl Scenario for Guided {
    const ACTS: usize = 4;

    async fn stage(&self) -> Play {
        let (rig, at) = node_whose_writer(
            "api-guidedplayed",
            &["write", "spec.md", "# Spec", "say", "The spec is written."],
        )
        .await;
        shop(&rig).await;
        step(&rig, json!({ "title": "Purpose", "order": 1, "learn": "Say what the shop is for." })).await;
        step(&rig, json!({ "title": "Spec", "order": 2, "learn": "Write the spec.", "checks": ["file"], "file": "spec.md" }))
            .await;
        step(&rig, json!({ "title": "Plan", "order": 3, "learn": "Write the plan." })).await;
        Play::on(rig, &at).await
    }

    /// Applying under the same key is the instance there is, and a gate pressed again is the answer it was: so an
    /// act the daemon went away in the middle of is done again as it is.
    async fn act(&self, nth: usize, play: &mut Play) {
        match nth {
            0 => {
                let params = crate::guided::params(if self.pressed { "guided" } else { "autopilot" });
                let body =
                    json!({ "blueprint": "std/guided", "project": "shop", "key": "brief", "params": params });
                let (status, came) = play.rig.post("/api/apply", body).await;
                assert_eq!(status, reqwest::StatusCode::OK, "{came}");
            }
            // Under autopilot there is nothing to press: the acts after the first wait for nothing more.
            _ if !self.pressed => {}
            gate => {
                let said = gates(&play.rig).await;
                let one = said.get(gate - 1).unwrap_or_else(|| panic!("gate {gate} was not said: {said:?}"));
                press(&play.rig, one, "Approve", None).await;
            }
        }
    }

    /// Each gate is the one message said here; the last act is over as the process's own run ends.
    fn heard(&self, nth: usize, play: &Play, _: &Event) -> bool {
        match nth {
            0..=2 if self.pressed => play.times(|place| place.topic == "channel.message") > nth,
            _ => play.times(|place| place.topic == "run.finished" && place.within("std/guided")) > 0,
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let rig = &play.rig;
        // What each gate says, its block's name (which holds the step's instance's id) left out.
        let said: Vec<Value> =
            gates(rig).await.into_iter().map(|(_, _, body)| json!(body.split("```decide").next())).collect();
        let instances = rig.read("/api/processes?project=shop").await;
        let mut ran: Vec<Value> = instances["instances"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|one| json!([one["blueprint"], one["status"]]))
            .collect();
        // In no order the factory promises.
        ran.sort_by_key(Value::to_string);
        let finished = rig
            .said(journal::EventQuery { topics: "run.finished".into(), limit: 1000, ..Default::default() })
            .await
            .into_iter()
            .filter_map(|event| event.data["outputs"]["approved"].as_array().map(Vec::len))
            .collect::<Vec<_>>();
        Came::default().with("gates", json!(said)).with("ran", json!(ran)).with("approved", json!(finished))
    }
}

/// Where the process is under way: anything either blueprint says, and the channel it speaks in.
fn in_the_process(place: &Place) -> bool {
    place.within("std/guided") || place.within("std/guided-step") || place.topic == "channel.decided"
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_guided_process_approves_each_step_once_wherever_the_daemon_is_stopped_in_it() {
    let grain = Grain::asked_or(Grain::Where(in_the_process));
    simulate("a guided process of three steps", Guided { pressed: true }, grain).await.holds();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_process_on_autopilot_goes_through_each_step_once_wherever_the_daemon_is_stopped_in_it() {
    let grain = Grain::asked_or(Grain::Where(in_the_process));
    simulate("a process of three steps on autopilot", Guided { pressed: false }, grain).await.holds();
}
