//! The events the behaviours that ship emit, described where they are
//! emitted: what each carries and who may hear it.
//!
//! What a behaviour says is said through the runner's `emit`, under a
//! topic of its own choosing, and most of what these say was said by the
//! texts they stand in for before any was described. Each one described
//! here is held to what it says it carries, as every event this program
//! describes is, whatever its family; the API suite's `emitted.rs` lists
//! those not described yet, so that a new one is.

use behaviour::events::heard;
use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "card.asked",
            "A card's worker (or its planner) asked instead of going on: the card keeps who asked and the question, \
             which is said on the card naming whom it is put to, and what somebody says on the card then is the \
             answer (`std/working`, `std/proposal-round`).",
        )
        .field("card", String, "the card")
        .field("project", String, "the project whose board it is on")
        .maybe("asker", String, "the agent that asked, by its name")
        .maybe("question", String, "what it asked")
        .maybe(
            "naming",
            List,
            "the card's lead to be named first where the question is said on the card, by name, which asks it there \
             (`asks_first: card` and `asks_lead: on`); left out where nobody is to be named so",
        ),
    ];
    heard(all, &[("card", "board:read")])
}
