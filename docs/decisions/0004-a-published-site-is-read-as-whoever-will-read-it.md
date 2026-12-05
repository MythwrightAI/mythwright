# 0004: A published site is read as whoever will read it

## Status

proposed

## Date

2026-12-05

## Context

A site is published from a project's design, and what it draws (records,
topics, pictures, the pages run among a topic's words) could be read as
nobody in particular or as the person who publishes it. Card 911 settled
it; card 910's sites design records it here.

## Decision

What a published site draws is read as `Principal::public()`, which holds
what any member reads and nothing kept private, and also as its
publisher, so that nobody publishes what they may not read themselves.
What the publisher may read and the public may not is left out and named
in the answer's `left_out`.

## Reasons

A site is read by people the factory does not know, so what it shows is
what anybody may read; and a publisher who could publish what they cannot
read would get round every private table and folder.

## Alternatives considered

- **Read as the publisher alone.** A private table they may read would be
  published to everybody.
- **Read as nobody in particular alone.** A publisher kept from a page
  could still publish it.

## Consequences

A private section of a page (free-nesting's B10) is never published until
per-row reading lands. Every new thing a site draws is read through the
same two principals.

## Where it lives

`crates/served/src/sites.rs` (`published_body`, `left_out`),
`crates/kernel/src/principal.rs` (`Principal::public`),
`docs/working/security.md`.
