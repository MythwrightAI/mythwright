//! What opens a gate of a guided process (card 1550, decision 0047; shown by the analyst on card 1419): Approve, pressed
//! by a person on the gate's own message, and nothing else. Words with no choice, a person's or an agent's, leave it
//! standing; a block of its name in another message answers nothing; and an agent that may write a project's rows may
//! have more people asked, never fewer, unless a person gave it `gates:write`.
//!
//! Each gate is held to have stood by pressing Stop on it after: had anything else opened it, the process would have gone
//! on past it and never have ended at that step.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};

use crate::Rig;
use crate::guided::{Gate, TALK, ended, gate, gates, params, press, started, step};

/// A factory with two programs: one writes `spec.md` and says so, one only says it is done and writes nothing.
async fn rig(label: &str) -> Rig {
    let rig = Rig::with(label, |config, _| {
        let writes = ["swallow", "write", "spec.md", "# Spec", "say", "Done: the spec is written."];
        config.adapters.push(("writer".into(), crate::standin::argv(&writes)));
        config.adapters.push(("talker".into(), crate::standin::argv(&["swallow", "say", "Done, I think."])));
    })
    .await;
    Rig::owned(rig).await
}

/// `shop`, its channel, and an agent `scribe` on `adapter` holding what an agent usually does, with the table of steps
/// made.
async fn shop(rig: &Rig, adapter: &str) {
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.send("/api/channels", json!({ "name": TALK, "project": "shop" })).await;
    let usual = kernel::principal::AGENT_SCOPES;
    rig.send(
        "/api/agents",
        json!({ "name": "scribe", "adapter": adapter, "project": "shop", "scopes": usual }),
    )
    .await;
    let empty = json!({ "blueprint": "std/guided", "project": "shop", "key": "empty", "params": params("autopilot"), "wait": true });
    rig.send("/api/apply", empty).await;
}

fn spec() -> Value {
    json!({ "title": "Spec", "order": 1, "learn": "Write the spec.", "checks": ["file"], "file": "spec.md" })
}

fn token_of(rig: &Rig, agent: &str) -> String {
    std::fs::read_to_string(rig.dir.join(format!("data/slots/{agent}/token"))).unwrap().trim().to_string()
}

/// Says `body` on a gate as whoever holds `token`.
async fn says(rig: &Rig, token: &str, message: &str, body: Value) -> (StatusCode, Value) {
    rig.call(Method::POST, &format!("/api/messages/{message}/decide"), Some(token), Some(body)).await
}

async fn change(rig: &Rig, token: &str, row: &str, fields: Value) -> (StatusCode, Value) {
    let path = format!("/api/records/{row}");
    rig.call(Method::PATCH, &path, Some(token), Some(json!({ "fields": fields }))).await
}

async fn mode(rig: &Rig, token: &str, mode: &str) -> (StatusCode, Value) {
    rig.call(Method::PUT, "/api/projects/shop/run-mode", Some(token), Some(json!({ "mode": mode }))).await
}

/// Refused for want of `gates:write`, in a sentence that says so.
fn refused((status, said): (StatusCode, Value), what: &str) {
    assert_eq!(status, StatusCode::FORBIDDEN, "{what}: {said}");
    assert!(said["error"]["message"].as_str().unwrap_or_default().contains("gates:write"), "{what}: {said}");
}

/// The gate stood: a person presses Stop on it, and the process ends there with nothing approved.
async fn stood(rig: &Rig, run: &str, gate: &Gate) {
    press(rig, gate, "Stop", None).await;
    let run = ended(rig, run).await;
    assert_eq!(run["outputs"]["approved"], json!([]), "nothing passed but by a person's Approve: {run}");
    assert!(run["outputs"]["stopped"].is_string(), "{run}");
}

