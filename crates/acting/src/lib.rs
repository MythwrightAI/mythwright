//! What behaviours can do with what the studio keeps: the board, records,
//! tables, what is said on them and a project's files, each an action the
//! runner does and records.
//!
//! It came out of `studio` when that was at its ceiling: what the studio
//! keeps and does is still the studio's, and what is here only reads what
//! a step was handed and asks the studio for it, as whoever applied the
//! behaviour.

mod actions;
mod attaching;
mod cards;
mod change;
mod defaults;
mod first;
mod historied;
mod pressed;
pub mod queried;
mod questioned;
mod rows;
mod said;

use runner::Registry;
use studio::Studio;

/// Adds the studio's actions to `registry`, and says what its events are:
/// what `Studio::register` did before they came here, in the same order.
pub fn register(registry: &mut Registry, studio: &Studio) {
    actions::register(registry, studio);
    studio::search::actions::register(registry, &studio.search);
    registry.emits(studio::events::events());
}
