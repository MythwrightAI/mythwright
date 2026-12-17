//! A write the database refuses leaves everything as it was, in hand too, so that it can be asked again in the same
//! words (`Store::put_step_saying`, `Store::end_run_by`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use journal::Journal;
use runs::held::Held;
use runs::{Becomes, Record, RunStatus, StepInfo, StepStatus};

use crate::{ending, instance, kept, run, said, says, step};

/// Has the next `times` commits that say something or write a run refused, as a full disk does. (A step's row is told
/// of by nothing: its table has no row numbers.)
async fn refuses(journal: &Journal, mut times: u32) {
    journal
        .db()
        .call_apart(move |connection| {
            let touched = Arc::new(Mutex::new(false));
            let seen = touched.clone();
            connection.update_hook(Some(move |_, _: &str, table: &str, _| {
                *seen.lock().unwrap() |= table == "events" || table == "runs";
            }))?;
            connection.commit_hook(Some(move || {
                let refused = std::mem::take(&mut *touched.lock().unwrap()) && times > 0;
                times -= u32::from(refused);
                refused
            }))
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn what_was_held_of_a_run_is_held_again_where_its_write_is_refused_and_written_with_the_next() {
    let (journal, store) = kept().await;
    store.insert_process(instance("one"), None, Vec::new()).await.unwrap();
    store.insert_run(run("first", "one")).await.unwrap();
    refuses(&journal, 2).await;
    let passed = |name: &str| StepInfo { step: name.into(), ..step("first", 1, StepStatus::Skipped) };
    let held = Arc::new(Held::default());
    assert!(held.pass(passed("mike"), says("step.skipped", "one").pop()).is_none());
    assert!(held.pass(passed("alpha"), None).is_none());

    // With a step's record, and by itself.
    let door = Arc::new(Record {
        step: StepInfo { step: "door".into(), ..step("first", 1, StepStatus::Running) },
        says: says("step.started", "one"),
    });
    store.put_step_saying(&door, &held).await.unwrap_err();
    assert_eq!(held.of("first").len(), 2);
    assert!(held.pass(passed("zulu"), None).is_none());
    store.put_held_saying("first", &held).await.unwrap_err();
    assert!(store.run("first").await.unwrap().unwrap().steps.is_empty());
    assert!(said(&journal).await.is_empty());

    // Asked again in the same words, all of it is there, once, in the order it came.
    store.put_step_saying(&door, &held).await.unwrap();
    assert!(!held.any("first"));
    let steps = store.run("first").await.unwrap().unwrap().steps;
    assert_eq!(
        steps.iter().map(|one| one.step.as_str()).collect::<Vec<_>>(),
        ["mike", "alpha", "zulu", "door"]
    );
    assert_eq!(said(&journal).await, ["step.skipped", "step.started"]);
}

#[tokio::test]
async fn what_is_in_hand_of_an_instance_is_brought_to_its_ending_once_that_is_kept_and_once() {
    let (journal, store) = kept().await;
    store.insert_process(instance("one"), None, Vec::new()).await.unwrap();
    store.insert_run(run("first", "one")).await.unwrap();
    refuses(&journal, 2).await;
    let brought = Arc::new(AtomicU64::new(0));
    let counts = brought.clone();
    let mut ended = ending("first", "one", true);
    ended.becomes = ended.becomes.map(|becomes| Becomes {
        then: Some(Box::new(move || {
            counts.fetch_add(1, Ordering::SeqCst);
        })),
        ..becomes
    });
    let ended = Arc::new(Mutex::new(ended));
    for _ in 0..2 {
        store.end_run_by(&ended).await.unwrap_err();
        assert_eq!(brought.load(Ordering::SeqCst), 0);
        assert_eq!(store.run("first").await.unwrap().unwrap().status, RunStatus::Running);
    }
    assert!(store.end_run_by(&ended).await.unwrap());
    assert_eq!(brought.load(Ordering::SeqCst), 1);
    assert_eq!(said(&journal).await, ["run.finished", "instance.active"]);
}
