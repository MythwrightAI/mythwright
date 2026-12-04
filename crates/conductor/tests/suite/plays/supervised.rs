//! Who looks after an instance, stopped anywhere and started again: one
//! written as it is made, by what the runner is installed to ask
//! ([`Watching`]), stopped at every place of its making; one taken up by
//! another instance's step (`Engine::supervise`), stopped at every place,
//! after the row and before what is in hand of it; and what looks after an
//! instance said as it is over, from what is in hand and, at a start that
//! finds its text cannot be read, from its row.

use std::sync::Arc;

use behaviour::{Hears, Shipped, ValueType, View};
use conductor::{ActionError, Engine, InstanceFilter, Registry, Supervisors};
use serde_json::{Value, json};

use super::status;
use crate::anywhere::{Does, Scenario, anywhere, then};
use crate::behaved::{add, meta, staged};
use crate::{Rig, Shared, action};

/// What looks after what is applied at the top, in every play: `watcher`
/// for what is called `test/looked-after…`, an instance that is not there, and
/// nobody for anything else.
pub(crate) struct Watching;

/// What it answers.
const WATCHER: &str = "watcher";

impl Supervisors for Watching {
    fn of(&self, _project: Option<&str>, behaviour: &str) -> Option<String> {
        behaviour.starts_with("test/looked-after").then(|| WATCHER.to_string())
    }
}

/// Installs it on `engine`, as the node installs what answers it.
pub(crate) fn install(engine: &Engine) {
    engine.set_supervisors(Arc::new(Watching));
}

/// Has the instance asking look after the live one at the top called
/// `key`, saying `kept.adopted` in the same write.
pub fn stand_ins(registry: &mut Registry, shared: &Arc<Shared>) {
    action(
        registry,
        behaviour::ActionSpec::new(
            "test.supervise",
            "Look after the live instance at the top called this, where nothing live does.",
        )
        .required("key", ValueType::String, "what it is called")
        .idempotent(),
        shared,
        |cx, args, _| async move {
            let key = args["key"].as_str().unwrap_or_default().to_string();
            let filter =
                InstanceFilter { live_only: true, roots_only: true, limit: 1_000, ..Default::default() };
            let all = cx.engine().instances(filter).await.map_err(|err| ActionError::new(err.message))?;
            let Some(found) = all.into_iter().find(|one| one.key == key) else {
                return Err(ActionError::new(format!("nothing live is called `{key}`")));
            };
            let says = vec![runs::to_say("kept.adopted", cx.source(), json!({ "key": key }))];
            cx.engine()
                .supervise(&found.id, cx.instance(), says)
                .await
                .map_err(|err| ActionError::new(err.message))?;
            // The same however often it is asked: what it wrote is read from the row.
            Ok(json!({ "looked_after": key }))
        },
    );
}

fn one(key: &str, does: &str, with: Value) -> Value {
    json!({ "key": key, "do": does, "with": with })
}

/// Marks once and ends.
fn marks(view: &View) -> Value {
    staged(view, &[vec![one("mark", "test.mark", json!({ "key": "watched" }))]], json!({ "end": "done" }))
}

/// Fails its run, and so itself.
fn fails(view: &View) -> Value {
    staged(view, &[vec![one("break", "fail", json!({ "message": "it broke" }))]], json!({ "end": "done" }))
}

/// Marks once and stays, hearing a poke.
fn stays(view: &View) -> Value {
    match view.heard.is_null() {
        true => staged(
            view,
            &[vec![one("mark", "test.mark", json!({ "key": "kept" }))]],
            json!({ "end": "done" }),
        ),
        false => json!({ "end": "done" }),
    }
}

/// Looks after what is called `kept`, then marks, and ends.
fn keeps(view: &View) -> Value {
    let stages = [
        vec![one("adopt", "test.supervise", json!({ "key": "test/taken-over" }))],
        vec![one("after", "test.mark", json!({ "key": "after-adopting" }))],
    ];
    staged(view, &stages, json!({ "end": "done" }))
}

