//! The building blocks the runner used to bring itself.
//!
//! Three actions belong to no part of the factory above the runner, and
//! were registered by it: `pool.turn` ([`pool`]), `text.put` ([`words`])
//! and `profile.set` ([`profile`]); a fourth asks the runner what a
//! project's environments are and makes those it lacks,
//! `environment.ensure` ([`environed`]), which is what a new project's
//! environments are made ready by; a fifth says a project's feature
//! flag in one of its environments, `flag.set` ([`flagged`]); and a sixth
//! says what day it is in a zone, and the day so many after it,
//! `day.after` ([`days`]). Each is an action like any
//! other crate's: it is handed an [`runner::ActionCx`] and asks the
//! engine what anybody may ask it. So they are here, outside the runner,
//! and whatever makes a registry for a factory adds them ([`register`]).
//!
//! Who a pool gives a place to is `kernel::pool`, a function of plain
//! values, and what parts come to is [`parts`]. Words the daemon tells
//! agents itself, found and filled as the runner finds words, are
//! [`told`]. The variables of the
//! profile are the engine's to keep (`Engine::set_variables`). What is
//! here is the asking: what a behaviour hands, what it is handed back,
//! and the little each needs of the engine to answer.

pub mod council;
pub mod days;
pub mod environed;
pub mod flagged;
pub mod operation;
pub mod parts;
pub mod pool;
pub mod profile;
pub mod told;
pub mod words;

use runner::Registry;

/// Adds all of them to what a behaviour can decide.
pub fn register(registry: &mut Registry) {
    profile::register(registry);
    profile::register_change(registry);
    days::register(registry);
    operation::register(registry);
    environed::register(registry);
    flagged::register(registry);
    pool::register(registry);
    words::register(registry);
}
