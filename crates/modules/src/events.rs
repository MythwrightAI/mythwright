//! What is said of the behaviours the factory keeps, where it is said
//! (`kept`): a version loaded, which version is current (for the factory,
//! or for one project), and one taken away. Each is said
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
        .maybe("by", String, "who loaded it, as an actor")
        .maybe("project", String, "the project it was loaded for, where it was loaded for one")
        .maybe("replaces", String, "the version of what ships under its name that it is used in place of"),
        EventSpec::new(
            "behaviour.current",
            "Which version of a behaviour is current: the one what begins from now on asks. A running instance \
             keeps the version it began with.",
        )
        .field("name", String, "what the behaviour is called")
        .field("version", String, "the version that is current now")
        .maybe("was", String, "the version that was current before, where one was")
        .maybe("by", String, "who made it current, as an actor")
        .maybe("project", String, "the project it is current for, where it is one project's alone"),
        EventSpec::new(
            "behaviour.removed",
            "A project's own behaviour, or the factory's, was taken away: what begins from now on under its name \
             finds the factory's, or what ships. What runs the version goes on with it.",
        )
        .field("name", String, "what the behaviour is called")
        .field("version", String, "the version that was current, and is kept still")
        .maybe("project", String, "the project it was that project's own of")
        .maybe("now", String, "the version what begins from now on finds, where one is found")
        .maybe("by", String, "who took it away, as an actor"),
    ];
    behaviour::events::heard(all, &[("behaviour", "blueprints:read")])
}
