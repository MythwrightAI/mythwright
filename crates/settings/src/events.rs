//! What is said of a project's settings files (`crate`): that one was
//! applied to the rows, that one was written from them, and that one
//! and the rows were both changed and neither was written over the
//! other. Each is said in the journal that keeps the project's records,
//! in the write that keeps which version of the rows the file says, and
//! heard by whoever may read records. None carries a row: what a row
//! says is told by its own `record.*`, in the same write. Beside them,
//! the factory's own saying that a row of a project's triggers is due
//! (`pipeline.due`, [`crate::due`]), heard by whoever may read blueprints.

use behaviour::EventSpec;
use behaviour::ValueType::*;

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "settings.applied",
            "A settings file of a project was applied: every row it adds, changes and takes away was written, with \
             its own `record.*`, in the one write this is said in, and the rows are at a new version.",
        )
        .field("project", String, "the project")
        .field("kind", String, "which file: `team`, `board`, `pipelines` or `hosting`")
        .field("path", String, "where the file is, from the top of the project's folder")
        .field("version", Int, "the version the rows are at now")
        .field("added", Int, "how many rows were added")
        .field("changed", Int, "how many rows were changed")
        .field("removed", Int, "how many rows were taken away, into the Trash")
        .field("over", Bool, "whether it was applied over what changed in the rows since the version it was written from")
        .field("by", String, "who applied it, as an actor"),
        EventSpec::new(
            "settings.written",
            "A settings file of a project was written from its rows, which had changed since it was last written, \
             or which it was first asked for.",
        )
        .field("project", String, "the project")
        .field("kind", String, "which file")
        .field("path", String, "where the file is, from the top of the project's folder")
        .field("version", Int, "the version of the rows it says"),
        EventSpec::new(
            "settings.differs",
            "A settings file of a project and its rows were both changed since the file was last written, or the \
             file was changed and not applied: neither was written over the other. Said once for each way the \
             file differs.",
        )
        .field("project", String, "the project")
        .field("kind", String, "which file")
        .field("path", String, "where the file is, from the top of the project's folder")
        .field("version", Int, "the version the rows are at")
        .field("rows", Bool, "whether the rows changed too, since the file was last written"),
        EventSpec::new(
            "settings.refused",
            "A settings file of a project whose files are followed was heard changed and refused: nothing of it was \
             written, and the file stays as it was written. Said once for each text so refused, and in the \
             project's channel.",
        )
        .field("project", String, "the project")
        .field("kind", String, "which file")
        .field("path", String, "where the file is, from the top of the project's folder")
        .field("version", Int, "the version the rows are at")
        .field("why", String, "what is wrong, each sentence naming its line"),
        EventSpec::new(
            "settings.followed",
            "A project's settings files are followed as they change, applied as whoever turned that on with less \
             than they hold, or are no longer.",
        )
        .field("project", String, "the project")
        .field("on", Bool, "whether they are followed now")
        .field("by", String, "who turned it on or off, as an actor"),
        EventSpec::new(
            crate::expiring::EXPIRED,
            "A window of the rows of a table a pipeline fills, not written for the days its contract keeps them \
             (`[keep]`), went to the Trash as one entry, in the one write that says this (`fill.expire`, on the \
             project's night): nothing is said of each row.",
        )
        .field("project", String, "the project")
        .field("pipeline", String, "the pipeline, by its name")
        .field("table", String, "the table")
        .field("instance", String, "the process that asked it: the project's night")
        .field("window", Int, "which window of the night's for the table, from 1")
        .field("rows", Int, "how many rows went")
        .field("trash", String, "the entry of the Trash they are in; nothing where the factory keeps nothing deleted")
        .maybe("doing", String, "which of the things done under its step's name sent them"),
        EventSpec::new(
            crate::retained::RETAINED,
            "A window of the rows of a table a retention pipeline keeps to its last days, past them, went to the \
             Trash as one entry (or for good, where the pipeline says so), in the one write that says this \
             (`retain.round`, a round of `std/retain`): nothing is said of each row.",
        )
        .field("project", String, "the project")
        .field("pipeline", String, "the pipeline, by its name")
        .field("credit", String, "what it was done for, as the factory's own doing: the pipeline, by its name")
        .field("table", String, "the table")
        .field("instance", String, "the process whose round it was")
        .field("window", Int, "which window of the round's, from 1")
        .field("rows", Int, "how many rows went")
        .maybe("trash", String, "the entry of the Trash they are in; not said where they went for good")
        .maybe("doing", String, "which of the things done under its step's name sent them"),
        EventSpec::new(
            crate::fills::incomplete::INCOMPLETE,
            "A pipeline that fills a table was turned on, and what was said while it was paused may not all be \
             filled: its fill's place was behind what the journal had taken out (a pause longer than it keeps \
             what was said), or an earlier version had stopped its fill and kept no place. Said once it is on, \
             never with how many, under the process that fills it: its page says it from then.",
        )
        .field("project", String, "the project")
        .field("pipeline", String, "the pipeline, by its name")
        .field("row", String, "the pipeline's row, by its id")
        .field("instance", String, "the process that fills it")
        .field("said", String, "the sentence its page and whoever turned it on are told"),
        EventSpec::new(
            crate::due::DUE,
            "The time of day a row of a project's triggers goes by came, said by the factory itself \
             (`triggers.due`, asked by `std/pipeline-at`), for what started that to run the row's pipeline \
             (`std/pipeline`, `std/synced`, `std/retain`, each hearing its own). A time that came while the factory \
             was stopped is said once, as it is back.",
        )
        .field("project", String, "the project whose triggers the row is of")
        .field("row", String, "the row, by its id")
        .maybe("at", Any, "when it came, as the time of day it waited for said"),
    ];
    behaviour::events::heard(
        all,
        &[
            ("settings", "records:read"),
            (crate::expiring::EXPIRED, "records:read"),
            (crate::retained::RETAINED, "records:read"),
            (crate::fills::incomplete::INCOMPLETE, "records:read"),
            (crate::due::DUE, "blueprints:read"),
        ],
    )
}
