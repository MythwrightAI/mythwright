//! An answer to an operation said at the edge of where a wait looks it
//! up, and one said before its project was moved to a journal of its
//! own: each is handed to the wait once, and kept in one journal only.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::Rig;

/// Begins an operation, hands it over, waits for `s.go`, then for its answer: of the whole factory's, as what is
/// nobody's would need to hear a project's.
const NOBODYS: &str = r#"
blueprint: nobodys
steps:
  begin: { do: operation.begin }
  ask: { do: emit, with: { topic: pay.asked, operation: "${steps.begin.out.operation}" } }
  hold: { do: wait, with: { event: s.go } }
  paid: { do: wait, with: { event: pay.done, replies_to: "${steps.begin.out.operation}", scope: fleet } }
  heard: { do: emit, with: { topic: pay.heard, amount: "${steps.paid.out.event.data.amount}", at: "${steps.paid.out.place}" } }
"#;

/// Applies [`NOBODYS`] and gives its instance and the operation it handed over.
async fn begun(rig: &Rig) -> (String, Value) {
    let mark = rig.mark();
    let applied = rig.send("/api/apply", json!({ "source": NOBODYS })).await;
    let run = applied["instance"].as_str().unwrap().to_string();
    let asked = rig
        .event("pay.asked", |event| {
            event.seq > mark && event.source.instance.as_deref() == Some(run.as_str())
        })
        .await;
    (run, asked.data["operation"].clone())
}

/// What the run of `instance` said it was handed, and how often it said so.
async fn heard(rig: &Rig, instance: &str) -> (Value, usize) {
    let data =
        rig.event("pay.heard", |event| event.source.instance.as_deref() == Some(instance)).await.data.clone();
    let said = rig.said(journal::EventQuery { topics: "pay.heard".into(), ..Default::default() }).await;
    let times = said.iter().filter(|event| event.source.instance.as_deref() == Some(instance)).count();
    (data, times)
}

#[tokio::test]
async fn an_answer_said_after_the_wait_took_its_bound_and_before_it_looked_is_handed_to_it_once() {
    let (rig, _) = crate::apart::rig("answered-bound").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    // Said between the two: where the wait looked up to is taken, the answer is said in the project's journal, and
    // only then does it look; so the look cannot find it and what follows from the bound must.
    let journal = rig.node().app.journal.clone();
    let said: Arc<std::sync::Mutex<Vec<u64>>> = Arc::default();
    let kept = said.clone();
    rig.node().app.engine.at_bound(Arc::new(move |operation| {
        let (journal, kept, operation) = (journal.clone(), kept.clone(), operation.to_string());
        Box::pin(async move {
            let answer = json!({ "replies_to": operation, "amount": 5, "project": "shop" });
            let event = journal.emit("pay.done", kernel::Source::actor("user:ada"), answer).await.unwrap();
            kept.lock().unwrap().push(event.seq);
        })
    }));
    let (run, _) = begun(&rig).await;
    rig.event("step.waiting", |event| {
        event.data["event"] == "s.go" && event.source.instance.as_deref() == Some(run.as_str())
    })
    .await;
    rig.send("/api/emit/s.go", json!({})).await;
    let (data, times) = heard(&rig, &run).await;
    assert_eq!((data["amount"].clone(), times), (json!(5), 1), "{data}");
    let said = said.lock().unwrap().clone();
    assert_eq!(said.len(), 1, "said once, at the one bound: {said:?}");
    assert_eq!(data["at"]["seq"], json!(said[0]), "the answer said at the bound is the one handed: {data}");
}

#[tokio::test]
async fn an_answer_waiting_as_its_project_is_moved_to_a_journal_of_its_own_is_kept_there_alone_and_handed_once()
 {
    if crate::one_journal() {
        return;
    }
    let (mut rig, data) = crate::apart::rig("answered-moved").await;
    rig.send("/api/projects", json!({ "name": "Shop", "set_up": false })).await;
    rig.stop().await;
    crate::moved::from_before(&data);
    let mark = rig.mark();
    rig.start().await;
    crate::moved::settled(&rig, "shop", mark, true).await;
    // What is nobody's waits for an answer that is the project's, said while the project is kept in the factory's.
    let (run, operation) = begun(&rig).await;
    let answer = json!({ "replies_to": operation, "amount": 5, "project": "shop" });
    rig.send("/api/emit/pay.done", answer).await;
    rig.event("step.waiting", |event| {
        event.data["event"] == "s.go" && event.source.instance.as_deref() == Some(run.as_str())
    })
    .await;
    rig.stop().await;
    let (factory, own) = (data.join("journal.db"), data.join("journals").join("shop.db"));
    let rows = |file: &std::path::Path| {
        let connection = journal::copy::Connection::open(file).unwrap();
        let asked = "SELECT count(*), count(gone) FROM replies WHERE operation = ?1";
        let id = operation.as_str().unwrap();
        connection
            .query_row(asked, [id], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))
            .unwrap_or((0, 0))
    };
    assert_eq!(rows(&factory), (1, 0), "the answer's row is in the factory's journal, with its event");
    let moved = api::moved::run(&data, None, None, |_| {}).await.unwrap();
    assert_eq!(moved.iter().map(|moved| moved.project.as_str()).collect::<Vec<_>>(), ["shop"]);
    // Moved with its event: in the project's journal, and nothing of it left in the factory's.
    assert_eq!((rows(&factory), rows(&own)), ((0, 0), (1, 0)));
    rig.start().await;
    rig.send("/api/emit/s.go", json!({})).await;
    let (said, times) = heard(&rig, &run).await;
    assert_eq!((said["amount"].clone(), times), (json!(5), 1), "{said}");
    assert_eq!(said["at"]["in"], json!("project:shop"), "{said}");
    assert_eq!((rows(&factory), rows(&own)), ((0, 0), (1, 0)), "and the same after the start");
}
