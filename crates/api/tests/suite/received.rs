//! What a step received, kept once it has ended (card 904, V0): a run's
//! page shows what each step was handed, cut to so many bytes as the
//! owner says, and a step in hand keeps the whole of it, which is what it
//! is taken up as after a stop. A run that ended keeps it with its row;
//! one taken up after a stop does nothing twice for it.

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::Rig;

/// Says something large and something small in a step that ends at once,
/// and waits to be told to go on: one step ended, one in hand, until
/// `handed.go` is said.
const HANDED: &str = r#"
var meta = { name: "handed", ends: ["handed"] };
function next(view) {
  var done = view.done || [];
  if (done.length === 2 && done.every(function (one) { return one.status === "ended"; })) return { end: "handed" };
  var big = "";
  for (var n = 0; n < 4000; n++) big += "0123456789";
  return { do: [
    { key: "said", do: "emit", with: { topic: "handed.said", small: "kept whole", big: big } },
    { key: "held", do: "wait", with: { event: "handed.go" } },
  ] };
}
"#;

/// The step of `run` called `name`.
fn named<'a>(run: &'a Value, name: &str) -> &'a Value {
    let steps = run["steps"].as_array().map(Vec::as_slice).unwrap_or_default();
    steps.iter().find(|step| step["step"] == name).unwrap_or_else(|| panic!("no step `{name}` in {run}"))
}

/// Loads the blueprint, applies it and waits for its second step to wait
/// and its first to have ended: the run's id. The two are begun side by
/// side, the wait first (card 1567), so either may come first.
async fn handed(rig: &Rig, key: &str) -> String {
    let mut told = rig.follow("step.waiting,step.finished");
    rig.send("/api/apply", json!({ "blueprint": "handed", "key": key })).await;
    let (mut waits, mut ended) = (None, false);
    while waits.is_none() || !ended {
        let one = crate::soon("the one step to wait and the other to end", told.next()).await.unwrap();
        match (one.topic.as_str(), one.source.step.as_deref()) {
            ("step.waiting", Some("held")) => waits = one.source.run.clone(),
            ("step.finished", Some("said")) => ended = true,
            _ => {}
        }
    }
    waits.expect("the step's run")
}

#[tokio::test]
async fn what_a_step_was_handed_is_kept_as_it_ends_its_largest_values_cut_to_what_the_factory_keeps() {
    let mut rig = Rig::new().await;
    rig.send("/api/blueprints", json!({ "source": HANDED, "file": "handed.js" })).await;
    let run = handed(&rig, "handed").await;
    let read = rig.read(&format!("/api/runs/{run}")).await;

    let said = named(&read, "said");
    assert_eq!(said["status"], "ok", "{read}");
    let with = &said["decided"]["with"];
    assert_eq!((&with["topic"], &with["small"]), (&json!("handed.said"), &json!("kept whole")), "{read}");
    assert_eq!(with["big"], "… cut: 40002 bytes", "the one value larger than is kept is cut: {read}");
    // In hand, the whole of it: what it is taken up as.
    let held = named(&read, "held");
    assert_eq!(
        (&held["status"], &held["decided"]["with"]),
        (&json!("running"), &json!({ "event": "handed.go" }))
    );

    // Taken up after a stop and told to go on, the run ends: the step that
    // had ended is not done again and keeps what it kept, and the step
    // that was in hand, taken up whole, ends keeping its own.
    rig.restart().await;
    let mut finished = rig.follow("run.finished");
    rig.node().app.journal.emit("handed.go", kernel::Source::actor("system"), json!({})).await.unwrap();
    loop {
        let ended = crate::soon("the run to end", finished.next()).await.unwrap();
        if ended.source.run.as_deref() == Some(run.as_str()) {
            assert_eq!(ended.data["status"], "ok", "{:?}", ended.data);
            break;
        }
    }
    assert_eq!(rig.count_of("handed.said").await, 1, "the step that ended was done once");
    let again = rig.read(&format!("/api/runs/{run}")).await;
    assert_eq!(named(&again, "said")["decided"], said["decided"], "{again}");
    let held = named(&again, "held");
    assert_eq!((&held["status"], &held["decided"]["with"]), (&json!("ok"), &json!({ "event": "handed.go" })));
}

#[tokio::test]
async fn the_owner_says_how_much_of_what_each_step_received_is_kept_and_nought_keeps_none() {
    let rig = Rig::new().await;
    let usual = rig.read("/api/system/logs").await;
    assert_eq!(
        (&usual["received_kept"], &usual["received_usual"]),
        (&json!(16384), &json!(16384)),
        "{usual}"
    );

    let (status, refused) = rig.post("/api/system/logs", json!({ "received_kept": 2_000_000 })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("1048576 bytes at most"), "{refused}");
    let (status, refused) = rig.post("/api/system/logs", json!({ "received_kept": "lots" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");

    let said = rig.send("/api/system/logs", json!({ "received_kept": 0 })).await;
    assert_eq!(said["received_kept"], 0, "{said}");
    let told = rig.event("system.logs", |event| event.data["received_kept"] == 0).await;
    assert_eq!(told.data["was"], 16384, "{:?}", told.data);

    rig.send("/api/blueprints", json!({ "source": HANDED, "file": "handed.js" })).await;
    let run = handed(&rig, "none").await;
    let read = rig.read(&format!("/api/runs/{run}")).await;
    assert_eq!(named(&read, "said")["decided"], json!({ "key": "said", "do": "emit" }), "{read}");

    let said = rig.send("/api/system/logs", json!({ "received_kept": "usual" })).await;
    assert_eq!(said["received_kept"], 16384, "{said}");
}
