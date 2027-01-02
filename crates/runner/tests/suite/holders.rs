//! What a process starts, calls, attaches, stops and hears as whoever it
//! was recorded as applied by. An earlier version recorded some without
//! their own project: each goes by what its applier opens now, so that it
//! goes on where they open the project, and is told that there is no such
//! project or instance where they no longer do.

use std::sync::{Arc, Mutex};

use behaviour::{Hears, Shipped, Use, View};
use kernel::Opens;
use runner::{InstanceStatus, RunInfo, RunStatus};
use serde_json::{Value, json};

use crate::Rig;
use crate::behaved::{add, meta, source, staged};
use crate::spared::{begun, kid, planted, say};

/// Stays, and does the one thing it is told to of what is under it.
fn holding(view: &View) -> Value {
    let data = &view.heard["data"];
    let (does, with) = match view.by.as_str() {
        "calls" => ("call", json!({ "blueprint": "test/instant", "as": "called" })),
        "starts" => {
            ("start", json!({ "blueprint": "test/spared", "as": "kid", "with": { "count": data["count"] } }))
        }
        "stops" => ("stop", json!({ "instance": data["instance"] })),
        _ => return json!({ "end": "done" }),
    };
    let asked = json!({ "key": "asked", "do": does, "with": with, "must": true });
    staged(view, &[vec![asked]], json!({ "end": "done" }))
}

pub(crate) fn behaviours(shipped: &mut Shipped) {
    let mut held = meta("test/holding", &[], &["done"]);
    held.hears = ["calls", "starts", "stops"]
        .map(|name| Hears {
            name: Some(name.into()),
            on: format!("memory.holding.{name}"),
            outside: true,
            ..Hears::default()
        })
        .to_vec();
    add(shipped, held, holding);
    let mut attaching = meta("test/attaching", &[], &["done"]);
    attaching.hears = vec![Hears { on: "attaching.said".into(), outside: true, ..Hears::default() }];
    attaching.uses =
        vec![Use { key: "beside".into(), behaviour: "test/spared".into(), with: Default::default() }];
    add(shipped, attaching, |view| staged(view, &[], json!({ "end": "done" })));
}

/// The run of what `id` does as it is told `what`, once it is over. Where the event says no project it is of a family
/// that is the factory's own (`journal::FACTORYS`), and so heard whatever its applier opens.
async fn told(rig: &Rig, id: &str, what: &str, data: Value) -> RunInfo {
    let mark = rig.mark();
    say(rig, &format!("memory.holding.{what}"), data).await;
    let flow = format!("on.{what}");
    let over = rig
        .event("run.finished", |event| {
            event.seq > mark && event.source.instance.as_deref() == Some(id) && event.data["flow"] == flow
        })
        .await;
    rig.engine.run(over.source.run.as_deref().unwrap()).await.unwrap()
}

/// One that holds a kid, both recorded without their project and started
/// again: its id, the kid's, and what its applier opens now.
async fn holds_a_kid() -> (Rig, String, String, Arc<Mutex<Opens>>) {
    let (mut rig, id, current) = begun("test/holding").await;
    let run = told(&rig, &id, "starts", json!({ "count": 1 })).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    let held = kid(&rig, &id, 1).await.id;
    planted(&mut rig, &id).await;
    assert!(!rig.instance(&held).await.principal.opens("a"));
    (rig, id, held, current)
}

#[tokio::test]
async fn a_recorded_holder_calls_and_starts_what_is_under_it() {
    let (mut rig, id, _) = begun("test/holding").await;
    planted(&mut rig, &id).await;
    for what in ["calls", "starts"] {
        let run = told(&rig, &id, what, json!({ "count": 1 })).await;
        assert_eq!(run.status, RunStatus::Ok, "{what}: {:?}", run.error);
    }
    // What it started keeps what its applier opens, and no more.
    let started = kid(&rig, &id, 1).await;
    assert_eq!(started.project.as_deref(), Some("a"));
    assert_eq!(started.principal.opens, Opens::project("a"));
}

#[tokio::test]
async fn a_recorded_holder_starting_again_what_is_there_does_not_run_its_steps_again() {
    let (rig, id, held, _) = holds_a_kid().await;
    let before = rig.engine.runs(&held, 10).await.unwrap().len();
    let run = told(&rig, &id, "starts", json!({ "count": 1 })).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    assert_eq!(crate::step(&run, "asked").output["instance"], held.as_str());
    assert_eq!(rig.engine.runs(&held, 10).await.unwrap().len(), before);
}

#[tokio::test]
async fn a_recorded_holder_stops_what_is_under_it_by_its_name_and_by_its_id() {
    for by_name in [true, false] {
        let (rig, id, held, _) = holds_a_kid().await;
        let called = if by_name { "kid" } else { held.as_str() };
        let run = told(&rig, &id, "stops", json!({ "instance": called })).await;
        assert_eq!(run.status, RunStatus::Ok, "{called}: {:?}", run.error);
        assert_eq!(rig.instance(&held).await.status, InstanceStatus::Stopped, "{called}");
    }
}

#[tokio::test]
async fn a_recorded_holder_taken_off_the_project_calls_starts_and_stops_nothing_there() {
    let (rig, id, held, current) = holds_a_kid().await;
    *current.lock().unwrap() = Opens::nothing();
    let project = "there is no project `a`".to_string();
    let instance = format!("there is no instance `{held}`");
    for (what, data, says) in [
        ("calls", json!({}), &project),
        ("starts", json!({ "count": 2 }), &project),
        ("stops", json!({ "instance": "kid" }), &instance),
        ("stops", json!({ "instance": held }), &instance),
    ] {
        let run = told(&rig, &id, what, data.clone()).await;
        let why = run.error.unwrap_or_default();
        assert!(run.status == RunStatus::Failed && why.contains(says), "{what} {data}: {why}");
    }
    let now = rig.instance(&held).await;
    assert_eq!((now.status, &now.params["count"]), (InstanceStatus::Active, &json!(1)));
}

