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
      paid: { do: wait, with: { event: pay.done, replies_to: "${event.source.operation}" } }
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

/// The step `step` of `instance` failed: what it said.
async fn failed(rig: &Rig, instance: &str, step: &str) -> String {
    let failed = rig
        .event("step.failed", |event| {
            event.source.instance.as_deref() == Some(instance) && event.source.step.as_deref() == Some(step)
        })
        .await;
    failed.data["error"].as_str().unwrap_or_default().to_string()
}

#[tokio::test]
async fn a_wait_told_to_answer_to_nothing_or_to_what_is_no_operation_is_refused_as_it_begins() {
    let rig = shop("answered-refused").await;
    // An order said with no operation: what its handler names comes to nothing, and another order's payment is there.
    let order = r#"
blueprint: order
on:
  placed:
    event: order.placed
    steps:
      paid: { do: wait, with: { event: pay.done, replies_to: "${event.source.operation}" } }
      heard: { do: emit, with: { topic: pay.heard, amount: "${steps.paid.out.event.data.amount}" } }
"#;
    let applied = rig.send("/api/apply", json!({ "source": order, "project": "shop", "wait": true })).await;
    let instance = applied["instance"].as_str().unwrap().to_string();
    rig.send("/api/emit/order.placed", json!({ "id": "O-2", "project": "shop" })).await;
    answer(&rig, &json!("op_0123456789abcdefghjkmnpqrs"), 9, Some("shop")).await;
    let said = failed(&rig, &instance, "paid").await;
    assert!(said.contains("`replies_to` names an operation") && said.contains("`null` is none"), "{said}");

    // Named as no operation is, answered to its own with nothing said, and placed after an event as well.
    let cases = [
        ("op_another", "names an operation", ""),
        ("own", "says nothing", ""),
        ("${steps.begin.out.operation}", "name one of the two", "after: 1,"),
    ];
    for (n, (named, why, after)) in cases.into_iter().enumerate() {
        let source = format!(
            "blueprint: refused-{n}\nsteps:\n  begin: {{ do: operation.begin }}\n  paid: {{ do: wait, with: {{ {after} \
             event: pay.done, replies_to: \"{named}\" }} }}\n"
        );
        let instance = apply(&rig, &source).await;
        let said = failed(&rig, &instance, "paid").await;
        assert!(said.contains(why), "{named}: {said}");
    }
    let heard = rig.said(journal::EventQuery { topics: "pay.heard".into(), ..Default::default() }).await;
    assert!(heard.is_empty(), "nothing took another order's payment: {heard:?}");
}

#[tokio::test]
async fn only_the_operation_the_factory_began_as_an_order_was_taken_in_is_its_own_whatever_its_sender_wrote()
{
    let rig = shop("answered-claimed").await;
    let order = r#"
blueprint: order
on:
  placed:
    event: order.placed
    steps:
      paid: { do: wait, with: { event: pay.done, replies_to: "${event.source.operation}" } }
      heard: { do: emit, with: { topic: pay.heard, order: "${event.data.id}", amount: "${steps.paid.out.event.data.amount}" } }
"#;
    let applied = rig.send("/api/apply", json!({ "source": order, "project": "shop", "wait": true })).await;
    let instance = applied["instance"].as_str().unwrap().to_string();
    let first =
        rig.send("/api/emit/order.placed?operation=new", json!({ "id": "O-1", "project": "shop" })).await;
    let paid = first["operation"].clone();
    // A second order whose sender names the first's operation in its own data: theirs, and nothing to the factory.
    let named = json!({ "id": "O-2", "project": "shop", "operation": paid });
    let second = rig.send("/api/emit/order.placed", named).await;
    assert!(second["seq"].is_u64() && second.get("operation").is_none(), "{second}");
    // A third that says `operation` of its own and asks for one: it is given one, and keeps its own word.
    let mine = json!({ "id": "O-3", "project": "shop", "operation": "mine" });
    let third = rig.send("/api/emit/order.placed?operation=new", mine).await;
    let made = third["operation"].clone();
    assert!(
        made.as_str().is_some_and(|id| id.starts_with("op_") && id.len() == 29) && made != paid,
        "{third}"
    );
    let kept = rig.event("order.placed", |event| event.data["id"] == "O-3").await;
    let beside = serde_json::to_value(&kept.source).unwrap()["operation"].clone();
    assert_eq!((kept.data["operation"].clone(), beside), (json!("mine"), made.clone()), "{kept:?}");
    // Its runs take the orders one at a time: the first is paid, the second has nothing to wait for, the third is
    // paid in its turn.
    answer(&rig, &paid, 5, Some("shop")).await;
    // The second has no operation of the factory's: it fails, and the first order's payment is not handed to it.
    let refused = failed(&rig, &instance, "paid").await;
    assert!(refused.contains("`null` is none"), "{refused}");
    answer(&rig, &made, 6, Some("shop")).await;
    let mut heard = Vec::new();
    for order in ["O-1", "O-3"] {
        let said = rig.event("pay.heard", move |event| event.data["order"] == order).await;
        heard.push((order, said.data["amount"].clone()));
    }
    assert_eq!(heard, [("O-1", json!(5)), ("O-3", json!(6))]);
    let all = rig.said(journal::EventQuery { topics: "pay.heard".into(), ..Default::default() }).await;
    assert_eq!(all.len(), 2, "nothing was handed to the second order: {all:?}");
}

