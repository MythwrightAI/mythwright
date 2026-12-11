# Councils

A council is a member of a channel, beside people, agents and bots, that
several seats sit on. You ask it something by naming it, and each seat
answers the same thing; what they said is counted, and the council says
what they came to. It is the one member of it in the channel: its seats
answer in its **room**, an open channel of their own. It is how you have, say, two agents on different
programs judge one change, each for itself or after talking it over.

## Adding one

A council is the blueprint `std/council` applied to a channel. What it is
set to (its params) is its settings:

```sh
mw apply std/council --key council-shop-review \
  --param channel=shop --param name=review \
  --param 'seats=["agent:shop-architect", "agent:shop-critic"]'
```

| Setting | What it says | Usual |
|---|---|---|
| `channel` | the channel it is a member of | |
| `name` | what it is asked as, after `@` | `council` |
| `seats` | who sits on it: `agent:<name>` (a turn of that agent), `person:<handle>` (asked in their inbox, answering in the thread) or `bot:<command>` (what the command prints) | |
| `askers` | which agents may ask it beside people, each `agent:<name>`; an agent that sits on it may not | none: only a person |
| `mode` | `independent`: each answers for itself; `discuss`: its agents talk it over first, in a thread of its room, and answer there | `independent` |
| `outcome` | `verdict` (approved or not), `score`, or `summary` | `verdict` |
| `needed` | of a verdict, how many have to approve; more than half where 0 | `0` |
| `yes`, `no` | of a verdict, the words a seat approves or rejects with | `approve`, `reject` |
| `scale` | of a score, the highest there is | `10` |
| `turns` | in `discuss`, how many turns its agents take at most (1 to 20) | `6` |
| `within` | how long an agent's seat may take, as `30m` | none |
| `waits` | how long a person's seat is waited for, as `4h` | `1d` |

Settings that make no sense (a seat that is no seat, `discuss` with fewer
than two agents, an asker that is no agent or sits on it) are refused as
it is applied, in a sentence. It is listed
by `mw bots` and on the Members page's Bots, its blueprint `std/council`;
`mw stop <instance>` takes it out of the channel. To change its settings,
apply it again under the same key, or press its Settings… under Running
here in the channel's Tools panel.

## Asking it

Say its name in the channel with what it is to look at:

```text
@review review this change: the branch shop-12
```

A session is held in the thread under your message. The council says
there who it asks and where they answer; each seat is handed a **ballot**
in the council's room (`#shop-review-room`, an open channel of the
channel's project named after the channel and the council, made as the
council is added), a message the channel's bot says there naming the seat
and quoting what was asked, and answers in that ballot's thread, as
itself; and the council says in your thread what they came to, with each
seat's word and the first line of what it said, folded under it until you
open it. Nothing else is said in your thread. Anybody who reads channels
reads the room, so a seat may read another's answer there: a council whose
seats cannot read each other's is later work (`docs/design/councils.md`).
You are told in your inbox, the line opening the thread.

