//! What a page with the client's frame meter on says of its own frames, a minute at a time (card 960): said as
//! `frames.measured` where it reads as a minute's figures, refused in a sentence where it does not, and kept as a row of
//! the application project's Client frames where the person keeps it so.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;

/// A minute of a page's frames, as the meter says it.
fn minute() -> Value {
    json!({
        "engine": "WebKit 605.1.15", "window": "desktop",
        "pointer_frames": 120, "pointer_middle": 16.7, "pointer_p95": 33.4, "pointer_slowest": 84.2,
        "rest_frames": 3000, "rest_middle": 16.7, "rest_p95": 17.1, "rest_slowest": 40.0,
        "other_frames": 300, "renders": 42, "render_longest": 12.5, "renders_over_16": 0, "cause": "board.item.moved",
    })
}

#[tokio::test]
async fn a_minute_of_frames_is_said_as_it_reads_and_refused_in_a_sentence_as_it_does_not() {
    let rig = Rig::new().await;
    let (status, _) = rig.call(Method::POST, "/api/client/frames", Some(&rig.token), Some(minute())).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let said = rig.event("frames.measured", |_| true).await;
    assert_eq!(
        (said.data["window"].clone(), said.data["render_longest"].clone()),
        (json!("desktop"), json!(12.5))
    );
    assert_eq!(said.data["cause"], "board.item.moved");
    for (wrong, why) in [
        (json!({ "window": "phone" }), "`window`"),
        (json!({ "window": "tab", "pointer_middle": 61_000 }), "`pointer_middle`"),
        (json!({ "window": "tab", "password": "x" }), "`password`"),
        (json!({ "window": "tab", "engine": "x".repeat(61) }), "`engine`"),
    ] {
        let (status, body) =
            rig.call(Method::POST, "/api/client/frames", Some(&rig.token), Some(wrong)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert!(body["error"]["message"].as_str().unwrap_or_default().contains(why), "{body}");
    }
}

#[tokio::test]
async fn kept_so_a_minute_of_frames_is_a_row_of_the_application_projects_client_frames() {
    let mut rig = Rig::with("framed", |config, _| {
        config.makes_owner = true;
        config.gives_workspace = true;
    })
    .await;
    rig.token = rig.node().made.as_ref().expect("the start made the owner").token.clone();
    let kept = rig.read("/api/client/frames/kept").await;
    assert_eq!(kept["kept"], false, "{kept}");
    let (status, kept) =
        rig.call(Method::PUT, "/api/client/frames/kept", Some(&rig.token), Some(json!({ "on": true }))).await;
    assert_eq!(status, StatusCode::OK, "{kept}");
    let project = kept["project"].as_str().expect("the application project").to_string();
    rig.call(Method::POST, "/api/client/frames", Some(&rig.token), Some(minute())).await;
    let row = rig
        .event("record.created", |event| {
            event.data["project"] == project && event.data["collection"] == "client-frames"
        })
        .await;
    let id = row.data["id"].as_str().expect("the row's id").to_string();
    let read = rig.read(&format!("/api/records/{id}")).await;
    let data = &read["data"];
    assert_eq!(
        (data["engine"].clone(), data["window"].clone()),
        (json!("WebKit 605.1.15"), json!("desktop")),
        "{read}"
    );
    assert_eq!(data["pointer_p95"], json!(33.4), "{read}");
}
