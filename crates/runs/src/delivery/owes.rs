//! Whether a handler has taken everything of one journal that it was
//! handed before some event, for handlers that take what they hear in
//! the order it was said (`crate::written`).
//!
//! What a handler is handed waits in its tray, or in the journal for it
//! to read, and it takes it one event at a time. Nothing that was not for
//! it is ever handed to it, so a handler that nothing before an event was
//! for owes nothing before it as soon as what hands out events has got
//! that far, whether or not it has been woken since.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use tokio::sync::Notify;

use super::Waiter;

/// How far what hands out a journal's events has got: everything up to
/// here that was for a handler listening then is in its tray, has been
/// taken, or was there to read in the journal when it began to listen.
#[derive(Default)]
pub(super) struct Routed {
    to: AtomicU64,
    /// Told each time it moves.
    moved: Notify,
}

impl Routed {
    pub(super) fn to(&self, seq: u64) {
        if self.to.fetch_max(seq, Ordering::SeqCst) < seq {
            self.moved.notify_waiters();
        }
    }
}

/// What one handler still owes of one journal: what it has in hand or in
/// its tray, and what it is still to read there.
#[derive(Clone)]
pub struct Owes {
    waiter: Arc<Waiter>,
    routed: Arc<Routed>,
}

impl Owes {
    pub(super) fn of(waiter: Arc<Waiter>, routed: Arc<Routed>) -> Owes {
        Owes { waiter, routed }
    }

    /// Waits until the handler owes nothing before `seq`: everything of
    /// this journal before it that was for the handler, the handler has
    /// done with (run it, written its run in its turn by a key, or passed
    /// it over), or it listens no more.
    pub async fn none_before(&self, seq: u64) {
        loop {
            let mut passed = std::pin::pin!(self.waiter.passed.notified());
            let mut moved = std::pin::pin!(self.routed.moved.notified());
            passed.as_mut().enable();
            moved.as_mut().enable();
            if self.clear_before(seq) {
                return;
            }
            tokio::select! {
                () = passed => {}
                () = moved => {}
            }
        }
    }

    fn clear_before(&self, seq: u64) -> bool {
        let routed = self.routed.to.load(Ordering::SeqCst) + 1 >= seq;
        let tray = self.waiter.tray.lock().expect("tray lock");
        let handed = || tray.events.iter().all(|event| event.seq <= tray.read_to || event.seq >= seq);
        tray.gone || (routed && !tray.overflowed && tray.first >= seq && handed())
    }
}
