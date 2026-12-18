# Storage: what each project takes on disk, and freeing space

A design for card mythwright-1629, round 1, written for two analysts before
anything is built. Nothing here exists yet. The structural choices are
proposed as [decision 0052](../decisions/0052-storage-is-counted-when-asked-and-frees-only-what-can-be-made-again.md).
The figures were measured on a scratch factory of this branch's build
(*Measurements*, at the end).

## What was asked

The owner, 2026-12-15: a Storage section in Help and settings. It shows one bar
of the whole disk with the room left, then each project with its size.

A project opens to show what it is made of in plain words: your files,
versions, media, things that can be made again, and the Trash. Sizes say
when they were counted.

One button, Free up space, lists what it would free and how much, with
nothing of the person's own ticked. Mythwright owns the figures and the
freeing. Nothing is removed without the person's word, and what is
removed goes through the Trash where it can.

Apps only draw it: ArgoFab (argofab-70) and mythwright-client. So it is a
route and an `mw` command, both headless (decision 0050, the `headless` gate).

## The choices, in short

- **Two kinds of figure.** What the daemon already keeps in rows is read
  at the moment of asking: a project's listed files, attachments, the
  Trash's rows, each database's size. What only a walk of a folder can
  say is counted when somebody asks, kept with when it was counted.
- **No timer, no watch.** Nothing is counted at rest. A run that ends
  marks its project's walked figures as "changed since", which costs a
  flag and walks nothing.
- **Free up space offers only what can be made again, and the Trash.**
  Build output that git ignores and finished lanes are offered. Of these,
  the ones nothing touched lately are ticked. The Trash is listed, never
  ticked, and each entry must be named.
- **Nothing of the person's own is ever offered.** No file git tracks, no
  file outside the rules, no lane with work in it, no record.
- **What is made again does not go through the Trash.** Moving a build
  folder there frees nothing. It is deleted, and the next build makes it
  again; a lane is made again from its branch, which stays.
- **The rules are settings.** Which folders a build makes again, and
  after how many quiet days one is ticked, are rows of a project's new
  `storage` settings, mirrored as a TOML file (philosophy 0004).
- **A new crate, `weighed`,** beside `folders`, does the counting, keeps
  the counts and does the freeing through the crates that own each thing.

## 1. What is counted, and where each byte lives

Each place a factory writes is in the table below, with the plain word it
is shown under. "Live" means read from rows or one `stat` at the moment
of asking. "Walked" means counted by walking a folder when asked.

