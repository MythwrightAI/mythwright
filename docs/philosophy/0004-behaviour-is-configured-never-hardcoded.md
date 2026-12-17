# 0004: Behaviour is configured, never hardcoded

## Date

2026-12-16

## In the owner's words

"This shouldn't need code i dont think, its just a behavioral issue so ideally we can configure this so if a worker
tries to pass off a work item thats not actually done (because it hasnt ran all tests) then the worker should just get
a failure message and have to fix it up. But that shouldn't be hardcoded, a user may have different requirements for
the gates passing."

"behavior is configurable not hardcoded"

"I worry that this behavior is configurable angle is getting lost. i would say make that the first axiom."

## What it means

What the factory does is a setting, a row of a table, or a blueprint a person can read and change. That covers who
takes work, what a card must pass, what a failure does, how many tries, how long a wait is, and who is told.

Rust holds the primitives: the actions a blueprint calls, the records, the journal, the walls and the runner. It also
holds the few hard rules of safety, such as scopes and walls. It never holds a policy a person might want otherwise.

A default is fine, and most people never change it. It is written where a person can see and change it, never only in
the code. This is the first principle: 0001 and 0003 follow from it, and every design is read against it first.

## How to tell

- Could a person change this without a release, a restart or a build? If it is policy and the answer is no, it fails.
- Is the rule a row, a cell, a blueprint's parameter or a project's own blueprint? A rule written into Rust fails,
  unless it is safety, and then the design says why.
- Is a default only reachable by reading the code? Then it is hidden, and it fails as surely as a fixed one.
- Does a new feature add a constant that decides what happens to work: a count, a time, a column, a message? Each is
  a setting with its default, or the design says why not.

## Where it shows now

- A fleet is driven by tables: `agents`, `stages` and `segments` say who does what, and what a stage does is its row
  ([fleet.md](../working/fleet.md)). The same blueprints serve other fleets with other rows.
- Blueprints a person makes their own are JavaScript, loaded while the daemon runs
  ([behaviours.md](../working/behaviours.md)).
- Settings are rows of a project's tables, mirrored by TOML files of its folder (`mw settings`).

## Where it falls short

The code is being read against this principle, area by area. Each place where policy is fixed in code is listed here
as it is found, with what would make it a setting or a blueprint.

## Earlier

Empty.
