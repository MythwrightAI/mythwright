//! What smart connect says. Each is under `project.`, a namespace only
//! the system says under, so that nobody says one from outside (`mw
//! emit`): a decision heard by the run that waits for it is a person's at
//! the door, never a script's. What one says of a row's values it says
//! only of a table that is not kept private: a private one's by counts alone.

use behaviour::EventSpec;
use behaviour::ValueType::*;

/// The proposal waits for the person who asked.
pub const PROPOSED: &str = "project.connect.proposed";
/// The person approved it, or declined it.
pub const DECIDED: &str = "project.connect.decided";
/// A window of rows was laid down, in the write that laid it.
pub const LOADED: &str = "project.connect.loaded";

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            PROPOSED,
            "A file's contract was proposed (by an agent, or guessed with none) and waits for whoever asked to \
             approve it, change it or decline it (`std/connect`).",
        )
        .field("project", String, "the project")
        .field("instance", String, "what connects it")
        .field("run", String, "its run")
        .field("path", String, "the file, from the top of the project's folder")
        .field("pipeline", String, "what the pipeline is to be called")
        .field("table", String, "the table it is to make")
        .field("by", String, "the agent that proposed it, by its name; empty where none did")
        .field("floor", Bool, "whether it is the factory's own guess, no agent having proposed better"),
        EventSpec::new(
            DECIDED,
            "Whoever asked for a file to be connected approved its contract, as it was or as they changed it, or \
             declined it; the run that waits for it goes on (`std/connect`).",
        )
        .field("project", String, "the project")
        .field("instance", String, "what connects it")
        .field("approved", Bool, "whether it was approved")
        .field("contract", String, "the contract approved, as TOML; empty where declined")
        .field("why", String, "why it was declined, in their words; empty where not said")
        .field("by", String, "who decided, as an actor"),
        EventSpec::new(
            LOADED,
            "A window of a file's rows was laid down in its table, in the one write that says this (`source.load`, \
             `std/connect`): so a load stopped anywhere goes on after the last window said.",
        )
        .field("project", String, "the project")
        .field("instance", String, "what connects it")
        .field("table", String, "the table")
        .field("window", Int, "which window, from 1")
        .field("through", Int, "how many of the file's rows have been read once it is laid")
        .field("added", Int, "how many rows it added")
        .field("refused", Int, "how many values or rows it left out")
        .maybe("left", List, "what it left out, each `{ row, field, why }`, where the table is not kept private")
        .maybe("shown", List, "the first window's first rows as added, each `{ id, fields }`, where not private")
        .maybe("doing", String, "which of the things done under its step's name laid it"),
    ];
    behaviour::events::heard(all, &[("project.connect", "records:read")])
}
