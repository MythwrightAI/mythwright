# 0051: A command is defined once for both doors, and said in a channel only where it is marked

## Status

accepted

## Date

2026-12-17

## Context

On 2026-12-17 the owner typed `@conductor trash restore <id>` in #general to bring back a removed project, and was
told it was no command. They asked that the conductor take the Trash, and that the list of what it takes be "easily
transferrable between the conductor and the cli tools" (card 1636).

The words were shared already: the bot reads each command by how `mw`'s help writes it (`talk::taken`). What was not
shared was what each command does. The bot kept its own list (`talk::commanded`) and wired each command to its route a
second time (`talk::bidden`, `talk::asking`). With no ceiling set, the bot asked as the poster unchanged, so the fixed
list was what held it.

The proposal to run `mw`'s own command code inside the daemon went to two analysts. Both said no: that code finds its
sign-in on the machine, which inside the daemon is the owner's, and it prints, exits, reads input and touches files.
Their signed answer is in #codebase-review (thread `msg_1ma31emhqyqnywz4`). Decision 0024 stands: what is asked
through the conductor is the asker's.

## Decision

- Each form of a command is defined once, below both doors (`catalogue`): its words, the request it makes of the
  daemon's routes, and how its answer is read. `mw` sends it through its client; the bot through the daemon's own
  routes. Neither runs the other's code.
- A form is said in a channel only where it is marked so, after somebody looked at it. The mark says the most it may
  reach there, what it is held to there, and what it says back for every reader, refusals included. New, unknown or
  changed means unmarked; nothing is inherited from the command above it.
- What is asked is the least of three: what the poster holds, what the form reaches, and the bot's ceiling where one
  is set. Only the signed-in poster of the message is used, never a name in its words or a quotation.
- A setting may switch a marked form off in a workspace's channels. It only narrows, and is the owner's to say.
  Where a channel's workspace cannot be told, no form that may be switched off is done there, and what is done is
  held to the workspace whose switches were read.
- What a form does from a channel is all of it or nothing: where it cannot do all with its reach, it is refused
  before anything is written, and says what does it. A refusal is said in a sentence written for its reason; where
  the outcome is not known, the channel is told to look, never that nothing happened.
- Never marked, by rule: a terminal, a local file, a shell, `mw api`, standard input, a browser or the daemon's own
  machine, a secret taken in or printed, access given, what cannot be put back, and what runs until stopped.
- The first form is `trash restore <id>`: a project of the channel's workspace only, confirmed by the daemon in the
  same restore, reaching `projects:read` and `projects:write`. A project that took channels of its own or blueprints
  with it is refused there with its entry kept, pointed to `mw trash restore <id>`. The list of the Trash stays each
  reader's own.

## Reasons

- One definition cannot mean one thing in a terminal and another in a channel, and a form moved there is written once.
- Running `mw`'s program in the daemon would ask as the owner wherever a command missed being handed the asker.
- "Everything unless marked out" would make a command added to `mw` sayable in every channel the day it lands.
- An answer posted in a channel is read by everybody in it, now and later; what the poster may read is not theirs.

## Alternatives considered

- **Run `mw`'s command code in the daemon, in process.** Asks as the machine's sign-in where it slips; prints and
  exits where nobody reads.
- **Start `mw` apart for each command, with a credential made for it** (as `mw mcp` starts it). Sound, but a second
  process for what a shared request does in place; dropped by the analysts once the shared piece was named.
- **Every command sayable unless marked out, with a setting.** Turns the bot's rule round; a setting would then give.

## Consequences

- Each wired command of `talk::commanded` (`WIRED`) moves to the catalogue one at a time, each marked as it is looked
  at; until it moves it stays as it is.
- A form's reach is fixed in code with its mark. Until card 1641 (channels given back, blueprints kept to be started
  by name, never applied by themselves), the owner's own case, a project with a channel and a fleet, is answered in a
  channel with "use `mw trash restore <id>`" and nothing changed.
- What a restore of a project leaves behind for a reason nobody foresaw is kept with the project and said in an event
  to whoever may read it (`trash.left`), and never tried again by itself.
- The bot answers a message once, however often it is handed on, but only while it is among the last 1,024 heard,
  in memory. A form that is not safe said twice must keep a lasting mark of being done before it is marked.

## Where it lives

- `crates/catalogue` (forms, requests, answers, marks); `catalogue::trash`.
- `talk::commanded` (`takes`, `reaches`), `talk::catalogued`, `talk::bidden::answer`, `talk::speaker` (`switch`, `off_in`).
- `api::trash` (`only` on a restore), `trash::Only`; `api::routes::bot` (`PUT /api/system/speaker/commands`).
- `mw trash restore`, `mw bots off|on`; tests `saidback.rs` (API), `trashsaid.rs` (CLI), `catalogued.rs` (talk).
