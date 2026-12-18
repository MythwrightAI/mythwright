//! A run whose ending the journal does not take reads as running, and says so and why wherever a person looks at it:
//! in `runs`, in `run`, and in what the API hands its page (card 1554).

use std::sync::Arc;
use std::time::Duration;

use kernel::ManualClock;

use crate::{Rig, scratch, soon};

const QUICK: &str = r#"
var meta = { name: "quick", ends: ["on"] };
function next(view) {
    if (!(view.done || []).length) return { do: [{ key: "later", do: "wait", with: { for: "1s" } }] };
    return { end: "on" };
}
"#;

#[tokio::test]
async fn a_run_whose_ending_is_not_written_says_so_and_why_in_the_terminal_until_it_is() {
    let clock = Arc::new(ManualClock::new());
    let rig = Rig::on_clock(Some(clock.clone())).await.sign_in().await;
    let file = scratch("unwritten").join("quick.js");
    std::fs::write(&file, QUICK).unwrap();
    rig.run(&["blueprint", "load", file.to_str().unwrap()]).await.ok();
    let journal = &rig.node.as_ref().unwrap().app.journal;
    let mut told = journal.follow_every(journal.now(), "step.waiting,run.unwritten,run.finished");
    let applied = rig.run(&["apply", "quick", "--no-wait", "--json"]).await.ok();
    let applied: serde_json::Value = serde_json::from_str(&applied).unwrap();
    let id = applied["run"].as_str().unwrap();
    let mut next = async || loop {
        let event = told.next().await.unwrap();
        if event.source.run.as_deref() == Some(id) {
            break event;
        }
    };
    assert_eq!(soon("the wait", next()).await.topic, "step.waiting");

    // Even a read shares the failure of a gathered commit. Let apply answer before the ending,
    // then keep the retry on the clock until both commands have read the refusal (card 1693).
    let db = journal.db();
    db.call_apart(|db| {
        // As in the journal's gathered tests, a deferred foreign key fails only at commit.
        db.execute_batch(
            "CREATE TEMP TABLE allowed(id INTEGER PRIMARY KEY);
             CREATE TEMP TABLE marker(id INTEGER REFERENCES allowed(id) DEFERRABLE INITIALLY DEFERRED);
             CREATE TEMP TRIGGER ended AFTER UPDATE OF status ON runs
               WHEN NEW.status = 'ok' AND NEW.instance IN (SELECT id FROM instances WHERE behaviour LIKE 'quick%')
               BEGIN INSERT INTO marker VALUES (1); END;",
        )
    }).await.unwrap();
    clock.advance(Duration::from_secs(1));
    assert_eq!(soon("the refusal", next()).await.topic, "run.unwritten");

    let listed = rig.run(&["runs"]).await.ok();
    let line = listed.lines().find(|line| line.contains(id)).unwrap_or_else(|| panic!("{listed}"));
    assert!(line.contains("running") && line.contains("how it ended could not be written down ("), "{line}");
    let one = rig.run(&["run", id]).await.ok();
    assert!(one.contains("what was written could not be kept") && one.contains("tried again since"), "{one}");

    db.call_apart(|db| db.execute_batch("DROP TRIGGER temp.ended")).await.unwrap();
    clock.advance(Duration::from_secs(60));
    assert_eq!(soon("the retry", next()).await.topic, "run.finished");
    let one = rig.run(&["run", id]).await.ok();
    assert!(one.contains(" ok ") && !one.contains("could not be written down"), "{one}");
}
