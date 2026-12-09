# External agents: told as it happens, connected or away (approved, round 2; card mythwright-1069)

A design for the @conductors council, approved in round 2 (8 of 10, at `c9e43e6df`) for E0 to E5. *Round 1, answered*
and *Round 2, answered* (below) take each seat's point. E6 is split off into a design of its own. Every `file:line` is at
`4a19f0153` (branch `review/external-agents-r1`). Card 1134 moved slots and turns into `slotted`, half of the command
line into `commanded` and the page routes into `paging`; the old paths are re-exported, and this document cites where
the code is now.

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
  channel's conductor: "claude-code is an external agent and is away (last connected 3 hours ago): nothing answers for
  it until it connects again, and it sees this then."
- **Which kinds of line it is delivered is a setting of its slot** (`hears`), set by a person who may change agents,
  kept by the factory, not by the agent's own command. Its inbox keeps every line whatever it hears.
- **An app with no terminal** (through `mw mcp`) asks for what waited and is answered once; it is not told as it
  happens (§1.7).
- **Its slot under its project's conductor**, set up by the same text as an agent added by hand (`std/agent`), is the
  owner's wish and has a design of its own after this one (E6; §1.1 lists what it will remove).
- **It is listed as any agent of the fleet, and marked `external`** wherever that changes what the reader may expect
  of it: its row, its presence, its card and its setup (§1.8).

## The owner's answers (2026-12-08)

1. **What connecting to the conductor is.** The owner: "I imagine the conductor more like a controller that you use to
   do things in the factory, so when you connect with the conductor you setup a slot with that conductor in the factory
   which should be the same auth procedures then that other agents in the application use. if that is done through a
   then thats good with me." And then: "i think the invitation process is still fine i just want to minimize
   differences between the two setups." So:
   - The invitation and `agent join` stay how an external agent comes by its credential.
   - Everything after joining is as for an agent the factory starts wherever it can be.
   - Its slot is to be set up under its project's conductor, by the same text that sets up an agent added by hand, and
     be that conductor's to look after: E6, a design of its own (*Round 1, answered*).
   - Its credential and scopes follow the same procedures.
   - §1.1 lists every difference that remains, each with where it is and whether it stays (and why) or which piece
     removes it.
2. **`mw mcp`**: an app reached only through it reads as away, as proposed (§1.7).
3. **The away note** is posted in the channel, once a thread for each time it is away, as proposed (§1.6).
4. **The mark.** The owner: "still should make note of it being an external agent where appropriate." §1.8 says where
   the mark is, in the words the client and `mw` already use, and where it is not.

## Round 1, answered

Round 1 (`47ff37f4a`) was 5 of 10. Every seat that rejected it would build E0 to E5. Their blockers were E6, where E6
meets E3, and one point of fable-2's in E0.

**E6 is split off into a design of its own.** Four seats found that "taken up once" has no note to go by. `take_up`
reads `owes` (`crates/setup/src/byhand.rs:211-212`, `crates/agents/src/ensured.rs:80-88`), which one step set once
(`crates/work/src/slots.rs:225-226`), and it clears the note of external slots it passes over (`byhand.rs:219`, `:231`).
opus-3 found that an agent of no project breaks: `agent.ensure` passes `""` (`crates/agents/src/actions.rs:582-584`),
which `ensured.rs:235` reads as none and `said_of_external` looks up as a project (`crates/agents/src/external.rs:271-276`).
opus-2, opus-3 and fable-1 found that `hears` would have two owners, and that the update through the text is three
writes (`external.rs:287-293`). fable-2 asked about a project's fork of `std/agent` (`byhand.rs:4-5`). Each has an
answer, but together they remake how a joined agent's slot and credential are carried across an upgrade. That is worth
a round of its own, and nothing in E0 to E5 needs it.

E6's design is to say:
- which way existing external slots are found: a step `UPDATE slots SET owes = 'text' WHERE adapter = 'external'`, or a
  scan at each start;
- `""` read as no project;
- its update as one write;
- whether `hears` is carried by the text;
- `usual: off`, with `holds` as the invitation's scopes;
- what a fork that says a program's settings does;
- `std/agent` 4 raced against 3, with running 3s untouched;
- tests of removal and of a failed conductor.

§1.1's comparison stays as the list of what E6 removes.

| Seat: point | What changed, or why it stands |
|---|---|
| opus-1, opus-2 1, opus-3 2, fable-1 1, fable-2 3: E6's take-up has no note | E6 split off (above); its design picks the step or the scan |
| opus-3 1: `""` project in `said_of_external` | E6 (above) |
| opus-3 3, opus-2 2, fable-1 3: `hears` both one write and the text's | E3 alone: `hears` is the slot row's, set by the route in one write (§1.5); no text carries it in this round |
| fable-2 1: a rule's giving is told already, and E0 would tell it twice | **E0 takes that telling out.** `agent.assign` tells an external agent a `told` line (`crates/agents/src/assign.rs:234-259`, called at `:171`; its spec says so at `:66-68`), and its write says `board.item.updated` with `assignee` (`:159-170`, `crates/studio/src/board/changing.rs:174-180`). E0 removes `tell` and its call and the spec's clause, and adds to `docs/working/fleet.md:232-246`, which says nothing of a telling today, that an external agent is told by its `given` line. Its words for a step's giving are the card's own history words, `worded.assignee` (`assign.rs:159-161`, `crates/deciding/src/rules.rs:350-352`), which the event carries (`changing.rs:243`). Test added (E0) |
| fable-2 2, fable-1 2: `agent.slot.updated` is not heard by an agent that holds `inbox` alone | The subscription is dropped (`crates/agents/src/events.rs:164`; `crates/slotted/src/external.rs:16-18`). `waiting` is filtered by the daemon, so a change of `hears` holds from the next line told, or the next connect (§1.4, §4, E3) |
| fable-2 4: no away note in a conversation it is in | Stands, and is said: `tell_named` passes over a conversation it is a member of (`crates/agents/src/external.rs:319-326`), so no note is posted there. The conversation's head lists its members, and with E1 says it is away (`ui/src/views/participants.tsx:58-63`). Test added (E4) |
| fable-2 (question): a fork of `std/agent` | E6 |
| opus-1: §1.7 said question 2 was open | Fixed |
| opus-2, fable-1, sonnet-4: `waiting` read whole on every line | E2: on each `inbox.told`, the watcher asks for that one line (`?line=<id>`); the whole is read only at connect, after `behind` and after a reconnect |
| opus-2: any stream counts as connected | Said in §1.3 |
| fable-1, sonnet-5: the away note's key after a crash, and before it ever connected | The key uses `since` where there is no `left`, and `never` only where it never connected (§1.6). Both have tests (E4) |
| fable-1: a false away note around a restart | No note for a message said before this daemon's listener began (its `ts` before that moment); a message said in the second before the watcher is back is answered away, which is so at that moment (§1.6, §4) |
| sonnet-2: E1's words must not promise more than the silent window | E1's help and `agent list` say connected means a stream is open, and that a machine gone silent reads connected until the system gives the connection up |
| sonnet-1: the killed-program test waits on the event | It does: a bounded wait on `agent.slot.away`, no sleep (E1) |
| sonnet-2, sonnet-3, sonnet-4, sonnet-5: E6's conductor failure, removal, reapply, v3 left running | E6 |

