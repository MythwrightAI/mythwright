# 0041: Mythwright is a runtime for software factories

## Status

accepted

## Date

2026-12-13

## Context

Mythwright was described as "a software factory you run yourself". Since then it has become the base other
products are built on: an application that presents the whole of making software (an interview, a spec, a
prototype, a team of agents, a plan and the build) runs on Mythwright and draws with a visual layer of its own,
with heavy computation in engines of their own. The owner, 2026-12-13, asked what Mythwright is in that
picture: not the factory, and more than a part of one. Their word, on the description offered: "mythwright is
a runtime for software factories, I like that. lets also include that in the decisions ledger something that
notes it as a product definition".

## Decision

- **Mythwright is a runtime for software factories.** A software factory runs on it: the record of everything
  (projects, boards, pages, tables, the journal), the workers (agents, their turns, walls and permissions), the
  procedures (blueprints and pipelines), and the events that say what happened.
- **It is still a whole product on its own.** A person may run it directly, with its own client and `mw`, and
  build their own factory on it; a factory made on it, however presented, runs on the same runtime.
- **The words stay as they are in the program.** A running Mythwright is still "a factory" in `mw`, the client
  and the guides (your factory, the factory's bot); this entry says what Mythwright is, not what an instance is
  called.

## Reasons

- It says what Mythwright does for whatever is built on it: keep the record, run the workers and the
  procedures, and tell what happened. "A software factory" said what one presentation of it was.
- It keeps Mythwright's independence visible: it is open, useful alone, and not only a part inside something
  else.

## Alternatives considered

- **"A software factory"** (as before): one product on top of it now presents the factory, and two things
  called the factory confuse both.
- **"The software factory's engine"**: "engine" is the word for the compute engines a factory's products use,
  and would mean two things.
- **"The factory's controller" or "a cog in it"**: undersell it. A controller only directs; Mythwright also
  keeps the record and runs the workers, and a cog is neither visible nor whole on its own.

## Consequences

- The README, `AGENTS.md` and the guide *What is Mythwright* open with the new definition; other pages that
  call it a software factory are reworded as they are next touched.
- Nothing in the program changes: commands, routes and the word "factory" for a running instance stay.

## Where it lives

The opening of `README.md`, `AGENTS.md` (*What it is*) and `docs/about.md` (*What is Mythwright*).
