# 0036: A project added through the API starts as the command line starts one

## Status

proposed

## Date

2026-12-12

## Context

`POST /api/projects` with no `set_up` made a project with no board, fleet
or library. `mw project create` and the client's dialog ask for the
default setup (`set_up: true`), so the same ask through two doors gave two
different projects. The API guide already said the route sets a project up
as `mw project create` does.

ArgoFab, moving from the command line onto the HTTP API, found the gap
(card 1358). Every client of the API had to know to send `set_up: true`.

## Decision

A request that says nothing of `set_up` (or says `null`) is asked as
`true`: the factory's default setup, the rows of it that are on. `false`
makes the project alone, with its first two documents, and `[]` makes it
alone without them. The answer always carries `set_up`: each row given by
its name with its instance, `left` and `there` where any, and `{}` where
nothing was given.

## Reasons

- The client and `mw` are two doors to the same API, and the runner holds
  what a request means: the same ask gives the same project whichever door.
- Philosophy 0001: what an unsaid request starts with is the factory's
  default setup, a setting its owner changes (`PUT /api/setups/default`).
  A bare project hard-coded in the route was a constant nobody could change.
- Other routes fill what is unsaid from the factory's own settings: a card
  with no `status` goes in its board's first column.
- The answer says what was set up, so a client never has to guess.

## Alternatives considered

- **Keep the bare default and say so in the answer.** Every client would
  still have to learn the one word that makes a project like everybody
  else's, and the guide's promise would stay untrue.
- **A setting choosing the route's default.** The default setup already is
  that setting; a second one would say the same thing twice.

## Consequences

- Adding a project through the API takes as long as setting it up does,
  unless it asks for nothing.
- A test of the API suite that only needs a project to be there says
  `"set_up": false`, so that no fleet is started for it.
- A script of the API from before that relied on a bare project now gets
  the usual one, and says `"set_up": false` to keep what it had.

## Where it lives

`crates/setup/src/usual.rs` (`asked`), `crates/api/src/routes/work.rs`
(`project_create`), `docs/api/routes.md`, `docs/api.md`,
`docs/working/projects.md`, and the API suite's `unsaid.rs` and `usual.rs`.
