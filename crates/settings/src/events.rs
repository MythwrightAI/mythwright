//! What is said of a project's settings files (`crate`): that one was
//! applied to the rows, that one was written from them, and that one
//! and the rows were both changed and neither was written over the
//! other. Each is said in the journal that keeps the project's records,
//! in the write that keeps which version of the rows the file says, and
//! heard by whoever may read records. None carries a row: what a row
//! says is told by its own `record.*`, in the same write.

use behaviour::EventSpec;
use behaviour::ValueType::*;

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "definition.applied",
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
            "definition.written",
            "A settings file of a project was written from its rows, which had changed since it was last written, \
             or which it was first asked for.",
        )
        .field("project", String, "the project")
        .field("kind", String, "which file")
        .field("path", String, "where the file is, from the top of the project's folder")
        .field("version", Int, "the version of the rows it says"),
        EventSpec::new(
            "definition.differs",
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
            "definition.refused",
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
            "definition.followed",
            "A project's settings files are followed as they change, applied as whoever turned that on with less \
             than they hold, or are no longer.",
        )
        .field("project", String, "the project")
        .field("on", Bool, "whether they are followed now")
        .field("by", String, "who turned it on or off, as an actor"),
    ];
    behaviour::events::heard(all, &[("definition", "records:read")])
}
