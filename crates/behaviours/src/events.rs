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
            "stage.passed",
            "A card came to a stage that is not for it, as the stage's row says which cards it is for (`only`, \
             `skip`) or the card says which stages it skips (`skips`), and passed through its column untouched, on \
             to `to` (`std/working`, `std/reviewing`, `std/planning`; card 1145). The move that hands it on says why \
             as its note, in the card's history.",
        )
        .field("card", String, "the card")
        .field("project", String, "the project whose board it is on")
        .field("stage", String, "the stage's column it passed through")
        .field("to", String, "the column it was handed on to")
        .field("why", String, "why, as a sentence ends: `the stage skips cards of kind Bug`")
        .field("by", String, "whose say it was: `row`, the stage's row; or `card`, the card's own `skips`"),
        EventSpec::new(
            "cards.measured",
            "A card came to its board's last column, and this is what it came to, said once for a pipeline to keep as a \
             row with no program of its own, and no line of the card's history (`std/cards`, over `board.measures`): the figures `board cost` and `board \
             activity --times` give of it.",
        )
        .field("card", String, "the card")
        .field("project", String, "the project whose board it is on")
        .maybe("title", String, "what the card is called")
        .maybe("column", String, "the column it came to")
        .maybe("cost_usd", Number, "what its agents' turns cost, of those whose program said")
        .maybe("cost_unsaid", Int, "how many of its turns said nothing of what they cost")
        .maybe("turns", Int, "how many turns its agents took on it, working and answering")
        .maybe("sent", Int, "what its agents read, in tokens")
        .maybe("wrote", Int, "what its agents wrote, in tokens")
        .maybe("work_ms", Int, "how long its agents' programs were at work on it")
        .maybe("rounds", Int, "how many rounds it was worked in")
        .maybe("back", Int, "how often it was sent back")
        .maybe("verdicts", Int, "how often that was a verdict on the work: a move back whose note begins `Not a verdict:` is not")
        .maybe("added", Int, "when it was added")
        .maybe("done", Int, "when it came to the last column")
        .maybe("whole_ms", Int, "the time between")
        .maybe("columns", Object, "how long it was in each column, by the column's name, in milliseconds")
        .maybe("worked", List, "who worked it, in the order they first did")
        .maybe("helpers", Int, "how many helpers its agents' programs said they started, where their packages say how they tell")
        .maybe("helper_tokens", Int, "the tokens those helpers took, of those whose programs said: beside what its agents read and wrote, never in it"),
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
        EventSpec::new(
            "pool.released",
            "An instance gives back a place, or withdraws a request still waiting for one.",
        )
        .field("pool", String, "what the pool is called")
        .maybe("as", String, "the name holding the place, empty for the instance itself")
        .maybe("about", String, "what the request was about")
        .maybe("withdraw", String, "the name whose queued request alone is withdrawn, keeping any grant"),
        EventSpec::new(
            "pool.refused",
            "A pool turned down an ask by a name another instance had asked for first, and holds or queues it for \
             that one (`std/pool`, card 1645). Said to whoever asked, naming whose the name is: it is not kept as \
             waiting, and is told once the name is free (`pool.freed`).",
        )
        .field("pool", String, "what the pool is called")
        .field("to", String, "the instance whose ask was turned down")
        .field("as", String, "the name it asked by: for a stage, a card's id")
        .field("held_by", String, "the instance that asked for the name first, whose it is"),
        EventSpec::new(
            "pool.freed",
            "A name a pool turned down an ask for is free: given back by whoever asked for it first, or freed as \
             that one is gone (`std/pool`, card 1645). Said once to each that was turned down it, which asks again \
             itself if it still wants it; nothing is handed to it, and nobody else is told.",
        )
        .field("pool", String, "what the pool is called")
        .field("to", String, "the instance that was turned down the name")
        .field("as", String, "the name: for a stage, a card's id"),
    ];
    heard(
        all,
        &[
            ("card", "board:read"),
            ("train", "board:read"),
            ("cards", "board:read"),
            ("stage.passed", "board:read"),
            // A pool's word names instances and the names they ask by, as every other word of a pool does: whoever
            // may read blueprints and what they do hears it.
            ("pool", "blueprints:read"),
        ],
    )
}
