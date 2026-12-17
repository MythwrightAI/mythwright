# 0048: A project's work is stopped by the runner, cut or let finish as the person chooses

## Status

accepted

## Date

2026-12-16

## Context

A person at work in an application wants its project's background work to stop, for the machine's sake, and to go on
later from where it was. The daemon stays up throughout, since the graph is changed and followed while work is stopped.

Before this, a stage, a pipeline or an agent was paused alone, or the whole daemon was stopped. The owner's words: "it
should just stop everything in its tracks where possible ... show a confirmation message". The next day: the confirmation
offers two choices, "terminate all processes" or "safe stop (let agents finish their last task)".

A hold is not a restart: a restart leaves programs running and lasts seconds, and a hold may end them and last a night.
It rests on what a restart does all the same: a project's conductor is halted alone, and started again on what it left.

## Decision

**One state, held by the runner, for one project or for everything.** It is a row of the project's own journal,
written with its event in one write: who, since when, until when, which choice, and how far it has come. A hold of
everything is each project's hold, pressed together. Every door (an app's control, the client, `mw work`, the API, a
blueprint) sets the same row.

**Three settings.** *On*: works freely. *Quiet*: fewer things at once, at low priority, and no heavy work begun.
*Stopped*: nothing new begins, and what is in hand is cut or let finish, as the person chose.

**Stop asks first.** The project says in plain words what is at work: agents' turns, steps' commands, services, and what
may not be cut. The person chooses **terminate** or **safe stop**, or cancels. Where nothing is at work, it is not asked.

**From the first moment nothing new begins**, whichever was chosen. The gate is the project's conductor's, checked before
a handler's run, before a poll reads, before a run is asked what comes next, before a step begins or is tried again, and
before a turn that work asked for begins. An apply nobody pressed is owed, and done as the project goes on.

| | Stopping, in this order | A daemon that starts finds it here |
|---|---|---|
| 1 | The row says `stopping`, with its event | Goes on from 4 |
| 2 | Each blueprint's `held` is done, ten seconds for all | Passed over |
| 3 | *Terminate*: what may not be cut finishes. *Safe*: everything in hand finishes | Nothing of it is at work |
| 4 | The conductor is halted | It was never started |
| 5 | *Terminate*: each program and turn is marked, then asked to stop, then forced | Ends what is left |
| 6 | The project's services are stopped, where its setting says so | Stops what is left |
| 7 | The row says `stopped`, with what was ended | Leaves it stopped |

| | Starting, in this order | A daemon that starts finds it here |
|---|---|---|
| 8 | The row says `going on` | Goes on from 9 |
| 9 | The conductor starts, and takes each step up as a restart does | As any start |
| 10 | Services are started, and turns cut are begun again | Those not yet begun |
| 11 | `goes_on` is done; the row is taken away | Passes over those begun |

**What may not be cut goes by the action's own word**: a merge, a push, a publication, a deploy, a migration, and a step
that says `finish: true`. Under terminate it finishes first, and the confirmation names it. Everything else is cut. A
step whose program was cut is done again from its start; a turn cut is begun again in its conversation, told it was cut.

**Pressed again.** Start while it is stopping waits for what may not be cut, then starts: nothing more is cut. Terminate
pressed over a safe stop cuts now. A person's stop sets `until` over a clock's, and a clock's never over a person's.

**What is never stopped**: what a person asks an agent themself, messages arriving, saving and versions, the board, pages
and the API, and a site the daemon serves.

**Time stands still while it is held.** The time a project's work is held is kept in its journal, and is not counted
against a step's limit or a wait.

**Quiet** is set by a person, or by an application while it is in use, and goes back to On some minutes after the last
ask. An application's key may ask for Quiet and no more: stopping and starting are a person's.

**What each choice does is settings** (philosophy 0004): what a stop does to services, how many things Quiet lets run at
once, how low its priority is, what work is heavy, and how long an application's ask lasts. They are `std/pause`'s
parameters, which a press begins, and a factory may change.

**Scopes.** `projects:stop`, `projects:start` and `projects:quiet`, each held by its name alone, never by holding
`projects`.

## Reasons

- A stop that must be sure is the runtime's (0041). When to stop has a wait in it, which is a blueprint (0044).
- There is one way to take work up, played at every place: a restart's. A second one for a stop would be proved again.
- The owner asked that a stop end what runs at once where it can, and that a person may choose to let agents finish.

## Alternatives considered

- **Each blueprint pauses itself on an event.** Lost: anything that misses the event goes on.
- **A first stop that cuts nothing, and cutting later.** Lost to the owner's word: a stop ends what runs, where possible.
- **Freezing the programs where they are.** Lost: it gives back no memory, and a program frozen a night finds its
  connections gone.
- **A second daemon for the project.** Lost: the graph, board and pages would stop with it.
- **Moving each kept time on by the hold's length at Start.** Lost: a time moved twice, or not at all, after a restart in
  between. The held time is kept instead, and subtracted where a limit is counted.

## Consequences

- A project from before each had a journal of its own has no conductor to hold: Stop refuses and names `mw apart`.
- A long step that may not be cut keeps its project `stopping` until it ends, and the project says what it waits for.
- A project says wherever it is shown that it is stopped, by whom, until when, and what waits.
- An agent from outside the factory may still be at work, and is said to be.

## Where it lives

`runner::holding` (the row, the gate, the moments), `runner::heldtime` (the time held), `runner::quieted` (Quiet),
`runner::set` (`standing::HELD`), `behaviour::ActionSpec::finishes`, `agents::projectheld`, `hosting::holding` and
`hosting::quieted`, `conducting::stopping` and `conducting::quieting` (the doors and the actions),
`behaviours/std/pause.js`, `GET` and `POST /api/work`, `mw work`, the client's `views/stopwork.tsx`. The runner's
`plays/held.rs` and `plays/choices.rs`, and the API suite's `heldwork.rs`.

Not built yet: Quiet's "fewer things at once" (how many turns and steps of a project at once), agents' programs run
low while Quiet, a stop waiting for git of the repository to come to its end, and a person asked after two minutes
whether to wait on for what may not be cut.
