//! A turn tried once more where its program met a file of its own while
//! something else was writing it (card 644): the person's own copy of the
//! program rewrites its sign-in or its settings now and then, and a turn
//! started in that moment ends at once, though nothing is wrong a moment
//! later. What such a failure looks like is its package's to say
//! (`extensions::retried`); here it is waited out once, and said on the
//! turn and on the card it is about. One that fails the same way again is
//! left as any failure is.

use std::time::Duration;

use serde_json::json;

use kernel::Cancel;

use crate::{Agents, Failure, Slot, TurnInfo};

impl Agents {
    /// The file of its program's own that a turn of `slot`, which failed as
    /// `failure` `took_ms` after its program was started, met being
    /// written, and how long to wait before it is tried again: where its
    /// package says the failure is that.
    pub(crate) fn met_written(
        &self,
        slot: &Slot,
        failure: &Failure,
        took_ms: i64,
    ) -> Option<(String, Duration)> {
        let package = self.extension(&slot.adapter)?;
        let retry = package.retry.as_ref()?;
        retry.met(failure, took_ms).map(|file| (file.to_string(), retry.after()))
    }

    /// Says that `turn` met `file` being written and is tried again, and
    /// waits `after`. Whether it waited it out: a turn called off while it
    /// waits is not tried again.
    pub(crate) async fn try_again(
        &self,
        turn: &TurnInfo,
        (file, after): (String, Duration),
        failure: &Failure,
        cancel: &Cancel,
    ) -> bool {
        let mut data = json!({
            "slot": turn.slot, "turn": turn.id, "thread": turn.thread, "file": file,
            "after_ms": after.as_millis() as u64, "error": failure.message,
        });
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
