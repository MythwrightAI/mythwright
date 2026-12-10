# 0029: An agent may say something for a person, under a grant they give; it is the agent's act, shown as for them

## Status

accepted

## Date

2026-12-09

## Context

On 2026-12-08 the owner wrote on card 1192: "I think agents can act on behalf of the person, it just needs to be
logged in such a way", and "claude is explicitly given my authority to do xyz", made known in the channel. It was
found when the @design council could not hear an agent that worked for the owner: a council hears a person, or an
agent it lists among its askers (card 1193, `behaviours/std/council.js`).

The rule until then was that an agent never acts on behalf of a person (`docs/approvals.md`), and decision
[0024](0024-what-is-asked-through-the-conductor-is-the-askers-what-runs-unasked-is-the-conductors.md) said it again in
its third line: "An agent never acts as a person, and a person is never credited with an agent's act". Decision
[0012](0012-who-may-open-a-project.md) rests on the same rule: what an agent opens is its own. An approval
(`docs/approvals.md`) lends a person's authority to one change, once.

The design (`docs/design/grants.md` on its review branch, round 3) was approved by the @design council 10 of 10. The
owner accepted this decision as drafted on 2026-12-09, and said there that how long a grant lasts is the giver's to
choose, never ending among the choices, with seven days when nothing is said, and that no ceiling such as ninety days
is to exist. Deciding asks under a grant was left for a later design.

This decision **refines** 0024's third line, which stays accepted with every other line of 0024: an agent still never
acts *as* a person, and a person is still never credited with an agent's act. An agent may now act *for* a person,
and that is said both ways wherever the act is read.

## Decision

- A person may give an agent a **grant**: leave to post words in one channel, addressed to one member of it (a
  council, a person or an agent there), for them, for as long as the giver says (seven days unless said, any length,
  or no end), for a number of uses if said, or until a card or a record reaches a value.
- The request the agent makes under it is the agent's own: its credential, its scopes and what it opens, unchanged.
  It carries a **voucher**, a request extension of its own type that only the message route reads. The voucher is
  never a field of the principal, so nothing that clones, keeps or serializes a principal carries it.
- The giver's authority is asked at that moment, at rest: whether the giver may write in that channel now.
- The message is the agent's: its author and its event's actor are the agent. Beside them the message and its event
  say whom it is for (`for`), under which grant (`grant`), and whom it addresses (`naming`), written only by that one
  route. It is shown with the person first, "Ada · through claude-code".
- A grant is given only by a person in their own session, and withdrawn by them or by whoever manages the factory.
  Every grant given, withdrawn, ended and used is an event.

## Reasons

- It is what the owner asked for: an agent given a person's leave to do one thing, logged so that anybody reading it
  sees both who did it and for whom.
- Keeping the act the agent's keeps every check that reads who someone is (the counted readers of `PrincipalKind::User`,
  the actor's words, `author_kind`) as it was: under a grant each still sees the agent, and none had to change.
- The voucher kept off the principal cannot outlive its request: what the bot hears, what an instance keeps and what
  the daemon asks of itself never see it.
- One act, in one channel, addressed to one member, ends where it is given: a grant cannot reach anything else.

## Alternatives considered

- **The agent made the person** (round 1). Every check would see the person, and anything the agent did under it
  would be credited to them: it fails open.
- **The voucher on the principal** (round 2). A principal is cloned into what the bot hears, into what the daemon asks
  of its own routes and into what an instance keeps, so the voucher would have outlived the request it was for.
- **A new kind of actor** for "an agent for a person". Every reader of an actor's kind would have to learn it.
- **Keep the rule, and list agents per place** (card 1193's `askers`). It stays for councils, but it says what an
  agent may ask for itself, and never for whom.

## Consequences

- A message may now be the agent's act for a person. Whatever reads a message's author still reads the agent;
  whatever wants the person reads `for`. `std/council` 5 hears a message with `for` that names it alone as that
  person's ask, through the agent.
- A grant lasts as its giver says, never ending if they say so: nothing in the factory caps it. Whoever gives it, and
  whoever manages the factory, withdraws it.
- An agent under a grant still says only where it is itself a member (decision 0012), and reads nothing it could not
  read itself.
- Deciding asks under a grant, and grants for any other act, are designs of their own.

## Where it lives

- `crates/people/src/granted.rs` (the grants and their uses, the voucher), `crates/people/src/events.rs`.
- `crates/api/src/granted.rs` (the layer), `crates/api/src/routes/granted.rs` (the routes),
  `crates/channelled/src/channels.rs` (the message route's opt-in).
- `crates/talk/src/channels.rs` and `said.rs` (the message's `for`, `grant`, and the event's `naming`).
- `behaviours/std/council.js` (version 5).
- `mw grant`, and `--grant` on `mw post` (`crates/commanded/src/granted.rs`); the client's Settings › Grants.
- `docs/approvals.md`, `docs/working/security.md`; the API suite's `granted.rs`.