| Where it is | What it is | Shown as | How |
|---|---|---|---|
| A project's folder, outside the folders below | the person's files | Your files | live: `project_files` rows |
| The same, of a picture, video, sound or model kind | the person's media | Media | live: `project_files`, by `kernel::brought::media_of` |
| `<data>/blueprints/projects/<id>/` | words and blueprints the factory keeps for it | Your files | walked (small) |
| `<data>/attachments/`, rows of `record_attachments` | on its cards, records and pages (a page's cover too) | Media | live: sum of `size` |
| `<data>/attachments/`, rows of `attachments` | posted in its channels | Media | live: sum of `size` |
| `.git/` of its folder | earlier versions of its files | Versions | walked |
| `<data>/journals/<id>.db` and its log | its records, pages and their history; runs, events, turns | Versions (see below) | live: `stat` |
| `<data>/archive/runs/<id>/`, step output in `<data>/logs/` | what its runs did, packed and whole | Versions | walked; logs by run id |
| `.lanes/<card>/`, card still in work | a copy of its files on the card's branch | Work under way | walked |
| `target/`, `node_modules/` and the rest of its `storage` rows, ignored by git | build output | Can be made again | walked |
| The same inside a lane | build output of a card's copy | Can be made again | walked |
| `.lanes/<card>/` of a card done and merged, nothing uncommitted | a finished lane left behind | Can be made again | walked |
| `<data>/trash/<entry>/`, rows of `trash` | what of it was deleted, until its days are out | The Trash | walked; rows by `length(kept)` |

The factory's own part is said beside the projects, to `admin` only:

| Where it is | What it is | Shown as |
|---|---|---|
| `<data>/journal.db` and its log | accounts, channels, messages, settings, measurements | The factory's records |
| `<data>/search.db` and its log | the search index, built again when lost | Can be made again (not offered) |
| `<data>/logs/` of no project, `<data>/slots/`, `<data>/signins/` | agents' own folders, run output of nobody's | The factory's records |
| `<data>/extensions/`, the program and the client beside it | packages and what is installed | The program |
| Attachments of a channel of no project | posted in a workspace's channels | Media |

Two kinds of the owner's list need a word:

- **Versions** is the repository's history, and the project's journal.
  The journal holds the person's records and pages beside what happened
  (runs, events). With the `dbstat` table compiled in (one build flag,
  *Open questions*), a count splits it by table. "Your records and pages"
  then moves under Your files and the rest stays under Versions.
- **Work under way** is a sixth line the owner did not name. A card's lane
  is a whole copy of the project's files on its branch, so it is neither
  the person's files nor something to free while the card is worked.

What a lane copies is worth saying plainly. In the scratch factory one lane
held 33.4 MB: the same media as the project's own folder, copied whole.
A project with large media and five cards in work holds its media six
times over. The design shows it; it changes nothing of how lanes are made.

A file deleted into the Trash is still in `.git` where it was committed.
In the scratch factory, a 4 MB sound file sent to the Trash was in both.
The page says so beside the Trash: emptying it gives back the copy in
the Trash, not the history.

## 2. Counting without looking

The rule (`docs/architecture.md`, *Being told, not looking*) is that
nothing looks on a timer. This design adds no row to that table.

- **Live parts** are read as the route answers: a `SUM` over rows the
  daemon keeps anyway, and a `stat` of each database file and its log.
  Each took under a millisecond in the scratch factory. Their time is the
  time of the answer.
- **Walked parts** are counted when somebody asks (`POST /api/storage/count`,
  `mw storage count`, or `mw storage` where a count is older than the
  project's `fresh` setting). Each count is kept with when it ended and how
  long it took.
- **"Changed since"** is a mark, not a count. `studio::watch_runs` already
  hears every `run.finished` to scan a project's files. The same listener
  marks the project's walked parts as changed since their count. An app
  says "counted 3 hours ago; work has run since".
- **Freeing counts what it freed again,** at once, as part of the free.

How "when counted" is said: each part carries `counted` (milliseconds since
the epoch), `took_ms` and, for walked parts, `changed_since`. The words
are the app's; `mw` says "counted 2 hours ago" with `kernel::duration`.
Live parts say `counted` as the moment of the answer.

Counts are kept as rows of a new table of the factory's database,
`storage_counts`: one row per project and part, with bytes, files, the
newest change found, `counted`, `took_ms` and `partial`. It is the
factory's (`journal::apart::Told`), left out of a copy (counted again
there), and its steps go at the end (`contract/steps.txt`). A row and its
`storage.counted` event are one write.

How a walk is done:

- On a blocking thread, never the database thread, with `kernel::Cancel`
  so that a daemon that stops cuts it. A cut count is kept as `partial`.
- One count of a project at a time. A second ask while one runs is
  answered by the first. At most two projects are walked at once.
- Bytes are what the disk holds (`st_blocks`), each file once by device
  and inode. A Rust build's `target/` hard-links its programs: counted
  naively it said 20.95 GB, once each 19.75 GB, as `du` does.
- Links are listed, never followed. A folder that cannot be read is
  counted as far as it can be and said so.
- On Windows the size of a file is its length: what it holds on the disk
  takes a call the workspace's `unsafe` rule forbids. The page says so.

What a count of a large project costs, measured on this machine (WSL2,
ext4, warm and first walks):

| What was walked | Files | Size | First walk | Again |
|---|---|---|---|---|
| The scratch project `shop`, whole | 19,314 | 518 MB | 0.06 s | 0.06 s |
| A Rust build's `target/` of this workspace | 33,166 | 21 GB | 1.11 s | 0.14 s |
| A `node_modules/` of a web client | 19,092 | 0.4 GB | 0.06 s | 0.06 s |
| This repository's working checkout, its lanes and builds | 331,644 | 148 GB | 8.06 s | 1.22 s |

That checkout is the shape a large factory's project takes. Of its 148 GB,
83 GB is build output in its folder and 63 GB build output in 16 lanes.
The lanes' copies of its files are 0.9 GB, its history 0.1 GB and its own
files 0.04 GB. So a count goes by how many files there are, about 40,000
a second on a first walk, and Free up space is mostly about build output.

Splitting a journal by table with `dbstat` read a 1 GB database in 0.45 s,
warm. A project's journal of 15 GB (seen in 2026-12-07's copy) would take
about seven seconds warm; it is done only in a count asked for.

