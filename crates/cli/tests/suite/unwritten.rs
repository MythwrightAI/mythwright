//! A run whose ending the journal does not take reads as running, and says so and why wherever a person looks at it:
//! in `runs`, in `run`, and in what the API hands its page (card 1554). Here the journal refuses that one commit, as a
//! full disk does, until it is told to take it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::{Rig, scratch};

const QUICK: &str =
    "var meta = { name: \"quick\", ends: [\"on\"] };\nfunction next(view) { return { end: \"on\" }; }\n";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_run_whose_ending_is_not_written_says_so_and_why_in_the_terminal_until_it_is() {
    let rig = Rig::signed_in().await;
    let file = scratch("unwritten").join("quick.js");
    std::fs::write(&file, QUICK).unwrap();
    rig.run(&["blueprint", "load", file.to_str().unwrap()]).await.ok();
    let journal = rig.node.as_ref().unwrap().app.journal.clone();
    let refuses = Arc::new(AtomicBool::new(true));
    let refusing = refuses.clone();
    journal
        .db()
        .call_apart(move |db| {
            // Of the runs of `quick` alone: the factory's own go on beside it.
            db.execute_batch(
                "CREATE TEMP TABLE marker(n INTEGER);
                 CREATE TEMP TRIGGER ended AFTER UPDATE OF status ON runs
                   WHEN NEW.status = 'ok' AND NEW.instance IN (SELECT id FROM instances WHERE behaviour LIKE 'quick%')
                   BEGIN INSERT INTO marker VALUES (1); END;",
            )?;
            let marked = Arc::new(AtomicBool::new(false));
            let seen = marked.clone();
            db.update_hook(Some(move |_, _: &str, table: &str, _| {
                if table == "marker" {
                    seen.store(true, Ordering::SeqCst);
                }
            }))?;
            db.commit_hook(Some(move || marked.swap(false, Ordering::SeqCst) && refusing.load(Ordering::SeqCst)))
        })
        .await
        .unwrap();
    let told = journal.follow(journal.last_seq(), "run.unwritten,run.finished");
    rig.run(&["apply", "quick", "--no-wait"]).await.ok();
    let mut told = told;
    let id = loop {
        let event = told.next().await.unwrap();
        if event.topic == "run.unwritten" {
            break event.source.run.clone().unwrap();
        }
    };
    let listed = rig.run(&["runs"]).await.ok();
    let line = listed.lines().find(|line| line.contains(&id)).unwrap_or_else(|| panic!("{listed}"));
    assert!(line.contains("running") && line.contains("how it ended could not be written down ("), "{line}");
    let one = rig.run(&["run", &id]).await.ok();
    assert!(one.contains("what was written could not be kept") && one.contains("tried again since"), "{one}");
    refuses.store(false, Ordering::SeqCst);
    while told.next().await.unwrap().source.run.as_deref() != Some(&id) {}
    let one = rig.run(&["run", &id]).await.ok();
    assert!(one.contains(" ok ") && !one.contains("could not be written down"), "{one}");
}
