# Insights: builds, deployments and merge trains as tables

Six pipelines that fill five tables of a project, five from what is said
happened outside the factory and one from what its board says of a card as it is done:

| Pipeline | Contract | Hears | Fills |
|---|---|---|---|
| Build times | `build-times.toml` | `build.ran` | **Build-times**: a row for each build |
| Deployments | `deployments.toml` | `release.installed` | **Deployments**: a row for each install of a release |
| Merge trains | `merge-trains.toml` | `train.landed` | **Merge-trains**: a row for each release commit, changed as it is said again |
| Card measures | `card-measures.toml` | `cards.measured` | **Card-measures**: a row for each card as it is done: what its turns cost and took, the helpers its agents' programs started and what they took, its rounds, how often it was sent back and how often that was a verdict, and its time from added to done. The board says it itself (`std/cards`): nothing outside the factory does |
| Crate costs | `crate-costs.toml` | `crate.measured` | **Crate-costs**: a row for each crate each time `cargo xtask crate-costs --emit` measures it: its lines against the ceiling in force, its dependents and the levels of crates above and below it, what it takes of a build from nothing, the program built again after a change to it, the compiler's peak memory |
| Train installs | `train-installs.toml` | `release.installed` | **Merge-trains**: the train of the commit installed is marked so; it makes no rows (`makes = false`), and an install of a train not kept writes nothing |

Nothing writes these rows but the pipelines. A build wrapper, a CI job, a
deploy script or a pipeline of the factory's own only says what happened,
as an event of a topic of its own, and the pipeline makes it a row. Each
row's history says the factory's conductor added it, through `std/fill`,
and not whoever set the pipeline. The tables are kept with
`by_hand: false`, so the client shows them to be read, sorted and
gathered, and offers no cell to change. Each table's Automations says
first which pipeline feeds it (**Fed by**), and the project's Pipelines
page shows each pipeline's four steps: where its rows came from, what was
read, how they were shaped, and what was written, with each round's diff.

[docs/recording.md](../../docs/recording.md) says why this is the way to
record anything that happens around the factory, and `mw help pipeline`
says what a contract may say.

## Set them

```sh
mw blueprint load examples/insights/shaping.js
mw pipeline set shop examples/insights/build-times.toml
mw pipeline set shop examples/insights/deployments.toml
mw pipeline set shop examples/insights/merge-trains.toml
mw pipeline set shop examples/insights/train-installs.toml
mw pipeline set shop examples/insights/card-measures.toml
mw pipeline set shop examples/insights/crate-costs.toml
mw pipeline list shop
```

Each contract says the table it fills, the topic it hears and, a field at
a time, what each column is read from, what kind it is and what it is
changed by (`duration` for a build's `took`, `waited` and `hours` for a
train's times, `first:200` for a command, `lines` for a train's
subjects). What a list of changes cannot say is `shaping.js`, the blueprint
each names in its `[shape]`: a build's title from what it was and where it
ran, a card kept only where it is on the board (so a row is never refused
for it), a train's cards added to those its row has, how long a train has
waited for main, and when it was installed where the Deployments table
says. A contract changed is set again with the same command: it is the
pipeline's next version, kept with who set it.

The shaping reads only the rows it decides on: the train its release names
and the installs of that release, never either table whole, so a round keeps
a few rows and not the table (card 1130). A factory that loaded it before
has the new text once it is loaded again with the same command.

To use tables of other names, change `fills` (and `trains` and
`deployments` in `[shape] with`, which the shaping reads). For a number of
days since a day of yours, a column a chart can place over time, add
`epoch = "2026-11-22"` to the build's `[shape] with` and a field:

```toml
[[fields]]
from = "days"
to = "days"
kind = "number"
```

The tables may be tables the project has already: a contract is refused,
with a sentence for each field, where the table has no field it writes,
holds one of another kind, has a choice that does not offer every value
the contract's may be (take those out of the contract, or add them to the
table's column first), or needs a column no field of it writes (add a field
for it, or make the column not required). A value the table still refuses as an event comes
(its column changed since) is left out of the row and said, and the rest of
the row is written. A table there already is not declared again:
its other columns stay as they are.

