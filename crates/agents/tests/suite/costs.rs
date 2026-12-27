//! What a turn costs on a card when the program reports the conversation's running total.

use crate::{Rig, ada};
use agents::{TurnInfo, TurnRequest};
use serde_json::json;

async fn rig(field: &str) -> Rig {
    let rig = Rig::new().await;
    // The stand-in repeats the JSON answer handed to it. One test holds
    // the program until the daemon has stopped, then takes up its files.
    let args =
        json!(["append", rig.dir.join("asked"), "asked", "held", rig.dir.join("hold"), "builder", "cat"]);
    let manifest = format!(
        r#"
extension: standin
agent:
  program: {}
  models:
    list:
      - {{ id: quick, default: true }}
  args:
    - {args}
  input: ${{ turn.prompt }}
  output:
    - reply: ${{ event.text }}
      session: ${{ event.session }}
      failed: ${{ event.failed == true }}
      error: ${{ event.text }}
      {field}: ${{ event.cost }}
"#,
        json!(crate::STANDIN)
    );
    rig.agents.add_extension(&manifest, &ada()).await.unwrap();
    rig.agent("builder", "standin").await;
    rig.studio.board.add("shop", "Add a cart", "", None, vec![], &ada()).await.unwrap();
    rig
}

fn request(cost: Option<f64>, failed: bool) -> TurnRequest {
    TurnRequest {
        slot: "builder".into(),
        kind: "task".into(),
        thread: "lane:shop-1".into(),
        prompt: json!({"text":"answer","session":"s","cost":cost,"failed":failed}).to_string(),
        ..Default::default()
    }
}

async fn turn(rig: &Rig, total: Option<f64>) -> TurnInfo {
    let id = rig.agents.enqueue(request(total, false)).await.unwrap();
    rig.agents.wait(&id).await.unwrap()
}

#[tokio::test]
async fn rows_events_measures_and_the_card_count_each_increase_once() {
    let rig = rig("cost_total_usd").await;
    for total in [1.25, 2.0, 2.5] {
        turn(&rig, Some(total)).await;
    }
    let turns = rig.agents.turns("builder", 3).await.unwrap();
    let rows: Vec<_> = turns.iter().map(|row| row.cost_usd).collect();
    assert_eq!(rows, [0.5, 0.75, 1.25]);
    let events = rig.turns_finished(3).await;
    let costs: Vec<_> = events.iter().map(|event| event.data["cost_usd"].as_f64().unwrap()).collect();
    assert_eq!(costs, [1.25, 0.75, 0.5]);
    assert_eq!(rig.agents.spent_on("builder", "shop-1").await.unwrap(), (3, 2.5));
    let measured = rig
        .journal
        .query_metrics(journal::MetricQuery { name: "agent.cost_usd".into(), ..Default::default() })
        .await
        .unwrap();
    assert_eq!(measured[0].total.sum, 2.5);
}

#[tokio::test]
async fn the_members_limit_stops_work_only_when_the_total_reaches_it() {
    let rig = rig("cost_total_usd").await;
    let member = studio::board::Membered {
        actor: "agent:builder".into(),
        name: "builder".into(),
        taken: false,
        set: json!({"cost":2.5}).as_object().unwrap().clone(),
    };
    rig.studio.board.set_members("shop-1", member, &ada()).await.unwrap();
    for total in [1.25, 2.0, 2.5] {
        assert_eq!(turn(&rig, Some(total)).await.status, "done");
    }
    let why = rig.agents.enqueue(request(None, false)).await.unwrap_err();
    assert!(why.message.contains("cost $2.50"), "{}", why.message);
}

#[tokio::test]
async fn the_previous_total_survives_a_restart() {
    let mut rig = rig("cost_total_usd").await;
    turn(&rig, Some(1.25)).await;
    rig.restart().await;
    assert_eq!(turn(&rig, Some(2.0)).await.cost_usd, 0.75);
    let equal = turn(&rig, Some(2.0)).await;
    assert_eq!((equal.cost_said, equal.cost_usd), (true, 0.0));
}

