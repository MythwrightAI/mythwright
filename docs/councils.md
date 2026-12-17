# Councils

A council is a member of a channel, beside people, agents and bots, that
several seats sit on. You ask it something by naming it, and each seat
answers the same thing; what they said is counted, and the council says
what they came to. It is the one member of it in the channel: its seats
answer in its **room**, an open channel of their own, or, where it is
**blind**, each in a channel of its own. It is how you have, say, two agents on different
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
| `seats` | who sits on it: `agent:<name>` (a turn of that agent), `role:<word>` (any agent of that role, drawn each session), `among:<name> <name> …` (one of them, drawn each session), `person:<handle>` (asked in their inbox, answering in the thread) or `bot:<command>` (what the command prints) | |
| `pick` | how a seat of a role or a list is drawn among those left: `random`, `first`, `turn`, `least` or `rank` | `random` |
| `askers` | which agents may ask it beside people, each `agent:<name>`; an agent that sits on it may not | none: only a person |
| `mode` | `independent`: each answers for itself; `discuss`: its agents talk it over first, in a thread of its room, and answer there | `independent` |
| `outcome` | `verdict` (approved or not), `score`, or `summary` | `verdict` |
| `needed` | of a verdict, how many have to approve; more than half where 0 | `0` |
| `yes`, `no` | of a verdict, the words a seat approves or rejects with | `approve`, `reject` |
| `scale` | of a score, the highest there is | `10` |
| `turns` | in `discuss`, how many turns its agents take at most (1 to 20) | `6` |
| `within` | how long an agent's seat may take, as `30m` | none |
| `waits` | how long a person's seat, or an external agent's, is waited for, as `4h` | `1d` |
| `blind` | `yes`: each agent seat answers in a channel of its own and reads no other's answer; `no`: every seat answers in the room; empty: blind where every seat can be kept apart | empty |
| `procedure` | the blueprint each session runs: the one that ships, or one of your own | `std/council-session` |
| `memory` | what a seat is handed of the round before about the same thing: `own` (its own word and reason), `fresh` (nothing), `all` (every seat's reasons, named by nobody) | `own` |
| `pass` | of a score, the least mean that passes it; none where 0 | `0` |
| `least` | of a score, how many scores it takes to be counted; more than half of the seats where `pass` is said, if 0 | `0` |
| `reporter` | who words its report: `bot`, its count alone; or `agent:<name>`, a captain (below) | `bot` |
| `captain_sees` | how its captain is handed the ballots: `named`, each by its seat's name; `numbered`, by its number | `named` |
| `report` | what your thread is told: `reasons`, each seat's word and why; `count`, each seat's word alone | `reasons` |
| `discussion` | `none`: each seat answers alone; `asked`: each is first asked whether to talk it over, and where more than half say `talk`, its agents do; `always`: its agents talk it over first; empty: as `mode` says | empty |

In the client, the add dialog asks two of these in words: *How many must
approve*, of a verdict (more than half, all of them or a number up to the
seats), and *How long each has to answer*, from ten minutes to a day. Each
says what is usual, and only what is chosen otherwise is set.

Settings that make no sense (a seat that is no seat, `discuss` with fewer
than two agents, an asker that is no agent or sits on it) are refused as
it is applied, in a sentence. It is listed
by `mw bots` and on the Members page's Bots, its blueprint `std/council`;
`mw stop <instance>` takes it out of the channel. To change its settings,
apply it again under the same key, or press its Settings… under Running
here in the channel's Tools panel. Its Settings ask each in words, as the
New council window does: How many must approve, How long each has to answer.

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
reads the room, so a seat may read another's answer there: that is an
**open** council. You are told in your inbox, the line opening the thread.

## Blind seats

A **blind** council keeps its seats apart: each agent that sits answers in
a channel of its own, `@review in #shop · ann`, kept to it and to whoever
added the council (and the project's conductor, which hands the ballot
there). No seat reads another's answer, turn or anything said of it, by
any door; the council says in your thread that each answers in a channel
of its own, and what they came to, as an open one does.

What keeps them apart is walls. An agent with no wall, or whose sign-in
cannot be told apart from what it is asked, is in no kept channel, so a
council set `blind = yes` with such a seat is refused, in a sentence that
names it and says what to do: give it a wall, or make the council open
(`blind = no`). So is one with a person's seat, one whose seats talk it
over first (`discuss`), one of a channel that is no project's, and one
added by somebody who may not bring agents into channels (`agents:write`).
Left to its usual, a council is blind where every seat can be kept apart,
and open otherwise; its card in the Tools panel says which, and why it is
open where it could have been blind. On a factory started with no walls
(`--walls off`, Windows, macOS) every council is open. In the side panel's
Channels, the seat channels you are in are drawn under the council, in its
channel's Councils, each by its agent, and not among the project's
channels (unless you pinned one or put it in a group of your own). Under its settings
the card says, for each seat and each agent that may sit in it, what lets
it see past its seat: it reads the asking channel, where the council's last
report is said; it holds `private:councils`, which reads every ballot; or it
has no wall.

A blind council may talk it over first (`discussion = always`, or `asked`
and more than half say `talk`): the talk is in its room, which anybody
who reads channels reads, and each seat's vote after it is a ballot in its
own channel carrying the room's talk as it stood when it ended, what each
seat said and anything a person said there, since that channel's thread
remembers nothing of the room.

```sh
mw apply std/council --key council-shop-review --param channel=shop \
  --param name=review --param 'seats=["agent:shop-architect", "agent:shop-critic"]' \
  --param blind=yes
```

A council added before blind seats (before `std/council` 8) stays open
until it is applied again with its settings.

## A procedure of your own

What a session does is a blueprint, its **procedure**: `std/council-session`
as it ships, which asks one question in the council's format. Yours may ask
more, each with a format of its own, and say what each outcome leads to.
Load it while the factory runs and set the council to it; its next session
runs it, and one under way finishes as it began:

```sh
mw blueprint load examples/councils/two-questions.js
mw apply std/council --key council-shop-review --param channel=shop \
  --param name=review --param 'seats=["agent:shop-architect", "agent:shop-critic"]' \
  --param procedure=two-questions
```

`examples/councils/two-questions.js` asks for a verdict and, where the seats
approve, a score of how good it is. It hands the session that ships its
`questions`: each its `words`, a format (`outcome`, `yes`, `no`, `needed`,
`scale`, `pass`, `least`; the council's where it says none) and `leads`, what
each outcome leads to (`{ "passed": 2 }`: question 2 next; any other ends the
session with that question's). Each seat answers a ballot a question, each
ballot keeping the format it was handed with however the council is set
meanwhile, and the council says each question's count in your thread. A
procedure that cannot be started is said there too, with what to do.

## Seats that rotate

A seat may be any agent of a role (`role:reviewer`) or one of a list
(`among:shop-architect shop-critic shop-helper`). Who sits in each is
drawn once a session, as it begins, before any question, so every
question, the talk and the captain see the same agents; over many sessions
the Ballots table says how each agent judged. Never the same agent twice
in one session, never an agent named in another seat, and never the
captain. Where too few agents are left, the seat has nobody and has not
answered, said so ("no agent of `reviewer` apart from the other seats"):
a session never waits for an agent. A blind council never draws an agent
that cannot sit blind. Named seats that repeat an agent are refused.
In the client, the add dialog's *Seats drawn each session* adds a seat of
any agent of a role (the roles of the agents that can sit) or makes the
agents checked one seat drawn among them (*One of those checked*), and asks
how a drawn seat is chosen.

An external agent, one you bring yourself that the factory does not start
(`mw help seat`), sits as any agent does: drawn by its role or from a
list, or named (`agent:walls`). Its ballot is handed as any agent's, and
waits in its queue with a line in its inbox; it answers with `mw --as
walls agent answer <turn> <word> <why>`, within `waits` (a day unless
said), or the seat has not answered. It sits blind as a person in the
channel would: it reads its seat channel with its own credential.

## A captain

A council may have a **captain**, an agent that coordinates it and does
not vote (`reporter = agent:<name>`, or Who reports in the add dialog).
Once its last question has closed, the captain is handed every ballot of
the session, by each seat's name (or by its number, `captain_sees =
numbered`), in a thread of the room, or in a channel kept to it where the
council is blind, and asked to write the report for whoever asked: what
it came to and why, and where it thinks the seats are wrong. What it
writes is said in your thread under the count, marked as its own; it
cannot change the count, holds no seat unless one names it, and runs
nothing. A captain that fails or runs out of time leaves the count, with
one line saying why. What it wrote, or why it wrote nothing, is kept on the
session's row of Council sessions (`captain`, `captain_said`), read as the
rest of that table is (from `std/council` 13: a council applied before keeps
it from when it is next applied). A blind council's captain is kept apart as a seat is:
it needs a wall.

## Talking it over

With `discussion = always` (or `mode = discuss`) a council's agents talk
it over in a thread of its room first, a turn at a time, until they agree
or have had `turns`, and then each answers there. With `asked`, each seat
is first handed a ballot asking whether to talk it over, answered `talk`
or `alone`: a question like any, kept with the ballots; where more than
half say `talk`, they do, and otherwise each answers alone. Your thread is
told what they chose ("Talk it over first: …") above the count. A question
of a procedure of your own may say its own `discussion`.

Each seat is handed what its council's `memory` says of the round before
about the same thing, for each question it is asked: its own word and reason
to that question (`own`, the usual), nothing (`fresh`), or every seat's
reasons to it named by nobody (`all`). Whoever asked is
always told every reason, named.

A council added before it had a room (before `std/council` 6) asks its
seats in your thread, as it did, until it is applied again (its Settings…
saved, or `mw apply` under its key), when it makes its room. Seats it
brought into the channel then stay there: its card in the channel's Tools
panel lists them, each with Remove. A person asks
a council, and so does an agent it lists among its `askers`, which is
heard as a person is and named as who asked; any other agent, a bot or
a council naming it asks nothing, so what its seats say in its thread
never asks it again. Another agent that names it is told so under its
message, with the names of its seats to ask them by. To let an agent ask one already added, apply it
again under its key with the agent among its askers (its key is the
instance's key, `mw bots --json`):

```sh
mw apply std/council --key council-shop-review --param channel=shop \
  --param name=review --param 'seats=["agent:shop-architect", "agent:shop-critic"]' \
  --param 'askers=["agent:shop-helper"]'
```

A council whose process does not run (it failed, or was stopped) hears
nothing. The factory says so under a message that names it: that nobody
was asked, why, and its seats' names. Apply it again to have it heard.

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
turn cost and took are kept as its ballot (below); a council of a channel
that is no project's keeps no tables, and its seats' words are in its room.

## Its sessions and ballots, as tables

A council of a project's channel keeps its sessions and its seats' ballots
in two tables of that project which every council of the project shares:
**Council sessions** (`council-sessions`), a row a session, and **Ballots**
(`council-ballots`), a row a ballot a seat was handed. Both are kept
private: only whoever holds `private:councils` reads them (the owner does;
an agent does not unless given it by name), so a seat never reads another's
ballot there, finds one by search, or is told a row was written. Applying a
council of a project takes holding `private:councils`; whoever does not is
refused, saying so, and a council applied before goes on as it was. Each
row says its council (`council`), and each table has a view of each
council's rows alone (`@review`). Their rows are written by the sessions
and by nobody by hand. Like any table they are laid out, filtered, sorted,
gathered and saved as views, from the side panel, from Sessions and Ballots
on the council's card in the channel's Tools panel (which open at the
council's view, and are offered only to whoever may read them), and beside
its line of the Members page's Bots (`mw record list shop council-sessions`
reads them too).

A council added before its ballots were kept private (card 1076) and not
applied again since keeps its sessions
in the tables of before, **Review councils** (`review-councils`) and
**Review council seats** (`review-council-seats`), which anybody who reads
records reads, until it is applied again (its Settings… saved, or `mw
apply` under its key); its rows there stay where they are.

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
- **A seat's ballot is a row** of the other, written before the seat is
  asked: who, of which kind, the session and which seat and question, the
  round and what it is about, the format (`verdict: approve or reject`),
  what it was handed (what was asked), the deadline, and its word the
  round before; and as the session ends, how it ended (`answered` or
  `unanswered`), its word, its reason (all it said), whether it was asked
  again, the program and model its agent ran on, and what its turns cost
  and took. When it was handed and answered are the row's own times.
- **An answer that does not fit is asked again once.** An agent whose
  answer does not end with a word its ballot counts (`DECISION: approve`)
  is asked once more in the same thread, told what fits; a second miss,
  like a failed turn or one past `within`, is no answer, said with why.
- **What a session ends saying** is what the seats came to and its
  figures, never their words: those are in the asking thread, the ballots'
  threads and the table, each read by whoever may. Whoever reads
  blueprints reads a session's runs without what its steps gave unless
  they also read the ballots (`mw run <id>` says it is kept from them).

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
