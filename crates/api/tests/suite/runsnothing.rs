//! A factory that runs no programs itself (`--runs nothing`, card 1363):
//! every program it is asked to start on its own machine is refused, in a
//! sentence saying where it should go, and a step's is sent to the device
//! its owner named for them.

use reqwest::Method;
use serde_json::{Value, json};

use crate::Rig;

const SAID: &str = "this factory runs no programs on its own machine (it was started with `--runs nothing`)";

/// A factory started to run nothing, with its owner signed in.
async fn running_nothing(label: &str) -> Rig {
    let rig = Rig::with(label, |config, _| config.runs = Some(hosting::Runs::Nothing)).await;
    Rig::owned(rig).await
}

/// A step that writes `marker` with the stand-in, on `device` where one is said.
fn writes(marker: &std::path::Path, device: Option<&str>) -> String {
    let does = crate::standin::cmd(&["write", &marker.to_string_lossy(), "made"]);
    let device = device.map(|device| format!("    device: {device}\n")).unwrap_or_default();
    format!(
        "blueprint: writes\npermissions: [shell]\nsteps:\n  write:\n    do: shell\n{device}    with: {{ cmd: {does} }}\n"
    )
}

async fn key(rig: &Rig, scopes: &[&str]) -> String {
    let made = rig.send("/api/credentials", json!({ "name": "reader", "scopes": scopes })).await;
    made["token"].as_str().unwrap().to_string()
}

async fn applied(rig: &Rig, source: &str) -> Value {
    rig.send("/api/apply", json!({ "source": source, "wait": true })).await
}

fn why(applied: &Value) -> String {
    applied["finished"]["error"].as_str().unwrap_or_default().to_string()
}

