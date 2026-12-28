//! One test binary for the crate; add modules here.
//!
//! What an automation says and when it acts are plain values, with their
//! cases in the studio suite (`automated.rs`); making one, acting and what
//! it does through the daemon are played in the API suite (`automations.rs`).

mod hiddenagents;
mod hiddenrows;
#[path = "../../../runs/tests/suite/plan.rs"]
pub mod plan;

#[test]
fn what_is_said_as_one_acts_is_described() {
    let topics: Vec<String> = automations::events::events().into_iter().map(|one| one.topic).collect();
    assert_eq!(topics, [automations::events::ACTED]);
}
