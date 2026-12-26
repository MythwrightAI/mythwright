//! What an agent left on its program's default runs on (card 1280): the
//! model its program said it used, on any turn it takes, and not only one
//! that answers in a channel; nothing where neither its program nor its
//! package's list has named one, which the client says in plain words.
//!
//! Unix's alone: the stand-in for a package's program is a file of a Unix
//! shell, made a program by its mode.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;

use serde_json::{Value, json};

use crate::Rig;

/// A package whose program says which model it is using as it starts, and answers nothing; with no list of models,
/// so that nothing names its default but what it says.
pub(crate) fn package(rig: &Rig) -> String {
    let program = rig.dir.join("quiet");
    let script = r#"#!/bin/sh
cat > /dev/null
printf '{"kind":"start","model":"maker-quill-7"}\n'
printf '{"kind":"end","text":""}\n'
"#;
    std::fs::write(&program, script).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!(
        r#"
extension: quiet
title: Quiet
description: Not a real agent: it says which model it is using, and nothing else.
agent:
  program: {program}
  input: ${{ turn.prompt }}
  output:
    - when: ${{ event.kind == "start" }}
      model: ${{ event.model }}
    - when: ${{ event.kind == "end" }}
      reply: ${{ event.text }}
"#,
        program = program.display()
    )
}

#[tokio::test]
async fn an_agent_left_on_its_programs_default_runs_on_the_model_its_program_reported_on_a_turn_that_said_nothing()
 {
    let rig = Rig::new().await;
    rig.send("/api/packages", json!({ "source": package(&rig) })).await;
    rig.send("/api/channels", json!({ "name": "general" })).await;
    let (status, why) = rig.post("/api/agents", json!({"name":"hush","adapter":"quiet"})).await;
    assert_eq!(status, reqwest::StatusCode::BAD_REQUEST, "{why}");
    assert!(why.to_string().contains("--model"));
    rig.send(
        "/api/channels/general/agents",
        json!({ "name": "hush", "adapter": "quiet","model":"maker-quill-7" }),
    )
    .await;
    let model_of = async || {
        let agents = rig.read("/api/agents").await;
        let agent =
            agents["agents"].as_array().unwrap().iter().find(|a| a["name"] == "hush").unwrap().clone();
        agent["model_reported"].clone()
    };
    // Nothing names its model yet: its program has taken no turn, and its package lists none.
    assert_eq!(model_of().await, Value::Null);

    // A turn it answers with nothing said in the channel: what its program said it used is what it runs on.
    rig.send("/api/channels/general/messages", json!({ "body": "@hush are you there?" })).await;
    rig.event("agent.turn.finished", |event| event.data["slot"] == "hush").await;
    assert_eq!(model_of().await, "maker-quill-7");

    // And it is known after a restart, without asking its program anything.
    let mut rig = rig;
    rig.restart().await;
    let agents = rig.read("/api/agents").await;
    let hush = agents["agents"].as_array().unwrap().iter().find(|a| a["name"] == "hush").unwrap();
    assert_eq!(hush["model_name"], "maker-quill-7");
}
