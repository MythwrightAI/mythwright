# 0037: An external agent may be the one talked to in a channel, and stays connected for a grace

## Status

proposed

## Date

2026-12-12

## Context

Decision 0023 made an external agent's inbox the one place it is told anything. It also made it connected exactly
while an event stream is open under its credential. The owner decided on 2026-12-12 (spec page @-topics-1329, cards
M2 and M3) that ArgoFab's interview becomes an open channel. There the person's own agent, run from their terminal,
is the one they talk to.

Two things stood in the way. What a person says naming nobody reached only an agent the factory starts. And an agent
that waits a while, thinks and waits again (`agent connect --wait`) read as away between its waits, and drew the away
note there.

This extends 0023 and replaces none of it. Its inbox stays the only way it is told, and no heartbeat is added.

## Decision

A person's message naming nobody goes into an external agent's box, as a `named` line why `heard`, where it is the
one talked to. That is the agent that spoke last in the thread, or the channel's one listening agent. An external
agent is listened through only where no agent the factory starts listens in that channel. One named there is brought
in only to answer, and does not listen.

An external agent stays connected for a grace after its last stream closes, 10 s unless its slot's `grace` says (an
hour at most). It is said away only if none opens again within it, and `left` is when its last stream closed. A
message said within the grace gets no away note.

`agent connect --wait <seconds>` connects for at most that long. It prints what waited, else the first line told,
and ends either way. The MCP door runs it up to 110 seconds.

## Reasons

- The person talks to their own agent as they would to a factory-started one: naming it every time is not a conversation.
- Precedence for started agents keeps every channel that has a fleet's architect as it was. An external agent
  somebody brought in to read along does not make the architect one of two, which would answer nobody.
- A grace is the least that stops connected and away flapping between waits. It is one write when it really ends,
  and the timer is a single wait on the journal's clock, not polling.
- A grace that is a setting of the slot lets a person give a slow program more time, or none (`0s`).
- A bounded wait is the one form of `connect` a coding agent's command limit and the MCP door can run.

## Alternatives considered

- **Every listening member, external or not, chosen among alike.** Channels where somebody brought an external agent in
  beside the architect would answer nothing that names nobody, with no word of why.
- **A flag of the channel naming its listening agent.** A new column and door for what the member row already says.
- **A grace as a constant.** A program that thinks longer could not be given more time without a release.
- **The agent says it is still there on a timer.** Turned down in 0023: writes for nothing, on both sides.

## Consequences

- An external agent may read as connected for up to its grace after it has gone. A daemon that crashes within a grace
  leaves it as 0023 says of a crash.
- A stop in order says an agent within its grace away, as having left when its stream closed.
- Stopping an external agent ends its grace at once: it cannot come back without a new invitation.
- `agent.slot.closed`, kept nowhere, says when a last stream closed and when its grace ends.

## Where it lives

`crates/agents/src/heard.rs` and `external.rs` (`tell_heard`), `connected.rs` (the grace), `grace.rs`, `away.rs`;
`crates/slotted/src/external.rs` (`GRACE`); `crates/commanded/src/followed.rs` (`wait`);
`crates/manual/src/offered.rs` (`DOOR_WAITS_AT_MOST`); `docs/working/agents.md`, *External agents*. Played by the API
suite's `listened.rs` and `presence.rs`, and the CLI suite's `waited.rs` and `mcp.rs`.
