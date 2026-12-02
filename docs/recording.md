# Recording what happens around the factory

Builds, deploys, releases and CI runs happen outside the factory, and are
worth a table: how long builds take, when each release went out, how long
work waits before it reaches `main`. This page says how to keep such a
table, and recommends one way.

## The way to do it

1. **Say what happened.** Whatever did the work (a build wrapper, a CI
   job, a deploy script) says it as an event of a topic of its own:
   `mw emit <topic> --data '<json>'`, or `POST /api/emit/<topic>`. It
   uses a key that holds `emit:<topic>` and nothing else.
2. **Let a blueprint keep the table.** A blueprint run by the factory
   hears that topic and writes the row. It declares the table with
   `by_hand: false`, so people read, sort and gather the rows in the
   client and are offered no cell to change.

Never write the rows from a script. A script that writes rows:

- needs a credential that can write records, where saying an event needs
  one that can say that topic and nothing more;
- credits each row to whoever's credential it holds, where a blueprint's
  rows are the factory's own doing: their history says the conductor
  added them, through the blueprint;
- keeps how a row is worded (its title, a time as a person says it) in a
  file on one machine, where nobody using the factory can see or change
  it. In a blueprint those rules are loaded into the factory, raced and
  changed like any other;
- has to know the table's columns, and breaks when they change.

A script keeps doing only what needs its own machine: reading git, timing
a command, knowing which checkout it ran in.

## The example: builds, deployments and merge trains

[examples/insights](../examples/insights/README.md) is a blueprint that
keeps three tables of a project from three topics:

| Topic | Said when | The row |
|---|---|---|
| `build.ran` | a build ends | a row of Build-times: what was built, where, how long, how it ended |
| `release.installed` | a release is installed | a row of Deployments, and its train marked installed |
| `train.landed` | the release branch moves | the train's row of Merge-trains, added or brought up to date |

Load it, apply it once, and make the key:

```sh
mw blueprint load examples/insights/insights.js
mw apply insights --project shop
mw key insights --scope emit:build.ran --scope emit:release.installed --scope emit:train.landed
```

The key is printed once. Keep it in a file only you can read
(`chmod 600 ~/.config/insights.key`), never in a repository or on a
command line. Its README lists the fields each event carries and every
setting.

## From a build wrapper

Run the build, time it, and say how it went:

```sh
#!/bin/sh
began=$(date +%s); day=$(date +%F); at=$(date '+%-I:%M:%S %p %Z')
"$@"; code=$?
result=passed; [ "$code" -eq 0 ] || result=failed
data=$(printf '{"kind": "build", "built": "%s", "seconds": %d, "result": "%s", "date": "%s", "began": "%s", "worktree": "%s", "commit": "%s"}' \
  "$*" "$(( $(date +%s) - began ))" "$result" "$day" "$at" "$(basename "$PWD")" "$(git rev-parse --short HEAD)")
MW_TOKEN=$(cat ~/.config/insights.key) mw emit build.ran --data "$data" >/dev/null 2>&1 || true
exit $code
```

A build is never failed for the saying: the wrapper ends with the
build's own code. Send the mapping with `--data`: a pair such as
`commit=1e23456` is read as a number.

## From a CI job

A CI job sends the same with its HTTP client, the key kept in the CI's
secrets:

```sh
curl -s -X POST -H "Authorization: Bearer $INSIGHTS_KEY" \
  -d '{"kind": "check", "built": "everything", "seconds": 412, "result": "passed", "worktree": "ci"}' \
  "$FACTORY_URL/api/emit/build.ran"
```

The daemon listens on this machine only until it is started at an address
other machines can reach (`mw up --listen`), and it does not encrypt: put
it behind something that does before a job elsewhere calls it. A service
that can only be given an address is given `/in/<key>/<topic>`, which
takes only a key that holds nothing but `emit:` scopes. One that signs
what it sends needs no key at all (`mw help caller`).
[docs/api.md](api.md), *Saying events from outside*, has all three.

## From a deploy script

```sh
MW_TOKEN=$(cat ~/.config/insights.key) mw emit release.installed --data "$(printf \
  '{"commit": "%s", "before": "%s", "result": "up", "seconds": %d, "at": "%s", "branch": "release"}' \
  "$new" "$old" "$took" "$(date '+%b %-d, %-I:%M %p %Z')")"
```

## From the factory's own pipelines

A project's pipeline is a blueprint of its own, so it says the same topic
with an `emit` decision, and needs no key:

```js
{ key: "said", do: "emit", with: { topic: "release.installed", commit: about.commit, result: "up", branch: "main", environment: "prod" } }
```

The blueprint that keeps the table hears it as it hears what a script
says. So the same table holds what happens outside the factory and what
its own pipelines did.

## Changing the rules

How a row is worded is the blueprint's. To change it, change the file,
load it again (`mw blueprint load insights.js`) and apply it again
(`mw apply insights --project shop`): what is said from then is kept the
new way, and the rows already there stay as they were written. A rule of
your own for another kind of thing is a blueprint of the same shape: a
topic it `hears` with `outside: true`, a `collection.ensure` with
`by_hand: false` as it is applied, and a `record.add` for each event
([docs/blueprints.md](blueprints.md), *Writing your own*).
