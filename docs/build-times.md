# Build times

Iteration speed was the main trouble with the old codebase. This page says
how a build, a test run and the daemon's work are measured here, what each
is held to, and the rules that keep a build fast.

Numbers marked *old* are from the old codebase's own experiments. Numbers
marked *here* were taken in this repository. The dated logs behind them
(how each figure was found, and what was tried) are kept whole in
[the archive](archive/build-history.md); *The dated logs*, at the end, lists them.

## How to measure

A difference counts only if it is bigger than the difference between two
runs of the same thing. Measure in alternation (A, B, B, A), on a machine
doing nothing else. Several early conclusions of the old codebase were
reversed once this was done.

```sh
cargo xtask timings          # each gate over time, and the slowest tests of the last run
cargo xtask changes          # how many commits needed a rebuild, week by week
cargo build --timings        # which crates, and how long each
```

The commands that measure, and where each keeps what it found:

| Command | What it measures | Kept in |
|---|---|---|
| `cargo xtask build-times [--clean]` | Rebuilds from the bottom and the top, the test programs, every test; from nothing with `--clean` | `docs/build-history.csv` |
| `cargo xtask crate-costs` | Each crate on its own: lines, what is built on it, its build, rebuild and memory | `docs/crate-history.csv` |
| `cargo xtask search-costs` | The search engine on a fixed set of twenty queries, cold and warm | `docs/search-history.csv` |
| `cargo xtask rate` | The released program carrying cards at a sustained rate, with stand-in agents | `target/rate/rate-<commit>.json` |
| `cargo xtask crowd` | One test run many times at once on few processors, to find one that fails now and then | `target/xtask/crowd/` |
| `cargo xtask reinstall` | A factory installed and started again while stand-ins work | `[start]` of `build-budget.toml` |
| the classic client's `scripts/restrate.mjs`, `firstload.mjs`, `reload.mjs` | The factory and the client at rest, a first load over a remote link, a cached reload | `docs/rest-history.csv`, the budget |

**Where a suite is slow and no test in it is.** There is no profiler on
this machine. Time the program under `/usr/bin/time -f '%e %U %S %w'`
first. Seconds in the system far above seconds in the program, or
voluntary switches in the tens of millions, mean threads waiting on each
other: no shorter test will mend that.

