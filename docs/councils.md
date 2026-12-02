# Councils

A council is a member of a channel, beside people, agents and bots, that
several seats sit on. You ask it something by naming it, and each seat
answers the same thing; what they said is counted, and the council says
what they came to. It is how you have, say, two agents on different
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
| `mode` | `independent`: each answers for itself; `discuss`: its agents talk it over in the thread first | `independent` |
| `outcome` | `verdict` (approved or not), `score`, or `summary` | `verdict` |
| `needed` | of a verdict, how many have to approve; more than half where 0 | `0` |
| `yes`, `no` | of a verdict, the words a seat approves or rejects with | `approve`, `reject` |
| `scale` | of a score, the highest there is | `10` |
| `turns` | in `discuss`, how many turns its agents take at most (1 to 20) | `6` |
| `within` | how long an agent's seat may take, as `30m` | none |
| `waits` | how long a person's seat is waited for, as `4h` | `1d` |

Settings that make no sense (a seat that is no seat, `discuss` with fewer
than two agents) are refused as it is applied, in a sentence. It is listed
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
there who it asks; each seat answers there, as itself; and the council
says what they came to, with each seat's word and the first line of what
it said. You are told in your inbox, the line opening the thread. Only a
person asks a council: what its seats say in its thread never asks it
again.

An agent's seat works in its project's folder, as any of its turns in the
channel does, so a branch, a commit or a file of the project's repository
named in what you asked is there for it to read (`git log`, `git diff`,
`git show`). It is told to change nothing. For a review of a branch, seat
agents of the channel's project: to have two programs judge it, add an
agent of the project on each (`mw agent add shop-critic --project shop
--adapter <package>`), and seat both.

## Seats that are people or commands

A person's seat is told in their inbox, the line opening the thread, and
their answer is what they next say in the thread: for a verdict it begins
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
turn cost and took are kept with the session (`mw instance <id>`).

A daemon stopped in the middle of a session takes it up as it starts
again: a seat that had answered is not asked again, and one that was at
work is waited for or asked again, as any turn is.