## 3. The route, the command, and who may read whose figures

Routes, each said by a command (`headless` gate), defined once in
`catalogue::storage` (decision 0051). None is marked for a channel:
freeing cannot be put back, and the figures are each reader's own.

| Route | Who | What it does |
|---|---|---|
| `GET /api/storage` | `projects:read` | The disks and the projects whoever asks opens, each part with when it was counted; `project` narrows it to one. The factory's own part only to `admin`. |
| `POST /api/storage/count` | `projects:read` | Counts what is walked, of one `project` or of every project whoever asks opens; answers as `GET` does once counted. `wait: false` answers at once, and `storage.counted` says when it is done. |
| `GET /api/storage/free` | `projects:read` | What Free up space would free, of one `project` or all: each offer with its id, size, whether it is ticked and why, and how it is undone. Frees nothing. |
| `POST /api/storage/free` | as each thing asks (below) | Frees the offers named by id, each checked again as it is freed; answers what was freed, with its size, and what was not, with why. |

Commands:

```
mw storage [<project>] [--json]          each project and the room left; counts first what is older than its `fresh`
mw storage count [<project>]             counts again now
mw storage free [<project>]              what it would free, ticked or not, and nothing freed
mw storage free [<project>] --ticked     frees what is ticked, and says what it freed
mw storage free --only <offer>...        frees those named, the Trash's among them
```

What `mw storage` says, in the scratch factory's figures:

```
This disk: 1.8 TB, 355 GB left. Mythwright takes 640 MB of it.
shop    518 MB, counted 2 minutes ago
  Your files            0.7 MB
  Media                33.3 MB   (28.8 MB of files, 4.5 MB attached)
  Versions             43.5 MB   (36.5 MB of history, 7.1 MB of records and runs)
  Work under way       33.5 MB   (1 card's copy)
  Can be made again   418.7 MB   (Free up space offers it all; none ticked, all built today)
  The Trash             4.0 MB   (3 things)
notes    42 MB, counted 2 minutes ago
  ...
```

Who may read what:

- **A project's figures** go to whoever opens it and holds `projects:read`
  (decision 0012). A project they do not open is not there, as in every
  list.
- **What is kept from a reader within a project** is counted into its total
  but never named. A private table's attachments, or a channel kept to its
  members, are one line, "kept from you", with a size and nothing else.
- **The Trash's part** is split by what the reader could read now, as
  `mw trash` lists it. The rest is in "kept from you".
- **The disk bar** says the disk's size and room left, the reader's
  projects, and "everything else on this disk" as one figure. That figure
  is the factory's other projects, its own part and whatever else the
  machine keeps, never split.
- **The factory's own part,** and every project split out, go only to
  `admin`, who opens every project anyway.
- **Events** follow the same rules: `storage.counted` of a project is
  heard as its records are; of the factory, by `admin`.

## 4. Free up space

What may be offered, and what is ticked, is a rule of the project's
`storage` settings, not of the code. Its default rows are written into
every project's `<product>/storage.toml`, so a default is never only in
the code.

