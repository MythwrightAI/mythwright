//! Where each step of a run stands against the state it is meant to reach
//! (card 904, M1): a run read alone says of each step its track, what it
//! was meant to reach (its blueprint's words, else the runner's own), and
//! when a step still running becomes stuck. A reader the run is kept from
//! is told the track and not the words (`toldinhand.rs`).

use serde_json::json;

use crate::Rig;

/// Says something it checks it gave and did not, waits a minute it said it
/// would take at most, and waits to be told to go on.
const MEANT: &str = r#"
var meta = { name: "meant", ends: ["meant"] };
function next(view) {
  return { do: [
    { key: "said", do: "emit", with: { topic: "meant.said" }, desired: { says: "said, with a receipt", check: "receipt" } },
    { key: "slow", do: "wait", with: { for: "1h" }, desired: { says: "a pause of an hour at most", by: "2h", waits: false } },
    { key: "told", do: "wait", with: { event: "meant.go" } },
  ] };
}
"#;

fn named<'a>(run: &'a serde_json::Value, name: &str) -> &'a serde_json::Value {
    let steps = run["steps"].as_array().map(Vec::as_slice).unwrap_or_default();
    steps.iter().find(|step| step["step"] == name).unwrap_or_else(|| panic!("no step `{name}` in {run}"))
}

#[tokio::test]
async fn a_run_read_alone_says_where_each_step_stands_against_what_it_is_meant_to_reach() {
    let rig = Rig::new().await;
    rig.send("/api/blueprints", json!({ "source": MEANT, "file": "meant.js" })).await;
    let (mut waiting, mut finished) = (rig.follow("step.waiting"), rig.follow("step.finished"));
    rig.send("/api/apply", json!({ "blueprint": "meant", "key": "meant" })).await;
    let run = loop {
        let waits = crate::soon("the step told to go on to wait", waiting.next()).await.unwrap();
        if waits.source.step.as_deref() == Some("told") {
            break waits.source.run.clone().expect("its run");
        }
    };
    while crate::soon("the step that says to end", finished.next()).await.unwrap().source.step.as_deref()
        != Some("said")
    {}
    let read = rig.read(&format!("/api/runs/{run}")).await;
    let said = &named(&read, "said")["track"];
    assert_eq!(
        (&said["track"], &said["desired"]),
        (&json!("not_reached"), &json!("said, with a receipt")),
        "{read}"
    );
    let slow = &named(&read, "slow")["track"];
    assert_eq!(
        (&slow["track"], &slow["desired"]),
        (&json!("on_track"), &json!("a pause of an hour at most")),
        "{read}"
    );
    let began = named(&read, "slow")["started"].as_i64().unwrap();
    assert_eq!(slow["stuck_at"], began + 2 * 3600 * 1000, "{read}");
    let told = &named(&read, "told")["track"];
    assert_eq!(
        (&told["track"], &told["desired"], &told["stuck_at"]),
        (&json!("waiting"), &json!("waiting"), &json!(null)),
        "{read}"
    );
    // A list of runs says nothing of it: only a run read alone is judged.
    let listed = rig.read("/api/runs?limit=10").await;
    assert!(!listed.to_string().contains("\"track\""), "{listed}");
}

#[tokio::test]
async fn the_owner_says_how_many_times_its_usual_time_a_step_takes_before_it_is_stuck() {
    let rig = Rig::new().await;
    let usual = rig.read("/api/system/logs").await;
    assert_eq!((&usual["stuck_after"], &usual["stuck_after_usual"]), (&json!(3), &json!(3)), "{usual}");
    let (status, refused) = rig.post("/api/system/logs", json!({ "stuck_after": 0 })).await;
    assert_eq!(status, reqwest::StatusCode::BAD_REQUEST, "{refused}");
    let said = rig.send("/api/system/logs", json!({ "stuck_after": 5 })).await;
    assert_eq!(said["stuck_after"], 5, "{said}");
    let said = rig.send("/api/system/logs", json!({ "stuck_after": "usual" })).await;
    assert_eq!(said["stuck_after"], 3, "{said}");
}
