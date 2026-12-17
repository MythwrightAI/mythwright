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

use kernel::{Cancel, Error, Result};
use runs::again::{Patience, gone};
use runs::{RunInfo, StepInfo, StepStatus, Unwritten};
use serde_json::{Value, json};

use crate::engine::Engine;
use crate::run::RunCx;
use crate::step::StepResult;

/// Why a write was not kept.
enum Lost {
    /// Refused, for as long as it was worth asking.
    Refused(Error),
    /// The daemon is going: its conductor was halted, its journal shut or
    /// its database ended. Not asked again, however long was left.
    Going(Error),
}

/// Asks for `write` until it is kept, or gives up as `patience` says, or
/// as `cut` is cancelled while it waits; `told` hears of each refusal.
/// What waits here is let go of at once as the daemon stops.
async fn asks<T, W>(
    engine: &Engine,
    patience: Patience,
    cut: Option<&Cancel>,
    told: impl Fn(&Error),
    write: impl Fn() -> W,
) -> std::result::Result<T, Lost>
where
    W: Future<Output = Result<T>>,
{
    let journal = engine.own();
    let mut times = 0;
    loop {
        let refused = match write().await {
            Ok(wrote) => return Ok(wrote),
            Err(refused) => refused,
        };
        if gone(&refused.message) || engine.is_halting() || journal.is_shut() {
            return Err(Lost::Going(refused));
        }
        told(&refused);
        times += 1;
        let Some(wait) = patience.wait(times) else { return Err(Lost::Refused(refused)) };
        let cancelled = async {
            match cut {
                Some(cut) => cut.cancelled().await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            biased;
            () = engine.inner.halted.cancelled() => return Err(Lost::Going(refused)),
            () = journal.shut() => return Err(Lost::Going(refused)),
            () = cancelled => return Err(Lost::Refused(refused)),
            () = journal.clock().sleep(wait) => {}
        }
    }
}

/// A write that a run's steps rest on: kept, or refused for as long as it
/// was worth asking. As the daemon goes it answers nothing, as nothing
/// else that is under way does then: whoever asked goes no further, and is
/// taken up by the next.
pub(crate) async fn kept<T, W>(
    engine: &Engine,
    patience: Patience,
    cut: Option<&Cancel>,
    write: impl Fn() -> W,
) -> Result<T>
where
    W: Future<Output = Result<T>>,
{
    kept_telling(engine, patience, cut, |_| {}, write).await
}

async fn kept_telling<T, W>(
    engine: &Engine,
    patience: Patience,
    cut: Option<&Cancel>,
    told: impl Fn(&Error),
    write: impl Fn() -> W,
) -> Result<T>
where
    W: Future<Output = Result<T>>,
{
    match asks(engine, patience, cut, told, write).await {
        Ok(wrote) => Ok(wrote),
        Err(Lost::Refused(why)) => Err(why),
        Err(Lost::Going(_)) => std::future::pending().await,
    }
}

impl RunCx {
    /// [`kept`], of something this run waits for, `what` in words: while it
    /// is refused, whoever looks at the run is shown that and why
    /// ([`RunInfo::unwritten`]), and whoever watches it is told once. The
    /// journal has the run as going on, and cannot be told otherwise.
    pub(crate) async fn kept_shown<T, W>(
        &self,
        patience: Patience,
        what: &str,
        write: impl Fn() -> W,
    ) -> Result<T>
    where
        W: Future<Output = Result<T>>,
    {
        let (engine, of) = (&self.engine, (self.run_id.clone(), what.to_string()));
        let shown = || engine.inner.unwritten.lock().expect("engine lock");
        let told = |why: &Error| {
            let first = !shown().contains_key(&of);
            let since = shown().get(&of).map_or_else(|| engine.own().now_ms(), |one| one.since);
            let one = Unwritten { what: what.to_string(), why: why.message.clone(), since };
            let said =
                json!({ "flow": self.flow_id, "blueprint": self.shape.name, "what": what, "why": one.why });
            shown().insert(of.clone(), one);
            if first {
                engine.own().emit_ephemeral("run.unwritten", self.about(None), said);
            }
        };
        let wrote = kept_telling(engine, patience, None, told, write).await;
        shown().remove(&of);
        wrote
    }
}

impl Engine {
    /// `run` with what of it the journal would not take, where it is one
    /// this conductor is asking for still.
    pub(crate) fn with_unwritten(&self, mut run: RunInfo) -> RunInfo {
        let unwritten = self.inner.unwritten.lock().expect("engine lock");
        let of = unwritten.range((run.id.clone(), String::new())..).next();
        run.unwritten = of.filter(|((id, _), _)| *id == run.id).map(|(_, one)| one.clone());
        run
    }

    /// Asks for `write` a few times over some seconds ([`Patience::Intent`]),
    /// for what is better kept than not and does not stop whoever asks:
    /// what is lost where it never is, is said beside each in the runner
    /// suite's `letgo.rs`.
    pub(crate) async fn tried<T, W>(&self, write: impl Fn() -> W) -> Result<T>
    where
        W: Future<Output = Result<T>>,
    {
        self.answered(Patience::Intent, write).await
    }

    /// Asks for `write` for as long as there is a journal to ask
    /// ([`Patience::Ending`]): for what nobody else would write before the
    /// next start, and whoever waits for it waits until it is so.
    pub(crate) async fn until_kept<T, W>(&self, write: impl Fn() -> W) -> Result<T>
    where
        W: Future<Output = Result<T>>,
    {
        self.answered(Patience::Ending, write).await
    }

    /// Answered as the daemon goes too, with why: whoever asks may be no
    /// task of the conductor's, and would wait for nothing.
    async fn answered<T, W>(&self, patience: Patience, write: impl Fn() -> W) -> Result<T>
    where
        W: Future<Output = Result<T>>,
    {
        asks(self, patience, None, |_| {}, write).await.map_err(|lost| match lost {
            Lost::Refused(why) | Lost::Going(why) => why,
        })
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
