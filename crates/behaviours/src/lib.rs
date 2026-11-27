//! The behaviours that ship, in Rust.
//!
//! Each is a [`behaviour::Behaviour`]: what it says of itself and its
//! `next`, a pure function of what it is shown, tested as a table of
//! cases (this crate's suite). The runner asks it and does what it
//! decides (`conductor::asked`); nothing here does anything.
//!
//! A behaviour that ships stands in for a shipped blueprint of the same
//! name, under the version after the text's last, and is named with that
//! version (`std/review@12`) until it has been raced against the text
//! and taken its place (`docs/working/behaviours.md`, section 5).

pub mod review;

use std::sync::Arc;

use behaviour::Shipped;

/// Adds every behaviour that ships to `into`.
pub fn register(into: &mut Shipped) {
    into.add(Arc::new(review::Review::default()));
}

/// Every behaviour that ships.
pub fn shipped() -> Shipped {
    let mut shipped = Shipped::new();
    register(&mut shipped);
    shipped
}
