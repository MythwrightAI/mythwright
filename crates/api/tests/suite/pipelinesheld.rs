//! What starts a project's pipelines (`std/pipeline`) is asked of whoever applies it as it is applied, and a key that
//! holds just what its meta says runs every kind of row (cards 1570, 1573): that a time of day came is the factory's
//! own saying (`triggers.due`), each topic it and its children say is asked by its name, and a row of the clock that
//! comes due and runs nothing is told in the inbox of whoever applied it.

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::pipelines::{GATES, row};

/// A rig on a clock of the test's, with a shop, its board and its own pipeline, and nothing applied.
async fn timed() -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let moved = clock.clone();
    let rig =
        Rig::owned(Rig::with("api-pipelines", move |config, _| config.clock = Some(Arc::new(moved))).await)
            .await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.board("shop").await;
    let saved =
        json!({ "path": format!("@blueprints/pipelines/{}", brand::text_file("gates")), "content": GATES });
    let (status, answer) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(saved)).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    (rig, clock)
}

/// What `std/pipeline`'s meta says whoever applies it holds: what it decides and holds for what it calls, and what it
/// requires of them; nothing else.
fn its_meta_says(rig: &Rig) -> Vec<String> {
    let scripts = modules::Scripts::new(behaviours::SCRIPTS, Arc::new(modules::Loader::new()));
    let meta = scripts.compiled("std/pipeline").unwrap_or_else(|why| panic!("{why}")).meta().clone();
    let mut held = rig.node().app.engine.needs_of(&meta).unwrap_or_else(|why| panic!("{why}"));
    held.extend(meta.requires.iter().cloned());
    held.sort();
    held.dedup();
    held
}

fn asked() -> Value {
    json!({ "blueprint": "std/pipeline", "project": "shop", "params": { "project": "shop" }, "wait": true })
}

/// Whoever starts a project's pipelines is told at once what they cannot do, and not first when a row comes due
/// (card 1570): each topic it and its children say, by its name, and putting a line in their own inbox.
#[tokio::test]
async fn starting_the_pipelines_without_what_they_say_is_refused_at_once_naming_each_topic_and_the_inbox() {
    let (rig, _clock) = timed().await;
    let mut held: Vec<&str> = kernel::principal::AGENT_SCOPES.to_vec();
    held.push("blueprints:run");
    let applies = crate::held::key(&rig, &held).await;
    let (status, refused) = rig.call(Method::POST, "/api/apply", Some(&applies), Some(asked())).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let said = crate::held::said(&refused);
    assert!(
        said.contains("is not allowed to apply `std/pipeline`: it requires `emit:pipeline.fired`"),
        "{said}"
    );
    for scope in ["`emit:pool.granted`", "`emit:later.over`", "`inbox:write`"] {
        assert!(said.contains(scope), "{scope}: {said}");
    }
    // That a time of day came is the factory's own, and asked of nobody.
    assert!(!said.contains("pipeline.due"), "{said}");
    assert!(said.contains(&format!("`{} key <name> --scope emit:pipeline.fired", brand::CLI)), "{said}");
    let listed = rig.read("/api/processes").await;
    let all = listed["instances"].as_array().or(listed.as_array()).cloned().unwrap_or_default();
    assert!(!all.iter().any(|one| one["blueprint"] == "std/pipeline"), "{listed}");
}

