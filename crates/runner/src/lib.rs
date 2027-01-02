//! The conductor runs behaviours.
//!
//! It turns what an instance runs ([`runs::Shape`], made from what a
//! behaviour says of itself) into something that happens:
//! instances with durable state, runs of their step graphs, and handlers
//! that react to events for as long as an instance lives. Everything it does
//! is recorded in the journal first, which is what makes it restartable: stop
//! it at any point, start it again, and it carries on.
//!
//! The conductor has no opinions about what work *is*. Building, hosting,
//! talking to agents, moving cards on a board: those are [`Action`]s that the
//! crates above register. This crate only knows how to run a graph of them
//! reliably.

mod actedin;
mod action;
mod anew;
mod applied;
mod asked;
mod beside;
mod carry;
mod child;
mod comparing;
pub mod copy;
mod current;
mod declared;
pub mod deepest;
mod door;
mod downgraded;
mod elsewhere;
mod engine;
pub mod environs;
pub mod events;
mod handled;
mod heldtime;
mod holding;
mod hooks;
mod intrinsic;
mod labelled;
mod labels;
mod left;
pub mod letgo;
mod listens;
mod meets;
mod owed;
pub mod profile;
mod quieted;
mod reach;
mod refused;
mod routed;
mod run;
mod set;
mod settle;
mod state;
mod step;
mod supervised;
mod taken_up;
mod task;
mod tracked;
mod trigger;
mod unbegun;
mod update;
mod upgraded;
mod waited;
pub mod whose;
mod why;
pub mod words;

/// What a run holds back from its rows until its next write is of what
/// the runner keeps ([`runs::held`]): here under the name it always had.
pub(crate) use runs::held;

/// Turns taken by key, and work done whole once it is begun, are of what
/// the runner keeps ([`runs::turns`], [`runs::whole`]), handed the engine
/// as what begins a task ([`runs::Hands`]): here under the names they
/// always had.
pub(crate) use runs::{turns, whole};

/// Getting an event to the handlers it is for is of what the runner keeps
/// ([`runs::delivery`]), handed the engine: here under the names it always
/// had.
pub(crate) mod delivery {
    pub(crate) use runs::delivery::{Deliveries, PLACES_KEPT, Wanted};
    pub(crate) type Inboxes = runs::delivery::Inboxes<crate::Engine>;
}

/// Who a pool gives a place to is a function of plain values, and is the
/// kernel's: here under the names the runner always gave it. `pool.turn`,
/// which asks it for a behaviour, is `blocks`'.
pub mod pool {
    pub use kernel::pool::*;
}

pub use action::{
    Action, ActionCx, ActionError, ActionResult, Brought, FailureKind, Registry, RemoteCall, check_args,
};
pub use comparing::{Chosen, Compared, Start, Starts};
pub use declared::WhoseNamed;
pub use downgraded::Downgraded;
pub use elsewhere::Placed;
pub use engine::{Applied, Apply, Engine, Remote, StopHook, WorkdirUse, WorkdirUses, Workdirs};
pub use holding::{AROUND, AroundHold, AtWork, Hold, How, InHand, Stands};
pub use owed::{Keeping, OWN as PASSED_ON};
pub use quieted::Quieted;
pub use reach::Refused;
pub use runs::delivery::PLACES_KEPT;
pub use runs::held::{BESIDE as WRITTEN_BESIDE, Quiet, holds};
pub use runs::sink::Forward;
pub use runs::{
    Definition, InstanceStatus, ProcessFilter, ProcessInfo, RunInfo, RunStatus, Started, StepInfo,
    StepStatus, Version,
};
pub use runs::{LOOKED_UP, behaviour_kept};
pub use supervised::Supervisors;
pub use taken_up::HowFar;
pub use update::Took;
pub use waited::AtBound;
pub use why::reason;

/// What the runner's machinery that came out of it is handed in place of
/// the engine ([`runs::Hands`]): a task begun is one of the conductor's
/// own, and none is begun by one that was halted.
impl runs::Hands for Engine {
    fn spawn(&self, work: impl std::future::Future<Output = ()> + Send + 'static) {
        Engine::spawn(self, work)
    }

    fn store(&self) -> &runs::Store {
        &self.inner.store
    }
}
