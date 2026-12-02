//! What is said of running a page's blocks of code. Every one is the
//! factory's for good (`journal::HERE`): a page may be a topic, which is
//! the factory's, or a document of a project's, and what was run on it is
//! kept in one place whichever it is.

use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "code.ran",
            "A block of code on a page was run behind the wall, and its last run kept with the page: heard by \
             whoever may read the page where its project keeps runs for all (the usual), and by whoever ran it \
             alone where it keeps each to who ran it.",
        )
        .field("page", String, "the page: `topic:<id>`, or `file:<project>:<path>` for a document")
        .field("block", Int, "which block of the page that names its language, from nought")
        .field("by", String, "who ran it, as an actor")
        .maybe("project", String, "the project the page is of, where it is a project's")
        .maybe("exit", Int, "the code its program ended with, where it ended by itself")
        .field("ms", Int, "how long it ran, in milliseconds")
        .field("stopped", Bool, "whether it was stopped (its time was up) or did not build"),
        EventSpec::new(
            "code.allowed",
            "Somebody allowed something they are asked once before a block runs (running with no wall, GPU runs, \
             or a block somebody else wrote as it is now): heard by them alone.",
        )
        .field("who", String, "who allowed it, as an actor")
        .field("what", String, "`open`, `gpu`, or `theirs` with the page and the block's text it was of"),
        EventSpec::new(
            "code.shown",
            "A project was set to keep the last run of each block for whoever reads its pages, or for who ran it \
             alone: heard by whoever may read the project.",
        )
        .field("project", String, "the project")
        .field("shown", String, "`all` or `own`"),
        EventSpec::new(
            "code.tests",
            "A block's hidden tests were kept beside its page, changed or taken away: heard by whoever may read \
             the page, and saying nothing of what the tests are.",
        )
        .field("page", String, "the page: `topic:<id>`, or `file:<project>:<path>` for a document")
        .field("name", String, "the name the block's fence gives them (`tests=<name>`)")
        .field("by", String, "who kept them, as an actor")
        .field("kept", Bool, "whether there are tests of that name now, or they were taken away"),
    ];
    // Heard as a project is read; each run of a topic's page takes reading
    // records too, and one kept to who ran it, being them.
    behaviour::events::heard(all, &[("code", "projects:read")])
}
