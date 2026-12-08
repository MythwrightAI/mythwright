# 0002: Everything can be observed: past, present and future

## Date

2026-12-08

## In the owner's words

"Observability: we should be able to set up every step of the factory as an observable phenomenon, past, present,
future. Working a task for instance, by the end we should be able to see every change, event, ownership, comment,
etc. should be able to be observed."

## What it means

Every step the factory takes can be seen:
- **Past:** what happened, in order, and who did it.
- **Present:** what is under way now and where it stands.
- **Future:** what is waiting, scheduled or due next.

Take a card's work. By its end, a person can see:
- every change it made;
- every event it caused;
- who held it, and when that changed;
- every comment, review and verdict;
- every run, turn and step, with what each cost and printed.

Each is credited to whoever did it, with the door it came through (decision 0024).

## How to tell

- Is it an event? Everything that happens is one, and a row and its event are one write.
- Can a person find it from the thing it is about (the card, the table, the run) without knowing where it is
  stored?
- Is who did it said, and through what? A person, an agent, the conductor, a schedule or a rule.
- Is what is coming visible: a schedule, a timer, what waits on what, what a rule will do?
- Is anything slow or fallible measured, and can those measures be read over time?
- Is it kept long enough to be read later, and is what is removed said so, not lost silently?

## Where it shows now

- The journal: every event, described where it is emitted, with who may hear it.
- A card's history, the board's activity, a run's steps and logs (`mw runs`, `mw run`, `mw logs`), and the
  inbox.
- Pipelines that fill tables from what happened: Build times, Deployments, Merge trains, Rest rates and Checks in the
  mythwright project.
- Telemetry received from a project's own programs (OpenTelemetry, cards 951 and 1029 to 1122).
- Runs kept whole for 90 days and packed after (decision 0017). The timers that remain are listed in
  `docs/architecture.md`, *Being told, not looking*.

## Where it falls short

- An act asked through the conductor does not say so (card 1144). A scheduled pipeline run is credited to a person
  (card 1143).
- The future is the weakest of the three. There is no one place showing what is scheduled to run, what waits on
  what, and what a rule will do next.
- How this repository's own work is checked and landed is partly outside the factory: the landing scripts and the
  nightly's crontab line. It is shown on the page *How a change lands* and in the Checks table (card 1141).

## Earlier

Nothing yet.