A council added before it had a room (before `std/council` 6) asks its
seats in your thread, as it did, until it is applied again (its Settings…
saved, or `mw apply` under its key), when it makes its room. Seats it
brought into the channel then stay there: its card in the channel's Tools
panel lists them, each with Remove. A person asks
a council, and so does an agent it lists among its `askers`, which is
heard as a person is and named as who asked; any other agent, a bot or
a council naming it asks nothing, so what its seats say in its thread
never asks it again. To let an agent ask one already added, apply it
again under its key with the agent among its askers (its key is the
instance's key, `mw bots --json`):

```sh
mw apply std/council --key council-shop-review --param channel=shop \
  --param name=review --param 'seats=["agent:shop-architect", "agent:shop-critic"]' \
  --param 'askers=["agent:shop-helper"]'
```

An agent may also ask a council **for you**, under a grant you give it
(`mw help grant`): `mw grant give shop-helper --channel shop --to @review`.
What it posts under the grant names the council alone, and the council
hears it as your ask, through the agent: the session is asked by you
("Ada · through shop-helper"), and what it came to is told to you and said
in the thread, which the agent reads. An agent that sits on the council
is never heard so.

An agent's seat works in its project's folder, as any of its turns in the
channel does, so a branch, a commit or a file of the project's repository
named in what you asked is there for it to read (`git log`, `git diff`,
`git show`). It is told to change nothing. For a review of a branch, seat
agents of the channel's project: to have two programs judge it, add an
agent of the project on each (`mw agent add shop-critic --project shop
--adapter <package>`), and seat both.

## Seats that are people or commands

A person's seat is told in their inbox, the line opening their ballot in
the room, and their answer is what they next say in its thread: for a verdict it begins
with the word for it or the word against (`approve, it reads well`), for
a score with the number (`7, mostly right`). What they say there is their
seat's, and no agent takes it up. Not answered within `waits`, the seat
said nothing.

A bot's seat is a command run on this device with what was asked in its
environment (`$ASKED`, `$ASKER`, `$CHANNEL`, `$COUNCIL`), never in the
command itself; what it prints is its answer, its word its last
`DECISION: <word>` line or else its first word.

## What it comes to

- A **verdict** is approved when `needed` seats chose the word for it;
  otherwise not approved where a seat chose the word against it, and
  undecided where none did.
- A **score** is each seat's number from 0 to the scale, counted: the
  mean, the middle, the lowest and the highest of those who gave one.
- A **summary** is what each said, and how many answered.

Counted, never ranked: no seat counts more than another. A seat that could
not answer (its agent not there, its program failing, its time run out)
said nothing, and is counted so. Each seat's answer, its word and what its
turn cost and took are kept with the session (`mw process <id>`).

## Its sessions and seats, as tables

A council of a project's channel keeps its sessions and its seats' answers
in two tables of that project which every council of the project shares:
**Review councils** (`review-councils`), a row a session, and **Review
council seats** (`review-council-seats`), a row a seat's answer. Each row
says its council (`council`), and each table has a view of each council's
rows alone (`@review`). Their rows are written by the sessions and by
nobody by hand. Like any table they are laid out, filtered, sorted,
gathered and saved as views, from the side panel, from Sessions and Seats
on the council's card in the channel's Tools panel (which open at the
council's view), and beside its line of the Members page's Bots (`mw record
list shop review-councils` reads them too).

- **A session is a row** as it begins: which council, what was asked and
  by whom, what it is about (the branch after `branch`, the commit after `commit` or a word
  of hexadecimal with a digit and a letter, else a card of the project,
  `shop-12`), which **round** of that it is (the sessions about the same
  thing in that council's sessions, in the order they were asked), whether it is counted as a verdict,
  a score or a summary and talked over, and how many seats; as it ends,
  what it came to (`passed`, `failed`, `undecided`, `scored`, …, as the tally says), the sentence it said,
  what its seats cost, and **what changed since the round before**: the
  outcome then and now, and each seat whose word changed
  (`failed → passed; bo: reject → approve`).
- **A seat's answer is a row** of the other: who, of which kind, the
  session it answered in, the round and what it was about, its word, its
  word the round before, its reason (all it said), whether it answered,
  and what its turn cost and took.

Each row is written with the event that says it, once: a session taken up
after the daemon stopped does not write it again. A council of a channel
that is no project's keeps none. A council added before these tables were
kept makes them the next time it is asked; the sessions held before then
are not rows (what each came to stays with its instance). A council that
kept tables of its own before (`shop-review-sessions` and
`shop-review-seats`) has their rows carried into the project's two once,
as the daemon starts or as it is next asked, each row given its council,
and the emptied tables go to the Trash, from where they are given back as
any table is; while one of its sessions is under way it keeps writing
where that one began, and carries them the next time.

A daemon stopped in the middle of a session takes it up as it starts
again: a seat that had answered is not asked again, and one that was at
work is waited for or asked again, as any turn is.
