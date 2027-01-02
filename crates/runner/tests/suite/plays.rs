//! Runs a behaviour decides, stopped anywhere and started again.
//!
//! Each is the least behaviour that does what it is about, played by
//! [`crate::anywhere`]: once with nothing in its way, held to what it is
//! meant to come to, and once for every place it passed with the conductor
//! stopped there. No place is left out: one where it does not come to the
//! same is a fault to put right, in the runner or in the play.

use serde_json::Value;

// One conductor stopped alone, and what one asks of another.
pub(crate) mod alone;
// Runs a behaviour decides.
mod asked;
// What a decision says beside its action, and what a run does as it ends.
mod around;
// What is written down and not yet begun as the conductor stops.
mod begun;
// What is called by a name a decision was told, and what keeps nothing.
mod chained;
// What a comparison starts in place of a name.
pub(crate) mod compared;
// What a behaviour starts and calls.
mod children;
// What a behaviour that stands hears.
pub(crate) mod choices;
mod handlers;
// What a handler paused by its settings takes, and when.
pub(crate) mod held;
mod paused;
// What is stopped, and what is done as something stops, fails or is carried.
mod stopped;
// What a decision leaves behind, and what takes nothing in once called off.
pub(crate) mod left;
// What a behaviour's meta says, and what its decisions fill from the run.
mod meta;
// What asks for something while it is being stopped.
pub(crate) mod meets;
// What a run's own decisions do.
pub(crate) mod steps;
// What a wait says that could not test what it heard.
mod untested;
// What a behaviour waits for.
mod waits;
// What a wait hears of the step decided beside it.
pub(crate) mod listened;
// Whose events a behaviour hears and says.
mod whose;
// Runs that take turns, each judged when its turn comes.
mod turns;
// Who looks after an instance, as it is made and taken up.
pub(crate) mod supervised;
// What a behaviour hears only of its own tree.
mod tree;

use behaviour::Shipped;

use crate::anywhere::Found;

/// The behaviours the plays play, beside those of [`crate::behaved`].
pub(crate) fn behaviours(shipped: &mut Shipped) {
    alone::behaviours(shipped);
    held::behaviours(shipped);
    choices::behaviours(shipped);
    around::behaviours(shipped);
    begun::behaviours(shipped);
    chained::behaviours(shipped);
    children::behaviours(shipped);
    compared::behaviours(shipped);
    handlers::behaviours(shipped);
    paused::behaviours(shipped);
    left::behaviours(shipped);
    listened::behaviours(shipped);
    meta::behaviours(shipped);
    meets::behaviours(shipped);
    steps::behaviours(shipped);
    stopped::behaviours(shipped);
    untested::behaviours(shipped);
    waits::behaviours(shipped);
    whose::behaviours(shipped);
    turns::behaviours(shipped);
    supervised::behaviours(shipped);
    tree::behaviours(shipped);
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
