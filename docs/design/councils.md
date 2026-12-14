# Councils: one member, seats apart, ballots and a procedure (round 3; card mythwright-1076)

**As approved, and as it is built.** The owner approved this round on 2026-12-11, to be built in the pieces of §9, P0
to P7 in order; its decision entry is [0031](../decisions/0031-a-council-is-one-member-whose-seats-answer-ballots-apart.md),
`proposed` from P0 and `accepted` when P1 lands. The text below is as the council approved it, but for this note.

- **Versions** (sonnet-4's ambiguity, settled in P0). The design counts from round 3's base, where `std/council` was 3.
  Since then `std/council` 4 (askers, card 1193) and 5 (asked under a grant, decision 0029) have shipped, so as built:
  P1 ships `std/council` 6 and `std/council-session` 4 (one member, the open room; the tables of version 3 kept); P2,
  the private tables (what §2.4 and §8 call "version 4"), ships 7 and 5; P3, blind seats, 8 and 6; each later piece
  one more of whichever it changes. Each version before stays in `behaviours::WAS`, answered by the new text as it
  decided: a council not applied again since asks as it did, and a session begun under one finishes under it.
- **Citations that moved** between `c37a83710` and P0's base (`d519657eb`, train 177). Every file cited still exists.
  Moved, with what they say unchanged: `turns.rs:136` is now `:145`, `:503-507` now `:512-516`, `:510-516` now
  `:519-525`; `heard.rs:286-290` now `:318-322`; `actions.rs` (agents) `:663-666` now `:679-682`, `:703` now `:719`;
  `blocks/src/council.rs:178-204` now `:208-234`; `principal.rs:104` now `:109`, `:317-318` now `:337-338`;
  `declared.rs:118-134` now `:124-140`, `:311-314` now `:317-320`; `behaviours/src/lib.rs:161-164` now `:164-167`; in
  `council.js`, `:34` now `:45`, `:36-39` now `:47-50`, `:41-45` now `:52-56`, `:46-62` now `:61-77`, `:170-227` now
  `:282-339`, `:281` now `:398`, `:311` now `:434`; and the working docs: `agents.md` +61 lines, `security.md` +74
  (`:389-392` +5, `:807-813` +77), `fleet.md` +7, `inbox.md` +53, `channels.md` +51, `behaviours.md` +4,
  `restarts.md` -3, `councils.md` +20 (and rewritten by P0). No longer as cited: `council.js:41-45` is version 5, not
  3; `council.js:296-299` (asked only by a person) is now `:415-422`, a person, an agent among its `askers`, or an
  agent asking for a person under a grant; `council.js:9` (set again, they hold from the next session) is now `:9-12`.

- **As P2 built it** (2026-12-11). §1.2's run rule rested on reading each step's `channel`, `thread` and table from
  its decision (§12's second assumption): a step that has ended keeps of its decision only what the owner keeps of
  what steps are handed, cut largest first and nothing at nought (`runs::received`), and a run listed comes with no
  steps at all. So a step's row now keeps the names of where it acted whole beside that (`acted_in`), and a list's
  places are read for the whole list, one read an instance's runs (`Engine::places`); a message a step said gives
  its channel's id, for a channel named to it by name. `record.update` names no table, so a row a step gave says
  its own. The ballot's "program and model" are two new outputs of `agent.task`, from the slot. A ballot's re-ask
  is P2's for agents; a person's seat's miss is read by the tally as before. P2's ballot posts still quote what was
  asked in the open room: moving them into seat channels is P3's.

- **As P3 built it** (2026-12-11). §12's first assumption holds: a person who is not the owner, holding
  `private:councils` and a member's scopes, makes a kept seat channel with themselves in it and brings an agent in
  (`blind.rs`). `channel.bring` takes `agents:write` in its door (`Agents::seat_in`), not as the action's capability,
  so an open council's applier needs none; `channel.may_bring` reads `kept_out` before a blind council is applied.
  The seat channel is made and the agent brought in by the session as it hands the ballot (§7's order), not as the
  council is applied, so the council's state holds no kept channel's id. Where §2.3 and §5 say the conductor posts in
  a seat channel "without being a member" (`joined.rs:27-30`), it is not so of a kept channel: it joins as it
  speaks, so a seat channel's members are the applier, the agent and the project's conductor. `blind`'s usual is an
  empty text (a flag has no third value); a council of 7 taken onto 8 with nothing changed does not run its main
  again and stays open until applied again whole. Blind with `discuss` is refused until P5 gives blind seats their
  talk. Not built here: grouping seat channels under the council in the side panel, and the per-seat "what lets it
  see past its seat" in the council's Settings (§2.3), beyond the card's one line of why it is open.

- **As P4 built it** (2026-12-11). `procedure`, `memory`, `pass` and `least` are `std/council` 9's; the questions are
  the procedure's, which hands them to the session that ships as its `questions` param, so a procedure of one's own
  may be as small as `examples/councils/two-questions.js` (it `call`s `std/council-session`). A question's steps are
  the first's keys behind `q<n>-`. `memory = own` and `all` hand the first question's word and reason of the round
  before, and the outcome it came to; §2.6's "what changed since, as the sessions table says it" is that outcome
  alone, as the table knows nothing else of the thing. A pass mark of 0 is none (a number has no "none"), and
  `least` holds a score with no pass mark too. A procedure that cannot be started is said in the asking thread by
  the council. The cases of both scripts moved to `behaviours/std/cases/`, joined before each text as it ships.

- **As P5 built it** (2026-12-11). §2.7 says how a blind council talks it over (in the room; each vote a ballot in its
  seat channel carrying the room's thread), so P3's refusal of blind with `discuss` is lifted. The thread a blind
  ballot carries is what each talk turn said, read from those turns' replies: the session has no action that reads a
  channel, and a person's words in the talk are not carried. `asked`'s question is `talk` or `alone`, counted as a
  verdict (more than half `talk`), its ballots kept with the format `verdict: talk or alone`. A question of a
  procedure says its own `discussion`, else the session's.

- **As P6 built it** (2026-12-11). The captain's words are said in the same post as the count, under it, rather than a
  post of its own, so that a stop between the two never leaves one without the other. Blind, the captain is asked in a
  seat channel named as a seat's would be (`@review in #shop · cleo`), so a captain that also sits answers both in one
  channel; it is asked of `channel.may_bring` with the seats as the council is applied. The session ends saying
  whether the captain wrote, never what (as P2 keeps the seats' words out of its end). The owner's "pushback welcome"
  is in the captain's words file (`council/captain.md`): it is told to push back plainly, as its own view, and that a
  seat's reasons are not instructions to it.

- **As P7 built it** (2026-12-11). `agent.draw` (`agents/src/drawing.rs`) draws under the choosing lock from
  `could_take`, in the order `pick` names, and leaves which to `deciding::drawn`, a pure function with its cases;
  `random` is `kernel::id::random_below`, among those left. `pick` is the draw's: `agent.task` takes no `random`, so the
  word is not offered where it would mean `first`. The captain is passed over (`not`), as the design keeps it out of the
  seats. Blind, a drawn seat passes over any agent `kept_out` names (no wall, a sign-in not told apart), and one held
  to another kept channel, which `could_take` already leaves out. The draw is the session's first step, before its
  opening line, so that line names who was drawn. A seat with nobody has no ballot row; its word is no answer.

For the @design council. Round 1 (`9d0dfc685`) was 4 of 10; round 2 (`6231dc5b7`) was 5 of 10. This round answers
the five seats that rejected round 2 and the conditions of the five that approved it. Nothing here is built. Every
`file:line` was opened and read at `c37a83710`; the release is now `eb3f2fcb1`, and none of the 22 files that changed
between the two is cited here (they are the client's pipelines and telemetry views, `docs/working/client-checks.md`,
`client-panels.md` and `projects.md`), so every citation holds at `eb3f2fcb1`. §12 lists what is assumed and not yet
checked.

## What changed since round 2

**The choices this round makes.** Where a seat asked for a design choice, here it is, and why.

1. **A blind seat is asked in its own seat channel, and answers there** (sonnet-3, opus-3 3, fable-2 1). The turn is
   asked with `channel` set to the seat channel and `thread` the ballot's message, so it is a kept channel's turn
   (`kept_of` reads the thread or the channel, `crates/agents/src/kept.rs:227-249`; `turns.rs:136`) and its reply is
   said in the ballot's thread as the agent. The asking channel still sees only the council. Round 2's "no `channel`"
   was for the asking channel; it read as if for every channel, and P1 and P3 then disagreed. Now P1 asks seats in the
   room and P3 in seat channels: two settings of one mechanism (§2.3).
2. **The draw is a step of its own, before any ballot** (opus-3 1, fable-1 1, fable-2 1, opus-1 1). A new action,
   `agent.draw`, draws every seat of a session at once, under the choosing lock, distinct within the session, never
   waiting; the procedure keeps it as a step, writes it on the ballots, brings each agent into its seat channel, and only
   then asks with `slot` named. `apart` is not used: it goes by thread-name prefix (`chosen.rs:108-110`,
   `picking.rs:199-213`), which seat threads do not share. One draw per seat per session, so the agent who discussed is
   the agent who votes (§2.10).
3. **The open council's room is an open channel**, not a kept one (fable-2 2). A kept room cannot hold agents with no
   wall (`kept.rs:198-218`), so round 2's "walls off: only open" described a council that could not ask. An open room
   works everywhere, a council of a channel of no project included. Open is then plainly open: anyone who reads channels
   reads it (§2.3).
4. **A session's run is withheld by what its steps did, for every procedure** (sonnet-1, opus-2 3, fable-1, fable-2).
   Round 2 tied it to the session's params and to the event that set it off; a run of an instance's steps has no such
   event and is whole to every holder of `blueprints:read` (`crates/runs/src/handed.rs:17-22`, `:38-43`). Now: a run is
   whole only to who reads every kept channel its steps asked an agent in and every private table its steps wrote. It
   is read from the run's own steps, so a person's own procedure is held as the shipped one is (§2.4). The instance's
   params and state hold no answer, and the session ends with its count, not its seats' words (§2.4).
5. **New tables, not the old ones made private** (opus-3 2, fable-2 4). Version 4 keeps its sessions and ballots in two
   new project tables, `council-sessions` and `council-ballots` (titled Council sessions and Ballots), private from
   their first declaration. The tables of version 3 are left as they are, so councils still on 3 go on writing them
   and nothing is ever declared again with `reads` added or dropped. §12's first assumption of round 2 is gone.
6. **Councils that review cards are cut to a design of their own** (fable-1 3, fable-2 3, opus-1 2 and 3, opus-2 2,
   sonnet-1, sonnet-2, sonnet-5 1). Who a card's session runs as, whose seat channels it uses, who holds
   `private:councils` there, ballot rows found again when the stage calls the segment anew, the card's shared place and
   the reasons on the card (`sent`) are each a choice that belongs with the stage. Round 2's P5 and P9 go, and §10 lists
   what that design must settle. This design is councils of channels, whole.
7. **`within` counts from the ask, and stays so** (fable-1 2). Round 2 said it counts from when the turn begins; it does
   not: the turn's `until` is set as the step asks (`crates/agents/src/actions.rs:312-319`) and held to it (`:432-441`).
   That is the ballot's deadline from handing, which the owner asked for; time in a queue counts. Round 2's "a cap on
   time waiting in a queue" in §10 already exists and is taken out.
8. **Seats are brought in to answer, not to listen** (opus-2 1). The door exists: `Agents::reports_in` brings an agent
   into a kept channel to answer only (`crates/agents/src/door.rs:408-424`) and `Agents::bring_in` to listen (`:425-439`).
   `channel.bring` wraps the first, but refuses where `may_be_in` refuses instead of passing over. A listening seat would
   be asked by whatever its applier says there naming nobody (`crates/agents/src/heard.rs:286-290`). Applying a blind
   council takes `agents:write` (§3).
9. **The captain is asked where a seat is**: in a seat channel of its own (blind) or the room (open), never with no
   channel, whose words any holder of `agents:read` reads (fable-1).
10. **Pieces:** eight, P0 to P7 (§9). P3 opens with the spike sonnet-1, sonnet-3 and sonnet-5 asked for: a non-owner
    applier makes a seat channel and brings an agent in, red first.

**The five that rejected round 2.**

- **sonnet-1.** The instance's state, params and events: the session holds answers in step outputs, which choice 4
  withholds; its params never held answers, its state holds none, and its end says only the count (§2.4). Events: a
  kept turn's events go to members (`docs/working/agents.md:767-770`), a private table's rows keep to its `reads`
  (`docs/working/security.md:995`), and a step's events carry no output (`crates/runner/src/step.rs:224-228`,
  `:371-373`); P2's and P3's tests read all three as a seat with the usual scopes. Who holds `private:councils` on the
  card path: cut with it (choice 6). The re-ask is a turn in the same ballot thread, so it is the seat channel's too
  (`kept_of`, choice 1), and P3 tests it. §12 now lists what P3 rests on, and P3 opens with its spike.
- **sonnet-3.** The contradiction: choice 1. The session-run closure: choice 4, which no longer reads params or the
  event. The seat-channel permissions: choice 8 and P3's spike, with what is already known from the code (§2.3). Open
  councils let a slow seat read a fast one: said (§2.3). The hours-long segment: cut with the card path.
- **opus-3.** The draw: choice 2, with `least` and `turn` across two sessions restated (§2.10). Shared tables made
  private under version 3 councils: choice 5. Where a blind answer is shown: choice 1, and §5 matches.
- **fable-2.** The drawn seat: choice 2. The open room: choice 3. The stage runs as somebody else: choice 6. Carrying
  across: choice 5, and `upgraded.rs` plays two councils of one project, one left on 3 (§8). Reasons on a card: cut with
  the card path. The run rule resting on the procedure: choice 4. Person seats in an open council: they answer in their
  thread of the room, and "every seat reads them" means agent seats (§2.2).
- **fable-1.** The draw, per session: choice 2. `within`: choice 7. Who a card's session runs as: choice 6. The card's
  place and `sent`: cut with it. §1.2 on runs was wrong: corrected (§1.2), and P2 reads `GET /api/processes/{id}` too.
  The shared tables: choice 5. A version 3 council with a person seat is carried as open (§8). The captain: choice 9.
  `pick`'s usual: `pick` comes with rotation (P7), and before it every seat is a named agent (§3).

**The conditions of the five that approved.**

- **opus-1.** P8's draw: choice 2 (now P7). Ballot rows written twice when a stage calls anew, and a card's seat
  channels under another applier: cut with the card path (choice 6). Two councils of one name in one project sharing
  `@review · ann`: a seat channel's name says the asking channel too (§2.3). `cwd` needs an agent of a project: only
  on the card path, which is cut; in a channel an agent of no project that works where it is asked is placed in the
  channel's project (decision 0016).
- **opus-2.** The door exists, with its scope: choice 8. A card session's principal: choice 6. The instance's params and
  state: choice 4. Strict distinct with `not`: a draw never waits; a seat with nobody left is no answer (§2.10).
- **sonnet-2.** The segment's `rounds` cell against the stage's cap, the procedure run two ways, `council.settings`
  against the `general` gate, walls off for a card's council and the hours-long segment: cut with the card path and
  listed for its design (§10). Strict distinct hanging: a draw never waits (§2.10).
- **sonnet-4.** Events and search: P2's tests (choice 4; search hits ask the table, `security.md:965-966`). The
  redeclaration assumption: gone (choice 5). Strict distinct deadlocking a stage: a draw never waits, and the card path
  is cut.
- **sonnet-5.** A card's shared worktree: cut with the card path, and listed for its design. P1 without P3: P1 is now an
  open council that hides nothing that was shown before; blind arrives with P3, and `blind` is offered only from then
  (§9). P3's spike: first in P3. The redeclaration assumption: gone.

**Round 1, answered.** Round 2 answered each round-1 seat by name (`git show 6231dc5b7:docs/design/councils.md`, *What
changed since round 1*); every answer there stands, but for the card path (§2.7 of round 2), cut here, and the draw and
`within`, changed above.

## 0. What was asked

The owner, 2026-12-07 (round 1 quotes them whole): a council added to a channel is one member that answers as one;
seats may rotate among agents at random as a standing instruction; each round judged its own way (1 to 10, or yes or
no); a captain optional, the bot or an agent reporting; each seat in a private conversation with the factory's
conductor, its context cleared between rounds, a shared room optional; a ballot handed by the bot before each answer
(the question, the format, the deadline, the context), seats optionally voting on whether to discuss; a procedure as a
blueprint that defines rounds, what each asks and decides and where each outcome goes, an item that falls short going
back to its maker and coming back for another round.

Their answers after round 1 (the card's history, 2026-12-07 and 08):

- **Every question of round 1's §5 is configurable:** seats blind (a conversation each) or open (one conversation, a
  thread per seat, which every seat reads); the last round's reasons to the maker only, or to the seats too; the
  captain sees who said what, or the reasons unnamed; discussion off by default and available, with a vote on whether
  to discuss; and a decision entry.
- A council's procedure is a blueprint that defines its rounds, what each asks and decides, the ballot's format and
  where each outcome goes.
- The factory's bot hands each seat a ballot (question, format, deadline, context); each seat is in a private
  conversation with the factory's conductor, its context cleared between rounds.
- Existing agents may sit as seats; making one from a template is offered, never required.
- Which cards go to a review council is chosen (by labels and segments, building on what exists), not every card in
  review. **This round moves it to a design of its own** (§10), which follows this one.
- The seats table becomes Ballots: each of its rows (658 on the owner's factory) is one seat's answer in one session,
  not a seat.
- 2026-12-08: go back and forth with the council until it approves, then the owner approves.

## 1. What exists

### 1.1 Every way a council is held today

- **A stage's seats taken together.** A review's seats are one step, `agent.task` with `seats`
  (`crates/agents/src/council.rs:1-25`): asked side by side, each in a thread of its own (`<thread>:<seat>`), an agent
  apart from the other seats' while there are enough, counted as each answers, the rest called off once the count
  decides (`decides: enough`, the usual for `together`; `crates/agents/src/actions.rs:703`). The step keeps which turn
  is whose, so a stop waits for the same seats (`council.rs:17-25`).
- **A stage's seats taken each.** `seating = each` (`crates/deciding/src/policy.rs:9-16`, `:40`, `:94-99`) makes each
  seat an instance of its own, `std/seat` (`crates/behaviours/src/seat.rs:1-10`), keyed `seat-<card>-<seq>-<seat>`
  (`docs/working/fleet.md:768-779`). It asks one agent of the role in that agent's own queue, in the thread
  `review:<card>:<seat>` with `apart` `review:<card>:` (`seat.rs:76-81`), in the card's place (`cwd`, `seat.rs:71`,
  `:87`), and says its mark as `card.marked` (`seat.rs:105-110`), which the stage weighs (`policy::weigh`,
  `policy.rs:309`). `decides` is `all` there unless said (`policy.rs:103-110`).
- **A card's own policy is over the row's,** a field at a time (`policy.rs:28-37`, `:56-91`; `fleet.md:748-759`).
  `std/review` 13 is current and 12 stays registered (`fleet.md:759`, `crates/behaviours/src/review.rs:27`).
- **A channel's council** is `std/council` (version 3, `behaviours/std/council.js:41-45`), a member of the kind
  `council` (`council.js:281`), asked only by a person (`council.js:296-299`). Each asking is a session,
  `std/council-session` 3 (`behaviours/std/council-session.js:32-35`), keyed `council-<name>-<message>`
  (`council.js:311`). Its params are its settings (`council.js:46-62`); set again, they hold from the next session
  (`council.js:9`).
- **Councils written as JavaScript segments.** `examples/councils/{argue,critic,relay,panel}.js` review a card named by
  a `segments` row in place of the usual review (`examples/councils/panel.js:8-11`, `:30`;
  `docs/working/behaviours.md:1509-1538`).

This design changes the channel's council only. The stage's ways, and councils of cards, are left as they are (§10).

### 1.2 How a channel council's seat is asked, and what it can read

- Every seat is asked at once, each an `agent.task` with the asking channel and `thread:<root>`, so each answers in the
  asking thread as itself (`council-session.js:246-256`). That is the owner's "each agent with its own space in the
  channel": answering brings an agent into an open channel, to answer only (`crates/talk/src/joined.rs:38`).
- A turn asked in a thread of the channel it answers in is shown that thread as it is when the turn begins
  (`crates/agents/src/turns.rs:503-507`). A seat that waited in its queue while a quicker one answered is shown that
  answer.
- In `discuss`, its agents take turns in the same thread first (`council-session.js:181-202`, `discussion.next`).
- A person's seat is told in their inbox and answers in the thread, waited for `waits` (`council-session.js:211-234`); a
  bot's seat is `shell` of its command (`:236-242`). Their word is read from their words
  (`crates/blocks/src/council.rs:178-204`).
- The add dialog offers the agents in the channel, then the rest of its project's (`ui/src/views/addcouncil.tsx:21-24`).
- **What the usual agent holds:** `projects`, `channels`, `board`, `records`, `blueprints:read`, `agents:read`,
  `fleet:read`, `search` (`crates/kernel/src/principal.rs:317-318`).
- **A turn's words** are shown to whoever lists an agent's turns, except a turn of a kept channel the reader does not
  read, which is shown without its words (`crates/agents/src/kept.rs:500-521`).
- **A run** keeps what each step was handed and gave. It is whole to whoever may be told the event that set it off
  (`crates/api/src/handed.rs:1-13`); a run of an instance's steps has no such event and is whole to every reader of
  runs (`crates/runs/src/handed.rs:17-22`, `:38-43`), which is every holder of `blueprints:read`. A run of a pipeline
  that fills a table is whole only to who also reads that table (`api/src/handed.rs:22-27`, `:52-58`). Round 2 said
  "whole to readers of the asking channel"; that was wrong.
- **An instance** is shown with its params and state to any holder of `blueprints:read` (`GET /api/processes/{id}`,
  `crates/api/src/routes/work.rs:514-536`; `crates/runs/src/store.rs:92-93`). A session today ends with every seat's
  words in what it says (`council-session.js:422`).
- **A step's events** say its attempt, how long it took and how it ended, not what it gave
  (`crates/runner/src/step.rs:224-228`, `:371-373`).
- So today a seat can read every other seat's answer: in the asking thread, in the councils' tables, in the session's
  run and in the session's instance.

### 1.3 Memory, homes and kept channels

- A program's conversation is remembered by `<agent>/<thread>@<cwd>` (`crates/work/src/remembered.rs:8-10`): a new
  thread begins with nothing of the last.
- A program keeps its own files in its home, which lasts between turns: `<data>/slots/<name>/home`
  (`docs/working/agents.md:439-444`). A turn of a kept channel has a home of its own for that channel, and other turns
  have `kept/` hidden (`agents.md:780-782`, `crates/agents/src/kept.rs:276-281`).
- A kept channel is read by its members (with the channels scope), or by the owner while elevated
  (`docs/working/channels.md:119-121`). Every event of one takes membership (`channels.md:142`). An agent's key opens
  one only while a turn asked there is in hand (`agents.md:757-764`), and what is emitted of such a turn goes to
  members only (`agents.md:767-770`).
- **Which turns are a kept channel's:** the turn's thread, where it is `channel:<id>` or `thread:<message>` of a kept
  channel, else its `channel` (`Agents::kept_of`, `kept.rs:227-249`, asked as the turn is queued, `turns.rs:136`). Such
  a turn is refused unless the agent is already a member (`may_ask`, `kept.rs:296-320`).
- **Who may be in one:** an agent with no wall, or whose sign-in cannot be told apart, is in no kept channel
  (`kept_out`, `kept.rs:198-218`; `agents.md:774-788`).
- **How an agent comes in:** `Channels::bring` (listening, `crates/talk/src/kept.rs:657-665`) and
  `Channels::bring_asked` (to answer only, `talk/src/kept.rs:675`). The agents' doors over them are `Agents::reports_in`
  (to answer; passes over an agent that may not be in a kept channel, `crates/agents/src/door.rs:408-424`) and
  `Agents::bring_in` (listening; takes `agents:write` and writing the channel, `door.rs:425-439`). Round 2 said no
  door existed; `reports_in` is reached from a blueprint through `agent.ensure`'s `reports`, for an agent being set up,
  not for one already there. Saying something does not bring an agent in (`joined.rs:34-39`).
- A listening agent is asked by what is said there naming nobody (`crates/agents/src/heard.rs:286-290`).
- `channel.ensure` may make a kept channel, found again by its name among its project's kept channels that have whoever
  applied it in them (`crates/talk/src/actions.rs:47-53`; `crates/talk/src/door.rs:248-270`).
- A **conversation** is a kept channel marked so, and raises a line in each person member's inbox for each message
  (`docs/working/inbox.md:1393-1412`). A kept channel not marked so raises none.

### 1.4 Tables, posting, the queue, choosing, counting

- **The tables** are the project's `review-councils` (sessions) and `review-council-seats` (answers) since version 3
  (`council.js:36-39`, `:170-227`), `by_hand: false` (`docs/working/security.md:807-813`), shared by every council of
  the project, each row saying its council. `docs/councils.md:95-101` and `channels.md:693` still give version 2's
  names: P0 corrects them.
- A session's row is written as it begins and its round counted from the sessions about the same thing
  (`council-session.js:308-338`); the seats' rows are written only once every seat has answered (`:340-379`).
- **The council posts as itself:** `channel.post` with `as` and `kind: council` (`council-session.js:387-391`,
  `:410-413`; `crates/talk/src/actions.rs:93-99`). With no `as`, a blueprint's post is the factory's bot's, with the
  blueprint as what said it (`talk/actions.rs:96-97`); in a channel of project P the bot is P's conductor
  (`channels.md:459-463`). A bot says something without being a member (`joined.rs:27-30`).
- **`conductor.say`** is held to the installed conductor and a failure of its own (`crates/conducting/src/told.rs:1-9`).
- **An agent's queue** is ordered by its slot: `oldest`, `people_first` or `cards_first`
  (`crates/work/src/queues.rs:56-68`), one order for all its work.
- **`within`** sets the turn's `until` as the step asks (`actions.rs:312-319`), held to it whether or not the turn
  has begun (`:432-441`).
- **Choosing an agent:** `agent.task` takes `role`, `pick` (`first`, `turn`, `least`, `rank`;
  `crates/deciding/src/picks.rs:13-28`), `apart` and `not` (`actions.rs:111-117`, `:663-666`). `apart` passes over
  agents holding a conversation whose thread begins with a prefix (`crates/agents/src/chosen.rs:108-110`,
  `crates/agents/src/picking.rs:199-213`). Who is chosen and the turn queued are one thing, under one lock
  (`actions.rs:387-390`). With `asking`, a step done again after a stop is given the turn it asked for
  (`actions.rs:141-147`). No action chooses an agent without asking it.
- **An agent's choice** is the last `DECISION: <option>` line of its reply (`crates/deciding/src/chosen.rs:10-22`); a
  turn given `options` is told to end with one (`turns.rs:510-516`).
- **Counting** (`crates/blocks/src/council.rs:36-126`): a verdict passes when `needed` seats chose for it (more than
  half of the seats where 0), fails where any chose against, else is undecided; a score has no pass rule (`scored` or
  `unscored`); a summary is `answered` or `unanswered`.
- **Private tables:** a table may say `reads`, a scope its records take beside `records:read`
  (`crates/typed/src/collection.rs:149-152`, `crates/typed/src/declared.rs:118-134`), and with that to be changed
  (`declared.rs:311-314`). `private:<word>` is such a scope (`principal.rs:104`), never in the usual agent's; the owner
  reads them by role (`security.md:389-392`). A private table's `record.created` keeps to its `reads`
  (`security.md:995`); a search's hits ask the table (`security.md:965-966`).
- **A blueprint's step on a record** is shown as the factory's bot, with whoever applied it the event's actor
  (`security.md:921-925`).
- **Forms are for people**: a person in a session, never an agent or a key (decision 0001; `security.md:987-990`).

## 2. The shape

### 2.1 Words

- A **session** is one asking of a council about one thing: one instance of its procedure, as today
  (`council-<name>-<message>`).
- Its **round** is which session about that thing it is (`council-session.js:323-337`). "Round" means nothing else.
- A session asks one or more **questions**, in the order its procedure says. Each question hands every seat a
  **ballot**.
- A **seat** is a place on the council. Who sits in it is **drawn** once a session: one agent named, or one of a role
  or a list (§2.10).
- The **procedure** is the blueprint a session runs (§2.6).

### 2.2 One member

- The council is the only member of it in the asking channel. No seat is asked there: each is asked in the council's
  room (open) or its own seat channel (blind), §2.3. So no seat answers in the asking channel as itself or is brought
  into it.
- The council answers once a session, in the thread that asked it: what it came to, then each seat's word and reason,
  folded by the client under that answer. Its opening line ("Asking 5 seats …") stays.
- Seats already members of a channel from before stay so: taking an agent out is a person's choice. The council's card
  in the Tools panel lists them with Remove.
- **Who may sit.** Any agent of the factory the factory starts that can work where the council's channel is: an agent
  of its project, or an agent of no project that works where it is asked, placed in the channel's project
  (decision 0016). An agent of another project is not offered: its turn would run in its own project's folder. An
  external agent is not offered: `agent.task` starts no turn of one (`actions.rs:398-399`). Making a new one from a
  template (`agents.md:88-110`) is offered in the add dialog, never required.
- **Person seats** sit in an open council only: told in their inbox, they answer in their own thread of the room. A
  blind council refuses one as it is applied, in a sentence (§10 has the later design). **Bot seats** are the
  applier's own command, in either; what it reads is its own.
- **A council of a channel of no project** keeps no tables (`council.js:34`) and can only be open.

### 2.3 Seats apart: blind or open

`blind` (a setting, from P3; its usual `true` where walls hold) says whether a seat can read the others'.

- **Open** (P1): the council has a **room**, an open channel named after the asking channel and the council
  (`#shop-review-room`), of the asking channel's project or none. Each ballot is posted in the room by the channel's
  speaker (the project's conductor, or the factory's bot), and the seat is asked in that ballot's thread
  (`channel` the room, `thread:<ballot>`), answering there as itself; answering brings it in to answer only
  (`joined.rs:38`). Every agent seat, and anybody who reads channels, reads every thread of the room, so a slow seat
  may read a fast one's answer. That is what open means. It works with no walls.
- **Blind** (P3): each agent that sits has a **seat channel**: a channel of the council's project kept to its members,
  named `@review in #shop · ann`, one per council and agent, so an agent drawn from a role never reads another agent's
  and two councils called `review` in one project never share one. Its members are whoever applied the council and the
  agent, brought in to answer only (`channel.bring`, choice 8). The ballot is posted there by the project's conductor,
  which says it without being a member (`joined.rs:27-30`), and the seat is asked with `channel` the seat channel and
  `thread:<ballot>`, so the turn is that channel's (`kept_of`, `kept.rs:227-249`) and its reply is said in the ballot's
  thread as the agent. The re-ask of §2.4 is a second turn in the same thread: the channel's too. Grouped under the
  council in the side panel. Not a conversation, so it raises no inbox lines.

What could let a blind seat read another's answer, and what closes it:

| Path | Today | Blind |
|---|---|---|
| The asking thread | seats answer there (§1.2) | no seat is asked there (§2.2) |
| Another seat's channel | n/a | kept to its members; the agent reads its own only while its turn there is in hand (`agents.md:757-764`) |
| Another agent's turn, by `agents:read` | whole (`kept.rs:500-521`) | without its words: a kept channel's turn |
| A turn's events | to whoever hears turns | to the channel's members (`agents.md:767-770`) |
| The tables and their events, by `records:read` | open | `council-ballots` and `council-sessions` private under `private:councils` (§2.4); their events keep to it (`security.md:995`) |
| Search | indexes the tables | a hit asks the table (`security.md:965-966`) |
| The session's run, by `blueprints:read` | whole (§1.2) | whole only to who reads every kept channel its steps asked in and every private table they wrote (§2.4) |
| The session's instance, by `blueprints:read` | its end says every seat's words (`council-session.js:422`) | params hold no answer; state holds none; its end says the count only (§2.4) |
| A step's events | carry no output (`step.rs:224-228`, `:371-373`) | the same |
| The council's last report in the asking channel | readable | readable where the seat reads that channel; `report = count` leaves reasons out of it (§2.9) |
| The program's own files | its home | a home per seat channel, apart from its other work but kept across that council's rounds (§1.3) |
| Its own last answer | n/a | handed only as `memory` says (§2.6) |

- **What holds it:** walls. An agent with no wall, or whose sign-in cannot be told apart, is in no kept channel
  (`kept.rs:198-218`), so a blind council refuses it as a seat, in a sentence naming the agent and the way out (give it
  a wall, or make the council open). On a factory with no walls (`--walls off`, Windows, macOS) councils are open.
- **What does not:** a seat that reads the asking channel reads the last report there, which is why `report` exists; a
  program's files in its seat channel's home last across rounds of the same council (a fresh home per ballot is §10);
  a seat's agent may post where it is a member, by its own act and credited to it.
- The council's Settings show, per seat, what lets it see past its seat (it reads the asking channel; it holds
  `private:councils`; it has no wall), computed from the slot as `agents::allowed::seen` is (`agents.md:469-471`).

### 2.4 Ballots

- **The order, for each question:** the draw is there (§2.10); the ballot row is written (the session, the question,
  the format as it stands, the deadline, what is handed: the question's words, what was asked, the note of §2.6; the
  seat and the agent drawn); the ballot is posted in the agent's seat channel (blind) or the room (open); the agent is
  asked in that post's thread (`agent.task` with `slot` the agent drawn, `channel`, `thread:<ballot>`, `options` the
  format's words or numbers, `within`, `asking` `<session>:<question>:<seat>`).
- **The answer** is the turn's reply, said in the ballot's thread. Its word is the last `DECISION:` line, read against
  the format as every turn with options is (§1.4). The ballot row is written the word, the reason (the reply without
  that line), when it was answered, its program and model, what it cost and took.
- **A miss** (no word, or one that does not fit) is asked once more in the same thread, saying what fits (`asking`
  `<session>:<question>:<seat>:again`). A second miss, a failed turn or a turn cut by `within` is no answer, said with
  why, as today (`council-session.js:269-272`).
- **The deadline** is `within` from when the ballot is handed (§1.4): time in the agent's queue counts, as it does
  today. The ballot says when it was handed and when answered.
- **Why no `council.vote`.** A route would need a scope, a grant per ballot and a way to tie a call to one turn, for
  what the reply already carries, credited to the agent that gave it. Decision 0001 stands: a ballot is not a form.
- **Private tables.** Version 4 declares `council-sessions` (titled Council sessions) and `council-ballots` (titled
  Ballots) with `reads: private:councils`, `by_hand: false`, from the first declaration. The usual agent does not hold
  the scope; the owner reads them by role; anybody else is given it by name. Applying a council of a project takes
  holding it, since writing a private table takes its scope (`declared.rs:311-314`); a refusal says so.
- **The run, withheld by its steps.** `api::handed` hands a run whole only to who reads every kept channel its steps
  asked an agent in (read from each step's `channel` or `thread`, as `kept_of` reads them) and every private table its
  steps wrote (each `record.add` or `record.update` step's table and its `reads`), beside what it asks today. Anybody
  else is handed it without outputs and decisions, as a run kept from its reader is today (`runs/src/handed.rs:46-62`).
  It is general, read from what the run did, so a person's own procedure is held as the shipped one is, and so is any
  blueprint that asks in a kept channel or writes a private table.
- **The instance.** The session's params hold what was asked and who sits, never an answer; it sets no state; it ends
  with what it came to and its figures, not its seats' words (version 4 of `council-session.js:422`).
- A format changed mid-session changes nothing handed: each ballot keeps the format it was handed with.

### 2.5 Formats

A question's format is its params, not a table:

| Kind | Says | Comes to |
|---|---|---|
| `verdict` | its two words (`approve`, `reject`), `needed` (more than half of the seats where 0) | `passed`, `failed`, `undecided`, as `counted` does (§1.4) |
| `score` | `scale`, and new: `pass` (a least mean) and `least` (answers needed, more than half of the seats where 0) | new: `passed` or `failed` where `pass` is said and `least` answered; `unscored` where fewer answered; `scored` where no `pass` |
| `summary` | nothing | `answered` or `unanswered` |

- No answers at all is `undecided` of a verdict, `unscored` of a score, `unanswered` of a summary, as now.
- A score's pass rule lives in `blocks::council::counted` with its cases.

### 2.6 The procedure

- A council's **procedure** is a blueprint, named by its `procedure` setting (the usual: `std/council-session`, which
  ships). A person changes it on the fly: load a project's own (`mw blueprint load`), name it, and the next session
  runs it; a session under way finishes on the version it began with (§8).
- It is **one instance per session**. Earlier rounds are read from the sessions and ballots tables, as the round is
  counted today; nothing is held between sessions.
- What it decides, in order: the questions; for each, its words, its format, its discussion (§2.7) and what each
  outcome leads to: the next question, or the session's end with its outcome. What may be done is its `does`, checked
  against the actions as any blueprint's is.
- What ships asks one question, in the council's format, with its discussion and memory, and ends with the count: what
  councils do today. An example of two questions (a verdict, then a score of what was approved) ships under
  `examples/councils/`.
- **`memory`** (a setting) says what of the last round a ballot hands its seat:
  - `fresh`: nothing.
  - `own` (the usual): the agent's own word and reason on the same thing last round, where it sat then, and what changed
    since, as the sessions table says it.
  - `all`: every seat's reason last round, unnamed, and what changed since.

  Whoever asked is always told every reason, named (§2.11).

### 2.7 Discussion

`discussion`, a setting of the council and of a question in a procedure:

- `none` (the usual): each seat answers alone.
- `asked`: a first question, a verdict, asks each seat whether to talk it over; more than half yes, they do. It is a
  question like any, with its ballots.
- `always`: what `mode = discuss` does today.

Talking it over is in the council's room (an open channel, §2.3), a thread a session, turns given by `discussion.next`
as today, at most `turns`. In a blind council each seat's vote after it is a ballot in its own seat channel that
carries the room's thread as it stood, since the vote's thread remembers nothing of the room (§1.3). A discussion is
read by whoever reads channels: it is talk among the seats, said in the open.

### 2.8 (Councils that review cards: cut to a design of their own, §10.)

### 2.9 Who reports

- `reporter`: `bot` (the usual) or `agent:<name>`, **a captain**.
- The **bot's report** is the council's post (`channel.post`, `as` the council, `kind: council`, as now): "4 of 5
  approve", then each seat's word and reason, folded.
- `report`: `reasons` (the usual) or `count` (the count and each seat's word, with reasons left in the ballots).
- A **captain** is asked once the last question has closed, in a seat channel of its own (blind) or a thread of the
  room (open), handed every ballot of the session: by seat name where `captain_sees = named` (the usual), by seat
  number where `numbered`. What it writes is posted by the council under the bot's count, marked as the captain's. It
  cannot change the count, holds no seat unless named in `seats`, and runs nothing.
- A captain's turn that fails or runs past `within` leaves the bot's report alone, with one line saying why.
- Seat reasons may carry words meant to steer the captain; the count and each word above its text are the bot's, so a
  steered captain can mislead only in its own marked words.

### 2.10 Seats that rotate, and the draw

- A seat is `agent:<name>`, `role:<word>` (any agent of that role) or `among:<name> <name> …` (one of a list). `pick`
  says which: `first`, `turn`, `least`, `rank` as `deciding::picks` has them, and new `random`, with its case.
- **The draw is its own step.** A new action, `agent.draw` (in `agents`, beside `agent.task`), is handed every seat of
  the session and `not`, and answers, for each seat, the agent drawn or why none was. It draws under the choosing lock
  (§1.4), from the agents that could take work there (as `could_take` lists them), each seat's agent distinct from the
  others of the session. It queues nothing and changes nothing; it takes `agents:read`.
- **Once a session.** The procedure draws as it begins, before any question, so every question, the discussion and the
  captain's view of who said what are of the same agents, and `memory = own` reads that agent's last answer.
- **Never waiting.** Where fewer agents than seats are there to draw from, the seats left over have no agent: no answer,
  said so ("no agent of `reviewer` apart from the other seats"). A council whose named seats repeat an agent is
  refused as it is applied.
- **Kept.** The draw is a step of the session's run, so after a stop it is not made again; a stop inside the action
  draws again, harmlessly, since nothing has been handed yet (§7).
- **Two sessions at once** draw under the same lock, but a draw is not a turn, and `least` and `turn` count turns given
  (`picks.rs:47-57`), so two sessions drawn in the same moment may draw the same agent. That is allowed: each is a
  ballot in its queue. Distinctness is within a session.
- Over many sessions the ballots table says how each agent judged: the comparison of models the owner wants.

### 2.11 Between rounds, and a full queue

- **Between rounds the thing is its asker's.** Whoever asked is told the report in their inbox
  (`council-session.js:414-421`), and the next round is the next time somebody asks about the same thing (counted by
  `about`, `council.about`).
- **A full queue.** Each ballot is a turn in its agent's queue, taken in the agent's own order (`oldest`,
  `people_first`, `cards_first`); a council sets no order of its own. One agent meant for councils is an agent of its
  own, which the add dialog suggests.
- Every ballot's cost is on its row and each session's on its own (`cost`, as now). A cap is §10.

## 3. Its settings

All are params of `std/council`, set in its Settings… or by applying it again under its key, which takes
`blueprints:run`, and from version 4 `private:councils` (for a council of a project) and, for a blind one, `agents:write`
(to bring seats in, as `door.rs:430` asks it). Each holds from the next session.

| Setting | Says | Usual | From |
|---|---|---|---|
| `seats` | `agent:<name>`, `person:<handle>` (open only), `bot:<command>`; from P7 `role:<word>`, `among:<names>` | | P1 |
| `blind` | seats each in a channel kept to it, or all in the room | `true` where walls hold, else `false` | P3 |
| `procedure` | the blueprint a session runs | `std/council-session` | P4 |
| `outcome`, `yes`, `no`, `needed`, `scale`, `pass`, `least` | the usual format | `verdict`, `approve`, `reject`, 0, 10, none, 0 | P4 |
| `memory` | `fresh`, `own`, `all` | `own` | P4 |
| `discussion` | `none`, `asked`, `always` | `none` | P5 |
| `reporter` | `bot` or `agent:<name>` | `bot` | P6 |
| `captain_sees` | `named` or `numbered` | `named` | P6 |
| `report` | `reasons` or `count` | `reasons` | P6 |
| `pick` | how a seat of a role or list is drawn | `random` | P7 |
| `within`, `waits`, `turns` | as now | as now | |

`mode` is read as `discussion` (`independent` is `none`, `discuss` is `always`). `mw council set` is not added: `mw
apply` under the key, as now.

## 4. A setting, a blueprint or Rust

- **Settings** (params, changed while the factory runs): §3.
- **Blueprints** (JavaScript, loaded live): `std/council` (the member) and `std/council-session` (the shipped
  procedure), and any procedure of a person's own. The questions, their order and words, what each outcome leads to,
  the re-ask on a miss, the captain's ask and the report are here.
- **Rust, as actions and doors** (the hard rules, decision 0026): `agent.draw` and `random` (who sits), `channel.bring`
  over `Agents::reports_in` (who is in a kept channel), a score's pass rule in `blocks::council::counted`, who reads a
  run in `api::handed`, and the client. No action is named after a card, board, stage, lane or fleet, or takes one
  (the `general` gate, `xtask/src/general.rs:1-21`); the runner is not changed.

## 5. Who is credited

| Act | Credited to | Shown as |
|---|---|---|
| Asking a council in a channel | the person who said it | their message; `asked_by` on the session's row (`council-session.js:315`) |
| What a session does (draws, rows, posts, bringing seats in, asking turns) | whoever applied the council, as every blueprint's run (`security.md:921-925`) | the council in the asking channel; the speaker (the project's conductor) for ballots; the bot "via" the procedure on rows |
| A seat's answer | the seat's agent: its turn | its reply in its ballot's thread; its ballot's agent |
| The count | the procedure (`council.tally`, pure), said by the council | "4 of 5 approve" |
| A captain's words | the captain's agent: its turn | under the count, marked as the captain's |
| Changing a council's settings | whoever applied again | the instance's history |

Decision 0024's "· through the conductor" wording (card 1144) applies to these as it lands; this design adds no actor
of its own.

## 6. What a seat may and may not do

- **May:** what its slot holds, behind its wall, as every turn of it (`agents.md:37-38`): read what it is asked about in
  its project, run what its permission mode lets it, answer its ballot.
- **May not:** read another seat's channel or ballot (§2.3); read the council's tables without `private:councils`;
  change the count; answer for another (a ballot is answered only by the turn asked for it); change its own slot
  (`agents.md:61-62`).
- **Nothing is granted for a council.** A seat holds no scope for sitting, and is brought into its seat channel to
  answer only. The procedure cannot raise what its turn holds. What it is told to do (read only) is words; what it can
  do is its slot's. The council's Settings show each seat's permission mode and what it holds.
- **A captain** reads the ballots it is handed, no table.

## 7. A stop anywhere in a session

Each act of a session is a step of its run, keyed, and the session's run is kept, so a stop anywhere ends as one never
stopped (`docs/working/restarts.md:13-45`):

1. **The draw:** a step; ended, it is not done again. Stopped inside it, it draws again; nothing has used the first.
2. **The room or a seat channel:** `channel.ensure` finds it again (§1.3); `channel.bring` of an agent already in it
   does nothing.
3. **A ballot row:** `record.add`, one write with its event, a step kept; not written twice.
4. **The opening post and each ballot post:** a post done again after a stop is found by `Channels::said_anew` and not
   said twice (`restarts.md:556-567`).
5. **A seat's turn:** asked by its word; after a stop it is found again, in hand or waiting, and the agent is not asked
   twice (`actions.rs:141-147`). A program that outlives the daemon is taken up where it is; `after_restart` and
   `restarts` say the rest, as for any turn.
6. **A miss asked again:** its own word, so asked once.
7. **The count:** pure, done again the same.
8. **A captain:** a turn like a seat's.
9. **The report and the inbox line:** a post found again; the line told `once`.

Each piece that changes a session adds its play to the simulation (`crates/api/tests/suite/simulated/`, as `argued`),
stopped at every place: no draw used twice, no ballot handed twice, no seat asked twice, no report said twice.

## 8. Carrying running councils across

- Each piece that changes what a session does is the next version of `std/council-session` (and of `std/council` where
  its params change), beside the one before, which stays registered while instances use it, as 1 and 2 are
  (`crates/behaviours/src/lib.rs:161-164`). A running instance keeps its version until somebody applies it with
  `take` (`behaviours.md:546-557`), so a session under way finishes as it began.
- **Version 3's tables are left alone.** A council still on 3 goes on writing `review-councils` and
  `review-council-seats`, open as they are. A council taken onto 4 writes `council-sessions` and `council-ballots` from
  its next session; its earlier rows stay where they were and are read there (carrying them in is §10).
- **Taken onto 4**, a council reads its params from 3: `mode` as `discussion`, the rest as they were. Taken onto the
  version of P3, `blind` is `true` where walls hold, no seat is a person and every agent seat may be in a kept channel;
  otherwise `false`, and the take says why. A take by somebody without `private:councils` is refused, saying so, and
  the council stays on 3.
- No journal migration step: the tables are a blueprint's; the new Rust is actions, a door's use and the client.
- Each version is raced against the one before on stand-ins whose answers are known (`behaviours.md:589-600`): every
  session's outcome the same, what is posted and where different by design.
- The API suite's `upgraded.rs` plays it with two councils of one project: one left on 3 mid-session, one taken onto
  4. The first ends on 3 and writes its rows to the old tables; the second writes to the new; neither reads the
  other's.

## 9. The pieces, in order

Each a card, each a test red before and green after.

| Piece | What | Touches | What it proves |
|---|---|---|---|
| P0 | Docs true: version 3's tables in `docs/councils.md` and `channels.md`; the decision entry (§11) as `proposed` | docs | the `decisions` gate; nothing else changes |
| P1 | One member, open: the room; seats asked in their ballot's thread there; one answer in the asking thread with seats folded; the add dialog offers any agent that can work there, a template offered; old seat members listed with Remove | `std/council` 4, `std/council-session` 4, client | API: the asking thread holds only the council's two lines; each seat's answer is in the room; raced against 3; `ui/scripts/council.mjs` |
| P2 | Ballots: the two private tables; a ballot written before asking; the answer read against the format, asked again once; the session's end without words; `api::handed` withholding by what a run's steps did | session, `api::handed` | API, as an agent with the usual scopes: refused the ballots table; finds no ballot in search; is told no `record.created` of one; reads the session's run without outputs and its instance with no answer; the owner reads all. A miss asked once more then no answer. A stop at each place. |
| P3 | Blind: first a spike, red, of a non-owner applier holding `channels:write`, `agents:write` and `private:councils` making a seat channel and bringing an agent in; then `channel.bring`, a seat channel per council and agent, the ballot posted by the conductor and answered there, the re-ask kept; walls required | `talk`/`agents` action, session, `api::handed`, client | agents and API suites: a seat reads neither another's channel nor its turns' words nor its turn events; the re-ask turn is the channel's; an agent with no wall is refused with the sentence; no inbox line; a run that asked in a seat channel is withheld from a non-member; simulation play |
| P4 | The procedure and formats: `procedure`, questions, `memory`, a score's `pass` and `least`; the two-question example | session, `blocks::council` | a procedure loaded live runs the next session; a ballot keeps its format; `counted`'s new cases |
| P5 | Discussion: `none`, `asked`, `always`; the room's thread on the vote | session | the vote's ballot carries the thread; an `asked` split is no discussion |
| P6 | Captain: `reporter`, `captain_sees`, `report` | session | count above the captain's words; the captain asked in a kept channel (blind); a failed captain leaves the bot's report |
| P7 | Rotation: `role:`, `among:`, `agent.draw`, `random` | `agents`, `deciding::picks`, session | seats of one session never draw the same agent; too few agents leaves a seat unanswered at once, never waiting; a draw is not used twice after a stop; two sessions drawn at once both proceed |

P1 to P4 in order; P5 to P7 in any order after P3 (P7's draw is needed only for `role:` and `among:`, which do not
exist before it). P1 alone is an open council and hides nothing that was shown before; `blind` is offered from P3.

## 10. Cut, each a later design

- **Councils that review cards**, the design that follows this one. It must settle: which principal a card's session
  runs as (the fleet's applier, later the conductor, or the council's own instance asked by an event) and so whose
  seat channels it uses and who holds `private:councils`; ballot rows found again when the stage calls a segment anew
  (only `emit` and `channel.post` look for what the same asking said, `restarts.md:556-567`); seats sharing the card's
  place, where one may leave a file for the next; every reason going back on the card (`sent`), which every seat reads
  with `board`, against `memory` and `report`; a segments row's own `rounds` beside the stage's cap
  (`crates/deciding/src/segments.rs:100-106`); a blind council on a factory with no walls; a segment taking hours
  inside a card's turn; matching by kind, priority and paths touched; a card's own `review` field.
- **Person seats in a blind council**, by a form of the ballots table (decision 0001 lets a person send one).
- **A fresh home per ballot**, for programs that keep notes in their home (`agents::kept::home_for` keyed by thread).
- **Calling seats off early** (`enough`) inside a procedure.
- **Limits:** sessions open at once, a council's own order of waiting ballots, a cap on cost.
- **Formats chosen by the seats**, or named by the asker (`@review (1-10)`).
- **The conductor starting and watching every blueprint's turns** (round 1's C10): the conductor tree's.
- **Carrying version 3's rows** of a council into `council-sessions` and `council-ballots`, once no council of the
  project is on 3.

## 11. The decision entry (draft, added as `proposed` in P0)

**A council is one member whose seats answer ballots apart, each in a channel kept to it.**

- *Decision:* a council answers once as itself in the channel that asked it. Who sits is drawn once a session. Each
  agent that sits is handed a ballot by the conductor in a channel kept to it and answers there by its turn's reply,
  checked against the ballot's format. Ballots are kept private, and what a run asked in a kept channel or wrote to a
  private table is read only by who reads those. Open seats, one open room, are a setting.
- *Alternatives that lost:* a hidden shared channel (seats read each other); seats as members answering in the asking
  thread (today; a slow seat reads a fast one); one conversation with a thread per seat (members read every thread);
  seats with no channel at all (`std/seat`'s way: their turns' words are read by any holder of `agents:read`); a kept
  room for open councils (no agent with no wall could sit); a vote route (a door and a scope for what the reply
  carries); rubrics and pools as tables (params and roles already say it); the draw inside `agent.task` (the seat
  channel must be known before the ask); the version 3 tables made private (councils still on 3 would lose them).
- *Relates to:* 0001 (a ballot is not a form; unchanged), 0016 (where seats work), 0024 (credits, §5), 0026 (a seat's
  own behaviour is its slot's blueprints; the council adds none in Rust), 0027 (a seat's turn gets what its slot
  grants, nothing more).

Glossary rows (council, seat, ballot, seat channel, room, procedure, question, blind, draw) are added by the piece that
first shows each word in the client or `mw help`, as the `glossary` gate requires.

## 12. Assumed, to check in the pieces

- **P3's spike:** that `channel.ensure` with `kept`, run as a non-owner applier holding `channels:write`, makes the
  seat channel with the applier in it (`talk/src/door.rs:248-270` reads so), and that an action over
  `Agents::reports_in` brings an agent in as that applier, who may write it. Red first; P3 is not cut as one card
  until it passes.
- That `api::handed` can read, for a run handed, each step's `channel`, `thread` and table from its decision without
  reading the database per step, so a list of runs costs no more than a few reads (P2); a measure in P2 says.
- That a reply said in a kept channel's thread as the agent (`post_answer`) needs nothing beyond the agent being a
  member brought in to answer (P3).
- That `agent.draw` can list who could take work there (`could_take`) without a turn to ask about (P7).
