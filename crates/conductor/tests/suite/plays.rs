//! Runs a behaviour decides, stopped anywhere and started again.
//!
//! Each is the least behaviour that does what it is about, played by
//! [`crate::anywhere`]: once with nothing in its way, held to what it is
//! meant to come to, and once for every place it passed with the conductor
//! stopped there. No place is left out: one where it does not come to the
//! same is a fault to put right, in the runner or in the play.

use serde_json::Value;

// Runs a behaviour decides.
mod asked;
// Runs that take turns, each judged when its turn comes.
mod turns;

use behaviour::Shipped;

use crate::anywhere::Found;

/// The behaviours the plays play, beside those of [`crate::behaved`].
pub(crate) fn behaviours(shipped: &mut Shipped) {
    turns::behaviours(shipped);
}

fn status(found: &Found, instance: &str) -> Value {
    found.usual["instances"][instance]["status"].clone()
}

fn asked(found: &Found, what: &str) -> u64 {
    found.usual["asked"][what].as_u64().unwrap_or(0)
}

fn said(found: &Found, topic: &str) -> u64 {
    found.usual["said"][topic].as_u64().unwrap_or(0)
}
