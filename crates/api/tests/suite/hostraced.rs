//! The hosting behaviours that ship as JavaScript raced against the texts
//! they stand in for: the same rollout asked of each, the same events
//! said in the same order with the same data, and what each cost.

use serde_json::{Value, json};

use crate::Rig;
use crate::hostscripts::{Tally, tally};

/// Something that answers every connection to its port with its name: the port.
async fn version(name: &'static str) -> u64 {
    use tokio::io::AsyncWriteExt;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let _ = stream.write_all(name.as_bytes()).await;
        }
    });
    u64::from(port)
}

/// What a slot called `name` is told, for a version that answers at `at`.
fn slot(name: &str, at: u64, more: Value) -> Value {
    let mut params = json!({
        "name": name,
        "service": { "cmd": [crate::STANDIN, "idle"], "port": at, "restart": "never" },
        "weights": [50, 100],
        "observe": "50ms",
    });
    for (key, value) in more.as_object().cloned().unwrap_or_default() {
        params[key] = value;
    }
    params
}

/// Applied under the slot's own name, so that the text's and the
/// behaviour's are two instances.
async fn apply(rig: &Rig, blueprint: &str, params: Value) -> Value {
    let key = params["name"].clone();
    rig.send("/api/apply", json!({ "blueprint": blueprint, "params": params, "key": key, "wait": true }))
        .await
}

/// One slot rolled out twice by `blueprint` (a first version, then a
/// second told `more`), and what that came to.
async fn rolled(rig: &Rig, blueprint: &str, name: &str, more: Value) -> (Value, Tally) {
    let (one, two) = (version("one").await, version("two").await);
    let first = apply(rig, blueprint, slot(name, one, json!({}))).await;
    assert_eq!(first["finished"]["status"], "ok", "{blueprint}: {first}");
    let second = apply(rig, blueprint, slot(name, two, more)).await;
    let fields = ["topic", "weight", "generation", "stages", "unwatched"];
    let tallied = tally(rig, first["instance"].as_str().unwrap(), &fields).await;
    // What it hosts is stopped with it.
    let _ =
        rig.post(&format!("/api/instances/{}/stop", first["instance"].as_str().unwrap()), json!({})).await;
    let mut finished = second["finished"].clone();
    if let Some(error) = finished["error"].as_str() {
        finished["error"] = json!(error.replace(name, "<slot>"));
    }
    (finished, tallied)
}

/// What a finished run came to, as both ways must have it.
fn came(finished: &Value) -> Value {
    let error = finished["error"].as_str().map(|error| kernel::why::reason(error).to_string());
    json!({
        "status": finished["status"],
        "error": error,
        "generation": finished["outputs"]["generation"],
        "unwatched": finished["outputs"]["unwatched"],
    })
}

#[tokio::test]
async fn a_slot_that_ships_as_javascript_rolls_out_and_back_as_its_blueprint_did() {
    let rig = Rig::new().await;
    let ways = [
        ("promoted unwatched", json!({})),
        ("rolled back for want of connections", json!({ "min_connections": 1 })),
        ("replaced at once", json!({ "rollout": "replace" })),
    ];
    for (n, (what, more)) in ways.iter().enumerate() {
        let (text, by_text) = rolled(&rig, "std/slot@2", &format!("text-{n}"), more.clone()).await;
        let (behaved, by_behaviour) = rolled(&rig, "std/slot", &format!("js-{n}"), more.clone()).await;
        eprintln!("slot, {what}: text {by_text:?}");
        eprintln!("slot, {what}: behaviour {by_behaviour:?}");
        assert_eq!(came(&text), came(&behaved), "{what}: {text} / {behaved}");
        assert_eq!(by_text.said, by_behaviour.said, "{what}");
        assert!(
            by_behaviour.runs <= by_text.runs
                && by_behaviour.steps <= by_text.steps
                && by_behaviour.events <= by_text.events,
            "{what}: {by_text:?} / {by_behaviour:?}"
        );
    }
}

#[tokio::test]
async fn a_slot_its_blueprint_rolled_out_is_rolled_out_next_by_the_behaviour_from_where_it_was() {
    let rig = Rig::new().await;
    let (one, two) = (version("one").await, version("two").await);
    let first = apply(&rig, "std/slot@2", slot("web", one, json!({}))).await;
    assert_eq!(first["finished"]["outputs"]["generation"], 1, "{first}");
    // The program upgraded: the same slot applied by its bare name is the
    // same instance, carried on by the behaviour with what the text kept.
    let next = apply(&rig, "std/slot", slot("web", two, json!({}))).await;
    assert_eq!(next["instance"], first["instance"], "{next}");
    assert_eq!(next["finished"]["status"], "ok", "{next}");
    assert_eq!(next["finished"]["outputs"]["generation"], 2, "{next}");
    assert_eq!(next["finished"]["outputs"]["service"], "web-g2", "{next}");
    let fleet = rig.read("/api/fleet").await;
    let services: Vec<&str> =
        fleet["services"].as_array().unwrap().iter().filter_map(|one| one["name"].as_str()).collect();
    assert_eq!(services, ["web-g2"], "the text's version was retired by the behaviour: {fleet}");
    let _ =
        rig.post(&format!("/api/instances/{}/stop", first["instance"].as_str().unwrap()), json!({})).await;
}
