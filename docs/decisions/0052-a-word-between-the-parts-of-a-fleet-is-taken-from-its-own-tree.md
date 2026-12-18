# 0052: A word between the parts of a fleet is taken from its own tree, not from whoever may say its topic

## Status

proposed

## Date

2026-12-17

## Context

The parts of a fleet tell each other things by events: a pool tells a stage that a card's turn has come
(`pool.granted`), and the stage sets the card to work with what whoever applied the fleet holds. Until now such a
word was held to its topic alone. Saying a topic takes `emit:<topic>`, from a step as from outside, and whoever
holds that scope was taken for the part that is meant to say it.

An analyst looking at card 1642 showed what follows: a key holding `emit:pool.granted` and nothing else made the
owner's stage take a card the pool had given no place (card 1645). A key that starts a project's pipelines holds
that scope, since a pipeline's own pool says the topic (cards 1570, 1573). Card 1642 would let a blueprint that
ships say the topics it declares whoever applied it, which makes the topic a weaker guard still.

Read in the code, three things were true. An event's `source.instance` is written by the runner as a step says
it, and nothing a sender writes reaches it. A fleet's stages, pools, rounds and reviews are one tree under what
was applied. And two pools are not: the project's place to merge and its tests' pool are started as instances of
their own (`instance.start`), shared by every card.

## Decision

- A handler or a `wait` may say `scope: tree`. It then hears an event only where an instance of its own tree said
  it: whatever was started under the same root, itself and the root among them. What is said from outside names
  no instance and is never of a tree, whatever it carries and whoever may say its topic.
- What acts on another part's word says so. `std/working` hears `pool.granted` and `pool.listening` from its
  tree. A round or a review that a stage started waits for its place from its tree. `std/pipeline` waits for its
  own pool, which it starts under itself.
- Where the part that speaks is an instance of its own, of no tree but its own, the hearer names the instance it
  started: `event.source.instance` is that instance, in its wait's `where`. The merge and `std/tests` do so.
- A topic's scope stays what it was: `emit:<topic>` says who may say it and have it kept. It no longer says that
  a fleet acts on it.

## Reasons

- Who said an event is the one thing about it no sender chooses. A topic, and everything an event carries, is
  written by whoever says it.
- A tree is what one applied thing brought up. Nothing joins it but by a step of something already in it, so
  being of it is no more than the fleet's own applier already gave.
- It is said by the hearer, in its meta or its step, where a person can read it and change it. Nothing about a
  pool, a stage or a card is in the runner.
- It rests on who said an event, which every event kept so far already says. A place the real pool gave before
  an upgrade is still taken after it, and nothing in a journal is rewritten.

## Alternatives considered

- **Refuse the fleet's topics from outside by name.** The topic would still be the guard, and a step of
  something a narrow key applied says it as well as a request does. It also puts a fleet's words in the program.
- **Hold it to who applied the hearer.** A fleet applied again by somebody else has parts under two appliers for
  a while, and a card in hand would wait for ever. It also lets through everything else its applier runs.
- **A mark the runner writes on an event said for its tree alone**, which nothing outside the tree would act on.
  This is the sayer's half, and it is wanted before card 1642 lets a blueprint say a topic with no scope. It
  needs a column in the journal's events, and so a migration step. It is left to that card, and said there.
- **Name the pool's instance everywhere.** A pool arranged again is another instance, and a round begun before
  would wait on one that is gone. A tree outlives its parts.

## Consequences

- A fleet's parts must be of one tree, or name each other's instances, to take each other's word. Something
  applied on its own that names another tree's pool by what it is called hears as it did, held to the topic:
  a round or a review applied alone, and what a pool itself hears (`pool.asked`, `pool.released`), which comes
  from other trees by design.
- `scope: tree` and `outside: true` on one entry are refused as a meta is loaded: nothing outside is of a tree.
- Every version of a behaviour that is still found is held alike. The Rust behaviours keep their versions, since
  nothing they decide for their own fleet's word changed; the two scripts whose text changed took their next.
- Other words between parts are still held to their topic (`stage.due`, `stage.again`, `review.due`, and
  `pool.listening` as a review hears it). None is a grant: each asks for a turn, which the pool or the board
  still decides. Whoever may say `pool.listening` can have a review in session begun again, and no more.

## Where it lives

- `crates/runner/src/whose.rs` (`Engine::same_tree`, `root_of`), `trigger.rs` (`in_scope`), `waited.rs`;
  `runs::TriggerScope::Tree`; `modules::said::SCOPES`.
- `crates/behaviours/src/stage.rs` (`Handler::tree`, `place_waited`, `place_waited_of`), `working.rs`, `round.rs`,
  `review.rs`, `merging.rs`; `behaviours/std/pipeline.js`, `tests.js`.
- Tests: the runner's `plays::tree`; the behaviours suite (`stages.rs`, `round.rs`, `review.rs`, `merged.rs`);
  the API suite's `forged.rs`.
- [docs/working/runner.md](../working/runner.md), *Who hears what*; [docs/working/board.md](../working/board.md),
  *Pools*; [docs/blueprints.md](../blueprints.md).
