//! A commit the database refuses, the journal still open (card 1554): what a step's action rests on is kept before it
//! begins, what came of it and how its run ended are kept in the end or said not to be, and the write is what is
//! tried again, never the action, which says nothing of being the same done twice.
use std::sync::{Arc, Mutex};

use crate::{Rig, anywhere::STILL, behaved::source, stepped::Stepped};
use serde_json::json;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum At {
    Intent,
    Answer,
    Ending,
}

use At::{Answer, Ending, Intent};

type Trace = Arc<Mutex<Vec<(At, bool, usize)>>>;
async fn inject(rig: &Rig, refuse: Option<At>, mut remaining: usize) -> Trace {
    let trace = Arc::new(Mutex::new(Vec::new()));
    let commits = trace.clone();
    let shared = rig.shared.clone();
    // The trigger identifies the transaction without depending on unrelated writes or
    // assuming which SQL statement writes a step. The hook's state survives rollback.
    rig.journal
        .db()
        .call_apart(move |db| {
            db.execute_batch(
                "
            CREATE TEMP TABLE marker(id INTEGER PRIMARY KEY);
            CREATE TEMP TRIGGER intent AFTER INSERT ON steps WHEN NEW.status='running'
              BEGIN INSERT OR REPLACE INTO marker VALUES(1); END;
            CREATE TEMP TRIGGER answer AFTER UPDATE ON steps WHEN NEW.status='ok'
              BEGIN INSERT OR REPLACE INTO marker VALUES(2); END;
            CREATE TEMP TRIGGER orphan_answer AFTER INSERT ON steps WHEN NEW.status='ok'
              BEGIN INSERT OR REPLACE INTO marker VALUES(2); END;
            CREATE TEMP TRIGGER ending AFTER UPDATE ON runs WHEN NEW.status='ok'
              BEGIN INSERT OR REPLACE INTO marker VALUES(3); END;
        ",
            )?;
            let pending = Arc::new(Mutex::new(Vec::new()));
            let marked = pending.clone();
            db.update_hook(Some(move |_, _: &str, table: &str, id: i64| {
                if table == "marker" {
                    marked.lock().unwrap().push([Intent, Answer, Ending][id as usize - 1]);
                }
            }))?;

            db.commit_hook(Some(move || {
                let stages = std::mem::take(&mut *pending.lock().unwrap());
                let lost = remaining > 0 && refuse.is_some_and(|at| stages.contains(&at));
                if lost {
                    remaining -= 1;
                }
                for at in stages {
                    commits.lock().unwrap().push((at, lost, shared.calls().len()));
                }
                lost
            }))
        })
        .await
        .unwrap();

    trace
}

async fn check(refuse: Option<At>) {
    let rig = Rig::new().await;
    let trace = inject(&rig, refuse, 1).await;
    let mut turns = Stepped::holding(&rig.journal);
    let applied = turns.through(false, rig.apply(&source("test/gated"), json!({}))).await.unwrap();
    rig.open("held");
    rest(&rig, &mut turns).await;
    turns.let_go();
    // A later write on the very same connection must work.
    rig.journal
        .db()
        .call_apart(|db| db.execute_batch("CREATE TEMP TABLE alive_probe(n INTEGER)"))
        .await
        .unwrap();
    let id = applied.run.unwrap();
    let run = rig.engine.run(&id).await.unwrap();
    let told = rig.topics("step.started,test.reached,step.finished,run.finished").await;
    let calls = rig.shared.calls();
    let seen = trace.lock().unwrap().clone();
    assert_eq!(
        seen.iter().filter(|(_, lost, _)| *lost).map(|(at, _, _)| *at).collect::<Vec<_>>(),
        refuse.into_iter().collect::<Vec<_>>()
    );
    assert_eq!(calls, ["gate:test.gate"]);
    assert_eq!(
        seen.into_iter().filter(|(_, lost, _)| !lost).collect::<Vec<_>>(),
        [(Intent, false, 0), (Answer, false, 1), (Ending, false, 1)]
    );
    assert_eq!(told, ["step.started", "test.reached", "step.finished", "run.finished"]);
    assert_eq!(run.status, runner::RunStatus::Ok);
    assert_eq!(run.steps.len(), 1);
    assert_eq!(run.steps[0].status.as_str(), "ok");
    assert_eq!(run.steps[0].output, json!({"passed":"held"}));
}

