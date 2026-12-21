//! What is said of a table that somebody removed into the Trash, or gave
//! back from it (`crate::tabled`): each in the write that takes its row out
//! of the project's tables or puts it back, beside what the Trash says of
//! its own row (`trash.put`, `trash.restored`), and heard by whoever may
//! read the table's rows, a private one's by whoever holds its scope. And
//! what of a project given back did not come back with it (`trash.left`),
//! heard by whoever may read projects.

use behaviour::EventSpec;
use behaviour::ValueType::*;

pub fn events() -> Vec<EventSpec> {
    let table = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary)
            .field("project", String, "the project")
            .field("name", String, "the table, by its name")
            .field("store", String, "where its rows are kept: `local`, `files`, `documents` or `mockups`")
            .field("trash", String, "what it is in the Trash, by its id")
            .field("by", String, "who did it, as an actor")
            // The table gone or back: a live view of it ends, or is read again whole (card 947, L1).
            .of_table()
    };
    let all = vec![
        table(
            "collection.removed",
            "Somebody removed a table, a library or mockups into the Trash: it is listed and read nowhere until \
             it is given back, its rows, their histories and its views kept as they were, and a library's \
             documents moved with it into the Trash.",
        )
        .field("rows", Int, "how many rows it had, a library's or mockups' none counted"),
        table(
            "collection.restored",
            "A table, a library or mockups was given back from the Trash, whole, where it was: its rows, their \
             histories and its views as they were when it was removed.",
        ),
    ];
    let mut all = behaviour::events::heard(all, &[("collection", "records:read")]);
    all.extend(behaviour::events::heard(
        vec![
            EventSpec::new(
                "trash.left",
                "A project came back from the Trash without some of what went with it, which is kept with the \
                 project (`kv` `trash-left`, by the entry) and never tried again by itself.",
            )
            .field("project", String, "the project")
            .field("trash", String, "the entry it came back from, by its id")
            .field("left", List, "what did not come back, a sentence each"),
        ],
        &[("trash", "projects:read")],
    ));
    all
}
