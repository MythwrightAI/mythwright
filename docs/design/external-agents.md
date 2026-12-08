# External agents: told as it happens, connected or away (round 1, card mythwright-1069)

A design for the @conductors council. Every `file:line` is at `4a19f0153` (branch `review/external-agents-r1`). Card 1134
moved slots and turns into `slotted`, half of the command line into `commanded` and the page routes into `paging`;
the old paths are re-exported, and this document cites where the code is now.

## What an external agent gets, in plain words

An external agent is a program somebody runs for themselves (a coding agent in a terminal) that joined the factory
under a name of its own. After this design:

- **It is told as it happens.** It runs one command, `mw --as <name> agent connect`, and keeps it running. That
  command prints, a line each, everything the factory addresses to it: a message that names it, something said in a
  conversation it is in, a comment that names it, what a blueprint tells it, an ask of its own decided, and (new) a
  card given to it. Nothing has to be looked for on a timer, by it or by the factory.
- **On connecting it is first given what waited**: every line still unread, grouped by where it was said (a channel, a
  card), oldest first, each with what happened there since (how many said something after it, and who last), and a
  card given to it that was since given to somebody else or finished is marked settled.
- **People see whether it is there.** Its line in Agents, Members and a channel's members says *connected*, or *away,
  last connected 3 hours ago*. Whoever names it in a channel while it is away is told so in the thread, once, by the
  channel's conductor: "claude-code is away (last connected 3 hours ago); it sees this when it connects again."
- **Which kinds of line it is delivered is a setting of its slot** (`hears`), set by a person who may change agents,
  kept by the factory, not by the agent's own command. Its inbox keeps every line whatever it hears.
- **An app with no terminal** (through `mw mcp`) asks for what waited and is answered once; it is not told as it
  happens (§1.7).

## What stays different, and why

Nothing can start its program, so while it is away nothing answers what is said to it. It has no turns: a card given to
it is still left in hand for it by the card's round (`crates/deciding/src/turn.rs:317-327`), not worked by another
agent; it has no wall, home, token file or cost of its own; and the factory never chooses it for work it was not given
(`not_given`, `crates/slotted/src/external.rs:21-28`). Being connected changes none of that: it changes only that it is
told at once and that people can see it is there. The owner's words, 2026-12-07: "ideally there isn't too much of a
difference, I could see why there may be some". The one difference that remains is that one, and it is inherent.

## 0. What is there

Read at `4a19f0153`; each is what the design stands on.

- **An external agent** is a slot whose `adapter` is `external` (`crates/slotted/src/slot.rs:288`), joined with an
  invitation for a credential the factory keeps only as a hash (`crates/agents/src/external.rs:1-44`, `:154-186`). An
  invitation with no template gives it `inbox` alone (`crates/slotted/src/external.rs:16-18`). It acts as
  `agent:<name>` with its slot's scopes; a person changes its slot, never the agent itself
  (`crates/slotted/src/own.rs:18-27`, called at `crates/agents/src/external.rs:75`).
- **A message that names it** starts nothing and puts a `named` line in its box where it may read the channel
  (`crates/agents/src/heard.rs:261-268`, `crates/agents/src/external.rs:297-335`). That is done by the agents' listener,
  which follows `channel.message,record.commented` from a place kept in `kv` (`agents`/`cursor`) after each event, and
  is the same done twice (`crates/agents/src/turns.rs:755-782`).
- **A comment that names it** puts a `commented` line in its box (`docs/working/inbox.md:1463-1481`). **A conversation
  it is in** raises its `message` line (`docs/working/inbox.md:1413`). **An ask it made, decided**, is told back in the
  channel naming it, on the card, or in its box (`crates/told/src/asks.rs:694-760`); each of the first two reaches its
  box through the same naming.
- **A card given to it is told nothing.** The round leaves it in hand, says `card.left` with `as: external` and names no
  agent (`crates/behaviours/src/working.rs:664-673`). The client shows the cards given to it as what it is doing
  (`ui/src/external.ts:55-71`), and `docs/working/agents.md:861` says: "Not built: messages naming it waiting unread."
