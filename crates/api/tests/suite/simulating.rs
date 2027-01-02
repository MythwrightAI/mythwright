//! A simulation made as a guided process (`std/simulate`, card 1424): a
//! page of a project asked for a simulation of a section has it made by
//! `std/simulate` (its brief, its model checked headless against the
//! contract, its view), swept into a table of the project a row a run, and
//! published as one action: the page told it is made, and a page of its
//! findings made under it, a web page only where it was asked to be public,
//! which a person is asked whatever the mode. An explainer is still
//! `std/visualise`'s.

use serde_json::{Value, json};

use crate::Rig;
use crate::guided::{gate, press};

/// A queue served one at a time, its arrivals drawn from its seed and kept in its state.
const MODEL: &str = r#"var meta = {
  params: [{ name: "arrive", kind: "number", default: 0.4 }, { name: "serve", kind: "number", default: 0.5 }],
  measures: [{ name: "waiting", unit: "requests", min: 0 }, { name: "served", unit: "requests", min: 0 }],
};
function draw(state) { var next = (state.seed * 1103515245 + 12345) % 2147483648; return { seed: next, value: next / 2147483648 }; }
function init(params, seed) { return { step: 0, seed: seed, waiting: 0, served: 0, arrive: params.arrive, serve: params.serve }; }
function step(state) {
  var s = JSON.parse(JSON.stringify(state));
  var a = draw(s); s.seed = a.seed; if (a.value < s.arrive) s.waiting += 1;
  var b = draw(s); s.seed = b.seed; if (s.waiting > 0 && b.value < s.serve) { s.waiting -= 1; s.served += 1; }
  s.step += 1; return s;
}
function measures(state) { return { step: state.step, waiting: state.waiting, served: state.served }; }"#;

const BRIEF: &str = "# The night\n\n## What it simulates\n\nA queue at midnight.\n\n## Parameters\n\nHow often requests arrive.\n\n## Measures\n\nHow many wait, and how many were served.";

const VIEW: &str = "<!doctype html><title>The night</title><p>The queue.</p>";

/// A factory whose tutor writes the brief, the model and the view of `stem` (the view's file, less `.html`) each turn.
async fn simulating(label: &str, stem: &str) -> Rig {
    simulating_with(label, stem, MODEL).await
}

/// The same, with a model of its own.
async fn simulating_with(label: &str, stem: &str, written: &str) -> Rig {
    let (brief, model, view) =
        (format!("{stem}.brief.md"), format!("{stem}.model.js"), format!("{stem}.html"));
    let rig = Rig::with(label, |config, _| {
        let does = [
            "swallow", "write", &brief, BRIEF, "write", &model, written, "write", &view, VIEW, "say",
            "Written.",
        ];
        config.adapters.push(("tutor".into(), crate::standin::argv(&does)));
    })
    .await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Night", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": "night", "project": "night" })).await;
    let tutor = json!({ "name": "tutor", "adapter": "tutor", "project": "night", "role": "tutor", "template": "helper" });
    rig.send("/api/agents", tutor).await;
    rig
}

