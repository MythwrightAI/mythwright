//! A comment on a page that asks to see something, in plain words, is
//! answered with a visual (card 791): the agent named is told it can ask
//! for a picture or a simulation of the section the comment is on, with
//! the command that does; asking so while it answers there (what `page
//! visualise` sends, with its own key) it is let run the blueprint that
//! makes it, which it is not otherwise; the project's tutor makes it; and
//! the factory says under the comment that it is ready, linking to it.
//! The CLI suite's `visualised.rs` plays the same with the real command.

use reqwest::{Method, StatusCode};
use serde_json::json;

use crate::Rig;

const BODY: &str =
    "# Scaling out\n\n## Load\n\nRequests queue when load rises past what one machine serves.\n";

/// The credential an agent's program reads each time it asks the factory anything.
fn token_of(rig: &Rig, agent: &str) -> String {
    std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
}

#[tokio::test]
async fn an_agent_asked_on_a_page_to_show_something_asks_for_a_simulation_and_its_thread_gets_the_link() {
    let rig = Rig::with("api-visual-asked", |config, dir| {
        // The helper waits, once told how to ask for a visual, while the test asks as it would; the tutor makes it.
        let hold = dir.join("hold").display().to_string();
        let helper = [
            "read",
            "where",
            // Its number comes after its project's parts' rows where the keeper made them first (card 905, B3).
            "--heading \"Load\" --simulation --changes",
            "(",
            "held",
            &hold,
            "helper",
            "say",
            "A simulation of Load is being made.",
            ")",
            "say",
            "Nothing was offered to show it with.",
        ];
        let tutor = ["swallow", "say", "```html", "say", "<!doctype html><title>Load</title>", "say", "```"];
        config.adapters.push(("helper".into(), crate::standin::argv(&helper)));
        config.adapters.push(("tutor".into(), crate::standin::argv(&tutor)));
    })
    .await;
    crate::hold(&rig.dir.join("hold"));
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Learn", "set_up": false })).await;
    // A simulation here is its agent's to make in one turn (`std/visualise`), as under its mode `agent` (card 1424).
    rig.call(
        reqwest::Method::PUT,
        "/api/projects/learn/run-mode",
        Some(&rig.token),
        Some(json!({ "mode": "agent" })),
    )
    .await;
    let page =
        rig.send("/api/pages", json!({ "title": "Scaling out", "body": BODY, "project": "learn" })).await;
    let page = page["id"].as_str().unwrap().to_string();
    for (name, role) in [("helper", ""), ("tutor", "tutor")] {
        let agent =
            json!({ "name": name, "adapter": name, "project": "learn", "role": role, "template": "helper" });
        rig.send("/api/agents", agent).await;
    }
    let visuals = format!("/api/pages/{page}/visuals");
    let asked =
        json!({ "kind": "simulation", "heading": "Load", "asked": "Show what happens as load rises." });

    // Answering nothing on the page, the helper may not have a blueprint run for it.
    let helper = token_of(&rig, "helper");
    let (status, refused) = rig.call(Method::POST, &visuals, Some(&helper), Some(asked.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    assert!(refused.to_string().contains("blueprints:run"), "{refused}");
    let untouched = rig.read(&format!("/api/pages/{page}")).await;
    assert_eq!(untouched["page"]["data"]["visuals"], json!([]), "nothing kept of what was refused");

    // A comment on words of the section, naming it and asking in plain words.
    let anchor =
        json!({ "quote": "Requests queue", "after": " when load rises", "under": ["Scaling out", "Load"] });
    let comment = json!({ "body": "@helper show me what happens as load rises", "anchor": anchor });
    rig.send(&format!("/api/records/{page}/comments"), comment).await;
    rig.event("agent.turn.started", |event| event.data["slot"] == "helper").await;
    let turns = rig.read("/api/agents/helper/turns").await;
    let prompt = turns["turns"][0]["prompt"].as_str().unwrap().to_string();
    let reply: u64 =
        turns["turns"][0]["reply_to"].as_str().unwrap().rsplit_once('#').unwrap().1.parse().unwrap();
    let cli = brand::CLI;
    for told in [
        "The reply is on the section \"Load\", so ask for it so:".to_string(),
        format!(
            "    {cli} page visualise {page} --heading \"Load\" --simulation --changes \"<what they asked to see>\""
        ),
        "(\"show me what happens as load rises\")".to_string(),
        "appears in the page \"Scaling out\" beside that".to_string(),
    ] {
        assert!(prompt.contains(&told), "{told}\nnot in:\n{prompt}");
    }
    assert!(
        prompt.find("a line that links to").unwrap() < prompt.find("is for you:").unwrap(),
        "told before the reply for it:\n{prompt}"
    );

    // Asked as `page visualise` asks, with its own key, while it answers there: the visual is that reply's.
    let (status, made) = rig.call(Method::POST, &visuals, Some(&helper), Some(asked)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(made["visual"]["reply"], json!(reply), "{made}");
    crate::let_go("the helper to be waiting", &rig.dir.join("hold")).await;

    // Made, the factory says so under the comment, with a link to the page; the helper's answer is there too.
    let ready = rig
        .event("record.commented", |event| {
            event.data["by"] == "system"
                && event.data["body"].as_str().is_some_and(|body| body.contains("is ready"))
        })
        .await;
    assert_eq!(
        ready.data["body"],
        format!(
            "The simulation of \"Load\" asked for here is ready in [Scaling out](topic:{page}), beside that section \
             and in the Visual tab of the page's drawer."
        )
    );
    rig.event("agent.turn.finished", |event| event.data["slot"] == "helper").await;
    let read = rig.read(&format!("/api/pages/{page}")).await;
    let under: Vec<(String, String)> = read["replies"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|one| one["parent"].as_u64() == Some(reply))
        .map(|one| {
            (one["by"].as_str().unwrap_or_default().into(), one["body"].as_str().unwrap_or_default().into())
        })
        .collect();
    let by = |who: &str| under.iter().filter(|(by, _)| by == who).count();
    assert_eq!((by("agent:helper"), by("system")), (1, 1), "{under:?}");
    let visual = &read["page"]["data"]["visuals"][0];
    assert_eq!(
        (visual["status"].as_str(), visual["asked"].as_str(), visual["by"].as_str()),
        (Some("made"), Some("Show what happens as load rises."), Some("agent:helper")),
        "{visual}"
    );
}
