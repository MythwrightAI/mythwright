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
        EventSpec::new(
            "card.left",
            "A card is left for a person: nobody is working it, and it waits where it is for somebody to take it up \
             (`std/working`, `std/reviewing`, `std/planning`, `std/proposal`); whoever the project's `tells` says is \
             told why (`std/told`).",
        )
        .field("card", String, "the card")
        .field("project", String, "the project whose board it is on")
        .maybe("why", String, "why, in the words of whoever left it: its agent's, a reviewer's, or the fleet's own")
        .maybe(
            "as",
            String,
            "which way it came to be left: `blocked`, its agent could not do what it needed; `nobody`, there was \
             nobody to give it to; `external`, it is an external agent's to take up; or the word its agent ended \
             with, `unfinished` or `cut`",
        )
        .maybe("rounds", Int, "how often it was sent back, where it is left for having been sent back as often as it may be")
        .maybe("words", String, "what it was last sent back with, there")
        .maybe(
            "agent",
            String,
            "the agent whose words `why` is, by its name, as it was when it was left: kept with what tells of it \
             (`agent` of a told line), whoever the card is given to since",
        ),
        EventSpec::new(
            "train.landed",
            "A merge train landed a card: its work is merged into the branch the train merges into, with the cards \
             that rode with it (`std/merge-train`). Said from outside too, of a train somebody's own tools ran \
             (`examples/insights`), with what those say of it.",
        )
        .maybe("card", String, "the card that landed")
        .maybe("project", String, "the project whose board it is on")
        .maybe("train", String, "the train, `train-<column>`")
        .maybe("into", String, "the branch it was merged into")
        .maybe("why", String, "nothing: what a train that did not land says why")
        .maybe("said", String, "when it landed, as the merge said it")
        .maybe("with", String, "the first card of those that rode with it")
        .maybe(
            "was",
            String,
            "the commit the branch was at before the train landed, where it was moved: what the card's merge is \
             looked for after (`place.follows`)",
        )
        .open(),
    ];
    heard(all, &[("card", "board:read"), ("train", "board:read")])
}
