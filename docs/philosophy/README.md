# The application's philosophy

This is the ledger of the ideas Mythwright is built for. They are above any one design: what the factory should feel
like to the person who runs it, and what every part of it is held to. Each one is the owner's, in their words, with
what it asks of the program and how to tell whether a change keeps to it.

[../decisions/](../decisions/README.md) records the architectural decisions, one choice at a time. This ledger is
what those choices serve. A decision may cite the principle it follows. A design that works against a principle
says so, and the owner decides.

## First of all

- **Behaviour is configured, never hardcoded** ([0004](0004-behaviour-is-configured-never-hardcoded.md)). What the
  factory does is a setting, a row or a blueprint a person can change without a release. Rust holds primitives and
  safety, never policy. Every design is read against this before anything else.

## Reading it

- Read it before you propose anything new, and before a council review: a design is judged against these as well as
  against the code.
- A principle is not a rule a gate can check whole. Each entry says what it asks of the program, in tests a reviewer
  can apply ("can a person change this without a release?", "can this step be seen afterwards?").
- Where a principle and a convenience disagree, the principle wins unless the owner says otherwise.

## Adding one

1. Copy [template.md](template.md) to `NNNN-short-name.md`, with the next unused number, four digits.
2. Quote the owner's words, and fill every heading.
3. Add a row to the index below.

A principle is changed by the owner only. A change is written into its entry with the date and the owner's words,
and what it said before is kept under *Earlier*.

## Index

| Principle | Short | Date |
|---|---|---|
| [0004](0004-behaviour-is-configured-never-hardcoded.md) | Behaviour is configured, never hardcoded: the first principle | 2026-12-16 |
| [0001](0001-anything-can-be-changed.md) | Anything can be changed: the factory is the person's to hack | 2026-12-08 |
| [0002](0002-everything-can-be-observed.md) | Everything can be observed: past, present and future | 2026-12-08 |
| [0003](0003-the-factorys-behaviour-is-flexible.md) | The factory's behaviour is flexible, and a change to it holds near instantly | 2026-12-08 |
| [0005](0005-the-factory-recovers-on-its-own.md) | The factory recovers on its own, through failures, upgrades and changes | 2026-12-16 |
| [0006](0006-do-more-with-less.md) | Do more with less: scale up before scaling out | 2026-12-16 |
