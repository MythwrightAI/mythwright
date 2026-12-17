# 0005: The factory recovers on its own, through failures, upgrades and changes

## Date

2026-12-16

## In the owner's words

"Some of the most annoying things happen when the system just breaks and can't recover on its own. its a massive
bottleneck. sometimes its not errors. its also upgrades and updates to the system. making changes to how agents
behave shouldn't need a pr."

From an idea of database engineering the owner took up the same day: you can't scale when you're dead;
survivability limits scalability.

## What it means

Whatever happens to the factory, it comes back by itself and goes on with the work it held. Nobody has to step in,
clean up or start things again by hand. This holds for three kinds of event alike:
- a failure: a process killed, a machine restarted, a disk full, a service that stops answering;
- an upgrade: a new version of the program installed while agents are at work;
- a change: a setting, a blueprint or how agents behave, changed while work is in flight (0003).

What cannot be taken up again is said plainly, with what to do, and never left to be found later.

How long the factory takes to come back is a measured figure, held to a budget, as build time is. A start goes by the
work in hand and what waits, not by how much history the factory keeps, so it is the work in hand and what waits that
are kept bounded. History stays to be read (0002).

The factory is tested by breaking it, often and on purpose: stopped at every step, killed mid-write, upgraded mid-run.
A fault that only shows now and then is a fault.

## How to tell

- If the daemon is killed at any moment, does each piece of work go on after it starts again, or say plainly why it
  does not, with nothing done twice unseen and no person needed to clean up?
- Can the program be upgraded while agents are at work, and does nothing need to wait for a quiet factory?
- Does a change to how the factory or its agents behave take effect without a release, a pull request or a restart
  (0003, 0004)?
- How long does a start take with the most work this design can leave waiting? Is that measured, and within budget?
- What waits or is in hand grows as the factory works (waiting calls, receipts, turns in flight)? What keeps it
  bounded?
- Is there a play that breaks it at every step, run as part of the gate rather than once?

## Where it shows now

- The daemon takes up runs it finds mid-way when it starts again, and turns whose agent outlives it go on where they
  are (docs/working/restarts.md).
- `cargo xtask reinstall` installs and restarts a factory while stand-in agents work and a card's round is mid-way,
  and fails unless every turn is taken up.
- Every release is checked by upgrade plays: factories made by earlier versions are started by the new one and must
  finish every card.
- The runner's stop-anywhere plays stop a run at every step and start it again.
- Settings and blueprints change while the daemon runs (0003, 0004).

## Where it falls short

- How long a start takes is budgeted (`build-budget.toml`, `[start]`) and held by `cargo xtask reinstall`, but at one
  size of work in hand, only when somebody runs that play, and not as part of the gate.
- Stop-anywhere plays run when written and in the gate's suites, not continuously against the whole factory.
- A project's conductor that fails while the daemon is up is replaced only at the next start or when a project is
  made or removed, and a word the conductor could not say can be marked as told.
- A daemon started by another program (`mw serve`) runs on after that program is killed.

## Earlier

