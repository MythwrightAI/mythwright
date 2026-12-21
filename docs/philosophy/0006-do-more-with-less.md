# 0006: Do more with less: scale up before scaling out

## Date

2026-12-16

## In the owner's words

The owner, taking up a view of scale from database engineering on 2026-12-16 ("I like these ideas. can we add them to our list of
philosophies on the application?"): scale is handling more load on the same machine, before adding machines.

## What it means

The factory gets the most out of one machine before it asks for more. Work is batched at every boundary: many calls
in one write, many messages in one hand-off, never one write or one process per small thing. Work on the same thing
takes turns in one line rather than contending for it. Only then is work spread across machines, split by what it is
about, so that each thing has one home.

Spreading a fragile or wasteful node across many machines multiplies the problem. A factory that is efficient and
recovers on its own (0005) is what is worth spreading.

## How to tell

- What does one unit of work cost: writes, processes started, bytes kept? Could it be done in a batch?
- Is a hot thing (one card, one key, one table) worked in one line, or do many workers fight over it?
- Before a design adds a machine or a process, has it measured what one does, and why it is not enough?
- When work is spread, does each thing have one home, so that nothing is split or decided in two places?

## Where it shows now

- A merge train gathers cards and checks them together before landing.
- A row and the event that says it was written are one write (`Journal::write`); commits may be gathered.
- What a card costs the daemon is measured and held to `build-budget.toml`, and `cargo xtask rate` carries cards at a
  sustained rate to find what each step costs.

## Where it falls short

- Many operations start the git program once each.
- Functions are designed to hand services a batch or a job, not one message, but are not built.
- Several daemons splitting work by key do not exist yet.

## Earlier

