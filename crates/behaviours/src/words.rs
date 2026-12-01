//! The words the behaviours that ship ask their agents in, as files of
//! Markdown with blanks (`behaviours/std/prompts/`), built into the program
//! with them: each its name as a behaviour names it (`text.put`'s `from:`,
//! `std/prompts/review-seat.md`) and its text. A behaviour and its words
//! are released together, so nothing holds an instance to the words it
//! began with.

/// Every file of words that ships, by its name.
pub const WORDS: &[(&str, &str)] = &[
    // What an agent is asked on a card in, read by the agents (`agents::carded`) and by no behaviour.
    ("std/prompts/card.md", include_str!("../../../behaviours/std/prompts/card.md")),
    ("std/prompts/card/acts.md", include_str!("../../../behaviours/std/prompts/card/acts.md")),
    ("std/prompts/card/follows.md", include_str!("../../../behaviours/std/prompts/card/follows.md")),
    ("std/prompts/card/once.md", include_str!("../../../behaviours/std/prompts/card/once.md")),
    ("std/prompts/card/only.md", include_str!("../../../behaviours/std/prompts/card/only.md")),
    ("std/prompts/card/reads.md", include_str!("../../../behaviours/std/prompts/card/reads.md")),
    ("std/prompts/chain.md", include_str!("../../../behaviours/std/prompts/chain.md")),
    ("std/prompts/chain/answer.md", include_str!("../../../behaviours/std/prompts/chain/answer.md")),
    ("std/prompts/feature-round.md", include_str!("../../../behaviours/std/prompts/feature-round.md")),
    (
        "std/prompts/feature-round/back.md",
        include_str!("../../../behaviours/std/prompts/feature-round/back.md"),
    ),
    (
        "std/prompts/feature-round/changed.md",
        include_str!("../../../behaviours/std/prompts/feature-round/changed.md"),
    ),
    (
        "std/prompts/feature-round/gathers.md",
        include_str!("../../../behaviours/std/prompts/feature-round/gathers.md"),
    ),
    (
        "std/prompts/feature-round/new.md",
        include_str!("../../../behaviours/std/prompts/feature-round/new.md"),
    ),
    (
        "std/prompts/feature-round/planned.md",
        include_str!("../../../behaviours/std/prompts/feature-round/planned.md"),
    ),
    (
        "std/prompts/feature-round/said.md",
        include_str!("../../../behaviours/std/prompts/feature-round/said.md"),
    ),
    ("std/prompts/judge.md", include_str!("../../../behaviours/std/prompts/judge.md")),
    ("std/prompts/judge/pick.md", include_str!("../../../behaviours/std/prompts/judge/pick.md")),
    ("std/prompts/judge/scores.md", include_str!("../../../behaviours/std/prompts/judge/scores.md")),
    ("std/prompts/judge/talk.md", include_str!("../../../behaviours/std/prompts/judge/talk.md")),
    ("std/prompts/judge/talked.md", include_str!("../../../behaviours/std/prompts/judge/talked.md")),
    ("std/prompts/lane-round.md", include_str!("../../../behaviours/std/prompts/lane-round.md")),
    (
        "std/prompts/lane-round/answered.md",
        include_str!("../../../behaviours/std/prompts/lane-round/answered.md"),
    ),
    (
        "std/prompts/lane-round/back-said.md",
        include_str!("../../../behaviours/std/prompts/lane-round/back-said.md"),
    ),
    ("std/prompts/lane-round/back.md", include_str!("../../../behaviours/std/prompts/lane-round/back.md")),
    (
        "std/prompts/lane-round/blocked.md",
        include_str!("../../../behaviours/std/prompts/lane-round/blocked.md"),
    ),
    (
        "std/prompts/lane-round/discussed.md",
        include_str!("../../../behaviours/std/prompts/lane-round/discussed.md"),
    ),
    (
        "std/prompts/lane-round/in-project.md",
        include_str!("../../../behaviours/std/prompts/lane-round/in-project.md"),
    ),
    (
        "std/prompts/lane-round/in-worktree.md",
        include_str!("../../../behaviours/std/prompts/lane-round/in-worktree.md"),
    ),
    (
        "std/prompts/lane-round/new-said.md",
        include_str!("../../../behaviours/std/prompts/lane-round/new-said.md"),
    ),
    ("std/prompts/lane-round/new.md", include_str!("../../../behaviours/std/prompts/lane-round/new.md")),
    (
        "std/prompts/lane-round/on-card.md",
        include_str!("../../../behaviours/std/prompts/lane-round/on-card.md"),
    ),
    (
        "std/prompts/lane-round/planned.md",
        include_str!("../../../behaviours/std/prompts/lane-round/planned.md"),
    ),
    (
        "std/prompts/lane-round/posted.md",
        include_str!("../../../behaviours/std/prompts/lane-round/posted.md"),
    ),
    (
        "std/prompts/lane-round/resumed-said.md",
        include_str!("../../../behaviours/std/prompts/lane-round/resumed-said.md"),
    ),
    (
        "std/prompts/lane-round/resumed.md",
        include_str!("../../../behaviours/std/prompts/lane-round/resumed.md"),
    ),
    (
        "std/prompts/lane-round/unkept.md",
        include_str!("../../../behaviours/std/prompts/lane-round/unkept.md"),
    ),
    ("std/prompts/proposal-round.md", include_str!("../../../behaviours/std/prompts/proposal-round.md")),
    (
        "std/prompts/proposal-round/back-said.md",
        include_str!("../../../behaviours/std/prompts/proposal-round/back-said.md"),
    ),
    (
        "std/prompts/proposal-round/back.md",
        include_str!("../../../behaviours/std/prompts/proposal-round/back.md"),
    ),
    (
        "std/prompts/proposal-round/changed.md",
        include_str!("../../../behaviours/std/prompts/proposal-round/changed.md"),
    ),
    (
        "std/prompts/proposal-round/new.md",
        include_str!("../../../behaviours/std/prompts/proposal-round/new.md"),
    ),
    (
        "std/prompts/proposal-round/planned.md",
        include_str!("../../../behaviours/std/prompts/proposal-round/planned.md"),
    ),
    (
        "std/prompts/proposal-round/said.md",
        include_str!("../../../behaviours/std/prompts/proposal-round/said.md"),
    ),
    ("std/prompts/review-seat.md", include_str!("../../../behaviours/std/prompts/review-seat.md")),
    (
        "std/prompts/review-seat/among.md",
        include_str!("../../../behaviours/std/prompts/review-seat/among.md"),
    ),
    (
        "std/prompts/review-seat/changed.md",
        include_str!("../../../behaviours/std/prompts/review-seat/changed.md"),
    ),
    (
        "std/prompts/review-seat/in-project.md",
        include_str!("../../../behaviours/std/prompts/review-seat/in-project.md"),
    ),
    (
        "std/prompts/review-seat/in-worktree.md",
        include_str!("../../../behaviours/std/prompts/review-seat/in-worktree.md"),
    ),
    ("std/prompts/review/asks.md", include_str!("../../../behaviours/std/prompts/review/asks.md")),
    ("std/prompts/review/planned.md", include_str!("../../../behaviours/std/prompts/review/planned.md")),
    // What an agent asked to list its steps is told beside its brief, read by the agents (`agents::told`).
    ("std/prompts/steps.md", include_str!("../../../behaviours/std/prompts/steps.md")),
    ("std/prompts/turn.md", include_str!("../../../behaviours/std/prompts/turn.md")),
    ("std/prompts/turn/looked.md", include_str!("../../../behaviours/std/prompts/turn/looked.md")),
    ("std/prompts/turn/nearly.md", include_str!("../../../behaviours/std/prompts/turn/nearly.md")),
    ("std/prompts/turn/said.md", include_str!("../../../behaviours/std/prompts/turn/said.md")),
    ("std/prompts/turn/told.md", include_str!("../../../behaviours/std/prompts/turn/told.md")),
    // What an agent is asked for a visual of a page in (`std/visualise`).
    ("std/prompts/visualise.md", include_str!("../../../behaviours/std/prompts/visualise.md")),
    (
        "std/prompts/visualise/changes.md",
        include_str!("../../../behaviours/std/prompts/visualise/changes.md"),
    ),
    (
        "std/prompts/visualise/passage.md",
        include_str!("../../../behaviours/std/prompts/visualise/passage.md"),
    ),
    (
        "std/prompts/visualise/simulation.md",
        include_str!("../../../behaviours/std/prompts/visualise/simulation.md"),
    ),
    ("std/prompts/visualise/pick.md", include_str!("../../../behaviours/std/prompts/visualise/pick.md")),
    ("std/prompts/visualise/shows.md", include_str!("../../../behaviours/std/prompts/visualise/shows.md")),
    // What a project's designer is asked in (`std/design`).
    ("std/prompts/design.md", include_str!("../../../behaviours/std/prompts/design.md")),
    ("std/prompts/design/changes.md", include_str!("../../../behaviours/std/prompts/design/changes.md")),
    ("std/prompts/design/change.md", include_str!("../../../behaviours/std/prompts/design/change.md")),
    ("std/prompts/design/files.md", include_str!("../../../behaviours/std/prompts/design/files.md")),
    ("std/prompts/design/formats.md", include_str!("../../../behaviours/std/prompts/design/formats.md")),
    ("std/prompts/design/refused.md", include_str!("../../../behaviours/std/prompts/design/refused.md")),
    ("std/prompts/design/screens.md", include_str!("../../../behaviours/std/prompts/design/screens.md")),
    ("std/prompts/design/selection.md", include_str!("../../../behaviours/std/prompts/design/selection.md")),
];

/// The words that ship under `name`.
pub fn words(name: &str) -> Option<&'static str> {
    WORDS.iter().find(|(one, _)| *one == name).map(|(_, text)| *text)
}
