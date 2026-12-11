//! Where a table's rows come from beside what is said (an event, which
//! `settings::fills` keeps): for now, a file of a project, made a table
//! by smart connect (`std/connect`, cards 808, 821 and 822 of the
//! pipelines' design), once or kept in sync: read again by its key each
//! time somebody asks (Sync now, [`sync`], [`synced`]), and by itself, on
//! a timer, at a time of day or as the file changes ([`timed`]). A
//! person asks for a file ([`Connects::ask`]); the blueprint reads it
//! ([`read`]), guesses a contract with no agent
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
pub mod items;
pub mod load;
pub mod read;
pub mod sync;
pub mod synced;
pub mod timed;

pub use door::{BLUEPRINT, Connects, Deciding, Decision, reads_whole};

/// Says what this crate emits, and the actions smart connect decides: a
/// file kept in sync as it changes is followed through `watch`, and a
/// round due before the daemon `began` was due while it was stopped. What
/// `hosting` keeps of a project's secrets is the key a column of items kept
/// hashed is hashed with (card 1206, T6).
pub fn register(
    registry: &mut runner::Registry,
    studio: &studio::Studio,
    (hosting, began): (&hosting::Hosting, i64),
) {
    registry.emits(events::events());
    actions::register(registry, studio);
    sync::register(registry, studio);
    items::register(registry, studio, hosting);
    timed::register(registry, studio, (hosting.watch(), began));
}
