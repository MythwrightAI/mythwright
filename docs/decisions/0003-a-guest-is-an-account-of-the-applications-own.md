# 0003: A guest is an account of the application's own, reached through the owner's own way in

## Status

accepted

## Date

2026-12-05

## Context

The owner, answering @design's first round on forms: "if a user wants to build their own infrastructure for letting
a guest access their factory, they should be allowed to do that". `docs/design/forms.md` §11.

## Decision

A guest is an account of the factory whose role is `guest`, holding only its own look and time, and what is shared
with it by name (a form whose senders name it). It is reached through whatever proxy, tunnel or network the owner
runs; nothing of the paid services is needed. It is built after forms can be sent (cards G1 to G3).

## Reasons

What a factory lets in is its owner's to decide, on their own machine, and a free installation talks to nothing of
ours.

## Alternatives considered

- **Hosting guests in the services alone.** It would make a guest of a free installation impossible, and the
  services something a free installation depends on.

## Consequences

A factory told it is reached from outside (`--reached-at`) proves the owner's link by the data folder alone, sets its
cookie `Secure`, and keeps the routes of agents, devices and the command line to its own address.

## Where it lives

`docs/design/forms.md` §11; to be built in `crates/people` and `crates/api` (G1 to G3).
