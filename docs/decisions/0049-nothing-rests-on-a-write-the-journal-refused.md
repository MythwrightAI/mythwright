# 0049: Nothing rests on a write the journal refused: it is asked again until it is kept, or said not to be

## Status

accepted

## Date

2026-12-15

## Context

The runner writes that a step begins, what came of it and how its run ended, and a restart goes by those rows. Where
the database refused one of them while the journal stayed open (a full disk, a busy file), the runner went on as if it
had been kept. Tests that refuse one commit showed what followed (card 1554):

- An action that is not safe to do twice was done twice, after a restart that found no record of the first.
- A run was told of as ended with a step that read as under way, or read as under way for good.

A wait kept where it listens from in memory for a moment, and a restart in that moment lost the event (card 1567).

## Decision

- **Nothing is begun that is not written down first.** Refused, that a step begins is asked again a few times over
  three seconds. Then its run fails, having done nothing of it, and says why.
- **The write is tried again, and never the action.** What came of a step is asked for ten minutes. Then its run fails
  and says why, and the step is not done again.
- **How a run ended is asked for as long as the daemon runs**, a minute apart at most, and nobody is told before it is
  kept.
- **A run that fails so fails whatever its blueprint lets fail.** The step's record goes with the run's ending.
- **A journal that has shut is not one that refuses.** It never answers, and whoever asked waits for the daemon to end.
- **Where a wait listens from, and when it began, are in its first write.** Every wait of an answer has that write
  before any step of the answer acts.

## Reasons

- What a restart goes by has to be true before anything is done on the strength of it.
- What came of an action may be an hour's work, and is nowhere else. It is worth more patience than an intent is.
- A record refused for what is in it is refused for ever. Its run has to say so in the end, not stand still.

## Alternatives considered

- **Ask for ever, whatever was refused.** Lost: a step would stand still with nothing said of why.
- **Give up at once, and fail the run.** Lost: a moment's busy file would fail work that had gone well.
- **Look for what the first write kept before the second.** Lost: a refused commit is rolled back, so there is nothing
  to find, and every second write would cost a reading.
- **Show the blueprint the failure, as it is shown any other.** Lost: it decides what is next from rows, and what it
  would decide from is what could not be kept.

## Consequences

- A run that waits so reads as running. It says what it waits for and why, wherever a person looks at it.
- A factory whose disk is full stands still where it is for a while, and goes on by itself once there is room.
- An answer with waits in it begins its other steps one write later than it did.
- What else the runner writes is asked the same way where something rests on it. What it lets go of is listed with its
  reason (card 1558); the other crates that write are still to be read so.

## Where it lives

- How long a write is tried: `crates/runs/src/again.rs` (`Patience`).
- Asking again, and ending a step whose record was refused: `crates/runner/src/refused.rs`.
- A wait's first write and the waits of one answer: `begins` in `crates/runner/src/intrinsic.rs`,
  `crates/runner/src/listens.rs`.
- What is put back where a write is not kept: `Writing::once_lost` in `crates/journal/src/together.rs`, and
  `Held::give_back` in `crates/runs/src/held.rs`.
- What is let go of, and why: the runner suite's `letgo.rs`, which reads the source.
- The rules: [restarts.md](../working/restarts.md), *A write the journal refuses*.
