# 0016: An agent of no project works where it is asked, and its turn is that project's

## Status

accepted

## Date

2026-12-07

## Context

The owner, 2026-12-03 (card 870): agents should be able to work across projects, holding nothing unless given it.
Until now an agent of no project worked in a folder of its own whatever it was asked about, so it could answer a
channel or a page anywhere but could never work a project's card, which hands a worktree. The design
(`docs/design/agents.md`, §2.1, approved by the @agents council 3 of 3) said how it works where it is asked; this is
its third phase (A3).

## Decision

A slot of no project says where it works, `works`: `own`, its own folder whatever it is asked, which every slot from
before keeps; or `asked`, which a new one is given unless said. A turn of an `asked` agent is placed in the project of
what it is about, read by whoever asks from the row of that thing (the run's instance, the card, the channel, the
page) and never from a request, and only where the agent opens that project. The place is written as the turn's own
`project`, the column that already says whose a turn is and which journal keeps it, so no new column is needed and
the database's rule that a turn's project never changes holds it there. The turn is worked as that project's own
agents' are (its folder, its wall, its private tables hidden, its words), with nothing more held: the agent's scopes,
what it opens and its environment are its own.

## Reasons

- It is what the owner asked: an agent of the factory's that can be given any project's cards.
- Everything that already follows a turn's `project` (the journal it is kept in, the folder held while it works, a move
  of the project apart, a card's cost, a restart) follows the place with no change of its own.
- Permissions stay as granular as they were: being placed gives no scope, opens nothing, hands no environment, key or
  measuring key of the project, and is refused once the agent opens the place no longer.
- Every agent there is works where it did: the column's default is `own`.

## Alternatives considered

- **A new column `turns.place`** (the design's first version). Two columns saying whose a turn is would each have to be
  kept in step with the journal, the move apart and the trigger; the council's round 1 (opus-3 4) took it out.
- **Placing by what a request hands in.** Anybody able to ask could then point an agent at a project's files; the
  place is read from the row of what is asked about instead.
- **Making the agent a member of the project while it works.** It would widen what its credential opens for the
  length of a turn; opening is decision 0012's and is left to rows.

## Consequences

- A placed turn is kept in, moved with and deleted with its project: deleting a project for good calls off the placed
  turns that wait and stops those in hand; what finished there stays.
- Work that hands a folder, and a project's cards, may go to an agent of no project that works where it is asked; one
  that works in its own folder is still left out of both.
- A turn waiting is handed on, when its agent stops, only to one that can work where it was placed.

## Where it lives

- `crates/agents/src/placed.rs`: `works`, `Slot::at`, `Agents::placed`, `can_work_in`, `as_placed`, `placed_in`.
- `crates/agents/src/turns.rs` (`TurnRequest::place`, `enqueue_chosen`, `attempt`), `together.rs` (`queue`),
  `chosen.rs`, `assign.rs`, `stopping.rs`, `forgotten.rs`, `schema.rs` (`agents` step 26).
- `docs/working/agents.md`, *Agents of no project that work where they are asked*; `mw help agent`.
- The suites: `agents` (`placed.rs`), `api` (`upgraded.rs`).