| Offered | Ticked | How it is freed | How it is undone |
|---|---|---|---|
| Build output in the project's folder: a folder its rows name (`target`, `node_modules`, `dist`, `build`, `.venv`, `__pycache__`) that git ignores | where nothing in it changed for the row's `ticked_after` days (7) | deleted where it is | made again by the next build |
| The same inside a lane, whatever lane | the same | deleted where it is | made again by the next build in the lane |
| A finished lane: its card done or gone, its branch merged, nothing uncommitted, no turn in it | yes | its worktree removed, its branch kept | `place.make` makes it again from the branch |
| Each entry of the Trash the reader could delete for good | never | deleted for good, through `trash::Trash` | it cannot be: said on the line, and asked again by `mw` |

Never offered, whatever the rules say:

- a file git tracks, wherever it is, a build folder included;
- in a folder that is no repository, a folder of the rules is listed as
  "can be made again" but never offered: nothing says it was not written
  by hand;
- a lane whose card is in work or in review, or with anything uncommitted
  (in the scratch factory a lane's build left `Cargo.lock` uncommitted,
  and so it is held), or whose branch is not merged;
- anything of the factory's own part: the databases, their logs, the
  search index, packages, agents' folders, run output;
- any file of the person's, a record, a page, a picture, a version.

Why nothing offered goes through the Trash: the Trash keeps the bytes in
the data folder, so moving 83 GB of build output there frees nothing until
it is emptied. What is offered is either made again by a build, kept in a
branch, or already in the Trash. Each line says how it is undone.

How a free is done, item by item:

- **Checked again as it is freed.** The list is never trusted. Each offer
  is found again and its conditions read again: still ignored by git,
  still quiet, the card still done, the lane still clean.
- **Its turn held.** A lane's build output and a lane are freed holding
  the item's turn, as `places` does for anything that writes in an item's
  place. The project folder's build output is freed holding the project's
  folder (`projects::using`), so that it is never moved meanwhile.
- **Not while in use.** A step at work in the project's folder or the lane,
  or an agent's turn in hand there, has the item refused, saying what is
  using it. The rest is freed.
- **Records changed only through their crate.** The only records a free
  changes are the Trash's, through `trash::Trash`, which holds each row's
  turn (`Collections::changing`) as `mw trash forget` does.
- **Each thing whole or not at all.** A folder is first renamed beside
  itself (`.<name>.freeing-<id>`) and then deleted. A daemon stopped in
  between finds the renamed folder as it starts and finishes deleting it,
  as `Trash::settle` does for a move.
- **Counted again** once freed, in the write that says it.

Who may free what:

- a project's build output and lanes: `files:write` of that project
  (decision 0040), and opening it;
- a Trash entry: whoever could delete it for good, as `mw trash forget`.

Events, each described in `weighed`'s `events.rs` with who may hear it:

- `storage.counted`: a project (or the factory), its parts' bytes and
  files, `took_ms`, `partial`, and who asked; heard as the project's
  records are.
- `storage.freed`: one per thing freed, with its offer, kind, path,
  bytes, who and through which door; heard the same way. A Trash entry
  also says what `trash` says of it now.
- Measured as `storage.count` and `storage.free` (`mw metrics`).

Freeing is a single change per thing, so it is an action, not a process
(decision 0044). The actions `storage.count` and `storage.free` are
registered for blueprints too. A person may write a blueprint that frees
the ticked build output each night; none ships.

## 5. Where each piece goes, and its size

| Piece | Crate | About |
|---|---|---|
| The parts and their plain words, sorting a path into its part by the rules, what is ticked, with tables of cases | `kernel::storage` | 400 lines |
| The `storage` settings kind and its table `rebuilt` (name, `ticked_after`, note), with defaults | `settings` | 150 lines |
| Counting, `storage_counts`, offers, freeing, the actions and events | new crate `weighed`, beside `folders` | 1,800 lines |
| The routes | `api::routes::storage` | 250 lines |
| The forms, requests and answers | `catalogue::storage` | 300 lines |
| What `mw storage` prints | `commanded::storage` | 350 lines |
| `mw help storage` | `manual::help_storage` | 80 lines |

