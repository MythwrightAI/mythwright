//! What the runner does where the journal refuses a write.
//!
//! What it writes of a step, of a run and of how far each has come is
//! what a restart goes by, so none of it is let go: it is asked again in
//! the same words for as long as it is worth it ([`runs::again`]), and
//! what rests on it waits. A write is refused where the database answers
//! that it did not keep it. A journal that has shut answers nothing, and
//! one whose database has ended says so for good: neither is asked again,
//! and whoever asked goes no further, as with everything else that is
//! under way when a daemon stops.

use journal::Journal;
use kernel::{Cancel, Error, Result};
use runs::again::{Patience, gone};
use runs::{StepInfo, StepStatus};
use serde_json::{Value, json};

use crate::engine::Engine;
use crate::run::RunCx;
use crate::step::StepResult;

/// Asks for `write` until it is kept, or gives up as `patience` says, or
/// as `cut` is cancelled while it waits: then with why it was refused.
pub(crate) async fn kept<T, W>(
    journal: &Journal,
    patience: Patience,
    cut: Option<&Cancel>,
    write: impl Fn() -> W,
) -> Result<T>
where
    W: Future<Output = Result<T>>,
{
    let mut times = 0;
    loop {
        let refused = match write().await {
            Ok(wrote) => return Ok(wrote),
            Err(refused) => refused,
        };
        if gone(&refused.message) {
            return std::future::pending().await;
        }
        times += 1;
        let Some(wait) = patience.wait(times) else { return Err(refused) };
        let cancelled = async {
            match cut {
                Some(cut) => cut.cancelled().await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            () = journal.clock().sleep(wait) => {}
            () = cancelled => return Err(refused),
        }
    }
}

impl Engine {
    /// Asks for `write` a few times over some seconds ([`Patience::Intent`]),
    /// for what is better kept than not and does not stop whoever asks:
    /// what is lost where it never is, is said beside each in the runner
    /// suite's `letgo.rs`.
    pub(crate) async fn tried<T, W>(&self, write: impl Fn() -> W) -> Result<T>
    where
        W: Future<Output = Result<T>>,
    {
        kept(self.own(), Patience::Intent, None, write).await
    }

    /// Asks for `write` for as long as there is a journal to ask
    /// ([`Patience::Ending`]): for what nobody else would write before the
    /// next start, and whoever waits for it waits until it is so.
    pub(crate) async fn until_kept<T, W>(&self, write: impl Fn() -> W) -> Result<T>
    where
        W: Future<Output = Result<T>>,
    {
        kept(self.own(), Patience::Ending, None, write).await
    }
}

/// Which of a step's records the journal would not take.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unkept {
    /// That it begins: nothing of it was done.
    Beginning,
    /// What came of it: it was done, and is not done again.
    Ending,
}

/// Ends the step `step`, whose record the journal refused for good, and
/// with it its run: whatever decides what is next would otherwise go on
/// from what no restart could find. What is said of it goes with the
/// run's next write, which is its ending at the latest
/// ([`runs::held::Held::refused`]).
pub(crate) fn ends(
    cx: &RunCx,
    step: &str,
    attempt: u32,
    started: i64,
    unkept: Unkept,
    why: &Error,
) -> StepResult {
    let now = cx.engine.own().now_ms();
    // Called off while it waited to be begun, it is called off.
    let cut = unkept == Unkept::Beginning && cx.cancel.is_cancelled();
    let (status, error) = match (unkept, cut) {
        (_, true) => (StepStatus::Cancelled, "cancelled".to_string()),
        (Unkept::Beginning, _) => (
            StepStatus::Failed,
            format!("it was not begun, since that it was to be could not be written down: {why}"),
        ),
        (Unkept::Ending, _) => (
            StepStatus::Failed,
            format!(
                "it was done, and what came of it could not be written down: {why}. It is not done again"
            ),
        ),
    };
    let source = cx.about(Some(step));
    let said = json!({ "attempt": attempt, "duration_ms": now - started, "status": status.as_str() });
    let ended = cx.engine.own_say("step.finished", source.clone(), said);
    let first = match cut {
        true => cx.engine.own_say("step.cancelled", source, json!({ "attempt": attempt })),
        false => cx.engine.own_say("step.failed", source, json!({ "error": error, "attempt": attempt })),
    };
    let info = StepInfo {
        run: cx.run_id.clone(),
        step: step.to_string(),
        status,
        attempt,
        tolerated: false,
        output: Value::Null,
        error: (!cut).then(|| error.clone()),
        saved: Value::Null,
        started,
        finished: Some(now),
        decided: cx.decided.kept(step, status, cx.engine.logs().received_kept()),
    };
    cx.live.held.refused(info, vec![first, ended]);
    StepResult {
        status,
        tolerated: false,
        output: Value::Null,
        error: Some(error),
        attempts: attempt,
        started,
        finished: now,
        end: None,
    }
}
