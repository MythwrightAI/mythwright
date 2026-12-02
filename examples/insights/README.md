# Insights: builds, deployments and merge trains as tables

`insights.js` keeps three tables of a project from what is said happened
outside the factory:

- **Build-times**: a row for each build.
- **Deployments**: a row for each install of a release.
- **Merge-trains**: a row for each move of the release branch, one row
  for each release commit.

Nothing writes these rows but the blueprint. A build wrapper, a CI job, a
deploy script or a pipeline of the factory's own only says what happened,
as an event of a topic of its own. The blueprint hears it and writes the
row. Each row's history says the factory's conductor added it, through
`insights`, and not whoever applied the blueprint. The tables are kept
with `by_hand: false`, so the client shows them to be read, sorted and
gathered, and offers no cell to change.

[docs/recording.md](../../docs/recording.md) says why this is the way to
record anything that happens around the factory.

## Load and apply it

```sh
mw blueprint load examples/insights/insights.js
mw apply insights --project shop
```

It is applied once and stays running. Applied, it declares its three
tables in the project. Every setting has a default:

| Setting | Default | What it is |
|---|---|---|
| `builds` | `build-times` | the table of builds |
| `deployments` | `deployments` | the table of installs |
| `trains` | `merge-trains` | the table of trains |
| `board` | `board` | the table a build's `card` and a train's `cards` name |
| `kinds` | `build`, `check`, `lints`, `client`, `install`, `package`, `measured` | what a build's `kind` may be |
| `lanes` | none | the lanes a build may run in, as a choice; none for any words |
| `epoch` | none | a day a build's row counts the days since, as a number for a chart |
| `days_field` | `days` | the column those days are kept in |
| `numbers` | `seconds`, `load`, `commits`, `to_release_hours`, `to_main_hours`, `days` | the columns kept as numbers; every other is words |

```sh
mw apply insights --project shop --param builds=builds --param 'lanes=["a","b"]' --param epoch=2026-01-01
```

The tables may be tables the project has already, made by hand or by
`std/table`: the blueprint declares them again. Its columns take the kinds
it gives them, columns it does not name are kept, and what somebody called
a column is kept. A kind is not changed where rows hold values that do not
fit it: the apply fails and says which column. Give `numbers` the columns
that hold numbers in your table (`--param 'numbers=[]'` for none), or give
the blueprint tables of other names.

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

Each is a mapping, said with `mw emit <topic> --data '<json>'` or
`POST /api/emit/<topic>`. Send it with `--data`: a pair such as
`commit=1e23456` is read as a number. A field that is not said is left
empty. A card that is not on the board is left out, so a row is never
refused for it. An event that carries `project` is heard only by that
project's `insights`.

**`build.ran`**: a build ended. A row of `builds`.

| Field | What it is |
|---|---|
| `kind` | one of `kinds`; another word is left out |
| `built` | what it built: a crate, a program, `everything` |
| `seconds` | how long it took; the blueprint words it as `took` (`3 min 21 s`) |
| `result` | `passed` or `failed` |
| `date`, `began` | the day (`2026-11-30`) and the time of day (`3:04:05 PM CET`) it began |
| `worktree` | the checkout it ran in, by name; the title is `<kind> <built> · <worktree>` |
| `where`, `whose`, `branch`, `commit`, `lane`, `run`, `command`, `load`, `log` | as they are |
| `card` | the card it was for |

**`release.installed`**: a release was installed. A row of
`deployments`, and the train of that commit is marked installed.

| Field | What it is |
|---|---|
| `commit` | the commit installed |
| `before` | the commit installed before it |
| `commits` | the short ids between the two |
| `subject` | the commit's subject |
| `result` | `up` or `failed` |
| `seconds` | how long it took |
| `at` | when, as words: the row's title |
| `branch`, `address`, `environment` | where it came from and went |

**`train.landed`**: the release branch moved. The train's row is added,
or changed where its `release` has one. What a later event leaves out is
kept, and the cards it names are added to the row's.

| Field | What it is |
|---|---|
| `release` | the short id it moved to: the row's key |
| `landed`, `first_commit` | when it landed and when its first commit was made, as words |
| `commits` | how many commits it brought |
| `cards` | the cards it brought |
| `subjects` | the commits' subjects |
| `to_release_seconds` | from the first commit to landing; worded as `to_release`, and in hours |
| `on_main` | `yes` or `no` |
| `to_main_seconds` | from the first commit to main; worded as `to_main`, and in hours |
| `installed` | when it was installed, where the Deployments table does not say |

## Say one

```sh
MW_TOKEN=$(cat ~/.config/insights.key) mw emit build.ran \
  --data '{"kind": "build", "built": "everything", "seconds": 201, "result": "passed", "worktree": "main"}'
```

[docs/recording.md](../../docs/recording.md) shows a build wrapper, a CI
job, a deploy script and a pipeline saying them.
