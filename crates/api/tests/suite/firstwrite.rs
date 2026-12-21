//! Measuring, not holding a figure: how long after a restart a project
//! takes its first write, against how long the whole factory takes to be
//! taken up.
//!
//! A daemon started again answers reads at once and holds every write
//! until all of it is taken up (`served::resuming`): every project's
//! conductor, then what the start does for the whole factory. So a write
//! to the first project waits for the last one's instances too. This play
//! makes a factory of several projects, each with instances waiting in
//! hand, holds a write to the first project at the door, and says how long
//! after the start was let go the write was answered, and how long the
//! whole start took. It asserts only that the write is done once, never
//! lost: the figures are printed (`--nocapture`), to be read before and
//! after a change to when a project takes writes.

use std::sync::Arc;
use std::time::Instant;

use api::Node;
use reqwest::StatusCode;
use serde_json::json;

use crate::{Rig, in_time, soon};

/// Projects in the factory, and instances waiting in each.
const PROJECTS: usize = 8;
const WAITING: usize = 12;

/// An instance that keeps what it does and waits to be told to go on.
const WAITS: &str = "blueprint: waits\nsteps:\n  held:\n    do: wait\n    with: { event: shard.go }\n";

/// A table of the first project, written to after the restart.
const BEATS: &str = "blueprint: beats
permissions: [projects, records]
steps:
  beats:
    do: collection.ensure
    with:
      name: beats
      fields: { title: { type: text, required: true } }
";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_project_s_first_write_after_a_restart_is_measured_against_the_whole_start() {
    let mut rig = Rig::new().await;
    let mut instances = Vec::new();
    for n in 0..PROJECTS {
        let project = format!("p{n:02}");
        rig.send("/api/projects", json!({ "name": project, "set_up": false })).await;
        for _ in 0..WAITING {
            let applied = rig.send("/api/apply", json!({ "source": WAITS, "project": project })).await;
            instances.push(applied["instance"].as_str().unwrap().to_string());
        }
    }
    let made = rig.send("/api/apply", json!({ "source": BEATS, "project": "p00", "wait": true })).await;
    assert_eq!(made["finished"]["status"], "ok", "{made}");
    let last = instances.last().unwrap().clone();
    rig.event("step.waiting", |event| event.source.instance.as_deref() == Some(last.as_str())).await;
    rig.stop().await;

    // Started again, held as it is about to take up; a write to the first
    // project sent meanwhile is held at the door.
    let held = Arc::new(api::resuming::Held::default());
    let mut config = rig.config.clone();
    config.held = Some(held.clone());
    let starting = tokio::spawn(Node::start(config));
    let at = format!("http://{}", soon("the start to reach its taking up", held.reached()).await);
    let (token, told) = (rig.token.clone(), at.clone());
    let write = tokio::spawn(async move {
        let client = crate::client();
        let sent = client
            .post(format!("{told}/api/collections/p00/beats/records"))
            .bearer_auth(token)
            .json(&json!({ "fields": { "title": "the first beat after the restart" } }));
        let status = sent.send().await.unwrap().status();
        (status, Instant::now())
    });
    soon("the write to be held", held.holds_one()).await;
    let went = Instant::now();
    held.go();
    let node = in_time("the node to take up what it was doing", starting).await.unwrap().unwrap();
    let up = went.elapsed();
    let (status, answered) = in_time("the held write to be answered", write).await.unwrap();
    assert_eq!(status, StatusCode::OK);
    rig.url = node.url();
    rig.node = Some(node);

    let started = rig.event("system.started", |_| true).await;
    let written = rig.event("record.created", |event| event.data["collection"] == "beats").await;
    let rows = rig.read("/api/collections/p00/beats/records").await;
    let rows = rows["records"].as_array().map_or(0, Vec::len);
    assert_eq!(rows, 1, "the write is done once, never lost");
    eprintln!(
        "measured: {PROJECTS} projects, {} instances waiting; the first project's write answered {} ms after the \
         start was let go, the whole start over in {} ms (taken up in {} ms by its own count); the write came {} \
         the factory said it was up",
        instances.len(),
        answered.duration_since(went).as_millis(),
        up.as_millis(),
        started.data["phases"]["taken_up_ms"],
        if written.seq > started.seq { "after" } else { "before" },
    );
}
