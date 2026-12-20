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

The analysts found the same one topic over. A key that may say `pool.released` gave back the place a card held,
and the pool gave it to the next card while the first was still worked. A pool already passed by an ask that no
instance said; it had no such line for giving back. And a step of something applied apart that may say the topic
is an instance: a place held by a name (`as`, a card's id) was given back by whoever said the name.

## Decision

Three kinds of word pass between a pool and what asks it, and each is held its own way.

**A grant that begins a new decision.** `std/working` hears `pool.granted` and sets a card to work: a run begun by
the word alone. It takes it only from its tree, and only where the grant is for it (`for`, below).

**A parked wait.** A round, a review, a merge and `std/tests` ask for their own place as a `wait` begins to
listen, and take only a grant `to` their own instance. They wait on their tree, or on the very pool instance they
started (`event.source.instance`). `std/pipeline` asks by a run's key, and its wait takes a grant of that pool and
that name from its tree (`scope: tree`); it is not held to `for`, since nothing else in its tree asks its pool.
Nothing new is begun from what any of them hear.

**Pool admission and giving back.** What a pool hears (`pool.asked`, `pool.released`) comes from other trees by
design, so it is held to who said it, not to a tree:

- said by no instance, it is passed by: an ask always was, and now giving back is too;
- a place held by an instance is that instance's, and only it gives it back;
- a place held by a name is bound to the instance that asked for it (the pool's `owners`). Only that instance,
  or something started under it, asks for it again or gives it back. Anybody else's word of it is nothing;
- whoever asked and is gone (stopped, ended, or no longer there as `pool.turn` looks) holds and waits for
  nothing. That is the handover: a stage brought back takes up what the one before it left, and its place is
  free, with nothing that has to name the stage before it.
- each place given by a name says whose it is (`for`), and a stage takes no grant for another.
- an ask by a name another asked for is refused, and said to whoever asked, naming whose the name is
  (`pool.refused`). Once the name is free, given back by its owner or freed by its going, each that was refused
  it is told so once (`pool.freed`), and asks again itself: the place is not handed to it, and nobody else is
  told. A stage takes up only the card of that name, as a card due to it.

What makes a word heard:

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
- Who is under whom is the runner's (`Engine::is_within`, as `scope: own` reads it); who asked for a name is the
  pool's, kept with what it keeps, so it holds across a restart; what a word comes to is `pool.turn`'s, a pure
  function of both (`work::pool::heeded`, `kept_owners`, `whose`, `refusals`, offered as `runner::pool`).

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
- **Hold giving back to the pool's tree.** The merge's pool and the tests' pool are given back to from every card's
  tree by design, and a step applied apart inside a tree would still pass.
- **Bind a name to who asked, and keep it for ever.** A stage stopped and brought back is another instance, and a
  card it left in hand held a place only the stopped one could give back: nothing would ever be worked again.
- **An explicit handover, the new stage naming the one before it.** Nothing kept says which instance a stage
  replaced, and the runner would have to know what a stage is. Whether an instance is still there is already
  asked of every one a pool names.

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
- An instance that may say `pool.asked` can still ask by a name nobody holds yet, a card's id among them. The
  place is then its own: given `for` it, which no stage takes, and held until it gives it back or ends. The
  stage's own ask is refused and said, and the card is taken up once the name is free. That can keep a card
  waiting, and sets nothing to work.
- A pool kept from before it kept `owners` has names nobody is known to have asked for. What any instance says of
  one is heard, as before, until its place has been given back. Asked for again, such a name is bound to whoever
  asks only where that is of the pool's own tree, as its stage is (`nobodys`, `Engine::of_one_tree`). Bound to
  something applied apart that asked first, the stage's own giving back would be passed by, the place held until
  that other one ended, and a card that waits given to it. The tear closes as such places turn over.
- A place held by a name was held until given back, whatever became of what asked. Now it is also free once what
  asked is gone, as a place an instance holds always was. Something short-lived that asks by a name and leaves the
  place for another to give back no longer can; nothing that ships does, and what asks by a name stands.
- `std/pool` keeps its version (10), and `std/working` its (23), though each now does something it did not:
  the pool refuses a word of a name from another than its asker, keeps `owners` and `refused`, and says
  `pool.refused` and `pool.freed`; the stage takes no grant `for` another, and hears `pool.freed`. Every version
  found runs the one Rust `next`, and what is kept is carried with the new names, read as empty where not there.
- That is right here, and only here, because the old meaning was the fault: a place freed, or a card set to work,
  on the word of whoever may say a topic. A pool or stage left on that meaning is the hole this mends, so no
  instance is to go on under it, and there is nothing to race the new against: this is a mend, not a change of
  meaning. A later change to what a pool or stage means, one a person could want either way, gets a new version
  beside the old and is raced against it first, as `docs/working/behaviours.md` says; this entry is no leave to
  skip that.

## Where it lives

- `crates/runner/src/whose.rs` (`Engine::same_tree`, `of_one_tree`, `root_of`), `trigger.rs` (`in_scope`), `waited.rs`,
  `engine.rs` (`Engine::is_within`); `runs::TriggerScope::Tree`; `modules::said::SCOPES`.
- `crates/work/src/pool.rs` (`Owners`, `heeded`, `nobodys`, `kept_owners`, `whose`, `Refused`,
  `refusals`); `crates/blocks/src/pool.rs` (`pool.turn`).
- `crates/behaviours/src/stage.rs` (`Handler::tree`, `place_waited`, `place_waited_of`), `pool.rs`, `working.rs`,
  `round.rs`, `review.rs`, `merging.rs`; `behaviours/std/pipeline.js`, `tests.js`.
- Tests: the runner's `plays::tree`; the work suite's `owned.rs`; the behaviours suite (`fleeted.rs`,
  `stages.rs`, `round.rs`, `review.rs`, `merged.rs`); the API suite's `forged.rs`.
- [docs/working/runner.md](../working/runner.md), *Who hears what*; [docs/working/board.md](../working/board.md),
  *Pools*; [docs/blueprints.md](../blueprints.md).
