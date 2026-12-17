//! An answer from another side names the operation it answers
//! (`replies_to`), and a wait that names that operation beside its topic
//! is handed it: said before the wait began or after, in its project's
//! journal or the factory's, over a stop and over a try begun again. An
//! older event that fits the topic and names another operation is never
//! taken for it, and nothing outside the wait's reach or of another topic
//! answers it.

use reqwest::Method;
use serde_json::{Value, json};

use crate::Rig;
use crate::apart::rig;

/// Begins an operation, hands it over (`pay.asked`), waits for `s.go`,
/// and only then waits for its answer, which may have come meanwhile.
const LATE: &str = r#"
blueprint: late
steps:
  begin: { do: operation.begin }
  ask: { do: emit, with: { topic: pay.asked, operation: "${steps.begin.out.operation}" } }
  hold: { do: wait, with: { event: s.go } }
  paid: { do: wait, with: { event: pay.done, replies_to: "${steps.begin.out.operation}" } }
  heard: { do: emit, with: { topic: pay.heard, amount: "${steps.paid.out.event.data.amount}" } }
"#;

/// Asks with its own wait, which names its own operation in what it says.
const OWN: &str = r#"
blueprint: own
steps:
  paid:
    do: wait
    timeout: 300ms
    retry: { max: 8, backoff: 10ms }
    with: { event: pay.done, replies_to: own, say: { topic: pay.asked } }
  heard: { do: emit, with: { topic: pay.heard, amount: "${steps.paid.out.event.data.amount}", attempt: "${steps.paid.out.attempt}" } }
"#;

/// A project with a journal of its own, `shop`, in a factory of its own.
async fn shop(label: &str) -> Rig {
    let (rig, _) = rig(label).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig
}

async fn apply(rig: &Rig, source: &str) -> String {
    let applied = rig.send("/api/apply", json!({ "source": source, "project": "shop" })).await;
    applied["instance"].as_str().unwrap().to_string()
}

/// The operation the run of `instance` handed over.
async fn asked(rig: &Rig, instance: &str, after: u64) -> Value {
    let asked = rig
        .event("pay.asked", |event| event.seq > after && event.source.instance.as_deref() == Some(instance))
        .await;
    asked.data.clone()
}

/// Says the answer to `operation`, with `amount`, as whoever holds the
/// usual key: in the factory's journal, or in `project`'s where named.
async fn answer(rig: &Rig, operation: &Value, amount: u64, project: Option<&str>) {
    let mut data = json!({ "replies_to": operation, "amount": amount });
    if let Some(project) = project {
        data["project"] = json!(project);
    }
    rig.send("/api/emit/pay.done", data).await;
}

/// Lets the runs of `instances` on, once each is waiting for it: said before a run's wait has its place, it would
/// not be heard.
async fn go(rig: &Rig, instances: &[&str]) {
    for instance in instances {
        rig.event("step.waiting", |event| {
            event.data["event"] == "s.go" && event.source.instance.as_deref() == Some(*instance)
        })
        .await;
    }
    rig.send("/api/emit/s.go", json!({ "project": "shop" })).await;
}

/// What the run of `instance` was handed, as it said it.
async fn heard(rig: &Rig, instance: &str) -> Value {
    rig.event("pay.heard", |event| event.source.instance.as_deref() == Some(instance)).await.data.clone()
}

#[tokio::test]
async fn an_answer_said_before_the_wait_began_is_handed_to_it() {
    let rig = shop("answered-early").await;
    let mark = rig.mark();
    let late = apply(&rig, LATE).await;
    let operation = asked(&rig, &late, mark).await["operation"].clone();
    assert!(operation.as_str().is_some_and(|id| id.starts_with("op_")), "{operation}");
    answer(&rig, &operation, 5, None).await;
    go(&rig, &[&late]).await;
    assert_eq!(heard(&rig, &late).await["amount"], json!(5));
}

#[tokio::test]
async fn an_older_event_of_the_topic_for_another_operation_is_never_taken_for_the_answer() {
    let rig = shop("answered-older").await;
    let factory = rig.node().app.journal.clone();
    let source = kernel::Source::actor("user:ada");
    for n in 0..1_100 {
        factory.emit("noise.said", source.clone(), json!({ "n": n })).await.unwrap();
    }
    // The payment of another day, which fits the topic and names another operation.
    factory.emit("pay.done", source, json!({ "replies_to": "op_another", "amount": 1 })).await.unwrap();
    let mark = rig.mark();
    let late = apply(&rig, LATE).await;
    let operation = asked(&rig, &late, mark).await["operation"].clone();
    go(&rig, &[&late]).await;
    answer(&rig, &operation, 5, Some("shop")).await;
    assert_eq!(heard(&rig, &late).await["amount"], json!(5));
}

