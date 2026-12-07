# How long a run is kept, round 5 (card mythwright-1031, for mythwright-982)

A design for the @design council. Every `file:line` is at release `70a41610e`. Rounds 1 to 3 were at `4bbfc316c`,
`dce1f64d9` and `7887aa8c4`, round 4 at `8209fda60` (on `70a41610e`); between `7887aa8c4` and `70a41610e` only
`crates/settings/src/fills.rs` moved of the files cited here (three lines added at `:60`, so its lines after that are
cited three on).

## What changed from round 4, and why

Round 4 was approved 7 of 10; fable-1, fable-2 and sonnet-3 rejected it narrowly. Each point of each seat, blocking or
not, is answered in §4b, seat by seat. What changed:

- **A removal carries what it erases** (fable-1's and fable-2's blocker 1). Today a removal knows a comment's words
  only by comparing a run's copy with the event as it is now in `events` (`said_now`,
  `crates/served/src/removed.rs:661-671`; `gone_from`, `:746-753`); where housekeeping has pruned the event (older than
  14 days once a journal holds 50,000 newer, `crates/journal/src/housekept.rs:19-21`), `gone_from` gives nothing
  (`:747`), the run is not found (`:722-724`), and the removal settles as done. **That is a gap in the code today, for every run,
  packed or not**: in a busy journal a comment removed more than 14 days after it was said is cleared from its line and
  its events and from nothing a run kept. Round 5 closes it for unpacked runs now and for packed and deleted runs as
  they come: the write that removes the words keeps them, with the removal, in the removal's own owed row (`words`),
  with the names of the fields that held them in each copy (`fields`) and the runs that may have said them on
  (`from`); clearing reads those, never the event, and they go in the write that settles the removal, overwritten on
  the disk (A6, new card K0, before K1). How it is kept private and when it is let go: A6.
- **What a run said on is followed without its events** (fable-1, fable-2): every run found holding the words is kept in
  `from`, and every copy of something it said (an event whose `source.run` is that run) is found by SQL in unpacked
  runs and through `run_named.said_by` in packed ones (A1, A6).
- **A removal's clearing of an unpacked run holds the project's archive lock** (fable-2's blocker 2, sonnet-3's
  blocker): from reading the run again to its clearing write, and that write clears only a run whose `archived` is
  still null, going the part's way otherwise. Packing therefore never names a part read before a clearing it did not
  see, and a clearing never misses steps packing took (A7). K1 has the race both ways, with the lock and with the lock
  skipped.
- **A night's deleting names the rewritten parts in the write that deletes the rows** (fable-1's blocker 2): the
  deletions file and every rewritten part are on the disk first; one write, waiting for the disk, takes the rows,
  writes `runs_gone` and the night's entry, and names the new parts; the old parts go after. No stop leaves a deleted
  run's line in a part a row names (A4, §5). K3 stops it at each point.
- **The night's Trash entry is a row of the journal that keeps the project's runs** (fable-1: two journals), so the
  deleting write is one file's (A4).
- **Smaller things the approving seats asked for**: A4 says one thing of `run_named` (it stays); the unpacked query
  says `archived IS NULL`; a reader retries while `archived` changes, a bounded number of times, and says a member
  unreadable only when the row still names a file that is not there (A3); a copy holds each project's lock until the
  named files are copied, taking the locks in one order (A8); logs go into the deletions file and come back with a run
  (A4); `runs_finished`'s making is timed on a copy as a hard check before install, said in the upgrade notes (§5);
  the inbox line before the first night is K3's alone; the archive's code is in `runs::archive` and `conducting`
  only calls it (A2).

## The one idea that answers most of round 1

The runner and the pipelines decide from a run's **row**: its status, when it ended and what it gave (`outputs`). They
read a run's **steps** only while it is under way, and for a page. The steps are what weighs (72% of the file, §1); the
row is 7%. So packing takes **the steps of an ended run and its event's data, nothing else**. Every run's row stays
where it is for a year, with a new column that says where its steps went. Every reader that round 1 found reading an
old run reads its row, and finds it as before (§4). Only deleting, after a year, takes a row, and never one of those.

## 0. What is there

- **A run is a row and its steps.** The row is `runs` (`crates/runs/src/schema.rs:30-41`): its instance, flow, status,
  the event that began it, what it gave (`outputs`), when it began and ended, and its project (`:208`, null or empty
  for a run a program from before wrote, reached through its instance). Each step is a row of `steps` (`:45-57`).
  `runs` has two indexes, `(instance, started)` and `status` (`:42-43`): none on `finished`.
- **Nothing takes a run away.** The only `DELETE` of steps takes the steps of a task about to run them again
  (`crates/runs/src/runs.rs:535`, `:567`). `step_elements` are taken as a run ends (`crates/runs/src/together.rs:190`).
- **What the factory already lets go** is the logs: a setting of the owner's, `mw logs --keep DAYS`, unsaid for ever
  (`crates/journal/src/letgo.rs:1-14`, the setting `Keeping` at `:78-92`, said at `POST /api/system/logs`,
  `crates/api/src/letgo.rs:21`). Its pass returns at once where nothing is said (`crates/runner/src/letgo.rs:135`), and
  takes files by when they were written (`crates/journal/src/logs.rs:260`, `let_go_before`), never by a run's id.
  What a run came to is never taken by it (`crates/runner/src/letgo.rs:1-13`; `crates/manual/src/help.rs:544-546`).
- **What reads a run's row** (each reads the row only: `last_main_run`, `crates/runs/src/runs.rs:510-524`; `runs`,
  `:450`; `recent_runs`, `:468`):
  - applying over an instance: `settled_ok` and `unchanged` (`crates/runner/src/update.rs:389`, `:445`, `:556`);
  - a call that changed nothing hands back what its child last gave (`crates/runner/src/child.rs:520`), and a call
    taken up after a stop finds its child's run (`child.rs:167`, `:228`, `:450`);
  - an instance carried over gives its caller its last outputs (`crates/runner/src/carry.rs:640`);
  - a `wait` on children by key reads how each ended and what it gave (`crates/runner/src/intrinsic.rs:281`);
  - a run begun by a spawn is matched through its parent's last run (`crates/runner/src/anew.rs:168`);
  - whether a process ever stood (`crates/runs/src/supervised.rs:183`), which decides whether a failure is told;
  - the pipelines' page, at most 500 runs of each (`crates/settings/src/fills.rs:38`, `:608`), and `GET /api/runs`,
    at most 500 (`crates/api/src/routes/work.rs:613-621`).
- **What reads a run's event once it has ended:** only its `seq`, `topic` and `source`: who may be told of the run
  (`crates/runs/src/handed.rs:23-34`), what began a pipeline's rounds and each round's number
  (`crates/settings/src/fills.rs:653-655`, `:720`, `:749`), and `took` (`crates/runner/src/run.rs:121-127`). The
  event's `data` is handed whole only with the run itself (`handed.rs:48-54`: a run's page, `mw run`), and searched by
  removals (below).