/// The process begun with no mode of its own: it goes by its project's.
async fn begun(rig: &Rig) -> String {
    let mut with = params("guided");
    with.as_object_mut().unwrap().remove("mode");
    let body = json!({ "blueprint": "std/guided", "project": "shop", "key": "brief", "params": with });
    rig.send("/api/apply", body).await["run"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn a_persons_words_with_no_choice_are_judged_by_the_steps_agent_and_leave_the_gate_standing() {
    let rig = rig("gates-words").await;
    shop(&rig, "writer").await;
    step(&rig, spec()).await;
    let run = started(&rig, "brief", "guided").await;
    let one = gate(&rig, 1).await;
    let mark = rig.mark();
    let body = json!({ "block": one.1, "comment": "Not yet: it has no prices." });
    let (status, said) = says(&rig, &rig.token, &one.0, body).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    // Its agent answers them, told that nothing it says passes the step.
    let answered = rig
        .event("channel.message", |event| {
            event.seq > mark && event.data["body"].as_str().is_some_and(|body| body.contains("still waits"))
        })
        .await;
    assert!(answered.data["body"].as_str().unwrap().contains("**Spec**"), "{}", answered.data);
    let turns = rig.read("/api/agents/scribe/turns").await.to_string();
    assert!(turns.contains("Not yet: it has no prices.") && turns.contains("waits for a person"), "{turns}");
    stood(&rig, &run, &one).await;
}

#[tokio::test]
async fn an_agents_words_on_a_gate_do_not_open_it() {
    let rig = rig("gates-agent").await;
    shop(&rig, "writer").await;
    step(&rig, spec()).await;
    let run = started(&rig, "brief", "guided").await;
    let one = gate(&rig, 1).await;
    let scribe = token_of(&rig, "scribe");
    let (status, said) = says(&rig, &scribe, &one.0, json!({ "block": one.1, "choice": "Approve" })).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{said}");
    let body = json!({ "block": one.1, "comment": "I am done, it reads well." });
    let (status, said) = says(&rig, &scribe, &one.0, body).await;
    assert_eq!(status, StatusCode::OK, "an agent may reply under any question: {said}");
    stood(&rig, &run, &one).await;
}

#[tokio::test]
async fn a_step_whose_rounds_ran_out_does_not_pass_on_words_said_under_what_it_asks() {
    let rig = rig("gates-out").await;
    shop(&rig, "talker").await;
    let mut row = spec();
    row["rounds"] = json!(1);
    step(&rig, row).await;
    let run = started(&rig, "brief", "autopilot").await;
    let one = gate(&rig, 1).await;
    assert!(one.2.contains("did not pass its checks"), "{}", one.2);
    let (status, said) =
        says(&rig, &rig.token, &one.0, json!({ "block": one.1, "comment": "Why did it fail?" })).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    stood(&rig, &run, &one).await;
}

#[tokio::test]
async fn a_press_on_another_message_whose_block_has_the_gates_name_does_not_open_it_whoever_presses() {
    let rig = rig("gates-named").await;
    shop(&rig, "writer").await;
    step(&rig, spec()).await;
    let run = started(&rig, "brief", "guided").await;
    let one = gate(&rig, 1).await;
    let scribe = token_of(&rig, "scribe");
    rig.send(&format!("/api/channels/{TALK}/members"), json!({ "actor": "agent:scribe" })).await;
    for (who, token) in [("agents", &scribe), ("people", &rig.token)] {
        let asked = format!("Shall I go on?\n\n```decide\nApprove | Stop\nname: {}\nwho: {who}\n```", one.1);
        let path = format!("/api/channels/{TALK}/messages");
        let (status, posted) =
            rig.call(Method::POST, &path, Some(&scribe), Some(json!({ "body": asked }))).await;
        assert_eq!(status, StatusCode::OK, "{posted}");
        let own = posted["id"].as_str().unwrap().to_string();
        let (status, said) = says(&rig, token, &own, json!({ "block": one.1, "choice": "Approve" })).await;
        assert_eq!(status, StatusCode::OK, "{said}");
    }
    stood(&rig, &run, &one).await;
}

#[tokio::test]
async fn an_agent_has_more_people_asked_and_never_fewer_and_one_a_person_gave_it_has_fewer_too() {
    let rig = rig("gates-less").await;
    shop(&rig, "writer").await;
    let (status, set) = mode(&rig, &rig.token, "guided").await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let mut row = spec();
    row["asks"] = json!("publish");
    let row = step(&rig, row).await;
    let scribe = token_of(&rig, "scribe");

    // Fewer: the mode, the gate, what the step asks, a step made with its gate off, and either row taken away.
    for less in ["autopilot", "agent", "direct"] {
        refused(mode(&rig, &scribe, less).await, less);
    }
    refused(change(&rig, &scribe, &row, json!({ "gate": false })).await, "the gate off");
    refused(change(&rig, &scribe, &row, json!({ "asks": null })).await, "what it asks cleared");
    let path = "/api/collections/shop/steps/records";
    let ungated = json!({ "fields": { "title": "Quiet", "order": 2, "gate": false } });
    refused(
        rig.call(Method::POST, path, Some(&scribe), Some(ungated)).await,
        "a step made with its gate off",
    );
    let path = format!("/api/records/{row}");
    refused(rig.call(Method::DELETE, &path, Some(&scribe), None).await, "a step that asks taken away");
    let modes = rig.read("/api/collections/shop/run-mode/records").await;
    let set = modes["records"][0]["id"].as_str().unwrap_or_else(|| panic!("{modes}")).to_string();
    refused(change(&rig, &scribe, &set, json!({ "mode": null })).await, "the mode cleared");
    let path = format!("/api/records/{set}");
    refused(rig.call(Method::DELETE, &path, Some(&scribe), None).await, "the mode's row taken away");

    // A row of its own beside the project's, and a process it hands Autopilot: a person is asked all the same.
    let beside = json!({ "fields": { "title": "How its work is run", "mode": "autopilot" } });
    let path = "/api/collections/shop/run-mode/records";
    let (status, made) = rig.call(Method::POST, path, Some(&scribe), Some(beside)).await;
    assert_eq!(status, StatusCode::OK, "{made}");
    assert_eq!(rig.read("/api/projects/shop/run-mode").await["mode"], "guided");
    let run = started(&rig, "brief", "autopilot").await;
    stood(&rig, &run, &gate(&rig, 1).await).await;

    // More is open to it: another thing asked before, and the project put under Guided again.
    let (status, set) = change(&rig, &scribe, &row, json!({ "asks": "delete", "gate": true })).await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let (status, set) = mode(&rig, &rig.token, "autopilot").await;
    assert_eq!(status, StatusCode::OK, "whoever is a person holds it: {set}");
    let (status, set) = mode(&rig, &scribe, "guided").await;
    assert_eq!(status, StatusCode::OK, "{set}");

    // And one a person gave it by name.
    let mut holds = kernel::principal::AGENT_SCOPES.to_vec();
    holds.push(kernel::principal::GATES_WRITE);
    rig.send(
        "/api/agents",
        json!({ "name": "lead", "adapter": "writer", "project": "shop", "scopes": holds }),
    )
    .await;
    let (status, set) = mode(&rig, &token_of(&rig, "lead"), "autopilot").await;
    assert_eq!(status, StatusCode::OK, "{set}");
}

#[tokio::test]
async fn in_a_fleets_project_its_architect_opens_no_gate_and_has_none_taken_off() {
    let rig = rig("gates-fleet").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": true })).await;
    rig.send("/api/channels", json!({ "name": TALK, "project": "shop" })).await;
    rig.send("/api/agents", json!({ "name": "scribe", "adapter": "writer", "project": "shop" })).await;
    let with = json!({ "blueprint": "std/guided", "project": "shop", "key": "empty", "params": params("autopilot"), "wait": true });
    rig.send("/api/apply", with).await;
    let architect = token_of(&rig, "shop-architect-1");
    let (status, set) = mode(&rig, &rig.token, "guided").await;
    assert_eq!(status, StatusCode::OK, "{set}");
    let row = step(&rig, spec()).await;
    refused(change(&rig, &architect, &row, json!({ "gate": false })).await, "the gate off");
    refused(mode(&rig, &architect, "autopilot").await, "the mode");
    let run = begun(&rig).await;
    let one = gate(&rig, 1).await;
    assert_eq!(gates(&rig).await.len(), 1);
    stood(&rig, &run, &one).await;
}

#[tokio::test]
async fn a_file_that_was_there_before_the_step_was_worked_passes_no_check_with_no_work_done() {
    let rig = rig("gates-stale").await;
    // Its agent writes nothing; `spec.md` is in the project already, from before.
    shop(&rig, "talker").await;
    let before = json!({ "path": "spec.md", "content": "# Last month's spec\n" });
    let (status, put) =
        rig.call(Method::PUT, "/api/projects/shop/file", Some(&rig.token), Some(before)).await;
    assert_eq!(status, StatusCode::OK, "{put}");
    let mut row = spec();
    row["rounds"] = json!(1);
    step(&rig, row).await;
    let run = started(&rig, "brief", "autopilot").await;
    let one = gate(&rig, 1).await;
    assert!(one.2.contains("`spec.md` was not changed"), "{}", one.2);
    stood(&rig, &run, &one).await;
}
