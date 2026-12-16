# 0047: Who has fewer people asked is a person's to say, and a gate opens only by a person's choice

## Status

accepted

## Date

2026-12-15

## Context

A project run under Guided has a person press each gate of a guided process (cards 1419, 1426). In every mode a person
is asked where a step's rounds run out, and before one that spends, publishes or deletes.

The review of those cards showed three ways round it, each with a failing test (card 1550):

- A gate took any answer that was not Skip, Back, Stop or Changes asked as Approve. A person who wrote "Not yet: it has
  no prices." approved the step, and so did an agent's sentence under it.
- A gate heard any block of its name, in any message, answered by anybody.
- The mode, a step's `gate` and what it `asks` are rows. A fleet's agents may write a project's rows, so the agent
  whose work a gate holds could take the gate away.

## Decision

- **Only Approve approves, pressed by a person on the gate's own message.** An answer to another message, or by
  anybody but a person, is not heard.
- **Words with no choice leave the gate standing.** They are handed to the step's agent to judge, which answers them or
  works the step again with them, and never passes it.
- **Having fewer people asked takes a scope of its own, `gates:write`**: the mode from Guided to any other, the mode to
  Agent decides from any, a step's `gate` switched off, what a step `asks` cleared, and the row or the table that says
  one of these taken away. The owner and members hold it. No agent does unless a person gives it by name.
- **Having more people asked takes nothing more** than changing the row does.
- **A process is never handed fewer.** A `mode` it is started with has more people asked than its project's mode, and
  never fewer. Where several rows say the project's mode, Guided is what it is under.
- **A step's file is its work.** A check of a file holds it to have changed since the step was given to be worked.

## Reasons

- A gate that opens by anything but a yes is none. What a person writes instead of choosing is mostly a no, or a question.
- Which way a cell goes is what matters, not who writes the row: an agent may well say that a person should be asked.
- A scope can be given. An application that sets projects up may hold it, said where it is given, and no rule here
  knows which application that is.

## Alternatives considered

- **Kept to people, whatever an agent holds.** Lost: an application's agent could not set a project up for a person who
  asked it to.
- **Left to `steers`**, which holds a row that says what agents do to what those agents hold. Lost: it asks of the rows
  steered, and an agent may write those.
- **The mode read once, as a process begins.** Lost: a person could no longer have a running process ask them more.
- **`takes` of a value, as a field has it already.** Lost: it asks by the value given, and Autopilot is fewer people
  asked from Guided and more from Agent decides.

## Consequences

- An agent told to go faster asks a person, rather than changing the mode.
- A field says which way its value goes that has fewer people asked (`eases`), so any table may say it of its own.
- A table of steps from before says it the next time a process is started over it. A project's mode says it at once.
- A process waiting at a gate as a factory is upgraded goes on under this: its gate is heard as said here.
- What Autopilot does with nobody asked is said beside the modes. An agent's program is started, which spends, and works
  in the project's own folder. Neither can be taken back by the factory.
- Not closed here: whoever may write a project's own blueprints (`projects:write`, which a fleet's agents hold) may
  write one that stands in for `std/guided-step`, and so change what a gate is. Its file and its versions show it.

## Where it lives

`crates/typed/src/eased.rs` and `run_mode.rs`; `behaviours/std/guided-step.js`, `milestone.js`, `simulate.js` (one gate,
the same in each) and `guided.js`; `crates/kernel/src/principal.rs` (`GATES_WRITE`). Tests: the API suite's
`gatesopened.rs` and `milestoned.rs`, the behaviours suite's `gates.rs`.
