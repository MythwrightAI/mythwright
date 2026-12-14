# 0040: A project's files may be written by a scope of their own, which reaches nothing else of it

## Status

proposed

## Date

2026-12-13

## Context

Writing a project's file took `projects:write`, which also makes projects, forgets them and changes their
settings. ArgoFab's interviewer agent writes only `prototype/` files of its own project (its decision 0032),
and had to be given all of that (card 1379). The owner's standing word (2026-12-04) is that permissions are
as granular as possible and never lowered for convenience.

Some files of a project are not only files. The folder named after the product holds its settings files and
its own blueprints, applied or loaded as whoever follows the project's files. The factory's place for the
project's own (`@blueprints/`) holds its own words and blueprints. Every file of the application project is a
part of the factory itself. Writing any of those changes how the factory works, not only what a file says.

Decision 0033 made `run:<name>` the one scope that is a part of another beside its own area. This entry adds a
second, and supersedes nothing of 0033 beyond that word.

## Decision

- **`files:write` writes, makes, moves and removes a project's files and folders, and nothing else of it.** It
  is given to a key, a person or an agent as any scope is.
- **It never reaches what says how the factory works there**: the folder named after the product, however its
  name is written and through whatever link, the factory's place for the project's own, and every file of the
  application project. Those take `projects:write`, as before.
- **`projects:write` holds `files:write`** (`PART_OF`), so every key, person and agent that wrote files before
  writes them still, and whoever may change projects may give `files:write` and make keys of it.
- **Reading is not split.** Reading a project's files is `projects:read` as before; nothing asked for a reader
  that may read files and not the rest of the project.

## Reasons

- Permissions as granular as possible: an agent that writes a prototype needs no way to forget the project or
  change who works on it.
- A file that changes how the factory works is a setting by another door. Writing it with less than changing
  the setting takes would make `files:write` as wide as `projects:write`, by a longer road.
- Nothing given before is taken away.

## Alternatives considered

- **`files:write` for every file, settings files included.** Lost: whoever follows the project's files would
  have a settings file applied as them that an agent holding only `files:write` wrote.
- **A scope narrowed to paths (`files:write:prototype/`).** Lost for now: every scope would need a pattern
  read beside it, and nothing asks for it yet. It can be added later as `private:<word>` was.
- **`files:read` beside it.** Lost: nothing asked for it, and the settings files are read by whoever reads the
  project's files today.

## Consequences

- The check is one function, `Projects::may_write_file`, which every way a file is written asks: the routes of
  a project's files, and what writes, makes, moves, brings in or removes a file through `Projects`.
- `covers` has two scopes that are a part of another; the client's tables of holds show both, from `/api/meta`.
- A new folder whose files change how the factory works is added to what `files:write` never writes.

## Where it lives

`crates/kernel/src/principal.rs` (`SCOPES`, `PART_OF`), `crates/projects/src/writable.rs`,
`crates/api/src/routes/files.rs`, `crates/shaped/src/lib.rs` (which says which project is the application
project), `ui/src/repomade.ts`; tested by the API suite's `fileswrite.rs` and the kernel suite's `scopes.rs`;
`docs/working/security.md`, *Scopes, people and groups*.