- **What reads a run with its steps:**
  - the run under way, as it is taken up (`crates/runner/src/task.rs:40`; `crates/runs/src/asked.rs`;
    `crates/runner/src/carry.rs:603`; `child.rs:171`), and the store's writes of hooks and checkpoints
    (`crates/runs/src/store.rs:744`, `:768`). All of these are of a run that has not ended;
  - one run with its steps, `Store::run` (`crates/runs/src/runs.rs:408-427`): a run's page, `mw run`, the log route
    (`crates/api/src/routes/work.rs:654-666`), a smart-connect page's last round
    (`crates/sources/src/door.rs:274-278`), `failed_at`
    (`crates/settings/src/fills.rs:699-706`), a told line, a deploy and a named run (`crates/told/src/read.rs:148`,
    `crates/deployed/src/deploys.rs:239`, `crates/served/src/named.rs:160`, `crates/settings/src/ran.rs:101`), and
    **`sync.contract`, which reads earlier rounds' steps** (`crates/sources/src/sync.rs:60-91`, `:147-164`). Most
    bear a run that is not there; `door.rs:277` and `sync.rs:84` stop on an error (A3 answers them);
  - **a process's laid-out page, which reads its latest 100 runs whole** (`crates/api/src/routes/laidout.rs:36-40`,
    `MOST_RUNS` at `:15`), and `anew.rs:134`, which reads `Store::run` for the instance alone;
  - **removing a comment's words**, which finds the runs that kept them by `"seq":N,` in `runs.event` and in
    `steps.output`, and clears them there (`crates/served/src/removed.rs`: `heard_one` at `:199-215`, the loop `runs`
    at `:489-524`, which asks `holding` again each time the numbers grow; `holding` at `:529-556` and `:678-708`, which
    walks every journal's runs 500 rows at a time, `:60`, `:691-694`; `clear_run` at `:812-840`). What a run said is
    found in `events` (`carrying`, `:762-775`), which packing does not touch.
  - **How a removal knows the words today.** It keeps none: its owed row (`comments.owed`, written in the write that
    takes the words from the comment's line, `crates/topics/src/comments.rs:372-383`, `:396`) says the comment's
    number, record and times, and "neither says any of the words" (`comments.rs:38-42`). `holding` learns them by
    comparing each copy a run kept with the event as it is now: the texts the copy holds that the event, cleared,
    holds empty (`said_now`, `removed.rs:661-671`; `gone_from`, `:746-753`). **Where the event has been pruned**
    (older than 14 days once a journal holds 50,000 newer, `crates/journal/src/housekept.rs:19-21`,
    `crates/journal/src/events.rs:574`), `gone_from` gives nothing (`:747`), the run is not found (`:722-724`), and the
    removal settles as done. And what a run said on is followed only through its events (`carrying`), which go the same
    way. So in a busy journal, today, a comment removed more than 14 days after it was said is cleared from its line
    and its events and from no run. Round 5 mends that first (A6, K0).
- **What is removed is overwritten in the journal's file** (`PRAGMA secure_delete`, `crates/journal/src/db.rs:243-259`;
  `docs/working/security.md:511-513`).
- **A commit is not on the disk when it is answered** (`crates/journal/src/disk.rs:1-8`): only a call made to wait for
  it is (`Db::call_to_the_disk`, `crates/journal/src/db.rs:773`; `giver.rs:252` asks one).
- **The Trash** keeps records, files, projects, channels, attachments and tables (`crates/kernel/src/trash.rs:115-130`),
  each seen and given back by whoever could read or delete it (`crates/trash/src/lib.rs:230-244`, `:255-262`), emptied
  after 30 days unless the owner says (`crates/manual/src/help.rs:524-530`), and taken by a snapshot with the factory.
- **Run ids sort by when a run began** (`crates/kernel/src/id.rs:5-9`); `finished` is when it ended.

## 1. Measured

Round 1's measurement stands (`docs/design/runs-kept.md` at `cd1acb062`, §1): a factory shaped like the owner's
insights, 2,700 events at one a second for 45 minutes.

| Table | On disk | Of the file | For each event |
|---|---|---|---|
| `steps` | 52.5 MB | 72% | 19.4 KB |
| `instance_versions`, `instances` | 7.6 MB | 10% | 2.8 KB |
| `runs` | 5.2 MB | 7% | 1.9 KB |
| `events` | 3.4 MB | 5%, pruned after 14 days | 1.3 KB |
| `records`, `record_history` | 2.7 MB | 4% | 1.0 KB |

- About 27 MB on disk for 1,000 events, growing faster as the trains' shaping reads a growing table (a step that read
  3.1 KB at first read 105.6 KB after 270 installs).

**Round 2: what gzip makes of the steps.** The same factory again, from the build of release `4bbfc316c`, at 1 event a
second for 20 minutes, 1,200 events making 2,300 runs (`compare/target/work/runs982r2/`: `setup.sh`, `drive.py`, and
`pack.py`, which reads the journals read-only). Each ended run's steps were written as one JSON line, as the archive
writes them (A1), and gzipped at level 6:

| | Bytes | Against the steps on disk |
|---|---|---|
| `steps` on disk, with its index | 18.5 MB | 1 |
| as lines of JSON | 16.5 MB | |
| gzipped whole | 1.23 MB | 15.0× smaller |
| gzipped in members of about 1 MiB (as the archive is) | 1.24 MB | 14.9× smaller |

In that run the steps took 15.4 KB on disk an event and `runs` 2.0 KB (read again for round 3 from the same journals,
read-only): a day's steps are about 1.3 GB at one event a second, and about 89 MB packed. The run was shorter than
round 1's, so the trains' read had grown less (it grows with the Deployments table). How well a longer read packs, and
how well a telemetry event packs, was not measured: K1 measures both (§6).

## 2. What it gives OpenTelemetry's O3, and what it does not

O3 writes telemetry through a pipeline: one run for each event a signal's exporter sends, each keeping its event
(`otel.md` §5 on `review/otel`; an application exporting once a second makes 86,400 runs a day per signal). Today
nothing takes those runs out, and the journal grows for ever at the stream's rate.

**What bounds growth, and what does not.** This design bounds a project's runs in **time**: a run is whole for
`whole_days`, packed until `deleted_days`, then deleted unless held, and O3's rounds are held by nothing (the one
pipeline instance holds its latest run only). What is kept is therefore *days × runs a day × what one run weighs*.
It does **not** bound the **number of runs a day**:

- telemetry's limits are in bytes: an event is at most 64 KiB as written (`crates/received/src/way.rs:71-73`), and a
  signal writes at most 256 KiB a minute by default, with 4 MiB at once (`way.rs:266-270`). Nothing limits how many
  events that is. One request with one span is one event, so the count is bounded only by the smallest event;
- what the byte limit does bound is the events' **data**: at most 360 MiB a day per signal, whole in the rows for
  `whole_days` (opus-3's figure: about 32 GB a signal at 90 days, 95 GB for the three), then packed;
- what it does not bound is what each run costs **besides** its data: the row (measured 1.9 KB on insights' trains,
  the event's data included), its steps, `run_named` and the index. If the smallest event is a few hundred bytes as
  written (K1 measures it), three signals at the default limit make about 44 events a second, and a year of rows
  alone at 1.9 KB is about 2.6 TB.

So the figures below are **estimates at a stated rate**, not a ceiling. For a number that holds whatever an exporter
does, the rate must be bounded too, and that is O3's to bring, not this design's: **a limit on events a minute per
signal**, a setting of the owner's beside the bytes (one a second unless said would make the table below hold for each
signal). Until it exists, the owner can shorten a telemetry project's `deleted_days` and `whole_days` (A1, A4).
**Built with O3** (card 1029, 2026-12-07): a third bucket of each project's signal, 60 events a minute holding a
minute's unless its `events_per_minute` says (`received::way::Rates::events`), so the table below holds for each signal
at the defaults.

**At one event a second**, on the measured shape (§1), at the defaults; **an estimate**, which K1 replaces with a
telemetry round's own figures:

| What | A day | Kept for | At most |
|---|---|---|---|
| Steps, whole | 1.3 GB | 90 days | 117 GB |
| Steps and events' data, packed | 89 MB | the 275 days after | 24 GB |
| Runs' rows (the event's data in it for the first 90 days only, so less after) | 165 MB | a year | 60 GB |
| `run_named` (A1; at most four copies a packed run, about 120 bytes each with `said_by` and its indexes) | 41 MB | 275 days | 11 GB |
| The index on `finished` (A1) | 3 MB | a year | 1 GB |
| Deleted runs in the Trash (A4: rows and lines, 30 days unless the owner says) | 250 MB | 30 days | 8 GB |
| Events in the journal | 109 MB | 14 days (`crates/journal/src/housekept.rs:19-21`) | 1.5 GB |
| **All of it** | | | **about 225 GB after a year, then flat for O3's shape** |

- **"Then flat" is O3's shape only.** On insights' trains each event's `call` makes an instance whose latest run is
  held (A5): instances and their versions grow about 2.8 KB an event, about 240 MB a day at one a second, with one row
  held each, for as long as instances are kept (§8.2). Nothing here bounds that shape; O3 makes no `call`
  (`behaviours/std/fill.js:257-263` makes one only where the contract has `shape`).
- **Without this design**, the same stream is about 2.3 GB a day (27 KB an event, round 1) for as long as the factory runs.
- **A project at 7 days whole** keeps about 9 GB of steps whole in place of 117 GB: about 110 GB in all at one a second.

**Measured by K1** (card 1040, 2026-12-07, the built program on the gate's machine, `target/measure/` of its clone:
round 2's insights journal driven again at 20 events a second for 10 minutes beside a telemetry round, then every run
aged three days and packed by `runs.pack`):

| | Runs | Steps | As lines | Packed | Smaller | A run, lines → packed |
|---|---|---|---|---|---|---|
| Insights' trains (round 2's mix) | 24,878 | 66,749 | 474.7 MB | 47.9 MB | 9.9× | 19.1 KB → 1.9 KB |
| A telemetry round (a `std/fill` run for each span, its data about 600 bytes as written) | 9,030 | 27,079 | 38.2 MB | 1.85 MB | 20.7× | 4.2 KB → 205 bytes |

- **The write that names a part** goes by its runs (each is read again and checked): at 8 MiB a part of insights held
  about 3,000 runs and its write took 3.5 s; at 4 MiB, about 1,800 runs, 0.9 s at most (14 parts). A telemetry run
  packs to about 200 bytes, so 4 MiB of them would be some 20,000 runs, about 1.6 s: 9,030 in one write took 0.8 s.
  So **a part is 4 MiB at most and 8,000 runs at most** (`runs::archive::PART_BYTES`, `PART_RUNS`), not A1's 8 MiB;
  8,000 telemetry runs took 0.7 s. Worked out inside the write, what each run named and its event without its data
  had made it 2.0 s for 2,300 runs (a debug build); they are worked out before it, and the write only checks.
