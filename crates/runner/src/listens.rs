//! The waits of one answer are written down before anything else of it
//! is begun.
//!
//! The steps of an answer are begun side by side, and a wait in it is
//! often for what another of them brings about: the question asked, the
//! thing started. Where a wait listens from is written with its row as it
//! begins ([`crate::intrinsic::begins`]). Written beside the others, a
//! step could have acted, and been answered, before the wait's row was
//! there; stopped then, the wait was decided anew when the run was taken
//! up, listened from that moment, and never heard the answer. So every
//! wait of the answer has its row first, and no step of it, a wait that
//! says something itself included, does anything before they all have
//! (card 1567).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::sync::watch;

/// How many waits of an answer are not written down yet.
pub(crate) struct Listens {
    left: watch::Sender<usize>,
    refused: AtomicBool,
}

impl Listens {
    /// For an answer with `waits` waits in it.
    pub(crate) fn of(waits: usize) -> Arc<Listens> {
        Arc::new(Listens { left: watch::Sender::new(waits), refused: AtomicBool::new(false) })
    }

    /// What one of its waits is handed as it is begun.
    pub(crate) fn one(self: &Arc<Listens>) -> Listening {
        Listening(self.clone())
    }

    /// Waits until each is written down, or ended without (passed over by
    /// its own condition, called off). False where the journal would not
    /// take one: its run is failing, and nothing more of the answer is
    /// begun.
    pub(crate) async fn all(&self) -> bool {
        // Its sender is here, so it is never closed.
        let _ = self.left.subscribe().wait_for(|left| *left == 0).await;
        !self.refused.load(Ordering::SeqCst)
    }
}

/// One wait's part in it: over once it is written down, or let go of.
pub(crate) struct Listening(Arc<Listens>);

impl Listening {
    /// It is written down: waits for the others, as [`Listens::all`].
    pub(crate) async fn written(self) -> bool {
        let of = self.0.clone();
        drop(self);
        of.all().await
    }

    /// The journal would not take it.
    pub(crate) fn refused(self) {
        self.0.refused.store(true, Ordering::SeqCst);
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        self.0.left.send_modify(|left| *left -= 1);
    }
}
