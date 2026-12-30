//! Begin a turn's program again: once, after a moment, for a file or a
//! sign-in its package names; and at once, up to [`refused::AGAIN`] times,
//! where its wall was never whole, for something that had been taken away or
//! was being changed just then, so that nothing was run. The reason is said on the turn and on
//! its card.

use std::time::Duration;

use extensions::retried::Cause;
use hosting::wall::refused::{self, Marked, Refused};
use kernel::Cancel;
use serde_json::{Value, json};

use crate::walled::Behind;
use crate::{Agents, Failure, Reply, Slot, TurnInfo};

/// What was taken away or was being changed as a try's program was being
/// started, where that is why it failed: the program never began
/// ([`Marked::refused`]), and nothing came of it.
pub(crate) fn lost(marked: Option<Marked>, outcome: &Result<Reply, Failure>) -> Option<Refused> {
    let failure = outcome.as_ref().err()?;
    if !failure.answer.is_empty() || *failure.reply != Reply::default() {
        return None;
    }
    marked?.refused(failure.code, &failure.stderr)
}

impl Agents {
    /// Has the wall of a try leave a mark once it is whole. None for one
    /// taken up, which another daemon started, nor where it cannot be
    /// made: its failure is then as any other.
    pub(crate) fn mark_of(&self, slot: &Slot, behind: Option<&mut Behind>, taken_up: bool) -> Option<Marked> {
        let shown = &mut behind.filter(|_| !taken_up)?.shown;
        shown.marks(&self.inner.hosting.wall_mark(&slot.name)).ok()
    }

    /// Says that a start whose wall was not whole for `lost` is made again, at
    /// once, and counts it in `begun`. The failure to leave the turn with,
    /// where it was made again as often as it may be, or was called off.
    pub(crate) async fn start_again(
        &self,
        turn: &TurnInfo,
        lost: &Refused,
        begun: &mut usize,
        cancel: &Cancel,
    ) -> Result<(), Failure> {
        let what = format!("{}'s program", turn.slot);
        if *begun == refused::AGAIN {
            return Err(refused::why_left(&what, lost).into());
        }
        let why = refused::why(&what, lost);
        if cancel.is_cancelled() {
            return Err(why.into());
        }
        *begun += 1;
        // Existing boards keep their history template, which names the file.
        let data = match lost {
            Refused::Gone(lost) => {
                json!({ "file": lost.display().to_string(), "gone": true, "after_ms": 0, "error": why })
            }
            Refused::Raced(_) => {
                json!({ "file": "a folder that is shown to it", "raced": true, "after_ms": 0, "error": why })
            }
        };
        self.said_again(turn, data).await;
        Ok(())
    }

    pub(crate) fn retry_for(
        &self,
        slot: &Slot,
        failure: &Failure,
        took_ms: i64,
    ) -> Option<(Cause, Duration)> {
        let package = self.extension(&slot.adapter)?;
        let retry = package.retry.as_ref()?;
        retry.met(failure, took_ms).map(|cause| (cause, retry.after()))
    }

    /// A turn called off during the wait is not tried again.
    pub(crate) async fn try_again(
        &self,
        turn: &TurnInfo,
        (cause, after): (Cause, Duration),
        failure: &Failure,
        cancel: &Cancel,
    ) -> bool {
        let mut data = json!({ "after_ms": after.as_millis() as u64, "error": failure.message });
        // Existing boards keep their history template, which names the file.
        match cause {
            Cause::File(file) => data["file"] = json!(file),
            Cause::Renewal => {
                data["file"] = json!("its shared sign-in");
                data["renewal"] = json!(true);
            }
        }
        self.said_again(turn, data).await;
        tokio::select! {
            () = self.inner.journal.clock().sleep(after) => !cancel.is_cancelled(),
            () = cancel.cancelled() => false,
        }
    }

    /// Only the last attempt's sign-in matters here. A retry may have
    /// drawn a different one from the pool.
    pub(crate) fn renewal_error(&self, slot: &Slot, held: Option<&str>, message: &str) -> String {
        let adapter = &slot.adapter;
        if let Some(name) = held {
            return format!(
                "{message}. The factory's `{adapter}` sign-in `{name}` failed. Run `{} help signin` \
                 to see how to replace it.",
                brand::CLI
            );
        }
        let package = self.extension(adapter);
        let program = package.as_ref().map_or(adapter.as_str(), |package| package.program.as_str());
        format!(
            "{message}. The person running the daemon must sign in again for `{adapter}`. \
             Run `{program}` as that person, sign in, then retry the turn."
        )
    }

    /// Says on the turn, and on the card its conversation is about, that
    /// it is tried again.
    async fn said_again(&self, turn: &TurnInfo, mut data: Value) {
        for (name, value) in [("slot", &turn.slot), ("turn", &turn.id), ("thread", &turn.thread)] {
            data[name] = json!(value);
        }
        // On the card the conversation is about, a line of its history.
        if let Some(card) = deciding::spent::card_in(&turn.thread) {
            data["card"] = json!(card);
        }
        self.said_of(turn, "agent.turn.again", data).await;
    }
}

/// Only the conversation already in hand can be resumed across tries.
/// Its charge is always relative to the start of the turn. All other
/// conversations and per-try charges are independent.
#[derive(Default)]
pub(crate) struct Usage {
    resumed: Option<f64>,
    separate: Option<f64>,
    input: u64,
    output: u64,
}

impl Usage {
    pub(crate) fn record(&mut self, reply: &Reply, cost: Option<f64>, resumed_total: bool) {
        self.input = self.input.saturating_add(reply.input_tokens);
        self.output = self.output.saturating_add(reply.output_tokens);
        if let Some(cost) = cost {
            if resumed_total {
                self.resumed = Some(cost);
            } else {
                *self.separate.get_or_insert(0.0) += cost;
            }
        }
    }

    pub(crate) fn apply(self, reply: &mut Reply) {
        reply.input_tokens = self.input;
        reply.output_tokens = self.output;
        reply.cost_total_usd = None;
        reply.cost_usd = self.separate.into_iter().chain(self.resumed).reduce(|a, b| a + b);
    }
}
