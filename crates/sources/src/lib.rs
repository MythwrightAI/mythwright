//! Where a table's rows come from beside what is said (an event, which
//! `settings::fills` keeps): for now, a file of a project, made a table
//! by smart connect (`std/connect`, cards 808 and 821 of the pipelines'
//! design), once or kept in sync: read again by its key each time somebody
//! asks (Sync now, [`sync`], [`synced`]). A person asks for a file ([`Connects::ask`]); the blueprint
//! reads it ([`read`]), guesses a contract with no agent
//! (`typed::guessed`), asks an agent for a better one, waits for the
//! person to approve it, makes the table and lays its rows down a window
//! at a time ([`load`]), and keeps the contract as the pipeline the table
//! came from, in the project's `fills`.
//!
//! What each stage does is a Rust action ([`actions`], [`load`]); the
//! order of them, and what is asked of whom, is the blueprint's.

pub mod actions;
pub mod csv;
pub mod door;
pub mod events;
pub mod load;
pub mod read;
pub mod sync;
pub mod synced;

pub use door::{BLUEPRINT, Connects, Deciding, Decision, reads_whole};

/// Says what this crate emits, and the actions smart connect decides.
pub fn register(registry: &mut conductor::Registry, studio: &studio::Studio) {
    registry.emits(events::events());
    actions::register(registry, studio);
    sync::register(registry, studio);
}