/// The rows of `table` of night.
async fn rows(rig: &Rig, table: &str) -> Vec<Value> {
    rig.read(&format!("/api/collections/night/{table}/records")).await["records"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

/// `std/simulate` applied to night with `more`, waited for where `wait`: what it came to.
async fn simulate(rig: &Rig, key: &str, more: Value, wait: bool) -> Value {
    let mut params = json!({ "project": "night", "title": "The night", "name": key, "file": format!("sim/{key}.html"), "steps": 40 });
    for (name, value) in more.as_object().unwrap() {
        params[name] = value.clone();
    }
    rig.send("/api/apply", json!({ "blueprint": "std/simulate", "project": "night", "key": key, "params": params, "wait": wait }))
        .await
}

#[tokio::test]
async fn a_page_asked_for_a_simulation_is_made_by_std_simulate_and_an_explainer_still_by_std_visualise() {
    let rig = simulating("api-simulated-page", "visuals/the-night-1").await;
    let body = "# The night\n\n## The queue\n\nRequests wait in a queue at midnight, and are served one at a time.\n";
    let page =
        rig.send("/api/pages", json!({ "title": "The night", "body": body, "project": "night" })).await;
    let page = page["id"].as_str().unwrap().to_string();
    let visuals = format!("/api/pages/{page}/visuals");
    rig.send(&visuals, json!({ "kind": "simulation", "heading": "The queue" })).await;
    let made = rig.event("topic.visual", |event| event.data["status"] == "made").await;
    assert_eq!(made.data["visual"], "v1", "{:?}", made.data);
    let started = rig
        .event("instance.started", |event| {
            event.data["blueprint"].as_str().is_some_and(|one| one.starts_with("std/simulate@"))
        })
        .await;
    assert_eq!(started.data["project"], "night");
    // The visual is marked made before std/simulate creates the findings page.
    let simulation = started.source.instance.as_deref().unwrap();
    let finished =
        rig.event("run.finished", |event| event.source.instance.as_deref() == Some(simulation)).await;
    assert_eq!(finished.data["status"], "ok", "{:?}", finished.data);
    // Its three steps worked and checked, its model swept from three seeds, and its findings a page under the page.
    assert_eq!(rows(&rig, "the-night-v1-steps").await.len(), 3);
    assert_eq!(rows(&rig, "the-night-v1-runs").await.len(), 3, "a row a seed");
    let under = rig.read(&format!("/api/pages/{page}")).await.to_string();
    assert!(under.contains("The night: findings"), "{under}");
    // An explainer of words is still std/visualise's.
    let mark = rig.mark();
    rig.send(&visuals, json!({ "passage": "Requests wait in a queue at midnight" })).await;
    rig.event("instance.started", |event| {
        event.seq > mark
            && event.data["blueprint"].as_str().is_some_and(|one| one.starts_with("std/visualise@"))
    })
    .await;
}

#[tokio::test]
async fn a_sweep_writes_one_row_for_each_seed_of_each_set_of_parameters() {
    let rig = simulating("api-simulated-sweep", "sim/queue").await;
    let more = json!({ "seeds": [1, 2], "sweep": { "arrive": [0.2, 0.6] } });
    let came = simulate(&rig, "queue", more, true).await;
    assert_eq!(came["finished"]["status"], "ok", "{came}");
    assert_eq!(came["finished"]["outputs"]["runs"], 4, "{came}");
    let rows = rows(&rig, "queue-runs").await;
    let mut seen: Vec<(String, i64)> = rows
        .iter()
        .map(|row| {
            (row["data"]["params"].as_str().unwrap().to_string(), row["data"]["seed"].as_i64().unwrap())
        })
        .collect();
    seen.sort();
    assert_eq!(seen.len(), 4);
    assert!(seen[0].0.contains("\"arrive\":0.2") && seen[3].0.contains("\"arrive\":0.6"), "{seen:?}");
    assert!(
        rows.iter().all(|row| row["data"]["waiting"].is_number() && row["data"]["served"].is_number()),
        "{rows:?}"
    );
    // The findings, a page of the project, is no web page: it was not asked to be public.
    let findings = came["finished"]["outputs"]["findings"].as_str().unwrap();
    let page = rig.read(&format!("/api/pages/{findings}")).await;
    assert_ne!(page["page"]["data"]["page_web"], true, "{page}");
    assert!(page.to_string().contains("| arrive |"), "{page}");
    // What it called ended with each call (card 1488): no guided process of it, nor any step, is listed as active.
    let listed = rig.read("/api/processes?project=night&live=true").await;
    let left: Vec<String> = listed["instances"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["blueprint"].as_str())
        .filter(|blueprint| blueprint.starts_with("std/guided"))
        .map(str::to_string)
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[tokio::test]
async fn publishing_asks_a_person_whatever_the_mode_and_makes_the_findings_a_web_page_only_where_asked() {
    let rig = simulating("api-simulated-public", "sim/public").await;
    let more = json!({ "public": true, "seeds": [1], "channel": "night" });
    let came = simulate(&rig, "public", more, false).await;
    let run = came["run"].as_str().unwrap().to_string();
    // Under autopilot no step's gate was asked; publishing is.
    let asked = gate(&rig, 1).await;
    assert!(asked.2.contains("ready to publish as a web page"), "{}", asked.2);
    press(&rig, &asked, "Publish", None).await;
    let ended = crate::guided::ended(&rig, &run).await;
    assert_eq!(
        (ended["status"].clone(), ended["outputs"]["published"].clone()),
        (json!("ok"), json!(true)),
        "{ended}"
    );
    let findings = ended["outputs"]["findings"].as_str().unwrap();
    let page = rig.read(&format!("/api/pages/{findings}")).await;
    assert_eq!(page["page"]["data"]["page_web"], true, "{page}");
}

#[tokio::test]
async fn a_sweep_that_cannot_run_is_said_in_its_channel_and_on_its_page_and_ends_it() {
    // More runs than it may make. A model that spends more than a call may is no sweep's to fail alone any more: its
    // check at its step is held to the same fuel (card 1489).
    let rig = simulating("api-simulated-most", "sim/many").await;
    let more = json!({ "seeds": [1, 2], "channel": "night", "most": 1 });
    let came = simulate(&rig, "many", more, true).await;
    assert_eq!(
        came["finished"]["outputs"]["why"].as_str().map(|why| why.contains("more than the 1 it may be")),
        Some(true),
        "{came}"
    );
    let said = rig.read("/api/channels/night/messages").await.to_string();
    assert!(said.contains("its sweep did not run, and it ends here"), "{said}");
}

#[tokio::test]
async fn a_models_check_at_its_step_spends_the_fuel_its_simulation_was_given() {
    // Its start spends more than a call is given where nothing says more, and less than this simulation gives one.
    let heavy = MODEL.replace(
        "function init(params, seed) { return {",
        "function init(params, seed) { var s = { step: 0 }; for (var i = 0; i < 400000; i++) s.step += 0; return {",
    );
    let rig = simulating_with("api-simulated-checkfuel", "sim/start", &heavy).await;
    let more = json!({ "seeds": [1], "channel": "night", "fuel": 4_000_000_000_u64 });
    let came = simulate(&rig, "start", more, false).await;
    let run = came["run"].as_str().unwrap().to_string();
    // Ended, or asked of a person once its model's check ran out of fuel in every round (card 1489).
    let asked = run.clone();
    let over = rig
        .event("**", move |event| {
            (event.topic == "run.finished" && event.source.run.as_deref() == Some(asked.as_str()))
                || (event.topic == "channel.message"
                    && event.data["body"]
                        .as_str()
                        .is_some_and(|body| body.contains("did not pass its checks")))
        })
        .await;
    assert_eq!(over.topic, "run.finished", "{:?}", over.data);
    let ended = crate::guided::ended(&rig, &run).await;
    assert_eq!(
        (ended["status"].clone(), ended["outputs"]["runs"].clone()),
        (json!("ok"), json!(1)),
        "{ended}"
    );
}
