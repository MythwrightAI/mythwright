//! One test binary for the crate; add modules here.
//!
//! Each module is a behaviour's table of cases: what it is shown, and
//! what it answers. What the runner does with an answer is played in the
//! conductor's suite and the API's, and here only in `stages::emptied`,
//! for an order of events that needs a stage's runs held one by one.

mod builders;
mod conducted;
mod fleeted;
mod gates;
mod merged;
mod rerouting;
mod review;
mod round;
mod stages;
