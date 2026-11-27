//! What the behaviours that ship say, through the runner's `emit`: a
//! card handed to its stage's train and what became of it there. Heard by
//! whoever may read the board, as what is said of a card is.

use blueprint::EventSpec;
use blueprint::ValueType::*;

pub fn events() -> Vec<EventSpec> {
    let of_a_card = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary)
            .field("project", String, "the project")
            .field("train", String, "the train, `train-<column>`, by the column of its stage")
            .field("card", String, "the card")
    };
    let came = |spec: EventSpec| {
        spec.maybe("into", String, "the branch the train lands onto; empty for the project's own")
            .maybe(
                "why",
                String,
                "`conflict` or `gates` where it was refused; `stuck` or `moved` where it was left",
            )
            .maybe("said", String, "what git or the gates said; where it landed, the commit the branch is at")
            .maybe("with", String, "the first card of the train it was in")
    };
    let all = vec![
        of_a_card(
            "train.joined",
            "A card approved where its stage merges by a train (`std/merge-train`) is handed to the train, which \
             keeps it waiting until enough wait.",
        )
        .maybe("title", String, "what the card is called"),
        of_a_card(
            "train.go",
            "A card waited as long as its stage's row says (`wait`) for others to make a train: the train goes \
             with the cards waiting. Said with the card empty where somebody asked for it.",
        ),
        came(of_a_card(
            "train.landed",
            "A card's train passed its gates and the branch it lands onto was brought forward to all of it at once.",
        )),
        came(of_a_card(
            "train.refused",
            "A card's branch did not go with the others gathered before it, or the gates failed with it among \
             them (found by halving): it goes back to whoever worked it, and the rest go on.",
        )),
        came(of_a_card(
            "train.left",
            "A card's train could not land for something no card did, such as the branch refusing to move: it is \
             left for a person, with what was in the way. Or it was moved out of its stage's column while it waited \
             (`why` is `moved`), and nothing more is done with it there.",
        )),
    ];
    blueprint::events::heard(all, &[("train", "board:read")])
}