## Make the key

The key holds only what it may say. Whoever holds it can say these three
topics and do nothing else:

```sh
mw key insights --scope emit:build.ran --scope emit:release.installed --scope emit:train.landed
```

It is printed once. Keep it in a file only you can read (`chmod 600`),
never in a repository or a command line. A script reads it into
`MW_TOKEN`.

## The events

Each is a mapping, said with `mw emit <topic> --data '<json>' --from
<script>` or `POST /api/emit/<topic>?from=<script>`. Send it with
`--data`: a pair such as `commit=1e23456` is read as a number. A field
that is not said is left empty. `--from` names what said it; the
pipeline's first step shows it, with the device whose key said it.

Every one also carries `project`, the id of the project whose tables it
fills. One that names no project is heard only by the pipelines of
somebody who opens every project ([docs/recording.md](../../docs/recording.md),
*Say which project*).

**`build.ran`**: a build ended. A row of Build-times.

| Field | What it is |
|---|---|
| `kind` | one of `build`, `check`, `lints`, `client`, `install`, `package`, `measured`; another word is left out and said |
| `built` | what it built: a crate, a program, `everything` |
| `seconds` | how long it took; its row also says it as `took` (`3 min 21 s`) |
| `result` | `passed` (green) or `failed` (red), the colours its contract declares them in (`colours`) |
| `date`, `began` | the day (`2026-11-30`) and the time of day (`3:04:05 PM CET`) it began; `date` may carry its time (`2026-11-30T15:04:05+01:00`), and the table then sorts by it |
| `worktree` | the checkout it ran in, by name; the title is `<kind> <built> · <worktree>` |
| `where`, `whose`, `branch`, `commit`, `lane`, `run`, `command`, `load`, `log` | as they are |
| `card` | the card it was for |
| `warmth` | `warm` or `cold`: whether a measured build found its own earlier artifacts or built everything, as `cargo xtask build-times` reads it from cargo (the `warmth` of its line of `docs/build-history.csv`). Builds measured from the one and the other are not alike, and its title ends with it. Anything else is left out: a build that does not say, and every row from before the column, stays empty, which is not cold. A table kept from before is given the column when `build-times.toml` is set again |

**`release.installed`**: a release was installed. A row of Deployments,
and the train of that commit is marked installed.

| Field | What it is |
|---|---|
| `commit` | the commit installed |
| `before` | the commit installed before it |
| `commits` | the short ids between the two |
| `subject` | the commit's subject |
| `result` | `up` (green) or `failed` (red) |
| `seconds` | how long it took |
| `at` | when, a date with its time (`2026-12-01T18:17:00+01:00`): the row's `at`, which the table sorts by, and its title in words (`Dec 1, 6:17 PM`) |
| `branch`, `address`, `environment` | where it came from and went |

**`train.landed`**: the release branch moved. The train's row is added,
or changed where its `release` has one. What a later event leaves out is
kept, and the cards it names are added to the row's.

| Field | What it is |
|---|---|
| `release` | the short id it moved to: the row's key |
| `landed`, `first_commit` | when it landed and when its first commit was made, each a date with its time (`2026-12-07T18:17:00+01:00`), which the table sorts and charts by; the title says when it landed in words |
| `commits` | how many commits it brought |
| `cards` | the cards it brought |
| `subjects` | the commits' subjects |
| `to_release_seconds` | from the first commit to landing; worded as `to_release`, and in hours |
| `on_main` | `yes` or `no` |
| `to_main_seconds` | from the first commit to main; worded as `to_main`, and in hours |
| `installed` | when it was installed, a date with its time, where the Deployments table does not say |

A time that is not a date with its time (`Dec 1, 6:17 PM`) is no date: it
is left out of the row, said, and the rest of the row is written.
`to_release` and `to_main` are words to read (`1 d 1 h`); `to_release_hours`
and `to_main_hours` are the same as numbers, to sort and chart by.

