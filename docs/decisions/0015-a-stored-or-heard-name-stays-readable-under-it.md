# 0015: What a factory has stored or heard under a name stays readable under it

## Status

accepted

## Date

2026-12-05

## Context

Entry 0014 brings the code to people's words. Some of those words are stored or heard: a factory's journal, its
tables and their columns, the events it said, the texts its processes run, and what an older `mw` or client page
still reads. Approved by @design with 0014 (renames design, round 5, 10 of 10).

## Decision

A stored or heard name is renamed by a step that works on every shape a journal can be in, or is read under both
names for as long as anything may say the old one, or is kept, with a row in the glossary that says so. It is
never left to fail at a start, or to miss silently.

A stored or heard name means: a record id, a table, a column, an event's topic, an action's name, arguments or
outputs, a behaviour's name, what a blueprint is shown, a source string, a thread's key, a scope held by a key, a
saved request's check, and an answer key or a query that an older `mw` or client page may still read.

## Reasons

- The owner's factory must start after every upgrade, and a running factory keeps working across one.
- A name missed silently (an event no handler hears any more, a query parameter passed over) is worse than a
  refusal, since nothing says it happened.

## Alternatives considered

- **Rename what is stored in one migration, with no reading of the old name.** Lost: an older `mw` behind an
  agent's wall, a client page left open and a stored text still say the old name.
- **Never rename what is stored.** Lost as a rule: some names are worth the step. Kept is one of the three
  answers, chosen name by name.

## Consequences

Every card w reads both names for one train and says in `docs/upgrading.md` when the old one goes. Every card b
decides, name by name, between renamed with a step and kept with a glossary row, in its own round. Ids are never
rewritten.

## Where it lives

The renames design's rules (`docs/design/renames.md` on `review/renames`); `contract/steps.txt`; the glossary.