#[tokio::test]
async fn two_operations_of_one_run_answered_before_either_wait_are_each_handed_their_own() {
    let rig = shop("answered-two").await;
    let two = r#"
blueprint: two
steps:
  first: { do: operation.begin }
  second: { do: operation.begin }
  ask: { do: emit, with: { topic: pay.asked, first: "${steps.first.out.operation}", second: "${steps.second.out.operation}" } }
  hold: { do: wait, with: { event: s.go } }
  one: { do: wait, with: { event: pay.done, replies_to: "${steps.first.out.operation}" } }
  other: { do: wait, with: { event: pay.done, replies_to: "${steps.second.out.operation}" } }
  heard: { do: emit, with: { topic: pay.heard, one: "${steps.one.out.event.data.amount}", other: "${steps.other.out.event.data.amount}" } }
"#;
    let mark = rig.mark();
    let run = apply(&rig, two).await;
    let said = asked(&rig, &run, mark).await;
    answer(&rig, &said["second"], 2, Some("shop")).await;
    answer(&rig, &said["first"], 1, None).await;
    go(&rig, &[&run]).await;
    let heard = heard(&rig, &run).await;
    assert_eq!((heard["one"].clone(), heard["other"].clone()), (json!(1), json!(2)), "{heard}");
}

#[tokio::test]
async fn an_answer_said_before_a_stop_is_handed_to_the_wait_taken_up_after_it() {
    let (mut rig, _) = rig("answered-stopped").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let mark = rig.mark();
    let late = apply(&rig, LATE).await;
    let operation = asked(&rig, &late, mark).await["operation"].clone();
    answer(&rig, &operation, 5, Some("shop")).await;
    rig.restart().await;
    go(&rig, &[&late]).await;
    assert_eq!(heard(&rig, &late).await["amount"], json!(5));
}

#[tokio::test]
async fn a_wait_tried_again_after_its_limit_keeps_its_operation_and_takes_an_answer_to_its_first_try() {
    let rig = shop("answered-again").await;
    let mark = rig.mark();
    let own = apply(&rig, OWN).await;
    let first = asked(&rig, &own, mark).await;
    let second = rig
        .event("pay.asked", |event| {
            event.seq > mark
                && event.source.instance.as_deref() == Some(own.as_str())
                && event.data["attempt"] != json!(1)
        })
        .await;
    assert_eq!(first["attempt"], json!(1), "{first}");
    assert_eq!(second.data["operation"], first["operation"], "every try names the same operation");
    let mut data = json!({ "replies_to": first["operation"], "amount": 7, "attempt": 1 });
    data["project"] = json!("shop");
    rig.send("/api/emit/pay.done", data).await;
    let heard = heard(&rig, &own).await;
    assert_eq!((heard["amount"].clone(), heard["attempt"].clone()), (json!(7), json!(1)), "{heard}");
}

#[tokio::test]
async fn an_answer_in_another_projects_journal_is_not_handed_to_a_wait_of_its_own_project() {
    let rig = shop("answered-yard").await;
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
    let mark = rig.mark();
    let late = apply(&rig, LATE).await;
    let operation = asked(&rig, &late, mark).await["operation"].clone();
    answer(&rig, &operation, 1, Some("yard")).await;
    go(&rig, &[&late]).await;
    answer(&rig, &operation, 5, Some("shop")).await;
    assert_eq!(heard(&rig, &late).await["amount"], json!(5));
}

#[tokio::test]
async fn an_event_of_another_topic_that_names_the_operation_answers_nothing() {
    let rig = shop("answered-topic").await;
    let other = crate::outside::key(&rig, &["emit:build.done"]).await;
    let mark = rig.mark();
    let late = apply(&rig, LATE).await;
    let operation = asked(&rig, &late, mark).await["operation"].clone();
    let body = json!({ "replies_to": operation, "amount": 1, "project": "shop" });
    let (status, said) =
        rig.call(Method::POST, "/api/emit/build.done", Some(&other), Some(body.clone())).await;
    assert!(status.is_success(), "{said}");
    let (status, refused) = rig.call(Method::POST, "/api/emit/pay.done", Some(&other), Some(body)).await;
    assert!(!status.is_success(), "a key for another topic cannot say the answer's: {refused}");
    go(&rig, &[&late]).await;
    answer(&rig, &operation, 5, Some("shop")).await;
    assert_eq!(heard(&rig, &late).await["amount"], json!(5));
}

