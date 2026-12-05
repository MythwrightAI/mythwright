# 0002: Who may send a form is kept on the view, and on a private table it opens writing only

## Status

accepted

## Date

2026-12-05

## Context

A person already writes every table but a private one (`MEMBER_SCOPES` hold `records`), so on a table that is not
private a form restricts nothing. On a private table, the point of a form is that people who may not read it can add
a row to it. See `0001` and `docs/design/forms.md` §0 and §3.

## Decision

A form's `senders` (every member, a person, or a group) are kept on its view and changed by a verb of their own, by
somebody in a session who may change the table, who is kept as its granter. A sender is a person in a session: no
key, agent, device or caller. On a private table, being admitted opens writing a row through the form, never reading
the table. Each send writes only the fields the form asks, and the grant lapses when its granter may no longer change
the table.

## Reasons

A scope can be given only by an admin, and would admit every form at once; a list on the view is granted by whoever
may change the table, form by form. A key's actor is its maker, so a key, however narrowed, would send as its maker
could: sessions alone are told apart from it.

## Alternatives considered

- **A `form:` scope.** Two grant systems, and nobody but an admin could hold or give it.
- **Reading through `may_change`.** A sender would have to be able to read the table, which is what a private table
  is kept from.

## Consequences

Every refusal a sender meets, for a project, table or form that is not there, a form not shared, not theirs to send
or broken, or a grant that lapsed, is one sentence and one status, so a sender learns nothing of a table they may
not read. An answer to a field the form does not ask is refused, and nothing is written.

## Where it lives

`crates/forms` (`send`, `senders`, the one sentence), `crates/api/src/routes/forms.rs`, the API suite's `forms.rs`.
