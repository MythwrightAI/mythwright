# 0045: An external agent is there by an open stream, or by work

## Status

accepted

## Date

2026-12-14

## Context

[0023](0023-an-external-agent-is-told-through-its-box-and-connected-while-it-follows-it.md) made an external agent
connected while an event stream is open under its own credential, and away otherwise.
[0039](0039-an-external-agent-may-be-talked-to-and-stays-connected-for-a-grace.md) added a grace after the last
stream closes. Both still hold.

An agent that works only through `mw` commands opens no stream. It read as away however busy it was. On 2026-12-14
the owner showed an agent posting, commenting and moving cards while the conductor said it "is away (last connected
2 days ago)". An application built on the factory read it "(inactive)" while it drafted its next question.

The owner, 2026-12-14 (card mythwright-1490): "Please ensure its fixed on mythwright's end."

## Decision

Presence has a third state beside connected and away: **working**. Any request made under an external agent's own
credential says it is working, at once, where it is neither connected nor working already. The event stream itself
is not such a request: opening it is being connected.

It reads as working until the factory's `agent.active_for` has gone by with no request, 15 minutes unless said. That
is a setting, said by whoever may change agents and never by an external agent, `0s` turning working off.

Working is kept as connected is: one write for each change of state, its `kv` row with `agent.slot.working` or
`agent.slot.away` (with `worked`), and never one for each request. Connected stands over working. A last stream that
closes leaves it working, not away, where it asked anything after that stream closed. What it asked while connected
counts for nothing then, so a follower that is killed is away once its grace runs out, as before.

Working is shown wherever connected and away are: the API's agent row, `mw agent list`, the members list and the
inbox's mark. Nothing that waits on away is said of a working agent: the conductor's away note is not.

## Reasons

- What the owner saw was the factory saying something untrue of an agent plainly at work.
- Every request already passes through the one place that finds who asks; counting it there asks only memory.
- A state change is rare, a request is not: writing at the change keeps the journal as quiet as 0023 left it.
- The time is a setting, as the grace is, so a factory whose agents think for longer says so without a change of code.

## Alternatives considered

- **Have every agent hold a stream open.** That is the agent's program's to do, and the owner asked for the fix on
  the factory's side; an app with no terminal cannot hold one.
- **Write a row for each request** (a last-seen time). The journal would grow with every command an agent runs.
- **A heartbeat the agent sends.** Rejected in 0023 for the same reasons: a timer on both sides and writes for
  nothing.
- **Count the event stream as work too.** An agent that only follows would read as working for a quarter of an hour
  after it went, which says less than away does.

## Consequences

- An agent whose program dies reads as working until `agent.active_for` goes by, not away within its grace, where it
  asked anything with no stream open since.
- An app reached only through `mw mcp` reads as working while it asks, where 0023 said it read as away.
- A person naming a working agent is told nothing in the thread; the line in its box is all, as for a connected one.
- One task for each working agent waits on the journal's clock for its last request to grow old: a row of
  *Being told, not looking* in `docs/architecture.md`.
- New events `agent.slot.working` and `agent.active_for.set`; `agent.slot.away` says `worked`; new `kv` names
  `agent.worked` (forgotten by a copy and with the agent) and `agent.settings` (kept by a copy).
- A new route `GET`/`PUT /api/agents/presence/active-for` and a command `mw agent active-for`.

## Where it lives

- `crates/agents/src/connected.rs` (the count and its writes), `crates/agents/src/activefor.rs` (the setting),
  `crates/agents/src/away.rs` (the note), `crates/slotted/src/external.rs` (`Standing`, `ACTIVE_FOR`, the note's
  words).
- `crates/api/src/state.rs` (`who` counts a request; `who_as_is` does not, for the stream),
  `crates/api/src/routes/activefor.rs`.
- `ui/src/external.ts`, `ui/src/direct.ts`, `ui/src/views/participants.tsx`.
- Tests: the API suite's `working.rs` and `awaynote.rs`; the client's `external.test.ts` and `direct.test.ts`.
