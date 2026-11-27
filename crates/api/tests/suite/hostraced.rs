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

/// A project's flags kept by `blueprint`: one past its day, told to whose
/// it is; one turned on in an environment whose rule names Grace, which
/// she lets go on; and one she does not. What it came to, tallied.
async fn flagged(rig: &Rig, grace: &crate::kept::Person, blueprint: &str, project: &str) -> Tally {
    use reqwest::Method;
    rig.send("/api/projects", json!({ "name": project })).await;
    let id = project.to_lowercase();
    // The flags first: once a project has environments, what is applied
    // for it names one, and what a project starts with names none.
    let applied = rig
        .send(
            "/api/apply",
            json!({ "blueprint": blueprint, "project": id, "params": { "project": id }, "wait": true }),
        )
        .await;
    assert_eq!(applied["finished"]["status"], "ok", "{blueprint}: {applied}");
    let made =
        rig.send("/api/apply", json!({ "blueprint": "std/environments", "project": id, "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let ada = rig.read("/api/me").await["actor"].as_str().unwrap().to_string();
    let rows = format!("/api/collections/{id}/flags/records");
    let fields = json!({ "name": "old-banner", "owner": ada, "until": "2020-01-31" });
    let old = rig.send(&rows, json!({ "fields": fields })).await["id"].clone();
    rig.event("inbox.told", |event| event.data["about"] == old).await;
    let rules = format!("/api/projects/{id}/environments/prod/rules");
    let rule = json!({ "approve": ["grace@example.com"] });
    let (status, said) = rig.call(Method::PUT, &rules, Some(&rig.token), Some(rule)).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{said}");
    for (flag, answer) in [("new-checkout", "approve"), ("new-cart", "decline")] {
        let row = rig.send(&rows, json!({ "fields": { "name": flag } })).await["id"].clone();
        let path = format!("/api/projects/{id}/flags/{flag}/prod");
        let mark = rig.mark();
        let (status, came) =
            rig.call(Method::PUT, &path, Some(&rig.token), Some(json!({ "value": "on" }))).await;
        assert_eq!(status, reqwest::StatusCode::ACCEPTED, "{came}");
        let asked = rig
            .event("project.approval.asked", |event| event.seq > mark && event.data["environment"] == "prod")
            .await;
        let ask = asked.data["ask"].as_str().unwrap().to_string();
        let answered = format!("/api/asked/{ask}/{answer}");
        let (status, said) = rig.call(Method::POST, &answered, Some(&grace.token), Some(json!({}))).await;
        assert_eq!(status, reqwest::StatusCode::OK, "{said}");
        match answer {
            "approve" => drop(rig.event("project.flag.changed", |event| event.data["record"] == row).await),
            _ => drop(rig.event("inbox.told", |event| event.data["about"] == row).await),
        }
    }
    let fields = ["topic", "environment", "shown", "why", "kind", "asked_by_name"];
    tally(rig, applied["instance"].as_str().unwrap(), &fields).await
}

#[tokio::test]
async fn the_flags_that_ship_as_javascript_tell_approve_and_decline_as_their_blueprint_did() {
    let rig = Rig::new().await;
    rig.send("/api/tier", json!({ "tier": "premium" })).await;
    let grace = crate::kept::person(&rig, "Grace").await;
    let text = flagged(&rig, &grace, "std/flags@2", "Texted").await;
    let behaved = flagged(&rig, &grace, "std/flags", "Scripted").await;
    eprintln!("flags, text: {text:?}");
    eprintln!("flags, behaviour: {behaved:?}");
    assert_eq!(text.said, behaved.said);
    assert!(behaved.runs <= text.runs && behaved.steps <= text.steps && behaved.events <= text.events);
}

/// A project with a board and its own pipeline `pipelines/gates`, whose
/// pipelines `blueprint` runs: run by hand, refused for what it is not
/// handed, run as a card comes to a column, two under one key one after
/// the other. What it came to, tallied.
async fn piped(rig: &Rig, blueprint: &str, project: &str) -> Tally {
    use reqwest::Method;
    let id = project.to_lowercase();
    rig.send("/api/projects", json!({ "name": project })).await;
    rig.board(&id).await;
    let file = format!("@blueprints/pipelines/{}", brand::blueprint_file("gates"));
    let saved = json!({ "path": file, "content": crate::pipelines::GATES });
    let (status, answer) =
        rig.call(Method::PUT, &format!("/api/projects/{id}/file"), Some(&rig.token), Some(saved)).await;
    assert_eq!(status, reqwest::StatusCode::OK, "{answer}");
    let applied = json!({ "blueprint": blueprint, "project": id, "params": { "project": id }, "wait": true });
    let applied = rig.send("/api/apply", applied).await;
    assert_eq!(applied["finished"]["status"], "ok", "{blueprint}: {applied}");
    let rows = format!("/api/collections/{id}/triggers/records");
    for fields in [
        json!({ "pipeline": "pipelines/gates", "on": "hand", "key": "gates" }),
        json!({ "pipeline": "pipelines/gates", "on": "column", "column": "review", "key": "gates" }),
    ] {
        rig.send(&rows, json!({ "fields": fields })).await;
    }
    let mark = rig.mark();
    let asked = json!({ "project": id, "pipeline": "pipelines/gates", "with": { "note": "by hand" }, "asked": "one" });
    rig.send("/api/emit/pipeline.asked", asked).await;
    rig.event("gates.ran", |event| event.seq > mark && event.data["note"] == "by hand").await;
    let odd =
        json!({ "project": id, "pipeline": "pipelines/gates", "with": { "colour": "red" }, "asked": "two" });
    rig.send("/api/emit/pipeline.asked", odd).await;
    rig.event("pipeline.refused", |event| event.data["asked"] == "two" && event.data["project"] == json!(id))
        .await;
    let card = rig.send(&format!("/api/board/{id}/items"), json!({ "title": "Add a cart" })).await;
    let card = card["id"].as_str().unwrap().to_string();
    let mark = rig.mark();
    crate::lanes::move_card(rig, &card, "review", None).await;
    rig.event("gates.ran", |event| event.seq > mark && event.data["item"] == json!(card)).await;
    rig.event("pool.released", |event| {
        event.seq > mark && event.data["pool"] == json!(format!("{id}/pipelines"))
    })
    .await;
    let fields = ["topic", "pipeline", "key", "note", "says", "lacks", "as"];
    tally(rig, applied["instance"].as_str().unwrap(), &fields).await
}

#[tokio::test]
async fn the_pipelines_that_ship_as_javascript_run_and_refuse_as_their_blueprint_did() {
    let rig = Rig::new().await;
    let text = piped(&rig, "std/pipeline@4", "Texted").await;
    let behaved = piped(&rig, "std/pipeline", "Scripted").await;
    eprintln!("pipelines, text: {text:?}");
    eprintln!("pipelines, behaviour: {behaved:?}");
    assert_eq!(text.said, behaved.said);
    assert!(behaved.runs <= text.runs && behaved.steps <= text.steps && behaved.events <= text.events);
}