## Round 2, answered

Round 2 (`c9e43e6df`) was 8 of 10. opus-1 and opus-3 held it back on one gap, and the approvals added three points
for the build; each is now in its piece.

| Seat: point | What changed |
|---|---|
| opus-1, opus-3: the conductor answering the factory's own post | The away note is said only where the message's author is a person or another agent: never the channel's speaker, the factory's bot or a blueprint's step. The listener already has that test beside the call (`from_person`, `crates/agents/src/heard.rs:245`), and the note joins agents to it. Otherwise an ask decided while its agent is away (`crates/told/src/asks.rs:726-734`), handed to `tell_named` whoever wrote it (`heard.rs:265-268`), would be followed by the same speaker's note (§1.6, §2, E4 and its test) |
| opus-3, fable-2: the stop's away write and `serving.abort()` | The write goes right after serving stops (`crates/api/src/lib.rs:736-739`) and before anything else of the stop. It first drains the queue, so a guard dropped as serving stopped has its away written; it then writes the rest under the lock and moves the generation on, so a guard dropped later writes nothing. Each agent is said away once (§1.3, E1's test counts them) |
| opus-1, fable-2: after E0, an agent with `inbox` alone sees no rule's giving | So it is, and rightly: today's line carries the card's title, which should not reach a box that cannot read the board. A `given` line is listed once the agent may read the board, and is printed by a connected watcher at its next connect. It says no `inbox.told` as the agent's scopes change (§1.2, `fleet.md`'s change in E0) |
| opus-1: the follower reads `slots` for each event | Whether an assignee is an external slot is answered from memory, the agents' keeper's own set (`crates/slotted/src/kept.rs:36`, filled at `crates/agents/src/lib.rs:243-254`, kept as slots are written and removed, `crates/agents/src/ensured.rs:476`, `crates/agents/src/removed.rs:217`). Only an assignee that set names is read, to see that it is active (§1.2) |
| fable-2: a rule giving an agent a card it already holds | Nothing is told. No assignee changes, so no `board.item.updated` names `assignee`, and it was told when the card was given. E0's rule test covers it |

## What stays different, and why

Nothing can start its program, so while it is away nothing answers what is said to it. It has no turns: a card given to
it is still left in hand for it by the card's round (`crates/deciding/src/turn.rs:317-327`), not worked by another
agent; it has no wall, home, token file or cost of its own; and the factory never chooses it for work it was not given
(`not_given`, `crates/slotted/src/external.rs:21-28`). Being connected changes none of that: it changes only that it is
told at once and that people can see it is there. The owner's words, 2026-12-07: "ideally there isn't too much of a
difference, I could see why there may be some". That difference is inherent. Every other one that remains after joining
is listed in §1.1, with why it stays.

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
  it is in** raises its `message` line (`docs/working/inbox.md:1413`). **An ask it made, decided**, is told back one of
  three ways (`crates/told/src/asks.rs:694-760`), and each ends in its box:
  - in the channel it asked from, where it may still write there: the speaker posts `@<name> <sentence>` (`:719-735`).
    The asker's `name` is kept as it asked (`:371`), and an external agent's credential is issued with its slot's name
    as its name (`crates/agents/src/external.rs:179`; read back at `crates/people/src/identity.rs:851-873`). The post
    says `channel.message` with `mentions` (`crates/talk/src/said.rs:205-206`, `crates/talk/src/channels.rs:309-323`).
    The agents' listener hears it (`crates/agents/src/turns.rs:776`), and `dispatch` hands it to `tell_named` whoever
    the author is (`crates/agents/src/heard.rs:213-268`), which puts a `named` line in the box where the agent may read
    the channel (`crates/agents/src/external.rs:318-333`);
  - on the card, where it asked while answering on one: the factory comments `@<name> <sentence>` as the system
    (`crates/told/src/asks.rs:765-773`, `crates/studio/src/records.rs:491-499`). The history keeper tells whoever a
    comment names before it keeps its place (`crates/studio/src/history.rs:654-666`), and `tell_commented` takes an
    external agent by its name (`crates/talk/src/commented.rs:203-209`; `outside` is installed by the agents' keeper,
    `crates/agents/src/lib.rs:254`) and tells it a `commented` line where it may read the card (`:215-222`);
  - otherwise a `told` line straight into its box (`crates/told/src/asks.rs:743-757`).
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

### 1.1 Connecting to the conductor: a slot under it, set up as any agent's

The owner's answer (above): the conductor is the controller one does things in the factory through, connecting sets
up a slot with it, and the procedures are those of every other agent, with the invitation kept. So:

- **Its slot under its project's conductor (E6, later).** An agent added by hand is an instance of `std/agent`, keyed by
  its name, applied for its project as whoever asked (`crates/setup/src/byhand.rs:1-14`), and nothing above it holds it
  (`crates/agents/src/removed.rs:284-305`). The runner names the live `std/conductor` of its project (or the factory's,
  for an agent of no project) as what looks after an instance at the top (`crates/conducting/src/answer.rs:31-37`), and
  the conductor lists it (`crates/conducting/src/routes.rs:27-37`) and decides what comes of its failure
  (`crates/conducting/src/told.rs:1-13`). Today an external slot is written by `Agents::invite` and held by nothing
  (`crates/agents/src/external.rs:85-140`); the text is not applied for one (`crates/setup/src/byhand.rs:16-17`,
  `:58-60`), and `agent.ensure` refuses one (`crates/agents/src/actions.rs:617-628`). E6, a design of its own after
  this one, has inviting apply that same text for it.
- **Joining stays the invitation**: a person sets the slot up by inviting, and the agent comes by its credential by
  handing the invitation over (`crates/agents/src/external.rs:154-186`). The slot cannot be set up when the agent first
  connects: it has no credential before it joins, and an agent never sets up or changes its own slot
  (`crates/slotted/src/own.rs:18-27`). Each connection after that takes up the same slot; one stopped is let in again
  by a new invitation.
- **Connected is the factory's to keep**: while an event stream is open under its credential (§1.3). The `std/conductor`
  process does no delivering and gains no scope. It holds `blueprints:run`, `blueprints:read`, `projects:read`
  (`crates/kernel/src/principal.rs:361`), decides only about processes (`crates/behaviours/src/conducts.rs:7-13`), and
  can fail or be stopped (`:54`). Delivery that waited on it would stop with it.
- **What it is told is its inbox.** Nothing new stores what is delivered. Every kind of line it can be told is already
  written through the one door, and the one kind that is missing (a card given) is added there (§1.2).
- **The conductor speaks for it**: the note to whoever names it while it is away is said by the channel's conductor, as
  the bot already speaks there (§1.6).

**After joining, the two setups compared.** A started agent here means one added by hand (`std/agent`, the nearest to
an invited one).

| What | An agent the factory starts | An external agent | Stays, or removed by |
|---|---|---|---|
| What holds its slot | its own `std/agent` instance under its project's conductor (`crates/setup/src/byhand.rs:1-14`) | nothing (`crates/agents/src/external.rs:85-140`; `crates/agents/src/actions.rs:617-628`) | **removed by E6** (its own design) |
| What bringing it in takes | `agents:write` and `blueprints:run`, to apply the text (`crates/setup/src/byhand.rs:464-473`) | `agents:write` (`crates/agents/src/external.rs:70`) | **removed by E6** (its own design): inviting applies the text |
| Shown with its process | `instance` and `template` in `GET /api/agents` (`crates/api/src/routes/agented.rs:76-84`) | neither | **removed by E6** (its own design) |
| How its credential is made | `Identity::issue(Agent, name, name, scopes)` (`crates/agents/src/credential.rs:26-31`) | the same call at join (`crates/agents/src/external.rs:179`) | the same |
| How it is let in on each request | its slot's name, its scopes, its groups' and what it opens, read as it asks (`crates/people/src/identity.rs:851-873`) | the same | the same |
| What it may be given | no more than whoever gives it holds (`may_give`, `crates/agents/src/ensured.rs:229-234`) | the same `may_give` (`crates/agents/src/external.rs:82-85`) | the same |
| Templates and groups at the door | `crates/api/src/routes/agented.rs:240-242` | `crates/api/src/routes/external.rs:38-59` | the same |
| Changing its own slot | refused (`crates/slotted/src/own.rs:18-27`) | the same (`crates/agents/src/external.rs:75`) | the same |
| Stopped or removed | credential withdrawn and invitation taken back (`crates/agents/src/picking.rs:287-305`, `crates/agents/src/removed.rs:156-161`) | the same code | the same |
| What it holds with nothing said | nothing (`usual: off`, `crates/setup/src/byhand.rs:89-91`) | its own `inbox` (`crates/slotted/src/external.rs:16-18`) | **stays**: a started agent is asked by turns, which need no scope; an external one hears nothing but through its box (decided in `docs/design/agents.md:1216`) |
| How its credential reaches it | a file of its slot's folder, made again whenever it is not current (`crates/agents/src/credential.rs:1-47`) | the invitation, handed over once (`crates/agents/src/external.rs:154-186`) | **stays** (the owner: the invitation is fine): nothing here can write a file where its program runs |
| What it holds, changed | the credential made again at its next work (`crates/agents/src/credential.rs:37-42`) | the credential it has given the new list (`Identity::rescope`, `crates/agents/src/external.rs:288`) | **stays**: there is no file to put a new token in; held from its next request, as the other is from its next turn |
| In a copy of the factory | given a new credential as it next works (`crates/slotted/src/copy.rs:12-16`) | none until invited there (`:16-22`) | **stays**: its token is wherever its program runs |
| Role and rank | a role's word, by which work is given out (`crates/slotted/src/slot.rs:94-102`) | none (`crates/agents/src/external.rs:100-101`) | **stays**: a role's count says whether a stage is staffed (`crates/deciding/src/path.rs:309`), and nothing is given to an external agent (`crates/slotted/src/external.rs:21-28`), so one counted there would staff a stage with nobody |
| How it is asked for work | a turn (`crates/agents/src/heard.rs:446-485`) | a line in its box (`crates/agents/src/external.rs:308-335`); a card given, none | **stays**, since nothing starts its program; the card given is **removed by E0** |
| Kept (private) channels | its key opens one only while a turn asked there is in hand (`docs/working/agents.md:757-760`) | it reads as a member, as a person does (`docs/working/agents.md:755`) | **stays**: that rule is keyed to a turn, and it has none |
| What it is doing, shown | its turns (`ui/src/doing.ts`) | the cards given to it in hand (`ui/src/external.ts:102-118`) | **stays** (no turns); with E1 it is also said to be connected or away |
| Program, wall, model, mode, home | its package's and its slot's | none, each refused by name (`crates/agents/src/external.rs:243-268`) | **stays**: there is no program here |

This is the decision entry `docs/decisions/0023-an-external-agent-is-told-through-its-box-and-connected-while-it-follows-it.md`,
status accepted.

### 1.2 A card given to it is told (`given`)

A new kind of line, `given`: one a card, about the card, opening the card, from whoever gave it (the event's `by`).
Its words carry no card words. They are "Ada gave you shop-12"; where a blueprint's step gave it, they are the card's
history words, which the event carries as `worded.assignee`: "shop-12: assigned it to claude-code · by the rule for
Ready" (`crates/deciding/src/rules.rs:350-352`). It is told when a card's assignee becomes `agent:<name>` of an
external, active slot, by anybody but that agent itself.

- **From memory.** The follower hears every `board.item.updated`. Whether its assignee is an external slot is asked of
  the agents' keeper's set in memory (`crates/slotted/src/kept.rs:36`, filled at `crates/agents/src/lib.rs:243-254` and
  kept as slots are written and removed, `crates/agents/src/ensured.rs:476`, `crates/agents/src/removed.rs:217`). Only
  an assignee that set names is read, to see it is active; any other event reads nothing.
- **What an agent with `inbox` alone sees.** The `given` line is passed over until it may read the board, where today's
  rule line was not, so an agent invited with defaults sees no rule's giving until it is given `board:read`. This is
  meant: today's line carries the card's title to a box that cannot read the board. Gaining the scope says no
  `inbox.told`, so a connected watcher prints the line at its next connect.
- **The one telling of it.** A board's rule gives a card through `agent.assign`, which today also puts a `told` line in
  an external agent's box (`crates/agents/src/assign.rs:234-259`, called at `:171`). That line carries the card's
  title, and it is not passed over. Its write says `board.item.updated` with `assignee` like any other
  (`:159-170`). E0 takes that `tell` out with its call and the clause of the action's spec that says it (`:66-68`), and
  says in `docs/working/fleet.md:232-246` that the `given` line tells it. The `given` line is then the one telling, by
  every door.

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
  `mw agent connect` opens one; so does `mw inbox --follow` run as that agent today, and it counts. So does any other
  stream under its credential (`mw events --follow`), even one that reads nothing of its box: connected says a stream
  is open, no more. A person, a key, the bot and an agent the factory starts are never connected.
- **Kept in memory and in `kv`** (`agents`, new module `crates/agents/src/connected.rs`). In memory: each name's count of
  open streams and since when. The events route asks `Agents::connected(&who)` as it opens the stream and holds what it
  answers (a guard) in the stream's state (`crates/api/src/routes/mod.rs:590`), so the guard goes when the stream does.
- **When the stream goes**, as read in the vendored sources (`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f`):
  - **The agent's side closes it** (its program ends, is stopped or is killed; the system closes its socket): at once.
    The daemon serves with `axum::serve` (`crates/api/src/lib.rs:531`), which serves each connection with hyper-util's
    builder as it comes (`axum-0.8.9/src/serve/mod.rs:391`, `hyper-util-0.1.21/src/server/conn/auto/mod.rs:92-95`),
    whose HTTP/1 half-close is off (`hyper-1.12.0/src/server/conn/http1.rs:243-247`). Each turn of a connection's loop
    reads (`hyper-1.12.0/src/proto/h1/dispatch.rs:166-172`), and while a response is being written that read is
    `poll_read_keep_alive` (`:296`), which mid-message looks for the end of the connection
    (`hyper-1.12.0/src/proto/h1/conn.rs:437-445`, `:493-509`): an end ends the connection with an error, and the
    response's body, the stream with its guard, is dropped.
  - **A credential withdrawn**: the stream ends itself (`crates/api/src/routes/mod.rs:602-608`).
  - **The agent's machine goes silent without closing** (asleep, off the network): nothing arrives to read, and the
    keep-alive every 20 s (`:640`) is taken into the system's send buffer, so the stream stays until the system gives the
    connection up. That limit is the system's (here `/proc/sys/net/ipv4/tcp_retries2` is 15, about a quarter of an hour
    on Linux), not this program's: tokio's `TcpStream` sets no user timeout and the workspace has no socket library to
    set one. **What rests on it is only how long such an agent is shown connected**, and so how long no away note is
    said (§1.6). Nothing is delivered by presence: every line is in its box either way, and the agent's watcher, back,
    takes the stream for lost after 60 s of silence (`crates/commanded/src/followed.rs:33`) and opens a new one, which
    counts at once. The pieces' tests close the stream from the agent's side and withdraw its credential; none waits on
    the system's limit.
- **Each change is one write**, through one ordered queue (a guard goes where nothing may wait, as a device's link does,
  `crates/gateway/src/hub.rs:193-210`): the first stream writes `kv` `agent.connected`/`<name>` = `{ since }` and says
  `agent.slot.connected`; the last to close writes `{ since, left }` and says `agent.slot.away`. Each `kv` value and its
  event are one `Journal::write` (`Writing::keep` and `Writing::say`). The write that says it left first asks, inside the
  write, that the slot is still there and external; if not, it writes nothing.
- **Stopping in order** (`Node::stop_saying`, `crates/api/src/lib.rs:723-756`): right after serving stops
  (`:736-739`), before the agents settle (`:743`) and so before `system.stopped` (`:756`):
  1. The presence queue is drained: a mark is sent through it and waited for, so a guard dropped as serving stopped has
     its away written.
  2. Under the presence lock, one write says every agent still counted away (`left` = now, `stopping: true`). The
     generation moves on, so a guard dropped afterwards (a connection's task can outlive the serving task) writes
     nothing; each guard holds the generation it was counted in.

  Each agent is said away once.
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

`GET /api/agent/waiting`: the route beside `/agent/invite`, `/agent/join` and `/agent/leave`
(`crates/api/src/routes/external.rs:19-24`), thin, asking `channelled::waiting` (new `crates/channelled/src/waiting.rs`,
which already has the studio and the agents, `crates/channelled/src/lib.rs:45-51`). Under `/agent/` every route is
static, so the path can meet no `{id}`; under `/inbox/` it would sit beside `/inbox/{id}` (`crates/channelled/src/inbox.rs:31-36`),
where matchit 0.8.4 would choose the static segment first (`matchit-0.8.4/README.md:68-70`), but nothing rests on that
here. Asked with `?line=<id>`, it answers that one line alone, as below, where it is unread and of a kind heard, and
nothing otherwise. Asked without, it answers the lines of whoever asks not read and not put away, as `Channels::inbox_of` reads them for them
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
is an external agent; opens `/api/events?topics=inbox.told` first, then prints what `waiting` answers, a heading for
each place. Then, for each `inbox.told` of its box, it asks `waiting?line=` for that line and prints it where it was not
printed at that count (the same bookkeeping as `followed.rs:171-187`). It reads `waiting` whole again only on
`behind` and once it is back after the daemon was lost. It follows nothing of its slot: `agent.*` events take
`agents:read` (`crates/agents/src/events.rs:164`), which an agent invited with defaults does not hold
(`crates/slotted/src/external.rs:16-18`). A change of what it hears holds from the next line told, which the daemon
filters, or from the next connect. Lost, it opens again from where it was, as `inbox --follow` does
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
- **What it changes**: only what `waiting` lists and so what `agent connect` prints, from the next line told. The box
  keeps every line, `mw inbox` lists every line, and nothing is told or not told by it.
- **It is the row's.** No text carries it in this round. Whether `std/agent` carries it once it holds external slots is
  E6's to say.

### 1.6 Said to whoever names it while it is away

Where the agents' listener tells an external agent a message names it (`tell_named`,
`crates/agents/src/external.rs:308-335`), and the agent is not connected, the channel's speaker says in the message's
thread (or under the message, starting one): "claude-code is an external agent and is away (last connected 3 hours
ago): nothing answers for it until it connects again, and it sees this then" ("has not connected yet" where it never
has; "is stopped" where its slot is).

