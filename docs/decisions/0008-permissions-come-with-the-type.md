# 0008: Permissions come with the type

## Status

accepted

## Date

2026-12-05

## Context

A resource type (card 865, G4) is a table's shape, kept by name and used in any project through one door
(`resources::used`). Until now a type carried a table's fields, views and buttons and nothing of who may read or
change its records: `Type::spec` passed no `takes`, `reads` or `steers`. A private table saved as a type was used
open.

The owner, 2026-12-04, sees everything as "a table with some behaviors and links wired into it". Card 907 makes
the built-in kinds such types, and it keeps three things honest. The third is that permissions come with the type,
not with the page it is placed on. The @design council approved K1, this entry, 10 of 10 in round 2
(`docs/design/kinds.md` on `review/kinds`, 39cc56861).

## Decision

A type carries `takes` and `reads`, each one scope as on a collection. It carries `steers` only where it has a
blueprint, the one thing that reads both tables.
- Using or updating a type declares its table with them through `Collections::ensure`. This is the door's one
  check, and it makes whoever asks hold every scope the table had and every scope the type gives. No second check
  is written at the door.
- Save as type copies them from the table. Where the type will have no blueprint, it drops `steers` and says so in
  its answer.
- A type file that says `steers` with no blueprint is refused by its line, not trimmed.
- The plan of a Use or an Update says each of the three from and to, and whether the change takes `admin`, before
  anything is written.
- A table kept from whoever asks is neither planned nor updated for them, in the words said of a group that has
  none.

Where a table is placed changes none of this: placing is not owning (card 905).

## Reasons

- A type is a way to make tables in any project. Where it dropped the scopes of the table it came from, it was a way
  around them.
- `ensure` already holds both the existing table's scopes and the new ones, so carrying the keys is the whole fix.
  Adding a scope and dropping one are both refused to whoever lacks it.
- `steers` means something only to a blueprint that reads both tables. Kept on a type with none, it would only
  narrow who may write.

## Alternatives considered

- **Permissions set by where a table is placed** (the page, the project's part). These lost to card 905's rule that
  placing is not owning: a table moved would change who may read it.
- **Permissions read from a table's name,** as the board's area is today. This lost because it is what K3a means to
  end: it cannot follow a copy.
- **A second check at the door.** This lost because it would repeat `ensure`, and two checks drift apart.

## Consequences

- A private table's type makes private tables, and whoever uses it must hold its scopes.
- Whoever writes a type need not hold the scopes it names (`typekept`). They are held when it is used or updated,
  which is why the plan says them from and to.
- An Update that adds `reads` holds the table's rows to it from then on. What the journal said of those rows before
  stays as it was stamped: an event is held by the scopes its table had when it was written.
- K2 and K3a (`kinds.md` §4, §5) build on this: a shipped table read as a type keeps its own scopes.

## Where it lives

- `crates/resources/src/types.rs`: `Type`'s keys, `spec` and `checked`.
- `crates/resources/src/typefile.rs`: the keys in one order.
- `crates/resources/src/typeroutes.rs`: Save as type dropping `steers`, and Update hiding a kept table.
- `crates/resources/src/used.rs`: the plan's `permissions`, and `not_yours`.
- `crates/api/tests/suite/typescoped.rs` and `crates/resources/tests/suite/typed.rs`.
- The client's `ui/src/typesof.ts` (`permissionWords`), and `mw type`'s plan (`crates/cli/src/typecmd.rs`).
