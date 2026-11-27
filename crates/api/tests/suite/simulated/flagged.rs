//! A flag turned on where the environment's rule names who approves, as
//! the simulation plays it: the flags are `std/flags`, the behaviour that
//! ships as JavaScript; Ada asks, the flag waits for Grace, Grace lets it
//! go on, and it is written once, saying who asked and who let it.
//! Stopped anywhere, the asking is waited for again and the flag comes to
//! the same.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use kernel::Event;

use crate::observed::{alive, node_with_stand_ins, under_way};
use crate::simulation::{Came, Grain, Play, Scenario, simulate};

#[derive(Clone)]
pub(crate) struct Flagged;

/// What Shop's prod says of the flag now.
async fn says(play: &Play) -> Value {
    let shown = play.rig.read("/api/projects/shop/environments/prod").await;
    shown["vars"]["FLAG_NEW_CHECKOUT"]["value"].clone()
}

/// The go-ahead asked last for prod, where one was asked.
async fn last_ask(play: &Play) -> Option<String> {
    let asked = play.rig.read("/api/events/recent?topics=project.approval.asked&limit=50").await;
    let events = asked["events"].as_array().cloned().unwrap_or_default();
    let last = events
        .iter()
        .filter(|event| event["data"]["environment"] == "prod")
        .max_by_key(|event| event["seq"].as_u64());
    last.and_then(|event| event["data"]["ask"].as_str().map(str::to_string))
}

impl Scenario for Flagged {
    const ACTS: usize = 2;

    async fn stage(&self) -> Play {
        let (rig, at) = node_with_stand_ins("api-simulated").await;
        rig.send("/api/tier", json!({ "tier": "premium" })).await;
        let grace = crate::kept::person(&rig, "Grace").await;
        let made =
            rig.send("/api/projects", json!({ "name": "Shop", "set_up": ["environments", "flags"] })).await;
        assert!(made["set_up"]["flags"].is_string(), "{made}");
        let row = rig
            .send("/api/collections/shop/flags/records", json!({ "fields": { "name": "new-checkout" } }))
            .await;
        let rule = json!({ "approve": ["grace@example.com"] });
        let path = "/api/projects/shop/environments/prod/rules";
        let (status, said) = rig.call(Method::PUT, path, Some(&rig.token), Some(rule)).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        let mut play = Play::on(rig, &at).await;
        play.notes.insert("grace", grace.token.clone());
        play.notes.insert("row", row["id"].as_str().unwrap().to_string());
        play
    }

    async fn act(&self, nth: usize, play: &mut Play) {
        match nth {
            // Ada turns it on in prod, where the rule names Grace: it waits.
            0 => {
                let asked = play.rig.read("/api/events/recent?topics=project.flag.asked&limit=5").await;
                if asked["events"].as_array().is_none_or(Vec::is_empty) {
                    let path = "/api/projects/shop/flags/new-checkout/prod";
                    let token = play.rig.token.clone();
                    play.rig.call(Method::PUT, path, Some(&token), Some(json!({ "value": "on" }))).await;
                }
            }
            // Grace lets it go on, as somebody does who is not sure their asking took.
            _ => {
                if says(play).await != json!("on")
                    && let Some(ask) = last_ask(play).await
                {
                    let grace = play.note("grace").to_string();
                    let path = format!("/api/asked/{ask}/approve");
                    play.rig.call(Method::POST, &path, Some(&grace), Some(json!({}))).await;
                }
            }
        }
    }

    fn heard(&self, nth: usize, _: &Play, event: &Event) -> bool {
        match nth {
            0 => event.topic == "project.approval.asked",
            _ => event.topic == "project.flag.changed" && event.data["environment"] == "prod",
        }
    }

    async fn came_to(&self, play: &Play) -> Came {
        let row = play.note("row").to_string();
        let changed = play.rig.read("/api/events/recent?topics=project.flag.changed&limit=50").await;
        let written: Vec<Value> = changed["events"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|event| event["data"]["record"] == json!(row))
            .map(|event| {
                json!([event["data"]["environment"], event["data"]["shown"], event["data"]["asked_by_name"]])
            })
            .collect();
        Came::default()
            .with("what prod says of the flag", says(play).await)
            .with("how the flag was written", json!(written))
            .with("alive", alive(&play.rig, None).await)
            .with("runs under way", under_way(&play.rig).await)
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_flag_that_waits_for_a_go_ahead_is_written_once_wherever_the_daemon_is_stopped() {
    let grain = Grain::asked_or(Grain::Where(|place| place.topic == "step.started" && place.nth == 1));
    simulate("a flag that waits for a go-ahead", Flagged, grain).await.holds();
}
