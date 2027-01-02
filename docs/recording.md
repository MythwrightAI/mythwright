<!-- public -->

# Recording what happens around the factory

Builds, deploys, releases and CI runs happen outside the factory, and are
worth a table: how long builds take, when each release went out, how long
work waits before it reaches `main`. This page says how to keep such a
table, and recommends one way.

## Builds, test runs and deploys, ready-made

For a project's own builds, test runs and deploys there is nothing to
write. Switch its insights on from its Pipelines table's New (Builds,
tests and deploys), or from a terminal:

```sh
mw insights on shop
```

That gives it three tables, Builds, Test runs and Deploys, each filled by
a pipeline already wired to what `mw measure` says and each offered two
charts (Time over days, and Passed and failed). Then run each build, test
run or deploy through `mw measure`:

```sh
mw measure client -- npm run build
mw measure suite --kind test -- cargo test
mw measure prod --kind deploy -- ./deploy.sh
```

The command runs as it would alone. Its output is passed through byte for
byte, and `mw measure` exits as the command did. Then it says one event of
the project's own, `<kind>.ran.<project>` (`build.ran.shop`). The event
says:

- how long it took, how it ended and its exit code;
- the commit and branch, where the folder is a repository (not for an agent
  held to its slot's commands);
- the machine's load as it began;
- the most memory it and everything it started held at once;
- for tests, how many passed and failed, where the output says them as
  cargo, Go, pytest, Node's runner, Jest or Vitest do.

A factory that is not there is said so once, and the build is never failed
for it.

Switching insights on also makes the project's measuring key. It may say
those three topics and nothing else. `mw measure` uses it on the factory's
machine, and the project's agents are handed it as a file. With every
insight off, the key is withdrawn and the rows stay. Each contract is a
part of the factory (`insights/<table>.toml` of the application project),
which you may change like any other part. `mw help measure` and `mw help
insights` say the rest.

For anything else, write a contract of your own, as below.

## The way to do it

1. **Say what happened.** Whatever did the work (a build wrapper, a CI
   job, a deploy script) says it as an event of a topic of its own:
   `mw emit <topic> --data '<json>'`, or `POST /api/emit/<topic>`. It
   uses a key that holds `emit:<topic>` and nothing else. Give it the
   `project` it is of (*Say which project*, below).
2. **Let a pipeline fill the table.** A pipeline that fills a table is a
   contract (`mw pipeline set <project> <file>`): the topic it hears, the
   table it fills, and what each field of a row is read from, what kind it
   is and what it is changed by. The factory runs it (`std/fill`) and
   writes the row, into a table kept with `by_hand: false`, so people
   read, sort and gather the rows in the client and are offered no cell to
   change, and the daemon refuses a row written there by anybody but the
   pipeline: a script that writes one (`mw record add`) is told to say
   what happened instead. A wrong row is mended by a person who may
   change the table's columns, deliberately (`mw record set <row>
   --override`), and its history says it was theirs, by hand. Where a list of changes cannot say what a row is, the contract
   names a blueprint of the project's own to shape what came first
   (`[shape]`). `mw help pipeline` has the whole contract.

A pipeline turns something that happened into something kept: what sets
it off and what it writes or runs, which is how it is listed
(`build.ran → build-times`). The project's Pipelines page shows each
pipeline so, with its four steps (where the rows came from, what was
read, how they were shaped, what was written), what each came to today
and each round's diff; Activity's Processes calls the process that fills
it by the pipeline's name (Build times), and the table's Automations says
first which pipeline feeds it.

Never write the rows from a script. A script that writes rows:

- needs a credential that can write records, where saying an event needs
  one that can say that topic and nothing more;
- credits each row to whoever's credential it holds, where a pipeline's
  rows are the factory's own doing: each says it was made by the
  conductor for the pipeline (`conductor · Build times`), and its history
  that the conductor added it (`conductor (Build times) added it`), never
  whoever set the pipeline up, which the pipeline's own history keeps;
- keeps how a row is worded (its title, a time as a person says it) in a
  file on one machine, where nobody using the factory can see or change
  it. In a contract those rules are a setting of the project, each
  version kept with who made it;
- has to know the table's columns, and breaks when they change.

A script keeps doing only what needs its own machine: reading git, timing
a command, knowing which checkout it ran in.

## The example: builds, deployments and merge trains

[examples/insights](../examples/insights/README.md) is six pipelines that
fill five tables of a project: four topics said outside the factory, and
one the board says itself as a card is done:

| Topic | Said when | The row |
|---|---|---|
| `build.ran` | a build ends | a row of Build-times: what was built, where, how long, how it ended |
| `release.installed` | a release is installed | a row of Deployments, and its train marked installed |
| `train.landed` | the release branch moves | the train's row of Merge-trains, added or brought up to date |
| `cards.measured` | a card comes to its board's last column | a row of Card-measures: what its turns cost and took, its rounds, how often it was sent back |
| `crate.measured` | `cargo xtask crate-costs --emit` measures a crate | a row of Crate-costs: its lines against the ceiling in force, how many crates are built on it, the program built again after a change to it, the compiler's peak memory |

Load its shaping, set its contracts, and make the key:

```sh
mw blueprint load examples/insights/shaping.js
for one in build-times deployments merge-trains train-installs card-measures crate-costs; do
  mw pipeline set shop examples/insights/$one.toml
done
mw key insights --scope emit:build.ran --scope emit:release.installed --scope emit:train.landed
```

The key is printed once. Keep it in a file only you can read
(`chmod 600 ~/.config/insights.key`), never in a repository or on a
command line. Its README lists the fields each event carries, and how a
factory that runs the `insights` blueprint of before moves to the
pipelines.

## Say which project

What you say carries `project`, the id of the project whose table it
fills. The daemon tells an event only to whoever opens what it is of. One
that names no project is told only to whoever opens every project, such as
the factory's owner.

A pipeline or a blueprint hears as whoever set it. So a pipeline set by
somebody who opens one project never hears an event that names none, and
its table stays empty. `mw emit` says so in its answer where an event
names nothing, and the route's answer has it as `unplaced`.

A service that signs its calls seldom knows your projects, so its project is
said here, by whoever may describe it: `mw caller set <name> --project shop`.
What it sends is then of that project, whatever it writes. A `project` of its
own is still there to read, as `event.data.sent.project`. `mw caller list`
says which services have no project, and the command that gives each one.

## From a build wrapper

Run the build, time it, and say how it went:

```sh
#!/bin/sh
began=$(date +%s); day=$(date -Iseconds); at=$(date '+%-I:%M:%S %p %Z')
"$@"; code=$?
result=passed; [ "$code" -eq 0 ] || result=failed
data=$(printf '{"project": "shop", "kind": "build", "built": "%s", "seconds": %d, "result": "%s", "date": "%s", "began": "%s", "worktree": "%s", "commit": "%s"}' \
  "$*" "$(( $(date +%s) - began ))" "$result" "$day" "$at" "$(basename "$PWD")" "$(git rev-parse --short HEAD)")
MW_TOKEN=$(cat ~/.config/insights.key) mw emit build.ran --from build.sh --data "$data" >/dev/null 2>&1 || true
exit $code
```

A build is never failed for the saying: the wrapper ends with the
build's own code. `--from` names the script; the pipeline's first step
shows it, with the device whose key said it. Send the mapping with `--data`: a pair such as
`commit=1e23456` is read as a number.

## From a CI job

A CI job sends the same with its HTTP client, the key kept in the CI's
secrets:

```sh
curl -s -X POST -H "Authorization: Bearer $INSIGHTS_KEY" \
  -d '{"project": "shop", "kind": "check", "built": "everything", "seconds": 412, "result": "passed", "worktree": "ci"}' \
  "$FACTORY_URL/api/emit/build.ran?from=ci"
```

The daemon listens on this machine only until it is started at an address
other machines can reach (`mw up --listen`), and it does not encrypt: put
it behind something that does before a job elsewhere calls it. A service
that can only be given an address is given `/in/<key>/<topic>`, which
takes only a key that holds nothing but `emit:` scopes. One that signs
what it sends needs no key at all, and is given its project as it is
described (`mw help caller`).
[docs/api.md](api.md), *Saying events from outside*, has all three.

## From a deploy script

```sh
MW_TOKEN=$(cat ~/.config/insights.key) mw emit release.installed --data "$(printf \
  '{"project": "shop", "commit": "%s", "before": "%s", "result": "up", "seconds": %d, "at": "%s", "branch": "release"}' \
  "$new" "$old" "$took" "$(date -Iseconds)")"
```

## From the factory's own pipelines

A pipeline that runs something (a blueprint of the project's own, run as
a row of its `triggers` says: `as main moves → gates`) says the same
topic with an `emit` decision, and needs no key:

```js
{ key: "said", do: "emit", with: { topic: "release.installed", commit: about.commit, result: "up", branch: "main", environment: "prod" } }
```

The pipeline that fills the table (`release.installed → deployments`)
hears it as it hears what a script says. So the same table holds what happens outside the factory and what
its own pipelines did.

## Changing the rules

How a row is made is the contract's. To change it, change the file and
set it again (`mw pipeline set shop build-times.toml`), or Edit it on the
Pipelines page: it is checked as it is set, refused in a sentence where it
is wrong or does not fit the table (a choice it may be that the table's
column does not offer is named, to be taken out of the contract or added to
the column first, and so is a column the table needs that no field writes),
and is the pipeline's next version,
kept with who made it. What is said from then is kept the new way, and the
rows already there stay as they were written. `mw pipeline pause` fills
nothing while it is paused, and `mw pipeline on` fills what was said
meanwhile, in order, then goes on. The factory keeps what was said for
14 days (and always its newest 50,000 events): after a longer pause, the
pipeline says its rows are possibly incomplete. One paused by an earlier
before 0.6 kept no place: turned on, it fills from then and says so. A rule of your own for another kind of thing
is a contract of the same shape: a topic, a table, and its fields; with a
blueprint of your own for what the list of changes cannot say
(`[shape]`, which is handed what came as `data` and gives back `data`, or
`none` with why nothing is to be written).

A file you have already (a CSV or JSON export) is made a table by smart
connect, once or kept in sync: read again by its key each time you press
Sync now (`mw pipeline sync`), rows it has not got going to the Trash past
a guard that asks first. [connect.md](connect.md) says how. A file that a
script writes again and again is better said as events, a row each, where
that can be done: a pipeline that hears them is filled as each comes.
