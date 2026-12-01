//! One test binary for the crate; add modules here.
//!
//! What is here needs no daemon: what a saved request may say, how what
//! it says is written as it is sent, and what it checks of an answer. Saving, sending and keeping
//! one through the daemon is played in the API suite (`saved.rs`).

mod checks;
mod written;
