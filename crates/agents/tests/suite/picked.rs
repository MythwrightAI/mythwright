//! Who a step's work goes to by role (card 870, A2): a run of no project asks
//! agents of no project, and a project's only where it is named; and an
//! agent the asker may not ask (it holds what they do not) is passed over
//! and the next chosen, those passed over said where nobody is left.

use agents::SlotSpec;
use kernel::Principal;
use runner::{Apply, RunStatus, StepStatus};
use serde_json::{Value, json};

use crate::plan::{plan, tolerated};
use crate::{Rig, ada, soon};

/// A tutor called `name`, of `project` or of none, holding `scopes`.
async fn tutor(rig: &Rig, name: &str, project: Option<&str>, scopes: &[&str]) {
    let spec = SlotSpec {
        name: name.into(),
        adapter: Some("fake".into()),
        project: project.map(str::to_string),
        role: Some("tutor".into()),
        scopes: Some(scopes.iter().map(|scope| scope.to_string()).collect()),
        ..SlotSpec::default()
    };
    rig.agents.ensure(spec, &ada()).await.unwrap();
}

/// The step `ask` of a run of `project` (none for no project), as `by`, asking a tutor or the agent named: what it
/// came to, its error where it failed.
async fn asked(
    rig: &Rig,
    project: Option<&str>,
    by: Principal,
    named: &str,
) -> (StepStatus, Value, Option<String>) {
    let task =
        json!({ "prompt": "Make it.", "role": "tutor", "slot": named, "if_available": "${params.optional}" });
    let ask = plan("ask-tutor", &["optional"], vec![tolerated("ask", "agent.task", task)], json!({}));
    let name = ask.named();
    rig.planned.add(ask);
    let params = kernel::fields(json!({ "optional": named.is_empty() }));
    let request = Apply { params, project: project.map(str::to_string), ..Apply::new(name, by) };
    let applied = rig.engine.apply(request).await.unwrap();
    let run = soon("the run", rig.engine.wait_run(applied.run.as_ref().unwrap())).await.unwrap();
    assert_eq!(run.status, RunStatus::Ok, "{run:?}");
    let step = run.steps.iter().find(|step| step.step == "ask").unwrap();
    (step.status, step.output.clone(), step.error.clone())
}

#[tokio::test]
async fn a_run_of_no_project_asks_a_role_of_agents_of_no_project_and_a_projects_agent_only_by_name() {
    let rig = Rig::new().await;
    rig.studio.projects.create("Shop", None, &ada()).await.unwrap();
    tutor(&rig, "shop-tutor", Some("shop"), &[]).await;
    // With a tutor of the project's alone, a run of no project finds nobody.
    let (_, nobody, _) = asked(&rig, None, ada(), "").await;
    assert_eq!(nobody["available"], false, "{nobody}");
    assert!(nobody.get("passed").is_none(), "nobody was passed over: {nobody}");
    // A run of the project asks its own as before.
    rig.fake.will_say("Made in the shop.");
    let (_, own, _) = asked(&rig, Some("shop"), ada(), "").await;
    assert_eq!(own["slot"], "shop-tutor", "{own}");
    // A tutor of the factory's answers a run of no project, and not a project's, which still has its own first.
    tutor(&rig, "factory-tutor", None, &[]).await;
    rig.fake.will_say("Made for the factory.");
    let (_, factory, _) = asked(&rig, None, ada(), "").await;
    assert_eq!(factory["slot"], "factory-tutor", "{factory}");
    rig.fake.will_say("Made in the shop again.");
    let (_, own, _) = asked(&rig, Some("shop"), ada(), "").await;
    assert_eq!(own["slot"], "shop-tutor", "{own}");
    // Named, a project's agent is asked by a run of no project.
    rig.fake.will_say("Asked by name.");
    let (_, named, _) = asked(&rig, None, ada(), "shop-tutor").await;
    assert_eq!(named["slot"], "shop-tutor", "{named}");
}

#[tokio::test]
async fn an_agent_holding_what_the_asker_does_not_is_passed_over_for_the_next_and_said_where_nobody_is_left()
{
    let rig = Rig::new().await;
    // Whoever asks holds what giving an agent work takes, and nothing of the board.
    let bea = Principal {
        id: "bea".into(),
        name: "Bea".into(),
        scopes: ["blueprints", "agents", "records"].map(str::to_string).to_vec(),
        ..ada()
    };
    // The one with nothing in hand first would be `board-tutor`; it holds the board, which Bea does not.
    tutor(&rig, "board-tutor", None, &["board"]).await;
    let (status, output, _) = asked(&rig, None, bea.clone(), "").await;
    assert_eq!(status, StepStatus::Ok);
    assert_eq!(output["available"], false, "{output}");
    assert_eq!(
        output["passed"],
        json!([{ "agent": "board-tutor", "holds": "board", "why": "`board-tutor` holds `board`, which Bea does not" }])
    );
    tutor(&rig, "plain-tutor", None, &["records"]).await;
    rig.fake.will_say("Made.");
    let (_, output, _) = asked(&rig, None, bea.clone(), "").await;
    assert_eq!(output["slot"], "plain-tutor", "the next one is asked: {output}");
    // Named, it is not passed over: the step fails as it did, with why.
    let (status, _, error) = asked(&rig, None, bea, "board-tutor").await;
    assert_eq!(status, StepStatus::Failed);
    assert!(error.unwrap_or_default().contains("holds `board`"));
    // Whoever holds everything asks it as before.
    rig.fake.will_say("Made by the board's.");
    let (_, output, _) = asked(&rig, None, ada(), "board-tutor").await;
    assert_eq!(output["slot"], "board-tutor", "{output}");
}