#[tokio::test]
async fn an_answer_let_go_of_for_its_age_is_said_expired_and_one_forgotten_takes_its_row() {
    let rig = shop("answered-gone").await;
    let mark = rig.mark();
    let late = apply(&rig, LATE).await;
    let operation = asked(&rig, &late, mark).await["operation"].clone();
    answer(&rig, &operation, 5, None).await;
    let factory = rig.node().app.journal.clone();
    let id = operation.as_str().unwrap();
    assert_eq!(factory.replies(id, u64::MAX).await.unwrap().len(), 1);
    // Let go of for its age: the row stays, said gone, and the wait says the answer expired.
    factory.prune_events(i64::MAX, 0).await.unwrap();
    let rows = factory.replies(id, u64::MAX).await.unwrap();
    assert!(rows.len() == 1 && rows[0].gone.is_some(), "{rows:?}");
    go(&rig, &[&late]).await;
    let paid = rig.event("step.finished", |event| event.source.step.as_deref() == Some("paid")).await;
    let run = rig.read(&format!("/api/runs/{}", paid.source.run.clone().unwrap())).await;
    assert!(run.to_string().contains("\"expired\":true"), "the wait says its answer expired: {run}");
    // Forgotten for what it said: the row goes with the event.
    let other = json!({ "replies_to": "op_forgotten", "amount": 3, "order": "o-9" });
    factory.emit("pay.done", kernel::Source::actor("user:ada"), other).await.unwrap();
    assert_eq!(factory.replies("op_forgotten", u64::MAX).await.unwrap().len(), 1);
    factory.forget_events("pay.done", "order", "o-9").await.unwrap();
    assert!(factory.replies("op_forgotten", u64::MAX).await.unwrap().is_empty());
}

#[tokio::test]
async fn an_event_said_as_an_operation_begins_carries_its_id_and_an_answer_said_before_its_run_waits_is_handed_to_it()
 {
    let rig = shop("answered-held").await;
    let order = r#"
blueprint: order
on:
  placed:
    event: order.placed
    steps:
      hold: { do: wait, with: { event: s.go } }
      paid: { do: wait, with: { event: pay.done, replies_to: "${event.data.operation}" } }
      heard: { do: emit, with: { topic: pay.heard, amount: "${steps.paid.out.event.data.amount}" } }
"#;
    let applied = rig.send("/api/apply", json!({ "source": order, "project": "shop", "wait": true })).await;
    let instance = applied["instance"].as_str().unwrap().to_string();
    let placed =
        rig.send("/api/emit/order.placed?operation=new", json!({ "id": "O-1", "project": "shop" })).await;
    let operation = placed["operation"].clone();
    assert!(operation.as_str().is_some_and(|id| id.starts_with("op_")), "{placed}");
    // Paid before the order's run has come to its wait, in the factory's journal.
    answer(&rig, &operation, 5, None).await;
    go(&rig, &[&instance]).await;
    assert_eq!(heard(&rig, &instance).await["amount"], json!(5));
}

#[tokio::test]
async fn answers_said_while_many_waits_look_are_each_handed_once_to_their_own() {
    let rig = shop("answered-meanwhile").await;
    let mut runs = Vec::new();
    for n in 0..12 {
        let mark = rig.mark();
        let applying = json!({ "source": LATE, "project": "shop", "key": format!("late-{n}") });
        let late = rig.send("/api/apply", applying).await["instance"].as_str().unwrap().to_string();
        let operation = asked(&rig, &late, mark).await["operation"].clone();
        runs.push((late, operation));
    }
    let waiting: Vec<&str> = runs.iter().map(|(late, _)| late.as_str()).collect();
    go(&rig, &waiting).await;
    for (n, (_, operation)) in runs.iter().enumerate() {
        answer(&rig, operation, n as u64, if n % 2 == 0 { None } else { Some("shop") }).await;
    }
    for (n, (late, _)) in runs.iter().enumerate() {
        assert_eq!(heard(&rig, late).await["amount"], json!(n), "run {n}");
    }
    let said = rig.said(journal::EventQuery { topics: "pay.heard".into(), ..Default::default() }).await;
    assert_eq!(said.len(), 12, "each was handed once");
}

#[tokio::test]
async fn of_two_answers_in_two_journals_the_one_settled_on_is_kept_over_a_restart() {
    // A clock that stands still: the two answers are said at the same moment, each in its own journal.
    let clock = kernel::ManualClock::new();
    let kept = clock.clone();
    let rig =
        Rig::with("answered-tied", move |config, _| config.clock = Some(std::sync::Arc::new(kept))).await;
    let mut rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let mark = rig.mark();
    let late = apply(&rig, LATE).await;
    let operation = asked(&rig, &late, mark).await["operation"].clone();
    answer(&rig, &operation, 1, None).await;
    answer(&rig, &operation, 2, Some("shop")).await;
    go(&rig, &[&late]).await;
    let first = heard(&rig, &late).await["amount"].clone();
    assert!(first == json!(1) || first == json!(2), "{first}");
    rig.restart().await;
    let said = rig.said(journal::EventQuery { topics: "pay.heard".into(), ..Default::default() }).await;
    assert_eq!(said.len(), 1, "settled once, and not again after the restart");
    assert_eq!(said[0].data["amount"], first);
    let both = rig.said(journal::EventQuery { topics: "pay.done".into(), ..Default::default() }).await;
    assert_eq!(both[0].ts, both[1].ts, "the two answers were said at the same moment");
}