#[tokio::test]
async fn the_gate_is_done_once_with_all_three_writes() {
    check(None).await;
}

#[tokio::test]
async fn an_intent_refused_once_is_kept_before_the_action_begins() {
    check(Some(Intent)).await;
}

#[tokio::test]
async fn an_answer_refused_once_is_kept_without_doing_the_action_again() {
    check(Some(Answer)).await;
}

#[tokio::test]
async fn an_ending_refused_once_is_kept_and_told_once() {
    check(Some(Ending)).await;
}

/// An answer refused for what is in it is refused for ever: after ten minutes its run fails and says why, the
/// step's row with it, and what it did is not done again.
#[tokio::test]
async fn an_answer_refused_for_good_fails_its_run_and_is_not_done_again() {
    let rig = Rig::new().await;
    inject(&rig, Some(Answer), usize::MAX).await;
    let mut turns = Stepped::holding(&rig.journal);
    let applied = turns.through(false, rig.apply(&source("test/gated"), json!({}))).await.unwrap();
    rig.open("held");
    for _ in 0..4 {
        rest(&rig, &mut turns).await;
    }
    turns.let_go();
    let run = rig.engine.run(&applied.run.unwrap()).await.unwrap();
    assert_eq!(rig.shared.calls(), ["gate:test.gate"]);
    assert_eq!(run.status, runner::RunStatus::Failed);
    let error = run.error.unwrap();
    assert!(error.contains("it was done, and what came of it could not be written down"), "{error}");
    assert_eq!(run.steps[0].status.as_str(), "failed");
    let told = rig.topics("step.started,step.failed,step.finished,run.failed,run.finished").await;
    assert_eq!(told, ["step.started", "step.failed", "step.finished", "run.failed", "run.finished"]);
}

/// Called off while that it begins is being tried, it is called off and not failed, and nothing is done.
#[tokio::test]
async fn a_step_stopped_while_its_intent_is_refused_is_never_begun() {
    let rig = Rig::new().await;
    inject(&rig, Some(Intent), usize::MAX).await;
    let applied = rig.apply(&source("test/gated"), json!({})).await;
    rig.clock.sleeps_started(1).await;
    rig.engine.stop(&applied.instance).await.unwrap();
    let run = rig.finished(&applied).await;
    assert_eq!(run.status, runner::RunStatus::Cancelled);
    assert_eq!(run.steps[0].status.as_str(), "cancelled");
    assert!(rig.shared.calls().is_empty());
}

/// A wait that asks something keeps where it listens from before it asks: refused once it is tried again, and it asks
/// once; refused for good it asks nothing, and says so.
#[tokio::test]
async fn a_wait_asks_nothing_before_where_it_listens_from_is_kept() {
    for (times, asked) in [(1, 1), (u32::MAX, 0)] {
        let rig = Rig::new().await;
        let refused = "CREATE TEMP TABLE marker(id INTEGER PRIMARY KEY);
            CREATE TEMP TRIGGER placed AFTER UPDATE ON steps WHEN NEW.saved LIKE '%cursor%' AND NEW.status = 'running'
              BEGIN INSERT OR REPLACE INTO marker VALUES(1); END;";
        rig.journal
            .db()
            .call_apart(move |db| {
                db.execute_batch(refused)?;
                let (marked, mut left) = (Arc::new(Mutex::new(false)), times);
                let seen = marked.clone();
                db.update_hook(Some(move |_, _: &str, table: &str, _| {
                    *seen.lock().unwrap() |= table == "marker"
                }))?;
                db.commit_hook(Some(move || {
                    let lost = std::mem::take(&mut *marked.lock().unwrap()) && left > 0;
                    left -= u32::from(lost);
                    lost
                }))
            })
            .await
            .unwrap();
        let mut turns = Stepped::holding(&rig.journal);
        let applied = turns.through(false, rig.apply(&source("test/asks"), json!({}))).await.unwrap();
        rest(&rig, &mut turns).await;
        turns.let_go();
        assert_eq!(rig.topics("question.asked").await.len(), asked);
        if asked == 0 {
            let run = rig.engine.run(&applied.run.unwrap()).await.unwrap();
            let error = run.steps[0].error.clone().unwrap_or_default();
            assert!(error.contains("where it listens from could not be written down"), "{error}");
        }
    }
}

