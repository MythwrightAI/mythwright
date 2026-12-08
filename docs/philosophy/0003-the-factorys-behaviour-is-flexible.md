# 0003: The factory's behaviour is flexible, and a change to it holds near instantly

## Date

2026-12-08

## In the owner's words

"Another philosophy is that the behavior of the factory is flexible. Making changes to how tickets should be handled,
policies, etc. should be easy and near instant (git operations too)."

## What it means

How the factory works can be changed easily, and the change holds near instantly. This covers:
- how a ticket is handled: who takes it, what it passes through, how it is reviewed, what sends it back;
- policies: what needs evidence, who approves, how many tries, what is told to whom;
- how git work is done: how branches are made, merged, squashed, gathered into trains and landed.

A change takes effect on the next card, run or merge, while the factory runs and while work is in flight, without
waiting for a release, a restart or a quiet moment. Where work already under way cannot take the change safely, it
says so and finishes as it began, and the next piece of work takes it.

0001 (anything can be changed) says the person may change any part. This one says changing the way the factory
behaves is easy to do and quick to hold.

## How to tell

- Is the policy a row or a cell (a setting), a blueprint's parameter, or a project's own blueprint? A rule written
  into the code fails.
- How long from the change to the factory acting on it? The next card or merge is the aim. A restart, a release or
  a wait for idle fails.
- Is it easy: one cell, one line in a file, one field in the client? Or does it take a new blueprint, a migration or
  reading the source?
- Does a change reach work in flight, or say plainly why it waits for the next piece?
- Is the git side as flexible as the board's, with branches, merge styles, commit messages and trains each a
  setting?

## Where it shows now

- The fleet's `stages` and `segments` rows: who works what, how often something is tried again, what is shown.
  `merge_as` (merge, squash or rebase), `message`, `regather_most`, `train_most` and `rerun_most` are cells, each
  read where it is used, so a change holds from the next merge or train (`docs/working/fleet.md`, *Limits a stage
  says*).
- The board's rules, as bot rules per column, and the hand-off gate, a project's own blueprint with parameters.
- Pipelines and their `triggers` rows, table automations, and a blueprint loaded while the daemon runs.

## Where it falls short

- The core behaviours (the card's round, merging, reviews, the stages) are Rust. Their settings change instantly,
  but what they do beyond their settings takes a release.
- A new version of a behaviour that changes what a running instance does is raced against the one before, through a
  comparison, before it becomes the default. That is a brake on purpose, but it is not near instant.
- Moving instances already running onto a new version of a person's blueprint is asked of whoever applied them
  (card 1075).
- How this repository's own trains are checked and landed is the landing scripts, outside the factory (card 1141).

## Earlier

Nothing yet.
