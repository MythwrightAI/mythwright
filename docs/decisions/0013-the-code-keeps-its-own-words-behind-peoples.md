# 0013: The code keeps its own words behind people's

## Status

superseded by [0014](0014-one-language-the-code-says-what-people-read.md)

## Date

2026-11-28

## Context

Recorded after the fact, on 2026-12-05, from the three places the decision was written down before the ledger
existed: `docs/working/behaviours.md` ("the code keeps `behaviour`": the trait, the crates `behaviour` and
`behaviours`, module, type and field names, the database's columns and kept namespaces), `docs/working/inbox.md`
("the code keeps `topic` as it keeps `behaviour` behind 'blueprint'") and `docs/working/client-panels.md` ("the
code keeps `instance`"). When people's words changed (a blueprint, a page, a process), the client, `mw` and the
guides said the new word, and the code went on saying the old one.

## Decision

People read the new word everywhere they read anything. The code, the database and what is stored or heard keep
the word they had, and the translation between the two is written down (`docs/glossary.md`, held by the
`glossary` gate).

## Reasons

- Renaming the code, its tables and its events cost a migration for every stored name, and an alias for every
  heard one, for no change people would see.
- What a factory has stored had to stay readable by the program that stored it, and by older `mw` and client
  pages.

## Alternatives considered

- **Rename the code with each new word.** Lost on cost: every word changed would have meant migrations and aliases
  at once, across the runner, the journal and the API.

## Consequences

Every conversation about a pair split this way goes through the translation, and newcomers read two words for one
thing. The owner named that a weakness (card 902, 2026-12-04), and entry 0014 replaces this one.

## Where it lives

`docs/glossary.md` and the `glossary` gate (`xtask/src/glossary.rs`); the three passages named above.