- **Said by `post_speaker`** with the listener's own reader, as its "was not asked" note is
  (`crates/agents/src/heard.rs:220-222`, `:453-458`). Its body (`crates/talk/src/channels.rs:713-729`) refuses an
  archived channel, takes who speaks from the channel's project (`speaking_in`, `:733-738`: that project's conductor, or
  the factory's bot in a channel of no project), brings the speaker in, and posts through `insert`
  (`crates/talk/src/said.rs:43-92`). The daemon's reader may write (`crates/talk/src/kept.rs:731-734`). `insert` takes
  any message of a thread to its root (`crates/talk/src/said.rs:57-60`), and the message and `channel.message` are one
  write (`:116-213`). Nothing of the conductor's process is asked.
- **Once a thread for each time it is away**, asked with `said_already` first, as an ask's answer is
  (`crates/told/src/asks.rs:727-735`). `said_already` (`crates/talk/src/reading.rs:77-106`) finds a message by its
  `said_by`'s `run`, then compares `step` and `doing` or `at`, never `blueprint` or `instance`. So `run` carries
  everything that tells one away note from another: `said_by` = `{ blueprint: "away", instance: <agent>, run:
  "away:<agent>:<when>", step: <thread root> }`. `<when>` is `left`; where a stop left none, `since` (§1.3); `never` only
  for an agent that never connected. A new time away has a new `<when>`, and so a new `run`. Before it ever connects,
  one note a thread.