### A table kept while its times were words

Until card 1093 a train's times were words (`Dec 7, 6:17 PM CET`), so its
table sorted them as words. Set the contracts again over such a table and
it is given what it lacks (Deployments' `at`), and each column of words now
a date stays words, said so, while a row says words: those rows read as
they did. Say the trains again with their times as dates (a train's row is
found by its release, so it is changed and not added), and the installs,
then set `merge-trains.toml` again: each column whose rows are all dates is
made one, and said so.

## What each crate costs

The ceiling on a crate's lines is raised from time to time (15,000 to
25,000 on 2026-12-10), and the Crate-costs table is what tells what each
raise did (*What each crate costs* in
[docs/build-times.md](../../docs/build-times.md)). In the checkout, with a
key that may say `crate.measured` and nothing else:

```sh
mw key crate-costs --scope emit:crate.measured     # printed once: keep it in a file only you can read
export MW_PROJECT=shop                             # the project whose table the rows fill
MW_TOKEN=$(cat ~/.config/crate-costs.key) cargo xtask crate-costs --emit
MW_TOKEN=$(cat ~/.config/crate-costs.key) cargo xtask crate-costs --emit --last   # the last run said again
cargo xtask crate-costs --last                                                     # the last run shown, said nowhere
```

Each run writes its rows to `docs/crate-history.csv` first and says them
after, so a factory that was not there misses nothing: `--emit --last`
says the last run again, and a row is known by its run and its crate
(`measure`), so a run said twice is one row each. Where the rows go is the
environment's (`MW_URL`, the key, and `MW_PROJECT`, which each row names):
the command never chooses an address.

The contract declares three charts, each a line per crate (`colour =
"crate"`) along `at`, when the run began:

| View | Drawn |
|---|---|
| Lines and the ceiling | `src_lines` and `ceiling`: every row carries the ceiling it was measured under, so the ceiling is a line that steps up on the day it was raised, and each crate's lines climb toward it |
| Rebuild after a change | `rebuild_seconds`: the program built again after a change to the crate, for the largest crates a run builds again for (`rebuild_top` says how many) |
| Compiler's peak memory | `peak_mb` |

To show one on a page, put the table's block in it with the view's name
(`page:` is the table's own page row, which the side panel shows):

````text
```table
page: @-topics-140
view: Lines and the ceiling
```
````

A row of a busy machine says so (`quiet` is `no`, and `load` the load
average as the run began): filter the charts to `quiet` is `yes` to set
like beside like.

## Say one

```sh
MW_TOKEN=$(cat ~/.config/insights.key) mw emit build.ran --from build.sh \
  --data '{"project": "shop", "kind": "build", "built": "everything", "seconds": 201, "result": "passed", "worktree": "main"}'
```

## A factory that runs the insights blueprint

Before pipelines, one blueprint, `insights`, kept these three tables (it
was `examples/insights/insights.js`). A factory that has it applied keeps
it running, and its tables and rows, until it is moved; nothing moves it
by itself. To move a project to the pipelines:

```sh
mw processes | grep insights          # the instance that keeps the tables, by its id
mw stop <its id>                      # nothing is filled for the moment between this and the next
mw blueprint load examples/insights/shaping.js
mw pipeline set shop examples/insights/build-times.toml
mw pipeline set shop examples/insights/deployments.toml
mw pipeline set shop examples/insights/merge-trains.toml
mw pipeline set shop examples/insights/train-installs.toml
```

Stop it first, or both fill a row for each event while both run. The
tables, their rows and their views stay as they are; the key, the topics
and the scripts that say them stay too. Where the blueprint was applied
with settings of its own (other table names, `kinds`, `lanes`, `epoch`,
`numbers`), say the same in the contracts: a contract that does not fit a
table is refused and says which field, before anything is set.

[docs/recording.md](../../docs/recording.md) shows a build wrapper, a CI
job, a deploy script and a pipeline saying them.
