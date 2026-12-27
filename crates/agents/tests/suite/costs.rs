//! What a turn costs on a card when the program reports the conversation's running total.

use crate::{Rig, ada};
use agents::{TurnInfo, TurnRequest};
use serde_json::json;

async fn rig(field: &str) -> Rig {
    configured(field, false).await
}

async fn configured(field: &str, switch: bool) -> Rig {
    let rig = Rig::new().await;
    // The stand-in repeats the JSON answer handed to it. One test holds
    // the program until the daemon has stopped, then takes up its files.
    // A retry marker makes the next invocation report a limit once.
    let tried = rig.dir.join("tried");
    let limit = json!({"text":"limit reached","failed":true,"cost":1.5,"session":"s","read":7,"wrote":3});
    let args = json!([
        "append",
        rig.dir.join("asked"),
        "asked",
        "held",
        rig.dir.join("hold"),
        "builder",
        "there",
        tried,
        "(",
        "cat",
        ")",
        "there",
        rig.dir.join("retry"),
        "(",
        "swallow",
        "write",
        tried,
        "once",
        "say",
        json!({"text":"First try"}).to_string(),
        "say",
        limit.to_string(),
        ")",
        "cat"
    ]);
    let retry = if switch { "" } else { "  retry:\n    renewal: [\"limit reached\"]" };
    let manifest = format!(
        r#"
extension: standin
agent:
{retry}
  signin:
    key: STANDIN_KEY
    limit:
      when: ${{ matches(error, "limit reached") }}
      for: 1h
  program: {}
  models:
    list:
      - {{ id: quick, default: true }}
  args:
    - {args}
  input: ${{ turn.prompt }}
  output:
    - answer: ${{ event.text }}
      session: ${{ event.session }}
      failed: ${{ event.failed == true }}
      error: ${{ event.text }}
      input_tokens: ${{ event.read }}
      output_tokens: ${{ event.wrote }}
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
        prompt: json!({"text":"answer","session":"s","cost":cost,"failed":failed,"read":5,"wrote":2})
            .to_string(),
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
    replay(false).await;
}

#[tokio::test]
async fn a_failed_turn_read_again_charges_the_same_increase() {
    replay(true).await;
}

async fn replay(failed: bool) {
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
    let id = rig.agents.enqueue(request(Some(2.0), failed)).await.unwrap();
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
    assert_eq!(read.status, if failed { "failed" } else { "done" });
    assert_eq!((read.restarts, read.cost_usd), (1, 0.75));
    assert_eq!(std::fs::read_to_string(asked).unwrap().lines().count(), 2);
}

#[tokio::test]
async fn the_failed_turn_pays_its_own_share() {
    let rig = rig("cost_total_usd").await;
    turn(&rig, Some(1.25)).await;
    let mut ask = request(Some(1.5), true);
    ask.prompt =
        json!({"text":"error","failed":true,"session":"different","cost":1.5,"read":5,"wrote":2}).to_string();
    let id = rig.agents.enqueue(ask).await.unwrap();
    let failed = rig.agents.wait(&id).await.unwrap();
    assert_eq!(failed.status, "failed");
    assert_eq!(
        (failed.cost_said, failed.cost_usd, failed.input_tokens, failed.output_tokens),
        (true, 0.25, 5, 2)
    );
    let kept = rig.journal.kv_get("agent.session", "builder/lane:shop-1").await.unwrap().unwrap();
    assert_eq!(kept["session"], "s");
    let event = &rig.turns_finished(2).await[1].data;
    assert_eq!(event["cost_usd"], 0.25);
    assert_eq!(card_spent(&rig).await["cost_usd"], 1.5);
    assert_eq!(event["input_tokens"], 5);
    assert_eq!(event["output_tokens"], 2);
    assert_eq!(rig.agents.spent_on("builder", "shop-1").await.unwrap(), (2, 1.5));
    let measured = rig
        .journal
        .query_metrics(journal::MetricQuery { name: "agent.cost_usd".into(), ..Default::default() })
        .await
        .unwrap();
    assert_eq!(measured[0].total.sum, 1.5);
    assert_eq!(turn(&rig, Some(2.0)).await.cost_usd, 0.5);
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

async fn card_spent(rig: &Rig) -> serde_json::Value {
    let turns = rig.agents.card_turns("shop-1", &ada()).await.unwrap();
    let rounds = deciding::spent::rounds(&[], &[], turns);
    deciding::spent::laid("shop-1", &rounds, &[])["spent"].clone()
}

async fn fail(rig: &Rig, cost: Option<f64>) -> TurnInfo {
    let id = rig.agents.enqueue(request(cost, true)).await.unwrap();
    let row = rig.agents.wait(&id).await.unwrap();
    assert_eq!(row.status, "failed");
    row
}

#[tokio::test]
async fn a_first_failure_counts_without_adopting_its_session() {
    let rig = rig("cost_total_usd").await;
    fail(&rig, Some(1.25)).await;
    assert!(rig.journal.kv_get("agent.session", "builder/lane:shop-1").await.unwrap().is_none());
    assert_eq!(card_spent(&rig).await["cost_usd"], 1.25);
}

#[tokio::test]
async fn failed_turns_alone_reach_the_limit() {
    let rig = rig("cost_total_usd").await;
    let member = studio::board::Membered {
        actor: "agent:builder".into(),
        name: "builder".into(),
        taken: false,
        set: json!({"cost":2.5}).as_object().unwrap().clone(),
    };
    rig.studio.board.set_members("shop-1", member, &ada()).await.unwrap();
    for _ in 0..2 {
        fail(&rig, Some(1.25)).await;
    }
    let why = rig.agents.enqueue(request(None, false)).await.unwrap_err();
    assert!(why.message.contains("cost $2.50"), "{}", why.message);
}

#[tokio::test]
async fn a_failure_without_a_figure_differs_from_reported_zero() {
    let rig = rig("cost_usd").await;
    let mut ask = request(None, false);
    ask.prompt = "no JSON output".into();
    let id = rig.agents.enqueue(ask).await.unwrap();
    let row = rig.agents.wait(&id).await.unwrap();
    assert_eq!(row.status, "failed");
    assert!(!row.cost_said);
    assert!(rig.turns_finished(1).await[0].data.get("cost_usd").is_none());
    assert!(fail(&rig, Some(0.0)).await.cost_said);
    assert_eq!(card_spent(&rig).await["cost_unsaid"], 1);
    let measured = rig
        .journal
        .query_metrics(journal::MetricQuery { name: "agent.cost_usd".into(), ..Default::default() })
        .await
        .unwrap();
    assert_eq!((measured[0].total.count, measured[0].total.sum), (1, 0.0));
}

#[tokio::test]
async fn a_consult_without_a_choice_pays_its_share() {
    let rig = rig("cost_total_usd").await;
    for (text, total, status, cost) in
        [("unsure", 1.25, "failed", 1.25), ("DECISION: yes", 2.0, "done", 0.75)]
    {
        let mut ask = request(None, false);
        ask.kind = "consult".into();
        ask.options = vec!["yes".into(), "no".into()];
        ask.prompt = json!({"text":text,"session":"s","cost":total,"failed":false}).to_string();
        let id = rig.agents.enqueue(ask).await.unwrap();
        let row = rig.agents.wait(&id).await.unwrap();
        assert_eq!((row.status.as_str(), row.cost_usd), (status, cost));
    }
    assert_eq!(rig.agents.spent_on("builder", "shop-1").await.unwrap(), (2, 2.0));
}

async fn tried_twice(field: &str, switch: bool, expected: f64) {
    let rig = configured(field, switch).await;
    if switch {
        for name in ["first", "second"] {
            rig.agents
                .signin_add(
                    agents::NewSignIn {
                        name: name.into(),
                        package: "standin".into(),
                        kind: "key".into(),
                        value: Some(format!("example-{name}")),
                        folder: None,
                        at_once: Some(1),
                    },
                    &ada(),
                )
                .await
                .unwrap();
        }
        rig.agents
            .ensure(
                agents::SlotSpec {
                    name: "builder".into(),
                    signins: Some(vec!["first".into(), "second".into()]),
                    ..Default::default()
                },
                &ada(),
            )
            .await
            .unwrap();
    }
    turn(&rig, Some(1.25)).await;
    std::fs::write(rig.dir.join("retry"), "once").unwrap();
    let sleeps = rig.clock.sleep_count();
    let id = rig.agents.enqueue(request(Some(2.0), false)).await.unwrap();
    if !switch {
        crate::soon("retry", rig.clock.sleeps_started(sleeps + 1)).await;
        rig.clock.advance(std::time::Duration::from_secs(3));
    }
    let row = crate::soon("retried turn", rig.agents.wait(&id)).await.unwrap();
    assert_eq!(row.status, "done", "{:?}", row.error);
    assert_eq!(row.reply, "answer");
    assert_eq!((row.cost_usd, row.input_tokens, row.output_tokens), (expected, 12, 5));
}

#[tokio::test]
async fn two_tries_on_one_conversation_count_only_the_increase() {
    tried_twice("cost_total_usd", false, 0.75).await;
}

#[tokio::test]
async fn two_sign_ins_add_their_separate_charges() {
    tried_twice("cost_total_usd", true, 2.25).await;
}

#[tokio::test]
async fn two_per_turn_charges_add_up() {
    tried_twice("cost_usd", false, 3.5).await;
}
