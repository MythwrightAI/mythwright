//! A wait whose `where` cannot be tested of what it heard fails, and says
//! no word of it (card 1855): the step keeps no event, so nothing tells
//! whoever reads the run that it heard something kept from them. Not in
//! the step, its log, its run, the run that called it, nor any event said
//! meanwhile. Its author is told which event it was, to read it where they
//! may.

use behaviour::{Shipped, View};
use kernel::Source;
use runner::RunStatus;
use serde_json::{Value, json};

use crate::behaved::{add, gave, meta, setting, staged};
use crate::{Rig, step};

/// Waits for a word its `where` holds to, as an answer to `operation` where it is given one.
fn picky(view: &View) -> Value {
    let mut with = json!({ "event": "word.said", "where": view.about["where"] });
    if let Some(operation) = view.about["operation"].as_str().filter(|one| !one.is_empty()) {
        with["replies_to"] = json!(operation);
    }
    let heard = gave(view, "pick").map_or(Value::Null, |pick| pick["event"]["data"]["text"].clone());
    let pick = json!({ "key": "pick", "do": "wait", "with": with, "must": true });
    staged(view, &[vec![pick]], json!({ "end": "done", "said": { "heard": heard } }))
}

/// Calls it with what it is given, and fails as it does.
fn calls_picky(view: &View) -> Value {
    let with = json!({ "blueprint": "test/picky", "as": "kid", "with": view.about });
    let child = json!({ "key": "child", "do": "call", "with": with, "must": true });
    staged(view, &[vec![child]], json!({ "end": "done" }))
}

pub(super) fn behaviours(shipped: &mut Shipped) {
    let takes = || vec![setting("where", "text", json!("")), setting("operation", "text", json!(""))];
    let mut picks = meta("test/picky", &[], &["done"]);
    picks.takes = takes();
    add(shipped, picks, picky);
    let mut calling = meta("test/calls-picky", &[], &["done"]);
    calling.takes = takes();
    add(shipped, calling, calls_picky);
}

/// What was said of something kept private: a word, and a number, nobody says anywhere else.
fn message(operation: Option<&str>) -> Value {
    let mut said = json!({ "text": "(Zanzibar", "n": 918_273_645 });
    if let Some(operation) = operation {
        said["replies_to"] = json!(operation);
    }
    said
}

/// Each `where` that cannot be tested of the message, by the function that says so.
const UNTESTED: &[&str] = &[
    "int(event.data.text) > 3",
    "float(event.data.text) > 3",
    "matches('any', event.data.text)",
    "from_json(event.data.text).n == 1",
    "len(range(event.data.n)) > 3",
    // Wrong whatever it hears, which only what it heard shows.
    "len(event.data.text, 2) > 3",
];

#[tokio::test]
async fn a_wait_whose_where_cannot_be_tested_names_what_it_heard_and_says_no_word_of_it_anywhere() {
    for written in UNTESTED {
        // Heard as it is said, and looked up where it was said before the wait began.
        for before in [false, true] {
            let what = format!("`{written}`, said {}", if before { "before" } else { "after" });
            let rig = Rig::new().await;
            let kept = || Source::actor("user:ada").taking(Some("private:words"));
            let operation = before.then(kernel::id::operation);
            let mut about = json!({ "where": written });
            let mut said = None;
            if let Some(operation) = &operation {
                about["operation"] = json!(operation);
                let data = message(Some(operation));
                said = Some(rig.journal.emit("word.said", kept(), data).await.unwrap());
            }
            let mut waiting = rig.follow("step.waiting");
            let applied = rig.apply("behaviour:test/calls-picky@1", about).await;
            let said = match said {
                Some(said) => said,
                None => {
                    // The caller says it waits for its child too.
                    let listens = async {
                        while waiting.next().await.unwrap().source.step.as_deref() != Some("pick") {}
                    };
                    rig.soon("the wait to listen", listens).await;
                    rig.journal.emit("word.said", kept(), message(None)).await.unwrap()
                }
            };
            let caller = rig.finished(&applied).await;
            assert_eq!(caller.status, RunStatus::Failed, "{what}: {caller:?}");
            let failed = rig.event("step.failed", |event| event.source.step.as_deref() == Some("pick")).await;
            let picked = rig.engine.run(failed.source.run.as_deref().unwrap()).await.unwrap();
            let picked = rig.soon("the run to finish", rig.engine.wait_run(&picked.id)).await.unwrap();

            // Which wait failed is its step's to say, and on what, its error's.
            let error = step(&picked, "pick").error.clone().unwrap_or_default();
            assert!(
                error.contains("`where`")
                    && error.contains("`word.said`")
                    && error.contains(&format!("number {}", said.seq)),
                "{what}: {error}"
            );
            assert_eq!(step(&picked, "pick").output, Value::Null, "{what}: it keeps no event");

            let whole = rig.engine.run(&picked.id).await.unwrap();
            let caller = rig.engine.run(&caller.id).await.unwrap();
            for run in [&whole, &caller] {
                assert!(
                    run.error.as_deref().is_some_and(|why| why.contains("`word.said`")),
                    "{what}: {run:?}"
                );
            }
            let mut read = vec![format!("{picked:?}"), format!("{whole:?}"), format!("{caller:?}")];
            for (run, name) in [(&whole.id, "pick"), (&caller.id, "child")] {
                read.push(format!("{:?}", rig.engine.step_log(run, name, 0, 1_000)));
            }
            let events = rig.events("**").await;
            assert!(events.iter().any(|event| event.topic == "run.failed" || event.topic == "run.finished"));
            read.extend(
                events.iter().filter(|event| event.topic != "word.said").map(|event| format!("{event:?}")),
            );
            for one in &read {
                assert!(!one.contains("Zanzibar") && !one.contains("918273645"), "{what}: {one}");
            }
            // Nor what the `where` asks, which may itself hold a word of something heard.
            assert!(!error.contains("event.data"), "{what}: {error}");
        }
    }
}

#[tokio::test]
async fn a_where_that_does_not_read_says_what_is_wrong_with_it_before_anything_is_heard() {
    for (written, says) in
        [("event.data.text ==", "ends too soon"), ("mathces(event.data.text, 'a')", "did you mean `matches`")]
    {
        let rig = Rig::new().await;
        let run = rig.run("behaviour:test/picky@1", json!({ "where": written })).await;
        let error = step(&run, "pick").error.clone().unwrap_or_default();
        assert!(error.contains(written) && error.contains(says), "{error}");
    }
}