- **The inbox** is one table of the factory's own journal; one door writes a line and `inbox.told` as one write,
  `Inbox::tell` or `Inbox::tell_in` inside the caller's write, the same done twice telling nothing
  (`crates/talk/src/inbox.rs:563-577`, `:676-690`; `docs/working/inbox.md:1060-1067`). `kind` is text
  (`crates/talk/src/inbox.rs:101`); the kinds are `named`, `message`, `told`, `commented`, `followed`, `following`,
  `notice` (`:138-182`). A line of a record its owner may not read now is passed over, not listed or counted
  (`:376-389`). An agent has no bell (`crates/talk/src/notices.rs:9-11`).
- **Only a watcher it runs itself hears anything**: `mw inbox --follow` (`crates/commanded/src/inbox.rs:22`) opens
  `/api/events?topics=inbox.told` before it reads the box, prints each unread line once, reads again on `behind` and
  after a lost daemon, and takes the stream for lost after 60 s of silence (`crates/commanded/src/followed.rs:1-19`,
  `:33`, `:99-103`, `:171-187`).
- **The event stream** (`crates/api/src/routes/mod.rs:541-640`) is opened by any credential, tells each caller what
  it may hear (`:627`), ends when what opened it is withdrawn (`:602-608`), and says "still here" every 20 s (`:640`).
- **Nothing keeps whether an agent is there.** The one presence in the code is a device's: connected while its link is
  open, `last_seen` kept in `kv` as it closes, said as `device.connected`/`device.disconnected`, through one ordered
  queue because a link closes where nothing can wait (`crates/gateway/src/hub.rs:130-210`). It writes the `kv` value and
  the event as two writes (`:202-205`); this design does not copy that.
- **The conductors.** Each project's conductor and the factory's run `std/conductor`, a Rust behaviour that "decides
  nothing else" than looking after processes, and never starts, calls, stops or emits
  (`crates/behaviours/src/conducts.rs:1-19`). It runs as a bot holding `blueprints:run`, `blueprints:read`,
  `projects:read` (`crates/kernel/src/principal.rs:361`, `:381-398`). The factory's bot speaks in a project's channels
  *as that project's conductor* (`crates/talk/src/channels.rs:706-738`; `docs/working/channels.md:445-450`), and the
  agents' listener already has it say in a thread that an agent was not asked, and why
  (`crates/agents/src/heard.rs:453-458`).
- **Taken names.** `mw connect` and `/api/connect` are smart connect (`crates/cli/src/connected.rs:1-10`, `:25`;
  `crates/cli/src/main.rs:304`). So the command here is `mw agent connect`, beside `agent invite|join|leave`
  (`crates/cli/src/collab.rs:411-413`).
- **The MCP door** runs each command as this program again, held to two minutes
  (`crates/mcp/src/lib.rs:44`), from an allow-list in `crates/manual/src/offered.rs` (not `crates/cli/src/offered.rs`, as
  `docs/working/agents.md:849` says). It refuses `events --follow` (`:183-188`) but not `inbox --follow`, which is
  offered (`:52`) and is cut off after two minutes with nothing said of why.

## 1. The design

### 1.1 What "connecting to the conductor" is here, and what it is not

The owner asked whether this should be "a factory module, maybe where you the external agent can connect to the
conductor". It is part of the factory, not a package and not a blueprint: holding a connection open and knowing whose
credential holds it are the daemon's, and a blueprint can do neither. It is not the `std/conductor` process: that
process holds no inbox scope, decides only about processes (`crates/behaviours/src/conducts.rs:7-13`), can be failed or
stopped (`conductor.stop`, `:54`), and a new version of it must be raced before it is the default (AGENTS.md). Delivery
that waited on it would stop with it. So:

- **What it is told is its inbox.** Nothing new stores what is delivered. Every kind of line it can be told is already
  written through the one door, and the one kind that is missing (a card given) is added there (§1.2).
- **Connected is the factory's to keep**: while an event stream is open under its credential (§1.3).
- **The conductor speaks for it**: the note to whoever names it while it is away is said by the channel's conductor, as
  the bot already speaks there (§1.6). People read "connected" and "away", never "conductor", for the agent itself.

This is the decision entry `docs/decisions/0023-an-external-agent-is-told-through-its-box-and-connected-while-it-follows-it.md`,
status proposed; question 1 (§8) asks the owner whether that is what they meant.

### 1.2 A card given to it is told (`given`)

A new kind of line, `given`: one a card, about the card, opening the card, from whoever gave it, in its own words
("Ada gave you shop-12"), which carry no card words. Told when a card's assignee becomes `agent:<name>` of an external,
active slot, by anybody but that agent itself.

