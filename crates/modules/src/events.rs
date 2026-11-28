//! What is said of the behaviours the factory keeps, where it is said
//! (`kept`): a version loaded, and which version is current. Each is said
//! in the write that keeps its row, and heard by whoever may read
//! blueprints and what they do.

use behaviour::EventSpec;
use behaviour::ValueType::*;

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "behaviour.loaded",
            "A behaviour was loaded and kept as a version of its own: its text read, compiled, its meta checked \
             and its cases run. What begins after asks the version that is current.",
        )
        .field("name", String, "what the behaviour is called")
        .field("version", String, "which version this is: what its meta says, or its text's hash")
        .field("kind", String, "what it is written as: script, typescript or module")
        .maybe("by", String, "who loaded it, as an actor"),
        EventSpec::new(
            "behaviour.current",
            "Which version of a behaviour is current: the one what begins from now on asks. A running instance \
             keeps the version it began with.",
        )
        .field("name", String, "what the behaviour is called")
        .field("version", String, "the version that is current now")
        .maybe("was", String, "the version that was current before, where one was")
        .maybe("by", String, "who made it current, as an actor"),
    ];
    behaviour::events::heard(all, &[("behaviour", "blueprints:read")])
}
