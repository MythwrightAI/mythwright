//! What the conductors say.

use behaviour::EventSpec;
use behaviour::ValueType::*;

/// Said in the write that has a conductor look after a process.
pub const ADOPTED: &str = "process.adopted";
/// Said in the write that decides a failure told.
pub const TOLD: &str = "process.told";
/// Said in the write that decides a failure is let be: it never stood, or a newer one stands in its place.
pub const LET_BE: &str = "process.let_be";
/// Said in the write in which a conductor takes over a failure nothing live looked after.
pub const TAKEN_OVER: &str = "process.taken_over";

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(ADOPTED, "A conductor took up a process that nothing live looked after.")
            .field("process", String, "the process, by its instance's id")
            .field("conductor", String, "the conductor that looks after it now, by its instance's id")
            .maybe("project", String, "the process's project; none for what is nobody's"),
        EventSpec::new(TOLD, "A conductor decided that a process it looks after, which had stood and then failed, is told.")
            .field("process", String, "the process, by its instance's id")
            .field("conductor", String, "the conductor that decided it")
            .maybe("project", String, "the process's project; none for what is nobody's"),
        EventSpec::new(LET_BE, "A conductor decided that a process it looks after that failed is let be: it never stood, or a newer one stands in its place.")
            .field("process", String, "the process, by its instance's id")
            .field("conductor", String, "the conductor that decided it")
            .maybe("project", String, "the process's project; none for what is nobody's"),
        EventSpec::new(TAKEN_OVER, "A conductor took over a failure that nothing live looked after, as it decided it.")
            .field("process", String, "the process, by its instance's id")
            .field("conductor", String, "the conductor that looks after it now")
            .maybe("was", String, "the conductor that looked after it before, no longer live; none where nothing did")
            .maybe("project", String, "the process's project; none for what is nobody's"),
    ];
    behaviour::events::heard(all, &[("process", "blueprints:read")])
}
