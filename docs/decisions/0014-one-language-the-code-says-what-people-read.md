# 0014: One language: the code says what people read

## Status

accepted

## Date

2026-12-05

## Context

The owner, on card 902 (2026-12-04): "we should fix those weaknesses in DDD, that seems exactly like the issue
we're addressing with pipelines vs processes vs blueprints". Entry 0013 kept the code's words behind people's;
the glossary wrote the translation down (27 words, 5 pairs split on purpose). The renames design
(`docs/design/renames.md` on `review/renames`) was approved by @design in its fifth round, 10 of 10, with its
order, its rules and these entries. This entry replaces 0013.

## Decision

The code is brought to the words people read, one pair at a time, most confusing first: process / instance,
blueprint / behaviour, pipeline / fill, page / topic, conductor / supervisor, table / collection, row / record,
card / item, key / credential, package / extension, agent / slot, library / documents. A board's column stays
`status`. Each pair is three cards:
- **a**, the code's own names, whose diff changes no string literal of what ships, no name a serializing type
  carries, no invocation of the program's own macros and no file but Rust and the docs the program does not ship,
  which `docs/design/renames-inventory.py check <base> <head>` proves by printing `0 differences`. A name captured
  by a shipped string is kept. A card a is a rename by the compiler, never a replace of text;
- **w**, the names on the wire, each read under both names for one train;
- **b**, what is stored and heard, renamed or kept name by name under entry 0015.

## Reasons

- One word for one thing removes the translation every conversation pays.
- Splitting each pair in three lets the code's own names move with no alias and no migration, which a check
  proves of the diff, while what an older `mw`, a client page or a journal reads waits for a round of its own.

## Alternatives considered

- **Keep the split (0013).** Lost: the owner named it a weakness, and the translation grows with every word.
- **Rename each pair in one card.** Lost in rounds 1 to 3: every round found stored or heard names the card's
  list had missed. The a, w and b split, with a mechanical check, is what passed.

## Consequences

Until a pair's three cards land, the code says both words, and the glossary row says what each card left (the
row of `process` lists them after R1a). Each card a quotes `renames-inventory.py inventory` for its pair and keeps
every name it cannot change without changing what ships. The passages 0013 names are rewritten by the card that
takes their words away (client-panels.md by R1a, behaviours.md by R2a, inbox.md by R4a).

## Where it lives

`docs/design/renames-inventory.py` (its `check`, `inventory` and `selftest`); `docs/glossary.md` and the
`glossary` gate; card mythwright-902.
