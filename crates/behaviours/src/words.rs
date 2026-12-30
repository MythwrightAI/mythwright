//! The words the behaviours that ship ask their agents in, as files of
//! Markdown with blanks (`behaviours/std/prompts/`), built into the program
//! with them: each its name as a behaviour names it (`text.put`'s `from:`,
//! `std/prompts/review-seat.md`) and its text. A behaviour and its words
//! are released together, so nothing holds an instance to the words it
//! began with.

/// A file of `behaviours/std/prompts/`, by its name and its text.
macro_rules! shipped {
    ($file:literal) => {
        (concat!("std/prompts/", $file), include_str!(concat!("../../../behaviours/std/prompts/", $file)))
    };
}

/// Every file of words that ships, by its name.
pub const WORDS: &[(&str, &str)] = &[
    shipped!("keep-moving.md"),
    // What an agent is asked on a card in, read by the agents (`agents::carded`) and by no behaviour.
    ("std/prompts/card.md", include_str!("../../../behaviours/std/prompts/card.md")),
    ("std/prompts/card/acts.md", include_str!("../../../behaviours/std/prompts/card/acts.md")),
    ("std/prompts/card/follows.md", include_str!("../../../behaviours/std/prompts/card/follows.md")),
    ("std/prompts/card/once.md", include_str!("../../../behaviours/std/prompts/card/once.md")),
    ("std/prompts/card/only.md", include_str!("../../../behaviours/std/prompts/card/only.md")),
    ("std/prompts/card/reads.md", include_str!("../../../behaviours/std/prompts/card/reads.md")),
    ("std/prompts/chain.md", include_str!("../../../behaviours/std/prompts/chain.md")),
    ("std/prompts/chain/answer.md", include_str!("../../../behaviours/std/prompts/chain/answer.md")),
    // What the factory's conductor says once ever in its own channel, read by `std/conductor` (`Meta.words`).
    (
        "std/prompts/conductor/greeting.md",
        include_str!("../../../behaviours/std/prompts/conductor/greeting.md"),
    ),
    ("std/prompts/conductor/note.md", include_str!("../../../behaviours/std/prompts/conductor/note.md")),
    (
        "std/prompts/conductor/group-choices.md",
        include_str!("../../../behaviours/std/prompts/conductor/group-choices.md"),
    ),
    // What the factory's conductor says as a channel to make an extension in opens, and tells its agent (card 1123),
    // read by `channelled` and by no behaviour.
    (
        "std/prompts/conductor/extension.md",
        include_str!("../../../behaviours/std/prompts/conductor/extension.md"),
    ),
    (
        "std/prompts/conductor/extension-asked.md",
        include_str!("../../../behaviours/std/prompts/conductor/extension-asked.md"),
    ),
    ("std/prompts/connect.md", include_str!("../../../behaviours/std/prompts/connect.md")),
    ("std/prompts/connect/again.md", include_str!("../../../behaviours/std/prompts/connect/again.md")),
    ("std/prompts/connect/names.md", include_str!("../../../behaviours/std/prompts/connect/names.md")),
    ("std/prompts/connect/sample.md", include_str!("../../../behaviours/std/prompts/connect/sample.md")),
    ("std/prompts/connect/once.md", include_str!("../../../behaviours/std/prompts/connect/once.md")),
    ("std/prompts/connect/synced.md", include_str!("../../../behaviours/std/prompts/connect/synced.md")),
    ("std/prompts/connect-next.md", include_str!("../../../behaviours/std/prompts/connect-next.md")),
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
    // What an agent is asked to work a step of a guided process in (`std/guided-step`).
    shipped!("guided.md"),
    shipped!("guided/asked.md"),
    shipped!("guided/changes.md"),
    shipped!("guided/file.md"),
    // What a person said while a step was worked, handed to its agent to judge before its gate (card 1487).
    shipped!("guided/heard.md"),
    shipped!("guided/reasons.md"),
    // What the conductor says on a card that went past a gate without passing it (`std/ready`).
    shipped!("ready/back.md"),
    shipped!("ready/left.md"),
    shipped!("ready/let.md"),
    // What a project's tests as a gate say of a card that did not pass, or that the machine cut off (`std/tests`).
    shipped!("tests/cut.md"),
    shipped!("tests/failed.md"),
    shipped!("tests/stopped.md"),
    // What the steps of a simulation ask its agent (`std/simulate`).
    shipped!("simulate/brief.md"),
    shipped!("simulate/model.md"),
    shipped!("simulate/view.md"),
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
    ("std/prompts/visualise/asked.md", include_str!("../../../behaviours/std/prompts/visualise/asked.md")),
    // What an agent asked in a reply on a page is told of asking for a visual of it (`topics::asked`).
    ("std/prompts/page/visualise.md", include_str!("../../../behaviours/std/prompts/page/visualise.md")),
    // The same, on a page of no project, whose visual an agent of the factory makes (card 870, A2).
    (
        "std/prompts/page/visualise-factory.md",
        include_str!("../../../behaviours/std/prompts/page/visualise-factory.md"),
    ),
    (
        "std/prompts/page/visualise/section.md",
        include_str!("../../../behaviours/std/prompts/page/visualise/section.md"),
    ),
    (
        "std/prompts/page/visualise/page.md",
        include_str!("../../../behaviours/std/prompts/page/visualise/page.md"),
    ),
    // What a project's designer is asked in (`std/design`).
    ("std/prompts/design.md", include_str!("../../../behaviours/std/prompts/design.md")),
    ("std/prompts/design/changes.md", include_str!("../../../behaviours/std/prompts/design/changes.md")),
    ("std/prompts/design/change.md", include_str!("../../../behaviours/std/prompts/design/change.md")),
    ("std/prompts/design/files.md", include_str!("../../../behaviours/std/prompts/design/files.md")),
    ("std/prompts/design/formats.md", include_str!("../../../behaviours/std/prompts/design/formats.md")),
    ("std/prompts/design/refused.md", include_str!("../../../behaviours/std/prompts/design/refused.md")),
    ("std/prompts/design/screens.md", include_str!("../../../behaviours/std/prompts/design/screens.md")),
    ("std/prompts/design/selection.md", include_str!("../../../behaviours/std/prompts/design/selection.md")),
    // What the daemon tells agents in words of its own, beside its behaviours' (`agents::prompts`,
    // `deciding::prompts`), and what the fleet's behaviours in Rust put a card's words in (`text.put`).
    shipped!("brief.md"),
    shipped!("working.md"),
    shipped!("brief/allowed.md"),
    shipped!("brief/allowed/drawn.md"),
    shipped!("brief/allowed/groups.md"),
    shipped!("brief/allowed/key.md"),
    shipped!("brief/allowed/mode.md"),
    shipped!("brief/allowed/named.md"),
    shipped!("brief/allowed/no-web.md"),
    shipped!("brief/allowed/nothing.md"),
    shipped!("brief/allowed/shown.md"),
    shipped!("brief/allowed/signin.md"),
    shipped!("brief/allowed/subscription.md"),
    shipped!("brief/allowed/unwalled.md"),
    shipped!("brief/allowed/walled.md"),
    shipped!("brief/allowed/web.md"),
    shipped!("brief/git/commit.md"),
    shipped!("brief/git/off.md"),
    shipped!("brief/git/on.md"),
    shipped!("brief/git/read.md"),
    shipped!("brief/git/unbranched.md"),
    shipped!("brief/git/unheld.md"),
    shipped!("brief/git/write.md"),
    shipped!("brief/guides.md"),
    shipped!("brief/guides/file.md"),
    shipped!("brief/guides/left.md"),
    shipped!("brief/handed.md"),
    shipped!("brief/keys.md"),
    shipped!("brief/memory.md"),
    shipped!("brief/place-project.md"),
    shipped!("brief/place.md"),
    shipped!("brief/wall.md"),
    shipped!("brief/written.md"),
    shipped!("card/due.md"),
    shipped!("card/given.md"),
    shipped!("card/in.md"),
    shipped!("card/labels.md"),
    shipped!("card/policy.md"),
    shipped!("card/review.md"),
    shipped!("card/uncommented.md"),
    shipped!("card/ungiven.md"),
    shipped!("card/unhappened.md"),
    shipped!("card/unsaid.md"),
    shipped!("card/unworked.md"),
    shipped!("card/worked.md"),
    shipped!("channel/attach.md"),
    shipped!("channel/earlier.md"),
    shipped!("channel/in.md"),
    shipped!("channel/newest.md"),
    shipped!("channel/thread-shown.md"),
    shipped!("channel/thread.md"),
    shipped!("channel/whose.md"),
    shipped!("decision/came.md"),
    shipped!("decision/choose.md"),
    shipped!("council.md"),
    shipped!("council/again.md"),
    shipped!("council/before-all.md"),
    shipped!("council/before-own.md"),
    shipped!("council/captain.md"),
    shipped!("council/ballot.md"),
    shipped!("council/blind.md"),
    shipped!("council/discuss.md"),
    shipped!("council/discussed.md"),
    shipped!("council/independent.md"),
    shipped!("council/question.md"),
    shipped!("council/score.md"),
    shipped!("council/summary.md"),
    shipped!("council/verdict.md"),
    shipped!("council/whether.md"),
    shipped!("discussion/advisor.md"),
    shipped!("discussion/lead.md"),
    shipped!("discussion/peers.md"),
    shipped!("discussion/plans.md"),
    shipped!("discussion/turns.md"),
    shipped!("docs/attached.md"),
    shipped!("docs/attachment.md"),
    shipped!("docs/described.md"),
    shipped!("docs/file.md"),
    shipped!("docs/kept.md"),
    shipped!("docs/record.md"),
    shipped!("docs/table.md"),
    shipped!("finish.md"),
    shipped!("finish/cut-plain.md"),
    shipped!("finish/cut-told.md"),
    shipped!("finish/cut.md"),
    shipped!("finish/later.md"),
    shipped!("finish/named.md"),
    shipped!("judge/changed.md"),
    shipped!("judge/entry.md"),
    shipped!("judge/patch.md"),
    shipped!("judge/unhidden.md"),
    shipped!("judge/unsaid.md"),
    shipped!("judge/way.md"),
    shipped!("merge/behind-more.md"),
    shipped!("merge/behind.md"),
    shipped!("merge/behind-unmarked.md"),
    shipped!("merge/unmarked.md"),
    shipped!("merge/conflict.md"),
    shipped!("merge/fix-body.md"),
    shipped!("merge/fix-title.md"),
    shipped!("merge/git-said.md"),
    shipped!("merge/train-fix-body.md"),
    shipped!("merge/train-fix-title.md"),
    shipped!("working/regiven.md"),
];

/// The words that ship under `name`.
pub fn words(name: &str) -> Option<&'static str> {
    WORDS.iter().find(|(one, _)| *one == name).map(|(_, text)| *text)
}
