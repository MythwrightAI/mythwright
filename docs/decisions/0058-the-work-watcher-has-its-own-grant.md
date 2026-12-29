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

This list is fixed in the program (`grant` in `crates/api/src/moving.rs`). No row, file or blueprint adds to it.
What is not in it: `shell` and `shell-in` (running commands, and saying where they run), every scope of
secrets (`secrets:use`, `environments:secrets`), and `admin`, which changes the factory's settings.
A scope added to the factory later is not in it either.

Four actions also check the supervised instance:

- `activity.read` reads board positions, active slots and workloads, turn and public naming
  metadata, owners, the clock, journal positions, application `reminders` and the watcher prompt.
- `turn.queue` queues a task for a named agent on a reminder thread.
- `activity.append` adds a row only to the watcher's application `stalls` table.
- `board.return` moves a matching Doing visit to Ready and releases its assignment atomically.

There is no general record access and no scope to write boards, agents, records or settings.
The actions refuse a queue or return without exactly one enabled switch in the current protected table.
While disabled, the reader advances the journal cursors without listing boards, slots or events.

A factory rule may direct any future slot. Its writers must therefore hold every ordinary member scope
and the owner's additional scopes at rest, including `admin`, `shell` and access to secrets.
The watcher never receives these scopes. Each field of the application project's `reminders` table
takes them, including the switch, recipient, work, timing, fallback title and notice recipient.

What a writer must hold is a fixed list as well (`kernel::principal::watcher_scopes`), and an agent that
holds a scope outside it is never asked. `shell-in` is not on it. Once that scope exists, an agent given it
is passed over until the list names it, which is a change of this decision.

Each row keeps who wrote it last, and every read asks whether they may direct the watcher still.
A row that ships, unchanged, needs no writer. Any other without such a writer is held back and not used,
and so is every row changed before the table was guarded, until somebody with the authority saves it.

An agent is asked only by whoever opens every project it opens (decision 0012). Here that is asked of
whoever wrote the rule, whoever turned the watcher on and whoever wrote the prompt: as the round is planned,
and again as the turn is queued.

The same requirement covers applying the TOML, saving the prompt and loading or selecting a replacement.
A file follower lacks this authority. Only prompt bytes saved through the authenticated file API
can replace the shipped words. The factory records their digest and checks it on each read.

The reader excludes slots above the authority every writer had to hold. Queueing checks the
current slot again, including permission to run commands. This bound also covers role choices
and future assignees without trusting an actor name or a key's account.

For each enabled read, the shipped JavaScript plans the permitted steps from that snapshot and
the instance's remembered work. A replacement can omit steps. A queue or return must match
the action, key and exact arguments from the completed read in that run.
The actions check the rules and prompt again before acting.

JavaScript and application project rows decide who owes what, the timing, the number of attempts
and who is told. The factory provisions the tables separately.
Because turns can cost money, the shipped watcher requires explicit opt-in through a
`find=watcher` row. The factory owner receives a wake notice for each successful ask.
That row's `asks`, where it says one, is the most it asks in a day. With none, there is no limit.

## Reasons

An editable blueprint can use every permission it holds. Granting general agent, board or record writes
would let a change to a reminder alter unrelated work.

## Alternatives considered

- Extending the conductor itself would give every conductor more authority.
- Running as the owner would give the watcher access to secrets and attribute scheduled work to a person.
- A check inside the active JavaScript alone would disappear when someone replaced that file.
- Checking today's named slot alone would miss new agents, reassignment and later changes to permissions.

## Consequences

Each restricted action checks the caller, its key and its factory supervisor. A second instance cannot
borrow the grant. The return checks the visit and assignee again under the card's lock. The activity
reader omits private naming events and carries no conversation text.

Upgrading an unguarded table turns its old switch off, holds back the rows changed before, and tells the
owner once what is held and how to turn the watcher on. Stopped half way, the next start does all of it again.
The factory retains older replacement texts, but their previous selection needs fresh approval.
A narrower writer cannot edit even a rule aimed only at a less privileged agent.
Changes to the grant still need the owner's decision.

## Where it lives

`crates/api/src/moving.rs`, `crates/settings/src/reminders.rs`, `crates/studio/src/board/moving.rs`,
`behaviours/std/keep-moving.js`, `behaviours/std/keep-moving.toml` and the API suite's `moving.rs`.
