//! What the keeper of the Agent requests says beside the rows it writes, whose own events (`record.created`,
//! `record.updated`) say each: the rows asked before the days the factory keeps them, sent to the Trash. Heard by
//! whoever may read the agents.

use behaviour::EventSpec;
use behaviour::ValueType::*;

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "agent.requests.expired",
            "Rows of the Agent requests asked before the days the factory keeps them went to the Trash, a window \
             of them in one write.",
        )
        .field("rows", Int, "how many went")
        .maybe("trash", String, "their entry in the Trash, where the factory keeps what is deleted"),
    ];
    behaviour::events::heard(all, &[("agent", "agents:read")])
}
