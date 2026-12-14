//! The checks a step of a guided process names (card 1420), as `std/guided-step` runs them: a check that fails
//! gives its sentence to the agent's next round, and, its rounds run out, to the person asked what to do; a team
//! with nobody to review fails `team`, and a project with no team says so.

use serde_json::json;

use crate::Rig;
use crate::guided::{gate, press, shop, started, step, writing};

/// What the agent was asked in each of its turns, in order.
async fn prompts(rig: &Rig) -> Vec<String> {
    let turns = rig.read("/api/agents/scribe/turns").await;
    let mut listed: Vec<(i64, String)> = turns["turns"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|turn| {
            (
                turn["created"].as_i64().unwrap_or_default(),
                turn["prompt"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect();
    listed.sort();
    listed.into_iter().map(|(_, prompt)| prompt).collect()
}

#[tokio::test]
async fn a_failed_checks_sentence_reaches_the_agents_next_round_and_then_the_person() {
    let rig = writing("api-guided-checked").await;
    shop(&rig).await;
    step(
        &rig,
        json!({
            "title": "Spec", "order": 1, "learn": "Write the spec.", "checks": ["sections"], "file": "spec.md",
            "sections": ["Purpose", "Users"], "rounds": 2,
        }),
    )
    .await;
    let run = started(&rig, "brief", "autopilot").await;
    let out = gate(&rig, 1).await;
    let asked = prompts(&rig).await;
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(!asked[0].contains("did not pass its checks"), "{}", asked[0]);
    for missed in ["It has no section `Purpose`", "It has no section `Users`"] {
        assert!(asked[1].contains(missed), "the second round is told: {}", asked[1]);
        assert!(out.2.contains(missed), "and so is the person: {}", out.2);
    }
    press(&rig, &out, "Stop", None).await;
    crate::guided::ended(&rig, &run).await;
}

#[tokio::test]
async fn a_project_with_no_team_fails_the_team_check_saying_so() {
    let rig = writing("api-guided-noteam").await;
    shop(&rig).await;
    step(&rig, json!({ "title": "Fleet", "order": 1, "learn": "Propose the team.", "checks": ["team"], "rounds": 1 }))
        .await;
    started(&rig, "brief", "autopilot").await;
    let out = gate(&rig, 1).await;
    assert!(out.2.contains("The project has no team to check"), "{}", out.2);
}

#[tokio::test]
async fn a_team_with_nobody_to_review_fails_the_team_check() {
    let rig = writing("api-guided-team").await;
    shop(&rig).await;
    rig.board("shop").await;
    // A fleet whose reviewers are none, as the usual one's are until somebody says how many.
    let agents = json!([
        { "title": "worker", "role": "worker", "count": 1, "adapter": "writer" },
        { "title": "reviewer", "role": "reviewer", "count": 0, "adapter": "writer" },
    ]);
    crate::fleets::fleet(&rig, json!({ "agents": agents })).await;
    step(&rig, json!({ "title": "Fleet", "order": 1, "learn": "Propose the team.", "checks": ["team"], "rounds": 1 }))
        .await;
    started(&rig, "brief", "autopilot").await;
    let out = gate(&rig, 1).await;
    assert!(out.2.contains("Nobody reviews"), "{}", out.2);
    assert!(out.2.contains("is worked by the role `reviewer`, and no agent is of it"), "{}", out.2);
}