#[tokio::test]
async fn a_factory_that_runs_nothing_refuses_a_shell_step_saying_where_to_send_it_and_keeps_so_across_a_start()
 {
    let mut rig = running_nothing("api-runsnothing").await;
    let marker = rig.dir.join("made-here");
    let refused = applied(&rig, &writes(&marker, None)).await;
    assert_eq!(refused["finished"]["status"], "failed", "{refused}");
    let said = why(&refused);
    assert!(said.contains(SAID) && said.contains("`device:`"), "{said}");
    assert!(said.contains(&format!("`{} device programs <name>`", brand::CLI)), "{said}");
    assert!(!marker.exists(), "nothing was run here");
    // Named to run here, it is refused all the same.
    let here = applied(&rig, &writes(&marker, Some("local"))).await;
    assert!(why(&here).contains(SAID), "{here}");
    assert!(!marker.exists());
    // How it stands is said, and that it was told so.
    assert_eq!(rig.read("/api/fleet").await["device"]["runs"], "nothing");
    let stands = rig.read("/api/gateway/programs").await;
    assert_eq!((&stands["runs"], &stands["device"]), (&json!("nothing"), &Value::Null), "{stands}");
    rig.event("system.runs", |event| event.data["runs"] == "nothing").await;

    // Started again saying nothing, it keeps what it was told.
    rig.config.runs = None;
    rig.restart().await;
    let again = applied(&rig, &writes(&marker, None)).await;
    assert!(why(&again).contains(SAID), "{again}");
    assert!(!marker.exists());
    // Told to run them here, it does.
    rig.config.runs = Some(hosting::Runs::Here);
    rig.restart().await;
    let ran = applied(&rig, &writes(&marker, None)).await;
    assert_eq!(ran["finished"]["status"], "ok", "{ran}");
    assert!(marker.exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_factory_that_runs_nothing_sends_a_shell_step_to_the_device_named_for_programs() {
    let hub = running_nothing("api-runsnothing-hub").await;
    let member = Rig::device("member-box").await;
    let invited = hub.send("/api/devices", json!({ "name": "builder-1", "at": hub.url })).await;
    member.send("/api/gateway/join", json!({ "invitation": invited["invitation"] })).await;
    hub.event("device.connected", |event| event.data["device"] == "builder-1").await;

    // A device that is not of the fleet is not named, nor this one; naming takes `admin`.
    let (status, nobody) = hub
        .call(Method::PUT, "/api/gateway/programs", Some(&hub.token), Some(json!({ "device": "nemo" })))
        .await;
    assert_eq!(status, reqwest::StatusCode::NOT_FOUND, "{nobody}");
    let (status, own) = hub
        .call(
            Method::PUT,
            "/api/gateway/programs",
            Some(&hub.token),
            Some(json!({ "device": "test-device" })),
        )
        .await;
    assert_eq!(status, reqwest::StatusCode::BAD_REQUEST, "{own}");
    let named = json!({ "device": "builder-1" });
    let reader = key(&hub, &["fleet:read"]).await;
    let (status, _) =
        hub.call(Method::PUT, "/api/gateway/programs", Some(&reader), Some(named.clone())).await;
    assert_eq!(status, reqwest::StatusCode::FORBIDDEN);
    let (status, answer) =
        hub.call(Method::PUT, "/api/gateway/programs", Some(&hub.token), Some(named)).await;
    assert_eq!((status, &answer["device"]), (reqwest::StatusCode::OK, &json!("builder-1")), "{answer}");
    hub.event("device.programs", |event| event.data["device"] == "builder-1").await;

    // The step names no device, and runs on that one; what it prints comes back.
    let marker = member.dir.join("made-there");
    let ran = applied(&hub, &writes(&marker, None)).await;
    assert_eq!(ran["finished"]["status"], "ok", "{ran}");
    assert!(marker.exists(), "the command ran on the member's side");
    assert!(!hub.dir.join("made-there").exists());

    // Named none again, the same step is refused.
    let (_, none) = hub
        .call(Method::PUT, "/api/gateway/programs", Some(&hub.token), Some(json!({ "device": null })))
        .await;
    assert_eq!(none["device"], Value::Null, "{none}");
    let refused = applied(&hub, &writes(&marker, None)).await;
    assert!(why(&refused).contains(SAID), "{refused}");
}

#[tokio::test]
async fn a_factory_that_runs_nothing_refuses_a_service_saying_to_start_its_blueprint_on_a_device() {
    let rig = running_nothing("api-runsnothing-service").await;
    let does = crate::standin::cmd(&["say", "up"]);
    let source = format!(
        "blueprint: hosts\npermissions: [shell, fleet:write]\nsteps:\n  up:\n    do: service.start\n    with: {{ name: web, cmd: {does} }}\n"
    );
    let refused = applied(&rig, &source).await;
    assert_eq!(refused["finished"]["status"], "failed", "{refused}");
    let said = why(&refused);
    assert!(said.contains(SAID) && said.contains("a service is not started here"), "{said}");
    assert!(said.contains("`instance.start` with `device`"), "{said}");
    assert_eq!(rig.read("/api/fleet").await["services"], json!([]), "none was started");
}

#[tokio::test]
async fn a_factory_that_runs_nothing_starts_no_agents_program_and_says_why() {
    let rig = running_nothing("api-runsnothing-agent").await;
    rig.send("/api/agents", json!({ "name": "helper", "adapter": "worker" })).await;
    let source = "blueprint: asks\npermissions: [agents]\nsteps:\n  ask: { do: agent.task, with: { slot: helper, prompt: \"Say hello.\" } }\n";
    let asked = applied(&rig, source).await;
    assert_eq!(asked["finished"]["status"], "failed", "{asked}");
    let said = asked.to_string();
    assert!(said.contains(SAID) && said.contains("helper's program is not started here"), "{said}");
    assert!(said.contains("an agent's turns on a linked device are not there yet"), "{said}");
    let turn = rig.read("/api/agents/helper/turns").await["turns"][0].clone();
    assert!(turn["error"].as_str().is_some_and(|error| error.contains(SAID)), "{turn}");
    // Nor is it tried.
    let (status, tried) = rig.call(Method::POST, "/api/agents/helper/try", Some(&rig.token), None).await;
    assert!(!status.is_success() && tried.to_string().contains(SAID), "{status} {tried}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_factory_that_runs_its_programs_runs_a_step_here_whatever_device_is_named_for_programs() {
    let hub = Rig::new().await;
    let member = Rig::device("member-box").await;
    let invited = hub.send("/api/devices", json!({ "name": "builder-1", "at": hub.url })).await;
    member.send("/api/gateway/join", json!({ "invitation": invited["invitation"] })).await;
    hub.event("device.connected", |event| event.data["device"] == "builder-1").await;
    let (_, named) = hub
        .call(Method::PUT, "/api/gateway/programs", Some(&hub.token), Some(json!({ "device": "builder-1" })))
        .await;
    assert_eq!((&named["runs"], &named["device"]), (&json!("here"), &json!("builder-1")), "{named}");
    assert_eq!(hub.read("/api/fleet").await["device"]["runs"], "here");

    let marker = hub.dir.join("made-here");
    let ran = applied(&hub, &writes(&marker, None)).await;
    assert_eq!(ran["finished"]["status"], "ok", "{ran}");
    assert!(marker.exists(), "the command ran here, as it always did");
    assert!(!member.dir.join("made-here").exists());
}