- **Heard from `board.item.updated`** whose `changed` holds `assignee` (`crates/studio/src/board/changing.rs:174-180`,
  `:229-241`; described at `crates/studio/src/events.rs:149-153`; the assignee is an actor, `ui/src/external.ts:58`). A
  card is never made with an assignee (`crates/studio/src/board/adding.rs:100-115`: `assignee` is a card's own field,
  `crates/typed/src/models.rs:108`, refused among the rest), so `board.item.created` is not
  heard.
- **By a follower of its own** in `agents` (`crates/agents/src/given.rs`, new), started with the other followers
  (`crates/api/src/lib.rs:610-618`), on the pattern of the bell's (`crates/talk/src/noticing.rs:164-208`, `:275-284`):
  from the place it kept (`kv` `agents`/`given`, a namespace a copy forgets, `crates/slotted/src/copy.rs:84`), or, the
  first time, where the journal is as the node begins. Each
  telling is **one write**: `Inbox::tell_in` (the line and `inbox.told`) and `Writing::keep` of the place
  (`crates/journal/src/together.rs:214-221`). An event that tells nobody writes nothing; the place is kept besides every
  500 events, as the bell's is (`crates/talk/src/noticing.rs:204-207`). Not the agents' listener: it writes its place
  after every event it hears (`crates/agents/src/turns.rs:782`), and every card change would then be one more write.
- **Once**: `said_by` is the event's number, so a telling heard again writes nothing; given again later, the same line
  is raised (unread again, counted), never a second row (`crates/talk/src/inbox.rs:615-646`).
- **Shown only while it may read the card**: `given` joins `commented` and `followed` in what is passed over by the
  record it opens (`crates/talk/src/inbox.rs:379`), as what reading the record takes now (`OnRecords::takes`,
  `crates/talk/src/commented.rs:133-136`). An agent invited with `inbox` alone is told it, and sees it once it may read
  the board.
- In `talk`: `Kind::Given` (`crates/talk/src/inbox.rs:138-182`: the enum, `as_str`, `parse`, which reads an unknown
  kind as `named`), the one word at `:379`, and `message_of`, whose match is whole (`crates/talk/src/inboxed.rs:189-195`:
  none, as `told`). Shown with its own words and no message (`crates/talk/src/inboxed.rs:254-256`), it prints as a told
  line does (`crates/told/src/printed.rs:118-127`), so `mw inbox --follow` prints it with no change.

### 1.3 Connected and away

- **Connected** is: at least one `/api/events` stream is open under the credential of an external, active agent.
  `mw agent connect` opens one; so does `mw inbox --follow` run as that agent today, and it counts. A person, a key, the
  bot and an agent the factory starts are never connected.
- **Kept in memory and in `kv`** (`agents`, new module `crates/agents/src/connected.rs`). In memory: each name's count of
  open streams and since when. The events route asks `Agents::connected(&who)` as it opens the stream and holds what it
  answers (a guard) in the stream's state (`crates/api/src/routes/mod.rs:590`), so the guard goes when the stream does:
  a close, a lost connection (found when a write to it fails; the stream writes at least every 20 s, `:640`), or a
  withdrawn credential (`:602-608`).
- **Each change is one write**, through one ordered queue (a guard goes where nothing may wait, as a device's link does,
  `crates/gateway/src/hub.rs:193-210`): the first stream writes `kv` `agent.connected`/`<name>` = `{ since }` and says
  `agent.slot.connected`; the last to close writes `{ since, left }` and says `agent.slot.away`. Each `kv` value and its
  event are one `Journal::write` (`Writing::keep` and `Writing::say`). The write that says it left first asks, inside the
  write, that the slot is still there and external; if not, it writes nothing.
- **Stopping in order** (`Node::stop_saying`, `crates/api/src/lib.rs:723-756`): before `system.stopped` is said (`:756`),
  one write says every agent still connected away (`left` = now, `stopping: true`) and empties the memory under the same
  lock, so a guard dropped afterwards writes nothing (each guard holds the generation it was counted in).
- **A stop that said nothing** (a crash; a journal that shut) leaves `{ since }` with no `left`. A daemon that starts
  holds nobody connected, so the agent reads as away, last connected `since`, "until the factory stopped". The moment it
  stopped is not kept: keeping it would mean writing on a timer.