- **Not for a message said before this daemon's listener began** (the event's `ts` before the moment `Agents::start`
  began, `crates/agents/src/turns.rs:722`). Whether it was connected when such a message was said is not known here. A
  message said in the second or two after a start, before its watcher is back (`crates/commanded/src/followed.rs:37-38`),
  is answered away, which is so at that moment.
- **Not in a conversation it is in.** `tell_named` passes over a conversation the agent is a member of
  (`crates/agents/src/external.rs:319-326`), whose line is raised by every message and not by naming. Its members are
  listed at its head, and with E1 an away agent is said to be away there (`ui/src/views/participants.tsx:58-63`).
- **Said only where the agent was told**, so only where it may read the channel; it names the agent without `@`, so it
  tells nobody and starts nothing. It says nothing of where the agent is or what it holds.
- **Said only to a person or another agent.** Where the message's author is the channel's speaker (the conductor or
  the factory's bot) or a blueprint's step, no note is said, since nobody waits on an answer there. Such a post is the
  factory telling the agent something, as when an ask is decided (`crates/told/src/asks.rs:726-734`). The author is
  read where the listener already reads it (`from_person`, `crates/agents/src/heard.rs:245`), widened to agents for the
  note.
- **Client**: the list offered on typing `@` says `away` under an external agent that is not connected
  (`under`, `ui/src/mentions.ts:28-33`), from the agents it already has.

### 1.7 Through `mw mcp`

An MCP app reads only when its model asks, and a command there is held to two minutes. So through the door
`agent connect --waiting` prints what waits (§1.4) and ends; `agent connect` without it, and `inbox --follow`, are
refused with that sentence, as `events --follow` is (`crates/manual/src/offered.rs:183-188`). The door's own process is
not a stream, so an agent reached only through MCP reads as away, as the owner answered.

How the door's check (`refused`, `crates/manual/src/offered.rs:123-189`, the one the door is handed,
`crates/cli/src/main.rs:321`) takes `["agent", "connect", "--waiting"]`:

