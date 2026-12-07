//! A process's steps laid out before it runs, and what each came to in its
//! last runs (card 904): a blueprint's layout is held to its cases as it is
//! loaded, and `GET /api/processes/{id}/steps` draws it a flow at a time,
//! or learns it from the runs where the blueprint lays out none.

use reqwest::StatusCode;
use serde_json::{Value, json};

use crate::Rig;

/// Says two things one after the other, and a third only where it is set
/// to: its steps laid out, the third among them.
const LAID: &str = r#"
var meta = {
  name: "laid",
  takes: [{ name: "spare", kind: "flag", default: false, sentence: "Whether it says the third." }],
  steps: { main: [
    { key: "first", says: "say the first" },
    { key: "second", says: "say the second" },
    { key: "spare", says: "say the spare" },
  ] },
  ends: ["said"],
  cases: [
    { name: "begins", view: { about: { spare: false }, done: [] }, answer: { do: [said("first")] } },
    {
      name: "goes on",
      view: { about: { spare: false }, done: [{ key: "first", do: "emit", status: "ended", output: {} }] },
      answer: { do: [said("first"), said("second")] },
    },
    { name: "spares", view: { about: { spare: true }, done: [] }, answer: { do: [said("spare")] } },
  ],
};
function said(key) { return { key: key, do: "emit", with: { topic: "laid.said", step: key } }; }
function next(view) {
  var done = view.done || [];
  var about = view.about || {};
  if (about.spare && done.length === 0) return { do: [said("spare")] };
  if (done.length === 0) return { do: [said("first")] };
  if (done.length === 1 && !about.spare) return { do: [said("first"), said("second")] };
  return { end: "said" };
}
"#;

fn message(refused: &Value) -> String {
    refused["error"]["message"].as_str().unwrap_or_default().to_string()
}

#[tokio::test]
async fn a_layout_naming_a_step_no_case_decides_is_refused_as_the_blueprint_is_loaded() {
    let rig = Rig::new().await;
    let stale = LAID.replace(
        r#"{ key: "spare", says: "say the spare" },"#,
        r#"{ key: "gone", says: "say what is gone" },"#,
    );
    let (status, refused) = rig.post("/api/blueprints", json!({ "source": stale, "file": "laid.js" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(
        message(&refused).contains("lays out the step `gone` of `main`, which no case of `main` decides"),
        "{refused}"
    );
}

#[tokio::test]
async fn a_process_lays_out_its_steps_and_counts_what_each_came_to_in_its_runs() {
    let rig = Rig::new().await;
    rig.send("/api/blueprints", json!({ "source": LAID, "file": "laid.js" })).await;
    let applied = rig.send("/api/apply", json!({ "blueprint": "laid", "key": "laid", "wait": true })).await;
    assert_eq!(applied["finished"]["status"], "ok", "{applied}");
    let id = applied["instance"].as_str().unwrap();

    let read = rig.read(&format!("/api/processes/{id}/steps")).await;
    assert_eq!(read["runs"], 1, "{read}");
    let main = &read["flows"][0];
    assert_eq!(
        (&main["flow"], &main["laid_out"], &main["runs"]),
        (&json!("main"), &json!(true), &json!(1)),
        "{read}"
    );
    let came: Vec<(String, String, u64, u64)> = main["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            let n = |name: &str| one[name].as_u64().unwrap();
            (
                one["key"].as_str().unwrap().into(),
                one["says"].as_str().unwrap().into(),
                n("ended"),
                n("not_run"),
            )
        })
        .collect();
    let came: Vec<(&str, &str, u64, u64)> =
        came.iter().map(|(key, says, ended, not)| (key.as_str(), says.as_str(), *ended, *not)).collect();
    assert_eq!(
        came,
        [
            ("first", "say the first", 1, 0),
            ("second", "say the second", 1, 0),
            ("spare", "say the spare", 0, 1)
        ]
    );
}

#[tokio::test]
async fn a_pipeline_that_fills_a_table_lays_out_each_event_heard_step_by_step_and_its_own_steps_are_housekeeping()
 {
    let rig = crate::filled::shop().await;
    let (status, made) = crate::filled::set(&rig, crate::filled::BUILDS).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let token = crate::filled::key(&rig, "build.ran").await;
    let round = crate::filled::said(
        &rig,
        &token,
        "build.ran",
        "build.sh",
        json!({ "name": "cli", "secs": 201, "result": "passed" }),
    )
    .await;
    let id = round["instance"].as_str().unwrap();
    let read = rig.read(&format!("/api/processes/{id}/steps")).await;
    let heard = &read["flows"][0];
    assert_eq!(
        (&heard["flow"], &heard["laid_out"], &heard["housekeeping"]),
        (&json!("heard"), &json!(true), &json!(false)),
        "{read}"
    );
    let came: Vec<(String, u64, u64)> = heard["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (
                one["key"].as_str().unwrap().to_string(),
                one["ended"].as_u64().unwrap(),
                one["not_run"].as_u64().unwrap(),
            )
        })
        .collect();
    let came: Vec<(&str, u64, u64)> =
        came.iter().map(|(key, ended, not)| (key.as_str(), *ended, *not)).collect();
    assert_eq!(
        came,
        // A round of one row writes no event's items (`std/fill` 4), as it calls no shape blueprint of its own.
        [
            ("contract", 1, 0),
            ("shaped-by", 0, 1),
            ("shaped", 1, 0),
            ("had", 1, 0),
            ("row", 1, 0),
            ("items", 0, 1)
        ],
        "{read}"
    );
    assert_eq!(heard["steps"][4]["says"], "write the row", "{read}");
    let main = &read["flows"][1];
    assert_eq!(
        (&main["flow"], &main["laid_out"], &main["housekeeping"]),
        (&json!("main"), &json!(false), &json!(true)),
        "{read}"
    );
}
