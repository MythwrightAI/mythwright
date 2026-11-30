//! What is said of who looked at what, and of whether that is kept.
//!
//! A view is said once a viewer, a page and a half hour, in the write that
//! keeps it, heard by whoever may read the table, and of a private table
//! only by whoever holds what it is kept under (`Source::taking`): it is
//! quiet, the news of nothing that changed, and nobody is told of it in an
//! inbox. Whether views are kept is the factory's to say and is heard by
//! everyone; whether one's own are kept, by them alone.

use behaviour::EventSpec;
use behaviour::ValueType::*;

pub const VIEWED: &str = "collection.viewed";
pub const KEPT: &str = "system.views";
pub const OWN: &str = "identity.views";

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            VIEWED,
            "Somebody or an agent looked at a table or one of its records, the first time in this half hour: \
             kept for its Analytics, and heard by whoever may read the table.",
        )
        .field("project", String, "the project")
        .field("collection", String, "the table")
        .maybe("record", String, "the record looked at, where it was one and not the table")
        .field("viewer", String, "who looked, as an actor"),
        EventSpec::new(KEPT, "Whoever manages the factory said whether who looks at what is kept.")
            .field("kept", Bool, "whether views are kept from now on"),
        EventSpec::new(
            OWN,
            "Somebody said whether what they look at is kept, and shown among who looked: heard by them alone.",
        )
        .field("owner", String, "whose setting it is, as an actor")
        .field("keep", Bool, "whether their views are kept and shown"),
    ];
    behaviour::events::heard(
        all,
        &[(VIEWED, "records:read"), (KEPT, behaviour::events::ANYONE), (OWN, behaviour::events::ANYONE)],
    )
}
