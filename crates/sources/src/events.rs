//! What smart connect says, and a round of a pipeline whose event carries many items (`fill.items`). Each is under `project.`, a namespace only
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
/// A window of a round's rows was added and changed, in the write that wrote them.
pub const SYNCED: &str = "project.connect.synced";
/// A window of a round's rows was taken away into the Trash, in the write that took them.
pub const REMOVED: &str = "project.connect.removed";
/// The rows an event's list of items came to were added and changed, in the write that wrote them (card 951, O3).
pub const ITEMS: &str = "project.fill.items";
/// A file kept in sync as it changes changed, and has been quiet since.
pub const CHANGED: &str = "project.connect.changed";
/// A file kept in sync as it changes changed, and is waited on to be quiet: passed on, never kept.
pub const CHANGING: &str = "project.connect.changing";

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
        .field("floor", Bool, "whether it is the factory's own guess, no agent having proposed better")
        .maybe("asks", String, "what waits: `contract` (a table's, or a round's next version, the file's shape having changed), `changes` (a round's, its pipeline approving every one) or `removals` (more of its rows than its guard lets go)"),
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
        .field("by", String, "who decided, as an actor")
        .maybe("asks", String, "which of its waits it answers: `contract`, a round's `changes` or its `removals`; none said, a contract"),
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
        EventSpec::new(
            SYNCED,
            "A window of the rows a round of a file kept in sync adds and changes was written to its table, in the \
             one write that says this (`sync.write`, `std/connect`): so a round stopped anywhere counts what it wrote.",
        )
        .field("project", String, "the project")
        .field("instance", String, "the round")
        .field("table", String, "the table")
        .field("window", Int, "which window, from 1")
        .field("added", Int, "how many rows it added")
        .field("changed", Int, "how many rows it changed")
        .field("refused", Int, "how many rows the table refused")
        .field("overwritten", List, "the rows it changed that somebody wrote since the last round, by their ids")
        .maybe("diff", Object, "the rows added with their fields, and changed with what each was and is now, where the table is not kept private")
        .maybe("left", List, "the rows the table refused, each `{ row, field, why }`, where not private")
        .maybe("doing", String, "which of the things done under its step's name wrote it"),
        EventSpec::new(
            REMOVED,
            "A window of the rows a file kept in sync has not got was taken away from its table into the Trash, in \
             the one write that says this (`sync.remove`, `std/connect`).",
        )
        .field("project", String, "the project")
        .field("instance", String, "the round")
        .field("table", String, "the table")
        .field("window", Int, "which window, from 1")
        .field("removed", Int, "how many rows it took away")
        .field("rows", List, "each by its id, and its key where the table is not kept private")
        .maybe("doing", String, "which of the things done under its step's name took them"),
        EventSpec::new(
            ITEMS,
            "The rows a pipeline's event of many items (`[source] items`) comes to were added and changed in its \
             table, in the one write that says this (`fill.items`, `std/fill` 4): so a round stopped anywhere writes \
             nothing twice and counts what it wrote.",
        )
        .field("project", String, "the project")
        .field("instance", String, "the pipeline's process")
        .field("table", String, "the table")
        .field("added", Int, "how many rows it added")
        .field("changed", Int, "how many rows it changed")
        .field("refused", Int, "how many values or items were left out")
        .field("over", Int, "how many items were past the most one event carries, and refused")
        .maybe("left", List, "what was left out, each `{ item, field, why }`, where the table is not kept private")
        .maybe("diff", Object, "the rows added with their fields, and changed with what each was and is now, where the contract keeps history and the table is not private")
        .maybe("doing", String, "which of the things done under its step's name wrote it"),
        EventSpec::new(
            CHANGED,
            "The file of a pipeline kept in sync as it changes (`[sync] when = \"watch\"`) changed, and has been \
             quiet since (`source.follow`): `std/synced` begins a round of it, or one more after the round under way.",
        )
        .field("project", String, "the project")
        .field("pipeline", String, "the pipeline, by its row of the project's `fills`")
        .field("path", String, "the file, from the top of the project's folder"),
        EventSpec::new(
            CHANGING,
            "The file of a pipeline kept in sync as it changes changed, and a round waits for it to be quiet a \
             while first, each change beginning the while again (`source.follow`). Passed on as it is said, and never \
             kept.",
        )
        .field("project", String, "the project")
        .field("pipeline", String, "the pipeline, by its row of the project's `fills`")
        .field("path", String, "the file, from the top of the project's folder")
        .field("until", Int, "when it will have been quiet long enough, where nothing changes meanwhile, in ms"),
    ];
    behaviour::events::heard(all, &[("project.connect", "records:read"), ("project.fill", "records:read")])
}
