//! Behaviours the factory keeps, through the API: one loaded from its
//! text, listed and shown, a version made current, and one asked once
//! with a view, with nothing done of its answer; each refusal a sentence.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;

const COUNCIL: &str = r#"
var meta = { name: "council", does: ["agent.task"], ends: ["passed", "failed"] };
function next(view) {
  const votes = (view.done || []).filter(function (one) { return one.status === "ended"; });
  if (votes.length < 2) return { do: [{ key: "seat-1", do: "agent.task" }, { key: "seat-2", do: "agent.task" }] };
  const yes = votes.filter(function (one) { return one.output.yes; }).length;
  return { end: yes === 2 ? "passed" : "failed", said: { yes: yes } };
}
"#;

fn voted(first: bool, second: bool) -> serde_json::Value {
    json!({ "done": [
        { "key": "seat-1", "do": "agent.task", "status": "ended", "output": { "yes": first } },
        { "key": "seat-2", "do": "agent.task", "status": "ended", "output": { "yes": second } },
    ] })
}

#[tokio::test]
async fn a_behaviour_loaded_through_the_api_is_kept_listed_asked_and_made_current_by_version() {
    let rig = Rig::new().await;
    let loaded = rig.send("/api/behaviours", json!({ "source": COUNCIL, "file": "council.js" })).await;
    assert_eq!(
        (&loaded["name"], &loaded["kind"], &loaded["new"]),
        (&json!("council"), &json!("script"), &json!(true))
    );
    let first = loaded["version"].as_str().unwrap().to_string();
    rig.event("behaviour.loaded", |event| event.data["version"] == json!(first)).await;

    let listed = rig.read("/api/behaviours").await;
    assert_eq!(listed["behaviours"][0]["current"], json!(first));
    let asked = rig.send("/api/behaviours/council/try", json!({ "view": {} })).await;
    assert_eq!(asked["answer"]["do"][1]["key"], json!("seat-2"), "{asked}");
    let asked = rig.send("/api/behaviours/council/try", json!({ "view": voted(true, true) })).await;
    assert_eq!(asked["answer"], json!({ "end": "passed", "said": { "yes": 2 } }));

    let stricter = COUNCIL.replace("yes === 2 ?", "yes === 3 ?");
    let second = rig.send("/api/behaviours", json!({ "source": stricter, "kind": "script" })).await;
    let asked = rig.send("/api/behaviours/council/try", json!({ "view": voted(true, true) })).await;
    assert_eq!(asked["answer"]["end"], json!("failed"), "the second is current");
    let shown = rig.read("/api/behaviours/council").await;
    assert_eq!(shown["versions"].as_array().unwrap().len(), 2);
    assert_eq!(shown["versions"][1]["version"], second["version"]);

    let (status, made) = rig
        .call(
            Method::PUT,
            "/api/behaviours/council/current",
            Some(&rig.token),
            Some(json!({ "version": first })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let asked = rig.send("/api/behaviours/council/try", json!({ "view": voted(true, true) })).await;
    assert_eq!(asked["answer"]["end"], json!("passed"), "the first is current again");
    let asked = rig
        .send(
            "/api/behaviours/council/try",
            json!({ "view": voted(true, true), "version": second["version"] }),
        )
        .await;
    assert_eq!(asked["answer"]["end"], json!("failed"), "a version named is that version");
}

#[tokio::test]
async fn what_cannot_be_loaded_or_asked_is_refused_with_a_sentence() {
    let rig = Rig::new().await;
    let (status, refused) =
        rig.post("/api/behaviours", json!({ "source": "function next(", "file": "x.js" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
    assert!(refused.to_string().contains("it is not JavaScript the engine reads"), "{refused}");
    let (status, refused) =
        rig.post("/api/behaviours", json!({ "source": COUNCIL, "file": "council.py" })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(refused.to_string().contains("a behaviour is a `.js` or a `.wat` file"), "{refused}");
    let (status, refused) = rig.get("/api/behaviours/nobody").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(refused.to_string().contains("no behaviour called `nobody` is kept here"), "{refused}");

    let spins = COUNCIL.replace("function next(view) {", "function next(view) { for (;;) {}");
    rig.send("/api/behaviours", json!({ "source": spins })).await;
    let asked = rig.send("/api/behaviours/council/try", json!({ "view": {} })).await;
    assert_eq!(
        asked["failed"],
        json!("its `next` ran out of fuel (400,000,000 instructions) and was stopped")
    );
    let (status, _) = rig.get("/api/behaviours").await;
    assert_eq!(status, StatusCode::OK, "the daemon goes on after a behaviour that ran away");
}