1. The words are parsed (`:125`); `--waiting` is not among the flags that take a value, so it is a flag alone
   (`crates/manual/src/args.rs:263-273`).
2. `agent` is not among the commands refused with a reason (`:94-113`, `:136`), and it is offered (`:67`, `:139`).
3. `waiting` is neither a flag that says who or where (`:116`, `:145`) nor one that names a file of the machine
   (`:119`, `:150`).
4. Of `agent`, only `invite`, `join` and `leave` are refused (`:158-161`).
5. The one follow refused is `events --follow` (`:183`), so it is run (`:189`).

The same steps let `agent connect` without `--waiting` through, and `inbox --follow` too, and both would then be cut off
at two minutes. E5 adds both to the check at `:183`, with the sentence that names `agent connect --waiting`. A command
reads every flag it takes before it sends anything, or a flag it was given is refused as never asked for
(`crates/manual/src/args.rs:340-370`, checked before each request, `crates/commanded/src/client.rs:321`). So
`agent connect` reads `--waiting` first.

### 1.8 Marked as external where it matters to whoever reads

The owner: "still should make note of it being an external agent where appropriate." It is listed and treated as any
agent of the fleet, and marked `external` where the mark changes what the reader may expect of it. The words are those
the client and `mw` use now.

**Where the mark is, and stays:**

