//! A step of a guided process whose agent is outside the factory, and one that ends on a page (card 1421): the
//! external agent is told in its box what step it is asked to work, reminded once before its wait runs out (the
//! reminder and the wait taken up after the daemon is stopped and started again, nothing told twice), and the
//! process goes on as it answers; a step that ends on a page goes on as the page is revised, with no answer asked.

use std::sync::Arc;
use std::time::Duration;

use axum::http::{Method, StatusCode};
use kernel::ManualClock;
use serde_json::{Value, json};

use crate::Rig;
use crate::guided::{TALK, ended, shop, step};

/// A factory on a clock the test moves, with the guided tests' writer.
async fn ticking(label: &str) -> (Rig, ManualClock) {
    let clock = ManualClock::new();
    let kept = clock.clone();
    let rig = Rig::with(label, move |config, _| {
        config.clock = Some(Arc::new(kept));
        let does = ["swallow", "write", "spec.md", "# Spec", "say", "Done: the spec is written."];
        config.adapters.push(("writer".into(), crate::standin::argv(&does)));
    })
    .await;
    (Rig::owned(rig).await, clock)
}

/// `walls`, an external agent of `shop`, joined: its token.
pub(crate) async fn walls(rig: &Rig) -> String {
    let asked =
        json!({ "name": "walls", "project": "shop", "role": "writer", "scopes": ["inbox", "board:read"] });
    let (status, invited) = rig.call(Method::POST, "/api/agent/invite", Some(&rig.token), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{invited}");
    let handed = json!({ "invitation": invited["invitation"] });
    let (status, joined) = rig.call(Method::POST, "/api/agent/join", None, Some(handed)).await;
    assert_eq!(status, StatusCode::OK, "{joined}");
    joined["token"].as_str().unwrap().to_string()
}

/// The process started, its rounds waited for so long: its run.
async fn started(rig: &Rig, waits: &str) -> String {
    let params =
        json!({ "project": "shop", "title": "Brief", "channel": TALK, "agent": "scribe", "waits": waits });
    let body = json!({ "blueprint": "std/guided", "project": "shop", "key": "brief", "params": params });
    let (status, came) = rig.post("/api/apply", body).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    came["run"].as_str().unwrap().to_string()
}

/// The lines in `token`'s box.
async fn lines(rig: &Rig, token: &str) -> Vec<Value> {
    let (status, inbox) = rig.call(Method::GET, "/api/inbox?all=true", Some(token), None).await;
    assert_eq!(status, StatusCode::OK, "{inbox}");
    inbox["lines"].as_array().cloned().unwrap_or_default()
}

/// The lines in `token`'s box once one of them is such: they are told a moment after what tells them is said.
async fn lines_once(rig: &Rig, token: &str, such: impl Fn(&Value) -> bool) -> Vec<Value> {
    loop {
        let mark = rig.mark();
        let lines = lines(rig, token).await;
        if lines.iter().any(&such) {
            return lines;
        }
        rig.event("inbox.told", |event| event.seq > mark && event.data["owner"] == "agent:walls").await;
    }
}

#[tokio::test]
async fn an_external_agents_step_is_told_reminded_once_across_restarts_and_goes_on_as_it_answers() {
    let (mut rig, clock) = ticking("api-guided-outside").await;
    shop(&rig).await;
    let token = walls(&rig).await;
    step(
        &rig,
        json!({ "title": "Spec", "order": 1, "learn": "Write the spec.", "who": "walls", "rounds": 1 }),
    )
    .await;
    let run = started(&rig, "4h").await;
    let told = lines_once(&rig, &token, |line| line["why"] == "seat").await;
    let says =
        told.iter().map(|line| line["says"].as_str().unwrap_or_default()).collect::<Vec<_>>().join("\n");
    assert!(says.contains("asks you to work step 1 of 1 of Brief, Spec"), "{says}");

    // Taken up after a stop, before its reminder is due: it is reminded once as the time comes.
    rig.restart().await;
    clock.advance(Duration::from_secs(3 * 3600 + 60));
    let all = lines_once(&rig, &token, |line| line["why"] == "nudged").await;
    let nudged =
        |lines: &[Value]| lines.iter().filter(|line| line["why"] == "nudged").cloned().collect::<Vec<_>>();
    let once = nudged(&all);
    assert_eq!(once.len(), 1, "{all:?}");
    assert!(once[0]["says"].as_str().unwrap().contains("Still waiting for your answer"), "{once:?}");
    // Stopped and started again past it: it is not told twice.
    rig.restart().await;
    let still = nudged(&lines(&rig, &token).await);
    assert_eq!((still.len(), &still[0]["count"]), (1, &json!(1)), "{still:?}");

    let (_, seats) = rig.call(Method::GET, "/api/agent/seats", Some(&token), None).await;
    let turn = seats["seats"][0]["turn"].as_str().unwrap_or_else(|| panic!("a step waits for it: {seats}"));
    let answer = json!({ "words": "The spec is written." });
    let (status, came) =
        rig.call(Method::POST, &format!("/api/agent/seats/{turn}"), Some(&token), Some(answer)).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    let run = ended(&rig, &run).await;
    assert_eq!(run["status"], "ok", "{run}");
    assert_eq!(run["outputs"]["approved"].as_array().map(Vec::len), Some(1), "{run}");
}

#[tokio::test]
async fn a_step_that_ends_on_a_page_goes_on_as_the_page_is_revised_with_no_answer_asked() {
    let (rig, _) = ticking("api-guided-page").await;
    shop(&rig).await;
    let token = walls(&rig).await;
    let page = rig.send("/api/pages", json!({ "title": "Spec", "body": "To be written." })).await;
    let page = page["id"].as_str().unwrap().to_string();
    let ends = format!("page:{page}");
    let row = json!({ "title": "Spec", "order": 1, "learn": "Write the spec on its page.", "who": "walls", "ends": ends });
    step(&rig, row).await;
    let run = started(&rig, "1d").await;
    // Told in its box, and nothing queued for it to answer.
    let told = lines_once(&rig, &token, |line| line["why"] == "guided").await;
    let says = told.iter().filter_map(|line| line["says"].as_str()).collect::<Vec<_>>();
    assert!(says.iter().any(|said| said.contains("Write the spec on its page.")), "{says:?}");
    assert_eq!(rig.count_of("agent.turn.queued").await, 0);
    let revised = json!({ "fields": { "body": "Mugs for the morning." } });
    let (status, came) =
        rig.call(Method::PATCH, &format!("/api/pages/{page}"), Some(&rig.token), Some(revised)).await;
    assert_eq!(status, StatusCode::OK, "{came}");
    let run = ended(&rig, &run).await;
    assert_eq!(run["status"], "ok", "{run}");
    assert_eq!(run["outputs"]["approved"].as_array().map(Vec::len), Some(1), "{run}");
}