Then find which threads (`/proc/<pid>/task/*/stat`, by name) and what each
sleeps in (`/proc/<pid>/task/*/syscall`, read by the program's parent).
Change one thing at a time by a word in the environment. Where a sample of
stacks is wanted, a small library loaded beside the test program does it
(*Where the API's suite's time was on 2026-11-26*, below).

## Kept watch on

The old codebase reached builds of fifty minutes a little at a time, with
no one change to blame. So a build is measured the same way each time,
written down with the source, and held to a budget:

```sh
cargo xtask build-times           # a few seconds: adds a line to docs/build-history.csv
cargo xtask build-times --clean   # also builds from nothing, in a folder of its own
```

**What a line says.** A rebuild after a change to `kernel` (everything is
built on it) and to `cli` (built on everything). A rebuild of the runner
alone (`rebuild_runner_ms`). The test programs' build, and a run of every
test. With `--clean`, a build from nothing.

Each line also says how many lines of Rust and how many packages there
were, so the history shows what growth cost. It says what each crate's
tests took of the whole run (`tests_by_crate_ms`, longest first). A line
from before a figure was measured is not held to it.

**Warm or cold.** Each line says whether the first build found `target/`
`warm` or `cold` (`warmth`, `xtask/src/warmth.rs`). It is read from what
cargo says of each thing it builds, never from a flag. The gate sets a
line beside the last line measured alike, never a warm one beside a cold one.

**What the `budget` gate fails on.** It costs nothing to run, and fails when

- the last line of the history is over budget, for a build or for the run
  of every test (`test_run_s`);
- the Rust has grown by more than a tenth since that line was written:
  measure again, with nothing else building on the machine;
- `Cargo.lock` names more packages than the budget allows. A dependency is
  compiled on every clean build, so one is added on purpose and the budget
  raised with it.

**A test's own time decides nothing.** A test's time beside the others
moves with what else runs: one that starts a whole fleet takes five times
as long there as alone. The gate works out every test's time
(`xtask/src/clock.rs`) and names the slowest each run. `cargo xtask timings`
lists the slowest fifteen and each crate's suite.

**Plays are counted.** Two suites play one thing stopped at every place it
passes (the runner's plays and the simulation). A test there takes as long
as its plays. Each writes how many it made where whatever times it asks
(`PLAYED_TO`, `xtask/src/played.rs`), and `timings` shows it.

## The budgets in force

Every figure is in [build-budget.toml](../build-budget.toml), with the
reason for each raise beside it. A budget is a tripwire: it makes growth
visible. It is raised for something worth having, with the reason, never
cited as a reason not to build something.

| Section | What it holds | Measured by |
|---|---|---|
| top level | Rebuilds (30 s from the bottom, 10 s from the top), 300 s from nothing, every test (`test_run_s`), packages | `cargo xtask build-times` |
| `api_test_peak_mb` | Peak resident memory of the compiler building the API test program, in MiB | The Linux gate when it builds the suite |
| `crate_rebuild_s`, `crate_peak_mb` | The worst rebuild after a change to one crate, and the compiler's worst memory for one | `cargo xtask crate-costs` |
| `[card]` | What one card costs the journal: events, instances, runs, writes, commits, log frames | `costed.rs` in the API suite, every gate |
| `[rest]` | The daemon's and a page's processor time, wakes and frames a minute at rest | the classic client's `scripts/restrate.mjs`, `restrate-tabs.mjs` |
| `[firstload]` | Requests, kB and time before the client is drawn over a remote link | the classic client's `scripts/firstload.mjs` |
| `[reload]` | Requests and times of a cached reload, at 1x and 4x the page's processor | the classic client's `scripts/reload.mjs` |
| `[search]` | Each query group's p50 and p95, cold and warm, from quiet runs only | `cargo xtask search-costs` |
| `[start]` | A start of a factory of the owner's size: first answer, everything taken up, peak memory | `cargo xtask reinstall` |

The `size` and `budget` gates do not hold a nightly release; a version is
not released until they pass (decision 0020).

## Where this repository stands

The last line of `docs/build-history.csv`, 2026-12-14, warm, on 8
processors shared with other work: 357,011 lines of Rust and 277,358 of
tests, 550 packages.

| What | Time |
|---|---|
| Rebuild after a change to `kernel` | 13.8 s |
| Rebuild after a change to `cli` | 2.7 s |
| Rebuild of the runner alone | 0.8 s |
| Build every test program after that | 34.0 s |
| Run every test, one program after another | 546 s: `api` 408 s, `cli` 51 s, `runner` 50 s |

The client builds in well under a second. It is served from disk, so a
change to it rebuilds no Rust. `cargo xtask check --fast` (the static
gates) takes under a second.

For scale, the first line (2026-11-11, quiet machine): 27,353 lines of
Rust, 357 packages, 1.4 s from the bottom, 0.6 s from the top, 45 s from
nothing. A build from nothing took 148 s on 2026-12-02, within its 300 s.

## What each crate costs

The ceiling on a crate's lines (`MAX_CRATE_LINES` in `xtask/src/gates.rs`)
went from 15,000 to 25,000 on 2026-12-10, and may go higher. The owner
asked for figures that show what a raise did, kept over time (card 1283).
So each crate is measured on its own, a row a crate a run:

```sh
cargo xtask crate-costs                    # a row per crate in docs/crate-history.csv
cargo xtask crate-costs --rebuild-top 20   # the program built again for the 20 largest, not 12
cargo xtask crate-costs --emit             # each row also said as crate.measured, for a factory's table
cargo xtask crate-costs --emit --last      # the last run said again, measuring nothing
cargo xtask crate-costs --last             # the last run shown again, said nowhere
cargo xtask crate-costs --levels           # rows with no levels given those of the commit each names
```

What a row says:

| Column | What it is |
|---|---|
| `src_lines`, `files`, `largest_file`, `largest_lines`, `test_lines` | Its source and tests, counted as the `size` gate counts them |
| `dependents` | How many crates are built on it, near or far: what rebuilds when it changes |
| `levels_above`, `levels_below` | The longest chain of crates above it (to `cli` for the program) and below it |
| `in_factory` | Whether the program is built from it |
| `clean_ms`, `longest_path` | Its part of a build from nothing, and whether that build waited on it |
| `peak_mb` | The compiler's most memory for it in that build (Linux only) |
| `rebuild_ms` | The program built again after a change to it; for the largest twelve only |
| `test_build_ms`, `test_peak_mb`, `tests_ms` | Its test program's build and memory, and its tests' run |
| `date`, `at`, `commit`, `ceiling` | When, at which commit, under which ceiling |
| `jobs`, `cpus`, `load`, `quiet` | How the machine was; quiet is a load of at most an eighth a processor |

Everything is built in a target of its own (`target/crate-costs`), emptied
before and after. Cargo's timings report is read from its page
(`xtask/src/costs.rs`). The compiler's peak memory is read by `xtask`
itself, set as `RUSTC_WORKSPACE_WRAPPER`, from `VmHWM` every hundredth of a second.

**How to read a raise's effect.** Each row carries the ceiling it was
measured under, so the history splits itself at a raise. Set a crate's
rows before and after: lines past the old ceiling, and with them
`rebuild_ms`, `peak_mb` and `clean_ms`, are what the raise let in.

Set quiet rows beside quiet rows only. A factory keeps the rows as a table
and charts them ([examples/insights](../examples/insights/README.md),
*What each crate costs*). The `budget` gate fails where the ceiling in
force is not the one the last run was measured under.

On Linux the gate gives Cargo one job for the test build when that build
includes the API suite. This slows other crates in the same build, but
leaves test execution and the other gates at their usual parallelism.
Even a compiler running alone can borrow spare jobs for code generation.

The API package uses 128 codegen units in tests and keeps line tables.
The gate measures its test compiler and asks its allocator to return
unused pages immediately. It respects an existing `MALLOC_CONF` and
reports when another compiler wrapper prevents measurement.

On the larger suite of card 1657, 128 units reduced the compiler peak
from 7,444 MiB to 7,151 MiB at four jobs. One job and immediate
page release brought it down to 6,327 MiB across three builds.

For a focused build with the same settings, append the test name to

```sh
MALLOC_CONF=dirty_decay_ms:0,muzzy_decay_ms:0,narenas:1 CARGO_INCREMENTAL=0 cargo test -j 1 -p api --test suite
```

When Linux exposes the build group's memory counters, the gate reports
new memory kills and the limit reached by the step or a shared group.
A signal alone tells us only that the compiler was killed.

**Lines say little of cost.** The first run (2026-12-10, busy machine)
found `api`, with fewer lines than `deciding`, taking twelve times its
part of a build from nothing and seven times its memory. A rebuild is
shortest for crates few are built on, whatever their lines.

| Crate | Lines | Built on it | From nothing | Rebuild | Peak | Its tests' build |
|---|---|---|---|---|---|---|
| `deciding` | 14,997 | 14 | 6.0 s | 15.5 s | 505 MB | 6.2 s |
| `talk` | 14,978 | 34 | 7.3 s, on the path | 10.0 s | 535 MB | 7.8 s |
| `agents` | 14,899 | 11 | 11.1 s, on the path | 11.3 s | 755 MB | 22.0 s |
| `runner` | 14,372 | 41 | 41.5 s, on the path | 15.7 s | 673 MB | 22.9 s |
| `api` | 14,081 | 2 | 75.8 s, on the path | 5.9 s | 3,761 MB | 105.7 s, 6,369 MB |
| `kernel` | 13,605 | 55 | 14.0 s | 15.9 s | 405 MB | 12.2 s |
| `runs` | 12,881 | 45 | 13.5 s, on the path | 17.8 s | 436 MB | 17.5 s |

**Why the chain above a crate matters.** Cargo checks side by side only
the crates of one level, so a change pays for each level above in turn.
On 2026-12-10, quiet, a change to `runs` cost 12 to 14.5 s: 0.8 s for
`runs`, about 5.4 s for its 17 levels above, 2.5 s for `api`, 3 s to link.

A higher ceiling lets crates merge: the chain gets shorter and each level
heavier. The example's Rebuild by levels above chart shows which of the
two a raise did.

## What a search costs

The owner found the search box slow (card 1299: `a` took 1.2 to 1.9 s).
Before anything was made faster, what a search takes and what it finds
were measured on a fixed set. Every change since is judged by the same
figures, and none changes what is found without saying so.

```sh
cargo xtask search-costs          # the set timed; a row a group and a query in docs/search-history.csv
cargo xtask search-costs --last   # the last run shown again
```

**What is measured.** The engine alone (`sifted`), on a connection of its
own. Twenty queries in six groups, each asked as the search box asks
(30 at most, words typed wrong tried again), two of them asked again by a
reader who may read less:

| Group | Queries | What it is about |
|---|---|---|
| `short` | Q1 `a`, Q2 `se`, Q3 `sea`, Q4 `sea ` | A beginning of one to three letters; three letters finished |
| `words` | Q5 `search`, Q6 `search index`, Q7 `"search index"`, Q8 `search -trigram`, Q9 `rareidentifier99` | A word said everywhere, two words, a phrase, a word left out, a rare word |
| `parts` | Q10 `arch`, Q11 `5vocab`, Q12 `検索` | The index of parts of words, and words with no spaces |
| `kinds` | Q13 to Q17 `kind:<kind> search`, Q18 `search label:urgent after:7d` from `atlas` | Each kind of thing, and a project looked at with a label and a time |
| `named` | Q19 `shop` | What is called so, then what says it, as the search's route asks |
| `typos` | Q20 `serach`, Q20z `zzxqwkj` | A word typed wrong, and one nothing says |
| `restricted` | Q5r, Q17r | Q5 and Q17 by a reader who opens fewer projects and channels |

**The corpus** (`crates/sifted/tests/suite/corpus.rs`) is drawn from a
fixed seed: five projects, 7,394 entries, 16 MB of text. Source files,
documents, topics and replies, cards, messages, records and 243 things
found by name. A planted ("golden") entry is what each query is to find first.

**What it finds is held in every gate**, on any machine:
`each_query_of_the_measuring_set_finds_first_what_it_is_to` (`sifting.rs`).
A first marked `today` is what the set found when written, not what was
planted (Q1, Q2, Q3, Q6, Q10, Q18). A change that moves one changes the
test, and says why.

**How it is timed.** The engine's suite is built in the `fast` profile
and its test `timed` run with `SEARCH_COSTS_TO` set. Each query is asked
once to warm, then five times. *Warm* is on the index in memory; *cold*
is on a connection just opened for each query. A run is quiet where the
load was at most an eighth a processor as it began and ended.

**What is not in it.** The factory's search thread and its queue, the
HTTP route (*What a keystroke of the search costs*, below), the client's wait before it asks, and the network. Nor how
long indexing takes. What the owner feels is all of it; an API-level
figure is a measure of its own.

**Held** in `[search]` of `build-budget.toml`: each group's p50 and p95,
cold and warm, from the last quiet run. A group with no figure fails, so
that a group added is given one.

**Where it stands** (2026-12-11, after cards 1300 and 1303). Finding ranks
the pool first and reads only the page kept, and the words index keeps each
word's first one to three letters (`prefix = '1 2 3'`). What is found is
the same byte for byte as before both.

Warm p50 of the short group: `a`
3.7 ms (was 400), `se` 2.5, `sea` 3.3. Every group's warm p95 is under
23 ms, where it was 109 to 415 ms.

**Parts of words only as a fallback** (2026-12-12, card 1302). The parts
index is now asked only where the words find too few to fill the pool, or
where what is typed has no spaces (`fts::rank`). What is found is the same
byte for byte on the set and 54 more askings. Warm p50: `search` 5.5 to
2.3 ms, `arch` 3.2 to 1.0, documents 7.3 to 3.4. One and two letters were
unchanged (about 4 and 3 ms). The rule is held by `parted.rs`; the full
figures are in the [archive](archive/build-history.md#parts-of-words-as-a-fallback).

## What a keystroke of the search costs

After card 1302 the engine answers the measuring set in 1 to 10 ms, and
was no longer where a keystroke of Ctrl+K went (card 1344). Every keystroke
still asked the route's lookup by name (`served::named`): every project,
channel, person and agent, and of the runner the 500 newest processes and
the 200 newest runs, each row read whole (its text, its params and its
state; a run's event and outputs), of each project's conductor one after
the other, whatever was typed; then the engine with its readers, then the
index's status. Each part is now measured where it is answered, as
`search.answered` by `step` (`named`, `written`, `status`, `whole`), so
what a keystroke costs in a factory in use is read from `/api/metrics`.

```sh
KEYSTROKE_COSTS=1 cargo test -p api --test suite keystroked::the_time -- --nocapture
```

seeds a factory of forty projects of sixty processes each (2,512 with
those every factory has), 120 channels with 360 messages, twenty agents
and some 2,600 runs, and says each keystroke's time over HTTP and by part.
It was run on 2026-12-12 in the debug build at a load of 15 to 31 on 32
processors (busy, before and after alike). The parts before were timed
by hand in a first measure of the same size (thirty agents and no
messages), each asked alone beside the route; in ms, the keystroke `a`:

| Part | Before | After |
|---|---:|---:|
| projects | 1.4 | 1.0 |
| channels | 0.8 | 0.4 |
| people | 0.2 | 0.1 |
| agents | 0.4 | 0.2 |
| processes | 31.8 | 1.8 |
| runs | 10.9 | not read |
| by name, all of it | 49.1 | 3.4 alone, 6.1 in the route |
| written in things (the engine and its readers) | 1.7 | 2.6 |
| the index's status | 1.0 after the rest | 4.0 beside the rest (0.1 alone) |
| the route, whole | 57.9 | 8.8 |

And over HTTP, the p50 of seven asks each, before and after:
`a` 42.9 and 12.6, `se` 50.0 and 13.5, `search` 41.0 and 15.8, `proj1` 47.7
and 12.0, `hello` 48.4 and 10.1, `run` 51.9 and 15.0, the beginning of a
run's id 53.4 and 12.2. Before, the time grew with the projects: twenty
projects of forty processes each came to 25 ms over HTTP, and forty of
sixty to 55.

**What was changed.** Of the runner only what each process and run is
called is read (`runs::called`: id, behaviour, key, project and when it
was made; a run's id, instance and when it began), the same rows in the
same order. Every conductor is handed its read at once, each on its own
database's thread (`Engine::called`, `Engine::runs_called`). Runs are
read only where what was typed may begin a run's id (each word a beginning
of `run_`, or `run_` and more): a run is called by its id alone, one
word, so nothing else typed can find one. Each kind of thing found by name
is read at once beside the others, and the index's status beside the
whole answer. What is found is the same: the API suite's
`keystroked.rs` reads every process and run whole, as before, for twenty
askings (one and two letters, words, a project's name, an agent's, a run's
id whole and begun, an instance's id, `project:` and `kind:`) and holds
the route's answer to it, hit for hit. Nothing is kept from events: the
names are read as they are now at each keystroke, so nothing can fall
behind what happened.

**Held** in `[keystroke]` of `build-budget.toml`, by figures counted and
not timed (the machine's), in every gate: what `a`, `se`, `search` and a
project's name ask of the journals' databases on a factory of eight
projects, the pieces of work and SQLite's own steps, and that both are the
same beside 300 runs more. Before, `a` came to 25 pieces of work and
18,927 steps, 21,292 beside the runs; after, 16 and 5,017, the same beside
them. A list read whole again, a row read with everything it holds, or a
conductor asked twice is a figure over.

**What is left.** The engine on a large index (1 to 10 ms, *What a search
costs*) and HTTP. `Projects::list` looks at each project's folder for its
repository, a millisecond at forty projects, beside the processes and so
not what is waited for. The client waits 40 ms after the last key before
it asks (`TYPING`, card 1301), drops the answer of an ask overtaken by a
key, and shows what it holds of projects, channels and pages at once; the
daemon still answers an ask the client dropped. With the route at some
10 ms the wait is most of what is felt between keys and an answer; it was
not changed, as nothing here measured the client.

## What a card is held to

What one card costs is held to a budget, as a build's time is: `[card]` of
[build-budget.toml](../build-budget.toml), and the test
`what_a_card_costs_the_factory_is_held_to_its_budget` in the API suite
(`crates/api/tests/suite/costed.rs`), which runs with every gate.

**How.** It works cards through the fleet that ships, with stand-ins for a
worker and two reviewers, on a clock that stands still. A first card warms
the tables and is held to nothing. Then three, one at a time, each in a
factory at rest before and after:

- `plain`: worked, reviewed by one seat, merged and done;
- `command`: the same with a row of `segments` that runs a command in its
  round before its work is kept (`std/run` at 15);
- `council`: the same with a second review of two seats, both of whom have
  to approve (`std/review` at 15).

A fourth card is reviewed by the behaviour `std/review@12` in Rust, held to
no more than the same card reviewed by the text (`behaved_*`).

**What is held.** Each card is held, as a ceiling, by figures read from
what the journal counts, never from a clock:

| Figure | What it is |
|---|---|
| `events` | Everything said, in every journal, what is passed on and not kept among it |
| `stored` | Of those, what the journals keep |
| `instances`, `runs` | `instance.started` and `run.started` |
| `done` | Pieces of work the journals' databases did (`Db::done`), but for what is counted apart |
| `writes`, `commits` | Of those, the ones that wrote, and the commits that wrote to a log |
| `frames` | Frames written to the project's log (`Db::logged`); a frame is a page and its head |
| `decided` | Bytes of what the card's steps decided, as kept |

Events, instances, runs, pieces of work and writes are the same in every
run, on any machine: what is said goes by what the texts say. Frames move
by a few, with where a page splits. Each budget is five in a hundred over
the most seen, rounded up.

**What is counted apart.** Some of a card's moment is the factory's,
whichever card it falls in, or comes about by which of two things came
first. Each such piece is measured as itself and taken out:
`runner::PLACES_KEPT`, `runner::WRITTEN_BESIDE`, `runs::LOOKED_UP`,
`journal::READ_BACK`, `agents::TURN_LOOKED_UP`, `agents::TURN_WAITED` and
`studio::history::LAST_READ`. A failure says each count by itself.

**When it fails** it says which figure of which card grew, by how much,
and what wrote. Run the test with `--nocapture` before the change and
after, and read whose writes moved. A figure that grew for something worth
having is raised with a sentence beside it; one that came down is written
down too, so the gain is not given back unnoticed.

A second test holds that a card costs the same beside 254 cards as beside
four, by every database's own steps
(`what_a_card_costs_is_the_same_beside_three_cards_as_beside_two_hundred_and_fifty_three`).

## What one card costs

How a card was first taken apart, on 2026-11-20: by thread, by file, by
the log's own frames, and by which table, index and call site each commit
touched. That is where to look when a `[card]` figure grows and its cause
is not plain.

The method, in short. Each thread's `wchar` and `write_bytes` from the
daemon's `/proc`. The `-wal` file's frames read from its headers. Pages
named with SQLite's `dbstat` on a copy taken at rest. The daemon's own
`metrics db.work --by db,caller,kind`, and every event said, by topic.

Counts and bytes are trusted; times are a second figure on a shared
machine. Twenty cards were 114.75 MB written then, where a comparison of
2026-11-15 had them at 225 MB. The full log is in [the archive](archive/build-history.md).

## A day at 30,000 merges: the rate

What one card costs is a card at a time in a factory at rest. A factory at
work is held to a rate: so many cards a second made ready, kept up all
day, with many agents at once. 30,000 merges a day is 0.35 a second.
`cargo xtask rate` measures that, on the program as it is released:

```sh
cargo xtask rate                       # the baseline: six steps of ten minutes, about an hour
cargo xtask rate --steps 0.35x100,2x100 --span 10m --out FILE
```

**How a step runs.** Each step (`RATExIN_FLIGHT`) is a factory of its own
under `target/rate/`, with its own address, home and data. It runs the
release build and stand-in agents (no model, no agent's program). Its
project's repository is a team's size: 1,000 files in fifty folders,
300 commits (`--files`, `--history`).

Cards are added ready at the rate for the span. Each goes the whole way:
a worker changes a file, a reviewer approves, the branch is merged into
`main`, and a command laid in after the merge tells the tool the card is
through. Workers are kept enough for the step's cards in flight, a fifth more.

**What is read.** Each figure is of the step's steady window. The daemon
is read from `/proc` each second: processor, what its threads wrote,
resident memory, its busiest thread. Its own `mw metrics` give its
databases' writes and its steps' time by action.

`/proc/<pid>/io` also holds what every program the daemon started wrote,
git among them, so that is kept beside as "with git". A step held when
merges kept within a twentieth of the rate, nothing piled up in flight,
and no card waited for a worker. All of it is kept in the run's JSON.

**The baseline**, release `67fab12b`, ten minutes a step, each in a lane of
eight processors, the machine at a load of 5 to 15:

| step | held | merged a second | in flight, start → end | factory's share, median / p99 | daemon's processor (a card) | written a card, own (with git) | journal a card | db writes a card | events a card | memory, start → end |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0.1/s, 10 | yes | 0.10 | 11 → 11 | 0.51 / 6.20 s | 0.04 (0.40 s) | 3.1 (8.0) MB | 1.30 MB | 242 | 232 | 87 → 79 MB |
| 0.35/s, 100 | yes | 0.35 | 100 → 101 | 0.54 / 2.19 s | 0.14 (0.41 s) | 3.0 (8.0) MB | 0.47 MB | 252 | 232 | 209 → 225 MB |
| 1/s, 100 | yes | 1.00 | 100 → 102 | 0.46 / 3.68 s | 0.51 (0.51 s) | 3.0 (9.0) MB | 0.32 MB | 254 | 239 | 224 → 262 MB |
| 2/s, 100 | no | 1.76 | 101 → 224 | 2.55 / 75.35 s | 1.09 (0.62 s) | 3.4 (10.9) MB | 0.32 MB | 272 | 268 | 232 → 349 MB |
| 3/s, 100 | no | 2.22 | 101 → 519 | 26.30 / 135.88 s | 1.83 (0.82 s) | 4.2 (12.8) MB | 0.40 MB | 333 | 312 | 242 → 422 MB |
| 3/s, 500 | no | 0.73 | 519 → 1433 | 127.00 / 301.96 s | 1.05 (1.44 s) | 10.6 (21.5) MB | 1.52 MB | 680 | 584 | 814 → 1451 MB |
| 3/s, 1000 | no | 0.55 | 981 → 1641 | 122.50 / 240.79 s | 1.37 (2.50 s) | 16.3 (27.5) MB | 3.03 MB | 832 | 732 | 1420 → 2022 MB |

Per-card figures of a step that did not hold read high: fewer cards merged
than were worked. `cargo xtask rate` writes its own table of each run's
steps (`xtask::rate::table`).

**The first limit was one turn for git per repository.** Every git write
in a project took one lock, so four actions of every card queued behind
each other: about 2.4 cards a second at most.

Card 508 (2026-12-02) gave
each card's place its own turn; only the merge into the project's branch
takes the repository's. That is expected to raise the ceiling to 15 or more
a second, and is not yet measured with `cargo xtask rate`.

**What a day at 0.35 a second comes to**, from the baseline: 3 MB written
a card (8 MB with git), about 240 GB a day with git. The journal grows 10 to
14 GB a day. Some seven million events and as many database writes. Memory
grows with cards in flight, not cards done: 1.3 to 1.4 MB a card in flight.

**What was done since, each a card** (the logs are in the archive):

- *Fewer gits a card* (card 509, 2026-12-03): `place.follows` is handed the
  merge it follows up, so it no longer reads every merge there is, and a
  card asks 43 gits where it asked 46.
- *The events a card keeps* (card 510, 2026-12-03): what the runner says of
  its own steps and runs is passed on and not kept; a card keeps some 60
  of the 232 events it says.
- *A minute in which nothing merges* (card 512, 2026-12-03): the stalls
  were the machine waiting on its disk, not a lock in the daemon.

## A start of a factory in use

The owner's factory once took four to six minutes to come back up (card
862). A start now says where its time goes, phase by phase, as it ends
each (`served::started`). `up` prints it, `status` says it,
`system.started` carries it, and two times are measured
(`system.start.answered`, `system.start.taken_up`):

```
started  Started answering in 0.37 s (studio 0.10 s, actions 0.06 s, blueprints 0.05 s), everything taken up in 1.2 s (instances 0.61 s, boards 0.08 s, own parts 0.07 s).
```

**A factory of the owner's size starts in about a second, whatever its
journal holds.** Ten projects, 38 agents, 348 live instances: a first
answer in 0.2 to 0.7 s and everything taken up in 0.6 to 1.7 s, with a
journal of 1, 3 or 9 GB. Nothing of a start reads old steps, and memory
does not grow with the journal.

**What made a start of minutes was work in hand, not history.** With
thousands of cards ready, a start waited on the agents' turn at choosing,
once for each agent. It now reads without that turn. Half of a start is
taking up instances one after another.

**Held** by `cargo xtask reinstall`, which plays a start of that size and
holds it to `[start]` of `build-budget.toml`: 0.21 s to answer, 1.0 s to
take everything up and 241 MB at most, in a `dev` build. The full log is
in [the archive](archive/build-history.md).

## The simulation's own thread and its turns

The API suite is bound by its processors, and the simulation is most of
it. Half of a play is setting up the factory its scenario needs. On
2026-12-03 (card 555), measured as two programs side by side in lanes of
their own:

- **The longest scenario was waiting on its own thread.** A follower of the
  journals copied its whole list at every event, and a count started from
  the first place each time. Now the follower copies only what is new and
  the count goes on (`Play::tally`). The chain of trains went from 71.3 s
  to about 50 s alone.
- **Eight turns where the suite runs four tests at a time.** On the hosted
  machines' four processors, a quarter stood idle with four turns. Eight
  is two plays to a processor, as sixteen is on eight. `SIMULATE_TURNS=<n>`
  sets another, for measuring.

Nothing is played or judged otherwise: the same places and the same number
of plays (`PLAYED_TO` is unchanged). Still open: a scenario's factory set
up once and copied for each play, about half a play's processor. The full
log is in [the archive](archive/build-history.md).

## Where the API's suite's time was on 2026-11-26

The suite alone in a lane of eight took about 119 s, its processors 85 to
90 in a hundred busy: the time was work, not waiting. Neither its longest
scenario nor the clock held it.

**The sampler**, there being no profiler here. A few lines of C loaded
beside the test program (`LD_PRELOAD`) set a timer on the process's
processor time (`setitimer(ITIMER_PROF)`). At each tick they write the
running thread's stack (`backtrace()`), named afterwards by `addr2line`.

What a test starts (git, some 21,000 times in the simulation) is counted
by a second library loaded the same way. The changes it led to, measured
in alternation, are in the archive with the samples. The full log is in
[the archive](archive/build-history.md).

## Where the API's suite's time was on 2026-12-14

The suite was 491 s of the 632 s every test took (8 processors, a line of
`docs/build-history.csv`). Its 2,221 tests summed 3,920 s, so the 8
processors were the bound. The 72 scenarios played stopped at each place
summed 2,243 s; the 2,149 other tests 1,677 s, half of them under 0.4 s.

Sampled on 8 processors (the sampler above), the process's own processor
time was a fifth the rig's and not the behaviour's (card 1446):

| Where | Of the samples |
|---|---|
| Reading the system's roots for TLS, again for each client a node built | 9.1% |
| Each node compiling every JavaScript blueprint it ran, and its cases | 7.5% |
| A debug build checking each event against a copy of every event there is | 2.5% |
| The rest of a node's start: the router 2.5%, its databases 0.9% | 3.0% |

The first three were the same work done again in every node of one
process. Each is now done once a process: `link::tls` makes one TLS
configuration, `modules::script::limited` keeps what a text loaded to, and
the check finds a package's event alone and looks topics up in order. The
third was sized from a second sample, taken after the first two were mended.

| Run, 4 processors (`taskset`), the suite's program alone | Wall | Processor |
|---|---|---|
| Before, beside a sampled run (load 11 to 14) | 1,033 s | 3,510 s |
| Before, alone (load 9 to 14) | 918 s | 3,158 s |
| After the roots and the texts, beside a sampled run | 920 s | 3,165 s |
| After all three, alone (load 4 to 9) | 728 s | 2,385 s |
| After all three, alone (load 10 to 13) | 691 s | 2,363 s |

Alone, at the same load, the suite took a quarter less on four processors:
918 s before and 691 s after, its processor time 3,158 s and 2,363 s.

No test was taken out or made to hold less: 2,221 passed in each run. A
daemon gains the same once per start: three clients' roots and every text
it loads. What is left is the behaviours' own work: running JavaScript
(each call a fresh instance) and the journal's databases.

## Why the same tests take longer than on 2026-12-14, measured 2026-12-31

Every test took 796 s where it had taken 529 s, on the same eight processors
(card 2004). About half of the 267 s are tests that are new. The rest are the
same tests: the API's same plays took 42% longer, and the runner's 14%.

**How it was counted.** A few lines put into both sources for the trial read the
processor time of a thread and of the process (`/proc`). They counted each
question to a database, each step, each start and each git. They were taken out
again. No sampler was loaded: a lane may not call a C compiler.

**The runner's suite: its own rig, and not the runner.** The same plays took 131 s
of the processor in two of its modules then, and 154 s now.

- Each play made every stand-in behaviour of the suite anew, and there are more
  of them now: 16.5 s then, 27.5 s now. They are made once a process.
- Each play ran every step of its journal: 10.5 s then, 12.6 s now. It is a copy
  now, as the API suite's are (`journal::template`), which takes 0.1 s.
- The conductor itself took the same, within a second or two.

The whole suite, eight tests at once, went from 31.9 s (twice) to 25.5 s.

**The API's suite: the daemon does more.** What grew is spread over many things.

| Processor time, a run of each | December 14 | December 31 | Mended |
|---|---|---|---|
| 40 nodes started and stopped | 2.2, 2.2 s | 2.8, 2.7 s | 2.5, 2.6 s |
| One with a project, started 40 times | 8.5, 8.6 s | 10.2, 10.1 s | 10.3, 10.3 s |
| A card moved out of review, 30 plays | 42.6, 45.1 s | 53.4, 54.2 s | 55.2 s |
| A file connected, 43 plays, no card | 21.0, 18.8 s | 26.5, 30.6 s | |
| A card's round, 5 plays | 7.0, 6.3 s | 8.9, 9.5 s | |

- **Git is half of it where there are cards.** Those 30 plays asked git 1,920
  times then and 3,813 times now. The gits took 5.1 s and take 8.9 s, and the
  steps that start them 1.2 s more.
- The largest single asker is new: the branches are listed (`git for-each-ref`)
  each time the repository says anything of it changed, 893 times in 30 plays.
- **A start is the other.** One with a project takes 41 ms of the processor more,
  213 ms then and 254 ms now, and 59 of them are in that scenario.
- The databases are asked a tenth more often. Each answer takes what it did.

**What was mended there.** The Rust behaviours that ship were made anew by each
node, 0.4 ms then and 3.4 ms now. They are made once a process. That shows in a
bare start, and is lost in the noise of a scenario.

**What was not.** The rest is the daemon's own work and not the tests'. Listing the
branches once where they are listed twice took the 893 to 690, and showed in no
run's time, so it was taken out. Each node still builds its router anew, 14 ms of
a bare start then and now.

## The offline gate on four processors, 2026-12-14

The owner's run of the offline gate took 944.5 s on a machine of fewer
than sixteen processors, the API and CLI suites one after the other. An
audit of it led to three cards, measured here (cards 1466 to 1468).

- **The CLI suite's processes** (card 1466). A command read every root
  for TLS to ask the factory on this machine over plain HTTP: 25 ms and
  11.5 ms of processor a command before, 14 ms and 2.9 ms after.
- Its nodes are made as copies and hash with the least, its daemons wait
  for no disk and make no workspace, and its two longest tests ask
  several things at once.
- **Once a process** (card 1468). A copy of a test's database is written
  from an image, outside the lock every kind shared, and asks nothing of
  its steps again.
- **Two programs side by side** under sixteen processors, the scenarios
  begun first, and four threads for each runtime a test asks for (1467).

| Run, `--only offline` on 4 processors | Load | Gate | API | CLI | Processor |
|---|---|---|---|---|---|
| Before (480b68409) | 15 to 17 | 963 s | 852 s | 110 s | 3,346 s |
| Cards 1466 and 1468, one program at a time | 14 to 16 | 871 s | 792 s | 78 s | 2,950 s |
| And 1467, two side by side | 9 to 13 | 827 s | 827 s | 122 s | 2,860 s |
| Before again | 11 to 12 | 843 s | 752 s | 90 s | 2,909 s |
| Before, beside the next at once | 17 to 18 | 918 s | 823 s | 94 s | 3,216 s |
| After, beside the one before | 17 to 18 | 885 s | 885 s | 115 s | 3,099 s |

Two runs of the same build differed by 120 s at loads five apart, more
than the cards saved. Run at once, at the same load, the gate took 4% less
and its processor time 4% less; the CLI suite alone took a quarter less.

The audit's larger figures did not hold: what is left is the behaviours'
own work and the journal's databases. The copies' part was not measured
apart. The router built for each node (2.7% of the samples) is still so:
its layers are set route by route, around the routes and not the fallback.

### Two trials that did not pay, 2026-12-15

Two more changes of the same audit were tried on the offline gate, held to
four processors, one run at a time and interleaved. Both were taken out.

- **The hot outside crates optimised** in the dev profile (card 1469):
  serde, axum, hyper and their family, rustls's, wasmtime's runtime parts,
  hashbrown and indexmap at `opt-level` 3. Most of them are generic, and
  generic code is compiled in the crate that uses it, at that crate's level.
- **A stopped play looked at only when quiet** (card 1470): `came_to` asked
  once the databases were still for a lull, not in every lull of 40 ms.

| Three runs each | Gate | Mean | Processor, mean | Load as each began |
|---|---|---|---|---|
| Before | 812, 1,015, 883 s | 903 s | 2,880 s | 3, 11, 13 |
| Crates optimised | 898, 908, 898 s | 901 s | 2,994 s | 14, 36, 17 |
| Looked at when quiet | 842, 943, 923 s | 903 s | 3,033 s | 16, 30, 12 |

Two runs of one build differed by 203 s, so a saving of a few percent
could not have been seen; none showed. The trial was stopped at nine runs,
before the clean build and the restart faults were measured.

## A cached reload

A reload in the desktop window or a browser kept the loading screen up
(card 1318). the classic client's `scripts/reload.mjs` plays it on a factory of 25 projects
and 70 agents, five reloads at the machine's speed and at four times
slower, held to `[reload]` of `build-budget.toml`.

Three cards took it from 0.4 to 1.3 s down to under a tenth of a second
at 1x:

- *Card 1319*: the page is drawn without waiting for the agents, and
  `/api/agents` asks one question a file where it asked one an agent
  (`Agents::at_hand_of_each`; held by the API suite's `agentslisted.rs`).
- *Card 1320*: the first reads are made once each, the reader's settings in
  one `GET /api/together`; a reload makes 24 requests where it made 37.
- *Card 1322*: the loading screen goes as the view is drawn and takes no
  press as it goes (`booting.mjs`).

Card 1321 made the client's first script 2,290 kB where it was 3,149 kB, so
a first load over a remote link fetches 238 kB less. At 4x what is left of
a reload is running the client's own script. The full log is in
[the archive](archive/build-history.md).

## The rules

Each rule says what it is, what holds it, and why.

### Debug info is line tables only

`[profile.dev] debug = "line-tables-only"`. *Old:* 80.5 % of 46.6 GB of
test programs was debug sections; with line tables only, 46.5 %.
Backtraces keep their `file:line`. The saving is disk, not time: builds
were not waiting on the disk.

### No `lto` or `codegen-units` in the dev profile

*Old:* `lto = "thin"` in dev was 19.4 times slower. Setting
`codegen-units` at all cost about 8 s, since host and target builds
stopped sharing 64 dependencies. A profile key that looks harmless can
double work: leave the dev profile alone unless a measurement says otherwise.

### One test binary per crate, and libraries are not built twice

Held by the `manifests` gate: tests live in `tests/suite/main.rs` plus
modules, and every library sets `test = false` and `doctest = false`.

*Old:* folding 289 test targets into 29 took the target directory from
46.0 GB to 8.2 GB, and the cold compile and test run each 30 % down.
It is safe only for tests that change no process-wide state; here none does.

### Tests do not sleep

Held by the `sleeps` gate. Time is `kernel::Clock`; tests use
`ManualClock` and wait for events. *Old:* of some 771 s of test run, about
650 s was waiting, mostly deadline-and-poll loops.

### The database library keeps no count of the memory it has in use

Said in `.cargo/config.toml` (`LIBSQLITE3_FLAGS`), and held by a test of
the journal's suite that asks the library how it was built. The count
takes one lock for the whole program at every allocation, and each
database here has a thread of its own.

*Here,* 2026-11-19: the runner's suite on 32 threads went from 123 s to
32 s, and the agents' from 7.4 s to 1.1 s. Nothing reads the count.
Windows and macOS were checked from here with the flag
(*Checked for other systems, from this one*): the library reports `DEFAULT_MEMSTATUS=0`.

### A factory made for a test does not wait for the disk

`journal::disk`. A factory that is run always waits for its file to be on
the disk. A test cannot hold any of that, so a factory made for one says
it does not wait: `Db::open_unwaited`, `Config::disk`, or
`JOURNAL_DISK=unwaited` for daemons a suite starts. A daemon that is run is never told.

*Here,* 2026-11-19: one small test of the runner's took 15.1 s waiting for
the disk and 1.73 s not, for the same processor time. The journal's own
suite, and whatever holds a file to the disk by a way of its own, still waits.

### The plays of one test are made several at a time

`abreast.rs` for the runner's plays: twice as many at a time as the
program runs tests. `at_once` in the API suite's `simulation.rs`: sixteen
where the program runs five to sixteen tests at a time, eight where more,
four where four or fewer.

The simulation's tests are begun first, under a module name that sorts
before the rest (`abreast`), so their plays run beside the other tests. A
test holds both ways of making plays to the same plays.

### The tests that drive the whole product are run once

Held by `xtask/src/suites.rs`. The gate builds every test program in one
build, then runs them itself. The `test` gate runs every crate's but `api`
and `cli`; the `offline` gate runs those two with no network. Run once
where they ran twice, the gate was 45 s where it had been 61 s.

All are built in one build because asking cargo for some crates' tests
changes their dependencies' features. `cargo xtask check --changed` runs
only what a change touches, and takes a change outside every crate to
affect everything: tests in half the crates read the notes and examples.

### Test programs run side by side, and a large one as several processes

Held by the same code and `xtask/src/sharing.rs`. On 16 processors or
more, the gate runs programs side by side on eight threads each, and one
with more than 64 tests as up to four processes. The gate went from 45 s
to 16 s with nothing to rebuild. On fewer, nothing is shared out and two
programs run side by side, a thread for each processor each: the CLI
suite no longer waits for the API's (card 1467).

A program whose tests each start a daemon gets no faster past a dozen
threads. Every test is in exactly one share, and the gate counts: a
program that says 251 tests and ran 249 fails.

### What the tests leave running is looked for

Held by `xtask/src/left.rs` and `leftover.rs`. `test` and `offline` read
what runs before and after the test programs. They fail for what is new,
is this checkout's, and has nobody waiting for it, naming the crate whose
tests left it (`TESTS_OF`).

The gate ends nothing. `cargo xtask left` lists what nobody waits for. A
look costs some twenty milliseconds. On a system with no `/proc`, the
gates say it was not looked for.

### The suites played another way are a command, and no gate

Held by `xtask/src/waying.rs`. The gates play every suite as a daemon
does. Three other ways matter too: `one` (every project in the factory's
journal), `own` (each runner play a project with its own journal) and
`gathered`. A fourth, `ungathered`, runs the journal's suite alone.

```sh
cargo xtask ways              # all four, one after another
cargo xtask ways one          # or those that are named
```

Each way is a run of every test again, so none is a gate. Run them before
changing where anything is kept or how the journal commits. They exist
because 32 tests once came to fail under `one`, unseen for weeks.

### Small crates, layered one way

Held by the `layers` and `size` gates: 1,000 lines a file, 25,000 a crate.
This is the fix no setting can make for a compiler process too big for the
machine and an edit that rebuilds everything. *Old:* a build's peak memory
was its biggest compiler process, 6.2 to 6.5 GiB.

### Dependencies are declared once, with their features

Held by the `manifests` gate: only the root `Cargo.toml` names versions
and features. Two crates asking for different features of one dependency
compile it twice. A dependency is weighed before it is added: what it
brings, and whether it changes anyone's features.

### Build scripts watch only what exists, and never the clock

Two build scripts exist. `brand` watches `brand.toml`. `precompiled`
watches the JavaScript engine's file and its settings, and reads nothing
of the environment but what cargo sets (`TARGET`, `OUT_DIR`). *Old:* a
script that watched `.git/HEAD` made every build in a git worktree a rebuild.

### The JavaScript engine is compiled as the program is built

`crates/precompiled/build.rs` compiles the engine (1.3 MB of WebAssembly)
to machine code for the target. The program loads it from its own file
(`precompiled::built`, `Module::deserialize`, about 3 ms). That load is the
workspace's one `unsafe`. Nothing is kept on disk beside the program.

*Here,* 2026-12-02: a daemon ready went from 1.8 s to 0.1 s, and the command
line's suite from 80 s to about 30 s. It costs the build a second copy of
wasmtime and Cranelift from nothing (about 170 s of processor in dev), and
the program 5.0 MB.

`mw metrics blueprint.engine --by kind` says which engine a node had:
`built`, or `compiled` where the build could not make it. A target the
building machine's Cranelift cannot serve (`aarch64-apple-darwin` from
here) compiles the engine as it first needs it.

### An optimised profile for machines that rebuild all day

`[profile.fast]`: `release` without link-time optimisation, 16 codegen
units, incremental. `cargo xtask install --fast` uses it; an install with
nothing said builds `release`, as a package does. *Old:* a one-file
rebuild took 35 s instead of 284 s. *Here:* 49 s against 63 s from clean.

### Incremental compilation is left on for people

The dev profile does not set `incremental`, so it is on. *Old:* touching
one module went from 73.3 s to 16.1 s with it; it costs 6.6 % on a clean
build. Use `CARGO_INCREMENTAL=0` for a one-off clean build where that matters.

### Configuration is not compiled

Blueprints and the client are read from disk while the daemon runs. The
most common change, to how work is done or how it looks, rebuilds no Rust
and restarts nothing.

`cargo xtask changes` says how far the history bears that out. It puts each
commit in one group by the files it touched: `rebuild`, `client`, `text`
or `notes`. It prints a row a week with the share that were `rebuild`.
`--since` begins later: `cargo xtask changes --since "2 months ago"`.

## Tried here on the tests, and not adopted

Measured on 2026-11-15 against the API suite, which got no faster past
twelve threads. That finding became the rule of running it as four processes.

- **Every dependency optimised.** No change: the time is in this
  repository's own code.
- **The dev profile at `opt-level = 1`.** A fifth off the tests, for a
  build from nothing nearly twice as long.
- **Another allocator.** 22 s to 18 s on 32 threads, not on fewer.
- **Scratch folders in memory.** A fifth off on four and eight threads.
  Not adopted: a killed test program would leave its folders in memory. It
  is the lever for a hosted machine with a slow disk.
- **More threads than processors, on four processors.** A quarter off, but
  every test slower beside the others. The first thing to try for the hosted gate.
- **A limit on one test's time.** It either fails for no reason or catches
  nothing; the whole run is held to a budget instead.

Two items once here were adopted later: the database library's memory count
and not waiting for the disk (both under *The rules*).

## Tried on the old codebase, and not adopted

So that nobody spends a week finding out again.

- **sccache.** Never showed a hit: workspace crates compiled incrementally
  cannot be cached.
- **A faster linker (mold).** No verdict; the reason for wanting it (the
  disk being the limit) was shown false.
- **`split-debuginfo = "unpacked"`.** 17 % fewer bytes; no time saved.
- **No debug info at all in tests.** Every `file:line` gone from
  backtraces. Rejected for that.
- **Incremental on cold builds.** 6.6 % slower in total.
- **`cargo-sweep` by age.** Deletes old third-party artifacts still needed,
  and keeps the workspace's own.
- **`cargo nextest`.** It helped (39.5 % off) but had to be installed
  everywhere. The gate here does what it gave: programs side by side.

## A test that fails now and then

A test that fails once in fifty runs fails for an order of two things a
machine with processors to spare never comes to. Run alone, it passes.
More of the test at once than there are processors brings the order about:

```sh
cargo xtask crowd conductor begun::a_test_named_whole   # forty runs, four at once, held to two processors
cargo xtask crowd api rows::another --times 200 --at-once 6 --cpus 2 --limit 120
```

The test program is the gate's, from the same build, run from its crate's
folder. Everything a failed run printed is kept under
`target/xtask/crowd/<crate>/<test>/`. The last line says how many ran and
how many failed, and the command fails where any did.

It takes none of these for a pass: a name that is no test (name it whole,
with its module), a run that ran no test, or a run past its time
(`--limit`, ten minutes by default). Each run is told which it is
(`CROWD_RUN`), and a test's waits say what there was when they ran out.

Where crowding alone does not bring a failure about, hold back the part of
the daemon the test reads behind, in a copy built for that and never
committed. A pipeline's version read once as 1 passed 124 crowded runs; with
the keeper of histories held back 150 ms an event it failed every time
(card 1448).

## Checked for other systems, from this one

Nothing here has been run on macOS. The workflow that would build and test
on either system (`.github/workflows/elsewhere.yml`) has not been run. On
Windows the suites were built and run by hand (*Run on Windows*, below).
What would not compile there is asked of the compiler on Linux:

```sh
rustup target add x86_64-pc-windows-msvc aarch64-apple-darwin
cargo check --workspace --tests --target x86_64-pc-windows-msvc --target-dir target/win
cargo check --workspace --tests --target aarch64-apple-darwin --target-dir target/mac
```

A check makes no program, so none of the other system's libraries is
needed. Two dependencies build C even to be checked; they are given a C
compiler and archiver for the target (`CC_<target>`, `AR_<target>`), and
`zig cc` stood in for both. On 2026-11-19 both checks ended with no error and no warning.

That says the code is written for both systems, nothing more: not that a
program links or starts there. No gate asks it, so a change may undo it
unseen. The usual way is a test using a Unix-only helper without being
marked so itself.

A package for another system is made from here for trying there, never
for a release:

```sh
cargo xtask package --target x86_64-pc-windows-gnu --cargo-build zigbuild --no-window
```

`--target` is handed to cargo and names the package. `--cargo-build` is the
word cargo is asked in place of `build` (`cargo zigbuild` here).
`--no-window` leaves the window's program out. Nothing in such a package
is run where it is made.

**What is still Unix's.** A test that rests on what only Unix has is marked
`cfg(unix)`, with a sentence saying what it needs. On 2026-11-20 Linux ran
2,265 tests and Windows compiled 2,047. What is Unix's, by what it needs:

- **A wall**: held by `bubblewrap`, and nothing holds one on Windows.
- **A program that is a file of a Unix shell**, made a program by its mode:
  owed a stand-in program in its place.
- **A daemon run as a process of its own and stopped by a signal**: the
  command line's rig (`daemon.rs`) and the modules that stand on it.
- **The tooling's stand-ins for a build**: `crowd.rs`, `install.rs` and
  `package.rs` of `xtask`.
- **What only a signal, a named pipe, a link or a file's mode says**, and
  `std/log-feed`, the one blueprint that ships which needs `tail`.

### Run on Windows

On 2026-11-19 every suite was built on Windows 11 by that system's own
toolchain and run there, by hand. Every one of the 1,838 tests compiled
for Windows passed:

| Crate | Tests on Linux | Compiled for Windows | Passed there |
|---|---|---|---|
| `api` | 551 | 531 | 531 |
| `conductor` | 391 | 391 | 391 |
| `blueprint` | 162 | 162 | 162 |
| `studio` | 146 | 144 | 144 |
| `journal` | 110 | 110 | 110 |
| `hosting` | 104 | 96 | 96 |
| `agents` | 154 | 75 | 75 |
| `xtask` | 104 | 74 | 74 |
| `gateway` | 65 | 64 | 64 |
| `cli` | 108 | 56 | 56 |
| `blocks` | 36 | 36 | 36 |
| `deciding` | 35 | 35 | 35 |
| `runs` | 22 | 22 | 22 |
| `kernel` | 20 | 19 | 19 |
| `comparisons` | 18 | 18 | 18 |
| `kv-cache` | 6 | 5 | 5 |

On 2026-11-20 they were run again the same way: all 2,047 compiled for
Windows passed, and nothing was left running. The stand-ins for agents'
programs are one program now (`crates/hosting/standin/main.rs`), the same
on every system.

What those runs found in the product:

- Windows says a file kept open was written to only once until it is let
  go. So there the daemon reads the output of what is at work four times
  a second as well as being told (`docs/architecture.md`, *Being told,
  not looking*).
- A daemon told to listen on every address now says this device's own
  address, on every system: Windows will not connect to `0.0.0.0`.
- A connection to an address nothing listens at is refused after about
  two seconds there, where Linux refuses at once. A command that finds no
  daemon says so after two seconds.
- That system's shell puts what a `%NAME%` holds into a line before reading
  it, so a user's line must name a program that reads the variable
  (`hosting::script`, `docs/status.md`).
- A program whose group is let go of ends with code 0 there, as one that
  ended well does.
- A folder with an open file cannot be renamed there, and git checks files
  out with that system's line endings unless told not to
  (`docs/working/testing.md`).

## The dated logs

Kept whole, with their figures and how each was found, in
[archive/build-history.md](archive/build-history.md):

| Log | What it found |
|---|---|
| Where this repository stands, 2026-11-10 to 2026-11-20 | The build and test figures as the code grew from 23,000 to 115,000 lines |
| Where the tests' time was on 2026-11-19, and how it was found | A run of 296 s brought to 107 s: the memory count's lock, the disk, plays at once |
| Where the API's and the command line's tests' time was on 2026-11-20 | Most of the difference was the machine; measured in alternation |
| Where the API's suite's time was on 2026-11-26 | The suite bound by work; the sampler; checking texts and hashing made cheaper |
| The column of a thousand cards, 2026-12-02 | A long test begun with the scenarios, not last |
| The simulation's own thread and its turns, 2026-12-03 | The follower and the count mended; eight turns on four processors |
| What one card costs, 2026-11-20 | A card taken apart by thread, file, table, index and call site |
| What a card costs beside many cards, 2026-11-21 and 2026-11-23 | A card's cost made the same beside 254 cards, and beside another table's rows |
| What twenty cards cost the daemon, 2026-11-26 | The daemon's processor and bytes for twenty cards, against a copy in Rust |
| A day at 30,000 merges: the rate, 2026-11-27 | The baseline, the one turn for git, and what would raise the rate |
| The events a card keeps; Fewer gits a card; A minute in which nothing merges, 2026-12-03 | Cards 510, 509 and 512 |
| A start of a factory in use, 2026-12-08 | A start's phases, and what made one take minutes |
| A test's new factory made as a copy, 2026-12-08 | A new node copied from a template rather than migrated |
| The play that stops a discussion everywhere, 2026-12-09 | A long test's time was its queue for turns, not its own cost |
| The client's first load over a remote link, 2026-12-10 | 133 requests and 6.1 MB brought down |
| A cached reload, 2026-12-11 | Cards 1319 to 1322 |
| What a search costs, 2026-12-11 | The first run, and cards 1300 and 1303 |
| Where the API's suite's time was on 2026-12-14 | Roots for TLS, texts and the event check done once a process (card 1446) |
