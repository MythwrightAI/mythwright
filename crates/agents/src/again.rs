//! Wait out a file or sign-in failure once, recording the reason on the turn and card.

use std::time::Duration;

use extensions::retried::Cause;
use kernel::Cancel;
use serde_json::json;

use crate::{Agents, Failure, Slot, TurnInfo};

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
}