#[tokio::test]
async fn a_recorded_holder_hears_what_is_said_of_its_project() {
    let (mut rig, id, _) = begun("test/holding").await;
    planted(&mut rig, &id).await;
    let run = told(&rig, &id, "calls", json!({ "project": "a" })).await;
    assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
}

#[tokio::test]
async fn a_recorded_holder_taken_off_the_project_begins_nothing_for_what_is_said_of_it_and_that_is_said() {
    // Recorded with its project or without it: what was recorded is not asked.
    for without in [true, false] {
        let (mut rig, id, current) = begun("test/holding").await;
        if without {
            planted(&mut rig, &id).await;
        }
        assert_eq!(rig.instance(&id).await.principal.opens("a"), !without);
        *current.lock().unwrap() = Opens::nothing();
        let before = rig.engine.runs(&id, 10).await.unwrap().len();
        say(&rig, "memory.holding.calls", json!({ "project": "a" })).await;
        let quiet = rig.event("instance.unopened", |event| event.data["instance"] == id.as_str()).await;
        assert_eq!((&quiet.data["project"], &quiet.data["applier"]), (&json!("a"), &json!("user:ada")));
        // Given it again, the next is heard, and what was said meanwhile is not.
        *current.lock().unwrap() = Opens::project("a");
        let run = told(&rig, &id, "starts", json!({ "project": "a", "count": 1 })).await;
        assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
        assert_eq!(rig.engine.runs(&id, 10).await.unwrap().len(), before + 1);
    }
}

/// Said again each time it goes quiet: once its applier opens the project
/// again, that it was quiet is forgotten, by what it hears or by a step.
#[tokio::test]
async fn a_process_that_goes_quiet_a_second_time_says_so_a_second_time() {
    let (rig, id, current) = begun("test/holding").await;
    // Both calls of a time are over before anything else is done, and not the first word of them only: the handler that
    // takes them takes one thing at a time, and what it is told last says no project, so that it is heard.
    let quiet = async |mark: u64| {
        for _ in 0..2 {
            say(&rig, "memory.holding.calls", json!({ "project": "a" })).await;
        }
        rig.event("instance.unopened", |event| event.seq > mark && event.data["instance"] == id.as_str())
            .await;
        told(&rig, &id, "calls", json!({})).await;
    };
    // What it is told of names its project, and then nothing of it.
    for data in [json!({ "project": "a", "count": 1 }), json!({ "count": 2 })] {
        *current.lock().unwrap() = Opens::nothing();
        quiet(rig.mark()).await;
        *current.lock().unwrap() = Opens::project("a");
        let run = told(&rig, &id, "starts", data).await;
        assert_eq!(run.status, RunStatus::Ok, "{:?}", run.error);
    }
    *current.lock().unwrap() = Opens::nothing();
    quiet(rig.mark()).await;
    let said = rig.events("instance.unopened").await;
    let its = said.iter().filter(|event| event.data["instance"] == id.as_str()).count();
    assert_eq!(its, 3, "once each time");
}

/// One that attaches another, stopped as it was written down and before
/// what it attaches was, recorded without its project and started again
/// where its applier opens `now`.
async fn attaching(now: Opens) -> (Rig, String) {
    let mut rig = Rig::on_a_file().await;
    let opened = |opens: Opens| journal::Opened {
        actor: Arc::new(move |_| opens.clone()),
        process: Arc::new(|_| None),
    };
    rig.journal.opened_with(opened(Opens::project("a")));
    rig.journal.shut_after(|event| event.topic == "instance.started");
    let mut request = rig.request(&source("test/attaching"), json!({}));
    request.project = Some("a".into());
    request.principal.opens = Opens::project("a");
    let engine = rig.engine.clone();
    let asked = tokio::spawn(async move { engine.apply(request).await.map(|_| ()) });
    rig.soon("the journal to shut", rig.journal.shut()).await;
    asked.abort();
    let mut by = crate::user();
    by.opens = Opens::nothing();
    let by = serde_json::to_string(&by).unwrap();
    let (say, planted) = std::sync::mpsc::channel();
    let stepped = rig
        .stopped_there_told(|journal| {
            journal.opened_with(opened(now));
            // Asked before the conductor is there, and so done before it reads.
            drop(journal.db().call(move |db| {
                let sql = "UPDATE instances SET principal = ?1 WHERE status = 'starting' RETURNING id";
                let id: String = db.query_row(sql, [&by], |row| row.get(0))?;
                say.send(id).ok();
                Ok(())
            }));
        })
        .await;
    drop(stepped);
    (rig, planted.recv().unwrap())
}

#[tokio::test]
async fn a_recorded_holder_brings_up_what_its_text_attaches() {
    let (rig, id) = attaching(Opens::project("a")).await;
    rig.event("instance.active", |event| event.source.instance.as_deref() == Some(id.as_str())).await;
    let beside = kid(&rig, &id, -1).await;
    assert_eq!((beside.key.as_str(), beside.principal.opens), ("beside", Opens::project("a")));
}

#[tokio::test]
async fn a_recorded_holder_taken_off_the_project_attaches_nothing_there_and_says_why() {
    let (rig, id) = attaching(Opens::nothing()).await;
    rig.event("instance.failed", |event| event.source.instance.as_deref() == Some(id.as_str())).await;
    let why = rig.instance(&id).await.error.unwrap_or_default();
    assert!(why.contains("there is no project `a`"), "{why}");
}