| Where | Today | With these pieces |
|---|---|---|
| Agents list, its row | `external` where a started agent says what runs it, with the title "External: this factory starts no program for it"; what it is doing is the cards in hand (`ui/src/views/agentlist.tsx:131-144`) | the same; E1 adds after it `connected` or `away, last connected 3 h ago` |
| `mw agent list`, its row | how it stands where a started agent says what its program sees (`crates/cli/src/collab.rs:282-286`, `crates/commanded/src/external.rs:24-50`) | the same, with `connected` or `away, last connected …` (E1) |
| Members of a channel, direct messages | `agent (external)` (`ui/src/views/participants.tsx:58-63`, `ui/src/direct.ts:50-55`) | the same, with `· away` after it while away (E1) |
| Starting a conversation | `external agent` (`ui/src/conversed.ts:63`) | the same |
| Who a card is given to | kind `external` (`ui/src/assigned.ts:38-44`) | the same |
| The `@` list on a record | `agent (external)` (`ui/src/views/tagbox.tsx:39`) | the same; E4 adds `away` in a channel's (`ui/src/mentions.ts:28-33`) |
| Its card (the Who card, `seen.tsx`) | `agent · external`, "Runs: outside: this factory starts no program for it and gives it no work" (`ui/src/views/seen.tsx:110-111`, `ui/src/views/external.tsx:301-318`) | E1 adds a line: "Connected" or "Away since …; nothing answers what is said to it until it connects again" |
| Its setup (Edit…) | "An agent from outside is a program somebody runs for themselves: this factory starts nothing for it, …" (`ui/src/agentedit.ts:61-62`, `ui/src/views/agentedit.tsx:65-66`) | the same (E6's design adds that its own text sets it up under its project's conductor) |
| Said again by `mw` | "… is an external agent, which this factory does not start" (`crates/commanded/src/external.rs:52-62`) | the same |
| The away note (§1.6) | none | "claude-code is an external agent and is away (last connected 3 hours ago): nothing answers for it until it connects again, and it sees this then" |

**Where it is not**, because nothing there changes for the reader:

- what it says in a channel or on a card, which is drawn as any agent's words are (its name opens its card, which is
  marked; no message view asks `isExternal`: the views that do are those above, `automations`, `agentacts`,
  `agentfacts` and `agentmoved`);
- the conductor's list of what it looks after (`crates/conducting/src/routes.rs:27-37`, `:56-61`), where once E6 is in
  its text is a process like any other, called by the agent's name (`crates/behaviours/src/agent.rs:128-129`);
- the lines of its own box, which only it reads.

## 2. Who may do what

| Act | Who | Held by |
|---|---|---|
| Be connected | the bearer of an external agent's credential, nobody else | the stream's caller (`crates/api/src/routes/mod.rs:552`), `Slot::external`; a withdrawn credential ends it (`:602-608`) |
| Read what waits | the same, its own box only | `inbox:read`; whose box is the caller's (`docs/working/inbox.md:1071-1076`) |
| See connected or away | whoever may see agents | `agents:read` on the route and the events |
| Set `hears` | a person or agent with `agents:write`, never the agent itself | `not_its_own` (`crates/slotted/src/own.rs:18-27`) |
| Be told a card given | the agent; shown only while it may read the card | `passed_over` (`crates/talk/src/inbox.rs:376-389`) |
| Say it is away | the channel's speaker (conductor or bot), only where the agent is told and the message's author is a person or another agent | `tell_named`'s own check (`crates/agents/src/external.rs:322-327`); the author as `crates/agents/src/heard.rs:245` reads it |

Nothing is done on a person's behalf: the agent connects as itself; a `given` line says who gave the card; the note is
the factory's. Inviting, joining and stopping are as they are today. The conductor's process gains no scope and no
action.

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
| The agent's machine goes silent without closing | Shown connected until the system gives the connection up (§1.3); every line is still in its box, and its watcher, back, connects again. |
| Between `tell_named` and the away note | The listener's place was not moved (`crates/agents/src/turns.rs:782`), so the message is heard again by the next daemon and told once. It was said before that daemon began, so no note is said (§1.6); `said_already` keeps a note said once in a thread from being said twice. |
| Around a start | A message said before the listener began is told and gets no note. One said in the second before the watcher is back gets the note, which is so then. |
| The conductor's process failed or stopped | Nothing here waits on it; the note is the bot's, said as the conductor. |
| Between `hears` set and the next line | One write. The daemon filters each line asked for (`waiting?line=`) as `hears` is when asked, so it holds from the next line told, and whole from the next connect. |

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

Each figure is counted from the nearest code that does the same, at `4a19f0153` (`wc -l`; lines of comments left out
where said).

