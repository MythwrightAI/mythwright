# 0043: Mythwright is the only authority; every other layer acts with a key it grants

## Status

accepted

## Date

2026-12-13

## Context

Mythwright is now one layer among several (decision 0041). A drawing kit, compute engines, applications built on
the runtime and a client rebuilt on the kit sit beside it, each in a repository of its own. Hosted services, sold
apart, will speak to factories too.

Security across those layers was being fixed as it was noticed, one repository at a time. On 2026-12-13 an
application on the runtime was found calling the factory with the person's own saved session. Every call it made
could do everything the person could, and the record could not tell its acts from theirs.

The owner was offered three things together: one authority, a security section in each repository's guide for
agents, and a security review before each release. Their word, 2026-12-13: "hmm i think I agree".

## Decision

- **Mythwright is the only authority.** It alone decides who may do what to which resource: its accounts, groups,
  scopes, membership, grants and keys (`docs/working/security.md`). No other layer keeps rules of its own about that.
- **Every other layer acts with a key Mythwright grants, or holds nothing.** What each kind of layer may hold:
  - **A drawing kit, or a compute layer: nothing.** It knows no factory, holds no credential, and is handed only the
    data it draws or computes.
  - **An app on the runtime: one key**, with only the scopes it needs, granted once by a person and revocable by
    them. It is named in the record, so every event it causes says which app it was. Never the person's session.
  - **A client served from the factory's own origin: the person's session**, held as today's client holds it, with
    the key its page keeps (*HTTP and the client* in security.md).
  - **An embedded component: nothing of the session.** It runs in a frame of no origin, and is handed by messages
    only the abilities its host gives it.
- **Each repository says so in its guide for agents.** A *Security* section in its `AGENTS.md` says what it exposes,
  what it may hold under this entry, and the gate or check that guards it.
- **Each release is reviewed for security** against the checklist in security.md, *Across the layers*, before its
  version is tagged.

## Reasons

- One place that decides is one place to audit, revoke and observe (philosophy 0002). Authority copied into several
  layers drifts apart, and its gaps are found by accident, as decision 0027 found for programs the factory starts.
- A key granted to an app holds less than the person, is taken back without signing the person out, and names
  itself in every event. A session read from a file is all of the person, and unseen.
- Permissions are kept as granular as possible (the owner, 2026-12-04). A layer that holds nothing cannot leak it,
  and the kit and the engines are used by people who never run a factory.

## Alternatives considered

- **Each layer keeps its own rules, fixed as gaps are found.** Lost: it is how an app came to hold the person's
  whole session, and nothing said what any layer was allowed to hold.
- **An app uses the person's session, since it runs on their machine for them.** Lost: it gives the app everything,
  revoking it signs the person out, and the record shows the app's acts as the person's own.
- **A second authority in an app or the hosted services, kept in step with Mythwright's.** Lost: two places that
  decide must agree for ever, and a free installation reaches no hosted service. A service that vouches for people
  does so as an issuer the owner names (decision 0038), and Mythwright still decides what they may do.
- **A security review only when something is found.** Lost for the same reason as the first.

## Consequences

- An app that reads the person's session today moves to a key of its own. Until it does, it is a known gap, queued
  in its repository and named in its *Security* section.
- Today a person makes an app's key by hand (`mw key <name> --scope ...`) and hands it over as a file. An app asking
  for one, with the person approving each scope it asks, is still to be specified as a card.
- A kit or an engine never reaches the factory itself. What needs the factory goes through the app or client using
  it, with that app's key or that client's session.
- A native helper over loopback holds no authority either. It answers only its own host and origin, and asks for a
  credential its starter handed it.
- Every release costs the checklist's reading. An item found holds the release until it is fixed, or written down as
  a known gap with where it is queued.

## Where it lives

- `docs/working/security.md`, *Across the layers*: what each kind of layer is exposed to, untrusted files, helpers
  over loopback, embedded components and the release checklist.
- What a key is today: `people::keys`, `kernel::principal`, `Principal::key`, and `source.actor` naming `key:<id>`.
- The client's policy (`served::client::CLIENT_POLICY`), the request guard (`served::guard`), and the frame protocol
  in `docs/working/visuals.md`.
- Each other repository's `AGENTS.md`, *Security*.