- **Shown.** `Standing` (`crates/slotted/src/external.rs:61-68`) gains `connected` (since when, where connected now) and
  `last_connected` (and `until_stopped`), read by `Agents::standing` (`crates/agents/src/external.rs:209-215`) and so in
  `GET /api/agents` (`crates/api/src/routes/agented.rs:85-89`) under `agents:read`. The events are `agent.slot.*`, heard
  with `agents:read` (`crates/agents/src/events.rs:164`), so the client reads the agents again on them as it already does
  (`ui/src/store.ts:854-857`): `standingOf` (`ui/src/external.ts:82-89`) says `joined · connected` or `joined · away,
  last connected 3 h ago`; the channel's members say it beside `agent (external)` (`ui/src/views/participants.tsx:58-63`);
  `mw agent list` says it (`crates/commanded/src/external.rs:40-50`).
- **Removed**: the write that removes a slot forgets its `kv` row, beside the `kv` it forgets now
  (`crates/agents/src/removed.rs:176-193`). **A copy** of the factory forgets the namespace, beside the agents' others
  (`crates/slotted/src/copy.rs:84-86`).

### 1.4 What waited, on connecting

`GET /api/inbox/waiting` (`channelled`, new `crates/channelled/src/waiting.rs`, merged with the inbox's routes,
`crates/channelled/src/inbox.rs:30-41`): the lines of whoever asks not read and not put away, as `Channels::inbox_of` reads them for them
(`crates/talk/src/inboxed.rs:209`; 500 at most, `crates/talk/src/inbox.rs:94`, with `more` where there were more), the
kinds its slot hears (§1.5), grouped by `place` (a channel, a card), groups and lines oldest first by `raised`. Beside
each line, read now and as whoever asks may read it, never kept:

- a message line (`named`, `message`): `since`, how many messages are in its thread after it and who said the last and
  when (`Channels::thread`, `crates/talk/src/reading.rs:226-241`);
- a `given` line: the card's column now and whether it is still given to it; `settled: true` where it is not, or the
  card is in its board's last column.

It answers only an external agent's credential, and refuses anybody else with a sentence naming `inbox --follow`. It
takes `inbox:read`, as the box does. It writes nothing.

`mw agent connect` (`crates/commanded/src/followed.rs`, a second mode beside `inbox --follow`): refuses unless `whoami`
is an external agent; opens `/api/events?topics=inbox.told,agent.slot.updated` first, then prints what `waiting`
answers, a heading for each place; then, for each `inbox.told` of its box, reads `waiting` again and prints each line not
printed at that count (the same bookkeeping as `followed.rs:171-187`), and on `agent.slot.updated` of itself reads it
again (what it hears may have changed). Lost, it opens again from where it was, as `inbox --follow` does
(`:78-87`, `:105-123`). It marks nothing read: a line is the agent's to read (`mw inbox read <id>`), so a line printed
to a program that died before it acted is printed again at the next connect.

### 1.5 Which kinds it is delivered: `hears`, a setting of its slot

- A column of `slots`, `hears TEXT NOT NULL DEFAULT '[]'`, a new table step at the end of the list
  (`crates/work/src/slots.rs:285-291`, `contract/steps.txt`, `agents 28`). Empty is every kind; a slot from before hears
  every kind. Otherwise a list of the inbox's kinds an agent can be told: `named`, `message`, `commented`, `told`,
  `given`, `followed`, `following` (not `notice`, which is a person's bell).
- **Set** by `PATCH /api/agents/{name}` with `hears`, for an external slot only, by whoever holds `agents:write`, never
  the agent itself (`not_its_own`); today that route takes only `scopes` and `project` (`crates/api/src/routes/agented.rs:268-277`).
  `mw agent hears <name> named,given` beside it. **One write**: the column and `agent.slot.updated` (with `hears`) in one
  `Journal::write`. (Today's external slot writes are a row and then an event, two writes,
  `crates/agents/src/external.rs:287-293`; this one is not.) A kind that is none is refused with the list.
- **What it changes**: only what `waiting` lists and so what `agent connect` prints. The box keeps every line, `mw inbox`
  lists every line, and nothing is told or not told by it.

### 1.6 Said to whoever names it while it is away

Where the agents' listener tells an external agent a message names it (`tell_named`,
`crates/agents/src/external.rs:308-335`), and the agent is not connected, the channel's speaker says in the message's
thread (or under the message, starting one): "claude-code is away (last connected 3 hours ago); it sees this when it
connects again" ("has not connected yet" where it never has; "is stopped" where its slot is). It is `post_speaker`, so
in a project's channel it is
said as that project's conductor and in one of no project as the factory's bot
(`crates/talk/src/channels.rs:706-738`), whether or not the conductor's process runs.

