//! Wait out a file or sign-in failure once, recording the reason on the turn and card.

use std::time::Duration;

use extensions::retried::Cause;
use kernel::Cancel;
use serde_json::json;

use crate::{Agents, Failure, Reply, Slot, TurnInfo};

impl Agents {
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
        let mut data = json!({
            "slot": turn.slot, "turn": turn.id, "thread": turn.thread,
            "after_ms": after.as_millis() as u64, "error": failure.message,
        });
        // Existing boards keep their history template, which names the file.
        match cause {
            Cause::File(file) => data["file"] = json!(file),
            Cause::Renewal => {
                data["file"] = json!("its shared sign-in");
                data["renewal"] = json!(true);
            }
        }
        // On the card the conversation is about, a line of its history.
        if let Some(card) = deciding::spent::card_in(&turn.thread) {
            data["card"] = json!(card);
        }
        self.said_of(turn, "agent.turn.again", data).await;
        tokio::select! {
            () = self.inner.journal.clock().sleep(after) => !cancel.is_cancelled(),
            () = cancel.cancelled() => false,
        }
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
