# 0060: A part that ships says the events it declares, of its own project, where another that ships started it

## Status

accepted

## Date

2026-12-29

## Context

A project begun from its brief by a small key has a board whose parts run as that key. The part that looks after the
board's cards (`std/cards`) says seven events: that a card is finished, that nothing is left to wait for, that a
question was answered, and four more. Each was asked of the key (`emit:<topic>`), which does not hold it.

So a card that waited on another was never taken, and an answer never reached its agent. The plays of card 1806 showed
the refusals by name, and an app built on the factory met both (its cards 48 and 49).

Card 1642 designed a wider rule, for a whole fleet: that what ships also starts its own parts. This entry decides the
half that is about speaking, for the board alone.

The owner said yes on 29 December 2026, to this and nothing wider: the board of a project says its own events, and only
its own one board. No person and no agent gets a new right. The questions of card 1642 are not answered by that yes.

## Decision

A meta declares the events its blueprint says itself (`says`) and the blueprints it starts itself (`starts`), each
written out, with no pattern. An event is said with no `emit:<topic>` of the applier where all of these hold, asked as
it is said:

- what runs ships with the program, and declares that very event;
- its parent is the project's own instance of a blueprint that ships and declares that it starts this one;
- its settings are the ones that parent gave it;
- it is in a project, and what it says names that project or none;
- each record it names (`card`, `id`) is that project's, or is no longer there.

**A project's own is one at the most.** It is the instance that nothing started and whose key is the name of what it
runs, which is the key of one applied with none given. A second board, under another key or as a part of something, is
silent, and the first one says each event once.

**"Ships" is said of what is found to run, never of its name.** What somebody loaded, under any name, and what a package
brings do not ship. A copy of what ships may be loaded with all that says of itself, `says` and `starts` too, and they
give it nothing.

**Only the board uses it.** `std/cards` declares its seven events, and `std/board` that it starts `std/cards`. Another
blueprint that is to speak so needs a decision of its own.

**A board's part that is refused says so on the card,** with who may not say what and what mends it. The part of a second
board writes nothing there, since the project's own board does the work.

### Who may do what, before and after

| Who | Before | After |
|---|---|---|
| Whoever holds `emit` | says any event; two boards of theirs both speak | the same |
| A small key, saying one of the seven from outside | refused | refused |
| The same key, with the board of a project it began | the board is silent | the board says its seven events, of its own project |
| The same key, with a second board beside that one | silent | silent |
| The same key, with a board under another key alone | silent | silent |
| The same key, applying `std/cards` by hand | silent | silent |
| The same key, changing a setting of the board's `std/cards` | silent | silent until the board is applied again |
| A blueprint of one's own, under any name | what its applier may say | the same |

## Reasons

- Nobody gains a right. The key and the process hold what they held, so there is no loan to take back.
- What a declaration lets a part say is in the program's code: reviewed, versioned and read with it. The scope would let
  the key say the same event with any content, of any project.
- A part is only as honest as what it was told. One started by what ships was told by it. One applied by hand, or whose
  settings somebody changed, was told by that person, and speaks as them.
- Two boards with a voice would each say that a card is finished, and each event may set an agent to work.
- It holds for boards begun before, since a running instance is answered by the program's code.

## Alternatives considered

- **Lend a new board the seven events** as its brief is taken. The board's process would hold seven rights for as long
  as it runs, and boards begun before would stay silent until they are applied again.
- **The factory says each event itself,** in the board's own actions. Any blueprint that reads a board may call those,
  so each would have to prove what it is told. `card.answered` carries a person's words into a paid turn.
- **Give the key `emit`.** It could then say any event, of any project it opens.
- **Let whichever board was begun first speak.** Which one that is would change as one is stopped, with nobody told.

## Consequences

- **What somebody can now do that they could not:** whoever may write on the board of a project begun by a small key sets
  its agents to work by finishing a card or answering a question there, as on any other board. Each may cost a turn.
- An event a part gains must be declared, or a small key's board is silent about it. A test holds `std/cards` to that.
- An event that names a record by another word than `card` or `id` is not checked by it. A test fails where one is
  declared.
- A new declaration is looked at as a grant is.
- A small key that changes a setting of `std/cards` (`follows`, say) silences its board until the board is applied again.
  An app's key may no longer hold what that takes, since what a brief lends is taken back. The factory's owner applies it
  then, and the board runs as the owner from then on.
- **A board begun under another key, as the project's only one, stays silent,** before the upgrade and after it. So does
  one that a blueprint of one's own started. The way out is `mw apply std/board --project <project>` with no `--key` and
  the settings the other has, and then to stop the other.
- Where nobody can answer whose a record is, the event is refused.
- The rule is about saying, not hearing. A board whose key lacks `blueprints:read` does not hear what a stage asks
  (`after.asked`), and is as silent as before.

What was so before the upgrade, and is not known to the program that comes after it:

- A setting changed by hand before it is not known to have been: such a part speaks. Of its settings only `done`, the
  column a card is finished in, matters then: set to an earlier column, it lets go too early what waits on a card, and a
  turn may be begun and paid for, until the board is applied again (`mw apply --process <board> --force`).
- The same goes for a part that a loaded text began before it. If the board above it is later the one that ships, the
  part speaks with what that text told it.
- A card that waited on others that are done is taken as the new program starts, with nobody doing anything. Each start
  looks for them once, by what the card's row says.
- One such card is not found: one whose stage asked again whether it may begin, and whose `after` somebody emptied as
  well, both while the board was silent. Its row says and names nothing, like any other card of Ready. Moving it out of
  Ready and back has it taken.

## Where it lives

- `behaviour::Meta::says` and `starts`; `behaviour::Behaviours::ships` (`Shipped`, `Among`, `modules::Scripts`); the
  words of a refusal, `behaviour::topics::unsaid` and `beside`.
- `crates/runner/src/declared.rs` (`may_not_say`, `projects_own`, `mark_told`), asked by `intrinsic::say`, `child::start`
  and `Engine::apply_again_by_caller`; `crates/studio/src/whosenamed.rs`, which answers whose a record is.
- `crates/behaviours/src/cards.rs` and `board.rs`, the declarations and what a refused part says on a card.
- `crates/studio/src/unsaid.rs`, which finds as the daemon starts the cards a silent board left.
- `crates/modules/src/said.rs`, which reads both in a loaded meta.
- Tests: the runner suite's `says.rs`, the setup suite's `boardsword.rs`, the behaviour suite's `shipped.rs`, the
  behaviours suite's `fleeted.rs`, the API suite's `firststeps/word.rs` and `firststeps/brief_board.rs`.
