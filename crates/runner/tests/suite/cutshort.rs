//! A main run is written down and begun as one thing, whoever was waiting
//! for it (`Engine::start_main`, a `Whole`; card 426).
//!
//! Whoever asks for an instance waits where its main run is written and
//! begun, and may go away at any wait: a request let go of, a step cut
//! short as what it was started under is stopped. Gone in the moment the
//! run was written, the run was left written as under way with nothing to
//! run it, and nothing ever ended it. The moment is made here, by the
//! databases answered a turn at a time ([`Stepped`]): whoever applies is
//! let go of after so many turns, for every number of turns from none to
//! past the run's end, so one of them goes in the moment the run is
//! written; and then every run that was written comes to an end.

use std::future::Future;
use std::task::{Context, Poll, Waker};

use runner::{ProcessFilter, RunStatus};
use serde_json::json;

use crate::Rig;
use crate::stepped::Stepped;

/// How many turns whoever applies is waited for at most before it is let
/// go of: past the turn its main run has ended in.
const TURNS: usize = 40;

#[tokio::test]
async fn a_main_run_whose_asker_went_away_as_it_was_written_is_begun_and_ends_all_the_same() {
    let mut cut_while_running = 0;
    for turns in 0..TURNS {
        let rig = Rig::new().await;
        let mut stepped = Stepped::holding(&rig.journal);
        // Applied, and let go of after so many turns, unanswered.
        let request = rig.request("behaviour:test/doubles@1", json!({ "n": 21 }));
        let mut applying = Box::pin(rig.engine.apply(request));
        let mut cx = Context::from_waker(Waker::noop());
        let mut answered = false;
        for _ in 0..turns {
            if let Poll::Ready(applied) = applying.as_mut().poll(&mut cx) {
                applied.unwrap();
                answered = true;
                break;
            }
            stepped.turn(true).await;
        }
        drop(applying);
        stepped.let_go();
        // Every run that was written comes to an end, begun by whoever
        // began it, wherever its asker went away.
        let all = rig.engine.processes(ProcessFilter { limit: 10_000, ..Default::default() }).await.unwrap();
        for instance in &all {
            for run in rig.engine.runs(&instance.id, 100).await.unwrap() {
                if run.status != RunStatus::Running {
                    continue;
                }
                if !answered {
                    cut_while_running += 1;
                }
                let id = run.id.clone();
                let ended = rig.event("run.finished", move |event| event.source.run.as_deref() == Some(&id));
                rig.within(
                    std::time::Duration::from_secs(20),
                    &format!(
                        "the main run written for an apply let go of after {turns} turns, which nothing began"
                    ),
                    ended,
                )
                .await;
            }
        }
    }
    // The moment came about: an asker went away while a run it had
    // written was under way.
    assert!(cut_while_running > 0, "no apply was let go of while its run was under way");
}