`weighed` stands where `folders` stands, so that it may use what it frees
through: `places` (lanes), `trash`, `studio` (attachments and the Trash's
rows), `talk`, `projects`, `agents` (turns in hand), `runs`, `journal` and
`hosting` (`hosting::system::volume` already finds the disk under a path).
Nothing below it learns of it.

No crate nears its ceiling: `api` is 16,582 lines and `commanded` 10,523.
Nothing runs for a card, so the card's cost (`budget`) and the resting
rate (`[rest]`) are unchanged, and both are checked to be. The glossary
gets rows for Storage, Free up space and Can be made again.

## 6. Tests that would specify it

API suite (`weighed.rs`, `freed.rs`):

- `a_project_is_counted_by_part_and_each_part_says_when_it_was_counted`
- `what_rows_already_keep_is_said_as_of_the_answer_and_what_is_walked_as_of_its_count`
- `a_file_linked_twice_is_counted_once`
- `a_run_that_ends_marks_a_projects_walked_parts_changed_since_and_walks_nothing`
- `nothing_is_counted_or_looked_at_while_nobody_asks` (in `resting.rs`)
- `a_count_asked_twice_at_once_walks_once_and_answers_both`
- `a_count_cut_by_a_stop_is_kept_as_partial_and_counted_whole_when_asked_again`
- `a_member_sees_only_the_projects_they_open_and_the_rest_of_the_disk_as_one_figure`
- `what_is_kept_from_a_reader_is_in_the_total_and_never_named`
- `the_factorys_own_part_is_said_only_to_whoever_manages_the_factory`
- `build_output_git_ignores_is_offered_and_ticked_only_after_its_quiet_days`
- `a_folder_named_as_build_output_that_git_tracks_is_never_offered`
- `in_a_folder_that_is_no_repository_build_output_is_listed_and_never_offered`
- `a_lane_whose_card_is_done_merged_and_clean_is_offered_ticked`
- `a_lane_with_uncommitted_work_or_a_card_in_work_or_review_is_never_offered`
- `the_trash_is_offered_unticked_and_freed_only_when_each_entry_is_named`
- `no_file_record_or_page_of_the_persons_is_ever_offered`
- `an_offer_is_checked_again_as_it_is_freed_and_refused_where_it_changed`
- `build_output_a_running_step_uses_is_refused_and_the_rest_is_freed`
- `a_lane_freed_is_made_again_from_its_branch_by_place_make`
- `whoever_may_not_write_a_projects_files_is_offered_nothing_of_it`
- `each_thing_freed_says_one_event_with_who_and_through_which_door`
- `a_daemon_stopped_mid_free_finishes_the_delete_as_it_starts`
- `the_storage_rules_are_a_settings_file_and_a_change_holds_at_the_next_offer`
- `a_copy_of_the_factory_leaves_its_counts_out_and_counts_again`

CLI suite (`storage.rs`):

- `storage_says_each_project_and_the_room_left_in_plain_words`
- `storage_counts_first_only_what_is_older_than_its_fresh_setting`
- `storage_free_lists_what_it_would_free_and_frees_nothing`
- `storage_free_ticked_frees_only_what_is_ticked_and_says_how_much`
- `storage_free_only_a_trash_entry_says_it_cannot_be_undone_and_asks_first`
- `storage_json_is_what_the_route_answers`

`kernel` suite: `a_path_is_sorted_into_its_part_by_the_rules` and
`an_offer_is_ticked_as_its_rule_says`, each a table of cases.

## 7. What it leaves out

- **The person's own large files.** None is offered. The opened project
  lists its largest files, read only; removing one is the usual delete,
  into the Trash.
- **Shrinking history.** Nothing rewrites `.git` (no `gc`, no prune) or
  packs a journal. A journal's free pages are said, with `mw repack`,
  which needs the factory stopped.
