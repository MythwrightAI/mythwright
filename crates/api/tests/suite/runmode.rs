//! How a project's work is run (card 1426): a project setting of four modes,
//! Autopilot until it is said, the one row of `run-mode`, changed by its
//! route, by `mw project mode` and by its `process` settings file alike. A
//! guided process reads it as it begins and at each gate, so one running
//! follows a changed mode at its next gate; under Agent decides and You direct
//! no guided process works a step, and no interview is begun.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::guided::{TALK, gate, gates, press, shop, three, writing};

async fn mode(rig: &Rig) -> Value {
    rig.read("/api/projects/shop/run-mode").await["mode"].clone()
}

async fn say(rig: &Rig, mode: &str) -> (StatusCode, Value) {
    rig.call(Method::PUT, "/api/projects/shop/run-mode", Some(&rig.token), Some(json!({ "mode": mode })))
        .await
}

/// A process started with no mode of its own: the project's.
fn unmoded() -> Value {
    json!({ "project": "shop", "title": "Brief", "channel": TALK, "agent": "scribe" })
}

#[tokio::test]
async fn a_new_projects_mode_is_autopilot_and_it_is_said_by_its_route_and_its_settings_file_alike() {
    let rig = writing("api-runmode-said").await;
    shop(&rig).await;
    let read = rig.read("/api/projects/shop/run-mode").await;
    assert_eq!(read["mode"], "autopilot", "{read}");
    let said: Vec<&str> =
        read["modes"].as_array().unwrap().iter().filter_map(|one| one["said"].as_str()).collect();
    assert_eq!(said, ["Guided", "Autopilot", "Agent decides", "You direct"]);
    let (status, now) = say(&rig, "guided").await;
    assert_eq!((status, now["mode"].clone()), (StatusCode::OK, json!("guided")), "{now}");
    // The file says it, and a file applied says it back.
    let shown = rig.send("/api/projects/shop/settings/process/export", json!({})).await;
    let text = shown["text"].as_str().unwrap().to_string();
    assert!(text.contains("mode = \"guided\""), "{text}");
    let applied = text.replace("mode = \"guided\"", "mode = \"direct\"");
    rig.send("/api/projects/shop/settings/process/apply", json!({ "text": applied })).await;
    assert_eq!(mode(&rig).await, "direct");
    // A mode that is none is refused at every door, in a sentence.
    let (status, refused) = say(&rig, "sometimes").await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    let wrong = text.replace("mode = \"guided\"", "mode = \"sometimes\"");
    let (status, refused) = rig
        .call(
            Method::POST,
            "/api/projects/shop/settings/process/apply",
            Some(&rig.token),
            Some(json!({ "text": wrong })),
        )
        .await;
    assert!(!status.is_success() && refused.to_string().contains("`mode`"), "{refused}");
    assert_eq!(mode(&rig).await, "direct");
}

#[tokio::test]
async fn a_running_guided_process_follows_a_mode_changed_while_it_waits_at_its_next_gate() {
    let rig = writing("api-runmode-follows").await;
    shop(&rig).await;
    let ids = three(&rig).await;
    say(&rig, "guided").await;
    let body = json!({ "blueprint": "std/guided", "project": "shop", "key": "brief", "params": unmoded() });
    let (status, came) = rig.post("/api/apply", body).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    let run = came["run"].as_str().unwrap().to_string();
    // Under guided the first gate waits; the mode changed while it waits holds from the next gate on.
    let first = gate(&rig, 1).await;
    say(&rig, "autopilot").await;
    press(&rig, &first, "Approve", None).await;
    let ended = crate::guided::ended(&rig, &run).await;
    assert_eq!(
        (ended["status"].clone(), ended["outputs"]["approved"].clone()),
        (json!("ok"), json!(ids)),
        "{ended}"
    );
    assert_eq!(gates(&rig).await.len(), 1, "only the gate pressed under guided was asked");
}

#[tokio::test]
async fn under_agent_decides_and_you_direct_no_guided_process_works_a_step_and_no_interview_is_begun() {
    let rig = writing("api-runmode-unguided").await;
    shop(&rig).await;
    three(&rig).await;
    for asked in ["agent", "direct"] {
        say(&rig, asked).await;
        let key = format!("brief-{asked}");
        let body = json!({ "blueprint": "std/guided", "project": "shop", "key": key, "params": unmoded(), "wait": true });
        let came = rig.send("/api/apply", body).await;
        assert_eq!(came["finished"]["outputs"]["unguided"], asked, "{came}");
        let begun = rig.send("/api/begin/interview.start", json!({ "project": "shop" })).await;
        assert_eq!(
            (begun["started"].clone(), begun["mode"].clone()),
            (json!(false), json!(asked)),
            "{begun}"
        );
    }
    assert_eq!(rig.count_of("agent.turn.queued").await, 0, "no step was worked");
    // The record stays on: what was said of the mode, and of each run, is there.
    assert!(rig.count_of("record.updated").await > 0 && rig.count_of("run.finished").await > 0);
}
