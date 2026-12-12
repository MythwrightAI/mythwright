# 0031: A council is one member whose seats answer ballots apart, each in a channel kept to it

## Status

accepted

## Date

2026-12-11

## Context

A council (`std/council`, `docs/councils.md`) is a member of a channel that several seats sit on. Until this
decision each agent seat was asked in the thread that asked the council and answered there as itself, so a seat that
waited in its queue while a quicker one answered was shown that answer, and every seat could read every other seat's
answer in the thread, in the councils' tables, in the session's run and in the session's instance.

The owner asked on 2026-12-07 (card mythwright-1076) for a council to be one member that answers as one, its seats
rotating among agents as a standing instruction, each round judged its own way, a captain optional, each seat handed
a ballot by the factory's bot in a private conversation and its context cleared between rounds, a shared room
optional, and the procedure a blueprint. Their answers after the first round made every choice a setting.

The design is `docs/design/councils.md` (round 3). The @design council approved it 10 of 10 on 2026-12-08, after round
1 (4 of 10) and round 2 (5 of 10), and the owner approved it on 2026-12-11 to be built in eight pieces, P0 to P7.
This entry was added as `proposed` with P0, and marked `accepted` with P1, as the owner's approval said. Councils that review cards
are not part of it: they are a design of their own, which follows.

## Decision

- A council answers once, as itself, in the thread of the channel that asked it: what it came to, then each seat's
  word and reason, folded under that answer. No seat is asked in the asking channel.
- Who sits is drawn once a session, before any ballot (`agent.draw`, P7): each seat one agent, distinct within the
  session, never waiting for one.
- Each agent that sits is handed a **ballot** by the conductor in a channel kept to it and the council's applier (its
  **seat channel**), and answers there by its turn's reply: its word is the reply's last `DECISION:` line, checked
  against the ballot's format, asked once more on a miss.
- Ballots and sessions are kept in two private tables (`council-ballots`, `council-sessions`, read under
  `private:councils`), and a run is handed whole only to who reads every kept channel its steps asked an agent in and
  every private table its steps wrote.
- **Open** seats, all in one open **room** of the council, a thread a ballot, are a setting (`blind = false`): the
  only way where no wall holds.

## Reasons

- It is what the owner asked for: one member answering as one, seats apart, a ballot handed by the bot, every choice a
  setting.
- A seat that cannot read another's answer judges for itself; a slow seat no longer reads a fast one.
- A kept channel per seat closes every path by which one agent reads another's answer with what exists already: a
  kept channel's turns, words and events go to its members, and its agent reads it only while its turn there is in
  hand. Nothing new is granted for a council.
- The reply already carries the answer, credited to the agent that gave it; no new route or scope is needed.
- Withholding a run by what its steps did holds a person's own procedure as it holds the shipped one.

## Alternatives considered