- **The databases' logs.** Each journal's log may hold up to 64 MB before
  it is brought back (`journal::checkpoint`); the search index's held
  65.9 MB in a factory of two small projects. They are said, under the
  factory's or the project's records, and not offered.
- **Sharing a lane's files.** That every lane copies the project's files
  is said, not changed.
- **Counting on its own.** Nothing counts on a schedule. A blueprint may.
- **Disks the machine has but the factory does not use.** Only the disks
  under the data folder and the projects' folders are shown.
- **Anything sent elsewhere.** No figure leaves the machine (`offline`).

## Measurements: how they were got

A scratch factory of this branch's build (`target/debug/factory serve
--walls off`) ran with its own home and data in a scratch folder outside
the repository, on its own port. The owner's factory was never touched.

It was given two projects. `shop` had 40 notes, a source file, three media
files (3 MB, 0.8 MB, 25 MB) committed twice, a real `cargo build` (4.4 MB),
and a copy of a web client's `node_modules` (387 MB). A card moved to ready
made a lane, and a `cargo build` ran in it.

A picture was posted to `#shop`, two files attached to a card, two files
and a card deleted. `notes` got six 6 MB photos through `mw file write`, a
cover attached to a page and 30 cards.

Everything was then walked by a Python script with `os.scandir` and
`lstat`, as `kernel::walked` walks, sorting each file into its part.
Sums over rows were read from the databases, read only. Walk times are the
best of two; first walks of the large trees are the first after a build.

| Part | `shop` | `notes` |
|---|---|---|
| Your files (folder, outside the rest) | 0.7 MB, 46 files | 0.01 MB, 3 files |
| Media among its files | 28.8 MB, 3 files | 36.0 MB, 6 files |
| Attached (cards, a page, a message) | 4.5 MB, 3 | 1.5 MB, 1 |
| History (`.git`) | 36.5 MB | 0.1 MB |
| Journal and its log | 0.7 MB + 6.4 MB | 0.5 MB + 5.7 MB |
| A card's lane: copy of the files | 33.5 MB, 53 files | none |
| Build output, folder | 409.6 MB, 19,105 files | none |
| Build output, lane | 9.1 MB, 13 files | none |
| The Trash (folder, rows) | 4.0 MB, 878 bytes | none |
| Whole folder walked | 0.06 s | 0.0004 s |
| Sums over rows | 0.3 to 0.9 ms each | the same |

The factory's own part, with no project of the person's: 54 MB at its
first start, 34 MB of it the search index's log. After the two projects:
search 16.0 MB with a log of 65.9 MB, its journal 0.7 MB with 2.1 MB of
log, the two shipped projects 4 MB, run output 3 KB. Git's own questions
(`worktree list`, a lane's `status`, `branch --merged`, `check-ignore`)
took 1.4 to 2.0 ms each.

The large trees were walked read only, in place: a `target/` of this
workspace's gate, a web client's `node_modules`, and this repository's
working checkout with its 16 lanes.

## Open questions

For the analysts and the owner:

1. **A sixth part.** Is "Work under way" (a card's lane) its own line, or
   folded into Your files? The owner named five.
2. **The journal.** Split it with `dbstat` (one more SQLite build flag,
   about 0.45 s a gigabyte, only in a count asked for), or show it whole
   under Versions?
3. **Ticked build output.** Ticked after 7 quiet days, or always ticked as
   "can be made again"? Deleting a busy `target/` costs a long build.
4. **The disk bar for a member.** Does a member see the disk's room left at
   all, or only their projects' figures?
5. **The Trash in Free up space.** Listed unticked and freed only by name,
   as proposed, or left out, with a pointer to `mw trash forget`?
6. **The crate.** A new crate `weighed` beside `folders`, or a module of
   `folders` (5,521 lines), which already works on the data folder as files?
7. **Build output where there is no repository.** Never offered, as
   proposed, or offered unticked with a warning?