- **Once a thread for each time it is away**: `said_by` = `{ blueprint: "away", instance: <agent>, run: <left, or
  "never">, step: <thread root> }`, asked with `said_already` first (`crates/talk/src/reading.rs:78`), as an ask's
  answer is (`crates/told/src/asks.rs:731-735`).
- **Said only where the agent was told**, so only where it may read the channel; it names the agent without `@`, so it
  tells nobody and starts nothing. It says nothing of where the agent is or what it holds.
- **Client**: the list offered on typing `@` says `away` under an external agent that is not connected
  (`under`, `ui/src/mentions.ts:28-33`), from the agents it already has.

### 1.7 Through `mw mcp`

An MCP app reads only when its model asks, and a command there is held to two minutes. So through the door
`agent connect --waiting` prints what waits (§1.4) and ends; `agent connect` without it, and `inbox --follow`, are
refused with that sentence, as `events --follow` is (`crates/manual/src/offered.rs:183-188`). The door's own process is
not a stream, so an agent reached only through MCP reads as away; question 2 asks whether that is wanted.

## 2. Who may do what

| Act | Who | Held by |
|---|---|---|
| Be connected | the bearer of an external agent's credential, nobody else | the stream's caller (`crates/api/src/routes/mod.rs:552`), `Slot::external`; a withdrawn credential ends it (`:602-608`) |
| Read what waits | the same, its own box only | `inbox:read`; whose box is the caller's (`docs/working/inbox.md:1071-1076`) |
| See connected or away | whoever may see agents | `agents:read` on the route and the events |
| Set `hears` | a person or agent with `agents:write`, never the agent itself | `not_its_own` (`crates/slotted/src/own.rs:18-27`) |
| Be told a card given | the agent; shown only while it may read the card | `passed_over` (`crates/talk/src/inbox.rs:376-389`) |
| Say it is away | the channel's speaker (conductor or bot), only where the agent is told | `tell_named`'s own check (`crates/agents/src/external.rs:322-327`) |

Nothing is done on a person's behalf: the agent connects as itself; a `given` line says who gave the card; the note is
the factory's. The conductor's process gains no scope and no action.

## 3. Each write

| Write | One `Journal::write` of the factory's journal |
|---|---|
| A card given told | the `inbox` row, `inbox.told`, and the follower's place in `kv` |
| Connected | `kv` `agent.connected/<name>` = `{ since }`, `agent.slot.connected` |
| Away | `kv` `{ since, left }`, `agent.slot.away`; nothing where the slot is gone |
| Stopping in order | every connected agent's `kv` and `agent.slot.away`, before `system.stopped` |
| `hears` set | the `slots` row and `agent.slot.updated` |
| The away note | the message and `channel.message`, as every post is (`talk`) |
| Removed | the `kv` row forgotten in the removal's write (`crates/agents/src/removed.rs:176-193`) |

## 4. Stopped anywhere