/// A key holding just what `std/pipeline`'s meta says, and no `emit` but the topics it names, starts it, and its rows
/// of every kind run their pipeline (which says its own as them, and so is given that too): by hand, as a card comes
/// to a column, so long after the last run, and at a time of day, which the factory itself says came (card 1573).
#[tokio::test]
async fn a_key_holding_just_what_the_pipelines_meta_says_runs_a_row_of_every_kind() {
    let (rig, clock) = timed().await;
    let mut held = its_meta_says(&rig);
    assert!(!held.iter().any(|scope| scope == "emit" || scope == "*"), "{held:?}");
    // And what the project's own pipeline says as it runs, which is held to what whoever applied the triggers may do.
    held.push("emit:gates.ran".to_string());
    let scopes: Vec<&str> = held.iter().map(String::as_str).collect();
    let applies = crate::held::key(&rig, &scopes).await;
    let (status, applied) = rig.call(Method::POST, "/api/apply", Some(&applies), Some(asked())).await;
    assert_eq!(status, StatusCode::OK, "{applied}");

    // By hand, asked by the owner.
    row(&rig, json!({ "pipeline": "pipelines-gates", "on": "hand" })).await;
    let mark = rig.mark();
    let by_hand = json!({ "project": "shop", "pipeline": "pipelines-gates", "with": { "note": "by hand" } });
    rig.send("/api/emit/pipeline.asked", by_hand).await;
    assert_eq!(ran(&rig, mark).await["note"], "by hand");

    // As a card comes to a column.
    row(
        &rig,
        json!({ "pipeline": "pipelines-gates", "on": "column", "column": "review", "key": "reviewed" }),
    )
    .await;
    let mark = rig.mark();
    let card = crate::fleets::add(&rig, "Add a cart", &[]).await;
    crate::lanes::move_card(&rig, &card, "review", None).await;
    assert_eq!(ran(&rig, mark).await["item"], card.as_str());

    // So long after it last ran.
    let mark = rig.mark();
    row(&rig, json!({ "pipeline": "pipelines-gates", "on": "every", "every": "1h", "key": "hourly" })).await;
    let so_long = |event: &kernel::Event| event.data["event"].is_null() && event.data["ended"].is_null();
    rig.event("step.waiting", |event| event.seq > mark && so_long(event)).await;
    let mark = rig.mark();
    clock.advance(Duration::from_secs(3600));
    ran(&rig, mark).await;

    // At a time of day: the clock began at midnight UTC and is an hour on.
    let mark = rig.mark();
    row(&rig, json!({ "pipeline": "pipelines-gates", "on": "at", "at": "03:30 UTC", "key": "nightly" }))
        .await;
    rig.event("instance.started", |event| {
        event.seq > mark
            && event.data["blueprint"].as_str().is_some_and(|named| named.starts_with("std/pipeline-at@"))
    })
    .await;
    clock.advance(Duration::from_secs(2 * 3600 + 1800));
    let due = rig.event("pipeline.due", |event| event.seq > mark).await;
    assert_eq!(due.source.actor.as_deref(), Some("system"), "said by the factory: {due:?}");
    ran(&rig, mark).await;
    assert_eq!(rig.count_of("run.failed").await, 0);
}

/// A row of a time of day whose pipeline is not there to be run comes due and runs nothing: whoever applied the
/// pipelines is told so in their inbox, about the row, and not only by a line among refusals (card 1573).
#[tokio::test]
async fn a_row_of_a_time_of_day_that_comes_due_and_runs_nothing_is_told_in_the_inbox_of_whoever_applied_the_pipelines()
 {
    let (rig, clock) = timed().await;
    rig.send("/api/apply", asked()).await;
    let mark = rig.mark();
    let fields = json!({ "pipeline": "pipelines-gone", "on": "at", "at": "02:00 UTC", "key": "nightly" });
    let nightly = row(&rig, fields).await;
    rig.event("instance.started", |event| {
        event.seq > mark
            && event.data["blueprint"].as_str().is_some_and(|named| named.starts_with("std/pipeline-at@"))
    })
    .await;
    clock.advance(Duration::from_secs(2 * 3600));
    let refused =
        rig.event("pipeline.refused", |event| event.seq > mark && event.data["row"] == nightly.as_str());
    assert!(refused.await.data["says"].as_str().unwrap().contains("pipelines-gone"));
    let told = |event: &kernel::Event| event.seq > mark && event.data["about"] == nightly.as_str();
    rig.event("inbox.told", told).await;
    let inbox = rig.read("/api/inbox").await;
    let line =
        inbox["lines"].as_array().unwrap().iter().find(|line| line["about"] == json!(nightly)).cloned();
    let line = line.unwrap_or_else(|| panic!("whoever applied the pipelines was not told: {inbox}"));
    let says = line["says"].as_str().unwrap_or_default();
    assert!(says.contains("came due and ran nothing") && says.contains("`pipelines-gone`"), "{line}");
    assert_eq!(line["why"], "missed", "{line}");
}

/// What the pipeline was handed the next time it says it ran after `mark`.
async fn ran(rig: &Rig, mark: u64) -> Value {
    rig.event("gates.ran", |event| event.seq > mark).await.data.clone()
}