- **A hidden shared channel.** Seats read each other.
- **Seats as members answering in the asking thread** (as it was). A slow seat reads a fast one.
- **One conversation with a thread per seat.** Members read every thread.
- **Seats with no channel at all** (`std/seat`'s way). Their turns' words are read by any holder of `agents:read`.
- **A kept room for open councils.** No agent with no wall could sit, so a council of a factory with no walls could
  ask nobody.
- **A vote route.** A door and a scope for what the reply already carries; and decision
  [0001](0001-a-form-is-a-view-of-a-table.md) keeps forms to people.
- **Rubrics and pools as tables.** Params and roles already say them.
- **The draw inside `agent.task`.** The seat channel must be known before the agent is asked.
- **Version 3's tables made private.** Councils still on version 3 would lose the tables they write.

## Consequences

- Blind councils need walls: an agent with no wall, or whose sign-in cannot be told apart, is in no kept channel, so a
  blind council refuses it as a seat, in a sentence. Where no wall holds (`--walls off`, Windows, macOS) councils are
  open.
- An open council hides nothing a reader of channels could not read: that is what open means.
- A seat that reads the asking channel reads the council's last report there; `report = count` leaves reasons out of
  it. A program's files in its seat channel's home last across rounds of the same council.
- Applying a council of a project takes `private:councils`, and a blind one `agents:write` too.
- Each piece that changes what a session does is the next version of `std/council-session`, and of `std/council`
  where its params change, the one before kept in `behaviours::WAS` and answered by the new text as it decided.
  The design's version numbers are counted from round 3's base; as built they are counted from what had shipped
  when P0 landed (`std/council` 5, `std/council-session` 3): P1 ships `std/council` 6 and `std/council-session` 4
  (one member, an open room); P2, the private tables (the design's "version 4" in §2.4 and §8), ships 7 and 5; P3,
  blind seats, 8 and 6; each later piece one more of whichever it changes.
- Councils that review cards, person seats in a blind council, a fresh home per ballot, calling seats off early,
  limits on sessions and cost, formats chosen by seats, and carrying version 3's rows are each a later design.
- **As built** (folded in from the design's head notes, `docs/design/councils.md`, and card 1334; no choice above
  changed in the building, so nothing here supersedes it):
  - P2: a step's row keeps the names of where it acted whole (`acted_in`), read for a list of runs at once
    (`Engine::places`), since a step that has ended keeps only a cut of what it was handed; that is what the run
    rule reads. A ballot's program and model are outputs of `agent.task`, from the slot.
  - P3: `channel.bring` takes `agents:write` in its door (`Agents::seat_in`), so an open council's applier needs
    none; `channel.may_bring` reads `kept_out` before a blind council is applied. The seat channel is made and its
    agent brought in by the session as it hands the ballot, so the council's state holds no kept channel. The
    conductor joins a seat channel as it says a ballot there: its members are the applier, the agent and the
    project's conductor. `blind`'s usual is an empty text, a flag having no third value.
  - P4: the questions are the procedure's, handed to the session that ships as its `questions`; a question's steps
    are the first's keys behind `q<n>-`. A pass mark of 0 is none. A procedure that cannot be started is said in
    the asking thread.
  - P5: `asked` is a question of `talk` or `alone`, counted as a verdict, its ballots kept with the format
    `verdict: talk or alone`; a procedure's question says its own `discussion`.
  - P6: the captain's words are said in the same post as the count, so a stop never leaves one without the other;
    blind, it is asked in a seat channel named as a seat's; the session ends saying whether it wrote, never what.
  - P7: `agent.draw` draws under the choosing lock from `could_take`, leaving which to `deciding::drawn`; `pick` is
    the draw's, `random` by `kernel::id::random_below`; the draw is the session's first step, before its opening
    line, so that line names who was drawn; a seat with nobody has no ballot row.
  - Card 1334 (`std/council` 13, `std/council-session` 12): two sessions at once make one seat channel (a step
    making sure of a kept channel holds `Memory::ensuring` from the look to the making, a kept channel's name being
    its id); `memory` is handed for every question, each question's ballots of the round before read by question;
    a blind vote carries the room's talk as it stood, read whole by `channel.thread`, a person's words with it (P5
    had carried the turns' replies alone); the captain's words, or why there are none, are kept on the session's
    row of Council sessions (`captain`, `captain_said`); the add dialog seats by `role:` and `among:`; the card
    says per seat what lets it see past its seat; and seat channels hang under their council in the side panel.

## Where it lives

- The design: `docs/design/councils.md`; the people's guide: `docs/councils.md`; `docs/working/channels.md`,
  *Councils*.
- `behaviours/std/council.js` (the member) and `behaviours/std/council-session.js` (the procedure that ships), their
  earlier versions in `behaviours::WAS` (`crates/behaviours/src/lib.rs`).
- From the pieces that build them: `agent.draw` (`agents`), `channel.bring` over `Agents::reports_in`, a score's pass
  rule in `blocks::council::counted`, who is handed a run in `api::handed`, `channel.thread` and
  `Memory::ensuring` (`talk`), and the client's council (`ui/src/council.ts`, `ui/src/views/addcouncil.tsx`,
  `ui/src/seatchannels.ts`).
- Checked by the API suite's `sat.rs`, `balloted.rs`, `blind.rs`, `procedured.rs`, `talkedover.rs`, `captained.rs`,
  `rotated.rs` and `upgraded.rs`, the simulation's `balloted.rs` and `roomed.rs`, and the client's `council.mjs`
  and `councilseats.mjs`.
- Relates to [0001](0001-a-form-is-a-view-of-a-table.md) (a ballot is not a form),
  [0016](0016-an-agent-of-no-project-works-where-it-is-asked.md) (where seats work),
  [0024](0024-what-is-asked-through-the-conductor-is-the-askers-what-runs-unasked-is-the-conductors.md) (who is
  credited), [0026](0026-an-agents-behaviour-is-blueprints-its-slot-activates.md) (a seat's own behaviour is its
  slot's blueprints) and [0027](0027-everything-the-factory-starts-gets-only-what-it-was-granted.md) (a seat's turn
  gets what its slot grants, nothing more).