- **Reading a packed run back** (`mw run`, one member inflated off the journal's thread): 0.02 to 0.03 s.
- **`runs_finished` made as a journal is upgraded**: a table of 1,000,000 runs (1.4 GB) 0.7 s, of 5,000,000 (7.1 GB)
  3.1 s, on a copy just written (warm); a cold disk reads the table once more. The owner's factory was not read for
  this: its own copy is timed before it is installed (§5).
- **So, at one event a second, for a telemetry stream**: about 363 MB of lines a day whole and 18 MB packed, in place
  of the estimate's 1.3 GB and 89 MB, which were insights' shape.

**Measured by K3** (card 1042, 2026-12-07, `MEASURE=1 cargo test --release -p runs deletedcost` on the gate's
machine, its load between 13 and 35 from the other lanes): a journal of 64,001 runs shaped as a telemetry round's
(an event of about 600 bytes, two steps), packed into eight parts of 8,000 runs (the most a part holds) and one of
the run held, then deleted by one night:

| A batch of at most | Batches | A batch's one checked write, the longest of the night | The whole night |
|---|---|---|---|
| 8,000 runs (as built) | 8 | 135, 160, 236 and 252 ms; once 2,286 ms | 2.9 to 4.5 s; once 12.4 s |
| 4,000 runs | 16 | 2,056 ms | 10.9 s |
| 2,000 runs | 32 | 74, 123, 217 and 404 ms | 5.3 to 8.7 s |

- **The write is under a second at 8,000 runs**, about 30 µs a run: each run's row read again and checked, its
  holds asked again, its rows taken and its `runs_gone` row written, and every survivor named. The two writes past
  a second (one at 8,000, one at 4,000) came with the machine at its busiest, and the smaller batch was not spared:
  what they waited on was the disk (`write_to_the_disk`), not the runs. So **a batch stays at 8 parts and 8,000
  runs** (`runs::archive::deleted::BATCH_RUNS`), and a part's runs are split between batches where they come to
  more, which a smaller cap would do to every telemetry part: each part written again once a batch, the night twice
  as long for no write shorter where the disk is slow.
- **The deletions files** of these 64,000 runs came to 3.5 MB, about 55 bytes a run with its row and its line (the
  runs of this measure are smaller than K1's telemetry round's, so the figure is of this shape only).

O3 can go ahead once K1 to K3 are built (§6), on K1's measured figure for a telemetry round, with its own limit on
events a minute or with the owner's shorter spans for a telemetry project.

## 3. Proposed

### A1. An ended run's steps and its event's data are packed after 90 days; its row stays

- **What is packed.** In each journal, of every run that has **ended** (`finished` is not null) **before the cut**, the
  cut being the start of the day `whole_days` ago (`finished < cut`, never the id, which says when it began: a round
  that waited 40 days and ended yesterday is packed with yesterday):
  - its steps, every column of every one;
  - its event's `data`. The row keeps the event's `seq`, `ts`, `topic` and `source`, which is all that reads an ended
    run's event reads (§0), with `"data": {"archived": true}` in place of the data.
- **What stays, always, until deleting (A4):**
  - the run's row: status, times, the event without its data, what it gave (`outputs`), its error;
  - every run that has not ended, with its steps and event;
  - the instance, its versions, and everything of the journal that is not `steps`.
- **The setting.** `whole_days`, the days a run stays whole in the journal: **90 unless said**, at least 1, or
  `always`, which keeps every run whole as now. A setting of the factory's owner, kept beside the logs' (`Keeping`,
  `crates/journal/src/letgo.rs:78-92`), shown and changed with them (`POST /api/system/logs`, `mw logs --runs-whole
  DAYS|always`, the client's Logs of runs). A project may say its own, a setting with its default and checks
  (`crates/settings`), said by whoever may change the project.
- **Where.** In the data folder, a folder for each project, by its id (which a rename keeps):
  `archive/runs/<project>/<day>.<part>.<n>.gz`, the day as the factory's time zone has it, `n` counting the part's
  rewrites from 0, so a rewrite never takes the name of what it replaces. Runs of no project (a null or empty
  `project`, `schema.rs:208`) are the factory's: `archive/runs/@/` (`crates/kernel/src/place.rs:18`), packed by the
  factory's conductor. A part is at most **8 MiB** of gzip, about 120 MB of steps at §1's ratio. Each line is one run:
  `{"run": id, "data": the event's data, "steps": [every column of every step]}`. A part is a series of gzip members of
  about 1 MiB of lines each, so `zcat` reads it whole, and one run is read by inflating one member.
- **The row says where.** A new column, `runs.archived`: `<day>.<part>.<n>@<offset>+<length>`, the member that holds
  the run's steps and data. Null while they are in the journal.
- **The row says which numbers its packed things named, and who said them.** A new table, `run_named (seq INTEGER,
  run TEXT, said_by TEXT, PRIMARY KEY (seq, run)) WITHOUT ROWID`, with an index on `run` and one on `said_by` where it
  is not null: for each packed run, every `N` that `"seq":N,` finds in its event as it was and in each of its steps'
  `output`, the same text `holding` searches today (`removed.rs:691-704`), and with each, where the copy of event `N`
  says one, the run that said it (`source.run`, `crates/kernel/src/event.rs:35`). `said_by` is what lets a removal
  find a packed copy of something a run said once that event is pruned (A6). Written in the write that packs the run;
  a removal's search stays one SQL query on the journal's thread (A6).
- **The index.** `runs_finished ON runs (finished)`: packing asks `archived IS NULL AND finished < cut`, deleting
  `archived IS NOT NULL AND finished < cut`, and a removal's walk `finished >= since`, each through it in place of
  every row of a year. The column, the table and the index are steps added after the last of the runs' list
  (`Db::migrate` grows at the end; `contract/steps.txt`). Made on the owner's factory as it is upgraded, the index
  reads every row once: K1 times it on a copy before it is installed.
- **One part, one write.** A part is written to its file first, made durable, and only then named by the rows: one
  write sets `archived` on its runs, writes their `run_named` rows, takes their events' data and their steps
  (`Journal::write`, `crates/journal/src/together.rs:274`). A file that no row names is a part whose write never came,
  and the next pass removes it before it packs (A7). So a stop anywhere leaves either the run whole in the journal or a
  part the rows name, never both and never neither. That write need not wait for the disk: lost, the steps are still
  in the journal, and the file is swept.
- **Said and measured.** `runs.packed`, with the project, the day, the part, the runs and steps it took, and the bytes
  before and after; described in its crate's `events.rs` and told to `blueprints:read`. Measured as `runs.pack`, with
  its seconds and the seconds of its write.
- **The file does not shrink by itself.** SQLite reuses the freed pages, so the journal stops growing at about the days
  kept. `mw repack` (on a stopped factory, `crates/manual/src/help_copies.rs:137-150`) gives the room back to the
  disk; the first pack of a factory that kept everything says so in its line in the owner's inbox.

### A2. The process that keeps runs: `std/runs-kept`

The owner asked for a pipeline. Here that is a process of each project's conductor, run on a timer, whose runs show
what it did. (It is not a pipeline that fills a table: that word is `std/fill`'s, `docs/glossary.md`.)

- A JavaScript blueprint under `behaviours/std/`, as `std/pipeline-at` is (`behaviours/std/pipeline-at.js:1-5`): it
  hears the time of day it is given (`at`, `03:00` in the factory's zone unless said). Its steps ask `runs.pack`, then
  `runs.delete` (A4), for its project.
- **`runs.pack` and `runs.delete`** are Rust actions of `conducting` (`crates/conducting/src/actions.rs:1-9`: what only
  an installed conductor may call), refused to any process but the project's installed conductor and the
  `std/runs-kept` it started; the packing and reading of parts is in `runs` (a new module, `archive.rs`, beside it the
  lock of A7), so `runner`, at 14,631 lines, gains nothing but a column. The reading, writing and rewriting of a
  deletions file (A4) is `runs::archive`'s too: `conducting` only calls it, `trash` reads and empties its kind through
  it, and `served` reaches the lock and the members through it (all three are above `runs`; `served` uses neither
  `conducting` nor `trash`, sonnet-2, fable-1). Gzip is `flate2`, already declared once in the root `Cargo.toml`
  (`:115`, card 951); nothing new is fetched.
- `runs.pack` finds, through `runs_finished`, the days of the project that hold ended runs before the cut and not
  packed, oldest first, and packs them a part at a time (A1). Both stop at the time they are given (an hour between
  them unless said) and go on the next night. Each part is one write taking about 120 MB of steps rows: K1 measures
  that write on the gate's machine and halves the part until it is under a second.
- Each project's conductor starts it (`std/conductor`, `crates/conducting`), with the project's settings, and the
  factory's conductor starts one for runs of no project. A project's Processes page lists it with its runs: what each
  night packed and deleted, and the bytes before and after. It is a timer, so it has its row in
  `docs/architecture.md`'s *Being told, not looking*, beside letting logs go.
- Its own runs are packed and deleted the same way.

### A3. Reading what was packed

- **`Store::run` reads a packed run from its member** (`crates/runs/src/runs.rs:408-427`): the row on the journal's
  thread as now, then, where `archived` is set, the one member it names read and inflated on a blocking thread, never
  the journal's. Everything that reads a run with its steps reads a packed one so, unchanged: a run's page, `mw run`,
  the log route, `failed_at`, and `sync.contract`'s earlier rounds. It costs one read of at most 1 MiB, inflated.
- **A part rewritten meanwhile.** Where the file the row named is gone (a rewrite named a new one between the two
  reads), it reads the row again and the member it names now, and goes on so while `archived` changes from one read to
  the next, at most 8 times (two rewrites close together do not make a readable run look unreadable; opus-2, opus-3,
  sonnet-5). A row that names the same file twice running, and that file is not there, is a member that cannot be read
  (below); one still changing after 8 reads is answered as busy, an error that says to ask again, and is measured.
- **The read window.** A reader that read the old place just before a rewrite's naming write may read the old,
  uncleared member until the old file is removed after it, a moment later: the same window as today's reader that read
  a row just before `clear_run` (opus-1).
- **A member that cannot be read** (removed by hand, a copy without it, a broken file) gives back the row with no steps
  and `archived` saying the day and that its steps could not be read, never an error: so `door.rs:277` and
  `sync.rs:84`, which stop on one, go on; `sync.contract` takes a round with no steps as one it cannot compare with and
  asks the person again, as for a reshaped file. It is said once a day at most as `runs.unread` with the part's name.
- **Readers that need only the row** read the row: `Store::run_row`, for `anew.rs:134` (its `.instance`) and every
  caller K1 finds reading nothing but the row.
- **The laid-out page** (`laidout.rs:36-40`) reads at most 10 packed runs whole among its 100, counting the runs it
  inflates, not those it lists (it skips one that errors, `:37-38`), and says how many more are archived, so a process
  idle for 90 days does not inflate 100 members to draw a page (opus-2).
- **A run's page says "Archived"** where `archived` is set, with the day, beside its status. `GET /api/runs/{id}` says
  `archived` with the day.
- **`mw runs --archived --since <day>`** lists the packed runs from that day, from their rows: `GET /api/runs` with
  `archived=true` and `since`. A row is a run like any other, so `mw run <id>` and the page open it.
- **`zcat`** reads a part whole, a run a line, for anybody with the data folder: nothing of it needs the program.

### A4. Deleting for good after a year, on

- **The setting.** `deleted_days`: **365 unless said**, for every factory, new and upgraded; or `never`. Said, it must
  be more than `whole_days`. The owner's (`mw logs --runs-deleted DAYS|never`, beside `--runs-whole`). A project may
  say a longer span, or `never`, by whoever may change the project; only the owner may make a project's shorter than
  the factory's, since it deletes for good (a telemetry project's included: one command of the owner's).
- **What goes.** A packed run that **ended** before that cut, and is held by nothing below: its row, its line leaves
  its part, and every row of every table keyed by a run that names it (`steps`, `step_elements`, `under_way`;
  `schema.rs:45`, `:109`, `:213`, and any a later step adds). Its `run_named` rows **stay**, joined through `runs_gone`
  (below), so a removal still finds it. Its logs go with it, by its id, into its line of the deletions file (below),
  then out of the logs' folder: `Logs::forget_runs(ids)`, new in `crates/journal/src/logs.rs` beside `let_go_before`
  (`:260`), which goes by time, so no log is left readable with "no run to ask"
  (`crates/api/src/routes/work.rs:661-663`), and a run given back comes back with its logs (opus-3).
- **Never what something live needs**, whatever is said:
  - the latest main run of every instance there is (`last_main_run`, `runs.rs:510-524`), which holds every reader of
    §0: applying again (`update.rs:389`), a call that changed nothing (`child.rs:520`), a carried instance
    (`carry.rs:640`), a `wait` by key (`intrinsic.rs:281`), a spawn's parent (`anew.rs:168`), and each round of a
    file kept in sync, each its own process (`crates/settings/src/fills.rs:729`, read by `sync.rs:60-91`);
  - the latest main run that ended well, for `ever_stood` (`crates/runs/src/supervised.rs:183`);
  - a run any run under way called or waits on (`child.rs:167`, `:228`);
  - a run of an instance a comparison under way counts.
- **No deleting at the upgrade's first start.** Deleting is a step of `std/runs-kept`'s nightly run, never of the
  daemon's start. The first start of the program that brings it writes `deleting_from`, 14 days on, beside the
  setting, and tells the owner in their inbox that day (`inbox.tell`, `crates/talk/src/actions.rs:250`, `once`): from
  which day runs that ended more than a year ago are deleted for good, how many runs and about how many bytes in which
  projects, and how to keep them (`mw logs --runs-deleted never`). Nothing is deleted before that day. An owner who
  says a span or `never` meanwhile is answered with what it will do.
- **Counted and told.** Each night that deletes says `runs.deleted`, with the project, the runs, the parts and the
  bytes (described in its crate's `events.rs`, told to `blueprints:read`), measured as `runs.delete`, and puts one line
  a night at most in the owner's inbox with the counts. The journal keeps how far it went (a `Went`, as logs' letting go
  does, `crates/journal/src/letgo.rs:12-14`), so a run's page for an id that is gone says that runs which ended before
  that day were deleted after so many days, not only "no such run".
- **Into the Trash, as runs, not as parts** (replaces round 3's "through the Trash", which could not be built: a part
  is not a project's file, one given back would be swept, and a removal no longer reached it).
  - *What is kept.* What a night deletes in a project is written, whole, to **deletions files**,
    `archive/runs/<project>/deleted/<night>.<batch>.gz`, one for each batch of the night (below): a line a run, with
    its row as it was, its event's data, its steps and its logs, in members as a part is. Outside every project's
    folder: no agent, checkout or git sees it.
  - *Where each is.* A table `runs_gone (run TEXT PRIMARY KEY, night TEXT, place TEXT, finished INTEGER)` says where
    each deleted run's line is; the run's `run_named` rows stay, as they were. Both are in the journal that keeps the
    project's runs, written in the write that deletes the rows.
  - *In the Trash* it is one entry of a new kind, `Kind::Runs` (*Runs deleted*, `crates/kernel/src/trash.rs:115`),
    for that night and project, with how many runs and from which days. **Seen, given back and deleted for good only
    by the owner** (`admin`): what a run kept may be anything any blueprint was handed, and the deleting was the
    owner's setting. **Its row is in the journal that keeps the project's runs**, not the one that keeps its records,
    which may be another file (`crates/journal/src/set.rs:415-427`; fable-1): a table `runs_deleted (night TEXT,
    batch INTEGER, file TEXT, runs INTEGER, first INTEGER, last INTEGER, PRIMARY KEY (night, batch))`, a step at the
    end of the runs' list, which the Trash lists as one entry a night (`crates/trash/src/lib.rs:229-250`, `:255-262`,
    one more arm, reading it through `runs::archive`). So every write of deleting is one file's.
  - *One write a batch, naming everything* (fable-1's blocker 2). A night deletes a batch at a time: the runs of at
    most 8 parts. Under the project's lock (A7): (1) the batch's deletions file is written and made durable; (2) every
    part that keeps some of its runs is written again without them, to a new name, and made durable; (3) **one write,
    waiting for the disk**, checked as A7's naming write is (every row still names the member it read), takes the
    runs' rows and every per-run row, writes `runs_gone` and the `runs_deleted` row, and gives every surviving run of
    those parts its new `archived`; (4) only then are the old parts removed (and a part that keeps none of its runs).
    So the rows that name a part and the parts that hold a deleted run's line change in the one write: there is no
    moment, stopped or not, at which a named part holds a deleted run's line (§5).
  - *Given back* as rows: each run's row, its steps' line into a new part of its project (A1's way, under A7's lock),
    `archived` naming it, its `runs_gone` row taken. Refused, with the sentence to say first, while the spans then said
    would delete it again the next night (`mw logs --runs-deleted` longer, or `never` for the project).
  - *Emptied* as the Trash is, at its span (30 days unless the owner says, `crates/manual/src/help.rs:524-530`): one
    write, waiting for the disk, takes the night's `runs_deleted` rows, its runs' `runs_gone` and `run_named` rows;
    the files are removed after. At `--keep always` it is kept until the owner deletes it, and a removal reaches it all that time.
  - *Never swept.* The sweep of A7 reads `deleted/` only for a file that no `runs_deleted` row names (a batch whose
    write never came: its runs are still rows and still in their parts, so the file is removed).
  - *Carried* by a copy of the factory with the Trash, as a snapshot takes the Trash (`help.rs:530`).
  - *A removal reaches it* (A6): through `run_named` and `runs_gone`, rewriting the deletions file as it rewrites a
    part.
- **A part that keeps some runs** is written again without the deleted ones, named in the batch's one write (above);
  one that keeps none is removed once that write is on the disk. Neither is kept anywhere: the deleted runs are in the
  deletions file.

### A5. What is never touched

- The rows of tables and their history (`records`, `record_history`): insights', and every other table's.
- Events: they are pruned after 14 days as now (`crates/journal/src/housekept.rs:19-21`).
- Instances and their versions. They are 10% of the file measured; letting them go is a decision of its own (§8). The
  latest main run of every instance is held (A4), so an instance made for each event (a `call`, as insights' trains
  make, `behaviours/std/fill.js:257-263`) keeps one run row each for as long as instances are kept. O3's round makes
  none.

### A6. Removing a comment's words: what a removal carries, and where it clears

**What a removal carries** (card K0, before K1: it mends today's gap for unpacked runs, §0, and is what K1 and K3
build on; fable-1's and fable-2's blocker 1).

- **Kept in the write that removes the words.** The owed row `removed/<N>` (`crates/topics/src/comments.rs:372-383`)
  gains `erase`, written in the same write that rewrites the comment's line (`:396-427`), from what that write reads
  before it changes anything:
  - `words`: every text that write removes: the line's `said` as it stood, and, where the journal that keeps the line
    keeps its events too (`here`, `:360`) and they are not yet pruned, the comment event's `body` and its news event's
    `said` as they were before `clear_events` (`:429-440`) cleared them. Where the events are another journal's,
    `remove` (`crates/served/src/removed.rs:362-368`) reads them there first, adds them to `words` in a write of the
    owed row, and only then clears them: a stop between leaves the words kept and the events not yet cleared, which
    the next look clears (every part of a removal done twice is done once, `removed.rs:6-9`).
  - `fields`: for each number whose copies hold the words, the names of the fields that held them: `N: ["body"]` and
    the news event's `["said"]` from the start, and, for each number `M` a run said carrying them, the fields
    `carried_in` found (`removed.rs:777-783`), added in the write that keeps `said` today (`:505-512`). A copy of `N`
    (or of `M`) anywhere gives its own words from those fields, so a comment edited before it was removed, whose event
    keeps the first words (`comments.rs:3-6`), is cleared of both, even once that event is pruned (fable-1's way).
  - `from`: **every run found holding the words**, kept in that same write before it is cleared: what it said may have
    been pruned before `carrying` (`:762-775`) could read it, and which of its events went is not known afterwards
    (housekeeping keeps no list, and an event said under a clock that was ahead stays, `events.rs:565-574`). It costs
    one more text in the one `json_each` scan for unpacked runs and one more key of `said_by`'s index for packed ones;
    a removal finds a handful of runs.
- **Clearing reads only those, never `events`.** A run's words are `erase.words` with the texts its own copies hold
  under `erase.fields`; `said_now` and `gone_from` are not asked for a removal that carries `erase`. A run is found
  where a text of what it kept holds one of them whole (`holds`, `removed.rs:873-875`), which is the test `clear_run`
  already clears by (`:812-840`, `cleared`); with the event there, it finds and clears what today's comparison does,
  since `clear_words` empties a field whole (`crates/journal/src/together.rs:138-161`) and the field's text is what
  `gone_from` gives.
- **What a run said on, its events pruned.** For each run `R` in `from`, `holding` looks for `"run":"R"` beside
  `"seq":N,` in `runs.event` and `steps.output` (a copy of something `R` said carries `source.run`,
  `crates/kernel/src/event.rs:35`), and for packed runs asks `run_named.said_by` (A1). The events `R` said that were
  pruned are in no file of the journal; their copies are found so and cleared by `erase.words`.
- **Kept private.**
  - In the owed row only: the small durable state (`kv`, namespace `comments.owed`) of the journal that keeps the
    comment's line, where removals already are. No route reads that namespace (the routes that read `kv` read their
    own, by name, as `crates/api/src/routes/outside.rs:165`, `:220` does); `topics::comments` writes the row,
    `served::removed` reads it, and `folders::studio_copy` only names it as kept in a copy
    (`crates/folders/src/studio_copy.rs:165-166`, `:224`). K0's source test (beside `removedwords.rs`'s,
    `crates/api/tests/suite/removedwords.rs:516`) fails on any other file that names `comments.owed`.
  - In nothing that is said or shown: `comment.redacted`, `comment.deleted` and `comment.settled` say none of the
    words, as now; no log, measurement, search index (`kv` is not indexed) or blueprint is handed the row (a removal is
    not a run).
  - Said in the open: the doc of `OWED` (`comments.rs:38-41`, "neither says any of the words") and security.md's
    exception (`docs/working/security.md:497-513`) are changed with K0 to say that a removal's owed row keeps the
    words it is to erase until it is settled.
  - A copy of the factory made while a removal is owed carries the row, as it carries the runs not yet cleared
    (`studio_copy.rs:165-166`), and is sealed so that nothing removed is left in its free pages
    (`crates/journal/src/copy.rs:100-106`); the copy's daemon does what is owed as it starts (`removed.rs:159`), so it
    clears them and lets the words go too. A copy made before the removal is not reached, as today.
- **Let go** in the write that settles the removal (`settle`, `removed.rs:337-357`, `forget(OWED, …)` with
  `comment.settled`), and overwritten on the disk there (`secure_delete`, `crates/journal/src/db.rs:243-259`). A
  removal settles only once every run found holding the words, whether its steps are in the journal, in a part or in a
  deletions file, has ended and been cleared, and nothing behind can still begin one with them (`removed.rs:24-32`).
  So the words are kept for exactly as long as runs may hold them, and no longer: a removal waiting on a run under way
  keeps them while that run holds them itself.
- **A removal owed from before K0** says no `erase`: it is read with `fields` `N: ["body"]` and the news event's
  `["said"]`, no `words`, and `said_now` for its `said` numbers as today. Its runs that copied the comment are cleared
  whatever was pruned; a chain whose events went before the upgrade is followed as far as they are there. K0's upgrade
  case plays one.

**Where it clears.**

- **Found by SQL, on the journal's thread, as now.** `holding` (`removed.rs:678-708`) keeps its query for runs not
  packed, now saying `archived IS NULL` so that a packed run (whose `runs.event` still holds its own `"seq":N,`) is not
  found twice or sent the wrong way (opus-1, opus-3, sonnet-1), walking only those with `finished >= since` or not
  ended, through `runs_finished`. For packed runs it adds one query: `SELECT run, archived, event, finished FROM
  run_named JOIN runs ON runs.id = run_named.run WHERE (run_named.seq IN (…) OR run_named.said_by IN (…)) AND
  runs.finished >= ?since`, through `run_named`'s key and its `said_by` index; and for deleted ones the same joined
  with `runs_gone`. Neither reads a member: it gives back which runs, and where each is. K1's case finds a packed run
  once.
- **Read off the journal's thread, a member once.** `served` groups the runs found by member and inflates each member
  once on a blocking thread, then finds the words in each run's event and steps as above. So a removal reads the
  members of the runs that named the comment, and no other: a comment said 300 days ago and handed by a `wait` to
  three runs inflates at most three members, whatever the archive holds. The loop that asks `holding` again as the
  numbers grow (`removed.rs:489-524`) asks the index again, not the members.
- **Each run cleared under its project's archive lock, by where it is now** (fable-2's blocker 2, sonnet-3's
  blocker). For each run found (`removed.rs:500-522`) the removal takes the lock of the run's project (A7; the
  factory's for a run of no project), reads the run's row again, and goes by what it says then:
  - `archived` null: `clear_said` and `clear_run` as now; `clear_run`'s write reads `archived` again inside itself and
    clears only while it is null, else writes nothing and the run goes the next way, under the same lock (the check
    makes a missed lock a second way, not a loss);
  - `archived` set: its part is written again (below);
  - in `runs_gone`: its deletions file is written again (below).
  The lock is let go after that write, or after the old file is removed. A removal holds one project's lock at a
  time, never two. `carried` and `clear_said` read and clear `events` and `record_history`, which packing does not
  touch, so they work on a packed run unchanged (sonnet-2); only what `clear_run` clears goes by the run's place.
- **Cleared by writing the part again**, once a part for all its runs found (A7's rewrite): each found run's line
  with the words cleared as `clear_run` clears steps (`removed.rs:812-840`); in the same write its row's `event`,
  `outputs`, `error` and `hooks` cleared as now, every run of the part given its new `archived`, and the `run_named`
  rows of the cleared numbers taken for the cleared runs, so a later pass does not inflate them again. A deleted run
  is cleared so in its deletions file, `runs_gone.place` updated. The logs a deletions file keeps are cleared with its
  line, as `logs_of` clears a run's logs (`removed.rs:560-571`).
- **A run that just ended** (`heard_one`, `removed.rs:199-215`) has not been packed: it is read as now, under the lock
  as above.
- **The cost.** A rewrite inflates and deflates one part, at most 8 MiB of gzip, about 120 MB of lines, on a blocking
  thread: about a second or two of one core (an estimate; K1 measures it, and halves the part if a rewrite is the
  longer). The journal's write sets `archived` on the part's runs, at one event a second about 8,000 rows, and clears
  the found runs' rows. A removal touching runs in several parts rewrites each once. Packing waits on a removal's lock
  at most that long, and a removal on packing's at most one part's write.
- The reading and rewriting of members is a module of its own in `served` (`removed.rs` is at 893 lines; K0 moves
  `holding` and the reading of `erase` out first), over `runs::archive`.

### A7. Rewriting a part: one at a time, checked, on the disk before the old one goes

Four things write a part again or remove one: a removal's clearing (A6), deleting some of a part's runs (A4), giving
back from the Trash (A4), and the sweep of files no row names (A1); and three write a part: packing, giving back, and
a rewrite. Each holds **the project's archive lock** from the moment it reads the rows that name a part until the old
file is removed. **So does a removal's clearing of a run not packed** (A6), from reading the run's row again to its
clearing write, since packing takes what that write clears (fable-2, sonnet-3):

- **One lock per project's archive**, kept by `runs::archive` (an async mutex for each project, in the one daemon that
  holds the data folder: `folders`' lock says there is one). `served` and `conducting` reach it through the engine.
  Readers (A3) take no lock.
- **Packing and a removal, both orders.** Packing holds the lock from reading a day's runs to its naming write. A
  removal that found run R not packed waits for the lock, then reads R's row again: packed meanwhile, it goes the
  part's way and clears R's member, so the part never keeps R's words; not packed, it clears R's rows, and a pack that
  waited reads them cleared. And `clear_run`'s write clears only while `archived` is null (A6), so even a missed lock
  never clears nothing and calls it done. K1 has the race both ways, with the lock and with a test's hook that skips
  it.
- **The naming write checks.** The write that names a rewritten part renames only if every row of the part still names
  the member it read (`archived` as read, and `runs_gone.place` for a deletions file); otherwise it writes nothing, the
  new file is removed, and the rewrite reads again and redoes, at most 8 times before it stops, says `runs.unread`
  and is done again by the next pass (sonnet-2: a hot part cannot loop). The lock makes this not happen; the check
  makes a missed lock a retry, not a loss.
- **One lock at a time, in one order.** Nothing that rewrites holds two projects' locks; a copy (A8) takes every
  project's lock in the order of their ids. So no two can wait on each other (opus-2).
- **On the disk before the old file goes.** The naming write of a rewrite waits for the disk (as
  `Db::call_to_the_disk`, `db.rs:773`, does; a `Journal::write` asked so, which K1 adds beside `together.rs:274` if
  none is public) and the old file is removed only after. A loss of power before that leaves the rows naming the old
  file, which is still there, and the new one unnamed, which the sweep removes.
- **Every surviving run's place is set in that write** (sonnet-3): the rewrite gives each run of the part its new
  `<day>.<part>.<n+1>@<offset>+<length>`, since every member after a changed one moves.
- **The sweep** runs under the lock, at the start of each pass, and removes a part file only if no row names it and a
  deletions file only if no `runs_deleted` row names it. **It removes nothing in a project while any row names a file that is
  not there**: it stops packing that project, says `runs.unread`, and tells the owner in the inbox once.

### A8. Copies, moves and a project forgotten

- **A copy of the factory** (`crates/folders/src/snapshot.rs`, which takes only what it lists, `:11-26`) lists
  `archive/`: for each journal it copies, it takes each project's archive lock, in the order of the projects' ids,
  before the journal's one moment (`journal::moment`, `:23-26`), and holds them **until the part files the copied rows
  name, and the deletions files the copied `runs_deleted` rows name, are copied** (sonnet-5, opus-3, fable-1): a
  rewrite meanwhile waits, so no file a copied row names is removed before it is read. Never a file no row names.
  Parts are never changed once named (a rewrite makes a new name), so a copy is consistent. K1's copy case runs beside
  a rewrite.
- **A project moved to a journal of its own** (`crates/folders/src/moved.rs:12-20`) takes what `runs::apart::TABLES`
  lists: K1 lists `run_named` there with `runs`, K3 `runs_gone` and `runs_deleted`. The archive is kept in the data folder by the
  project's id, not by journal, so it does not move. `mw project move` moves a project's own files, not its data, and
  a project renamed keeps its id (`crates/projects/src/renamed.rs:41-46`).
- **A project forgotten** goes to the Trash (`Kind::Project`); its archive is kept as its journal is, given back with
  it, and removed when the project is deleted for good (a K1 case).

## 4. Round 1's points, one by one

| Point (seats) | Round 5 |
|---|---|
| `removed.rs` reads `steps.output` of ended runs for `"seq":N,`, and clears the words there (sonnet-1, sonnet-3, sonnet-4, fable-2) | A run begun by the comment is still found by `runs.event`, which keeps the number. A packed run whose steps or event's data named it is found through `run_named`, written as it was packed, in one query on the journal's thread; only its member is inflated, off that thread; it is cleared by writing its part again, the old file removed, not kept (A6, A7), by the words the removal carries, never by the event, which may be pruned (A6, K0). A deleted run is found and cleared in its deletions file so (A4). K1 and K3 have the cases (§6). |
| How an output is cut, by value, valid JSON (sonnet-1, sonnet-5, opus-1, fable-1, fable-2) | Nothing is cut. An output is packed whole and read back whole. |
| The texts that promise runs stay (`help.rs:544-546`, `docs/status.md:1072-1078`, `:1544-1546`, `runner/src/letgo.rs:1-13`, `journal/src/letgo.rs:1-14`) (sonnet-3, sonnet-5, opus-1, sonnet-4) | They change, in the open. Each says: a run is whole for 90 days, packed after that and still read, and deleted after a year, each the owner's to change; what is held is never deleted. K1 changes the texts on packing, K3 those on deleting, and the ledger entry (§7) names them as amended. |
| The latest main run of an instance is read by the runner, however old (`child.rs:520`, `carry.rs:640`, `intrinsic.rs:281`, `update.rs:389`/`:438`/`:445`, `supervised.rs:183` `ever_stood`) (opus-1, opus-2, opus-3, fable-1, fable-2) | Every one of them reads the row, and packing keeps it. Deleting holds every one of them (A4). K1 has the cases on `ManualClock`: an instance left 91 days, applied again with the same text, is unchanged and runs nothing; a call of it hands back its last outputs; a `wait` on an ended child reads it ended with what it gave; a failure after 91 days is told. K3 has them again at 400 days. |
| `sync.contract` reads past rounds' steps (`sources/sync.rs:60-91`, `:147-164`) (fable-1) | It reads them through `Store::run`, which reads a packed run from its member (A3); each round is a process of its own, whose latest main run deleting holds. K1 has the case: a file kept in sync whose last round was packed is synced again with its approved columns and fingerprint, and a reshaped file is still asked about. |
| Cut by `finished`, not by id (opus-2, fable-1, fable-2) | `finished < cut` (A1, A4); the id is used for nothing. A round that began before the cut and ended after it is packed with the day it ended. |
| No destructive default on upgrade (sonnet-5, opus-1, fable-1, fable-2) | The owner chose deleting on by default. What holds: packing deletes nothing a person can read; deleting takes only what ended more than a year ago and nothing held; it never runs at the daemon's start; the first deletion waits 14 days after the program that brings it first starts, and the owner is told in their inbox first, with the counts and how to say `never`; each night's deletion is counted and told; deleted runs go to the Trash as runs, the owner's alone to give back (A4). K3's upgrade case plays a factory from before with runs 400 days old: nothing goes for 14 days, the inbox line comes on the first day, and the held runs stay after. |
| The letgo pass returns early when log days are unsaid (`runner/src/letgo.rs:135`) (opus-1, fable-2) | Packing and deleting are not that pass: they are their own process, with their own settings (A2). |
| Logs of runs that are gone become readable (`work.rs:661-663`) (fable-2) | Packing keeps the row, so the log route still asks it who may read. Deleting takes the run's logs with it (A4). |
| `step_elements` are already taken at `end_run` (`together.rs:190`) (sonnet-4, fable-1) | Nothing here touches them; a run is packed only after it ended. |
| "A run a comparison counts" was not a real hold (opus-1) | Comparisons count from events (`crates/comparisons/src/counted.rs`), not runs' steps, and packing removes no run. For deleting, a run of an instance a comparison under way counts is held all the same: it costs nothing, since a comparison under way is younger than a year. |
| The 16 KiB claim was too wide; the file does not shrink (sonnet-3, sonnet-4) | No cut is claimed. What is kept is bounded by days times the rate, with figures (§2); the file stops growing there, and `mw repack` gives the room back (A1). |


## 4b. Round 4's council, seat by seat

Round 4 was approved 7 of 10 (`council-runskept-r4-full.md`). Every point each seat made, blocking or not. Round 3's
seats are answered in round 4's §4b (`8209fda60`), and nothing here undoes those answers.

| Seat | Point | Round 5 |
|---|---|---|
| fable-1 (reject) | **Blocker 1:** a removal keeps no words; it learns them from the event as it is now (`said_now`, `gone_from`); the event is pruned after 14 days in a journal past 50,000, so a packed run (90 days) is found and nothing cleared, and the removal settles as done | The removal carries what it erases: `erase.words` (the texts the removing write takes), `erase.fields` (the names of the fields that held them, your way, so a copy gives its own words) and `erase.from`, in its owed row, written in the write that removes them; clearing reads those, never `events`. Kept only in `comments.owed`, read only by `served::removed`, in no event, log or index; let go and overwritten in the write that settles the removal (A6). It also mends the same gap for unpacked runs today (§0), as card K0, before K1 |
| fable-1 | Say in §0 how the words are learned | §0, *How a removal knows the words today*, with the consequence drawn |
| fable-1 | Say in A6 how they are learned once the event is pruned | A6, *What a removal carries*: from `erase`, and from each copy's own fields named in `erase.fields` |
| fable-1 | Say what replaces `carrying` for a run whose events are gone, or state the limit | `erase.from`: every run found holding the words is kept there before it is cleared, and every copy of what it said (`source.run`) is found by `"run":"R"` in unpacked runs and by `run_named.said_by` in packed ones (A1, A6). The limit left: a removal owed from before K0, whose chain's events went before the upgrade (A6) |
| fable-1 | K1's and K3's removal cases prune the comment's event first | Yes, with `prune_events` and a small `keep`: K0 (unpacked), K1 (packed), K3 (in the Trash); each reads every part and deletions file back for the words (§6) |
| fable-1 | **Blocker 2:** a stop between the deleting write and the parts' rewrites leaves deleted runs' lines in a part its survivors name, out of a removal's reach, for ever | The parts are rewritten first, to new names, on the disk; then **one write**, waiting for the disk and checked, takes the rows, writes `runs_gone` and `runs_deleted`, and names the new parts for every survivor; the old parts go after (A4). A stop before that write leaves everything as it was and the new files unnamed (swept); after it, the old parts are named by no row (swept). There is no point at which a named part holds a deleted run's line (§5). K3 stops it before, during (an unwaited write dropped) and after |
| fable-1 | Two journals: the Trash's rows may be in another file than the runs | The night's entry is a row of `runs_deleted`, a step of the runs' list, in the journal that keeps the runs; the Trash lists it as its *Runs deleted* entry. Every write of deleting is one file's (A4) |
| fable-1 | Layering: the deletions file's code in `runs::archive` | Done (A2) |
| fable-1 | Copy lock until the named files are copied | Done (A8) |
| fable-2 (reject) | **Blocker 1:** the same as fable-1's: `said_now`/`gone_from` give nothing once the event is pruned; K1's 300-day case passes only because a test journal is small | As fable-1's blocker 1 (A6, K0). Each removal case prunes the event first |
| fable-2 | One way: the copy's own `body`, or the cleared fields kept with the owed removal | Both: `erase.fields` (`N: ["body"]`, the news event's `["said"]`, each `M`'s fields) and `erase.words` (A6) |
| fable-2 | `carrying` reads `events` too; that chain cannot be followed after pruning | `erase.from` and `run_named.said_by` (A1, A6) |
| fable-2 | Or say a removal reaches runs for 14 days only, and drop `run_named` | Not taken: the removal reaches every run, for as long as it holds the words |
| fable-2 | **Blocker 2:** packing races a removal clearing a run not packed (`holding` at `removed.rs:496`, `clear_run` at `:521`); the part keeps the words, or `clear_run` finds no steps, and `seen` stops the loop looking again | The removal holds the project's archive lock from reading the run's row again to its clearing write, and `clear_run`'s write clears only while `archived` is null, else goes the part's way under the same lock (A6, A7). Both orders: packed first, the member is rewritten; cleared first, packing reads the cleared rows. `seen` no longer matters: the run is cleared where it is when the lock is held. K1's case plays both orders, and with the lock skipped |
| fable-2 | §2's arithmetic; Trash rows can be one write; `call_to_the_disk` is there | Kept. The Trash's row is now in the runs' journal in any case (A4) |
| sonnet-3 (reject) | **Blocker:** packing can bring back words a removal just cleared: its naming write does not check, and a removal's clearing does not take the lock; `seen` keeps it from looking again; the same for the deleting night's read | The second of sonnet-3's ways: a removal's clearing takes the project's archive lock (A6, A7), with `clear_run`'s write checking `archived IS NULL` as the check that makes a missed lock harmless. The deleting night reads only packed runs, from their parts, under the lock, and names its rewrites in a checked write (A4), so a removal's rewrite and a deletion of one part are serialised and checked (K3's case) |
| sonnet-3 | K1 case: a removal clearing R between a pack's read and its write leaves no copy in the part | Yes (§6, K1) |
| opus-1 (approve) | A4 says "move with it" and "stay" of `run_named` | "Stay, joined through `runs_gone`", in both places (A4) |
| opus-1 | Don't find a packed run twice: `archived IS NULL` on the scan; K1 checks it is found once | Done (A6, K1) |
| opus-1 | A small read window remains during a rewrite; say so in A3 | Said (A3) |
| opus-1 | A gzip dependency declared once, notices regenerated | `flate2` is already declared once (`Cargo.toml:115`, card 951) with its notice; nothing new (A2) |
| opus-2 (approve) | The copy's locks: one journal means every project's lock; a fixed order, no rewrite holds two | Done (A7, A8) |
| opus-2 | A false `runs.unread` when two rewrites land between a reader's two reads | The reader retries while `archived` changes, at most 8 times, and says unreadable only when the row names the same missing file twice running (A3) |
| opus-2 | The laid-out page counts runs read, not listed | Done (A3) |
| opus-3 (approve) | **1:** a copy can miss a part: hold the lock until the named files are copied, in a fixed order | Done (A8) |
| opus-3 | **2:** a reader can wrongly say unreadable | As opus-2's (A3) |
| opus-3 | **3:** logs don't come back from the Trash | A run's logs go into its line of the deletions file and come back with it; a removal clears them there (A4, A6) |
| opus-3 | **4:** the unpacked query needs `archived IS NULL` | Done (A6) |
| opus-3 | **5:** K2 and K3 both list the first inbox line | K3 owns the `deleting_from` line; K2's line is only the first pack's, saying the file does not shrink (§6) |
| sonnet-1 (approve) | The new query needs `archived IS NOT NULL`, the old `IS NULL`, so no run is reported twice | Done (A6) |
| sonnet-1 | A part's rewrite at 1 to 2 seconds: K1's measure decides the part's size | K1 measures and halves the part if the rewrite is the longer (A6) |
| sonnet-1 | `runs_finished` reads every row: time it before install | A hard check (§5) |
| sonnet-2 (approve) | **1:** layering: the deletions file in `runs::archive`, `conducting` only calls it | Done (A2) |
| sonnet-2 | **2:** `carried` and `clear_said` on a packed run | They read and clear `events` and `record_history`, which packing does not touch: unchanged; only `clear_run`'s part goes by place (A6) |
| sonnet-2 | **3:** the index's making a hard gate before install | §5 |
| sonnet-2 | **4:** cap A7's and A3's retries | 8 each, then said and left to the next pass (A3, A7) |
| sonnet-4 (approve) | A4 contradicts itself on `run_named` | As opus-1's (A4) |
| sonnet-4 | The `runs_finished` migration a hard check before install | §5 |
| sonnet-4 | O3 brings its own events-a-minute limit | Unchanged (§2) |
| sonnet-5 (approve) | **1:** A8's lock held until the named files are copied, or removals of old files deferred; K1's copy beside a rewrite | Held until copied (A8); K1's case runs beside a rewrite |
| sonnet-5 | **2:** two rewrites in quick succession break A3's single retry | As opus-2's (A3) |
| sonnet-5 | **3:** the index's timing as a sentence in the upgrade notes | §5 |

## 5. Restarts and upgrades

- **A stop mid-pack.** A part is named by the rows only in the write that takes their steps (A1). Stopped before that
  write, the file is no row's and the next pass removes it; stopped after, the part is whole and named.
- **A stop or a loss of power mid-rewrite.** The new file is named in a write that waits for the disk, and the old one
  is removed only after (A7). Stopped before the write, the rows name the old file, which is there, and the new one is
  swept; after it, the new one is named, and the old one is swept.
- **A stop or a loss of power mid-delete** (fable-1's blocker 2), a batch at a time (A4), under the project's lock:
  1. *Before the deletions file is on the disk, or between it and the parts' rewrites, or while they are written:*
     no row has changed. The runs are rows, each still named in its old part, which is there; the deletions file and
     any new part are named by no row and no `runs_deleted` row, and the sweep removes them at the next pass, under
     the lock. The next night deletes the batch again.
  2. *The one write* (rows taken, `runs_gone` and `runs_deleted` written, every survivor's `archived` naming its new
     part) waits for the disk: it is there whole or not at all. Not there is case 1.
  3. *After it, before the old parts are removed:* every row names a new part, which is on the disk; no row names an
     old part, so the sweep removes it at the next pass, and until then no reader is sent there (a reader that read the
     old place just before the write reads it once, as in A3). A removal asks `run_named` and `runs_gone`, which say
     the deletions file, and finds every deleted run there.
  So at no point is a deleted run's line in a part that any row names, and no line of one survives the next pass in
  any file but the deletions file. K3 stops it at each of the three, the second with an unwaited write that is
  dropped, and reads every file of the project's archive for a deleted run's id.
- **A stop mid-removal.** The words are kept in the owed row before anything is cleared where they are another
  journal's (A6), so a stop leaves them kept and the rest owed, done again from its start. A lock is the daemon's own
  and goes with it; a clearing write is whole or not there, and a rewrite is as above. A run cleared before the stop
  is not found again (its texts no longer hold the words), and one not cleared is found again wherever it is then.
- **A run taken up after a stop** is a run that has not ended, so it was never packed. The night's run of
  `std/runs-kept` is taken up as any run is.
- **The upgrade.** The column, `run_named`, `runs_finished` and (K3) `runs_gone` and `runs_deleted` are steps at the
  end; a factory from before has every run whole and `archived` null, and nothing changes until the first night:
  packing then, deleting not before `deleting_from` (A4). K0 changes no table: `erase` is a field of an owed row, and
  a row from before is read without it (A6). Making the index reads every row once at the first start: **K1 times it
  on a copy of a factory the size of the owner's, and that time is a hard check before it is installed there** (a
  minute at most, or the index is made by the first night's pass instead, off the start), said as a sentence in the
  upgrade notes. `cargo xtask ways` plays both ways of keeping journals, and the upgrade is played on scratch data
  before it is installed.
- **Copies and moves**: A8.

## 6. Cards

| Card | Delivers | Shown by |
|---|---|---|
| K0 | A6's *What a removal carries*, on today's runs, before any archive: `erase` (`words`, `fields`, `from`) kept in the write that removes the words, and in `remove`'s first write where the events are another journal's; `holding` reading `erase` in place of `said_now`/`gone_from`, and `"run":"R"` for `from`; a removal from before read without it; `holding` moved out of `removed.rs` first; the doc of `OWED` and security.md's exception changed to say the owed row keeps the words until it settles | API suite, each with the comment's event pruned first (`Journal::prune_events`, `crates/journal/src/events.rs:538`, with a small `keep`): a comment removed 20 days later, cleared from a run begun by it and from one handed it by a `wait`, and the removal settles only after; a comment edited, then pruned, then removed, cleared of its first words and its last; a run that said the words on (its event pruned) and a third run that copied that, found through `from` and cleared; no event, log or route says the words, and after `comment.settled` no row of the journal holds them (the file read for them); a source test that only `topics::comments` and `served::removed` name `comments.owed`; a removal owed from before K0 still clears a run that copied the comment. **It mends the gap in the factory as it is now, whether or not K1 follows** |
| K1 | A1, A3, A6, A7, A8: `runs.archived`, `run_named` with `said_by`, `runs_finished` (steps at the end); packing a day of a project in 8 MiB parts (`runs::archive`), a part a write; the event's data with the steps; the archive lock and the checked, durable rewrite, its retries bounded; the sweep; `Store::run` reading a member off the journal's thread, retrying while `archived` changes (at most 8), and giving the row without steps where a member cannot be read; `Store::run_row`; the laid-out page's 10 read; removals finding packed runs through `run_named` (`seq` and `said_by`), the unpacked query saying `archived IS NULL`, each run cleared under its project's lock by where it is then, a packed one by rewriting its part; copies (locks in order, held until the files are copied) and project moves carrying the archive; runs of no project; the run's page and `GET /api/runs/{id}` saying Archived; `runs.packed`, `runs.unread`; the texts on packing. Measures: a telemetry round's run, steps and smallest event; a longer train read's pack; a part's write; a rewrite; the index's making (a hard check before install, §5); adds them to §2 | runs suite: a part packed and read back byte for byte; a stop between the file and the write leaves the run whole and removes the file; a rewrite whose write is not on the disk leaves the old part named and readable; two rewrites of one part started together leave both changes, and a forced stale check retries, at most 8 times; a reader with the old place reads the new one, and one between two rewrites reads it too, with no `runs.unread`. API suite on `ManualClock`: the runner cases of §4; the `sync.contract` case, and one whose member is gone; `failed_at` at `whole_days` 1; **with the comment's event pruned first**: a comment removed 300 days later from a run **handed** it by a `wait`, one begun by it, and a third that copied what a run said on, all packed, all cleared, each found once, only their members read, the old part gone from the disk and in no Trash, every other run of the part read back whole, and no file of the archive holding the words (each inflated and read); **packing and a removal together**: a removal clearing R between a pack's read and its naming write, played both orders, and again with the lock skipped by a test's hook, leaves no copy of the words in the part or the rows; a copy beside a rewrite, and a project moved, read back; `cargo xtask ways`; the upgrade played |
| K2 | A2's packing: `std/runs-kept` with its cases, each project's conductor and the factory's starting it, `whole_days` (90) and `at` as settings, the actions refused to all but the conductor's, an hour's bound a night, the first pack's inbox line (the file does not shrink, `mw repack`) | API suite: a project's runs older than 90 days packed at 03:00 and not before; one inside the days whole; a person's blueprint refused `runs.pack`; the bound goes on the next night |
| K3 | A4: `deleted_days` (365), `deleting_from` and its inbox line (K3's alone), the holds, the deletions files with each run's logs, `runs_gone` and `runs_deleted` (steps at the end, in the runs' journal), the Trash's kind *Runs deleted* (owner only; given back as rows with logs, refused while it would go again; emptied at the span), a night deleted a batch at a time with the rewritten parts named in the batch's one write, removals reaching it, `Logs::forget_runs`, every per-run table, `runs.deleted` and its line, the `Went`; the texts on deleting | API suite: nothing goes before `deleting_from`, and the line was told first; after it, runs past 365 days go and the held ones stay, with the runner cases of §4 at 400 days; no row of any table with a `run` column names a deleted run, and no log of one is left outside the deletions file; a part that keeps some reads back every survivor; **a stop before the batch's write, the write dropped unwaited, and a stop after it**: no line of a deleted run in any part a row names, none in any file but the deletions file after the next pass; the Trash's entry seen by the owner and by nobody else, also where the project's records are in another journal, given back as runs that open with their logs, refused while the spans would delete them again; **with the comment's event pruned first**, a comment removed after its runs were deleted is cleared in the deletions file, logs included; a removal and a night's deletion of one part together; `never` keeps everything; the upgrade case of §4 |
| K4 | `mw runs --archived --since`, `GET /api/runs?archived=true&since=` | CLI suite. `cli` is at 14,931 lines: the card first moves something of it down to `manual` or `kernel` |

K0 first, and on its own: it mends today's gap. Then K1, then K2 and K3; O3 may be built once K3 is in, on K1's
figures, with its own events-a-minute limit (§2). K4 after K1, whenever.

## 7. Decisions ledger

A new entry, `proposed`: **"A run is kept whole for 90 days, then its steps and its event's data are packed into its
project's archive and still read; after a year it is deleted for good, unless something live still needs it, and kept
a while in the Trash for the owner alone. Each span is the owner's to change, and a project's to lengthen."**
- **Context:** round 1's measurement, the gzip figures of §1, the owner's direction (an archive that can be read) and
  answers (90 days; deleted after a year, on), and O3, held until telemetry's runs are bounded.
- **Alternatives that lost:**
  - letting ended runs go after 30 days (round 1's R1): it deleted what the runner reads, and soon;
  - cutting an ended step's output (round 1's R2): it changed what `sync.contract` and removals read, for a saving the
    archive makes without losing anything;
  - packing with deleting off (round 2): rows kept for ever grow at about 165 MB a day at one event a second, which
    leaves a stream unbounded;
  - a part's old file into the project's Trash (round 3): not a project's file, swept when given back, out of a
    removal's reach;
  - no Trash for deleted runs, the 14 days' notice the only safeguard: against "something new that deletes goes
    through the Trash" (`AGENTS.md`), for a saving of 30 days' deleted runs;
  - a removal that inflates every member since the comment was said: its cost grows with the stream it is meant to
    bound;
  - a removal that learns the words from the event as it is now (as today): it clears nothing once housekeeping has
    pruned the event, which is always so of a packed run in a busy journal;
  - a removal that reaches runs for 14 days only (fable-2's other way): words a person asked to have erased would stay
    in every run older than that;
  - a removal that keeps only a hash of the words: clearing looks for the words inside longer texts, which a hash of
    the whole cannot find, and a short comment's hash is as easily guessed as its words;
  - keeping only the event's number in a run under way (b), and one round for every event waiting (c), as in round 1.
- **Consequences:** a run older than 90 days opens a little slower; a removal keeps the words it is to erase in its
  owed row until it is settled, and clears by them, never by the event, so it reaches every run that holds them
  however old; the archive is a second place a removal clears, found through `run_named`, and a removal clears a run
  under its project's archive lock; a part is rewritten under one lock and on the disk before the old one goes; a run older
  than a year is gone unless held, after 30 days in the owner's Trash; runs are bounded in time, not in number a
  second, which a stream's own limit must bound; the file stops growing at about the days kept and gives room back
  only when repacked.
- It names the texts of §4, the doc of `comments.owed` and security.md's exception for removed words as amended, not
  superseded.

## 8. Open questions

1. **The wait before the first deletion.** 14 days after the program first starts; the owner may want it longer.
2. **Instances.** Each `call` makes an instance with its versions, 10% of the file, and holds its latest run (A5).
   Letting go ended child instances whose parent no longer asks of them is a later design of its own; O3 does not need
   it.
3. **O3's limit on events a minute** (§2): its default, and whether it is per signal or per project, are O3's design.