/// Uses an action that is lent, and stays.
fn lent(view: &View) -> Value {
    match view.heard.is_null() {
        true => staged(view, &[vec![one("echo", "lent.echo", json!({}))]], json!({ "end": "done" })),
        false => json!({ "end": "done" }),
    }
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let heard = |name: &str, on: &str| Hears { name: Some(name.into()), on: on.into(), ..Hears::default() };
    add(shipped, meta("test/looked-after", &["test.mark"], &["done"]), marks);
    add(shipped, meta("test/looked-after-fails", &[], &["done"]), fails);
    let mut keeping = meta("test/taken-over", &["test.mark"], &["done"]);
    keeping.hears = vec![heard("poke", "kept.poke")];
    add(shipped, keeping, stays);
    add(shipped, meta("test/takes-over", &["test.supervise", "test.mark"], &["done"]), keeps);
    let mut lending = meta("test/looked-after-lent", &["lent.echo"], &["done"]);
    lending.hears = vec![heard("poke", "lent.poke")];
    add(shipped, lending, lent);
}

#[tokio::test]
async fn what_is_applied_at_the_top_is_made_looked_after_as_the_installed_answer_says_wherever_the_conductor_is_stopped()
 {
    let watching = Scenario::of("looked-after", "behaviour:test/looked-after@1")
        .and(then(Does::Apply("behaviour:test/looked-after-fails@1", json!({}))))
        .and(then(Does::Apply("behaviour:test/taken-over@1", json!({}))));
    let found = anywhere(watching).await;
    let instances = &found.usual["instances"];
    assert_eq!(instances["test/looked-after@1[test/looked-after]"]["supervisor"], WATCHER, "{}", found.usual);
    assert_eq!(
        instances["test/looked-after-fails@1[test/looked-after-fails]"]["supervisor"], WATCHER,
        "{}",
        found.usual
    );
    assert_eq!(
        instances["test/taken-over@1[test/taken-over]"]["supervisor"],
        Value::Null,
        "nobody looks after the rest"
    );
    assert_eq!(status(&found, "test/looked-after-fails@1[test/looked-after-fails]"), "failed");
    // Said as each was over, from what was in hand: done, and failed.
    let ended = |path: &str| found.usual["ended"][path].clone();
    assert_eq!(ended("test/looked-after@1[test/looked-after]")[0]["supervisor"], WATCHER, "{}", found.usual);
    assert_eq!(
        ended("test/looked-after-fails@1[test/looked-after-fails]")[0]["supervisor"],
        WATCHER,
        "{}",
        found.usual
    );
    found.held();
}

#[tokio::test]
async fn an_instance_is_taken_up_by_another_once_with_one_thing_said_wherever_the_conductor_is_stopped() {
    let keeping = Scenario::of("taken-over", "behaviour:test/taken-over@1")
        .and(then(Does::Apply("behaviour:test/takes-over@1", json!({}))))
        .and(then(Does::Say("kept.poke", json!({ "act": 1 }))));
    let found = anywhere(keeping).await;
    assert_eq!(
        found.usual["instances"]["test/taken-over@1[test/taken-over]"]["supervisor"],
        "<test/takes-over@1[test/takes-over]>",
        "{}",
        found.usual
    );
    assert_eq!(found.usual["said"]["kept.adopted"], 1, "said once, in the write: {}", found.usual);
    found.held();
}

#[tokio::test]
async fn an_instance_whose_text_cannot_be_read_at_a_start_says_what_looks_after_it_from_its_row() {
    let mut rig = Rig::new().await;
    *rig.shared.lent.lock().unwrap() = true;
    let applied = rig.apply("behaviour:test/looked-after-lent@1", json!({})).await;
    let id = applied.instance.clone();
    rig.event("instance.active", |event| event.source.instance.as_deref() == Some(id.as_str())).await;
    // Taken back: at the next start its text no longer reads, and it fails there, nothing of it in hand.
    *rig.shared.lent.lock().unwrap() = false;
    rig.restart().await;
    let over = rig
        .soon(
            "it said to be over",
            rig.event("instance.finished", |event| {
                event.source.instance.as_deref() == Some(applied.instance.as_str())
            }),
        )
        .await;
    assert_eq!(
        (over.data["status"].as_str(), over.data["supervisor"].as_str()),
        (Some("failed"), Some(WATCHER))
    );
    let row = rig.instance(&applied.instance).await;
    assert_eq!((row.supervisor.as_deref(), row.decided.as_deref()), (Some(WATCHER), None));
}