| Crate | Now | Adds | Counted from |
|---|---|---|---|
| `agents` | 13,480 | `given.rs` ~120 | the bell's follower and its telling write: 117 lines without comments (`crates/talk/src/noticing.rs:160-285`) |
| | | `connected.rs` ~150 | a device's presence: 72 lines without comments (`crates/gateway/src/hub.rs:128-212`), plus the stop's write, `standing`'s reading and the removal's line |
| | | the note ~25 | the "was not asked" note, 6 lines (`crates/agents/src/heard.rs:453-458`), and an ask's `said_already` before posting, 9 (`crates/told/src/asks.rs:727-735`) |
| | | `hears` ~25 | `unjoin`, 22 lines (`crates/agents/src/external.rs:186-207`) |
| | | **~13,800 after E0 to E5** | |
| `talk` | 14,536 | ~5 | `Kind` gains a variant, an `as_str` arm, a `parse` arm (`crates/talk/src/inbox.rs:138-182`) and an arm of `message_of` (`crates/talk/src/inboxed.rs:193`); `:379` gains a word on its line. `inbox.rs` 961 → ~965 |
| `channelled` | 1,998 | `waiting.rs` ~150 | the inbox's routes, 220 lines for eleven (`crates/channelled/src/inbox.rs`); this is one reading, grouped, with two kinds of `since`, and the one line asked by `?line=` |
| `api` | 13,413 | ~40 | a route like `join`, 9 lines (`crates/api/src/routes/external.rs`); `hears` read as `scopes` is, 10 (`crates/api/src/routes/agented.rs:268-277`); the guard in the stream's state, ~6 (`crates/api/src/routes/mod.rs:590`); the stop's call, ~4 |
| `commanded` | 5,759 | ~120 | `inbox --follow`, 235 lines (`crates/commanded/src/followed.rs`), whose stream, place and reconnecting the second mode keeps, ~90 new; `agent hears` like `agent move`, 18 (`crates/cli/src/collab.rs:392-409`); the standing line, ~5 (`crates/commanded/src/external.rs:40-50`) |
| `slotted` | 1,625 | ~15 | `Standing`'s fields (`crates/slotted/src/external.rs:63-68`), `Slot::hears`, `SlotSpec::hears`, the copy's namespace (`crates/slotted/src/copy.rs:84`) |
| `work` | 3,054 | 6 | the last step, 6 lines (`crates/work/src/slots.rs:285-290`) |
| `manual` | 7,158 | ~70 | the help of `invite`, `join`, `leave`, 31 lines (`crates/manual/src/help_first.rs:119-149`), for two more commands; the door's check, ~10 |
| `ui` | | ~45 | `standingOf`, 9 lines (`ui/src/external.ts:81-89`), and its 8 cases (`ui/src/external.test.ts`); `under` (`ui/src/mentions.ts:28-33`); `kindOf` (`ui/src/views/participants.tsx:58-63`); a step of `external.mjs` |

## 7. The pieces

Each stands on its own and is landed and checked by itself; E0 first because it closes the card's second complaint
with what agents already run. E1 needs nothing before it; E2 is best after E0; E3 needs E2; E4 needs E1; E5 needs E2.
E6 is its own design (*Round 1, answered*); nothing here needs it.
Tests drive the real daemon (API suite over HTTP, CLI suite with the real program), wait on events (`soon`, never a
sleep), and read times from the rig's `ManualClock`.

### E0: a card given to an external agent is told (`given`)

`Kind::Given` (`talk`), `crates/agents/src/given.rs` and its start, `given` in `passed_over`. `agent.assign`'s own
telling taken out (`crates/agents/src/assign.rs:66-68`, `:171`, `:234-259`). Docs: `inbox.md`, `agents.md`
(*External agents*: a card given to it is told, once it may read the board), `fleet.md` (a rule's giving tells it by
its `given` line, which an agent that may not read the board is not shown).