/// [`LATE`], whose wait for its answer holds it to `where`.
const LATE_WHERE: &str = r#"
blueprint: late-where
steps:
  begin: { do: operation.begin }
  ask: { do: emit, with: { topic: pay.asked, operation: "${steps.begin.out.operation}" } }
  hold: { do: wait, with: { event: s.go } }
  paid: { do: wait, with: { event: pay.done, replies_to: "${steps.begin.out.operation}", where: "event.data.order == 'b'" } }
  heard: { do: emit, with: { topic: pay.heard, amount: "${steps.paid.out.event.data.amount}" } }
"#;

#[tokio::test]
async fn an_answer_let_go_of_that_its_wait_could_not_have_been_handed_ends_nothing_and_a_later_one_is_handed()
{
    let rig = shop("answered-passed-over").await;
    rig.send("/api/projects", json!({ "name": "Yard", "set_up": false })).await;
    let mut runs = Vec::new();
    for (key, source) in [("a", LATE), ("b", LATE_WHERE)] {
        let mark = rig.mark();
        let applying = json!({ "source": source, "project": "shop", "key": key });
        let run = rig.send("/api/apply", applying).await["instance"].as_str().unwrap().to_string();
        let operation = asked(&rig, &run, mark).await["operation"].clone();
        runs.push((run, operation));
    }
    let ((a, for_a), (b, for_b)) = (runs[0].clone(), runs[1].clone());
    // For the first, one of another topic and one of another project; for the second, which holds to `where`,
    // one of its topic and project.
    let wrong_topic = json!({ "replies_to": for_a, "amount": 1, "project": "shop" });
    rig.send("/api/emit/build.done", wrong_topic).await;
    answer(&rig, &for_a, 2, Some("yard")).await;
    let mut held = json!({ "replies_to": for_b, "amount": 3, "project": "shop", "order": "b" });
    rig.send("/api/emit/pay.done", held.clone()).await;
    for run in [&a, &b] {
        rig.event("step.waiting", |event| {
            event.data["event"] == "s.go" && event.source.instance.as_deref() == Some(run.as_str())
        })
        .await;
    }
    // Every journal lets go of all it has: what is left of each answer is its row, said gone (the journal's suite
    // holds what the row keeps).
    let factory = rig.node().app.journal.clone();
    for journal in factory.every() {
        journal.prune_events(i64::MAX, 0).await.unwrap();
    }
    let mut gone = 0;
    for journal in factory.every() {
        for operation in [&for_a, &for_b] {
            let rows = journal.replies(operation.as_str().unwrap(), u64::MAX).await.unwrap();
            assert!(rows.iter().all(|row| row.gone.is_some()), "{rows:?}");
            gone += rows.len();
        }
    }
    assert_eq!(gone, 3, "an answer of another topic, one of another project, and one held to `where`");
    rig.send("/api/emit/s.go", json!({ "project": "shop" })).await;
    answer(&rig, &for_a, 5, Some("shop")).await;
    held["amount"] = json!(6);
    rig.send("/api/emit/pay.done", held).await;
    assert_eq!(
        (heard(&rig, &a).await["amount"].clone(), heard(&rig, &b).await["amount"].clone()),
        (json!(5), json!(6))
    );
}

#[tokio::test]
async fn a_try_begun_again_finds_the_answer_said_while_it_paused_and_asks_nothing_again() {
    // A clock the test moves: the first try is cut by its limit, and the second begins only when the clock is moved
    // past the pause, which is after the answer to the first is said.
    let clock = kernel::ManualClock::new();
    let kept = clock.clone();
    let rig =
        Rig::with("answered-paused", move |config, _| config.clock = Some(std::sync::Arc::new(kept))).await;
    let rig = Rig::owned(rig).await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    let paused = r#"
blueprint: paused
steps:
  paid:
    do: wait
    timeout: 1h
    retry: { max: 3, backoff: 100ms }
    with: { event: pay.done, replies_to: own, say: { topic: pay.asked } }
  heard: { do: emit, with: { topic: pay.heard, amount: "${steps.paid.out.event.data.amount}", attempt: "${steps.paid.out.attempt}" } }
"#;
    let mark = rig.mark();
    let run = apply(&rig, paused).await;
    let first = asked(&rig, &run, mark).await;
    clock.advance(std::time::Duration::from_secs(3600));
    let paused_at =
        rig.event("step.retrying", |event| event.source.instance.as_deref() == Some(run.as_str())).await.seq;
    let data = json!({ "replies_to": first["operation"], "amount": 7, "attempt": 1, "project": "shop" });
    rig.send("/api/emit/pay.done", data).await;
    // Moved a pause on whenever something begins to sleep, until the second try has begun: a pause begun after
    // the clock was moved is moved on again. Never as far as a try's limit.
    let begun = async {
        rig.event("step.started", |event| {
            event.seq > paused_at
                && event.source.instance.as_deref() == Some(run.as_str())
                && event.source.step.as_deref() == Some("paid")
        })
        .await
    };
    tokio::pin!(begun);
    loop {
        let slept = clock.sleep_count();
        clock.advance(std::time::Duration::from_millis(100));
        tokio::select! {
            _ = &mut begun => break,
            () = clock.sleeps_started(slept + 1) => {}
        }
    }
    let heard = heard(&rig, &run).await;
    assert_eq!((heard["amount"].clone(), heard["attempt"].clone()), (json!(7), json!(1)), "{heard}");
    let query = journal::EventQuery { topics: "pay.asked".into(), ..Default::default() };
    let asked: Vec<_> = rig
        .said(query)
        .await
        .into_iter()
        .filter(|event| event.source.instance == Some(run.clone()))
        .collect();
    assert_eq!(asked.len(), 1, "asked once, by the first try: {asked:?}");
}
