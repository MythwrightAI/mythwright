//! What automations say.

use behaviour::EventSpec;
use behaviour::ValueType::*;

/// Said as one that was due was done, or could not be.
pub const ACTED: &str = "automation.acted";

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(ACTED, "A table's automation was done for a row, or could not be done.")
            .field("automation", String, "the automation, by its row's id")
            .field("project", String, "the project")
            .field("collection", String, "the table")
            .field("record", String, "the row it acted on")
            .field("act", String, "which acting it was")
            .field("went", Bool, "whether everything it does was done")
            .field("came", String, "what could not be done and why; empty where everything was"),
    ];
    behaviour::events::heard(all, &[("automation", "records:read")])
}
