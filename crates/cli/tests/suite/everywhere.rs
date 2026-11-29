//! A case that stops the daemon as a step of a package's behaviour begins
//! (`stopped_at`), played again stopped as each step of that run begins,
//! where `EVERYWHERE=1` asks for it: wherever the daemon is stopped in
//! the run, it comes to what the case says it comes to. A case that stops
//! as a ticket is about to be made for a card is the model: stopped
//! anywhere, the card has one ticket and its link says which. Unix's
//! alone, as the cases it plays (`packages`) are.
#![cfg(unix)]

use std::path::Path;

use serde_json::Value;

use crate::packages::{Stage, play_case};

/// The steps that began, in order, of the run of the package's that has a
/// step `at` and began first: the run the case stops in.
pub async fn places(stage: &Stage, at: &str) -> Vec<String> {
    let instances = stage.read("/api/instances", &[("limit", "0")]).await;
    let package = format!("{}/", stage.package);
    let mut found: Option<(i64, Vec<String>)> = None;
    for instance in instances["instances"].as_array().into_iter().flatten() {
        if !instance["blueprint"].as_str().is_some_and(|named| named.starts_with(&package)) {
            continue;
        }
        let id = instance["id"].as_str().unwrap_or_default();
        let runs = stage.read("/api/runs", &[("instance", id), ("limit", "500")]).await;
        for run in runs["runs"].as_array().into_iter().flatten() {
            let shown =
                stage.read(&format!("/api/runs/{}", run["id"].as_str().unwrap_or_default()), &[]).await;
            let steps: Vec<String> = shown["steps"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|step| step["status"] != "skipped")
                .filter_map(|step| step["step"].as_str().map(str::to_string))
                .collect();
            let began = shown["started"].as_i64().unwrap_or_default();
            if steps.iter().any(|step| within(at, step))
                && found.as_ref().is_none_or(|(last, _)| began < *last)
            {
                found = Some((began, steps));
            }
        }
    }
    let mut places: Vec<String> = Vec::new();
    for step in found.map(|(_, steps)| steps).unwrap_or_default() {
        if !places.contains(&step) {
            places.push(step);
        }
    }
    places
}

/// Whether `at` is the step `step`, or a step inside it: what is done for
/// each item of a list (`hear.kept`) is written over as its items end, and
/// is found by the step it is in.
fn within(at: &str, step: &str) -> bool {
    at == step || at.strip_prefix(step).is_some_and(|rest| rest.starts_with('.'))
}

/// Where `EVERYWHERE=1` asks for it, plays the case once with nothing
/// stopped, to learn the steps of the run it stops in, and then again
/// stopped as each of those begins, but the one it is written to stop at.
/// Each comes to what the case says.
pub async fn played(package: &Path, example: &Path) {
    if std::env::var("EVERYWHERE").is_err() {
        return;
    }
    let case: Value = serde_json::from_str(&std::fs::read_to_string(example).unwrap()).unwrap();
    let steps = case["steps"].as_array().cloned().unwrap_or_default();
    let Some(at) = steps.iter().position(|step| step["stopped_at"].is_string()) else { return };
    let stop = &steps[at];
    let written = stop["stopped_at"].as_str().unwrap_or_default().to_string();
    let name = example.file_name().unwrap().to_string_lossy().into_owned();
    // The same, with what brings the step about done and nothing stopped.
    let mut unstopped = case.clone();
    // A command or a call, with where its run could be stopped asked for.
    let mut by = stop["by"].clone();
    if !(by["run"].is_array() || by["call"].is_string()) {
        return;
    }
    by["sets_off"] = stop["sets_off"].clone();
    by["places_of"] = Value::String(written.clone());
    unstopped["steps"] = Value::Array(steps[..=at].to_vec());
    unstopped["steps"][at] = by;
    let places = play_case(package, unstopped, format!("{name}, not stopped")).await.places;
    let had = places.iter().any(|place| within(&written, place));
    assert!(had, "{name}: played with nothing stopped, no run had a step `{written}`");
    for place in places.iter().filter(|place| **place != written) {
        let mut stopped = case.clone();
        stopped["steps"][at]["stopped_at"] = Value::String(place.clone());
        play_case(package, stopped, format!("{name}, stopped at `{place}`")).await;
        println!("played everywhere: {name}: stopped at `{place}`, as the case says");
    }
    println!("played everywhere: {name}: {} places of {}", places.len(), places.join(", "));
}