- API `toldgiven.rs` (new; `given.rs` is the stages' choosing): `a_card_given_to_an_external_agent_puts_one_line_in_its_box_saying_who_gave_it`;
  `a_card_an_external_agent_gives_itself_tells_it_nothing`;
  `a_card_given_to_it_again_raises_its_line_and_one_given_to_an_agent_the_factory_starts_tells_nobody`;
  `a_given_line_is_passed_over_while_its_agent_may_not_read_the_board_and_listed_once_it_may`;
  `a_stop_between_giving_a_card_and_telling_it_tells_it_once_after_the_start` (the journal shut after the
  `board.item.updated` that gives it, `crates/journal/src/shut.rs:99-106`, then `rig.shut` and `rig.restart`, the node
  stopped and another started on the same data, `crates/api/tests/suite/rig.rs:201-205`, `:421`; as
  `crates/api/tests/suite/sentback.rs:177-185` stops after the move that gives a card and
  `crates/api/tests/suite/projectsaid.rs:18-35` after a project's row).
  `a_card_a_rule_gives_to_an_external_agent_tells_it_one_line_in_the_cards_history_words` (a board's rule through
  `agent.assign`: one `given` line, no `told` line; and a rule giving it a card it already holds tells nothing);
  `an_agent_with_its_inbox_alone_is_shown_a_card_given_once_it_may_read_the_board`.
- CLI `followed.rs`: `an_inbox_followed_by_an_external_agent_prints_a_card_given_to_it_once`.

### E1: connected and away, kept and shown

`crates/agents/src/connected.rs`, the guard in `/api/events`, the stop's write, `Standing`'s fields, the events, the
removal and the copy, `mw agent list`, the client's line and members. Glossary row. Its help and `agent list` say
that connected means a stream is open under its credential, and that a machine gone silent reads as connected until the
system gives the connection up (§1.3).

- API `presence.rs` (new; `connected.rs` is smart connect's):
  `an_external_agent_is_connected_while_a_stream_is_open_under_its_credential_and_away_when_the_last_one_closes`
  (two streams; the first closed says nothing; `last_connected` is the clock's time at the second);
  `a_person_a_key_and_an_agent_the_factory_starts_opening_the_stream_are_nobody_connected`;
  `an_external_agent_whose_credential_is_withdrawn_while_it_follows_is_away`;
  `a_stop_in_order_says_every_connected_agent_away_once_before_the_daemon_stopped` (one `agent.slot.away` an agent,
  with streams still open as serving stops);
  `an_agent_connected_when_the_daemon_stopped_without_a_word_is_away_and_connected_until_then`;
  `an_external_agent_removed_while_connected_leaves_no_row_and_its_stream_closing_writes_nothing`;
  `a_copy_of_a_factory_has_nobody_connected` (beside `a_copy_of_a_factory_keeps_an_external_agent_…`,
  `crates/api/tests/suite/external.rs:429`).
- CLI: `agent_list_says_whether_an_external_agent_is_connected_and_when_it_last_was`;
  `an_external_agent_whose_following_program_is_killed_is_away_without_waiting_for_a_keep_alive` (the program run as
  `crates/cli/tests/suite/followed.rs:22-53` runs it, then killed. `agent.slot.away` is waited for within a named bound
  of 10 s, half the keep-alive's 20, where `soon` would allow 40 (`crates/cli/tests/suite/main.rs:306-313`). So the close
  is shown found by reading, not by the next write).
- Client: `ui/src/external.test.ts` cases for `standingOf`; `ui/scripts/external.mjs` sees the line go from away to
  connected and back as a stream is opened and closed.

### E2: `mw agent connect`, and what waited

`crates/channelled/src/waiting.rs`, the connect mode of `crates/commanded/src/followed.rs`, its help.

- API `waitingfor.rs` (new): `what_waits_for_an_external_agent_is_grouped_by_place_oldest_first_with_what_was_said_since`;
  `a_card_given_to_it_and_since_given_to_another_or_finished_is_listed_as_settled`;
  `only_an_external_agent_is_answered_what_waits_for_it_and_only_its_own`;
  `a_line_of_a_channel_it_left_is_not_among_what_waits`;
  `a_line_asked_for_alone_answers_nothing_where_it_is_read_not_heard_or_not_its_own`.
- CLI `agentconnect.rs` (new; `connected.rs` is smart connect's): `an_agent_connecting_is_printed_what_waited_by_place_and_then_each_line_as_it_is_told`;
  `an_agent_connected_across_a_restart_is_printed_what_was_told_meanwhile_once` (the daemon as a process of its own,
  as `crates/cli/tests/suite/followed.rs:184` is); `a_person_asking_to_connect_is_told_to_follow_their_inbox`;
  `a_line_printed_and_not_read_is_printed_again_at_the_next_connect`;
  `each_line_told_while_connected_is_asked_for_alone_and_printed_once`.

### E3: `hears`

The table step, `Slot::hears`, the route and `mw agent hears`, `waiting` filtered, contract steps.

- API: `an_external_agent_is_delivered_only_the_kinds_its_slot_hears_and_its_box_keeps_every_line`;
  `an_agent_may_not_change_what_it_hears_and_whoever_may_change_agents_may`;
  `a_kind_that_is_no_kind_of_line_is_refused_with_the_kinds_there_are`;
  `hears_is_refused_for_an_agent_the_factory_starts`; `a_slot_from_before_hears_every_kind` (the upgrade suite's
  factory, `crates/api/tests/suite/upgraded.rs`).
- CLI: `an_agent_connected_stops_printing_a_kind_it_no_longer_hears_from_the_next_line_told` (with `inbox` alone: no
  event of its slot is followed).

As built (card 1155): the filter is `slotted::hears::heard` (`Slot::delivered`), asked of each line by
`channelled::inbox::heard`, which `GET /api/inbox?heard=true` calls and which `inbox --follow` asks, the follower there
is before E2; `waiting` calls the same. `SlotSpec` gains no `hears` (round 2's first point), and every write of a slot
carries the row's, an invitation made again among them (its second; tested). A started agent is refused with 409.
The CLI test's agent holds `inbox` and `channels:read`, not `inbox` alone: a line of something said is shown only to
whoever may read its channel. It still holds nothing of agents, so follows no event of its slot.

### E4: the note to whoever names it while it is away

In `tell_named`; the `@` list in the client.

- API `awaynote.rs` (new; `away.rs` is removing an agent): `naming_an_away_agent_in_a_projects_channel_has_its_conductor_say_so_once_in_that_thread`;
  `naming_it_again_in_the_same_thread_says_nothing_more_and_in_another_thread_says_it_there`;
  `naming_a_connected_agent_says_nothing`; `in_a_channel_of_no_project_the_factorys_bot_says_it`;
  `a_message_said_before_the_daemon_began_and_heard_after_a_start_gets_no_note`;
  `naming_an_agent_that_never_connected_twice_in_one_thread_says_so_once`;
  `after_a_stop_with_no_word_the_note_is_keyed_by_when_it_connected_and_is_said_in_a_thread_that_had_the_never_note`;
  `naming_it_in_a_conversation_it_is_in_posts_no_note`;
  `an_ask_decided_for_an_away_agent_is_said_in_its_thread_with_no_away_note`;
  `the_note_names_it_without_an_at_and_puts_nothing_in_any_box`;
  `nothing_is_said_where_the_agent_may_not_read_the_channel`.
- Client: `ui/src/mentions.test.ts` (`under` says `away`); `tagged.mjs` sees it in the list; `conversed.mjs` sees
  `away` at the head of a conversation with it.

### E5: through the MCP door

`agent connect --waiting` offered; `agent connect` and `inbox --follow` refused with what to ask instead.

- CLI `mcp.rs`: `agent_connect_waiting_through_the_door_answers_what_waited_and_ends`;
  `following_through_the_door_is_refused_with_what_to_ask_instead`.

### E6: later, a design of its own

Its slot under its project's conductor, set up by `std/agent` as an agent added by hand's is. What its design is to
answer is listed in *Round 1, answered*.

## 8. Questions for the owner

All were answered on 2026-12-08 (*The owner's answers*, above): the slot under its project's conductor, with the
same procedures and the invitation kept (E6, its own design); `mw mcp` reads as away (§1.7); the away note is posted in the
channel, once a thread (§1.6). No question is open.
