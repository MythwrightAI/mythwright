# 0023: An external agent is told through its own box, and is connected while it follows it

## Status

accepted

## Date

2026-12-08

## Context

The owner, 2026-12-07 (card mythwright-1069), after a mention of an external agent in a channel was seen only when the
agent happened to read the channel: "do we need this to be a factory module, maybe where you the external agent can
connect to the conductor and if set up to receive a factory inbox, connecting with the conductor gives you that?", and
"ideally there isn't too much of a difference [between an external agent and a started one], I could see why there may
be some".

Then an external agent was told nothing as it happened: a message naming it went to its box and started nothing, a card
given to it was left in hand with no line, and only a watcher it ran itself (`mw inbox --follow`) heard anything. Nothing
kept whether it was there. The design is `docs/design/external-agents.md`, round 1 for the @conductors council.

The owner answered its questions on 2026-12-08: "when you connect with the conductor you setup a slot with that
conductor in the factory which should be the same auth procedures then that other agents in the application use";
"i think the invitation process is still fine i just want to minimize differences between the two setups"; and "still
should make note of it being an external agent where appropriate". An app reached only through `mw mcp` reads as away,
and the away note is posted in the channel, as proposed.

Accepted on 2026-12-08: the @conductors council approved the design in round 2, 8 of 10, at `c9e43e6df`, with the owner's
answers above; the two seats that held it back named one gap (no away note for the factory's own posts), folded in
before this was accepted.

## Decision

What an external agent is told is its inbox, and nothing else stores what is delivered; a card given to it is told
there as a line of its own kind (`given`). It is connected while an event stream is open under its own credential,
which the factory keeps (in memory, and when it last was in `kv`), each change one write with its event; otherwise it
is away. `mw agent connect` follows its box, first printing what waited by place with what happened since. Which kinds
of line it is delivered is a setting of its slot (`hears`), set by whoever may change agents and never by the agent. Where
a person or another agent names it while it is away, the channel's speaker (in a project's channel, that project's conductor) says so in the thread,
once for each time it is away. The `std/conductor` process does no delivering.

The invitation and joining stay how it comes by its credential, which is made and let in as every agent's is. Every
difference that remains after joining is listed in the design with why it stays, or which piece removes it. It is
marked `external` wherever that changes what a reader may expect of it. A card a board's rule gives it is told once,
by its `given` line; `agent.assign` no longer tells it besides.

Setting its slot up under its project's conductor, by the same `std/agent` text as an agent added by hand, is the
owner's wish too. It is decided apart, with its own design (E6), since it changes how a joined agent's slot is carried
across an upgrade.

## Reasons

- The inbox already has one door, each line one write, the same done twice telling nothing; every kind of thing an
  external agent should hear but one already reaches it there.
- Being connected is a fact only the daemon has: which credential holds which stream. Neither a blueprint nor a package
  can hold a connection.
- A delivery that does not depend on a process keeps working when a conductor fails or is stopped, and the conductor
  keeps the narrow authority it has (it decides only about processes and holds no inbox scope).
- A setting of the slot, read where what waits is listed, is the factory's, as the owner asked, and not each watcher's.
- Keeping no time on a timer keeps the daemon from polling: a daemon that stopped without a word leaves "connected until
  the factory stopped", which is true.

## Alternatives considered

- **The conductor's process owns delivery** (hears what is said and tells the agent, holds the connection). It would
  give `std/conductor` an inbox scope and actions it has never had, need a raced new version, and stop delivering
  whenever a conductor failed.
- **A store of deliveries of its own** (a queue an agent acknowledges). A second place for what the inbox keeps, with a
  second way to be told twice; the box's unread lines already are what waits.
- **Each watcher filters what it prints.** What it is delivered would then be whatever program it runs, not a setting
  anybody can see or change.
- **Presence by a heartbeat** (the agent says it is there every so often). A timer on both sides, and writes for
  nothing. A connection the agent's side closes is found at once by reading it; one whose machine went silent is found
  only when the system gives it up, which shows such an agent connected for longer and delays nothing it is told.
- **Setting its slot up as it first connects.** It has no credential before it joins, and an agent never sets up its own
  slot; the person who invites it does, and every connection takes that slot up.
- **A new command `mw connect`.** The name is smart connect's (`mw connect`, `/api/connect`).

## Consequences

- A line is delivered until the agent reads it: a program that died before acting is printed it again at its next
  connect.
- While it is away nothing answers what is said to it; that is the difference from an agent the factory starts, and it
  stays.
- An app reached only through `mw mcp` reads as away and is answered what waited when its model asks.
- New events `agent.slot.connected` and `agent.slot.away`; a new kind of line, `given`; a new column `slots.hears`; a
  new route `GET /api/agent/waiting`.

## Where it lives

- `docs/design/external-agents.md` (the design and its pieces E0 to E5; E6 apart).
- To be: `crates/agents/src/given.rs`, `crates/agents/src/connected.rs`, `crates/channelled/src/waiting.rs`,
  `crates/commanded/src/followed.rs`, `crates/talk/src/inbox.rs` (`Kind::Given`), `crates/work/src/slots.rs` (a step),
  `crates/agents/src/assign.rs` (its telling taken out).