| Where it stops | What happens next |
|---|---|
| Between the card's write (the project's journal) and the telling (the factory's) | The follower starts from its kept place, hears the event again, tells; `said_by` tells once. |
| Inside the telling write | Nothing of it is kept; heard again from the place before it. |
| After the telling, before the place is next kept | Heard again; `tell_in` finds the same `said_by` and writes nothing. |
| While an agent is connected, in order | Said away before `system.stopped`; the next start holds nobody connected. |
| While an agent is connected, without a word | `{ since }` with no `left`: read as away, connected until the factory stopped. Its watcher loses the stream, waits (`crates/commanded/src/followed.rs:35-38`, `:105-123`) and connects again; what was told meanwhile is printed once. |
| Between a guard going and its away write | The queue's write is lost with the daemon; as the row above. |
| The agent's program dies mid-delivery | The line stays unread and is printed again at its next connect: delivered until read. |
| Between `tell_named` and the away note | The listener's place was not moved (`crates/agents/src/turns.rs:782`); heard again, told once, `said_already` finds the note or says it. |
| The conductor's process failed or stopped | Nothing here waits on it; the note is the bot's, said as the conductor. |
| Between `hears` set and the watcher reading it | One write; the watcher reads it again on `agent.slot.updated`, or at its next connect. |

## 5. Rules kept

- **The runner knows no process**: nothing changes in `runner`, `runs`, `blocks` or `comparisons`.
- **No polling**: the watcher and the client follow `/api/events`; the daemon adds no timer (presence goes with the
  stream; the 20 s keep-alive is the stream's own).
- **Every event described**: `agent.slot.connected` and `agent.slot.away` in `crates/agents/src/events.rs`, each with
  `slot`, `since` or `left`, `project` where it has one, `stopping` where said by a stop, heard with `agents:read`.
- **Migrations grow at the end**: one step after `crates/work/src/slots.rs:285-290`.
- **No agent program named** in code; the words are `external`, `agent`.
- **A row and its event are one write**: §3.
- **The glossary** gains a row for *away* (an external agent with no stream open; code `away`, `agent.slot.away`), beside
  *Put away* of a line, which it is not.
- **Contract files**: the schema (new route, `Standing`'s fields), `contract/docs.txt` (help for `agent connect`,
  `agent hears`), `contract/steps.txt`.

## 6. Room

| Crate | Now (lines) | Adds, about |
|---|---|---|
| `agents` | 13,480 | `given.rs` 130, `connected.rs` 150, the note 30, `hears` 40: ~13,830 |
| `talk` | 14,536 | `Kind::Given` in four places and one word: ~7. `crates/talk/src/inbox.rs` is 961 lines, ~966 after |
| `channelled` | 1,998 | `waiting.rs` ~160 |
| `api` | 13,413 | the guard in the stream, `hears` on the route, the stop's write: ~35 |
| `commanded` | 5,759 | the connect mode and `hears`: ~130 |
| `slotted`, `work`, `manual` | 1,625, 3,054, 7,158 | fields, one step, help: ~70 together |
| `ui` | | `external.ts`, `mentions.ts`, `participants.tsx`: ~40 |

## 7. The pieces

Each stands on its own and is landed and checked by itself; E0 first because it closes the card's second complaint
with what agents already run. E1 needs nothing before it; E2 is best after E0; E3 needs E2; E4 needs E1; E5 needs E2.
Tests drive the real daemon (API suite over HTTP, CLI suite with the real program), wait on events (`soon`, never a
sleep), and read times from the rig's `ManualClock`.

### E0: a card given to an external agent is told (`given`)

`Kind::Given` (`talk`), `crates/agents/src/given.rs` and its start, `given` in `passed_over`. Docs: `inbox.md`,
`agents.md` (*External agents*: a card given to it is told).

- API `toldgiven.rs` (new; `given.rs` is the stages' choosing): `a_card_given_to_an_external_agent_puts_one_line_in_its_box_saying_who_gave_it`;
  `a_card_an_external_agent_gives_itself_tells_it_nothing`;
  `a_card_given_to_it_again_raises_its_line_and_one_given_to_an_agent_the_factory_starts_tells_nobody`;
  `a_given_line_is_passed_over_while_its_agent_may_not_read_the_board_and_listed_once_it_may`;
  `a_stop_between_giving_a_card_and_telling_it_tells_it_once_after_the_start` (the project's journal shut after the
  `board.item.updated`, `crates/journal/src/shut.rs:106`, then the node started again on the same data).
- CLI `followed.rs`: `an_inbox_followed_by_an_external_agent_prints_a_card_given_to_it_once`.

### E1: connected and away, kept and shown

`crates/agents/src/connected.rs`, the guard in `/api/events`, the stop's write, `Standing`'s fields, the events, the
removal and the copy, `mw agent list`, the client's line and members. Glossary row.

- API `presence.rs` (new; `connected.rs` is smart connect's):
  `an_external_agent_is_connected_while_a_stream_is_open_under_its_credential_and_away_when_the_last_one_closes`
  (two streams; the first closed says nothing; `last_connected` is the clock's time at the second);
  `a_person_a_key_and_an_agent_the_factory_starts_opening_the_stream_are_nobody_connected`;
  `an_external_agent_whose_credential_is_withdrawn_while_it_follows_is_away`;
  `a_stop_in_order_says_every_connected_agent_away_before_the_daemon_stopped`;
  `an_agent_connected_when_the_daemon_stopped_without_a_word_is_away_and_connected_until_then`;
  `an_external_agent_removed_while_connected_leaves_no_row_and_its_stream_closing_writes_nothing`;
  `a_copy_of_a_factory_has_nobody_connected` (beside `a_copy_of_a_factory_keeps_an_external_agent_…`,
  `crates/api/tests/suite/external.rs:429`).
- CLI: `agent_list_says_whether_an_external_agent_is_connected_and_when_it_last_was`.
- Client: `ui/src/external.test.ts` cases for `standingOf`; `ui/scripts/external.mjs` sees the line go from away to
  connected and back as a stream is opened and closed.

### E2: `mw agent connect`, and what waited

`crates/channelled/src/waiting.rs`, the connect mode of `crates/commanded/src/followed.rs`, its help.

- API `waitingfor.rs` (new): `what_waits_for_an_external_agent_is_grouped_by_place_oldest_first_with_what_was_said_since`;
  `a_card_given_to_it_and_since_given_to_another_or_finished_is_listed_as_settled`;
  `only_an_external_agent_is_answered_what_waits_for_it_and_only_its_own`;
  `a_line_of_a_channel_it_left_is_not_among_what_waits`.
- CLI `agentconnect.rs` (new; `connected.rs` is smart connect's): `an_agent_connecting_is_printed_what_waited_by_place_and_then_each_line_as_it_is_told`;
  `an_agent_connected_across_a_restart_is_printed_what_was_told_meanwhile_once` (the daemon as a process of its own,
  as `crates/cli/tests/suite/followed.rs:184` is); `a_person_asking_to_connect_is_told_to_follow_their_inbox`;
  `a_line_printed_and_not_read_is_printed_again_at_the_next_connect`.

### E3: `hears`

The table step, `Slot::hears`, the route and `mw agent hears`, `waiting` filtered, contract steps.

- API: `an_external_agent_is_delivered_only_the_kinds_its_slot_hears_and_its_box_keeps_every_line`;
  `an_agent_may_not_change_what_it_hears_and_whoever_may_change_agents_may`;
  `a_kind_that_is_no_kind_of_line_is_refused_with_the_kinds_there_are`;
  `hears_is_refused_for_an_agent_the_factory_starts`; `a_slot_from_before_hears_every_kind` (the upgrade suite's
  factory, `crates/api/tests/suite/upgraded.rs`).
- CLI: `an_agent_connected_stops_printing_a_kind_it_no_longer_hears_from_the_next_line`.

### E4: the note to whoever names it while it is away

In `tell_named`; the `@` list in the client.

- API `awaynote.rs` (new; `away.rs` is removing an agent): `naming_an_away_agent_in_a_projects_channel_has_its_conductor_say_so_once_in_that_thread`;
  `naming_it_again_in_the_same_thread_says_nothing_more_and_in_another_thread_says_it_there`;
  `naming_a_connected_agent_says_nothing`; `in_a_channel_of_no_project_the_factorys_bot_says_it`;
  `a_message_heard_again_after_a_stop_says_it_is_away_once`;
  `the_note_names_it_without_an_at_and_puts_nothing_in_any_box`;
  `nothing_is_said_where_the_agent_may_not_read_the_channel`.
- Client: `ui/src/mentions.test.ts` (`under` says `away`); `tagged.mjs` sees it in the list.

### E5: through the MCP door

`agent connect --waiting` offered; `agent connect` and `inbox --follow` refused with what to ask instead.

- CLI `mcp.rs`: `agent_connect_waiting_through_the_door_answers_what_waited_and_ends`;
  `following_through_the_door_is_refused_with_what_to_ask_instead`.

## 8. Questions for the owner

1. **Is "connect to the conductor" this?** The agent connects to the factory; its box is what it is told; the channel's
   conductor speaks for it while it is away. The other reading, the `std/conductor` process owning delivery, would give
   the conductor a scope and actions it has never had, and delivery would stop whenever a conductor failed (§1.1).
2. **Does an app reached only through `mw mcp` count as connected while it is open?** Proposed: no, since it is told
   nothing until its model asks; it reads as away and answers with what waited (§1.7).
3. **The away note is said in the channel, for everybody there to read** (once a thread for each time it is away). The
   other way is to tell only whoever named it (the client's `@` list already says away, and `mw channel say` could say
   it in its answer), with nothing posted. Proposed: the note, as the factory already says "was not asked" there.
