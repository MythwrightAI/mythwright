# 0058: The work watcher has its own grant

## Status

accepted

## Date

2026-12-30

## Context

A stalled worker cannot be relied upon to ask for help. The factory needs to wake agents without
someone remembering to run a command. Decision 0024 credits scheduled work to the conductor.
The conductor itself lacks permission to assign turns, move cards or write records.

The owner said yes on 29 and 30 December 2026, to this and nothing wider. Once it is on, the watcher may by itself remind an
agent about work that has waited, put a card nobody works back in line, and send inbox messages. It may read what the
decision lists below, and is told whether a card waits and for what.

It may be told which agents there are, with their role, their project, whether they are busy, and whether the work of their
project is stopped. It may also be told which of them work from outside, and which its rules may not ask. Of an agent's turn
it may be told when it began and ended, in which conversation, and whether it went well.

It may be told who mentioned or answered whom and where, never what was said. It may be told who made each project, who the
factory's owner is, and that a person moved a card by hand and when, not who. Of each card in the columns it watches it may
be told the number, project and column, whom it is given to, when it was last changed and how often it was moved.

The factory may look up for it what each agent may do and which projects it opens, and tells it only the answer. It changes
nothing by reading, and it is off until the owner turns it on.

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
  Of each active agent it tells the name, project and role, whether the factory starts it, whether it is
  busy, which rules may not ask it, and whether the work of its project is stopped. That last is for
  mentions, which have no card to say that they wait.
  It also asks each card's path, as the factory, whether the card waits for somebody else (below).
- `turn.queue` queues a task for a named agent on a reminder thread.
- `activity.append` adds a row only to the watcher's application `stalls` table.
- `board.return` moves a matching Doing visit to Ready and releases its assignment atomically.

A card may wait for somebody other than its agent, and only the card's path says so. The path rests on
tables the watcher has no scope to read. The action therefore asks it as the factory, and hands on one word
for each card: nothing, or what it waits for (`move`, `answer`, `press`, `own`, `stopped`, `cards`, `turn` and
the like, `Waits::held`). For that word these are read, of each project with a card in a watched column:

- its tables `stages` (the board's rules), `agents` (the team) and `actions` (what a column asks to be pressed);
- the card's own row and history, the agents' turns on it, and the row of its kind;
- the cards it waits on and those worked before it, of another project's board too;
- the places of its column (`std/pool`), whether its agent was stopped, and whether the project's work is.

No row, name, reason or text of these reaches the script, the prompt or an event. Where the path cannot
be asked the word is `unknown`, and the card counts as waiting. While a card waits, nobody is asked about it,
it is not put back, and no time is counted. Its hour begins with the first round that finds the wait over.
`turn.queue` and `board.return` ask the same again as they act.

A card is put back to Ready once, as its rule says (`returns`, 1 as it ships), and after that a person is
told. It is counted for the card, and begins anew once a person moves the card by hand.
What is owed by an agent the watcher may not ask is told to a person once, without naming the agent.

There is no general record access and no scope to write boards, agents, records or settings.
The actions refuse a queue or return without exactly one enabled switch in the current protected table.
While disabled, the reader advances the journal cursors without listing boards, slots or events.

A factory rule may direct any future slot. Its writers must therefore hold every ordinary member scope
and the owner's additional scopes at rest, including `admin`, `shell` and access to secrets.
The watcher never receives these scopes. Each field of the application project's `reminders` table
takes them, including the switch, recipient, work, timing, fallback title and notice recipient.

What a writer must hold is a fixed list as well (`kernel::principal::watcher_scopes`), and an agent that
holds a scope outside it is never asked. `shell-in` is not on it. Once that scope exists, what an agent given
it owes is told to a person until the list names it, which is a change of this decision.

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
A card put back is begun again by a worker, a new piece of paid work that this limit does not count.

## Reasons

An editable blueprint can use every permission it holds. Granting general agent, board or record writes
would let a change to a reminder alter unrelated work.

## Alternatives considered

- Extending the conductor itself would give every conductor more authority.
- Running as the owner would give the watcher access to secrets and attribute scheduled work to a person.
- Giving the watcher `records:read` for the path would open every ordinary table of every project to it.
- Judging a wait from the card's own row needs no more reading, and would be a second judgement beside the
  path. It would miss a press, a place, a paused rule, a stopped agent and a review left for a person.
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
`crates/agents/src/path.rs` (`Agents::waits`), `crates/deciding/src/path/waits.rs` (`Waits::held`),
`behaviours/std/keep-moving.js`, `behaviours/std/keep-moving.toml` and the API suite's `moving.rs`.
