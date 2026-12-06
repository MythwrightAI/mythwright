# 0012: Who may open a project is said by membership, of a workspace and of a project

## Status

accepted

## Date

2026-12-05

## Context

Until now every account but the owner was a `member` holding the same scopes, which name no project, and a workspace
let nobody in and kept nobody out. An agent's scopes stayed factory-wide whatever project it worked in.

The owner, 2026-12-04 (card 934): "we can have project scoped members. so instead of inviting somebody to a workspace
or rather we invite to workspace but they can only open certain spaces". Permissions are as granular as possible and
never lowered for convenience. On 2026-12-05, of the Environments page: everyone in the project gets the everyday
operations, and the guarded ones stay granular. The design was approved by the @design council in its third round, 6
of 10.

## Decision

Who opens a project is kept in two tables of the factory's, each change one write with its event, said as withdrawn:

- `project_members`: who is named on a project;
- `workspace_members`: who is a member of a workspace, with a reach, `whole` (every project of it that is open to it,
  and the workspace's own channels and pages) or `named` (only the projects they are named on, and the workspace's
  own).

A member is a person, an agent or a group, and a row naming somebody directly decides their reach over a group's. A
project may be closed to its workspace, which keeps out everybody not named on it. The owner opens every project by
role. Membership gives nobody a scope: what one may do in a project they open is what their scopes say, as before.
Whoever manages the factory (`admin`) says who is a member of what; it is no boundary, since they may name
themselves, and every change is an event that says who made it.

Whatever does not open a project finds nothing of it: every refusal answers as for something not there.

Everything there is at the upgrade opens what it did: every account and every slot is `whole` in every workspace, and
everything is open. What is made after is given its rows in the write that makes it: a project's maker is named on
it; a workspace's maker is `whole` in it, with everybody `whole` somewhere while the factory says so; a slot is named
on its project and `whole` in every workspace; an account invited with nothing said is `whole` in every workspace.

## Reasons

- It is what the owner asked for: invited to a workspace, somebody opens only the projects they are given.
- It keeps one person out without closing a project to everybody else: a `named` member is kept out of an open
  project, and the rest of the workspace is not.
- It never lowers a permission: scopes stay what they were, and opening a project is asked beside them.
- Kept in memory and changed one write at a time, as groups are, each read asks it without a query, and an open
  stream asks again whenever it changes.

## Alternatives considered

- **Workspaces as the only boundary.** One person kept out of one project would take a workspace of its own for every
  set of people, and the workspace would stop being the grouping its projects belong in.
- **Scopes per project (`records:read@shop`).** Every scope of every person, key and agent multiplied by the projects,
  and every check rewritten; opening a project is one question beside the scopes, not a copy of them.
- **A fleet's turn asked as whoever set its card going** (the council's third round, opus-2's option (a)), so that
  what a `named` member sets going on a board is worked within what they open. Not taken: the owner's standing rule is
  that an agent never acts on behalf of a person. Its work is credited to it, and an approved escalation runs as the
  agent with a grant of one change that names who approved it. Instead, naming a member on a project, or inviting one
  to it, is refused while an agent of its fleet opens what they do not, and so is widening such an agent; the refusal
  names the agents and how each is narrowed to its own project.
- **Closing projects to keep one person out.** It keeps everybody else out with them; the first round relied on it,
  and the council refused it.

## Consequences

- Every door that hands out something of a project asks whether whoever asks opens it, and answers as for something
  not there where they do not; a route that hands out rows is held to that by a test that classifies every route.
- Moving a project to another workspace, and removing a workspace into another, change who opens what, and so take
  `admin`, and say who gains and loses each project.
- An agent opens its own project and what it is named on, never its maker's; asking one takes opening what it opens.
- An agent of no project is `whole` in every workspace, so only whoever opens every project makes one or moves one
  out of its project (opus-2's and fable-2's case of a project-less slot made by a member who opens less).
- An account made before invitations said where is `whole` everywhere, so that nothing made later opens less than it
  would have.

- What is told goes by the same: an event by its project, a page's by its place (which page events say), and one a
  process said by that process's project. Two kinds are told only to whoever opens every project, failing closed toward
  telling less: an event of the factory's own place that says no place (any said before this decision), since nothing
  keeps the pages' places in memory to read as an event is handed over; and an event a process said that is neither in
  hand nor remembered, but by a conductor's handlers, which wait to read it. A member who opens less than everything
  misses only such history; one who misses something they should see is a card of its own.
- A device opens what whoever linked it opens, read at each request; one linked before that was kept, what the owner
  does.

## Where it lives

- `crates/people/src/membered.rs`: the tables, the memory, who opens what, and the upgrade's step (`membered.upgrade`).
- `crates/workspaces/src/members.rs` and `crates/workspaces/src/lib.rs`: what placing and making give and say.
- `crates/people/src/identity.rs`: an account and its rows in one write; `crates/agents/src/ensured.rs`: a slot's.
- `crates/api/src/routes/members.rs`: the routes, `docs/api/routes.md`.
- The suites: `people` (`members.rs`), `studio` (`members.rs`), `api` (`members.rs`, `upgraded.rs`).