// wait_run would wait forever if the ending alone was lost.
async fn rest(rig: &Rig, turns: &mut Stepped) {
    // Allow bounded backoff on the suite clock, including five refused commits.
    for _ in 0..8 {
        settle(turns).await;
        if rig.clock.sleeping() == 0 {
            break;
        }
        rig.clock.advance(std::time::Duration::from_secs(300));
    }
    settle(turns).await;
}

async fn settle(turns: &mut Stepped) {
    let mut still = 0;
    for _ in 0..256 {
        if still == STILL {
            break;
        }
        still = if turns.turn(false).await == Some(0) { still + 1 } else { 0 };
    }
    assert_eq!(still, STILL, "the runner did not settle");
}

#[tokio::test]
async fn losing_the_first_intent_then_restarting_at_the_gate_does_not_repeat_the_action() {
    let mut rig = Rig::on_a_file().await;
    let trace = inject(&rig, Some(Intent), 1).await;
    let applied = rig.apply(&source("test/gated"), json!({})).await;
    rest(&rig, &mut Stepped::holding(&rig.journal)).await;
    rig.reached("held").await;
    assert_eq!(rig.shared.calls(), ["gate:test.gate"]);
    assert_eq!(trace.lock().unwrap().first(), Some(&(Intent, true, 0)));
    let id = applied.run.as_ref().unwrap();
    let before = rig.engine.run(id).await.unwrap();
    // Reopen the same file while the action is still parked, before it can answer.
    rig.stopped_there().await;
    rig.open("held");
    rig.finished(&applied).await;
    assert_eq!(rig.shared.calls(), ["gate:test.gate"]);
    assert_eq!(before.steps.len(), 1);
    assert_eq!(before.steps[0].status.as_str(), "running");
}

async fn repeated(at: At) {
    let mut errors = Vec::new();
    for count in [2, 5, usize::MAX] {
        let rig = Rig::new().await;
        let trace = inject(&rig, Some(at), count).await;
        let mut turns = Stepped::holding(&rig.journal);
        let applied = turns.through(false, rig.apply(&source("test/gated"), json!({}))).await.unwrap();
        rig.open("held");
        rest(&rig, &mut turns).await;
        turns.let_go();
        let run = rig.engine.run(&applied.run.unwrap()).await.unwrap();
        let calls = rig.shared.calls().len();
        let seen = trace.lock().unwrap().clone();
        assert!(seen.iter().any(|&(stage, lost, _)| stage == at && lost));
        let kept = |stage| seen.iter().any(|&(s, lost, _)| s == stage && !lost);
        let endings = rig.events("run.finished").await;
        let told: Vec<_> = endings.iter().map(|e| e.data["status"].as_str()).collect();
        let running = run.status == runner::RunStatus::Running;
        let ok = run.status == runner::RunStatus::Ok;
        // No retry budget is prescribed for repeated failures. A failed run may be
        // recorded separately, but success requires every preceding write.
        if calls > 1
            || (calls > 0 && !seen.contains(&(Intent, false, 0)))
            || (at != Intent && calls != 1)
            || (ok && (!kept(Answer) || !kept(Ending) || calls != 1))
            || (running && (count != usize::MAX || !told.is_empty()))
            || (!running && told != [Some(run.status.as_str())])
            || (run.status == runner::RunStatus::Failed && run.error.as_deref().is_none_or(str::is_empty))
            || (at == Intent
                && !kept(Intent)
                && (run.status != runner::RunStatus::Failed
                    || run.error.as_deref().is_none_or(str::is_empty)))
        {
            errors.push(format!(
                "{at:?} refused up to {count} times: {seen:?}, calls={calls}, run={:?}, told={told:?}",
                run.status
            ));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[tokio::test]
async fn repeated_intent_failures_do_not_let_the_action_through() {
    repeated(Intent).await;
}

#[tokio::test]
async fn repeated_answer_failures_neither_repeat_the_action_nor_leave_a_false_success() {
    repeated(Answer).await;
}

#[tokio::test]
async fn an_ending_is_reported_only_as_kept_and_temporary_refusals_do_not_strand_it() {
    repeated(Ending).await;
}