#[tokio::test]
async fn a_restart_between_saving_the_session_and_the_row_uses_the_total_before_this_turn() {
    let mut rig = rig("cost_total_usd").await;
    turn(&rig, Some(1.25)).await;
    rig.agents
        .ensure(
            agents::SlotSpec { name: "builder".into(), outlives: Some(true), ..Default::default() },
            &ada(),
        )
        .await
        .unwrap();
    let hold = rig.dir.join("hold");
    crate::standin::hold(&hold);
    let id = rig.agents.enqueue(request(Some(2.0), false)).await.unwrap();
    let asked = rig.dir.join("asked");
    crate::outlives::until(&rig, &asked, |file| {
        std::fs::read_to_string(file).is_ok_and(|s| s == "asked\nasked\n")
    })
    .await;
    rig.stop();
    crate::standin::pass(&hold, 1);
    let exit = crate::outlives::files(&rig, &id, "exit");
    crate::outlives::until(&rig, &exit, |file| file.exists()).await;
    // Recreate the first write with the very id whose row is still running.
    let key = "builder/lane:shop-1";
    let previous = rig.journal.kv_get("agent.session", key).await.unwrap().unwrap();
    let mut kept = previous.clone();
    let cost = work::remembered::turn_cost(&id, Some(2.0), Some(&previous), &mut kept);
    assert_eq!(cost, Some(0.75));
    rig.journal.kv_set("agent.session", key, &kept).await.unwrap();
    rig.start().await;
    let read = rig.agents.wait(&id).await.unwrap();
    assert_eq!((read.restarts, read.cost_usd), (1, 0.75));
    assert_eq!(std::fs::read_to_string(asked).unwrap().lines().count(), 2);
}

#[tokio::test]
async fn the_next_total_includes_the_failed_turns_spending() {
    let rig = rig("cost_total_usd").await;
    turn(&rig, Some(1.25)).await;
    let id = rig.agents.enqueue(request(Some(1.5), true)).await.unwrap();
    let failed = rig.agents.wait(&id).await.unwrap();
    assert_eq!(failed.status, "failed");
    assert!(!failed.cost_said);
    assert_eq!(turn(&rig, Some(2.0)).await.cost_usd, 0.75);
}

#[tokio::test]
async fn a_program_reporting_each_turns_own_cost_keeps_both_charges() {
    let rig = rig("cost_usd").await;
    for _ in 0..2 {
        assert_eq!(turn(&rig, Some(0.01)).await.cost_usd, 0.01);
    }
    assert_eq!(rig.agents.spent_on("builder", "shop-1").await.unwrap(), (2, 0.02));
}

#[tokio::test]
async fn an_unreported_turn_leaves_the_last_total_in_place() {
    let rig = rig("cost_total_usd").await;
    turn(&rig, Some(1.25)).await;
    assert!(!turn(&rig, None).await.cost_said);
    assert_eq!(turn(&rig, Some(2.0)).await.cost_usd, 0.75);
}

#[tokio::test]
async fn a_total_from_another_sign_in_is_ignored_even_when_the_session_name_is_reused() {
    let rig = rig("cost_total_usd").await;
    turn(&rig, Some(1.25)).await;
    let key = "builder/lane:shop-1";
    let mut kept = rig.journal.kv_get("agent.session", key).await.unwrap().unwrap();
    kept["signin"] = json!("other");
    rig.journal.kv_set("agent.session", key, &kept).await.unwrap();
    assert_eq!(turn(&rig, Some(2.0)).await.cost_usd, 2.0);
    assert_eq!(turn(&rig, Some(2.5)).await.cost_usd, 0.5);
}

#[tokio::test]
async fn a_program_can_report_the_session_once_and_keep_reporting_totals() {
    let rig = rig("cost_total_usd").await;
    turn(&rig, Some(1.25)).await;
    let mut next = request(Some(2.0), false);
    next.prompt = json!({"text":"done","cost":2.0,"failed":false}).to_string();
    let id = rig.agents.enqueue(next).await.unwrap();
    assert_eq!(rig.agents.wait(&id).await.unwrap().cost_usd, 0.75);
    assert_eq!(turn(&rig, Some(2.5)).await.cost_usd, 0.5);
}
