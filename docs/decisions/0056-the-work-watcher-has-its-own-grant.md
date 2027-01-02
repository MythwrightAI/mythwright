# 0056: The work watcher has its own grant

## Status

superseded by [0058](0058-the-work-watcher-has-its-own-grant.md)

## Date

2026-12-21

## Context

A stalled worker cannot be relied upon to ask for help. The factory needs to wake agents without
someone remembering to run a command. Decision 0024 credits scheduled work to the conductor.
The conductor itself lacks permission to assign turns, move cards or write records.

## Decision

The factory applies `std/keep-moving` once under its own conductor, with a grant confined to that instance.
The grant reads boards, turn activity, public naming metadata, its rules and its prompt. It can start
`std/later` (including its `emit:later.over` completion), queue a turn, send an inbox line, append to its activity table and return an assigned visit
from Doing to Ready. Returning releases that assignment in the same write.

JavaScript and application project rows decide who owes what, the timing, the number of attempts
and who is told. The factory provisions the tables separately.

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
