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

What is expected to be needed beyond the core behaviours' settings, each built on what exists (tables, blueprints,
automations, triggers), never beside it (discussed with the owner, 2026-12-08):
- **Guards and hooks at named points of a card's round.** The round asks a project's own blueprint before a card is
  taken, before review, before merge, after a failed review and before landing, and waits for its answer. Then a
  policy is a small blueprint rather than one that undoes a move after the fact (card 1147).
- **Which stages a card goes through.** A card field over the board's stage rows, as a card's review policy already
  is (`seats`, `needed`, `seating`, `decides`), set by hand or by a table automation (card 1145). Review itself is
  routed so already: a card reviewed by a council and the next by the default reviewer.
- **Who works a card by its kind.** A card's assignee, honoured by its stage, set by an automation by kind or label.
  Much of this may work already; the card plays it first and fills only the gaps (card 1146).
- **Git strategies beyond merge style:** where a card's branch starts, the landing route (straight to main, or through
  a release branch), cherry-picking a fix onto a release, who resolves a conflict, and what is done with a test that
  fails now and then.
- **A person's own change taken at once:** a project's setting to take its own blueprints' new versions without a
  race, said in the history.

## Earlier

Nothing yet.
