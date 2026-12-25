# 0058: The work watcher has its own grant

## Status

proposed

## Date

2026-12-21

## Context

A stalled worker cannot be relied upon to ask for help. The factory needs to wake agents without
someone remembering to run a command. Decision 0024 credits scheduled work to the conductor.
The conductor itself lacks permission to assign turns, move cards or write records.

## Decision

The factory applies `std/keep-moving` once under its own conductor, with a grant confined to that instance.
The principal has exactly `run:std/keep-moving`, `run:std/later`, `emit:later.over`,
`board:read` and `inbox:write`. These allow the watcher and its timer to run, the timer
to announce completion, boards to be read and inbox lines to be sent.

Four actions also check the supervised instance:

- `activity.read` reads board positions, active slots and workloads, turn and public naming
  metadata, owners, the clock, journal positions, application `reminders` and the watcher prompt.
- `turn.queue` queues a task for a named agent on a reminder thread.
- `activity.append` adds a row only to the watcher's application `stalls` table.
- `board.return` moves a matching Doing visit to Ready and releases its assignment atomically.

There is no general record access, board or agent write scope, secret access or other settings access.
The switch is behaviour in the shipped blueprint. It does not revoke the grant from a replacement.

JavaScript and application project rows decide who owes what, the timing, the number of attempts
and who is told. The factory provisions the tables separately.
Because turns can cost money, the shipped watcher requires explicit opt-in through a
`find=watcher` row. The factory owner receives a wake notice for each successful ask.

## Reasons

An editable blueprint can use every permission it holds. Granting general agent, board or record writes
would let a change to a reminder alter unrelated work.

## Alternatives considered

- Extending the conductor itself would give every conductor more authority.
- Running as the owner would give the watcher access to secrets and attribute scheduled work to a person.
- A check inside the shipped JavaScript alone would disappear when someone replaced that file.

## Consequences

Each restricted action checks the caller, its key and its factory supervisor. A second instance cannot
borrow the grant. The return checks the visit and assignee again under the card's lock. The activity
reader omits private naming events and carries no conversation text.

## Where it lives

`crates/api/src/moving.rs`, `crates/studio/src/board/moving.rs`, `behaviours/std/keep-moving.js`,
`behaviours/std/keep-moving.toml` and the API suite's `moving.rs`.
