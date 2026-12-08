# 0001: Anything can be changed: the factory is the person's to hack

## Date

2026-12-08

## In the owner's words

"Ensure maximum usability and modification: we want the user to feel like they can hack and change any part of their
software factory setup."

## What it means

Every part of how a factory works is the person's to read and change: who does what, what agents are told, how work
moves, how results are judged, what is recorded, and what the program's own parts do. Changing one takes no release
of the program, no restart, and no knowledge of its source. A change is made where the person already is (the
client, `mw`, a file of the project) and holds while the factory runs.

## How to tell

- Can a person change this while the factory runs, without a new build? If it is a constant in the code, it fails.
- Is it a setting (a row, mirrored as a file), a blueprint, a prompt or a part of the application project, which
  the person can open, change and take back?
- Is it shown where it acts, so a person can find it from what it does ("why did this card move?" leads to the rule)?
- Does a change survive an upgrade? A person's change is merged, never overwritten.
- Is it safe to try? A change can be taken back, and the Trash keeps what is removed.

## Where it shows now

- Settings are rows of a project's tables, mirrored as TOML files (`mw settings`).
- Behaviour is blueprints: the core in Rust, the rest JavaScript files a person can load and change while the daemon
  runs (`mw blueprint load`).
- What agents are told is declared prompts. The parts of the application are files of its application project,
  carried across upgrades by a three-way merge (`shaped`).
- Pipelines and their triggers are rows. Tables, views, automations and the board's rules are made in the client.
- Decisions 0013, 0014 and 0024, and the rule that who gets work and how results are scored are settings, never
  constants.

## Where it falls short

- The actions a blueprint can call are a fixed catalogue in Rust. A new kind of primitive takes a release. The owner
  holds this to be right for now: new workflows are made from the actions there are.
- The conductor's chat commands are the command line's own, and a project cannot add one.
- The nightly check of this repository is a line of a crontab, not a schedule the factory shows (card 1141).

## Earlier

Nothing yet.
