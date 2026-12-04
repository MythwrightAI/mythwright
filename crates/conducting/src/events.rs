//! What the conductors say.

use behaviour::EventSpec;
use behaviour::ValueType::*;

/// Said in the write that has a conductor look after a process.
pub const ADOPTED: &str = "process.adopted";

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(ADOPTED, "A conductor took up a process that nothing live looked after.")
            .field("process", String, "the process, by its instance's id")
            .field("conductor", String, "the conductor that looks after it now, by its instance's id")
            .maybe("project", String, "the process's project; none for what is nobody's"),
    ];
    behaviour::events::heard(all, &[("process", "blueprints:read")])
}
